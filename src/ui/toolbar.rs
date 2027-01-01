//! Left Tool Rail matching `docs/preview-main.png` and `ui/style.css` verbatim:
//! 44px slim #111214 rail, `»` column toggle + `+` search button, 4 Gizmo mode SVG icons at top,
//! and all 14 tool families grouped by zone with original duotone colored 24x24 SVGs.

use crate::catalog::TOOL_SLOTS;
use crate::editor::EditorState;
use crate::i18n::{group_name, pick, tool_name};
use crate::icons::{tool_icon, UI_GZ_ALL, UI_GZ_MOVE, UI_GZ_ROTATE, UI_GZ_SCALE, UI_PLUS};
use crate::theme::{
    ACCENT, ACCENT_BORDER, ACCENT_SOFT, BG, BG_1, CARD, CARD_2, HOVER,
    LINE, LINE_2, POPOVER, TEXT, TEXT_2, TEXT_3, WHITE,
};
use crate::ui::{font_sm, font_xs};
use crate::viewport2d::GizmoMode;
use rune::{col, el, icon, row, text, text_input, Align, Color, Cursor, El, Icon, ScrollSpec, Side, TextStyle, Tx};

pub fn build_toolbar(s: &EditorState) -> El {
    let w = if s.two_col_tools { 80.0 } else { 44.0 };

    // Top head: `»` column toggle + `+` search button (.rail-head)
    let head = if s.two_col_tools {
        row()
            .w_full()
            .px(4.0)
            .py(4.0)
            .gap(2.0)
            .justify_center()
            .child(col_toggle_btn(s.two_col_tools))
            .child(add_search_btn(s.add_popover_open, true))
    } else {
        col()
            .w_full()
            .px(4.0)
            .py(4.0)
            .gap(3.0)
            .items_center()
            .child(col_toggle_btn(s.two_col_tools))
            .child(add_search_btn(s.add_popover_open, false))
    };

    let mut scroll = col()
        .key("tool-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default());

    // Group 0: 4 Gizmo mode tools (Select/All, Move, Rotate, Scale) matching docs/preview-main.png
    let gizmo_items: [(&str, GizmoMode, &'static Icon); 4] = [
        ("gz-all", GizmoMode::All, &UI_GZ_ALL),
        ("gz-move", GizmoMode::Move, &UI_GZ_MOVE),
        ("gz-rot", GizmoMode::Rotate, &UI_GZ_ROTATE),
        ("gz-scale", GizmoMode::Scale, &UI_GZ_SCALE),
    ];
    let mut g0 = group_container(s.two_col_tools);
    for (k, mode, ic) in gizmo_items {
        let on = s.tool == "sel" && s.gizmo_mode == mode;
        g0 = g0.child(
            el().key(k)
                .size(34.0, 34.0)
                .center()
                .radius(6.0)
                .fill(if on { ACCENT_SOFT } else { Color::TRANSPARENT })
                .border(1.0, if on { ACCENT_BORDER } else { Color::TRANSPARENT })
                .hover(if on { ACCENT_SOFT } else { HOVER })
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState| {
                    st.set_tool("sel");
                    st.gizmo_mode = mode;
                })
                .child(icon(ic, 17.0).color(if on { ACCENT } else { TEXT_2 })),
        );
    }
    scroll = scroll.child(g0);

    // Zones 0..=3: All 14 tool family slots grouped with thin 1px #222327 dividers
    for zone in 0..=3 {
        let mut grp = group_container(s.two_col_tools);
        for slot in TOOL_SLOTS.iter().filter(|sl| sl.zone == zone) {
            let active_sub = s
                .slot_tool
                .get(slot.id)
                .map(|x| x.as_str())
                .unwrap_or_else(|| slot.items.first().copied().unwrap_or("sel"));
            let on = slot.items.contains(&s.tool.as_str());
            let open = s.open_flyout == Some(slot.id);
            let has_more = slot.items.len() > 1;
            grp = grp.child(slot_tile(slot.id, active_sub, on, open, has_more));
        }
        scroll = scroll.child(grp);
    }

    col()
        .key("toolbar")
        .w(w)
        .h_full()
        .fill(BG_1)
        .border_sides([0.0, 1.0, 0.0, 0.0], LINE)
        .child(head)
        .child(scroll)
}

fn col_toggle_btn(two_col: bool) -> El {
    el().key("rail-cols")
        .size(34.0, if two_col { 28.0 } else { 24.0 })
        .center()
        .radius(5.0)
        .hover(CARD_2)
        .cursor(Cursor::Pointer)
        .on_press(|st: &mut EditorState| st.two_col_tools = !st.two_col_tools)
        .child(text(if two_col { "«" } else { "»" }).font(font_sm()).color(TEXT_3))
}

fn add_search_btn(open: bool, two_col: bool) -> El {
    el().key("rail-add")
        .size(34.0, 28.0)
        .center()
        .radius(5.0)
        .fill(if open { CARD_2 } else { CARD })
        .hover(CARD_2)
        .cursor(Cursor::Pointer)
        .on_press(|st: &mut EditorState, tx: &mut Tx| {
            tx.instant();
            st.open_menu = None;
            st.open_flyout = None;
            st.add_popover_open = !st.add_popover_open;
        })
        .child(icon(&UI_PLUS, if two_col { 14.0 } else { 15.0 }).color(ACCENT))
}

fn group_container(two_col: bool) -> El {
    if two_col {
        row()
            .w_full()
            .flex_wrap()
            .justify_center()
            .py(4.0)
            .gap(2.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], LINE)
    } else {
        col()
            .w_full()
            .items_center()
            .py(4.0)
            .gap(1.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], LINE)
    }
}

fn slot_tile(slot_id: &'static str, tid: &str, active: bool, open: bool, has_flyout: bool) -> El {
    let tid_owned = tid.to_string();
    let tid_right = tid.to_string();
    let mut tile = el()
        .key(format!("slot-{slot_id}"))
        .size(34.0, 34.0)
        .center()
        .radius(6.0)
        .fill(if active {
            ACCENT_SOFT
        } else if open {
            CARD_2
        } else {
            Color::TRANSPARENT
        })
        .border(1.0, if active { ACCENT_BORDER } else { Color::TRANSPARENT })
        .hover(if active { ACCENT_SOFT } else { HOVER })
        .cursor(Cursor::Pointer)
        .on_press(move |st: &mut EditorState, tx: &mut Tx| {
            tx.instant();
            if st.tool == tid_owned && has_flyout {
                st.open_flyout = if st.open_flyout == Some(slot_id) { None } else { Some(slot_id) };
            } else {
                st.set_tool(&tid_owned);
            }
        })
        .on_secondary_press(move |st: &mut EditorState, _, tx| {
            tx.instant();
            if has_flyout {
                st.open_flyout = Some(slot_id);
            } else {
                st.set_tool(&tid_right);
            }
        })
        .child(icon(tool_icon(tid), 22.0));

    if has_flyout {
        tile = tile.child(
            text("◢")
                .font(TextStyle::new(6.0, 700.0))
                .color(if active { ACCENT } else { TEXT_3 })
                .absolute(26.0, 24.0),
        );
    }
    tile
}

/// Flyout popover listing every sub-tool inside a clicked tool family slot.
pub fn build_flyout(s: &EditorState, slot_id: &'static str) -> El {
    let Some(slot) = TOOL_SLOTS.iter().find(|x| x.id == slot_id) else {
        return el();
    };
    let mut box_el = col()
        .key(format!("flyout-{slot_id}"))
        .anchored(format!("slot-{slot_id}"), Side::Right, Align::Start, 6.0)
        .w(248.0)
        .max_h(460.0)
        .padding(5.0)
        .gap(1.0)
        .radius(9.0)
        .fill(POPOVER)
        .border(1.0, LINE_2)
        .raise()
        .modal_tx(true, |st: &mut EditorState, tx| {
            tx.instant();
            st.open_flyout = None;
        })
        .modal_primary_repost(true)
        .scroll(ScrollSpec::default());

    box_el = box_el.child(
        text(group_name(s.lang, slot.id))
            .font(font_xs())
            .color(TEXT_3)
            .px(8.0)
            .py(4.0),
    );

    for &tid in slot.items {
        let on = s.tool == tid;
        box_el = box_el.child(
            row()
                .key(format!("fly-{tid}"))
                .w_full()
                .h(30.0)
                .px(6.0)
                .gap(9.0)
                .items_center()
                .radius(6.0)
                .fill(if on { ACCENT_SOFT } else { Color::TRANSPARENT })
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState| {
                    st.set_tool(tid);
                    st.open_flyout = None;
                })
                .child(icon(tool_icon(tid), 20.0))
                .child(
                    text(tool_name(s.lang, tid))
                        .font(font_sm())
                        .color(if on { ACCENT } else { TEXT })
                        .grow(1.0),
                ),
        );
    }
    box_el
}

/// `+` Add & Search Popover listing all 90+ tools with live filtering.
pub fn build_add_popover(s: &EditorState) -> El {
    let q = s.add_search.text.trim().to_lowercase();

    let search = text_input(&s.add_search, font_sm())
        .key("add-search")
        .label("Search all tools")
        .single_line()
        .w_full()
        .h(30.0)
        .px(8.0)
        .radius(6.0)
        .fill(BG)
        .border(1.0, LINE_2)
        .color(WHITE)
        .placeholder(pick(s.lang, "ძებნა ყველა ხელსაწყოში...", "Search all 90+ tools..."), TEXT_3)
        .on_edit(|st: &mut EditorState| &mut st.add_search);

    let mut scroll_col = col()
        .key("add-scroll")
        .w_full()
        .max_h(440.0)
        .gap(6.0)
        .scroll(ScrollSpec::default());

    for slot in TOOL_SLOTS {
        let matched: Vec<&'static str> = slot
            .items
            .iter()
            .copied()
            .filter(|&tid| {
                q.is_empty()
                    || tid.to_lowercase().contains(&q)
                    || tool_name(s.lang, tid).to_lowercase().contains(&q)
                    || group_name(s.lang, slot.id).to_lowercase().contains(&q)
            })
            .collect();
        if matched.is_empty() {
            continue;
        }
        scroll_col = scroll_col.child(
            text(group_name(s.lang, slot.id))
                .font(font_xs())
                .color(TEXT_3)
                .px(4.0),
        );
        let mut grid_row = row().w_full().flex_wrap().gap(3.0);
        for tid in matched {
            let on = s.tool == tid;
            grid_row = grid_row.child(
                row()
                    .key(format!("add-{tid}"))
                    .h(28.0)
                    .px(7.0)
                    .gap(6.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if on { ACCENT_SOFT } else { CARD })
                    .border(1.0, if on { ACCENT_BORDER } else { LINE })
                    .hover(HOVER)
                    .cursor(Cursor::Pointer)
                    .on_press(move |st: &mut EditorState| {
                        st.set_tool(tid);
                        st.add_popover_open = false;
                    })
                    .child(icon(tool_icon(tid), 18.0))
                    .child(
                        text(tool_name(s.lang, tid))
                            .font(font_xs())
                            .color(if on { ACCENT } else { TEXT }),
                    ),
            );
        }
        scroll_col = scroll_col.child(grid_row);
    }

    col()
        .key("add-popover")
        .anchored("rail-add", Side::Right, Align::Start, 6.0)
        .w(320.0)
        .padding(8.0)
        .gap(8.0)
        .radius(9.0)
        .fill(POPOVER)
        .border(1.0, LINE_2)
        .raise()
        .modal_tx(true, |st: &mut EditorState, tx| {
            tx.instant();
            st.add_popover_open = false;
        })
        .child(search)
        .child(scroll_col)
}
