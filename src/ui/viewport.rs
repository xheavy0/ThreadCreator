//! Center Viewport & Elevation Profile Strip matching `docs/preview-main.png` 1-to-1:
//! - Full-bleed DX12 3D viewport (or 2x2 Quad View) + 2D/3D vector overlays
//! - Top-left `+ Cam Here` compact pill + saved camera bookmarks
//! - Slim 38px floating Vertical Gizmo Rail (`X` / `Y` / `Z` + World/Local, Snap, Symmetry, Overlays)
//! - Top-right Navigation Triad + `Perspective ▾` / `Ortho ▾` pill directly below it
//! - Bottom-right Vertical 7-button View Stack (`2D`, `+`, `−`, Pan, Ortho, Quad, Fit)
//! - Bottom draggable splitter + #111214 Elevation Profile Strip

use crate::editor::{ActiveModal, EditorState, SymMode, ViewportDrag};
use crate::gpu_renderer::{SLOT_MAIN, SLOT_QUAD_0, SLOT_QUAD_1, SLOT_QUAD_2, SLOT_QUAD_3, SLOT_VIEWFINDER};
use crate::i18n::pick;
use crate::icons::{
    UI_CAM_ADD, UI_EYE, UI_EYE_OFF, UI_FIT, UI_GLOBE, UI_LOCAL_CUBE, UI_MAGNET, UI_MINUS,
    UI_ORTHO, UI_PAN, UI_PLUS, UI_QUAD, UI_SYM,
};
use crate::mesh3d::CameraFrame;
use crate::road_ops::ObjRef;
use crate::theme::{
    rgb, rgba_u8, ACCENT, ACCENT_BORDER, ACCENT_INK, ACCENT_SOFT, AMBER,
    BG, BG_1, BG_2, CARD_2, CYAN, HOVER, LINE, LINE_2, LINE_3, TEXT, TEXT_2, TEXT_3, WHITE,
};
use crate::ui::{font_sm, font_title, font_xs, primary_btn, studio_btn};
use crate::viewport2d::{build_axes_triad, build_viewport_overlay, GizmoSpace, OverlayInput};
use rune::{
    canvas, col, effect, el, icon, row, text, Color, Cursor, El, Icon, Phase, PointerButton,
    TextStyle, Tx,
};
use std::f64::consts::PI;

pub fn build_center(s: &EditorState) -> El {
    if !s.tabs.has_open_tab() {
        return build_empty_workspace(s);
    }
    let mut center = col()
        .key("center-col")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(rgb(0x101316))
        .child(build_viewport(s));

    if s.show_profile {
        center = center
            .child(build_splitter())
            .child(build_elevation_strip(s));
    }
    center
}

fn build_empty_workspace(s: &EditorState) -> El {
    let lang = s.lang;
    let mut card = col()
        .key("empty-start-card")
        .w(440.0)
        .padding(28.0)
        .gap(16.0)
        .items_center()
        .radius(12.0)
        .fill(BG_1)
        .border(1.0, LINE_2);

    if let Some(px) = &s.logo_pixels {
        card = card.child(
            el().size(48.0, 48.0)
                .radius(11.0)
                .border(1.0, LINE_2)
                .pixels(px),
        );
    }

    card = card
        .child(
            col()
                .w_full()
                .gap(6.0)
                .items_center()
                .child(text("ThreadCreator").font(font_title()).color(TEXT))
                .child(
                    text(pick(
                        lang,
                        "გახსნილი რუკის პროექტი არ არის. შექმენი ახალი რუკა ან გახსენი არსებული ფაილი.",
                        "No map project is open. Create a new map or open an existing track file.",
                    ))
                    .font(font_sm())
                    .color(TEXT_3)
                    .align(rune::Align::Center)
                    .w_full()
                    .wrap(),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(primary_btn(
                    "empty-new-map",
                    pick(lang, "+ ახალი რუკა", "+ New Map"),
                    |st| st.modal = ActiveModal::NewMap,
                ))
                .child(studio_btn(
                    "empty-open",
                    pick(lang, "გახსნა...", "Open Track..."),
                    false,
                    |st| st.trigger_open_dialog(),
                ))
                .child(studio_btn(
                    "empty-presets",
                    pick(lang, "პრესეტები", "Presets"),
                    false,
                    |st| st.modal = ActiveModal::Presets,
                )),
        )
        .child(
            text(pick(
                lang,
                "Ctrl+N ახალი რუკა · Ctrl+O გახსნა · Ctrl+, პარამეტრები",
                "Ctrl+N New Map · Ctrl+O Open Track · Ctrl+, Settings",
            ))
            .font(font_xs())
            .color(TEXT_3),
        );

    el().key("center-empty")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .center()
        .fill(BG)
        .child(card)
}

fn build_viewport(s: &EditorState) -> El {
    let vw = (s.viewport_rect[2] as f64).max(320.0);
    let vh = (s.viewport_rect[3] as f64).max(200.0);
    let v2d = s.view_2d();

    let mut tmp_cache = s.cache.clone();
    let sbox = s.scene.scene_box(s.doc(), &mut tmp_cache);
    let cam = if s.is_3d {
        Some(CameraFrame::build(s.pose, vw, vh, sbox, s.scene.land.as_ref()))
    } else {
        None
    };
    let marquee = match &s.drag {
        Some(ViewportDrag::Marquee { x0, y0, x1, y1, .. }) => Some([*x0, *y0, *x1, *y1]),
        _ => None,
    };
    let (overlay_shape, labels) = if s.is_3d && s.quad_view {
        (rune::Shape::new(), Vec::new())
    } else {
        build_viewport_overlay(
            &mut tmp_cache,
            &OverlayInput {
                doc: s.doc(),
                scene: &s.scene,
                is_3d: s.is_3d,
                view2d: v2d,
                cam,
                pose: s.pose,
                selected: &s.selected,
                point_edit_road: s.point_edit_road,
                psel: &s.psel,
                welds: &s.welds_cache,
                hovered_place: s.hovered_place,
                show_grid: s.show_grid,
                show_labels: s.show_labels,
                show_secrets: s.show_secrets,
                gizmo_mode: s.gizmo_mode,
                gizmo_space: s.gizmo_space,
                gizmo_hover: s.gizmo_hover,
                gizmo_active: s.gizmo_active,
                marquee,
                ruler: s.ruler_pts,
                live_pts: &s.live_pts,
                live_tag: s.live_tag.as_deref(),
                time_sec: s.time_sec,
                active_cam_id: s.active_cam_id,
            },
        )
    };

    // Background 3D GPU layer (single viewport or 2x2 Quad View)
    let mut stage = el()
        .key("viewport-stage")
        .w_full()
        .grow(1.0)
        .min_h(160.0)
        .fill(rgb(0x101316))
        .clip_rounded(0.0)
        .on_layout(|st: &mut EditorState, r| {
            if r[2] >= 64.0 && r[3] >= 64.0 {
                st.viewport_rect = r;
            }
        });

    if s.is_3d {
        if s.quad_view {
            let pane = |slot: u32, key: &'static str, lbl: &'static str, lx: f32| {
                el().grow(1.0)
                    .h_full()
                    .border(1.0, rgb(0x07080a))
                    .child(effect(slot).key(key).w_full().h_full())
                    .child(
                        el().absolute(lx, 7.0)
                            .px(7.0)
                            .py(2.0)
                            .radius(5.0)
                            .fill(rgba_u8(13, 14, 17, 0.78))
                            .child(text(lbl).font(font_xs()).color(TEXT_2)),
                    )
            };
            let quad = col()
                .w_full()
                .h_full()
                .child(
                    row()
                        .w_full()
                        .grow(1.0)
                        .child(pane(SLOT_QUAD_0, "vp3d_0", "Perspective", 58.0))
                        .child(pane(SLOT_QUAD_1, "vp3d_1", "Top", 8.0)),
                )
                .child(
                    row()
                        .w_full()
                        .grow(1.0)
                        .child(pane(SLOT_QUAD_2, "vp3d_2", "Front", 8.0))
                        .child(pane(SLOT_QUAD_3, "vp3d_3", "Right", 8.0)),
                );
            stage = stage.child(quad);
        } else {
            stage = stage.child(effect(SLOT_MAIN).key("vp3d").w_full().h_full());
        }
    }

    // Interactive vector canvas overlay (2D map + 3D gizmos/points/links/VFX + pointer input)
    let vp_cursor = if s.pan_mode || s.fly_keys.contains("Space") {
        Cursor::Grab
    } else if s.tool == "sel" {
        Cursor::Default
    } else {
        Cursor::Crosshair
    };
    let interactive_canvas = canvas(overlay_shape)
        .key("vp-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .cursor(vp_cursor)
        .pointer_buttons([PointerButton::Secondary, PointerButton::Middle])
        .on_pointer_move_local(|st: &mut EditorState, ev, _| {
            st.on_viewport_hover(ev.x, ev.y);
        })
        .on_wheel(|st: &mut EditorState, ev, _| {
            st.on_viewport_wheel(ev.x, ev.y, ev.dy);
            true
        })
        .on_drag(|st: &mut EditorState, d, tx| {
            st.on_viewport_drag(
                d.phase,
                d.x,
                d.y,
                d.dx,
                d.dy,
                d.clicks,
                d.cancelled(),
                tx.button(),
                tx.mods(),
            );
        });
    stage = stage.child(interactive_canvas);

    // Floating 2D/3D World Labels (obsidian pills matching docs/preview-main.png)
    if s.show_labels && !s.quad_view {
        for (idx, lb) in labels.into_iter().take(48).enumerate() {
            let mut l = el()
                .key(format!("wlbl-{idx}"))
                .absolute((lb.x - 24.0).max(4.0), (lb.y - 10.0).max(4.0))
                .px(6.0)
                .py(2.0)
                .radius(4.0);
            if let Some(bg) = lb.bg {
                l = l.fill(bg).border(1.0, rgba_u8(255, 255, 255, 0.14));
            }
            l = l.child(text(lb.text).font(TextStyle::new(10.5, 600.0)).color(lb.color));
            stage = stage.child(l);
        }
    }

    // 1. Top-Left Camera Strip (`+ Cam Here` + camera pills)
    if !s.quad_view {
        stage = stage.child(build_camera_strip(s));
    }

    // 2. Left Floating Slim Vertical Gizmo Rail (X/Y/Z + World/Local, Snap, Symmetry, Eye)
    stage = stage.child(build_gizmo_rail(s));

    // 3. Active Camera Viewfinder PIP
    if let Some(cid) = s.active_cam_id {
        if !s.quad_view {
            stage = stage.child(build_camera_viewfinder(s, cid));
        }
    }

    // 4. Top-Right 3D Coordinate Axes Triad + `Perspective ▾` dropdown right below it
    if s.is_3d && !s.quad_view {
        stage = stage.child(build_triad_widget(s));
        stage = stage.child(build_persp_pill(s));
    }

    // 5. Bottom-Right Vertical 7-Button View Stack (`2D`, `+`, `−`, Pan, Ortho, Quad, Fit)
    stage = stage.child(build_view_stack(s));

    stage
}

/* ---- Top-Left Camera Strip (.cam-strip) ---- */

fn build_camera_strip(s: &EditorState) -> El {
    let lang = s.lang;
    let cams: Vec<(usize, u64, String)> = s
        .doc()
        .items
        .iter()
        .filter(|i| i.t == "cam_pin")
        .enumerate()
        .map(|(idx, i)| {
            (
                idx + 1,
                i.id,
                i.title.clone().unwrap_or_else(|| format!("Cam {}", idx + 1)),
            )
        })
        .collect();

    let mut strip = row()
        .key("cam-strip")
        .absolute(12.0, 12.0)
        .padding(3.0)
        .gap(3.0)
        .items_center()
        .radius(8.0)
        .fill(rgba_u8(17, 18, 20, 0.90))
        .border(1.0, LINE_2);

    strip = strip.child(
        row()
            .key("cam-add-here")
            .h(26.0)
            .px(8.0)
            .gap(5.0)
            .items_center()
            .radius(6.0)
            .hover(HOVER)
            .cursor(Cursor::Pointer)
            .on_press(|st: &mut EditorState| {
                st.add_camera_from_view();
            })
            .child(icon(&UI_CAM_ADD, 14.0).color(rgb(0x7dd3fc)))
            .child(
                text(pick(lang, "+ კამერა აქ", "+ Cam Here"))
                    .font(TextStyle::new(11.4, 580.0))
                    .color(rgb(0x7dd3fc)),
            ),
    );

    if !cams.is_empty() {
        strip = strip.child(el().w(1.0).h(16.0).mx(2.0).fill(LINE_2));
    }

    for (num, cid, title) in cams.into_iter().take(6) {
        let on = s.active_cam_id == Some(cid);
        strip = strip.child(
            row()
                .key(format!("cam-pill-{cid}"))
                .h(26.0)
                .px(7.0)
                .gap(5.0)
                .items_center()
                .radius(6.0)
                .fill(if on { rgba_u8(56, 189, 248, 0.22) } else { Color::TRANSPARENT })
                .border(1.0, if on { CYAN } else { Color::TRANSPARENT })
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(move |st: &mut EditorState| {
                    if st.active_cam_id == Some(cid) {
                        st.exit_camera_view();
                    } else {
                        st.jump_to_camera(cid);
                    }
                })
                .child(
                    el().min_w(16.0)
                        .h(16.0)
                        .px(3.0)
                        .center()
                        .radius(4.0)
                        .fill(if on { CYAN } else { rgba_u8(56, 189, 248, 0.18) })
                        .child(
                            text(format!("{num}"))
                                .font(TextStyle::new(10.0, 700.0))
                                .color(if on { BG } else { rgb(0x7dd3fc) }),
                        ),
                )
                .child(
                    text(title)
                        .font(TextStyle::new(11.2, 560.0))
                        .color(if on { rgb(0xe0f2fe) } else { TEXT_2 }),
                ),
        );
    }

    strip
}

/* ---- Slim Floating Vertical Gizmo Rail (#gizmo-bar.vertical — 38px wide) ---- */

fn build_gizmo_rail(s: &EditorState) -> El {
    let ax_btn = |key: &str, ch: char, col_fg: Color, col_bg: Color| {
        let on = s.axis_lock == Some(ch);
        el().key(key.to_string())
            .size(28.0, 24.0)
            .center()
            .radius(5.0)
            .fill(if on { col_bg } else { Color::TRANSPARENT })
            .hover(if on { col_bg } else { HOVER })
            .cursor(Cursor::Pointer)
            .on_press(move |st: &mut EditorState| {
                st.axis_lock = if st.axis_lock == Some(ch) { None } else { Some(ch) };
            })
            .child(
                text(ch.to_string())
                    .font(TextStyle::new(11.0, 780.0))
                    .color(if on { ACCENT_INK } else { col_fg }),
            )
    };

    let g_ico_btn = |key: &str, ic: &'static Icon, on: bool, badge: Option<&str>, f: fn(&mut EditorState)| {
        let mut b = el()
            .key(key.to_string())
            .size(28.0, 28.0)
            .center()
            .radius(6.0)
            .fill(if on { ACCENT_SOFT } else { Color::TRANSPARENT })
            .border(1.0, if on { ACCENT_BORDER } else { Color::TRANSPARENT })
            .hover(if on { ACCENT_SOFT } else { HOVER })
            .cursor(Cursor::Pointer)
            .on_press(f)
            .child(icon(ic, 15.0).color(if on { ACCENT } else { TEXT_2 }));
        if let Some(txt) = badge {
            b = b.child(
                el().absolute(15.0, -2.0)
                    .min_w(13.0)
                    .h(13.0)
                    .px(3.0)
                    .center()
                    .radius(7.0)
                    .fill(ACCENT)
                    .child(text(txt.to_string()).font(TextStyle::new(8.5, 800.0)).color(ACCENT_INK)),
            );
        }
        b
    };

    let sym_badge = match s.sym {
        SymMode::Off => None,
        SymMode::X => Some("X"),
        SymMode::Y => Some("Y"),
        SymMode::R4 => Some("4×"),
    };

    col()
        .key("gizmo-rail")
        .absolute(10.0, if s.quad_view { 38.0 } else { 54.0 })
        .w(38.0)
        .py(5.0)
        .px(4.0)
        .gap(3.0)
        .items_center()
        .radius(9.0)
        .fill(rgba_u8(17, 18, 20, 0.92))
        .border(1.0, LINE_2)
        .child(ax_btn("gz-x", 'X', rgb(0xff6b7a), rgb(0xff4d5e)))
        .child(ax_btn("gz-y", 'Y', TEXT, WHITE))
        .child(ax_btn("gz-z", 'Z', rgb(0x66b5ff), rgb(0x4da6ff)))
        .child(el().w(22.0).h(1.0).my(2.0).fill(LINE_2))
        .child(g_ico_btn(
            "gz-space",
            if s.gizmo_space == GizmoSpace::Local { &UI_LOCAL_CUBE } else { &UI_GLOBE },
            s.gizmo_space == GizmoSpace::Local,
            None,
            |st| {
                st.gizmo_space = match st.gizmo_space {
                    GizmoSpace::World => GizmoSpace::Local,
                    GizmoSpace::Local => GizmoSpace::World,
                };
            },
        ))
        .child(g_ico_btn("gz-snap", &UI_MAGNET, s.gizmo_snap, None, |st| {
            st.gizmo_snap = !st.gizmo_snap;
        }))
        .child(g_ico_btn("gz-sym", &UI_SYM, s.sym != SymMode::Off, sym_badge, |st| {
            st.sym = st.sym.next();
        }))
        .child(g_ico_btn(
            "gz-eye",
            if s.show_labels || s.show_grid { &UI_EYE } else { &UI_EYE_OFF },
            s.show_labels && s.show_grid,
            None,
            |st| {
                let next = !(st.show_labels && st.show_grid);
                st.show_labels = next;
                st.show_grid = next;
            },
        ))
}

/* ---- Active Camera Viewfinder PIP (.cam-lens) ---- */

fn build_camera_viewfinder(s: &EditorState, cid: u64) -> El {
    let title = s
        .doc()
        .item(cid)
        .and_then(|i| i.title.clone())
        .unwrap_or_else(|| format!("Camera #{cid}"));
    col()
        .key("cam-pip")
        .pin(Some(14.0), None, None, Some(14.0))
        .w(240.0)
        .h(168.0)
        .radius(6.0)
        .fill(BG_1)
        .border(1.5, CYAN)
        .clip_rounded(6.0)
        .child(
            row()
                .w_full()
                .h(24.0)
                .px(8.0)
                .items_center()
                .fill(rgba_u8(8, 12, 18, 0.88))
                .child(text(title).font(font_xs()).color(rgb(0xe0f2fe)).grow(1.0))
                .child(
                    el().key("pip-close")
                        .size(20.0, 20.0)
                        .center()
                        .radius(4.0)
                        .hover(HOVER)
                        .cursor(Cursor::Pointer)
                        .on_press(|st: &mut EditorState| st.exit_camera_view())
                        .child(text("×").font(font_xs()).color(rgb(0xbae6fd))),
                ),
        )
        .child(effect(SLOT_VIEWFINDER).key("vp3d_vf").w_full().grow(1.0))
}

/* ---- Top-Right 3D Axes Triad + Perspective Pill ---- */

fn build_triad_widget(s: &EditorState) -> El {
    let (shape, lbls) = build_axes_triad(s.pose);
    let mut box_el = el()
        .key("axes-triad")
        .pin(None, Some(12.0), Some(12.0), None)
        .size(84.0, 84.0)
        .cursor(Cursor::Pointer)
        .on_press(|st: &mut EditorState| {
            if st.pose.ortho < 0.5 {
                st.pose.yaw = -PI / 2.0;
                st.pose.pitch = 1.56;
                st.pose.ortho = 1.0;
            } else if st.pose.pitch > 1.0 {
                st.pose.yaw = -PI / 2.0;
                st.pose.pitch = 0.02;
            } else if st.pose.yaw.abs() > 0.5 {
                st.pose.yaw = 0.0;
                st.pose.pitch = 0.02;
            } else {
                st.pose.yaw = -PI / 2.0 + 0.36;
                st.pose.pitch = 0.78;
                st.pose.ortho = 0.0;
            }
        })
        .child(canvas(shape).w_full().h_full());
    for (x, y, txt, col) in lbls {
        box_el = box_el.child(
            text(txt)
                .font(TextStyle::new(9.5, 750.0))
                .color(col)
                .absolute(x - 3.5, y - 5.5),
        );
    }
    box_el
}

fn build_persp_pill(s: &EditorState) -> El {
    let label = if s.pose.ortho > 0.5 {
        if s.pose.pitch > 1.2 {
            pick(s.lang, "ზემოდან", "Top")
        } else if s.pose.yaw.abs() < 0.25 {
            pick(s.lang, "მარჯვნიდან", "Right")
        } else {
            pick(s.lang, "ორთო", "Ortho")
        }
    } else {
        pick(s.lang, "პერსპექტივა", "Perspective")
    };
    row()
        .key("vp-persp-pill")
        .pin(None, Some(102.0), Some(12.0), None)
        .min_w(84.0)
        .h(22.0)
        .px(8.0)
        .gap(4.0)
        .center()
        .radius(5.0)
        .fill(rgba_u8(13, 14, 17, 0.76))
        .border(1.0, rgba_u8(255, 255, 255, 0.06))
        .hover(CARD_2)
        .cursor(Cursor::Pointer)
        .on_press(|st: &mut EditorState| {
            st.pose.ortho = if st.pose.ortho > 0.5 { 0.0 } else { 1.0 };
        })
        .child(text(label).font(TextStyle::new(11.0, 560.0)).color(TEXT_2))
        .child(text("▾").font(TextStyle::new(8.5, 600.0)).color(TEXT_3))
}

/* ---- Bottom-Right Vertical 7-Button View Stack (#zoom — exact match to docs/preview-main.png) ---- */

fn build_view_stack(s: &EditorState) -> El {
    let z_ico = |key: &str, ic: &'static Icon, on: bool, f: fn(&mut EditorState)| {
        el().key(key.to_string())
            .size(30.0, 28.0)
            .center()
            .radius(5.0)
            .fill(if on { HOVER } else { Color::TRANSPARENT })
            .hover(HOVER)
            .cursor(Cursor::Pointer)
            .on_press(f)
            .child(icon(ic, 15.0).color(if on { ACCENT } else { TEXT_2 }))
    };

    col()
        .key("view-stack")
        .pin(None, None, Some(12.0), Some(12.0))
        .padding(3.0)
        .gap(2.0)
        .items_center()
        .radius(8.0)
        .fill(rgba_u8(17, 18, 20, 0.90))
        .border(1.0, LINE_2)
        .child(
            el().key("vs-3d")
                .size(30.0, 28.0)
                .center()
                .radius(5.0)
                .hover(HOVER)
                .cursor(Cursor::Pointer)
                .on_press(|st: &mut EditorState, tx: &mut Tx| {
                    tx.instant();
                    st.is_3d = !st.is_3d;
                    if !st.is_3d {
                        st.quad_view = false;
                    }
                })
                .child(
                    text(if s.is_3d { "2D" } else { "3D" })
                        .font(TextStyle::new(11.8, 720.0))
                        .color(ACCENT),
                ),
        )
        .child(z_ico("vs-zin", &UI_PLUS, false, |st| {
            st.pose.k = (st.pose.k * 1.25).clamp(0.12, 25.0);
        }))
        .child(z_ico("vs-zout", &UI_MINUS, false, |st| {
            st.pose.k = (st.pose.k / 1.25).clamp(0.12, 25.0);
        }))
        .child(z_ico("vs-pan", &UI_PAN, s.pan_mode, |st| {
            st.pan_mode = !st.pan_mode;
            if st.pan_mode {
                st.tool = "sel".to_string();
            }
        }))
        .child(z_ico("vs-ortho", &UI_ORTHO, s.pose.ortho > 0.5, |st| {
            st.pose.ortho = if st.pose.ortho > 0.5 { 0.0 } else { 1.0 };
        }))
        .child(z_ico("vs-quad", &UI_QUAD, s.quad_view, |st| {
            st.quad_view = !st.quad_view;
            if st.quad_view {
                st.is_3d = true;
            }
        }))
        .child(z_ico("vs-fit", &UI_FIT, false, |st| {
            st.fit_view();
        }))
}

/* ---- Draggable Elevation Strip Splitter (.prof-resizer) ---- */

fn build_splitter() -> El {
    el().key("profile-splitter")
        .w_full()
        .h(7.0)
        .center()
        .fill(BG_1)
        .border_sides([1.0, 0.0, 0.0, 0.0], LINE)
        .hover(CARD_2)
        .cursor(Cursor::ResizeNs)
        .on_drag(|st: &mut EditorState, d, _| match d.phase {
            Phase::Down => st.splitter_drag_h0 = Some(st.profile_h),
            Phase::Move => {
                if let Some(h0) = st.splitter_drag_h0 {
                    st.profile_h = (h0 - d.dy).clamp(72.0, 420.0);
                }
            }
            Phase::Up => st.splitter_drag_h0 = None,
        })
        .child(el().w(38.0).h(3.0).radius(2.0).fill(LINE_3))
}

/* ---- Bottom Elevation Profile Strip (#prof — exact match to docs/preview-main.png) ---- */

fn build_elevation_strip(s: &EditorState) -> El {
    let strip_w = if s.strip_rect[2] >= 80.0 {
        s.strip_rect[2] as f64
    } else {
        (s.viewport_rect[2] as f64).max(320.0)
    };
    let h = s.profile_h as f64;
    let active_road = s.active_road_id().and_then(|id| s.doc().road(id));

    let mut tmp_cache = s.cache.clone();
    let (shape, labels, readout) =
        s.strip.build_shape(active_road, &mut tmp_cache, &s.psel, strip_w, h, s.lang);

    let mut container = el()
        .key("elevation-strip")
        .w_full()
        .h(s.profile_h)
        .fill(BG_1)
        .clip_rounded(0.0)
        .on_layout(|st: &mut EditorState, r| {
            if r[2] >= 80.0 && r[3] >= 40.0 {
                st.strip_rect = r;
            }
        })
        .pointer_buttons([PointerButton::Secondary, PointerButton::Middle])
        .on_pointer_move_local(|st: &mut EditorState, ev, _| {
            if let Some(rid) = st.active_road_id() {
                let w = if st.strip_rect[2] >= 80.0 { st.strip_rect[2] as f64 } else { (st.viewport_rect[2] as f64).max(320.0) };
                let h = st.profile_h as f64;
                if let Some(r) = st.doc().road(rid).cloned() {
                    st.strip.compute_view(&r, &mut st.cache, w, h);
                }
                let mut doc = st.doc().clone();
                st.strip.on_pointer_move(
                    &mut doc,
                    &mut st.cache,
                    rid,
                    &mut st.psel,
                    ev.x as f64,
                    ev.y as f64,
                    false,
                );
            }
        })
        .on_wheel(|st: &mut EditorState, ev, _| {
            if let Some(rid) = st.active_road_id() {
                let w = if st.strip_rect[2] >= 80.0 { st.strip_rect[2] as f64 } else { (st.viewport_rect[2] as f64).max(320.0) };
                let h = st.profile_h as f64;
                if let Some(r) = st.doc().road(rid).cloned() {
                    st.strip.compute_view(&r, &mut st.cache, w, h);
                    st.strip.on_wheel(ev.x as f64, ev.dy as f64);
                }
            }
            true
        })
        .on_drag(|st: &mut EditorState, d, tx| {
            let Some(rid) = st.active_road_id() else { return };
            let w = if st.strip_rect[2] >= 80.0 { st.strip_rect[2] as f64 } else { (st.viewport_rect[2] as f64).max(320.0) };
            let h = st.profile_h as f64;
            if let Some(r) = st.doc().road(rid).cloned() {
                st.strip.compute_view(&r, &mut st.cache, w, h);
            }
            let mods = tx.mods();
            match d.phase {
                Phase::Down => {
                    let doc = st.doc().clone();
                    let middle = matches!(tx.button(), PointerButton::Middle | PointerButton::Secondary);
                    if st.strip.on_pointer_down(
                        &doc,
                        &mut st.cache,
                        rid,
                        &mut st.psel,
                        d.x as f64,
                        d.y as f64,
                        middle,
                        mods.shift,
                        mods.ctrl,
                        mods.alt,
                        st.zsoft_r,
                        st.esoft_r,
                    ) {
                        st.point_edit_road = Some(rid);
                        st.select_only(Some(ObjRef::Road(rid)));
                    }
                }
                Phase::Move => {
                    let mut doc = st.doc().clone();
                    if st.strip.on_pointer_move(
                        &mut doc,
                        &mut st.cache,
                        rid,
                        &mut st.psel,
                        d.x as f64,
                        d.y as f64,
                        mods.shift,
                    ) {
                        *st.doc_mut() = doc;
                        st.mark_dirty_all();
                    }
                }
                Phase::Up => {
                    if st.strip.on_pointer_up(&mut st.psel) {
                        st.commit();
                    }
                }
            }
        })
        .child(canvas(shape).w_full().h_full());

    // Render strip axis labels & title
    for (idx, lb) in labels.into_iter().enumerate() {
        let mut x = lb.x;
        if lb.align_right {
            x = (x - 36.0).max(4.0);
        } else if lb.align_center {
            x = (x - 16.0).max(4.0);
        }
        container = container.child(
            text(lb.text)
                .key(format!("slbl-{idx}"))
                .font(TextStyle::new(10.5, 500.0))
                .color(lb.color)
                .absolute(x, lb.y - 6.0),
        );
    }

    // Floating obsidian delta readout pill during arrow drag
    if let Some(ro) = readout {
        container = container.child(
            el().key("strip-readout")
                .absolute((ro.x - 42.0).max(8.0), (ro.y - 12.0).max(6.0))
                .px(8.0)
                .py(3.0)
                .radius(5.0)
                .fill(rgba_u8(13, 14, 16, 0.94))
                .border(1.0, ro.accent)
                .child(text(ro.text).font(TextStyle::new(11.0, 700.0)).color(ro.accent)),
        );
    }

    // Left selected-points toolbar (.prof-one) when points are selected
    if !s.psel.is_empty() {
        container = container.child(
            row()
                .key("strip-one")
                .absolute(48.0, 5.0)
                .h(24.0)
                .px(6.0)
                .gap(4.0)
                .items_center()
                .radius(6.0)
                .fill(rgba_u8(22, 23, 26, 0.96))
                .border(1.0, ACCENT_BORDER)
                .child(
                    el().px(5.0)
                        .h(18.0)
                        .center()
                        .radius(4.0)
                        .fill(ACCENT_SOFT)
                        .child(
                            text(format!("{} pts", s.psel.len()))
                                .font(TextStyle::new(10.5, 700.0))
                                .color(AMBER),
                        ),
                )
                .child(strip_small_btn("sp-dz-dec", "−1m", |st| st.nudge_selected_points_z(-1.0)))
                .child(strip_small_btn("sp-dz-inc", "+1m", |st| st.nudge_selected_points_z(1.0)))
                .child(strip_small_btn("sp-clr", "×", |st| st.psel.clear())),
        );
    }

    // Right inline strip controls (.prof-bar) matching docs/preview-main.png
    let lang = s.lang;
    let strip_bar = row()
        .key("strip-bar")
        .pin(None, Some(5.0), Some(10.0), None)
        .h(24.0)
        .px(6.0)
        .gap(5.0)
        .items_center()
        .radius(6.0)
        .fill(rgba_u8(17, 18, 20, 0.94))
        .child(text(pick(lang, "წერტილი ყოველ", "Point every")).font(font_xs()).color(TEXT_3))
        .child(strip_small_btn("sp-st10", "10 m", |st| st.run_point_op("step10")))
        .child(strip_small_btn("sp-st5", "5 m", |st| st.run_point_op("step5")))
        .child(text(pick(lang, "დარბილება", "Falloff")).font(font_xs()).color(TEXT_3))
        .child(
            row()
                .h(20.0)
                .radius(4.0)
                .fill(BG)
                .border(1.0, LINE_2)
                .items_center()
                .child(
                    el().key("sp-zf-dec")
                        .size(16.0, 18.0)
                        .center()
                        .hover(HOVER)
                        .cursor(Cursor::Pointer)
                        .on_press(|st: &mut EditorState| st.zsoft_r = (st.zsoft_r - 5.0).max(0.0))
                        .child(text("−").font(font_xs()).color(TEXT_2)),
                )
                .child(
                    el().min_w(26.0)
                        .px(3.0)
                        .center()
                        .child(text(format!("{:.0}", s.zsoft_r)).font(font_xs()).color(TEXT)),
                )
                .child(
                    el().key("sp-zf-inc")
                        .size(16.0, 18.0)
                        .center()
                        .hover(HOVER)
                        .cursor(Cursor::Pointer)
                        .on_press(|st: &mut EditorState| st.zsoft_r = (st.zsoft_r + 5.0).min(200.0))
                        .child(text("+").font(font_xs()).color(TEXT_2)),
                ),
        )
        .child(strip_small_btn("sp-soft", pick(lang, "დარბილება", "Soften"), |st| st.run_point_op("soft_z")))
        .child(strip_small_btn("sp-reset", "1:1", |st| {
            st.strip.zoom = 1.0;
            st.strip.s0 = 0.0;
        }));

    container.child(strip_bar)
}

fn strip_small_btn(key: &str, label: &str, f: fn(&mut EditorState)) -> El {
    el().key(key.to_string())
        .h(20.0)
        .px(7.0)
        .center()
        .radius(4.0)
        .fill(BG_2)
        .border(1.0, LINE_2)
        .hover(HOVER)
        .cursor(Cursor::Pointer)
        .on_press(f)
        .child(text(label.to_string()).font(font_xs()).color(TEXT_2))
}
