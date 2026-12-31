#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod commands;
mod mcp;
mod storage;
mod track;

use commands::AppState;
use mcp::McpBridge;
use std::sync::Mutex;
use storage::Storage;
use tauri::Manager;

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

    let storage = Storage::open().expect("failed to initialize ThreadCreator storage");
    let mcp = McpBridge::init();

    let mcp_setup = mcp.clone();
    tauri::Builder::default()
        .manage(AppState {
            storage: Mutex::new(storage),
            mcp,
        })
        .setup(move |app| {
            mcp_setup.start(app.handle().clone());
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_bootstrap,
            commands::mcp_status,
            commands::mcp_connect,
            commands::mcp_ready,
            commands::mcp_reply,
            commands::autosave_track,
            commands::save_tabs,
            commands::save_prefs,
            commands::clear_recent_files,
            commands::open_track_dialog,
            commands::open_track_path,
            commands::save_track_dialog,
            commands::export_png_dialog,
            commands::import_keys_dialog,
            commands::export_keys_dialog,
            commands::pick_image_dialog,
            commands::export_ai_pack_dialog,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ThreadCreator");
}
