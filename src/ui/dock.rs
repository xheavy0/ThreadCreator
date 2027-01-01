//! Right Dock (304px) matching `docs/preview-main.png`, `docs/preview-points.png`, and `docs/preview-hierarchy.png`:
//! Top: Scene Outliner (`Scene`, `+ Parent Group`, total count, dark search, colored 17x17 SVG icons, `#ID`/`m` meta, eye SVG).
//! Middle: 5px dark splitter + Flat underline `Properties | Map` tabs.
//! Bottom: Studio Attribute Manager (sticky header with Focus/+45°/Duplicate/Hide/Delete + collapsible #1b1c1f cards).

use crate::catalog::{
    arena_mat_color, kind_color, ARENA_MATS, ARENA_SHAPES, BIOMES, BLOCK_SHAPES, HAZARD_MATS,
    LIQUIDS, PORTAL_PAIRS, PRIORITIES, ROAD_CONDS, ROAD_KINDS, ROCK_FORMS, ROCK_TONES, SWATCHES,
    WEAPONS, WEATHERS, WORLD_MOODS,
};
use crate::editor::{DockTab, EditorState};
use crate::i18n::{
    arena_mat_name, arena_shape_name, biome_name, block_shape_name, cond_name, group_name,
    hazard_mat_name, kind_name, liquid_name, mood_name, pick, priority_name, rock_form_name,
    rock_tone_name, tool_name, weapon_name, weather_name,
};
use crate::icons::{tool_icon, UI_EYE, UI_EYE_OFF, UI_GROUP_ICON};
use crate::presets::analyze_arena;
use crate::road_geo::r2;
use crate::road_ops::{solve_routes, ObjRef};
use crate::theme::{
    parse_hex, rgb, rgba_u8, ACCENT, ACCENT_BORDER, ACCENT_INK, ACCENT_SOFT, BG, BG_1,
    BG_2, BORDER, CARD, CYAN, ERR, ERR_BG, ERR_BORDER, ERR_TXT, HOVER, LINE, LINE_2, LINE_3,
    MUTED, OK, TEXT, TEXT_2, TEXT_3, WARN, WHITE,
};
use crate::ui::{font_bold, font_sm, font_xs, num_stepper, studio_btn};
use rune::{col, el, icon, row, text, text_input, Color, Cursor, El, Icon, Phase, ScrollSpec, TextStyle, Tx};

pub fn build_dock(s: &EditorState) -> El {
    col()
        .key("right-dock")
        .w(304.0)
        .h_full()
        .fill(BG_1)
        .border_sides([0.0, 0.0, 0.0, 1.0], LINE)
        .child(build_outliner(s))
        .child(
            el().key("dock-splitter")
                .w_full()
                .h(7.0)
                .center()
                .fill(BG)
                .border_sides([1.0, 0.0, 1.0, 0.0], LINE)
                .hover(HOVER)
                .cursor(Cursor::ResizeNs)
                .on_drag(|st: &mut EditorState, d, _| match d.phase {
                    Phase::Down => st.outliner_drag_h0 = Some(st.outliner_h),
                    Phase::Move => {
                        if let Some(h0) = st.outliner_drag_h0 {
                            st.outliner_h = (h0 + d.dy).clamp(120.0, 560.0);
                        }
                    }
                    Phase::Up => st.outliner_drag_h0 = None,
                })
                .child(el().w(34.0).h(2.0).radius(1.0).fill(LINE_3)),
        )
        .child(build_inspector(s))
}

/* ---- Top Half: Scene Outliner (.dock-scene) ---- */

fn build_outliner(s: &EditorState) -> El {
    let lang = s.lang;
    if !s.tabs.has_open_tab() {
        return col()
            .key("outliner")
            .w_full()
            .h(s.outliner_h)
            .child(
                row()
                    .w_full()
                    .h(32.0)
                    .px(12.0)
                    .items_center()
                    .child(text(pick(lang, "სცენა", "Scene")).font(font_bold()).color(TEXT_2).grow(1.0))
                    .child(text("0").font(font_xs()).color(TEXT_3)),
            )
            .child(
                el().w_full()
                    .grow(1.0)
                    .center()
                    .px(16.0)
                    .child(
                        text(pick(lang, "გახსნილი პროექტი არ არის", "No open project"))
                            .font(font_xs())
                            .color(TEXT_3),
                    ),
            );
    }
    let q = s.outliner_search.text.trim().to_lowercase();
    let total_count = s.doc().roads.len() + s.doc().items.len();

    let hdr = row()
        .w_full()
        .h(32.0)
        .px(12.0)
        .gap(6.0)
        .items_center()
        .child(
            text(pick(lang, "სცენა", "Scene"))
                .font(font_bold())
                .color(TEXT_2)
                .grow(1.0),
        )
        .child(
            el().key("out-grp")
                .h(22.0)
                .px(7.0)
                .center()
                .radius(5.0)
                .fill(BG_2)
                .border(1.0, LINE_2)
                .hover(ACCENT_SOFT)
                .cursor(Cursor::Pointer)
                .on_press(|st: &mut EditorState| st.add_parent_group())
                .child(
                    text(pick(lang, "+ ფერენტ ჯგუფი", "+ Parent Group"))
                        .font(TextStyle::new(11.0, 600.0))
                        .color(TEXT_2),
                ),
        )
        .child(
            text(total_count.to_string())
                .font(font_xs())
                .color(TEXT_3),
        );

    let search = el().w_full().px(10.0).pb(6.0).child(
        text_input(&s.outliner_search, font_sm())
            .key("outliner-search")
            .label("Search the scene")
            .single_line()
            .w_full()
            .h(27.0)
            .px(9.0)
            .radius(5.0)
            .fill(BG)
            .border(1.0, LINE)
            .color(TEXT)
            .placeholder(pick(lang, "ძებნა სცენაში...", "Search the scene"), TEXT_3)
            .on_edit(|st: &mut EditorState| &mut st.outliner_search),
    );

    let mut list = col()
        .key("outliner-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(6.0)
        .pb(8.0)
        .gap(1.0)
        .scroll(ScrollSpec::default());

    let mut tmp_cache = s.cache.clone();

    // 1. Parent Groups first (if any, matching docs/preview-hierarchy.png)
    let groups: Vec<&crate::track::TrackItem> = s
        .doc()
        .items
        .iter()
        .filter(|i| i.t == "group")
        .collect();
    if !groups.is_empty() {
        let cat_key = "cat-parents";
        let collapsed = s.collapsed_cats.contains(cat_key);
        list = list.child(cat_header(
            cat_key,
            &UI_GROUP_ICON,
            group_name(lang, "parents"),
            groups.len(),
            collapsed,
        ));
        if !collapsed {
            for g in groups {
                let nm = g.title.clone().unwrap_or_else(|| format!("Parent Group #{}", g.id));
                if !q.is_empty() && !nm.to_lowercase().contains(&q) {
                    continue;
                }
                let child_cnt = s.doc().items.iter().filter(|c| c.par == Some(g.id)).count()
                    + s.doc().roads.iter().filter(|r| r.par == Some(g.id)).count();
                list = list.child(outliner_row(
                    s,
                    ObjRef::Item(g.id),
                    Some(&UI_GROUP_ICON),
                    None,
                    &nm,
                    &format!("#{}", g.id),
                    Some(child_cnt),
                    g.is_hidden(),
                    0,
                ));
                // Indented child roads of this parent group
                for cr in s.doc().roads.iter().filter(|r| r.par == Some(g.id)) {
                    let len_m = tmp_cache.get(cr).len3.round() as i64;
                    let meta = if lang.is_ka() { format!("{len_m} მ") } else { format!("{len_m} m") };
                    list = list.child(outliner_row(
                        s,
                        ObjRef::Road(cr.id),
                        None,
                        Some(parse_hex(kind_color(&cr.kind))),
                        &cr.name,
                        &meta,
                        None,
                        cr.is_hidden(),
                        1,
                    ));
                }
                // Indented child items of this parent group
                for c in s.doc().items.iter().filter(|c| c.par == Some(g.id)) {
                    let cn = c.title.clone().unwrap_or_else(|| tool_name(lang, &c.t).to_string());
                    list = list.child(outliner_row(
                        s,
                        ObjRef::Item(c.id),
                        Some(tool_icon(&c.t)),
                        None,
                        &cn,
                        &format!("#{}", c.id),
                        None,
                        c.is_hidden(),
                        1,
                    ));
                }
            }
        }
    }

    // 2. Roads category
    let roads_filtered: Vec<&crate::track::Road> = s
        .doc()
        .roads
        .iter()
        .filter(|r| r.par.is_none() && (q.is_empty() || r.name.to_lowercase().contains(&q)))
        .collect();
    if !roads_filtered.is_empty() {
        let cat_key = "cat-roads";
        let collapsed = s.collapsed_cats.contains(cat_key);
        list = list.child(cat_header(
            cat_key,
            tool_icon("pen"),
            group_name(lang, "roads"),
            roads_filtered.len(),
            collapsed,
        ));
        if !collapsed {
            for r in roads_filtered {
                let len_m = tmp_cache.get(r).len3.round() as i64;
                let meta = if lang.is_ka() { format!("{len_m} მ") } else { format!("{len_m} m") };
                list = list.child(outliner_row(
                    s,
                    ObjRef::Road(r.id),
                    None,
                    Some(parse_hex(kind_color(&r.kind))),
                    &r.name,
                    &meta,
                    None,
                    r.is_hidden(),
                    0,
                ));
            }
        }
    }

    // 3. Item Categories (covers 100% of catalog item types + fallback catch-all)
    let cats: [(&str, &str, &[&str]); 7] = [
        ("arena", "arena", &["arena", "wall"]),
        ("world", "mount", &["mount", "rock", "bldg", "bunker", "pine", "waterfall", "cave", "mineshaft", "train", "ghump", "gdip"]),
        ("blockout", "blockout", &["blockout", "grandstand", "gate", "lighttower", "fueltank", "container", "crane", "helipad", "garage"]),
        ("combat", "spawn", &["spawn", "sprace", "sparena", "spworld", "spchal", "boss", "weapon", "heal", "shield", "portal", "jpad", "kick"]),
        ("traps", "rtrap", &["rtrap", "saw", "laser", "thorns", "cata", "mine", "flame", "crusher", "hazard"]),
        ("secrets", "easter", &["easter", "secretwall", "switch", "start", "finish", "blue", "orange", "box", "turbo", "turnl", "turnr"]),
        ("blueprint", "zone", &["zone", "prompt_pin", "cam_pin", "scale_ref", "flow_arrow", "safezone", "deathzone", "note", "vfx_rain", "vfx_snow", "vfx_lightning", "vfx_storm", "vfx_tornado"]),
    ];

    let mut shown_ids: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for (cid, rep_ico, types) in cats {
        let matched: Vec<&crate::track::TrackItem> = s
            .doc()
            .items
            .iter()
            .filter(|i| {
                i.par.is_none()
                    && i.t != "group"
                    && types.contains(&i.t.as_str())
                    && (q.is_empty()
                        || i.t.to_lowercase().contains(&q)
                        || tool_name(lang, &i.t).to_lowercase().contains(&q)
                        || i.title.as_deref().unwrap_or("").to_lowercase().contains(&q))
            })
            .collect();
        if matched.is_empty() {
            continue;
        }
        let cat_key = format!("cat-{cid}");
        let collapsed = s.collapsed_cats.contains(&cat_key);
        list = list.child(cat_header(
            &cat_key,
            tool_icon(rep_ico),
            group_name(lang, cid),
            matched.len(),
            collapsed,
        ));
        for it in &matched {
            shown_ids.insert(it.id);
        }
        if !collapsed {
            for it in matched {
                let nm = it
                    .title
                    .clone()
                    .unwrap_or_else(|| tool_name(lang, &it.t).to_string());
                list = list.child(outliner_row(
                    s,
                    ObjRef::Item(it.id),
                    Some(tool_icon(&it.t)),
                    None,
                    &nm,
                    &format!("#{}", it.id),
                    None,
                    it.is_hidden(),
                    0,
                ));
            }
        }
    }

    // Catch-all for any custom/extra item types so nothing can ever hide from the Outliner
    let extras: Vec<&crate::track::TrackItem> = s
        .doc()
        .items
        .iter()
        .filter(|i| {
            i.par.is_none()
                && i.t != "group"
                && !shown_ids.contains(&i.id)
                && (q.is_empty()
                    || i.t.to_lowercase().contains(&q)
                    || tool_name(lang, &i.t).to_lowercase().contains(&q)
                    || i.title.as_deref().unwrap_or("").to_lowercase().contains(&q))
        })
        .collect();
    if !extras.is_empty() {
        let cat_key = "cat-other";
        let collapsed = s.collapsed_cats.contains(cat_key);
        list = list.child(cat_header(
            cat_key,
            tool_icon("note"),
            pick(lang, "სხვა ობიექტები", "Other Objects"),
            extras.len(),
            collapsed,
        ));
        if !collapsed {
            for it in extras {
                let nm = it
                    .title
                    .clone()
                    .unwrap_or_else(|| tool_name(lang, &it.t).to_string());
                list = list.child(outliner_row(
                    s,
                    ObjRef::Item(it.id),
                    Some(tool_icon(&it.t)),
                    None,
                    &nm,
                    &format!("#{}", it.id),
                    None,
                    it.is_hidden(),
                    0,
                ));
            }
        }
    }

    col()
        .key("outliner")
        .w_full()
        .h(s.outliner_h)
        .child(hdr)
        .child(search)
        .child(list)
}

fn cat_header(cat_key: &str, ic: &'static Icon, title: &str, count: usize, collapsed: bool) -> El {
    let k = cat_key.to_string();
    let k2 = k.clone();
    row()
        .key(k)
        .w_full()
        .h(25.0)
        .px(6.0)
        .gap(6.0)
        .items_center()
        .radius(5.0)
        .hover(HOVER)
        .cursor(Cursor::Pointer)
        .on_press(move |st: &mut EditorState| {
            if st.collapsed_cats.contains(&k2) {
                st.collapsed_cats.remove(&k2);
            } else {
                st.collapsed_cats.insert(k2.clone());
            }
        })
        .child(
            text(if collapsed { "▸" } else { "▾" })
                .font(TextStyle::new(9.5, 600.0))
                .color(TEXT_3)
                .w(10.0),
        )
        .child(icon(ic, 16.0))
        .child(
            text(title.to_string())
                .font(font_xs())
                .color(TEXT_2)
                .grow(1.0),
        )
        .child(text(count.to_string()).font(font_xs()).color(TEXT_3))
}

#[allow(clippy::too_many_arguments)]
fn outliner_row(
    s: &EditorState,
    obj: ObjRef,
    ic: Option<&'static Icon>,
    dot_col: Option<Color>,
    name: &str,
    meta: &str,
    parent_children: Option<usize>,
    hidden: bool,
    depth: usize,
) -> El {
    let selected = s.selected.contains(&obj);
    let is_parent = parent_children.is_some();
    let mut r = row()
        .key(format!("ol-{:?}", obj))
        .w_full()
        .h(25.0)
        .pl(18.0 + depth as f32 * 14.0)
        .pr(6.0)
        .gap(6.0)
        .items_center()
        .radius(5.0)
        .fill(if selected { ACCENT_SOFT } else { Color::TRANSPARENT })
        .border_sides(
            if is_parent { [0.0, 0.0, 0.0, 2.0] } else { [0.0; 4] },
            if selected { ACCENT } else { rgba_u8(56, 189, 248, 0.55) },
        )
        .hover(if selected { ACCENT_SOFT } else { HOVER })
        .cursor(Cursor::Default)
        .on_press(move |st: &mut EditorState, tx: &mut Tx| {
            if tx.mods().shift || tx.mods().ctrl {
                if let Some(p) = st.selected.iter().position(|x| *x == obj) {
                    st.selected.remove(p);
                } else {
                    st.selected.push(obj);
                }
            } else {
                st.select_only(Some(obj));
            }
        });

    if let Some(svg) = ic {
        r = r.child(icon(svg, 16.0));
    } else if let Some(dc) = dot_col {
        r = r.child(el().size(8.0, 8.0).mx(4.0).radius(4.0).fill(dc));
    }

    r = r.child(
        text(name.to_string())
            .font(if is_parent { font_bold() } else { font_xs() })
            .color(if hidden { TEXT_3 } else if selected { ACCENT } else { TEXT_2 })
            .grow(1.0),
    );

    if let Some(cnt) = parent_children {
        r = r.child(
            el().min_w(17.0)
                .h(16.0)
                .px(5.0)
                .center()
                .radius(8.0)
                .fill(if selected { rgba_u8(255, 255, 255, 0.16) } else { rgba_u8(56, 189, 248, 0.14) })
                .border(1.0, if selected { ACCENT_BORDER } else { rgba_u8(56, 189, 248, 0.34) })
                .child(
                    text(cnt.to_string())
                        .font(TextStyle::new(10.0, 700.0))
                        .color(if selected { ACCENT } else { rgb(0x7dd3fc) }),
                ),
        );
    }

    r.child(text(meta.to_string()).font(font_xs()).color(TEXT_3))
        .child(
            el().size(20.0, 20.0)
                .center()
                .radius(4.0)
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState| {
                    match obj {
                        ObjRef::Road(id) => if let Some(rm) = st.doc_mut().road_mut(id) {
                            rm.hide = if rm.is_hidden() { None } else { Some(true) };
                        },
                        ObjRef::Item(id) => if let Some(im) = st.doc_mut().item_mut(id) {
                            im.hide = if im.is_hidden() { None } else { Some(true) };
                        },
                    }
                    st.commit();
                })
                .child(
                    icon(if hidden { &UI_EYE_OFF } else { &UI_EYE }, 13.0)
                        .color(if hidden { ACCENT } else { TEXT_3 }),
                ),
        )
}

/* ---- Bottom Half: Flat Underline `Properties | Map` + Attribute Manager ---- */

fn build_inspector(s: &EditorState) -> El {
    let lang = s.lang;
    let tab_btn = |key: &str, lbl: &str, active: bool, target: DockTab| {
        let mut b = el()
            .key(key.to_string())
            .grow(1.0)
            .h(32.0)
            .center()
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                tx.instant();
                st.dock_tab = target;
            })
            .child(
                text(lbl.to_string())
                    .font(TextStyle::new(12.2, 600.0))
                    .color(if active { TEXT } else { TEXT_3 }),
            );
        if active {
            b = b.border_sides([0.0, 0.0, 2.0, 0.0], ACCENT);
        }
        b
    };

    let tab_bar = row()
        .w_full()
        .h(32.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], LINE)
        .child(tab_btn("tab-props", pick(lang, "თვისებები", "Properties"), s.dock_tab == DockTab::Props, DockTab::Props))
        .child(tab_btn("tab-map", pick(lang, "რუკა", "Map"), s.dock_tab == DockTab::Map, DockTab::Map));

    let body = col()
        .key("inspector-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(11.0)
        .gap(8.0)
        .scroll(ScrollSpec::default())
        .child(if !s.tabs.has_open_tab() {
            col()
                .w_full()
                .min_w(0.0)
                .pt(12.0)
                .child(
                    text(pick(
                        lang,
                        "შექმენი ან გახსენი რუკის პროექტი თვისებების რედაქტირებისთვის.",
                        "Create or open a map project to edit properties.",
                    ))
                    .font(font_xs())
                    .color(TEXT_3)
                    .w_full()
                    .wrap(),
                )
        } else {
            match s.dock_tab {
                DockTab::Props => build_props_tab(s),
                DockTab::Map => build_map_tab(s),
            }
        });

    col()
        .key("inspector")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(tab_bar)
        .child(body)
}

fn am_card(s: &EditorState, sec_id: &'static str, title: &str, badge: &str, content: El) -> El {
    let collapsed = s.collapsed_props.contains(sec_id);
    let mut hdr = row()
        .w_full()
        .h(29.0)
        .px(10.0)
        .gap(6.0)
        .items_center()
        .fill(rgba_u8(255, 255, 255, 0.025))
        .border_sides([0.0, 0.0, if collapsed { 0.0 } else { 1.0 }, 0.0], LINE)
        .hover(rgba_u8(255, 255, 255, 0.05))
        .cursor(Cursor::Pointer)
        .on_press(move |st: &mut EditorState| {
            if st.collapsed_props.contains(sec_id) {
                st.collapsed_props.remove(sec_id);
            } else {
                st.collapsed_props.insert(sec_id);
            }
        })
        .child(
            text(if collapsed { "▸" } else { "▾" })
                .font(TextStyle::new(9.5, 600.0))
                .color(TEXT_3),
        )
        .child(
            text(title.to_string())
                .font(TextStyle::new(11.4, 660.0))
                .color(TEXT_2)
                .grow(1.0),
        );
    if !badge.is_empty() {
        hdr = hdr.child(
            el().px(6.0)
                .py(1.0)
                .radius(8.0)
                .fill(BG_2)
                .border(1.0, LINE)
                .child(text(badge.to_string()).font(TextStyle::new(10.2, 600.0)).color(TEXT_3)),
        );
    }

    let mut card = col()
        .key(format!("psec-{sec_id}"))
        .w_full()
        .radius(8.0)
        .fill(CARD)
        .border(1.0, LINE_2)
        .child(hdr);
    if !collapsed {
        card = card.child(el().w_full().padding(9.0).child(content));
    }
    card
}

fn am_header(s: &EditorState, ic: Option<&'static Icon>, name: &str, type_pill: &str) -> El {
    let lang = s.lang;
    let qbtn = |key: &str, lbl: &str, danger: bool, f: fn(&mut EditorState)| {
        el().key(key.to_string())
            .h(24.0)
            .px(7.0)
            .center()
            .radius(5.0)
            .fill(if danger { ERR_BG } else { BG_2 })
            .border(1.0, if danger { ERR_BORDER } else { LINE_2 })
            .hover(if danger { rgba_u8(255, 107, 107, 0.22) } else { HOVER })
            .cursor(Cursor::Pointer)
            .on_press(f)
            .child(
                text(lbl.to_string())
                    .font(TextStyle::new(11.0, 560.0))
                    .color(if danger { ERR_TXT } else { TEXT_2 }),
            )
    };

    let mut top = row().w_full().gap(7.0).items_center();
    if let Some(svg) = ic {
        top = top.child(icon(svg, 20.0));
    }
    top = top
        .child(text(name.to_string()).font(TextStyle::new(13.0, 640.0)).color(TEXT).grow(1.0))
        .child(
            el().px(6.0)
                .py(2.0)
                .radius(4.0)
                .fill(BG_2)
                .border(1.0, LINE_2)
                .child(text(type_pill.to_string()).font(TextStyle::new(9.8, 660.0)).color(TEXT_3)),
        );

    let actions = row()
        .w_full()
        .flex_wrap()
        .gap(4.0)
        .child(qbtn("am-foc", pick(lang, "ფოკუსი", "Focus"), false, |st| st.fit_view()))
        .child(qbtn("am-r45", "+45°", false, |st| {
            let sel = st.selected.clone();
            for o in sel {
                if let ObjRef::Item(id) = o {
                    if let Some(it) = st.doc_mut().item_mut(id) {
                        it.rot = r2((it.rot + 45.0).rem_euclid(360.0));
                    }
                }
            }
            st.commit();
        }))
        .child(qbtn("am-dup", pick(lang, "ასლი", "Duplicate"), false, |st| st.duplicate_selected()))
        .child(qbtn("am-hid", pick(lang, "დამალვა", "Hide"), false, |st| {
            let sel = st.selected.clone();
            for o in sel {
                match o {
                    ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.hide = Some(true); },
                    ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.hide = Some(true); },
                }
            }
            st.commit();
        }))
        .child(el().grow(1.0))
        .child(qbtn("am-del", pick(lang, "წაშლა", "Delete"), true, |st| st.delete_selected()));

    col()
        .w_full()
        .pb(8.0)
        .gap(7.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], LINE)
        .child(top)
        .child(actions)
}

fn xyz_badge_box(
    iid: u64,
    x: f64,
    y: f64,
    z: f64,
    is_arena: bool,
) -> El {
    let cell = |key: &str, axis: &str, tag_bg: Color, val: f64, delta_fn: fn(&mut EditorState, u64, f64)| {
        row()
            .key(key.to_string())
            .grow(1.0)
            .h(26.0)
            .radius(6.0)
            .fill(BG)
            .border(1.0, LINE_2)
            .items_center()
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut EditorState| delta_fn(st, iid, 5.0))
            .on_secondary_press(move |st: &mut EditorState, _, _| delta_fn(st, iid, -5.0))
            .child(
                el().w(19.0)
                    .h_full()
                    .center()
                    .corners([5.0, 0.0, 0.0, 5.0])
                    .fill(tag_bg)
                    .child(text(axis.to_string()).font(TextStyle::new(10.5, 800.0)).color(ACCENT_INK)),
            )
            .child(
                el().grow(1.0)
                    .px(5.0)
                    .child(text(format!("{val:.1}")).font(font_xs()).color(TEXT)),
            )
    };

    col()
        .w_full()
        .padding(7.0)
        .gap(6.0)
        .radius(7.0)
        .fill(BG_1)
        .border(1.0, LINE)
        .child(
            row()
                .w_full()
                .items_center()
                .child(text("Transform (X / Y / Z)").font(font_xs()).color(TEXT_3).grow(1.0))
                .child(
                    el().key("xyz-ground")
                        .h(20.0)
                        .px(6.0)
                        .center()
                        .radius(4.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .hover(ACCENT_SOFT)
                        .cursor(Cursor::Pointer)
                        .on_press(move |st: &mut EditorState| {
                            if let Some(i) = st.doc_mut().item_mut(iid) {
                                i.z_off = None;
                            }
                            st.commit();
                        })
                        .child(text("Ground").font(TextStyle::new(10.5, 600.0)).color(TEXT_2)),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(cell("xyz-x", "X", rgb(0xff5566), x, |st, id, d| {
                    st.nudge_item(id, d, 0.0);
                }))
                .child(cell("xyz-y", "Y", TEXT, y, |st, id, d| {
                    st.nudge_item(id, 0.0, d);
                }))
                .child(cell(
                    "xyz-z",
                    "Z",
                    rgb(0x4da6ff),
                    z,
                    if is_arena {
                        |st, id, d| {
                            if let Some(i) = st.doc_mut().item_mut(id) { i.h = Some(r2(i.h.unwrap_or(0.0) + d * 0.2)); }
                            st.commit();
                        }
                    } else {
                        |st, id, d| {
                            if let Some(i) = st.doc_mut().item_mut(id) {
                                let nz = r2(i.z_off.unwrap_or(0.0) + d * 0.2);
                                i.z_off = if nz.abs() < 0.01 { None } else { Some(nz) };
                            }
                            st.commit();
                        }
                    },
                )),
        )
}

fn build_props_tab(s: &EditorState) -> El {
    let lang = s.lang;

    // 1. Point selection inspector (matching docs/preview-points.png)
    if !s.psel.is_empty() {
        let cnt = s.psel.len();
        let first = s.psel[0];
        let z_val = s
            .doc()
            .road(first.r)
            .and_then(|r| r.pts.get(first.i))
            .map(|p| p[2])
            .unwrap_or(0.0);
        let w_val = s
            .doc()
            .road(first.r)
            .and_then(|r| r.pts.get(first.i))
            .map(|p| p[3])
            .unwrap_or(16.0);
        let inner = col()
            .w_full()
            .gap(6.0)
            .child(num_stepper("pt-z", pick(lang, "სიმაღლე Z (მ)", "Set Elevation Z (m)"), z_val, 1.0, "m", |st, d| {
                let mut doc = st.doc().clone();
                let grabs = crate::road_ops::grab_points(&doc, &mut st.cache, &st.psel, 0.0, 0.0, false);
                crate::road_ops::move_grabbed_by(&mut doc, &mut st.cache, &grabs, 0.0, 0.0, d);
                *st.doc_mut() = doc;
                st.commit();
            }))
            .child(num_stepper("pt-w", pick(lang, "გზის სიგანე (მ)", "Road width here (m)"), w_val, 2.0, "m", |st, d| {
                for q in st.psel.clone() {
                    if let Some(r) = st.doc_mut().road_mut(q.r) {
                        if let Some(p) = r.pts.get_mut(q.i) {
                            p[3] = (p[3] + d).clamp(2.0, 120.0);
                        }
                    }
                }
                st.commit();
            }))
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .gap(4.0)
                    .child(studio_btn("pi-merge", "Merge", false, |st| st.run_point_op("merge")))
                    .child(studio_btn("pi-cut", "Cut", false, |st| st.run_point_op("cut")))
                    .child(studio_btn("pi-sharp", "Sharp", false, |st| st.run_point_op("sharp")))
                    .child(studio_btn("pi-round", "Round", false, |st| st.run_point_op("round")))
                    .child(studio_btn("pi-soft", "Soften Z", false, |st| st.run_point_op("soft_z"))),
            );
        return col()
            .w_full()
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .child(text(format!("{cnt} points selected")).font(font_bold()).color(TEXT).grow(1.0))
                    .child(studio_btn("pt-exit", pick(lang, "მშობელი გზა", "Select Parent Road"), false, |st| {
                        st.psel.clear();
                        st.point_edit_road = None;
                    })),
            )
            .child(am_card(s, "pt_xform", pick(lang, "წერტილის ტრანსფორმაცია", "Point Transform"), &format!("{cnt} pts"), inner));
    }

    if s.selected.is_empty() {
        return col()
            .w_full()
            .py(18.0)
            .px(6.0)
            .gap(5.0)
            .child(
                text(pick(lang, "არაფერია მონიშნული", "Select an object or road in the scene to inspect its properties."))
                    .font(font_sm())
                    .color(TEXT_3)
                    .wrap(),
            );
    }

    if s.selected.len() > 1 {
        return col()
            .w_full()
            .gap(8.0)
            .child(text(format!("{} objects selected", s.selected.len())).font(font_bold()).color(TEXT))
            .child(
                row()
                    .gap(6.0)
                    .child(studio_btn("ms-dup", pick(lang, "დუბლირება", "Duplicate"), false, |st| st.duplicate_selected()))
                    .child(studio_btn("ms-del", pick(lang, "წაშლა", "Delete"), false, |st| st.delete_selected())),
            );
    }

    match s.selected[0] {
        ObjRef::Road(rid) => {
            let Some(r) = s.doc().road(rid) else { return el() };
            let mut tmp = s.cache.clone();
            let len3 = tmp.get(r).len3.round() as i64;
            let avg_w = r.pts.first().map(|p| p[3]).unwrap_or(16.0);
            let cur_kind = r.kind.clone();
            let cur_cond = r.cond.clone().unwrap_or_else(|| "dry".into());
            let is_wet = r.is_wet();
            let cur_liq = r.liq.clone().unwrap_or_else(|| "water".into());
            let type_pill = if r.closed { "ROAD: LOOP" } else { "ROAD" };

            let xform_col = col()
                .w_full()
                .gap(6.0)
                .child(
                    text_input(&s.prop_title_edit, font_sm())
                        .key("prop-road-name")
                        .label("Road name")
                        .single_line()
                        .w_full()
                        .h(25.0)
                        .px(7.0)
                        .radius(5.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .placeholder(pick(lang, "გზის სახელი...", "Road name..."), TEXT_3)
                        .on_edit(|st: &mut EditorState| &mut st.prop_title_edit)
                        .on_submit(move |st: &mut EditorState, _| st.commit_road_name(rid))
                        .on_focus_lost(move |st: &mut EditorState, _| st.commit_road_name(rid)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .child(
                            el().key("rd-pted")
                                .h(25.0)
                                .px(10.0)
                                .center()
                                .radius(5.0)
                                .fill(ACCENT)
                                .hover(WHITE)
                                .cursor(Cursor::Pointer)
                                .on_press(|st: &mut EditorState| st.toggle_point_edit())
                                .child(text(pick(lang, "წერტილები", "Edit points")).font(font_xs()).color(ACCENT_INK)),
                        )
                        .child(studio_btn("rd-air", if r.air == Some(true) { "Air: ON" } else { "Ground" }, r.air == Some(true), move |st| {
                            if let Some(rm) = st.doc_mut().road_mut(rid) {
                                rm.air = if rm.air == Some(true) { None } else { Some(true) };
                            }
                            st.commit();
                        })),
                )
                .child(
                    row()
                        .w_full()
                        .child(text(pick(lang, "სიგრძე", "Length")).font(font_xs()).color(TEXT_3).grow(1.0))
                        .child(text(format!("{len3} m")).font(font_xs()).color(TEXT)),
                )
                .child(
                    row()
                        .w_full()
                        .child(text(pick(lang, "წერტილები", "Control points")).font(font_xs()).color(TEXT_3).grow(1.0))
                        .child(text(r.pts.len().to_string()).font(font_xs()).color(TEXT)),
                )
                .child(num_stepper("rd-w", pick(lang, "ერთიანი სიგანე (მ)", "Uniform width (m)"), avg_w, 2.0, "m", move |st, d| {
                    if let Some(rm) = st.doc_mut().road_mut(rid) {
                        for p in &mut rm.pts {
                            p[3] = (p[3] + d).clamp(2.0, 120.0);
                        }
                    }
                    st.commit();
                }));

            let mut kind_row = row().w_full().flex_wrap().gap(3.0);
            for &k in ROAD_KINDS.iter().take(8) {
                kind_row = kind_row.child(studio_btn(format!("pr-k-{k}"), kind_name(lang, k), cur_kind == k, move |st| {
                    if let Some(rm) = st.doc_mut().road_mut(rid) {
                        rm.kind = k.to_string();
                    }
                    st.commit();
                }));
            }

            let mut cond_row = row().w_full().gap(4.0);
            for &c in ROAD_CONDS {
                cond_row = cond_row.child(studio_btn(format!("pr-c-{c}"), cond_name(lang, c), cur_cond == c, move |st| {
                    if let Some(rm) = st.doc_mut().road_mut(rid) {
                        rm.cond = if c == "dry" { None } else { Some(c.to_string()) };
                    }
                    st.commit();
                }));
            }

            let mut style_col = col().w_full().gap(6.0).child(kind_row).child(cond_row);
            if is_wet {
                let mut lq_row = row().w_full().flex_wrap().gap(3.0);
                for &lq in LIQUIDS.iter().take(7) {
                    lq_row = lq_row.child(studio_btn(format!("pr-lq-{lq}"), liquid_name(lang, lq), cur_liq == lq, move |st| {
                        if let Some(rm) = st.doc_mut().road_mut(rid) {
                            rm.liq = if lq == "water" { None } else { Some(lq.to_string()) };
                        }
                        st.commit();
                    }));
                }
                style_col = style_col.child(lq_row);
            } else {
                style_col = style_col.child(studio_btn(
                    "pr-reverse",
                    pick(lang, "მიმართულების შებრუნება", "Reverse direction"),
                    false,
                    move |st| st.reverse_road(rid),
                ));
            }

            col()
                .w_full()
                .gap(8.0)
                .child(am_header(s, Some(tool_icon("pen")), &r.name, type_pill))
                .child(am_card(s, "road_xform", pick(lang, "ტრანსფორმაცია", "Transform"), &format!("{len3} m"), xform_col))
                .child(am_card(s, "road_style", pick(lang, "თვისებები და სტილი", "Properties & Style"), kind_name(lang, &cur_kind), style_col))
        }
        ObjRef::Item(iid) => {
            let Some(it) = s.doc().item(iid).cloned() else { return el() };
            let title_str = it
                .title
                .clone()
                .unwrap_or_else(|| tool_name(lang, &it.t).to_string());
            let type_pill = it.t.to_uppercase();
            let z_val = if it.t == "arena" { it.h.unwrap_or(0.0) } else { it.z_off.unwrap_or(0.0) };

            let (px, py) = s.item_place(&it);

            let mut xform_col = col()
                .w_full()
                .gap(6.0)
                .child(xyz_badge_box(iid, px, py, z_val, it.t == "arena"))
                .child(num_stepper("it-rot", pick(lang, "მობრუნება (°)", "Rotation (°)"), it.rot, 15.0, "°", move |st, d| {
                    if let Some(i) = st.doc_mut().item_mut(iid) {
                        i.rot = r2((i.rot + d).rem_euclid(360.0));
                    }
                    st.commit();
                }))
                .child(
                    row()
                        .w_full()
                        .gap(4.0)
                        .child(studio_btn("rot-0", "0°", (it.rot % 360.0).abs() < 1.0, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.rot = 0.0; }
                            st.commit();
                        }))
                        .child(studio_btn("rot-90", "90°", (it.rot - 90.0).abs() < 1.0, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.rot = 90.0; }
                            st.commit();
                        }))
                        .child(studio_btn("rot-180", "180°", (it.rot - 180.0).abs() < 1.0, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.rot = 180.0; }
                            st.commit();
                        }))
                        .child(studio_btn("rot-270", "270°", (it.rot - 270.0).abs() < 1.0, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.rot = 270.0; }
                            st.commit();
                        })),
                )
                .child(num_stepper("it-sz", pick(lang, "ზომა (მ)", "Size (m)"), it.size, 4.0, "m", move |st, d| {
                    if let Some(i) = st.doc_mut().item_mut(iid) {
                        i.size = r2((i.size + d).clamp(2.0, 1200.0));
                    }
                    st.commit();
                }));

            if let Some(h_val) = it.h {
                if it.t != "arena" {
                    xform_col = xform_col.child(num_stepper("it-h", pick(lang, "სიმაღლე (მ)", "Height (m)"), h_val, 2.0, "m", move |st, d| {
                        if let Some(i) = st.doc_mut().item_mut(iid) {
                            i.h = Some(r2((i.h.unwrap_or(10.0) + d).clamp(1.0, 400.0)));
                        }
                        st.commit();
                    }));
                }
            }
            if let Some(wh) = it.wall_h {
                xform_col = xform_col.child(num_stepper("it-wh", pick(lang, "კედლის H", "Wall H (m)"), wh, 2.0, "m", move |st, d| {
                    if let Some(i) = st.doc_mut().item_mut(iid) {
                        i.wall_h = Some(r2((i.wall_h.unwrap_or(0.0) + d).clamp(0.0, 60.0)));
                    }
                    st.commit();
                }));
            }

            let mut style_col = col().w_full().gap(6.0);
            if crate::road_hold::has_tie(&it.t) {
                style_col = style_col.child(studio_btn(
                    "it-tie",
                    pick(lang, "ტრასაზე მიმაგრება", "Attached to road"),
                    s.item_tied(&it),
                    move |st| st.toggle_item_tie(iid),
                ));
            }
            match it.t.as_str() {
                "arena" => {
                    let mut r1 = row().w_full().gap(3.0);
                    for &sh in ARENA_SHAPES {
                        r1 = r1.child(studio_btn(format!("ia-sh-{sh}"), arena_shape_name(lang, sh), it.shape.as_deref().unwrap_or("oct") == sh, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.shape = Some(sh.to_string()); }
                            st.commit();
                        }));
                    }
                    let mut r2_row = row().w_full().flex_wrap().gap(3.0);
                    for &mt in ARENA_MATS {
                        let _ = arena_mat_color(mt);
                        r2_row = r2_row.child(studio_btn(format!("ia-mt-{mt}"), arena_mat_name(lang, mt), it.mat.as_deref().unwrap_or("concrete") == mt, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.mat = Some(mt.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(r1).child(r2_row);
                }
                "weapon" => {
                    let mut rw = row().w_full().flex_wrap().gap(3.0);
                    for &w in WEAPONS {
                        rw = rw.child(studio_btn(format!("iw-{w}"), weapon_name(lang, w), it.weapon.as_deref().unwrap_or("missile") == w, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.weapon = Some(w.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rw);
                }
                "portal" => {
                    let mut rp = row().w_full().gap(3.0);
                    for &p in PORTAL_PAIRS {
                        rp = rp.child(studio_btn(format!("ip-{p}"), format!("Pair {p}"), it.pair.as_deref().unwrap_or("A") == p, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.pair = Some(p.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rp);
                }
                "rock" => {
                    let mut rf_row = row().w_full().flex_wrap().gap(3.0);
                    for &rf in ROCK_FORMS {
                        rf_row = rf_row.child(studio_btn(format!("irf-{rf}"), rock_form_name(lang, rf), it.form.as_deref().unwrap_or("boulder") == rf, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.form = Some(rf.to_string()); }
                            st.commit();
                        }));
                    }
                    let mut rt_row = row().w_full().flex_wrap().gap(3.0);
                    for &rt in ROCK_TONES {
                        rt_row = rt_row.child(studio_btn(format!("irt-{rt}"), rock_tone_name(lang, rt), it.tone.as_deref().unwrap_or("grey") == rt, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.tone = Some(rt.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rf_row).child(rt_row);
                }
                "blockout" => {
                    let mut rb = row().w_full().flex_wrap().gap(3.0);
                    for &bs in BLOCK_SHAPES {
                        rb = rb.child(studio_btn(format!("ibs-{bs}"), block_shape_name(lang, bs), it.shape.as_deref().unwrap_or("box") == bs, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.shape = Some(bs.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rb);
                }
                "hazard" => {
                    let mut rh = row().w_full().gap(3.0);
                    for &hm in HAZARD_MATS {
                        rh = rh.child(studio_btn(format!("ihm-{hm}"), hazard_mat_name(lang, hm), it.mat.as_deref().unwrap_or("lava") == hm, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.mat = Some(hm.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rh);
                }
                "prompt_pin" => {
                    let mut rpr = row().w_full().gap(3.0);
                    for &pr in PRIORITIES {
                        rpr = rpr.child(studio_btn(format!("ipr-{pr}"), priority_name(lang, pr), it.priority.as_deref().unwrap_or("hero") == pr, move |st| {
                            if let Some(i) = st.doc_mut().item_mut(iid) { i.priority = Some(pr.to_string()); }
                            st.commit();
                        }));
                    }
                    style_col = style_col.child(rpr);
                }
                _ => {}
            }

            if matches!(it.t.as_str(), "blockout" | "container" | "zone" | "safezone" | "deathzone") {
                let mut sw = row().w_full().flex_wrap().gap(4.0);
                for &hex in SWATCHES.iter().take(12) {
                    let on = it.color.as_deref() == Some(hex);
                    sw = sw.child(
                        el().key(format!("sw-{hex}"))
                            .size(18.0, 18.0)
                            .radius(4.0)
                            .fill(parse_hex(hex))
                            .border(if on { 2.0 } else { 1.0 }, if on { WHITE } else { BORDER })
                            .cursor(Cursor::Pointer)
                            .on_press(move |st: &mut EditorState| {
                                if let Some(i) = st.doc_mut().item_mut(iid) {
                                    i.color = Some(hex.to_string());
                                }
                                st.commit();
                            }),
                    );
                }
                style_col = style_col.child(sw);
            }

            let ai_col = col()
                .w_full()
                .gap(5.0)
                .child(
                    text_input(&s.prop_title_edit, font_sm())
                        .key("prop-title")
                        .label("Object title")
                        .single_line()
                        .w_full()
                        .h(25.0)
                        .px(7.0)
                        .radius(5.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .placeholder(pick(lang, "სათაური...", "Title..."), TEXT_3)
                        .on_edit(|st: &mut EditorState| &mut st.prop_title_edit)
                        .on_submit(move |st: &mut EditorState, _| st.commit_item_title(iid))
                        .on_focus_lost(move |st: &mut EditorState, _| st.commit_item_title(iid)),
                )
                .child(
                    text_input(&s.prop_prompt_edit, font_xs())
                        .key("prop-prompt")
                        .label("AI prompt")
                        .w_full()
                        .min_h(44.0)
                        .px(7.0)
                        .py(5.0)
                        .radius(5.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .placeholder(pick(lang, "AI პრომპტი / ვიზუალური აღწერა...", "AI Prompt / art direction..."), TEXT_3)
                        .on_edit(|st: &mut EditorState| &mut st.prop_prompt_edit)
                        .on_submit(move |st: &mut EditorState, _| st.commit_item_prompt(iid))
                        .on_focus_lost(move |st: &mut EditorState, _| st.commit_item_prompt(iid)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(4.0)
                        .child(studio_btn("it-refimg", pick(lang, "რეფ. სურათი...", "Attach Ref Image..."), false, move |st| {
                            st.trigger_pick_ref_image(iid);
                        }))
                        .child(
                            text(
                                it.ref_image
                                    .as_deref()
                                    .map(|p| std::path::Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(p))
                                    .unwrap_or(""),
                            )
                            .font(font_xs())
                            .color(CYAN)
                            .grow(1.0),
                        ),
                );

            col()
                .w_full()
                .gap(8.0)
                .child(am_header(s, Some(tool_icon(&it.t)), &title_str, &type_pill))
                .child(am_card(s, "it_xform", pick(lang, "ტრანსფორმაცია", "Transform"), "", xform_col))
                .child(am_card(s, "it_style", pick(lang, "თვისებები და სტილი", "Properties & Style"), "", style_col))
                .child(am_card(s, "it_ai", pick(lang, "AI რეფერენსი და ტეგები", "AI Reference & Tags"), "", ai_col))
        }
    }
}

/* ---- Map & World Tab (Mood, Biome, Weather, Arena Readiness Analyzer) ---- */

fn build_map_tab(s: &EditorState) -> El {
    let lang = s.lang;
    let doc = s.doc();
    let ar = analyze_arena(doc, lang);
    let mut tmp = s.cache.clone();
    let rt = solve_routes(doc, &mut tmp);

    let mut mood_row = row().w_full().flex_wrap().gap(3.0);
    for m in WORLD_MOODS {
        let mid = m.id;
        mood_row = mood_row.child(studio_btn(format!("mp-m-{mid}"), mood_name(lang, mid), doc.mood == mid, move |st| {
            st.doc_mut().mood = mid.to_string();
            st.commit();
        }));
    }

    let mut biome_row = row().w_full().flex_wrap().gap(3.0);
    for b in BIOMES {
        let bid = b.id;
        biome_row = biome_row.child(studio_btn(format!("mp-b-{bid}"), biome_name(lang, bid), doc.biome == bid, move |st| {
            st.doc_mut().biome = bid.to_string();
            st.scene.mark_all_dirty();
            st.commit();
        }));
    }

    let mut weather_row = row().w_full().flex_wrap().gap(3.0);
    for &w in WEATHERS {
        weather_row = weather_row.child(studio_btn(format!("mp-w-{w}"), weather_name(lang, w), doc.weather == w, move |st| {
            st.doc_mut().weather = w.to_string();
            st.commit();
        }));
    }

    let env_col = col()
        .w_full()
        .gap(6.0)
        .child(text(pick(lang, "განათება / ატმოსფერო", "Lighting Mood")).font(font_xs()).color(TEXT_3))
        .child(mood_row)
        .child(text(pick(lang, "ბიომი", "Biome Palette")).font(font_xs()).color(TEXT_3))
        .child(biome_row)
        .child(text(pick(lang, "ამინდი", "Weather VFX")).font(font_xs()).color(TEXT_3))
        .child(weather_row);

    let stat_pill = |lbl: &str, val: usize| {
        row()
            .px(6.0)
            .py(2.0)
            .gap(4.0)
            .radius(4.0)
            .fill(BG)
            .border(1.0, LINE)
            .child(text(lbl.to_string()).font(font_xs()).color(TEXT_3))
            .child(text(val.to_string()).font(font_xs()).color(TEXT))
    };
    let stats_row = row()
        .w_full()
        .flex_wrap()
        .gap(4.0)
        .child(stat_pill(pick(lang, "არენა", "Arenas"), ar.counts.arenas))
        .child(stat_pill(pick(lang, "სპაუნი", "Spawns"), ar.counts.spawns))
        .child(stat_pill(pick(lang, "იარაღი", "Weapons"), ar.counts.weapons))
        .child(stat_pill(pick(lang, "რემონტი", "Heals"), ar.counts.heals))
        .child(stat_pill(pick(lang, "ტრეპი", "Traps"), ar.counts.traps))
        .child(stat_pill(pick(lang, "პორტალი", "Portals"), ar.counts.portals));

    let mut ready_col = col().w_full().gap(5.0).child(stats_row);
    if ar.warnings.is_empty() {
        ready_col = ready_col.child(
            text(pick(lang, "✓ რუკა მზადაა", "✓ Blueprint checks passed"))
                .font(font_xs())
                .color(OK)
                .wrap(),
        );
    } else {
        for w in ar.warnings.iter().take(5) {
            ready_col = ready_col.child(text(format!("⚠ {w}")).font(font_xs()).color(WARN).wrap());
        }
    }
    if let Some(mn) = rt.min {
        ready_col = ready_col.child(
            text(format!("Route: {:.0}m ({} branch)", mn.dist, rt.count))
                .font(font_xs())
                .color(CYAN),
        );
    }

    let _ = (ERR, LINE_3, MUTED);
    col()
        .w_full()
        .gap(8.0)
        .child(
            text_input(&s.map_name_edit, font_sm())
                .key("map-name-input")
                .label("Map name")
                .single_line()
                .w_full()
                .h(26.0)
                .px(8.0)
                .radius(5.0)
                .fill(BG)
                .border(1.0, LINE_2)
                .color(TEXT)
                .on_edit(|st: &mut EditorState| &mut st.map_name_edit)
                .on_submit(|st: &mut EditorState, _| st.commit_map_name())
                .on_focus_lost(|st: &mut EditorState, _| st.commit_map_name()),
        )
        .child(am_card(s, "map_env", pick(lang, "გარემო და ბიომი", "Environment & Biome"), &doc.mood, env_col))
        .child(am_card(s, "map_ready", pick(lang, "არენის მზაობა", "Arena Readiness"), "", ready_col))
}
