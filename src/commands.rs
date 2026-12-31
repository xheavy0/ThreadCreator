use crate::mcp::{connect_client, McpBridge, McpStatePayload};
use crate::storage::{atomic_write, AppPrefs, Storage};
use crate::track::{validate_and_normalize, TrackSummary};
use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::State;

pub const DEFAULT_TRACK_JSON: &str = include_str!("../data/default_track.json");

pub struct AppState {
    pub storage: Mutex<Storage>,
    pub mcp: Arc<McpBridge>,
}

#[derive(Debug, Serialize)]
pub struct BootstrapPayload {
    pub prefs: AppPrefs,
    pub autosave: Option<String>,
    /// True when the restored autosave is identical to the last opened file on disk.
    pub autosave_matches_file: bool,
    pub default_track: String,
    /// The other open projects, as the editor wrote them.
    pub tabs: Option<String>,
    pub mcp: McpStatePayload,
}

#[derive(Debug, Serialize)]
pub struct OpenedTrack {
    pub path: String,
    pub file_name: String,
    pub doc_json: String,
    pub summary: TrackSummary,
    pub recent_files: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SavedFile {
    pub path: String,
    pub file_name: String,
    pub recent_files: Vec<String>,
}

#[tauri::command]
pub fn load_bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    // The page starts (again): it does not listen for MCP requests yet.
    state.mcp.set_ui_ready(false);
    let prefs = storage.load_prefs();
    let autosave = storage.load_autosave().and_then(|raw| {
        validate_and_normalize(&raw)
            .ok()
            .map(|(normalized, _)| normalized)
    });
    let autosave_matches_file = match (&autosave, &prefs.last_file) {
        (Some(current), Some(path)) => fs::read_to_string(path)
            .ok()
            .and_then(|raw| validate_and_normalize(&raw).ok())
            .is_some_and(|(on_disk, _)| on_disk == *current),
        _ => false,
    };
    Ok(BootstrapPayload {
        prefs,
        autosave,
        autosave_matches_file,
        default_track: DEFAULT_TRACK_JSON.to_string(),
        tabs: storage.load_tabs(),
        mcp: state.mcp.state_payload(),
    })
}

#[tauri::command]
pub fn mcp_status(state: State<'_, AppState>) -> McpStatePayload {
    state.mcp.state_payload()
}

#[tauri::command]
pub async fn mcp_connect(
    state: State<'_, AppState>,
    key: String,
    enable: bool,
) -> Result<McpStatePayload, String> {
    let bridge = Arc::clone(&state.mcp);
    tauri::async_runtime::spawn_blocking(move || connect_client(&bridge, &key, enable))
        .await
        .map_err(|e| e.to_string())?
}

/// The editor listens for MCP requests from now on.
#[tauri::command]
pub fn mcp_ready(state: State<'_, AppState>) {
    state.mcp.set_ui_ready(true);
}

#[tauri::command]
pub fn mcp_reply(
    state: State<'_, AppState>,
    id: u64,
    ok: bool,
    result: Option<Value>,
    error: Option<String>,
) {
    let outcome = if ok {
        Ok(result.unwrap_or(Value::Null))
    } else {
        Err(error.unwrap_or_else(|| "MCP operation failed in UI".into()))
    };
    state.mcp.complete(id, outcome);
}

#[tauri::command]
pub fn autosave_track(state: State<'_, AppState>, doc_json: String) -> Result<(), String> {
    let (normalized, _) = validate_and_normalize(&doc_json)?;
    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    storage.save_autosave(&normalized)
}

#[tauri::command]
pub fn save_tabs(state: State<'_, AppState>, tabs_json: String) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(&tabs_json).map_err(|e| format!("Bad tabs: {e}"))?;
    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    storage.save_tabs(&tabs_json)
}

#[tauri::command]
pub fn save_prefs(state: State<'_, AppState>, prefs: AppPrefs) -> Result<(), String> {
    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    storage.save_prefs(&prefs)
}

#[tauri::command]
pub fn clear_recent_files(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    let prefs = storage.clear_recent()?;
    Ok(prefs.recent_files)
}

#[tauri::command]
pub async fn open_track_dialog(
    state: State<'_, AppState>,
    lang: String,
) -> Result<Option<OpenedTrack>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "ტრასის გახსნა"
    } else {
        "Open Track"
    };
    let filter_name = if is_ka {
        "ტრასის ფაილი (JSON)"
    } else {
        "Track File (JSON)"
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, &["json"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(path) = picked else {
        return Ok(None);
    };

    open_track_from_path(&state, path).map(Some)
}

#[tauri::command]
pub fn open_track_path(state: State<'_, AppState>, path: String) -> Result<OpenedTrack, String> {
    open_track_from_path(&state, PathBuf::from(path))
}

fn open_track_from_path(
    state: &State<'_, AppState>,
    path: PathBuf,
) -> Result<OpenedTrack, String> {
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))?;
    let (doc_json, summary) = validate_and_normalize(&raw)?;
    let path_str = path.to_string_lossy().to_string();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.clone());

    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    let prefs = storage.push_recent(&path_str)?;
    let _ = storage.save_autosave(&doc_json);

    Ok(OpenedTrack {
        path: path_str,
        file_name,
        doc_json,
        summary,
        recent_files: prefs.recent_files,
    })
}

#[tauri::command]
pub async fn save_track_dialog(
    state: State<'_, AppState>,
    doc_json: String,
    suggested_name: String,
    current_path: Option<String>,
    save_as: bool,
    lang: String,
) -> Result<Option<SavedFile>, String> {
    let (normalized, _) = validate_and_normalize(&doc_json)?;

    let target_path = if !save_as {
        current_path.map(PathBuf::from)
    } else {
        None
    };

    let path = match target_path {
        Some(p) => p,
        None => {
            let is_ka = lang == "ka";
            let title = if is_ka {
                "ტრასის შენახვა"
            } else {
                "Save Track"
            };
            let filter_name = if is_ka {
                "ტრასის ფაილი (JSON)"
            } else {
                "Track File (JSON)"
            };
            let file_name = if suggested_name.ends_with(".json") {
                suggested_name
            } else {
                format!("{suggested_name}.json")
            };

            let picked = tauri::async_runtime::spawn_blocking(move || {
                rfd::FileDialog::new()
                    .set_title(title)
                    .set_file_name(&file_name)
                    .add_filter(filter_name, &["json"])
                    .save_file()
            })
            .await
            .map_err(|e| e.to_string())?;

            let Some(p) = picked else {
                return Ok(None);
            };
            p
        }
    };

    atomic_write(&path, normalized.as_bytes())?;

    let path_str = path.to_string_lossy().to_string();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.clone());

    let storage = state.storage.lock().map_err(|_| "Storage lock poisoned")?;
    let prefs = storage.push_recent(&path_str)?;
    let _ = storage.save_autosave(&normalized);

    Ok(Some(SavedFile {
        path: path_str,
        file_name,
        recent_files: prefs.recent_files,
    }))
}

#[tauri::command]
pub async fn export_png_dialog(
    png_base64: String,
    suggested_name: String,
    lang: String,
) -> Result<Option<String>, String> {
    let raw_b64 = png_base64
        .strip_prefix("data:image/png;base64,")
        .unwrap_or(&png_base64);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(raw_b64)
        .map_err(|e| format!("Invalid PNG payload: {e}"))?;

    let is_ka = lang == "ka";
    let title = if is_ka {
        "სურათად შენახვა (PNG)"
    } else {
        "Export PNG Image"
    };
    let filter_name = if is_ka {
        "PNG სურათი"
    } else {
        "PNG Image"
    };
    let file_name = if suggested_name.ends_with(".png") {
        suggested_name
    } else {
        format!("{suggested_name}.png")
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(&file_name)
            .add_filter(filter_name, &["png"])
            .save_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(path) = picked else {
        return Ok(None);
    };

    atomic_write(&path, &bytes)?;
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    Ok(Some(file_name))
}

#[derive(Debug, Serialize)]
pub struct KeyScript {
    pub name: String,
    /// None when the file is too large to be a key script.
    pub text: Option<String>,
}

const KEY_SCRIPT_MAX: u64 = 256 * 1024;

#[tauri::command]
pub async fn import_keys_dialog(lang: String) -> Result<Option<KeyScript>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "კლავიშების სკრიპტის იმპორტი"
    } else {
        "Import Key Script"
    };
    let filter_name = if is_ka {
        "კლავიშების სკრიპტი"
    } else {
        "Key Script"
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, &["txt", "keys", "cfg", "ini", "json"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    picked.map(|path| read_key_script(&path)).transpose()
}

fn read_key_script(path: &Path) -> Result<KeyScript, String> {
    let fail = |e: std::io::Error| format!("Failed to read file: {e}");
    let text = if fs::metadata(path).map_err(fail)?.len() > KEY_SCRIPT_MAX {
        None
    } else {
        Some(String::from_utf8_lossy(&fs::read(path).map_err(fail)?).into_owned())
    };
    Ok(KeyScript {
        name: path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        text,
    })
}

#[tauri::command]
pub async fn export_keys_dialog(text: String, lang: String) -> Result<Option<String>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "კლავიშების სკრიპტის შენახვა"
    } else {
        "Export Key Script"
    };
    let filter_name = if is_ka {
        "კლავიშების სკრიპტი (TXT)"
    } else {
        "Key Script (TXT)"
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .set_file_name("threadcreator-keys.txt")
            .add_filter(filter_name, &["txt"])
            .save_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(path) = picked else {
        return Ok(None);
    };

    atomic_write(&path, text.as_bytes())?;
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    Ok(Some(file_name))
}

#[derive(Debug, Serialize)]
pub struct PickedImage {
    pub path: String,
    pub file_name: String,
    pub data_url: String,
}

#[tauri::command]
pub async fn pick_image_dialog(lang: String) -> Result<Option<PickedImage>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "რეფერენს სურათის არჩევა"
    } else {
        "Select Reference Image"
    };
    let filter_name = if is_ka {
        "სურათები (PNG, JPG, WebP)"
    } else {
        "Images (PNG, JPG, WebP)"
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, &["png", "jpg", "jpeg", "webp"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(path) = picked else {
        return Ok(None);
    };

    let bytes = fs::read(&path).map_err(|e| format!("Failed to read image: {e}"))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };
    let data_url = if bytes.len() <= 2_500_000 {
        format!(
            "data:{mime};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&bytes)
        )
    } else {
        String::new()
    };

    let path_str = path.to_string_lossy().to_string();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.clone());

    Ok(Some(PickedImage {
        path: path_str,
        file_name,
        data_url,
    }))
}

#[derive(Debug, serde::Deserialize)]
pub struct PackImage {
    pub name: String,
    pub png_base64: String,
}

#[derive(Debug, Serialize)]
pub struct ExportedAiPack {
    pub folder: String,
    pub files: Vec<String>,
}

#[tauri::command]
pub async fn export_ai_pack_dialog(
    suggested_dir: String,
    blueprint_md: String,
    level_json: String,
    greybox_obj: String,
    images: Vec<PackImage>,
    lang: String,
) -> Result<Option<ExportedAiPack>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "აირჩიე საქაღალდე AI რეფერენს-პაკეტის შესანახად"
    } else {
        "Choose Destination Folder for AI Reference Pack"
    };

    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_title(title).pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(base_dir) = picked else {
        return Ok(None);
    };

    let safe_name: String = suggested_dir
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string();
    let folder_name = if safe_name.is_empty() {
        "ThreadCreator_AI_Blueprint".to_string()
    } else {
        format!("{safe_name}_AI_Blueprint")
    };
    let out_dir = base_dir.join(&folder_name);
    fs::create_dir_all(&out_dir).map_err(|e| format!("Failed to create pack folder: {e}"))?;

    let mut written = Vec::new();
    atomic_write(&out_dir.join("BLUEPRINT.md"), blueprint_md.as_bytes())?;
    written.push("BLUEPRINT.md".to_string());

    let (norm_json, _) = validate_and_normalize(&level_json)?;
    atomic_write(&out_dir.join("level_spec.json"), norm_json.as_bytes())?;
    written.push("level_spec.json".to_string());

    if !greybox_obj.trim().is_empty() {
        atomic_write(&out_dir.join("greybox_3d.obj"), greybox_obj.as_bytes())?;
        written.push("greybox_3d.obj".to_string());
    }

    for img in images {
        let raw_b64 = img
            .png_base64
            .strip_prefix("data:image/png;base64,")
            .unwrap_or(&img.png_base64);
        if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(raw_b64) {
            let safe_img: String = img
                .name
                .chars()
                .map(|c| {
                    if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            if !safe_img.is_empty() {
                atomic_write(&out_dir.join(&safe_img), &bytes)?;
                written.push(safe_img);
            }
        }
    }

    Ok(Some(ExportedAiPack {
        folder: out_dir.to_string_lossy().to_string(),
        files: written,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_scripts_are_read_and_too_large_files_are_not() {
        let dir = std::env::temp_dir().join(format!("threadcreator-keys-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let small = dir.join("my-keys.txt");
        fs::write(&small, "# კლავიშები\nedit.dup = Ctrl+J\n").unwrap();
        let read = read_key_script(&small).unwrap();
        assert_eq!(read.name, "my-keys.txt");
        assert!(read.text.unwrap().contains("edit.dup = Ctrl+J"));

        let large = dir.join("map.json");
        fs::write(&large, vec![b' '; KEY_SCRIPT_MAX as usize + 1]).unwrap();
        assert!(read_key_script(&large).unwrap().text.is_none());
        assert!(read_key_script(&dir.join("missing.txt")).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
