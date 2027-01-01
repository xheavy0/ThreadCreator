//! Studio Modals: Presets Gallery, New Map, Enlarged Fixed-Size Settings Window
//! (General / Keyboard Shortcuts / MCP AI Agents), AI Reference Pack, Help, and Unsaved Close.

use crate::editor::{ActiveModal, EditorState, SettingsTab};
use crate::i18n::{pick, preset_cards, Lang};
use crate::icons::{LOGO_ANTIGRAVITY, LOGO_CLAUDE, LOGO_CODEX, UI_CLOSE};
use crate::keys::combo_display;
use crate::theme::{
    rgba_u8, ACCENT, ACCENT_BORDER, ACCENT_INK, ACCENT_SOFT, AMBER, BG, BG_1, BG_2, CARD, CARD_2,
    CYAN, ERR_BG, ERR_BORDER, ERR_TXT, HOVER, LINE, LINE_2, LINE_3, OK, TEXT, TEXT_2, TEXT_3,
    WARN, WHITE,
};
use crate::track::MapSize;
use crate::ui::{font_bold, font_md, font_sm, font_title, font_xs, primary_btn, studio_btn};
use rune::{col, el, icon, row, text, text_input, Color, Cursor, El, ScrollSpec, TextStyle, Tx};

pub fn build_modal(s: &EditorState) -> El {
    let raw_card = match &s.modal {
        ActiveModal::None => return el(),
        ActiveModal::Presets => build_presets_modal(s),
        ActiveModal::NewMap => build_new_map_modal(s),
        ActiveModal::Settings(tab) => build_settings_modal(s, *tab),
        ActiveModal::AiPack => build_ai_pack_modal(s),
        ActiveModal::Help | ActiveModal::Note => build_help_modal(s),
        ActiveModal::UnsavedClose(idx) => build_unsaved_close_modal(s, *idx),
    };

    // Place `.modal(true, ...)` directly on the dialog card (NOT on the full-screen backdrop)
    // so clicking anywhere on the dimmed backdrop outside the dialog cleanly dismisses it!
    // Disable modal Escape dismissal while actively capturing a key rebind so Escape cancels rebind first.
    let card = raw_card
        .modal_tx(true, |st: &mut EditorState, tx| {
            tx.instant();
            st.modal = ActiveModal::None;
            st.rebind_action = None;
        })
        .modal_escape_dismiss(s.rebind_action.is_none());

    el().key("modal-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(rgba_u8(5, 6, 8, 0.72))
        .raise()
        .child(card)
}

fn modal_header(title: &str, subtitle: Option<&str>) -> El {
    let mut left = row().grow(1.0).min_w(0.0).gap(10.0).items_center().child(
        text(title.to_string())
            .font(TextStyle::new(15.0, 660.0))
            .color(TEXT),
    );
    if let Some(sub) = subtitle {
        left = left.child(
            el().px(7.0)
                .py(2.0)
                .radius(5.0)
                .fill(BG_2)
                .border(1.0, LINE_2)
                .child(text(sub.to_string()).font(font_xs()).color(TEXT_3)),
        );
    }

    row()
        .w_full()
        .h(48.0)
        .px(18.0)
        .items_center()
        .fill(BG_1)
        .border_sides([0.0, 0.0, 1.0, 0.0], LINE)
        .child(left)
        .child(
            el().key("modal-x")
                .size(28.0, 28.0)
                .center()
                .radius(6.0)
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(|st: &mut EditorState, tx: &mut Tx| {
                    tx.instant();
                    st.modal = ActiveModal::None;
                    st.rebind_action = None;
                })
                .child(icon(&UI_CLOSE, 15.0).color(TEXT_2)),
        )
}

fn modal_shell(key: &str, title: &str, w: f32, body: El) -> El {
    col()
        .key(key.to_string())
        .w(w)
        .max_h(640.0)
        .radius(10.0)
        .fill(BG_1)
        .border(1.0, LINE_2)
        .clip_rounded(10.0)
        .child(modal_header(title, None))
        .child(body)
}

/* ---- 1. Presets Gallery ---- */

fn build_presets_modal(s: &EditorState) -> El {
    let lang = s.lang;
    let cards = preset_cards(lang);

    let mut list = col()
        .key("presets-scroll")
        .w_full()
        .max_h(540.0)
        .padding(16.0)
        .gap(8.0)
        .scroll(ScrollSpec::default());
    for (id, badge, title, desc) in cards {
        list = list.child(
            row()
                .key(format!("preset-{id}"))
                .w_full()
                .padding(12.0)
                .gap(12.0)
                .items_center()
                .radius(8.0)
                .fill(CARD)
                .border(1.0, LINE_2)
                .hover(CARD_2)
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                    tx.instant();
                    st.load_preset(id, "", None);
                })
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(4.0)
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(text(title).font(font_bold()).color(TEXT))
                                .child(
                                    el().px(6.0)
                                        .py(2.0)
                                        .radius(4.0)
                                        .fill(BG)
                                        .border(1.0, LINE_2)
                                        .child(text(badge).font(font_xs()).color(ACCENT)),
                                ),
                        )
                        .child(text(desc).font(font_xs()).color(TEXT_3).wrap()),
                )
                .child(text("→").font(font_title()).color(TEXT_2)),
        );
    }
    modal_shell("modal-presets", pick(lang, "რუკის პრესეტები", "Presets Gallery"), 640.0, list)
}

/* ---- 2. New Map Modal ---- */

fn build_new_map_modal(s: &EditorState) -> El {
    let lang = s.lang;
    let body = col()
        .w_full()
        .padding(18.0)
        .gap(10.0)
        .child(text(pick(lang, "რუკის სახელი", "Map Name")).font(font_xs()).color(TEXT_3))
        .child(
            text_input(&s.new_map_name, font_md())
                .key("nm-name")
                .label("Map name")
                .single_line()
                .w_full()
                .h(32.0)
                .px(10.0)
                .radius(6.0)
                .fill(BG)
                .border(1.0, LINE_2)
                .color(TEXT)
                .on_edit(|st: &mut EditorState| &mut st.new_map_name),
        )
        .child(text(pick(lang, "რეჟიმი", "Mode")).font(font_xs()).color(TEXT_3))
        .child(
            row()
                .gap(6.0)
                .child(studio_btn("nm-racing", "Racing", s.new_map_mode == "racing", |st| st.new_map_mode = "racing".into()))
                .child(studio_btn("nm-arena", "Arena", s.new_map_mode == "arena", |st| st.new_map_mode = "arena".into()))
                .child(studio_btn("nm-hybrid", "Hybrid", s.new_map_mode == "hybrid", |st| st.new_map_mode = "hybrid".into())),
        )
        .child(text(pick(lang, "რუკის ზომა (მეტრი)", "Map Size (meters)")).font(font_xs()).color(TEXT_3))
        .child(
            row()
                .gap(6.0)
                .child(studio_btn("nm-300", "300×300", false, |st| { st.new_map_w = rune::TextEdit::new("300"); st.new_map_h = rune::TextEdit::new("300"); }))
                .child(studio_btn("nm-600", "600×600", false, |st| { st.new_map_w = rune::TextEdit::new("600"); st.new_map_h = rune::TextEdit::new("600"); }))
                .child(studio_btn("nm-1000", "1000×1000", false, |st| { st.new_map_w = rune::TextEdit::new("1000"); st.new_map_h = rune::TextEdit::new("1000"); }))
                .child(studio_btn("nm-2000", "2000×2000", false, |st| { st.new_map_w = rune::TextEdit::new("2000"); st.new_map_h = rune::TextEdit::new("2000"); })),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    text_input(&s.new_map_w, font_sm())
                        .key("nm-w")
                        .label("Map width")
                        .single_line()
                        .grow(1.0)
                        .h(30.0)
                        .px(9.0)
                        .radius(6.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .on_edit(|st: &mut EditorState| &mut st.new_map_w),
                )
                .child(text("×").font(font_md()).color(TEXT_3))
                .child(
                    text_input(&s.new_map_h, font_sm())
                        .key("nm-h")
                        .label("Map height")
                        .single_line()
                        .grow(1.0)
                        .h(30.0)
                        .px(9.0)
                        .radius(6.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .on_edit(|st: &mut EditorState| &mut st.new_map_h),
                ),
        )
        .child(
            row()
                .w_full()
                .pt(10.0)
                .gap(8.0)
                .items_center()
                .child(el().grow(1.0))
                .child(studio_btn("nm-cancel", pick(lang, "გაუქმება", "Cancel"), false, |st| {
                    st.modal = ActiveModal::None;
                }))
                .child(primary_btn("nm-create", pick(lang, "შექმნა", "Create Map"), |st| {
                    let raw_name = st.new_map_name.text.trim().to_string();
                    let name = if raw_name.is_empty() {
                        st.tabs.free_name("Untitled Map")
                    } else {
                        raw_name
                    };
                    let w = st.new_map_w.text.trim().parse::<f64>().unwrap_or(600.0).clamp(40.0, 4000.0);
                    let h = st.new_map_h.text.trim().parse::<f64>().unwrap_or(600.0).clamp(40.0, 4000.0);
                    let mut doc = crate::track::TrackDoc::blank(name.clone(), &st.new_map_mode);
                    doc.size = Some(MapSize { w, h });
                    st.open_new_tab(doc, None, true);
                    st.modal = ActiveModal::None;
                    st.toast("ok", name);
                })),
        );
    modal_shell("modal-newmap", pick(lang, "ახალი რუკა", "New Map"), 460.0, body)
}

/* ---- 3. Enlarged Fixed-Size Settings Window (900 × 620 — NEVER shrinks or jumps across tabs) ---- */

fn settings_card(title: &str, content: El) -> El {
    col()
        .w_full()
        .radius(8.0)
        .fill(CARD)
        .border(1.0, LINE_2)
        .child(
            el().w_full()
                .px(14.0)
                .py(9.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], LINE)
                .child(
                    text(title.to_string())
                        .font(TextStyle::new(11.6, 660.0))
                        .color(TEXT_2),
                ),
        )
        .child(col().w_full().padding(14.0).gap(10.0).child(content))
}

fn toggle_row(
    key: &str,
    title: &str,
    desc: &str,
    on: bool,
    on_toggle: impl Fn(&mut EditorState) + 'static,
) -> El {
    row()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title.to_string()).font(font_sm()).color(TEXT))
                .child(text(desc.to_string()).font(font_xs()).color(TEXT_3).wrap()),
        )
        .child(
            row()
                .key(key.to_string())
                .w(44.0)
                .h(24.0)
                .px(3.0)
                .items_center()
                .radius(12.0)
                .fill(if on { ACCENT } else { BG })
                .border(1.0, if on { ACCENT } else { LINE_3 })
                .cursor(Cursor::Pointer)
                .on_press(on_toggle)
                .child(if on { el().grow(1.0) } else { el().w(0.0) })
                .child(
                    el().size(16.0, 16.0)
                        .radius(8.0)
                        .fill(if on { ACCENT_INK } else { TEXT_3 }),
                ),
        )
}

fn key_group_title(lang: Lang, grp: &str) -> &'static str {
    match grp {
        "mouse" => pick(lang, "მაუსის ნავიგაცია", "Mouse Navigation"),
        "view" => pick(lang, "ხედი და კამერა", "View & Camera"),
        "edit" => pick(lang, "რედაქტირება", "Editing"),
        "files" => pick(lang, "ფაილები და ჩანართები", "Files & Tabs"),
        "add" => pick(lang, "დამატება და გიზმო", "Add & Gizmos"),
        "tools" => pick(lang, "სწრაფი ხელსაწყოები", "Quick Tools"),
        "points" => pick(lang, "წერტილების რედაქტირება", "Point Edit Mode"),
        "fly" => pick(lang, "3D ფრენის კამერა", "3D Fly Camera"),
        _ => pick(lang, "სხვა", "Other"),
    }
}

fn build_settings_modal(s: &EditorState, tab: SettingsTab) -> El {
    let lang = s.lang;

    // Live MCP summary for the sidebar badge
    let clients = s
        .mcp_state
        .get("clients")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let total_clients = clients.len().max(3);
    let connected_clients = clients
        .iter()
        .filter(|c| c.get("connected").and_then(|v| v.as_bool()).unwrap_or(false))
        .count();
    let mcp_running = s
        .mcp_state
        .get("running")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let custom_keys_cnt = s.keys.own.len();

    let tab_subtitle = match tab {
        SettingsTab::General => pick(lang, "ძირითადი", "General"),
        SettingsTab::Keys => pick(lang, "კლავიატურა", "Keyboard Shortcuts"),
        SettingsTab::Mcp => pick(lang, "MCP AI აგენტები", "MCP AI Agents"),
    };

    // Left Navigation Sidebar (fixed 224px wide, full modal body height)
    let nav_item = |key: &str,
                    label: &str,
                    active: bool,
                    badge: Option<(String, Color, Color)>,
                    target: SettingsTab| {
        let mut r = row()
            .key(key.to_string())
            .w_full()
            .h(36.0)
            .px(10.0)
            .gap(8.0)
            .items_center()
            .radius(7.0)
            .fill(if active { ACCENT_SOFT } else { Color::TRANSPARENT })
            .border(1.0, if active { ACCENT_BORDER } else { Color::TRANSPARENT })
            .hover(if active { ACCENT_SOFT } else { HOVER })
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                tx.instant();
                st.rebind_action = None;
                if target == SettingsTab::Mcp {
                    st.refresh_mcp_state();
                }
                st.modal = ActiveModal::Settings(target);
            })
            .child(
                el().w(3.0)
                    .h(16.0)
                    .radius(2.0)
                    .fill(if active { ACCENT } else { Color::TRANSPARENT }),
            )
            .child(
                text(label.to_string())
                    .font(if active { font_bold() } else { font_sm() })
                    .color(if active { TEXT } else { TEXT_2 })
                    .grow(1.0),
            );
        if let Some((txt, fg, bg)) = badge {
            r = r.child(
                el().px(6.0)
                    .py(2.0)
                    .radius(9.0)
                    .fill(bg)
                    .child(text(txt).font(TextStyle::new(10.0, 700.0)).color(fg)),
            );
        }
        r
    };

    let keys_badge = (custom_keys_cnt > 0).then(|| {
        (format!("{custom_keys_cnt}"), AMBER, rgba_u8(245, 196, 81, 0.16))
    });
    let mcp_badge = Some((
        format!("{connected_clients}/{total_clients}"),
        if connected_clients > 0 { OK } else { TEXT_3 },
        if connected_clients > 0 {
            rgba_u8(71, 217, 140, 0.16)
        } else {
            BG_2
        },
    ));

    let sidebar = col()
        .key("set-sidebar")
        .w(224.0)
        .min_w(224.0)
        .h_full()
        .padding(12.0)
        .gap(4.0)
        .fill(BG)
        .border_sides([0.0, 1.0, 0.0, 0.0], LINE)
        .child(
            text(pick(lang, "კატეგორიები", "CATEGORIES"))
                .font(TextStyle::new(10.0, 700.0))
                .color(TEXT_3)
                .px(10.0)
                .pb(4.0),
        )
        .child(nav_item(
            "set-gen",
            pick(lang, "ძირითადი", "General"),
            tab == SettingsTab::General,
            None,
            SettingsTab::General,
        ))
        .child(nav_item(
            "set-keys",
            pick(lang, "კლავიატურა", "Shortcuts"),
            tab == SettingsTab::Keys,
            keys_badge,
            SettingsTab::Keys,
        ))
        .child(nav_item(
            "set-mcp",
            pick(lang, "MCP AI აგენტები", "MCP AI Agents"),
            tab == SettingsTab::Mcp,
            mcp_badge,
            SettingsTab::Mcp,
        ))
        .child(el().grow(1.0))
        .child(
            col()
                .w_full()
                .padding(10.0)
                .gap(4.0)
                .radius(7.0)
                .fill(BG_1)
                .border(1.0, LINE)
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .items_center()
                        .child(
                            el().size(7.0, 7.0)
                                .radius(4.0)
                                .fill(if mcp_running { OK } else { TEXT_3 }),
                        )
                        .child(
                            text("ThreadCreator")
                                .font(TextStyle::new(11.5, 650.0))
                                .color(TEXT),
                        ),
                )
                .child(
                    text("Native Rust + Rune DX12")
                        .font(TextStyle::new(10.5, 500.0))
                        .color(TEXT_3),
                )
                .child(
                    text(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .font(TextStyle::new(10.2, 500.0))
                        .color(TEXT_3),
                ),
        );

    // Right Content Pane (always occupies the exact remaining 676 × 520 area!)
    let right_pane = match tab {
        SettingsTab::General => {
            let lang_card = settings_card(
                pick(lang, "ინტერფეისის ენა", "Interface Language"),
                row()
                    .w_full()
                    .gap(12.0)
                    .items_center()
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(
                                text(pick(lang, "აპლიკაციის ენა", "Display Language"))
                                    .font(font_sm())
                                    .color(TEXT),
                            )
                            .child(
                                text(pick(
                                    lang,
                                    "მყისიერად ცვლის ყველა მენიუს, ხელსაწყოსა და მალსახმობის წარწერას.",
                                    "Switches all menus, tools, inspector panels, and shortcut labels immediately.",
                                ))
                                .font(font_xs())
                                .color(TEXT_3)
                                .wrap(),
                            ),
                    )
                    .child(
                        row()
                            .padding(3.0)
                            .gap(3.0)
                            .radius(7.0)
                            .fill(BG)
                            .border(1.0, LINE_2)
                            .child(
                                el().key("lang-en")
                                    .h(28.0)
                                    .px(12.0)
                                    .center()
                                    .radius(5.0)
                                    .fill(if !lang.is_ka() { ACCENT } else { Color::TRANSPARENT })
                                    .hover(if !lang.is_ka() { ACCENT } else { HOVER })
                                    .cursor(Cursor::Pointer)
                                    .on_press(|st: &mut EditorState, tx: &mut Tx| {
                                        tx.instant();
                                        st.lang = Lang::En;
                                        st.lang_explicit = true;
                                        st.persist_prefs();
                                    })
                                    .child(
                                        text("English")
                                            .font(font_bold())
                                            .color(if !lang.is_ka() { ACCENT_INK } else { TEXT_2 }),
                                    ),
                            )
                            .child(
                                el().key("lang-ka")
                                    .h(28.0)
                                    .px(12.0)
                                    .center()
                                    .radius(5.0)
                                    .fill(if lang.is_ka() { ACCENT } else { Color::TRANSPARENT })
                                    .hover(if lang.is_ka() { ACCENT } else { HOVER })
                                    .cursor(Cursor::Pointer)
                                    .on_press(|st: &mut EditorState, tx: &mut Tx| {
                                        tx.instant();
                                        st.lang = Lang::Ka;
                                        st.lang_explicit = true;
                                        st.persist_prefs();
                                    })
                                    .child(
                                        text("ქართული")
                                            .font(font_bold())
                                            .color(if lang.is_ka() { ACCENT_INK } else { TEXT_2 }),
                                    ),
                            ),
                    ),
            );

            let display_card = settings_card(
                pick(lang, "ხედი და 3D ოვერლეები", "Viewport & 3D Overlays"),
                col()
                    .w_full()
                    .gap(12.0)
                    .child(toggle_row(
                        "opt-g",
                        pick(lang, "3D ბადე და ღერძები", "3D Grid & Coordinate Axes"),
                        pick(lang, "საორიენტაციო ბადე და X/Y ღერძები 2D/3D ვიუპორტში.", "Reference ground grid and origin X/Y axes in 2D and 3D views."),
                        s.show_grid,
                        |st| {
                            st.show_grid = !st.show_grid;
                            st.persist_prefs();
                        },
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-l",
                        pick(lang, "წარწერები, ზონები და პინები", "World Labels, Zones & Pins"),
                        pick(lang, "აჩვენებს კამერების, შენიშვნებისა და ზონების მცურავ სათაურებს.", "Displays floating labels for zones, camera bookmarks, and prompt pins."),
                        s.show_labels,
                        |st| {
                            st.show_labels = !st.show_labels;
                            st.persist_prefs();
                        },
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-slp",
                        pick(lang, "დახრილობის სითბური რუკა", "Road Slope Heatmap"),
                        pick(lang, "აფერადებს გზების დახრილობას სიმძიმის მიხედვით.", "Colors road surface slopes by grade steepness for racing flow analysis."),
                        s.show_slope,
                        |st| {
                            st.show_slope = !st.show_slope;
                            st.scene.mark_mesh_dirty();
                            st.persist_prefs();
                        },
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-s",
                        pick(lang, "საიდუმლო ობიექტების ჩვენება", "Reveal Hidden Easter Eggs"),
                        pick(lang, "გამოაჩენს დამალულ საიდუმლო ნივთებს რედაქტორში.", "Shows hidden secret items and easter eggs inside the editor viewport."),
                        s.show_secrets,
                        |st| {
                            st.show_secrets = !st.show_secrets;
                            st.scene.mark_mesh_dirty();
                            st.persist_prefs();
                        },
                    )),
            );

            let panels_card = settings_card(
                pick(lang, "სამუშაო სივრცის პანელები", "Workspace Panels"),
                col()
                    .w_full()
                    .gap(12.0)
                    .child(toggle_row(
                        "opt-p-left",
                        pick(lang, "მარცხენა ხელსაწყოების ზოლი", "Left Tool Rail"),
                        pick(lang, "გამოაჩენს ან დამალავს ხელსაწყოების პანელს.", "Shows or hides the left-side tool palette."),
                        s.show_toolbar,
                        |st| st.show_toolbar = !st.show_toolbar,
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-p-cols",
                        pick(lang, "ორსვეტიანი ხელსაწყოების ზოლი", "Two-Column Tool Rail"),
                        pick(lang, "აფართოებს მარცხენა ზოლს 2 სვეტზე სწრაფი წვდომისთვის.", "Expands the left tool rail into a compact two-column grid."),
                        s.two_col_tools,
                        |st| st.two_col_tools = !st.two_col_tools,
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-p-prof",
                        pick(lang, "სიმაღლის პროფილის ზოლი", "Elevation Profile Strip"),
                        pick(lang, "ქვედა ინტერაქტიული Z-პროფილი არჩეული გზისთვის.", "Bottom interactive elevation curve strip for the active road."),
                        s.show_profile,
                        |st| st.show_profile = !st.show_profile,
                    ))
                    .child(el().w_full().h(1.0).fill(LINE))
                    .child(toggle_row(
                        "opt-p-dock",
                        pick(lang, "მარჯვენა ინსპექტორი და სცენა", "Right Scene & Properties Dock"),
                        pick(lang, "სცენის იერარქია, თვისებები და რუკის პარამეტრები.", "Scene outliner hierarchy, attribute manager, and map environment tab."),
                        s.show_dock,
                        |st| st.show_dock = !st.show_dock,
                    )),
            );

            col()
                .key("set-page-general")
                .grow(1.0)
                .h_full()
                .min_w(0.0)
                .min_h(0.0)
                .padding(18.0)
                .gap(14.0)
                .scroll(ScrollSpec::default())
                .child(lang_card)
                .child(display_card)
                .child(panels_card)
        }

        SettingsTab::Keys => {
            let q = s.key_search_edit.text.trim().to_lowercase();

            let mut header_col = col()
                .w_full()
                .px(18.0)
                .pt(14.0)
                .pb(10.0)
                .gap(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], LINE)
                .child(
                    text_input(&s.key_search_edit, font_sm())
                        .key("key-search")
                        .label("Filter shortcuts")
                        .single_line()
                        .w_full()
                        .h(32.0)
                        .px(10.0)
                        .radius(6.0)
                        .fill(BG)
                        .border(1.0, LINE_2)
                        .color(TEXT)
                        .placeholder(
                            pick(lang, "მოძებნე მოქმედება ან ღილაკი...", "Search actions, groups, or keys..."),
                            TEXT_3,
                        )
                        .on_edit(|st: &mut EditorState| &mut st.key_search_edit),
                )
                .child(
                    text(pick(
                        lang,
                        "დააკლიკე ღილაკზე ახალი კომბინაციის დასანიშნად (Esc — გაუქმება). ფიზიკური კლავიშები მუშაობს როგორც ქართულ, ისე ინგლისურ განლაგებაზე.",
                        "Click any shortcut badge to rebind (press Esc to cancel). Physical key codes work identically on Georgian and English layouts.",
                    ))
                    .font(font_xs())
                    .color(TEXT_3)
                    .wrap(),
                );

            if let Some(rep) = &s.keys.last_import {
                let summary = if lang.is_ka() {
                    format!(
                        "იმპორტი ({}): შეიცვალა {} · შეცდომა {}",
                        rep.file_name,
                        rep.changed.len(),
                        rep.bad.len()
                    )
                } else {
                    format!(
                        "Imported ({}): {} updated · {} skipped",
                        rep.file_name,
                        rep.changed.len(),
                        rep.bad.len()
                    )
                };
                header_col = header_col.child(
                    row()
                        .w_full()
                        .px(10.0)
                        .py(6.0)
                        .gap(8.0)
                        .items_center()
                        .radius(6.0)
                        .fill(BG)
                        .border(1.0, if rep.bad.is_empty() { OK } else { WARN })
                        .child(text(summary).font(font_xs()).color(TEXT).grow(1.0))
                        .child(studio_btn("k-undo-imp", pick(lang, "გაუქმება", "Undo Import"), false, |st| {
                            st.keys.undo_import();
                            st.persist_prefs();
                        })),
                );
            }

            let mut list = col()
                .key("set-keys-list")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(18.0)
                .py(12.0)
                .gap(4.0)
                .scroll(ScrollSpec::default());

            let mut last_group = "";
            for act in &s.keys.actions {
                let lbl = act.label(lang);
                let combos_raw = s.keys.list(&act.id);
                let disp_list: Vec<String> = combos_raw.iter().map(|c| combo_display(c, lang)).collect();
                let disp_joined = disp_list.join(", ");
                if !q.is_empty()
                    && !lbl.to_lowercase().contains(&q)
                    && !act.id.to_lowercase().contains(&q)
                    && !act.group.to_lowercase().contains(&q)
                    && !disp_joined.to_lowercase().contains(&q)
                {
                    continue;
                }
                if act.group != last_group {
                    last_group = act.group;
                    list = list.child(
                        el().w_full()
                            .pt(if list_has_group_pad(act.group) { 8.0 } else { 0.0 })
                            .pb(3.0)
                            .child(
                                text(key_group_title(lang, act.group))
                                    .font(TextStyle::new(11.0, 700.0))
                                    .color(TEXT_3),
                            ),
                    );
                }

                let aid = act.id.clone();
                let aid_reset = act.id.clone();
                let is_rebinding = s.rebind_action.as_deref() == Some(&act.id);
                let is_custom = s.keys.own.contains_key(&act.id);

                let mut row_el = row()
                    .key(format!("kb-{}", act.id))
                    .w_full()
                    .h(34.0)
                    .px(10.0)
                    .gap(8.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if is_rebinding { rgba_u8(245, 196, 81, 0.12) } else { CARD })
                    .border(1.0, if is_rebinding { AMBER } else { LINE })
                    .child(
                        row()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(8.0)
                            .items_center()
                            .child(text(lbl.to_string()).font(font_sm()).color(TEXT))
                            .child(text(act.id.clone()).font(TextStyle::new(10.2, 500.0)).color(TEXT_3)),
                    )
                    .child(
                        el().key(format!("kb-btn-{}", act.id))
                            .min_w(90.0)
                            .h(24.0)
                            .px(10.0)
                            .center()
                            .radius(5.0)
                            .fill(if is_rebinding { AMBER } else { BG })
                            .border(
                                1.0,
                                if is_rebinding {
                                    WHITE
                                } else if is_custom {
                                    ACCENT_BORDER
                                } else {
                                    LINE_2
                                },
                            )
                            .hover(if is_rebinding { AMBER } else { HOVER })
                            .cursor(Cursor::Pointer)
                            .on_press(move |st: &mut EditorState| {
                                st.rebind_action = if st.rebind_action.as_deref() == Some(&aid) {
                                    None
                                } else {
                                    Some(aid.clone())
                                };
                            })
                            .child(
                                text(if is_rebinding {
                                    pick(lang, "დააჭირეთ ღილაკს...", "Press key...").to_string()
                                } else if disp_joined.is_empty() {
                                    "—".to_string()
                                } else {
                                    disp_joined
                                })
                                .font(TextStyle::new(11.0, 620.0))
                                .color(if is_rebinding { ACCENT_INK } else if is_custom { ACCENT } else { TEXT }),
                            ),
                    );

                if is_custom {
                    row_el = row_el.child(
                        el().key(format!("kb-rst-{}", act.id))
                            .size(24.0, 24.0)
                            .center()
                            .radius(5.0)
                            .fill(BG_2)
                            .border(1.0, LINE_2)
                            .hover(HOVER)
                            .cursor(Cursor::Pointer)
                            .on_press(move |st: &mut EditorState| {
                                st.keys.reset_action(&aid_reset);
                                st.persist_prefs();
                            })
                            .child(text("↺").font(font_xs()).color(TEXT_2)),
                    );
                }

                list = list.child(row_el);
            }

            col()
                .key("set-page-keys")
                .grow(1.0)
                .h_full()
                .min_w(0.0)
                .min_h(0.0)
                .child(header_col)
                .child(list)
        }

        SettingsTab::Mcp => {
            let port = s.mcp_state.get("port").and_then(|v| v.as_u64()).unwrap_or(37210);
            let url = format!("http://127.0.0.1:{port}");
            let node_found = s.mcp_state.get("nodeFound").and_then(|v| v.as_bool()).unwrap_or(false);
            let sessions = s
                .mcp_state
                .get("sessions")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            let status_banner = row()
                .w_full()
                .padding(14.0)
                .gap(12.0)
                .items_center()
                .radius(8.0)
                .fill(BG)
                .border(1.0, if mcp_running { OK } else { WARN })
                .child(
                    el().size(10.0, 10.0)
                        .radius(5.0)
                        .fill(if mcp_running { OK } else { WARN }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(format!("Local MCP Bridge · {url}"))
                                .font(font_bold())
                                .color(TEXT),
                        )
                        .child(
                            text(pick(
                                lang,
                                "15 MCP ინსტრუმენტი მზადაა AI აგენტებისთვის (რუკის აგება, რედაქტირება, სქრინშოთი).",
                                "15 MCP tools ready for live AI level design, editing, and DX12 viewport snapshots.",
                            ))
                            .font(font_xs())
                            .color(TEXT_3)
                            .wrap(),
                        ),
                )
                .child(
                    el().px(8.0)
                        .py(3.0)
                        .radius(5.0)
                        .fill(if node_found { rgba_u8(71, 217, 140, 0.14) } else { ERR_BG })
                        .border(1.0, if node_found { rgba_u8(71, 217, 140, 0.35) } else { ERR_BORDER })
                        .child(
                            text(if node_found { "Node.js OK" } else { "Node.js Missing" })
                                .font(TextStyle::new(10.5, 650.0))
                                .color(if node_found { OK } else { ERR_TXT }),
                        ),
                );

            let mut c_list = col().w_full().gap(10.0);
            for c in clients {
                let key_str = c.get("key").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let found = c.get("found").and_then(|v| v.as_bool()).unwrap_or(false);
                let connected = c.get("connected").and_then(|v| v.as_bool()).unwrap_or(false);
                let has_skill = c.get("skill").and_then(|v| v.as_bool()).unwrap_or(false);
                let cfg_path = c.get("configPath").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let (k_static, provider_logo): (&'static str, &'static rune::Icon) =
                    match key_str.as_str() {
                        "claude" => ("claude", &LOGO_CLAUDE),
                        "codex" => ("codex", &LOGO_CODEX),
                        _ => ("antigravity", &LOGO_ANTIGRAVITY),
                    };

                let action_btn = if connected {
                    studio_btn(
                        format!("mcp-btn-{key_str}"),
                        pick(lang, "გათიშვა", "Disconnect"),
                        false,
                        move |st| st.trigger_mcp_connect(k_static, false),
                    )
                } else {
                    primary_btn(
                        format!("mcp-btn-{key_str}"),
                        pick(lang, "დაკავშირება", "Connect"),
                        move |st| st.trigger_mcp_connect(k_static, true),
                    )
                };

                let mut badges = row().gap(6.0).items_center();
                if connected {
                    badges = badges.child(
                        el().px(6.0)
                            .py(1.0)
                            .radius(4.0)
                            .fill(rgba_u8(71, 217, 140, 0.14))
                            .child(
                                text(pick(lang, "დაკავშირებულია", "Connected"))
                                    .font(TextStyle::new(10.0, 680.0))
                                    .color(OK),
                            ),
                    );
                } else if found {
                    badges = badges.child(
                        el().px(6.0)
                            .py(1.0)
                            .radius(4.0)
                            .fill(BG_2)
                            .child(
                                text(pick(lang, "ნაპოვნია", "Detected"))
                                    .font(TextStyle::new(10.0, 620.0))
                                    .color(TEXT_2),
                            ),
                    );
                }
                if has_skill {
                    badges = badges.child(
                        el().px(6.0)
                            .py(1.0)
                            .radius(4.0)
                            .fill(rgba_u8(56, 189, 248, 0.14))
                            .child(text("SKILL.md").font(TextStyle::new(10.0, 650.0)).color(CYAN)),
                    );
                }

                c_list = c_list.child(
                    row()
                        .key(format!("mcp-cli-{key_str}"))
                        .w_full()
                        .padding(12.0)
                        .gap(12.0)
                        .items_center()
                        .radius(8.0)
                        .fill(CARD)
                        .border(1.0, if connected { rgba_u8(71, 217, 140, 0.48) } else { LINE_2 })
                        .child(
                            el().size(38.0, 38.0)
                                .center()
                                .radius(8.0)
                                .fill(BG)
                                .border(1.0, LINE_2)
                                .child(icon(provider_logo, 22.0)),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(4.0)
                                .child(
                                    row()
                                        .gap(8.0)
                                        .items_center()
                                        .child(text(name).font(font_bold()).color(TEXT))
                                        .child(badges),
                                )
                                .child(text(cfg_path).font(font_xs()).color(TEXT_3).wrap()),
                        )
                        .child(action_btn),
                );
            }

            let sessions_card = if sessions.is_empty() {
                settings_card(
                    pick(lang, "აქტიური AI სესიები", "Active AI Sessions"),
                    text(pick(
                        lang,
                        "ამჟამად არცერთი AI აგენტი არ არის დაკავშირებული. დაუკავშირე ზემოთ მოცემული კლიენტები და გახსენი საუბარი აგენტთან.",
                        "No live AI sessions connected right now. Connect one of the agents above and call any `threadtrack` MCP tool.",
                    ))
                    .font(font_xs())
                    .color(TEXT_3)
                    .wrap(),
                )
            } else {
                let mut sc = col().w_full().gap(6.0);
                for sess in sessions {
                    let cli = sess.get("client").and_then(|v| v.as_str()).unwrap_or("MCP Client");
                    let cwd = sess.get("cwd").and_then(|v| v.as_str()).unwrap_or("");
                    let calls = sess.get("calls").and_then(|v| v.as_u64()).unwrap_or(0);
                    sc = sc.child(
                        row()
                            .w_full()
                            .px(10.0)
                            .py(7.0)
                            .gap(8.0)
                            .items_center()
                            .radius(6.0)
                            .fill(BG)
                            .border(1.0, LINE)
                            .child(el().size(7.0, 7.0).radius(4.0).fill(OK))
                            .child(text(cli.to_string()).font(font_bold()).color(TEXT))
                            .child(text(cwd.to_string()).font(font_xs()).color(TEXT_3).grow(1.0))
                            .child(text(format!("{calls} calls")).font(font_xs()).color(CYAN)),
                    );
                }
                settings_card(pick(lang, "აქტიური AI სესიები", "Active AI Sessions"), sc)
            };

            col()
                .key("set-page-mcp")
                .grow(1.0)
                .h_full()
                .min_w(0.0)
                .min_h(0.0)
                .padding(18.0)
                .gap(14.0)
                .scroll(ScrollSpec::default())
                .child(status_banner)
                .child(c_list)
                .child(sessions_card)
        }
    };

    // Persistent Footer Bar (always 52px tall across EVERY tab)
    let mut footer = row()
        .key("set-footer")
        .w_full()
        .h(52.0)
        .px(18.0)
        .gap(8.0)
        .items_center()
        .fill(BG)
        .border_sides([1.0, 0.0, 0.0, 0.0], LINE);

    match tab {
        SettingsTab::General => {
            footer = footer.child(studio_btn(
                "set-gen-reset",
                pick(lang, "ნაგულისხმევი ჩვენება", "Reset Display Defaults"),
                false,
                |st| {
                    st.show_grid = true;
                    st.show_labels = true;
                    st.show_slope = false;
                    st.show_secrets = true;
                    st.show_toolbar = true;
                    st.show_profile = true;
                    st.show_dock = true;
                    st.scene.mark_mesh_dirty();
                    st.persist_prefs();
                },
            ));
        }
        SettingsTab::Keys => {
            footer = footer
                .child(studio_btn("k-imp", pick(lang, "სკრიპტის იმპორტი...", "Import Script..."), false, |st| {
                    st.trigger_import_keys();
                }))
                .child(studio_btn("k-exp", pick(lang, "სკრიპტის ექსპორტი...", "Export Script..."), false, |st| {
                    st.trigger_export_keys();
                }))
                .child(studio_btn("k-rst", pick(lang, "ყველას განულება", "Reset All"), false, |st| {
                    st.keys.reset_all();
                    st.persist_prefs();
                    st.toast("info", pick(st.lang, "მალსახმობები განულდა", "Shortcuts reset to defaults"));
                }));
        }
        SettingsTab::Mcp => {
            footer = footer
                .child(studio_btn("mcp-ref", pick(lang, "განახლება", "Refresh"), false, |st| {
                    st.refresh_mcp_state();
                }))
                .child(studio_btn("mcp-all", pick(lang, "ყველას დაკავშირება", "Connect All"), false, |st| {
                    st.trigger_mcp_connect_all();
                }));
        }
    }

    footer = footer
        .child(el().grow(1.0))
        .child(
            el().key("set-done")
                .h(26.0)
                .px(11.0)
                .center()
                .radius(6.0)
                .fill(ACCENT)
                .border(1.0, ACCENT)
                .hover(WHITE)
                .cursor(Cursor::Pointer)
                .on_press(|st: &mut EditorState, tx: &mut Tx| {
                    tx.instant();
                    st.modal = ActiveModal::None;
                    st.rebind_action = None;
                })
                .child(text(pick(lang, "დახურვა", "Done")).font(font_bold()).color(ACCENT_INK)),
        );

    // STRICTLY LOCKED 900 × 620 studio window: identical exact size across EVERY tab!
    col()
        .key("modal-settings")
        .w(900.0)
        .min_w(900.0)
        .max_w(900.0)
        .h(620.0)
        .min_h(620.0)
        .max_h(620.0)
        .radius(10.0)
        .fill(BG_1)
        .border(1.0, LINE_2)
        .clip_rounded(10.0)
        .child(modal_header(pick(lang, "პარამეტრები", "Settings"), Some(tab_subtitle)))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(sidebar)
                .child(right_pane),
        )
        .child(footer)
}

fn list_has_group_pad(grp: &str) -> bool {
    grp != "mouse"
}

/* ---- 4. AI Reference Pack Modal ---- */

fn build_ai_pack_modal(s: &EditorState) -> El {
    let lang = s.lang;
    let cams = s.doc().items.iter().filter(|i| i.t == "cam_pin").count();
    let body = col()
        .w_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            text(pick(
                lang,
                "ექსპორტზე გავა სრული AI დიზაინ-პაკეტი ერთ საქაღალდეში: BLUEPRINT.md, greybox.obj (3D მეში), track.json და სუფთა DX12 PNG რენდერები (Hero 3D + 2D Top-Down + ყველა Camera View).",
                "Exports a complete AI Blueprint folder: BLUEPRINT.md spatial spec, greybox.obj 3D mesh, track.json source, and crisp DX12 PNG renders (Hero 3D + Top-Down + every Camera Bookmark).",
            ))
            .font(font_sm())
            .color(TEXT_2)
            .wrap(),
        )
        .child(
            el().w_full()
                .padding(12.0)
                .radius(7.0)
                .fill(BG)
                .border(1.0, LINE_2)
                .child(
                    text(format!(
                        "• BLUEPRINT.md\n• greybox.obj\n• track.json\n• hero_3d.png & topdown_2d.png\n• {cams} camera bookmark shot(s)"
                    ))
                    .font(font_xs())
                    .color(CYAN),
                ),
        )
        .child(
            row()
                .w_full()
                .pt(6.0)
                .gap(8.0)
                .items_center()
                .child(el().grow(1.0))
                .child(studio_btn("ai-cancel", pick(lang, "გაუქმება", "Cancel"), false, |st| st.modal = ActiveModal::None))
                .child(primary_btn("ai-go", pick(lang, "საქაღალდის ექსპორტი...", "Export AI Pack Folder..."), |st| {
                    st.trigger_export_ai_pack();
                })),
        );
    modal_shell("modal-aipack", "AI Reference Pack & 3D Greybox", 520.0, body)
}

/* ---- 5. Help Modal ---- */

fn build_help_modal(s: &EditorState) -> El {
    let lang = s.lang;
    let lines = [
        ("Shift+LMB / MMB / RMB", pick(lang, "3D ორბიტა / 2D პანი", "3D Orbit / 2D Pan")),
        ("Space+LMB / Alt+LMB", pick(lang, "კამერის გაწევა (Pan)", "Camera Pan")),
        ("RMB + WASD / EQ", pick(lang, "თავისუფალი ფრენა 3D-ში", "Free Fly Camera in 3D")),
        ("Scroll Wheel", pick(lang, "ზუმი კურსორისკენ (რუკა / პროფილი)", "Zoom to Cursor (Viewport / Strip)")),
        ("Double-Click Road / Tab", pick(lang, "გზის წერტილების რედაქტირება", "Toggle Road Point Edit Mode")),
        ("X / Y / Z", pick(lang, "ღერძზე ფიქსაცია გადატანისას", "Axis Lock While Dragging")),
        ("M / U / C", pick(lang, "შეერთება / გახსნა / ჩაჭრა", "Merge / Unmerge / Cut Road")),
        ("Numpad 7 / 1 / 3 / 5", pick(lang, "ზედა / წინა / მარჯვენა / ორთო", "Top / Front / Right / Ortho")),
        ("Ctrl+Z / Ctrl+Y", pick(lang, "უკან / წინ", "Undo / Redo")),
        ("Ctrl+C / Ctrl+V / Ctrl+D", pick(lang, "კოპირება / ჩასმა / დუბლირება", "Copy / Paste / Duplicate")),
        ("Ctrl+Alt+LMB", pick(lang, "ასლის გაწევა (გზებისაც)", "Drag a Copy (Roads Too)")),
        ("←↑→↓", pick(lang, "მონიშნულის გადაწევა 1 მ (Shift: 5 მ)", "Move Selection by 1 m (Shift: 5 m)")),
        ("Shift+Point", pick(lang, "გზის გასწორება ორ წერტილს შორის", "Straighten Road Between Two Points")),
        ("Enter / Esc", pick(lang, "კუთხიანი გზის დასრულება / გაუქმება", "Finish / Cancel Angled Road")),
        ("F", pick(lang, "რუკის ცენტრირება", "Fit Map to Viewport")),
    ];
    let mut body = col().w_full().padding(18.0).gap(6.0);
    for (k, desc) in lines {
        body = body.child(
            row()
                .w_full()
                .h(26.0)
                .px(8.0)
                .items_center()
                .radius(5.0)
                .fill(CARD)
                .child(text(k).font(font_bold()).color(ACCENT).w(188.0))
                .child(text(desc).font(font_sm()).color(TEXT_2)),
        );
    }
    modal_shell("modal-help", pick(lang, "დახმარება და მალსახმობები", "Help & Shortcuts"), 540.0, body)
}

/* ---- 6. Unsaved Close Prompt ---- */

fn build_unsaved_close_modal(s: &EditorState, tab_idx: usize) -> El {
    let lang = s.lang;
    let body = col()
        .w_full()
        .padding(18.0)
        .gap(14.0)
        .child(
            text(pick(
                lang,
                "პროექტში არის შეუნახავი ცვლილებები. მაინც დავხუროთ ჩანართი?",
                "This tab has unsaved changes. Close anyway?",
            ))
            .font(font_sm())
            .color(TEXT_2)
            .wrap(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(el().grow(1.0))
                .child(studio_btn("uc-cancel", pick(lang, "გაუქმება", "Cancel"), false, |st| st.modal = ActiveModal::None))
                .child(
                    el().key("uc-drop")
                        .h(26.0)
                        .px(11.0)
                        .center()
                        .radius(6.0)
                        .fill(ERR_BG)
                        .border(1.0, ERR_BORDER)
                        .hover(rgba_u8(255, 107, 107, 0.24))
                        .cursor(Cursor::Pointer)
                        .on_press(move |st: &mut EditorState, tx: &mut Tx| {
                            tx.instant();
                            st.force_close_tab(tab_idx);
                        })
                        .child(text(pick(lang, "დახურვა შეუნახავად", "Discard & Close")).font(font_bold()).color(ERR_TXT)),
                )
                .child(primary_btn(
                    "uc-save-close",
                    pick(lang, "შენახვა და დახურვა", "Save & Close"),
                    move |st: &mut EditorState| {
                        st.save_and_close_tab(tab_idx);
                    },
                )),
        );
    modal_shell("modal-unsaved", pick(lang, "შეუნახავი ცვლილებები", "Unsaved Changes"), 480.0, body)
}
