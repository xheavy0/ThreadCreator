#![allow(dead_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod blueprint;
mod catalog;
mod commands;
mod editor;
mod editor_tools;
mod gpu_renderer;
mod i18n;
mod icons;
mod keys;
mod mcp;
mod mcp_ops;
mod mesh3d;
mod presets;
mod road_draw;
mod road_geo;
mod road_hold;
mod road_ops;
mod storage;
mod strip;
mod tabs;
mod theme;
mod track;
mod ui;
mod viewport2d;

use editor::{ActiveModal, DockTab, EditorState, SettingsTab};
use gpu_renderer::SceneCompositor;
use i18n::Lang;
use mcp::McpBridge;
use road_ops::{Place, PointSide};
use rune::{App, AppSpec, Titlebar};
use std::sync::Arc;

const FONT_NOTO_SANS: &[u8] = include_bytes!("../assets/fonts/NotoSans.ttf");
const FONT_NOTO_GEORGIAN: &[u8] = include_bytes!("../assets/fonts/NotoSansGeorgian.ttf");
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn setup(st: &mut EditorState, waker: rune::Waker) {
    st.mcp.attach_waker(waker.clone());
    st.mcp.set_ui_ready(true);
    st.waker = Some(waker);
}

fn poll(st: &mut EditorState, now_sec: f64, tx: &mut rune::Tx) -> bool {
    st.poll(now_sec, tx)
}

fn on_key_down(st: &mut EditorState, ev: &rune::KeyEvent, tx: &mut rune::Tx) -> bool {
    st.on_key_down(ev, tx)
}

fn on_key_up(st: &mut EditorState, ev: &rune::KeyEvent, tx: &mut rune::Tx) -> bool {
    st.on_key_up(ev, tx)
}

fn on_focus(st: &mut EditorState, focused: bool, _tx: &mut rune::Tx) {
    if !focused {
        st.fly_keys.clear();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(first) = args.first().map(|s| s.as_str()) {
        if first == "--mcp-status" {
            let bridge = McpBridge::init();
            println!(
                "{}",
                serde_json::to_string_pretty(&bridge.state_payload()).unwrap_or_default()
            );
            return;
        }
        if first == "--mcp-connect" {
            let target = args.get(1).map(|s| s.as_str()).unwrap_or("all");
            let bridge = McpBridge::init();
            let keys: Vec<&str> = if target == "all" {
                vec!["claude", "codex", "antigravity"]
            } else {
                vec![target]
            };
            for key in keys {
                match mcp::connect_client(&bridge, key, true) {
                    Ok(_) => println!("Connected MCP client: {key}"),
                    Err(e) => eprintln!("Failed to connect {key}: {e}"),
                }
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&bridge.state_payload()).unwrap_or_default()
            );
            return;
        }
    }

    if !rune::is_headless() {
        let _ = rune::set_app_icon(APP_ICON_PNG);
    }

    let bridge = McpBridge::init();
    if !rune::is_headless() {
        bridge.start();
    }

    let spec = AppSpec::<EditorState> {
        min_size: Some((960.0, 600.0)),
        fonts: &[FONT_NOTO_SANS, FONT_NOTO_GEORGIAN],
        families: ("Noto Sans, Noto Sans Georgian", "ui-monospace"),
        setup: Some(setup),
        poll: Some(poll),
        scenes: &[
            ("start", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.toasts.clear();
            }),
            ("default", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                s.toasts.clear();
            }),
            ("coliseum", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                s.dock_tab = DockTab::Map;
                s.toasts.clear();
            }),
            ("2d", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                s.is_3d = false;
                s.fit_view();
                s.toasts.clear();
            }),
            ("quad", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                s.is_3d = true;
                s.quad_view = true;
                s.toasts.clear();
            }),
            ("ka", |s: &mut EditorState| {
                s.lang = Lang::Ka;
                s.load_preset("coliseum", "", None);
                s.toasts.clear();
            }),
            ("points", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                if let Some(rid) = s.doc().roads.first().map(|r| r.id) {
                    let n = s.doc().roads[0].pts.len();
                    s.point_edit_road = Some(rid);
                    s.psel = (2..6.min(n))
                        .map(|i| Place { r: rid, i, k: PointSide::Center })
                        .collect();
                }
                s.toasts.clear();
            }),
            ("tools", |s: &mut EditorState| {
                s.lang = Lang::Ka;
                editor_tools::show_tools(s);
            }),
            ("settings-general", |s: &mut EditorState| {
                s.lang = Lang::Ka;
                s.load_preset("coliseum", "", None);
                s.refresh_mcp_state();
                s.modal = ActiveModal::Settings(SettingsTab::General);
                s.toasts.clear();
            }),
            ("settings-keys", |s: &mut EditorState| {
                s.lang = Lang::Ka;
                s.load_preset("coliseum", "", None);
                s.refresh_mcp_state();
                s.modal = ActiveModal::Settings(SettingsTab::Keys);
                s.toasts.clear();
            }),
            ("settings-mcp", |s: &mut EditorState| {
                s.lang = Lang::Ka;
                s.load_preset("coliseum", "", None);
                s.refresh_mcp_state();
                s.modal = ActiveModal::Settings(SettingsTab::Mcp);
                s.toasts.clear();
            }),
            ("presets", |s: &mut EditorState| {
                s.lang = Lang::En;
                s.load_preset("coliseum", "", None);
                s.modal = ActiveModal::Presets;
                s.toasts.clear();
            }),
        ],
        ..AppSpec::without_init("ThreadCreator", (1480.0, 920.0), ui::view)
    };

    let init_bridge = Arc::clone(&bridge);
    App::new_with(spec, move || EditorState::new(init_bridge))
        .titlebar(Titlebar::new(36.0))
        .compositor(SceneCompositor::new())
        .on_key_capture(on_key_down)
        .on_key_up_capture(on_key_up)
        .on_focus(on_focus)
        .run();
}
