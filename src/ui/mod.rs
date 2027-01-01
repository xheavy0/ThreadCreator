//! Root ThreadCreator studio layout matching the original `ui/index.html` + `ui/style.css` 1-to-1:
//! #060708 Titlebar (logo + undo/redo/save + folder tabs + flat underline mode switcher + panel toggles),
//! #111214 Menu Bar, #111214 Option Bar, Left Tool Rail, Center Viewport + Elevation Strip, Right Dock, Status Bar.

pub mod dock;
pub mod modals;
pub mod toolbar;
pub mod viewport;

use crate::catalog::{
    ARENA_MATS, ARENA_SHAPES, BLOCK_SHAPES, FLOW_KINDS, HAZARD_MATS, LIQUIDS, PORTAL_PAIRS,
    PRIORITIES, ROAD_CONDS, ROAD_KINDS, ROCK_FORMS, ROCK_TONES, SCALE_REF_KINDS, WEAPONS,
};
use crate::editor::{ActiveModal, EditorState, SettingsTab};
use crate::i18n::{
    arena_mat_name, arena_shape_name, block_shape_name, cond_name, flow_kind_name, hazard_mat_name,
    kind_name, liquid_name, menu_name, mode_name, pick, priority_name, rock_form_name,
    rock_tone_name, scale_ref_name, tool_name, weapon_name,
};
use crate::icons::{
    tool_icon, UI_CLOSE, UI_PANEL_BOTTOM, UI_PANEL_LEFT, UI_PANEL_RIGHT, UI_PLUS, UI_REDO,
    UI_SAVE, UI_UNDO,
};
use crate::road_ops::ObjRef;
use crate::theme::{
    rgba_u8, ACCENT, ACCENT_BORDER, ACCENT_SOFT, ACCENT_TXT, AMBER, BG, BG_1, BG_2, BORDER,
    BORDER_HI, CARD, CARD_2, CYAN, DANGER, HOVER, H_MENU, H_OPT, H_STATUS, H_TITLE, LINE, LINE_2,
    LINE_3, MUTED, OK, PANEL, PANEL_2, PANEL_3, POPOVER, TEXT, TEXT_2, TEXT_3, TITLEBAR_BG, WARN,
    WHITE,
};
use rune::{col, el, icon, row, text, Align, Color, Cursor, Cx, El, Icon, Side, TextStyle, Tx};

pub fn font_xs() -> TextStyle { TextStyle::new(11.0, 500.0) }
pub fn font_sm() -> TextStyle { TextStyle::new(12.0, 500.0) }
pub fn font_md() -> TextStyle { TextStyle::new(12.5, 500.0) }
pub fn font_bold() -> TextStyle { TextStyle::new(12.4, 620.0) }
pub fn font_title() -> TextStyle { TextStyle::new(14.0, 680.0) }

/// Reusable compact obsidian studio button matching `.btn` in `ui/style.css`.
pub fn studio_btn(
    key: impl Into<String>,
    label: impl Into<String>,
    active: bool,
    on_click: impl Fn(&mut EditorState) + 'static,
) -> El {
    let fill = if active { ACCENT_SOFT } else { BG_2 };
    let fg = if active { ACCENT } else { TEXT_2 };
    let brd = if active { ACCENT_BORDER } else { LINE_2 };
    let key_s: String = key.into();
    el().key(key_s)
        .h(24.0)
        .px(8.0)
        .center()
        .radius(5.0)
        .fill(fill)
        .border(1.0, brd)
        .hover(if active { ACCENT_SOFT } else { HOVER })
        .cursor(Cursor::Pointer)
        .on_press(move |st: &mut EditorState, tx: &mut Tx| {
            tx.instant();
            on_click(st);
        })
        .child(text(label.into()).font(font_xs()).color(fg))
}

/// Primary crisp white action button matching `.btn.primary`.
pub fn primary_btn(
    key: impl Into<String>,
    label: impl Into<String>,
    on_click: impl Fn(&mut EditorState) + 'static,
) -> El {
    let key_s: String = key.into();
    el().key(key_s)
        .h(26.0)
        .px(11.0)
        .center()
        .radius(6.0)
        .fill(ACCENT)
        .border(1.0, ACCENT)
        .hover(WHITE)
        .cursor(Cursor::Pointer)
        .on_press(move |st: &mut EditorState, tx: &mut Tx| {
            tx.instant();
            on_click(st);
        })
        .child(text(label.into()).font(font_bold()).color(ACCENT_TXT))
}

/// Flat icon-only toolbar button matching `.icon-btn`.
pub fn icon_btn(
    key: impl Into<String>,
    ic: &'static Icon,
    size: f32,
    active: bool,
    dimmed: bool,
    on_click: impl Fn(&mut EditorState) + 'static,
) -> El {
    let key_s: String = key.into();
    let fg = if active {
        ACCENT
    } else if dimmed {
        TEXT_3
    } else {
        TEXT_2
    };
    el().key(key_s)
        .size(28.0, 28.0)
        .center()
        .radius(6.0)
        .fill(if active { ACCENT_SOFT } else { Color::TRANSPARENT })
        .hover(HOVER)
        .cursor(Cursor::Pointer)
        .on_press(on_click)
        .child(icon(ic, size).color(fg))
}

/// Reusable numeric stepper row `[label] [-] [val] [+]`.
pub fn num_stepper(
    key_prefix: &str,
    label: &str,
    value: f64,
    step: f64,
    unit: &str,
    on_delta: impl Fn(&mut EditorState, f64) + Clone + 'static,
) -> El {
    let dec = on_delta.clone();
    let inc = on_delta;
    row()
        .w_full()
        .h(26.0)
        .items_center()
        .gap(4.0)
        .child(
            text(label.to_string())
                .font(font_xs())
                .color(TEXT_3)
                .grow(1.0),
        )
        .child(
            el().key(format!("{key_prefix}-dec"))
                .size(22.0, 22.0)
                .center()
                .radius(4.0)
                .fill(BG_2)
                .border(1.0, LINE_2)
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut EditorState| dec(s, -step))
                .child(text("−").font(font_sm()).color(TEXT_2)),
        )
        .child(
            el().w(62.0)
                .h(22.0)
                .center()
                .radius(4.0)
                .fill(BG)
                .border(1.0, LINE_2)
                .child(
                    text(format!("{value:.1}{unit}"))
                        .font(font_xs())
                        .color(TEXT),
                ),
        )
        .child(
            el().key(format!("{key_prefix}-inc"))
                .size(22.0, 22.0)
                .center()
                .radius(4.0)
                .fill(BG_2)
                .border(1.0, LINE_2)
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut EditorState| inc(s, step))
                .child(text("+").font(font_sm()).color(TEXT_2)),
        )
}

/// Top-level Rune view function for ThreadCreator.
pub fn view(s: &EditorState, cx: &mut Cx<EditorState>) -> El {
    cx.keyboard_focus_only();
    cx.caption_color(TEXT_2);
    let chrome = cx.chrome_insets();

    let mut workspace = row().key("workspace").w_full().grow(1.0).min_h(0.0).fill(BG);
    if s.show_toolbar {
        workspace = workspace.child(toolbar::build_toolbar(s));
    }
    workspace = workspace.child(viewport::build_center(s));
    if s.show_dock {
        workspace = workspace.child(dock::build_dock(s));
    }

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(BG)
        .child(build_titlebar(s, chrome.leading, chrome.trailing))
        .child(build_menubar(s))
        .child(build_optbar(s))
        .child(workspace)
        .child(build_statusbar(s));

    // Floating overlays: menus, toolbar flyouts, add popover, modals, toasts
    if let Some(menu_id) = s.open_menu {
        root = root.child(build_menu_dropdown(s, menu_id));
    }
    if let Some(slot_id) = s.open_flyout {
        root = root.child(toolbar::build_flyout(s, slot_id));
    }
    if s.add_popover_open {
        root = root.child(toolbar::build_add_popover(s));
    }
    if s.modal != ActiveModal::None {
        root = root.child(modals::build_modal(s));
    }
    if !s.toasts.is_empty() {
        root = root.child(build_toasts(s));
    }

    root
}

/* ---- 1. Frameless #060708 Titlebar (36px — exact match to .topbar) ---- */

fn build_titlebar(s: &EditorState, lead_inset: f32, trail_inset: f32) -> El {
    let lang = s.lang;

    // Brand logo icon only (22x22)
    let mut brand = row()
        .h_full()
        .pl(10.0)
        .pr(4.0)
        .items_center()
        .window_drag();
    if let Some(px) = &s.logo_pixels {
        brand = brand.child(el().key("brand-logo").size(20.0, 20.0).radius(4.0).pixels(px));
    }

    // Undo / Redo / Save icon buttons (.edit-box)
    let has_tab = s.tabs.has_open_tab();
    let can_undo = s.tabs.active_opt().map(|t| !t.hist.is_empty()).unwrap_or(false);
    let can_redo = s.tabs.active_opt().map(|t| !t.fut.is_empty()).unwrap_or(false);
    let edit_box = row()
        .h_full()
        .px(6.0)
        .gap(1.0)
        .items_center()
        .child(icon_btn("tb-undo", &UI_UNDO, 15.0, false, !can_undo, |st| st.undo()))
        .child(icon_btn("tb-redo", &UI_REDO, 15.0, false, !can_redo, |st| st.redo()))
        .child(icon_btn("tb-save", &UI_SAVE, 15.0, s.tabs.is_dirty(), !has_tab, |st| st.trigger_save(false)));

    // Project Tabs Strip (C4D/Chrome top-rounded tabs merging into #111214 menurow)
    // Every open project tab ALWAYS includes a close (`×`) button, including the last open tab.
    let mut tabs_row = row().h_full().items_end().gap(2.0);
    for (idx, tab) in s.tabs.tabs.iter().enumerate() {
        let active = idx == s.tabs.active_idx;
        let dirty = tab.doc_snapshot_dirty();
        let tab_label = if dirty {
            format!("{} *", tab.doc.name)
        } else {
            tab.doc.name.clone()
        };
        let tab_el = row()
            .key(format!("tab-{idx}"))
            .h(31.0)
            .min_w(118.0)
            .max_w(240.0)
            .pl(12.0)
            .pr(6.0)
            .gap(6.0)
            .items_center()
            .corners([6.0, 6.0, 0.0, 0.0])
            .fill(if active { BG_1 } else { Color::TRANSPARENT })
            .hover(if active { BG_1 } else { HOVER })
            .cursor(Cursor::Default)
            .on_press(move |st: &mut EditorState| {
                st.tabs.switch(idx);
                st.selected.clear();
                st.point_edit_road = None;
                st.psel.clear();
                st.sync_map_text_fields();
                st.mark_dirty_all();
                st.fit_view();
            })
            .child(
                text(tab_label)
                    .font(font_sm())
                    .color(if active { TEXT } else { TEXT_2 })
                    .grow(1.0),
            )
            .child(
                el().key(format!("tab-close-{idx}"))
                    .size(19.0, 19.0)
                    .center()
                    .radius(4.0)
                    .hover(CARD_2)
                    .cursor(Cursor::Pointer)
                    .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                        tx.instant();
                        st.request_close_tab(idx);
                    })
                    .child(icon(&UI_CLOSE, 10.5).color(TEXT_3)),
            );
        tabs_row = tabs_row.child(tab_el);
    }
    tabs_row = tabs_row.child(
        el().h_full()
            .px(4.0)
            .center()
            .child(icon_btn("tab-new", &UI_PLUS, 14.0, false, false, |st| {
                st.modal = ActiveModal::NewMap;
            })),
    );

    // Draggable flex spacer
    let drag_spacer = el().grow(1.0).h_full().window_drag();

    // Mode Switcher: flat underline tabs (Racing | Arena | Hybrid) shown when a project is open
    let mut mode_seg = row().h_full().items_center().gap(2.0).mr(8.0);
    if has_tab {
        for m in ["racing", "arena", "hybrid"] {
            let on = s.doc().mode == m;
            let btn = col()
                .key(format!("mode-{m}"))
                .h_full()
                .px(11.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState| {
                    st.doc_mut().mode = m.to_string();
                    st.commit();
                })
                .child(el().h(5.0))
                .child(
                    el().grow(1.0)
                        .center()
                        .child(
                            text(mode_name(lang, m))
                                .font(font_sm())
                                .color(if on { TEXT } else { TEXT_2 }),
                        ),
                )
                .child(
                    el().w_full()
                        .h(2.0)
                        .mb(3.0)
                        .radius(1.0)
                        .fill(if on { ACCENT } else { Color::TRANSPARENT }),
                );
            mode_seg = mode_seg.child(btn);
        }
    }

    // 3 Panel visibility toggle buttons (Left Rail, Bottom Profile, Right Dock)
    let panel_btns = row()
        .h_full()
        .pr(6.0)
        .gap(2.0)
        .items_center()
        .child(icon_btn("tog-left", &UI_PANEL_LEFT, 15.0, false, !s.show_toolbar, |st| {
            st.show_toolbar = !st.show_toolbar;
        }))
        .child(icon_btn("tog-prof", &UI_PANEL_BOTTOM, 15.0, false, !s.show_profile, |st| {
            st.show_profile = !st.show_profile;
        }))
        .child(icon_btn("tog-right", &UI_PANEL_RIGHT, 15.0, false, !s.show_dock, |st| {
            st.show_dock = !st.show_dock;
        }));

    let _ = Tx::minimize;
    row()
        .key("titlebar")
        .w_full()
        .h(H_TITLE)
        .pl(lead_inset)
        .pr(trail_inset + 4.0)
        .fill(TITLEBAR_BG)
        .items_center()
        .window_drag()
        .child(brand)
        .child(edit_box)
        .child(tabs_row)
        .child(drag_spacer)
        .child(mode_seg)
        .child(panel_btns)
}

/* ---- 2. Menu Bar (28px, #111214 — exact match to .menurow) ---- */

fn build_menubar(s: &EditorState) -> El {
    let lang = s.lang;
    let menus = ["file", "edit", "add", "view", "window", "settings", "help"];
    let mut bar = row()
        .key("menubar")
        .w_full()
        .h(H_MENU)
        .px(6.0)
        .gap(1.0)
        .items_center()
        .fill(BG_1);

    for m in menus {
        let is_open = s.open_menu == Some(m);
        bar = bar.child(
            el().key(format!("menu-{m}"))
                .h(23.0)
                .px(9.0)
                .center()
                .radius(5.0)
                .fill(if is_open { HOVER } else { Color::TRANSPARENT })
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                    tx.instant();
                    st.open_flyout = None;
                    st.add_popover_open = false;
                    if m == "settings" {
                        st.open_menu = None;
                        st.refresh_mcp_state();
                        st.modal = ActiveModal::Settings(SettingsTab::General);
                    } else if m == "help" {
                        st.open_menu = None;
                        st.modal = ActiveModal::Help;
                    } else {
                        st.open_menu = if st.open_menu == Some(m) { None } else { Some(m) };
                    }
                })
                .child(
                    text(menu_name(lang, m))
                        .font(font_sm())
                        .color(if is_open { TEXT } else { TEXT_2 }),
                ),
        );
    }

    bar
}

fn build_menu_dropdown(s: &EditorState, menu_id: &'static str) -> El {
    let lang = s.lang;

    let item = |key: &str, lbl: &str, kbd: &str, f: fn(&mut EditorState)| {
        row()
            .key(key.to_string())
            .w_full()
            .h(28.0)
            .px(10.0)
            .items_center()
            .radius(5.0)
            .hover(HOVER)
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                tx.instant();
                st.open_menu = None;
                f(st);
            })
            .child(text(lbl.to_string()).font(font_sm()).color(TEXT).grow(1.0))
            .child(text(kbd.to_string()).font(font_xs()).color(TEXT_3))
    };
    let sep = || el().w_full().h(1.0).my(3.0).fill(LINE);

    let mut box_el = col()
        .key(format!("menu-pop-{menu_id}"))
        .anchored(format!("menu-{menu_id}"), Side::Bottom, Align::Start, 2.0)
        .w(248.0)
        .padding(5.0)
        .gap(1.0)
        .radius(9.0)
        .fill(POPOVER)
        .border(1.0, LINE_2)
        .raise()
        .modal_tx(true, |st: &mut EditorState, tx| {
            tx.instant();
            st.open_menu = None;
        })
        .modal_primary_repost(true);

    match menu_id {
        "file" => {
            box_el = box_el
                .child(item("m-new", pick(lang, "ახალი რუკა...", "New Map..."), "Ctrl+N", |st| st.modal = ActiveModal::NewMap))
                .child(item("m-presets", pick(lang, "პრესეტების გალერეა...", "Presets Gallery..."), "", |st| st.modal = ActiveModal::Presets))
                .child(item("m-open", pick(lang, "გახსნა (JSON)...", "Open Track..."), "Ctrl+O", |st| st.trigger_open_dialog()))
                .child(item("m-close", pick(lang, "პროექტის დახურვა", "Close Project"), "Ctrl+W", |st| {
                    if st.tabs.has_open_tab() {
                        let idx = st.tabs.active_idx;
                        st.request_close_tab(idx);
                    }
                }))
                .child(sep())
                .child(item("m-save", pick(lang, "შენახვა", "Save"), "Ctrl+S", |st| st.trigger_save(false)))
                .child(item("m-saveas", pick(lang, "შენახვა როგორც...", "Save As..."), "Ctrl+Shift+S", |st| st.trigger_save(true)))
                .child(sep())
                .child(item("m-png", pick(lang, "ექსპორტი PNG...", "Export PNG..."), "", |st| st.trigger_export_png()))
                .child(item("m-obj", pick(lang, "ექსპორტი 3D OBJ...", "Export Greybox OBJ..."), "", |st| st.trigger_export_obj()))
                .child(item("m-aipack", pick(lang, "AI Blueprint Pack...", "Export AI Blueprint Pack..."), "", |st| {
                    if st.tabs.has_open_tab() {
                        st.modal = ActiveModal::AiPack;
                    }
                }));
        }
        "edit" => {
            box_el = box_el
                .child(item("m-undo", pick(lang, "დაბრუნება", "Undo"), "Ctrl+Z", |st| st.undo()))
                .child(item("m-redo", pick(lang, "განმეორება", "Redo"), "Ctrl+Y", |st| st.redo()))
                .child(sep())
                .child(item("m-dup", pick(lang, "დუბლირება", "Duplicate"), "Ctrl+D", |st| st.duplicate_selected()))
                .child(item("m-grp", pick(lang, "ახალი ფერენტ ჯგუფი", "New Parent Group"), "Ctrl+G", |st| st.add_parent_group()))
                .child(item("m-pts", pick(lang, "წერტილების რედაქტირება", "Toggle Point Edit"), "Tab", |st| st.toggle_point_edit()))
                .child(sep())
                .child(item("m-del", pick(lang, "წაშლა", "Delete Selected"), "Del", |st| st.delete_selected()));
        }
        "add" => {
            box_el = box_el
                .child(item("m-a-pen", pick(lang, "გზის ხატვა", "Draw Road"), "2", |st| st.set_tool("pen")))
                .child(item("m-a-arena", pick(lang, "არენის ბაქანი", "Arena Floor"), "3", |st| st.set_tool("arena")))
                .child(item("m-a-mount", pick(lang, "მთა", "Mountain"), "4", |st| st.set_tool("mount")))
                .child(item("m-a-bldg", pick(lang, "შენობა", "Building"), "5", |st| st.set_tool("bldg")))
                .child(item("m-a-cam", pick(lang, "კამერის ხედი", "Camera Bookmark"), "C", |st| st.set_tool("cam_pin")))
                .child(sep())
                .child(item("m-a-all", pick(lang, "ყველა ხელსაწყოს ძებნა...", "Search All 90+ Tools..."), "Shift+A", |st| st.add_popover_open = true));
        }
        "view" => {
            box_el = box_el
                .child(item("m-v3d", pick(lang, "3D / 2D ხედი", "Toggle 3D / 2D"), "V", |st| { st.is_3d = !st.is_3d; }))
                .child(item("m-vquad", pick(lang, "ოთხი ხედი (Quad)", "Quad View (4-Pane)"), "F5", |st| { st.quad_view = !st.quad_view; if st.quad_view { st.is_3d = true; } }))
                .child(item("m-vortho", pick(lang, "ორთოგრაფიული / პერსპექტივა", "Toggle Ortho / Persp"), "Num 5", |st| { st.pose.ortho = if st.pose.ortho > 0.5 { 0.0 } else { 1.0 }; }))
                .child(item("m-vfit", pick(lang, "მთელი რუკის ჩვენება", "Fit Map to View"), "F", |st| st.fit_view()))
                .child(sep())
                .child(item("m-vgrid", pick(lang, "ბადის ჩვენება", "Toggle Grid"), "", |st| { st.show_grid = !st.show_grid; }))
                .child(item("m-vlbl", pick(lang, "წარწერების ჩვენება", "Toggle Labels"), "", |st| { st.show_labels = !st.show_labels; }))
                .child(item("m-vslp", pick(lang, "დახრილობის სითბური რუკა", "Toggle Slope Heatmap"), "", |st| { st.show_slope = !st.show_slope; st.scene.mark_mesh_dirty(); }));
        }
        "window" => {
            box_el = box_el
                .child(item("m-wtl", pick(lang, "ხელსაწყოების ზოლი", "Toggle Tool Rail"), "", |st| { st.show_toolbar = !st.show_toolbar; }))
                .child(item("m-wpr", pick(lang, "სიმაღლის პროფილი", "Toggle Elevation Strip"), "", |st| { st.show_profile = !st.show_profile; }))
                .child(item("m-wdk", pick(lang, "მარჯვენა პანელი", "Toggle Right Dock"), "", |st| { st.show_dock = !st.show_dock; }))
                .child(sep())
                .child(item("m-wkeys", pick(lang, "კლავიატურის მალსახმობები...", "Keyboard Shortcuts..."), "Ctrl+,", |st| st.modal = ActiveModal::Settings(SettingsTab::Keys)))
                .child(item("m-wmcp", pick(lang, "MCP აგენტების კავშირები...", "MCP AI Connections..."), "", |st| { st.refresh_mcp_state(); st.modal = ActiveModal::Settings(SettingsTab::Mcp); }));
        }
        _ => {}
    }

    box_el
}

/* ---- 3. Contextual Option Bar (38px, #111214 — exact match to .optbar) ---- */

fn build_optbar(s: &EditorState) -> El {
    let lang = s.lang;
    let mut bar = row()
        .key("optbar")
        .w_full()
        .h(H_OPT)
        .px(12.0)
        .gap(12.0)
        .items_center()
        .fill(BG_1)
        .border_sides([0.0, 0.0, 1.0, 0.0], LINE);

    // Left tool icon + bold tool title separated by hairline (.opt-tool)
    let tool_lbl = if s.point_edit_road.is_some() {
        pick(lang, "წერტილების რედაქტირება", "Point Edit").to_string()
    } else {
        tool_name(lang, &s.tool).to_string()
    };
    bar = bar.child(
        row()
            .key("opt-tool-hdr")
            .h_full()
            .pr(14.0)
            .gap(8.0)
            .items_center()
            .border_sides([0.0, 1.0, 0.0, 0.0], LINE)
            .child(icon(tool_icon(&s.tool), 18.0))
            .child(
                text(tool_lbl)
                    .font(font_bold())
                    .color(if s.point_edit_road.is_some() { AMBER } else { TEXT }),
            ),
    );

    // Context-sensitive tool options inside a keyed container (prevents unkeyed sibling shifts)
    let ctx_key = if s.point_edit_road.is_some() {
        "opt-ctx-points".to_string()
    } else {
        format!("opt-ctx-{}", s.tool)
    };
    let mut ctx_row = row().key(ctx_key).items_center().gap(10.0);
    if s.point_edit_road.is_some() {
        ctx_row = ctx_row
            .child(studio_btn("opt-merge", pick(lang, "შეერთება (M)", "Merge (M)"), false, |st| st.run_point_op("merge")))
            .child(studio_btn("opt-unmerge", pick(lang, "გახსნა (U)", "Unmerge (U)"), false, |st| st.run_point_op("unmerge")))
            .child(studio_btn("opt-cut", pick(lang, "ჩაჭრა (C)", "Cut (C)"), false, |st| st.run_point_op("cut")))
            .child(studio_btn("opt-linecut", pick(lang, "ზოლების გაყოფა", "Split Lanes"), false, |st| st.run_point_op("cut_lengthwise")))
            .child(studio_btn("opt-straight", pick(lang, "გასწორება", "Straighten"), false, |st| st.run_point_op("straighten")))
            .child(studio_btn("opt-sharp", pick(lang, "მკვეთრი კუთხე", "Sharp"), false, |st| st.run_point_op("sharp")))
            .child(studio_btn("opt-round", pick(lang, "მომრგვალება", "Round"), false, |st| st.run_point_op("round")))
            .child(studio_btn("opt-softz", pick(lang, "Z დარბილება", "Soften Z"), false, |st| st.run_point_op("soft_z")))
            .child(studio_btn("opt-st5", "5m", false, |st| st.run_point_op("step5")))
            .child(studio_btn("opt-st10", "10m", false, |st| st.run_point_op("step10")));
    } else {
        match s.tool.as_str() {
            "sel" => {
                // Exact match to docs/preview-main.png: Falloff radius (m) [60]  [ ] Move entire road
                ctx_row = ctx_row
                    .child(
                        row()
                            .items_center()
                            .gap(6.0)
                            .child(
                                text(pick(lang, "დარბილების რადიუსი (მ)", "Falloff radius (m)"))
                                    .font(font_sm())
                                    .color(TEXT_2),
                            )
                            .child(
                                row()
                                    .h(24.0)
                                    .radius(5.0)
                                    .fill(BG)
                                    .border(1.0, LINE_2)
                                    .items_center()
                                    .child(
                                        el().key("opt-falloff-dec")
                                            .size(20.0, 22.0)
                                            .center()
                                            .hover(HOVER)
                                            .cursor(Cursor::Pointer)
                                            .on_press(|st: &mut EditorState| {
                                                st.soft_r = (st.soft_r - 10.0).max(5.0);
                                            })
                                            .child(text("−").font(font_xs()).color(TEXT_2)),
                                    )
                                    .child(
                                        el().w(34.0)
                                            .center()
                                            .child(text(format!("{:.0}", s.soft_r)).font(font_xs()).color(TEXT)),
                                    )
                                    .child(
                                        el().key("opt-falloff-inc")
                                            .size(20.0, 22.0)
                                            .center()
                                            .hover(HOVER)
                                            .cursor(Cursor::Pointer)
                                            .on_press(|st: &mut EditorState| {
                                                st.soft_r = (st.soft_r + 10.0).min(300.0);
                                            })
                                            .child(text("+").font(font_xs()).color(TEXT_2)),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .key("opt-move-entire")
                            .items_center()
                            .gap(6.0)
                            .cursor(Cursor::Pointer)
                            .on_press(|st: &mut EditorState| st.move_entire_road = !st.move_entire_road)
                            .child(
                                el().size(14.0, 14.0)
                                    .center()
                                    .radius(3.0)
                                    .fill(if s.move_entire_road { ACCENT } else { BG })
                                    .border(1.0, if s.move_entire_road { ACCENT } else { LINE_3 })
                                    .child(
                                        text(if s.move_entire_road { "✓" } else { "" })
                                            .font(TextStyle::new(9.5, 700.0))
                                            .color(ACCENT_TXT),
                                    ),
                            )
                            .child(
                                text(pick(lang, "მთლიანი გზის გადატანა", "Move entire road"))
                                    .font(font_sm())
                                    .color(TEXT_2),
                            ),
                    );
            }
            "pen" | "ang" | "arc" | "ring" | "plr" | "plo" | "field" | "verge" => {
                ctx_row = ctx_row
                    .child(text(pick(lang, "საფარი:", "Surface:")).font(font_xs()).color(TEXT_3))
                    .child(cycle_btn("opt-rkind", kind_name(lang, &s.road_kind), |st| {
                        let idx = ROAD_KINDS.iter().position(|&k| k == st.road_kind).unwrap_or(0);
                        st.road_kind = ROAD_KINDS[(idx + 1) % ROAD_KINDS.len()].to_string();
                    }))
                    .child(cycle_btn("opt-rcond", cond_name(lang, &s.road_cond), |st| {
                        let idx = ROAD_CONDS.iter().position(|&c| c == st.road_cond).unwrap_or(0);
                        st.road_cond = ROAD_CONDS[(idx + 1) % ROAD_CONDS.len()].to_string();
                    }))
                    .child(studio_btn("opt-rw-dec", "W−", false, |st| st.road_w = (st.road_w - 2.0).max(4.0)))
                    .child(text(format!("{:.0}m", s.road_w)).font(font_xs()).color(TEXT))
                    .child(studio_btn("opt-rw-inc", "W+", false, |st| st.road_w = (st.road_w + 2.0).min(80.0)))
                    .child(studio_btn("opt-rclosed", pick(lang, "ჩაკეტილი", "Loop"), s.road_closed, |st| st.road_closed = !st.road_closed));
                if matches!(s.tool.as_str(), "ang" | "arc") {
                    ctx_row = ctx_row
                        .child(text(pick(lang, "კუთხე:", "Angle:")).font(font_xs()).color(TEXT_3))
                        .child(cycle_btn("opt-astep", &format!("{:.0}°", s.ang_step), |st| {
                            let l = [5.0, 15.0, 30.0, 45.0, 90.0];
                            let i = l.iter().position(|v| *v == st.ang_step).unwrap_or(0);
                            st.ang_step = l[(i + 1) % l.len()];
                        }));
                }
                if s.tool == "arc" {
                    ctx_row = ctx_row
                        .child(studio_btn("opt-ar-dec", "R−", false, |st| st.arc_r = (st.arc_r - 5.0).max(5.0)))
                        .child(text(format!("{:.0}m", s.arc_r)).font(font_xs()).color(TEXT))
                        .child(studio_btn("opt-ar-inc", "R+", false, |st| st.arc_r = (st.arc_r + 5.0).min(300.0)));
                }
            }
            "wid" => {
                ctx_row = ctx_row
                    .child(text(pick(lang, "სიგანე გაწევისას:", "Width when pulled:")).font(font_xs()).color(TEXT_3))
                    .child(studio_btn("opt-wid-dec", "W−", false, |st| st.wid_w = (st.wid_w - 2.0).max(4.0)))
                    .child(text(format!("{:.0}m", s.wid_w)).font(font_xs()).color(TEXT))
                    .child(studio_btn("opt-wid-inc", "W+", false, |st| st.wid_w = (st.wid_w + 2.0).min(120.0)));
            }
            "erase" => {
                ctx_row = ctx_row
                    .child(studio_btn("opt-er-brush", pick(lang, "ფუნჯი", "Brush"), s.erase_brush, |st| {
                        st.erase_brush = !st.erase_brush;
                        st.clear_live();
                    }));
                if s.erase_brush {
                    ctx_row = ctx_row
                        .child(studio_btn("opt-er-dec", "R−", false, |st| st.erase_r = (st.erase_r - 5.0).max(5.0)))
                        .child(text(format!("{:.0}m", s.erase_r)).font(font_xs()).color(TEXT))
                        .child(studio_btn("opt-er-inc", "R+", false, |st| st.erase_r = (st.erase_r + 5.0).min(100.0)))
                        .child(studio_btn("opt-er-roads", pick(lang, "გზებიც", "Roads too"), s.erase_roads, |st| st.erase_roads = !st.erase_roads));
                }
            }
            "river" | "pool" => {
                ctx_row = ctx_row
                    .child(text(pick(lang, "სითხე:", "Liquid:")).font(font_xs()).color(TEXT_3))
                    .child(cycle_btn("opt-liq", liquid_name(lang, &s.liquid), |st| {
                        let idx = LIQUIDS.iter().position(|&l| l == st.liquid).unwrap_or(0);
                        st.liquid = LIQUIDS[(idx + 1) % LIQUIDS.len()].to_string();
                    }))
                    .child(studio_btn("opt-rim", pick(lang, "ქვის ნაპირი", "Stone Rim"), s.pool_rim, |st| st.pool_rim = !st.pool_rim));
            }
            "arena" => {
                ctx_row = ctx_row
                    .child(cycle_btn("opt-ashape", arena_shape_name(lang, &s.arena_shape), |st| {
                        let idx = ARENA_SHAPES.iter().position(|&x| x == st.arena_shape).unwrap_or(0);
                        st.arena_shape = ARENA_SHAPES[(idx + 1) % ARENA_SHAPES.len()].to_string();
                    }))
                    .child(cycle_btn("opt-amat", arena_mat_name(lang, &s.arena_mat), |st| {
                        let idx = ARENA_MATS.iter().position(|&x| x == st.arena_mat).unwrap_or(0);
                        st.arena_mat = ARENA_MATS[(idx + 1) % ARENA_MATS.len()].to_string();
                    }))
                    .child(studio_btn("opt-asz-", "−", false, |st| st.arena_size = (st.arena_size - 20.0).max(40.0)))
                    .child(text(format!("{:.0}m", s.arena_size)).font(font_xs()).color(TEXT))
                    .child(studio_btn("opt-asz+", "+", false, |st| st.arena_size = (st.arena_size + 20.0).min(600.0)));
            }
            "hazard" => {
                ctx_row = ctx_row.child(cycle_btn("opt-hmat", hazard_mat_name(lang, &s.hazard_mat), |st| {
                    let idx = HAZARD_MATS.iter().position(|&x| x == st.hazard_mat).unwrap_or(0);
                    st.hazard_mat = HAZARD_MATS[(idx + 1) % HAZARD_MATS.len()].to_string();
                }));
            }
            "weapon" => {
                ctx_row = ctx_row.child(cycle_btn("opt-weap", weapon_name(lang, &s.weapon), |st| {
                    let idx = WEAPONS.iter().position(|&x| x == st.weapon).unwrap_or(0);
                    st.weapon = WEAPONS[(idx + 1) % WEAPONS.len()].to_string();
                }));
            }
            "portal" => {
                ctx_row = ctx_row.child(cycle_btn("opt-pair", &format!("Pair {}", s.portal_pair), |st| {
                    let idx = PORTAL_PAIRS.iter().position(|&x| x == st.portal_pair).unwrap_or(0);
                    st.portal_pair = PORTAL_PAIRS[(idx + 1) % PORTAL_PAIRS.len()].to_string();
                }));
            }
            "rock" | "rock_brush" => {
                ctx_row = ctx_row
                    .child(cycle_btn("opt-rform", rock_form_name(lang, &s.rock_form), |st| {
                        let idx = ROCK_FORMS.iter().position(|&x| x == st.rock_form).unwrap_or(0);
                        st.rock_form = ROCK_FORMS[(idx + 1) % ROCK_FORMS.len()].to_string();
                    }))
                    .child(cycle_btn("opt-rtone", rock_tone_name(lang, &s.rock_tone), |st| {
                        let idx = ROCK_TONES.iter().position(|&x| x == st.rock_tone).unwrap_or(0);
                        st.rock_tone = ROCK_TONES[(idx + 1) % ROCK_TONES.len()].to_string();
                    }));
            }
            "blockout" => {
                ctx_row = ctx_row.child(cycle_btn("opt-bshape", block_shape_name(lang, &s.block_shape), |st| {
                    let idx = BLOCK_SHAPES.iter().position(|&x| x == st.block_shape).unwrap_or(0);
                    st.block_shape = BLOCK_SHAPES[(idx + 1) % BLOCK_SHAPES.len()].to_string();
                }));
            }
            "prompt_pin" => {
                ctx_row = ctx_row.child(cycle_btn("opt-prio", priority_name(lang, &s.priority), |st| {
                    let idx = PRIORITIES.iter().position(|&x| x == st.priority).unwrap_or(0);
                    st.priority = PRIORITIES[(idx + 1) % PRIORITIES.len()].to_string();
                }));
            }
            "scale_ref" => {
                ctx_row = ctx_row.child(cycle_btn("opt-sref", scale_ref_name(lang, &s.scale_ref_kind), |st| {
                    let idx = SCALE_REF_KINDS.iter().position(|&x| x == st.scale_ref_kind).unwrap_or(0);
                    st.scale_ref_kind = SCALE_REF_KINDS[(idx + 1) % SCALE_REF_KINDS.len()].to_string();
                }));
            }
            "flow_arrow" => {
                ctx_row = ctx_row.child(cycle_btn("opt-flow", flow_kind_name(lang, &s.flow_kind), |st| {
                    let idx = FLOW_KINDS.iter().position(|&x| x == st.flow_kind).unwrap_or(0);
                    st.flow_kind = FLOW_KINDS[(idx + 1) % FLOW_KINDS.len()].to_string();
                }));
            }
            _ => {}
        }
    }
    bar = bar.child(ctx_row);

    let _ = (ObjRef::Road(0), PANEL, PANEL_2, PANEL_3, BORDER, BORDER_HI, CARD, MUTED);
    bar
}

fn cycle_btn(key: &str, label: &str, f: fn(&mut EditorState)) -> El {
    el().key(key.to_string())
        .h(24.0)
        .px(9.0)
        .center()
        .radius(5.0)
        .fill(BG_2)
        .border(1.0, LINE_2)
        .hover(HOVER)
        .cursor(Cursor::Pointer)
        .on_press(f)
        .child(text(format!("{label} ▾")).font(font_xs()).color(TEXT))
}

/* ---- 4. Status Bar (24px, #0d0e10 — exact match to .statusbar) ---- */

fn build_statusbar(s: &EditorState) -> El {
    let lang = s.lang;
    let sessions = s
        .mcp_state
        .get("sessions")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let mcp_running = s
        .mcp_state
        .get("running")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let default_hint = if s.tabs.has_open_tab() {
        pick(
            lang,
            "Shift+მარცხენა ან შუა: ტრიალი · Space+მარცხენა: გაწევა · ბორბალი: ზუმი · მარჯვენა+WASD: ფრენა · F: მონიშნულთან · Shift+A: დამატება",
            "Shift+Left or middle button: orbit · Space+Left: pan · Wheel: zoom to cursor · Right button+WASD: fly · F: zoom to selection · Shift+A: add",
        )
    } else {
        pick(
            lang,
            "გახსნილი პროექტი არ არის · Ctrl+N: ახალი რუკა · Ctrl+O: გახსნა · Ctrl+,: პარამეტრები",
            "No project open · Ctrl+N: New Map · Ctrl+O: Open Track · Ctrl+,: Settings",
        )
    };

    let sb_info = if !s.tabs.has_open_tab() {
        pick(lang, "რუკა არ არის გახსნილი", "No open map").to_string()
    } else {
        let cam_alt = s.camera_altitude_m();
        if lang.is_ka() {
            format!(
                "გზები: {} · ობიექტები: {} · კამერა {} მ",
                s.doc().roads.len(),
                s.doc().items.len(),
                cam_alt
            )
        } else {
            format!(
                "Roads: {} · Objects: {} · Camera {} m up",
                s.doc().roads.len(),
                s.doc().items.len(),
                cam_alt
            )
        }
    };

    let coord_str = if s.tabs.has_open_tab()
        && (s.cursor_world[0].abs() > 0.01 || s.cursor_world[1].abs() > 0.01)
    {
        format!(
            "X {:.1} m · Y {:.1} m · Z {:.1} m",
            s.cursor_world[0], s.cursor_world[1], s.cursor_world[2]
        )
    } else {
        String::new()
    };

    let mut bar = row()
        .key("statusbar")
        .w_full()
        .h(H_STATUS)
        .px(12.0)
        .gap(16.0)
        .items_center()
        .fill(BG)
        .border_sides([1.0, 0.0, 0.0, 0.0], LINE)
        .child(
            text(if s.status_msg.is_empty() {
                default_hint.to_string()
            } else {
                s.status_msg.clone()
            })
            .font(font_xs())
            .color(TEXT_3)
            .grow(1.0),
        );

    if !coord_str.is_empty() {
        bar = bar.child(text(coord_str).font(font_xs()).color(TEXT_2));
    }

    bar.child(text(sb_info).font(font_xs()).color(TEXT_3))
        .child(
            row()
                .key("status-mcp")
                .gap(5.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(|st: &mut EditorState| {
                    st.refresh_mcp_state();
                    st.modal = ActiveModal::Settings(SettingsTab::Mcp);
                })
                .child(
                    el().size(6.0, 6.0)
                        .radius(3.0)
                        .fill(if sessions > 0 { OK } else if mcp_running { ACCENT } else { TEXT_3 }),
                )
                .child(
                    text(if sessions > 0 {
                        format!("MCP {sessions}")
                    } else {
                        "MCP".to_string()
                    })
                    .font(font_xs())
                    .color(if sessions > 0 { TEXT } else { TEXT_3 }),
                ),
        )
}

/* ---- 5. Floating Toasts (bottom-right above status bar, matching docs/preview-hierarchy.png) ---- */

fn build_toasts(s: &EditorState) -> El {
    let mut stack = col()
        .key("toasts")
        .pin(None, None, Some(14.0), Some(H_STATUS + 14.0))
        .gap(6.0);
    for (idx, t) in s.toasts.iter().enumerate() {
        let acc = match t.kind.as_str() {
            "ok" => ACCENT,
            "warn" => WARN,
            "err" => DANGER,
            _ => CYAN,
        };
        stack = stack.child(
            row()
                .key(format!("toast-{idx}"))
                .px(12.0)
                .py(7.0)
                .gap(8.0)
                .items_center()
                .radius(7.0)
                .fill(rgba_u8(17, 18, 20, 0.94))
                .border(1.0, LINE_2)
                .child(el().size(6.0, 6.0).radius(3.0).fill(acc))
                .child(text(t.text.clone()).font(font_xs()).color(TEXT)),
        );
    }
    stack
}
