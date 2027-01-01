//! Native file I/O, storage helpers, and background OS file dialog helpers (pure Rust, no Tauri).

use crate::mcp::{connect_client, McpBridge, McpStatePayload};
use crate::storage::{atomic_write, AppPrefs, Storage};
use crate::track::{validate_and_normalize, TrackSummary};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_TRACK_JSON: &str = include_str!("../data/default_track.json");

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapPayload {
    pub prefs: AppPrefs,
    pub autosave: Option<String>,
    pub autosave_matches_file: bool,
    pub default_track: String,
    pub tabs: Option<String>,
    pub mcp: McpStatePayload,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenedTrack {
    pub path: String,
    pub file_name: String,
    pub doc_json: String,
    pub summary: TrackSummary,
    pub recent_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedFile {
    pub path: String,
    pub file_name: String,
    pub recent_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyScript {
    pub name: String,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PickedImage {
    pub path: String,
    pub file_name: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackImage {
    pub name: String,
    pub png_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportedAiPack {
    pub folder: String,
    pub files: Vec<String>,
}

const KEY_SCRIPT_MAX: u64 = 256 * 1024;

pub fn load_bootstrap(storage: &Storage, mcp: &McpBridge) -> BootstrapPayload {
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
    BootstrapPayload {
        prefs,
        autosave,
        autosave_matches_file,
        default_track: DEFAULT_TRACK_JSON.to_string(),
        tabs: storage.load_tabs(),
        mcp: mcp.state_payload(),
    }
}

pub fn open_track_from_path(storage: &Storage, path: PathBuf) -> Result<OpenedTrack, String> {
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))?;
    let (doc_json, summary) = validate_and_normalize(&raw)?;
    let path_str = path.to_string_lossy().to_string();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.clone());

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

pub fn pick_open_track_dialog(lang: &str) -> Option<PathBuf> {
    let is_ka = lang == "ka";
    let title = if is_ka { "ტრასის გახსნა" } else { "Open Track" };
    let filter_name = if is_ka { "ტრასის ფაილი (JSON)" } else { "Track File (JSON)" };
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter(filter_name, &["json"])
        .pick_file()
}

pub fn pick_save_track_dialog(suggested_name: &str, lang: &str) -> Option<PathBuf> {
    let is_ka = lang == "ka";
    let title = if is_ka { "ტრასის შენახვა" } else { "Save Track" };
    let filter_name = if is_ka { "ტრასის ფაილი (JSON)" } else { "Track File (JSON)" };
    let file_name = if suggested_name.ends_with(".json") {
        suggested_name.to_string()
    } else {
        format!("{suggested_name}.json")
    };
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(&file_name)
        .add_filter(filter_name, &["json"])
        .save_file()
}

pub fn save_track_to_path(storage: &Storage, doc_json: &str, path: PathBuf) -> Result<SavedFile, String> {
    let (normalized, _) = validate_and_normalize(doc_json)?;
    atomic_write(&path, normalized.as_bytes())?;
    let path_str = path.to_string_lossy().to_string();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.clone());
    let prefs = storage.push_recent(&path_str)?;
    let _ = storage.save_autosave(&normalized);
    Ok(SavedFile {
        path: path_str,
        file_name,
        recent_files: prefs.recent_files,
    })
}

pub fn export_png_dialog_sync(png_bytes: &[u8], suggested_name: &str, lang: &str) -> Result<Option<String>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka { "სურათად შენახვა (PNG)" } else { "Export PNG Image" };
    let filter_name = if is_ka { "PNG სურათი" } else { "PNG Image" };
    let file_name = if suggested_name.ends_with(".png") {
        suggested_name.to_string()
    } else {
        format!("{suggested_name}.png")
    };
    let Some(path) = rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(&file_name)
        .add_filter(filter_name, &["png"])
        .save_file()
    else {
        return Ok(None);
    };
    atomic_write(&path, png_bytes)?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    Ok(Some(name))
}

pub fn import_keys_dialog_sync(lang: &str) -> Result<Option<KeyScript>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka { "კლავიშების სკრიპტის იმპორტი" } else { "Import Key Script" };
    let filter_name = if is_ka { "კლავიშების სკრიპტი" } else { "Key Script" };
    let picked = rfd::FileDialog::new()
        .set_title(title)
        .add_filter(filter_name, &["txt", "keys", "cfg", "ini", "json"])
        .pick_file();
    picked.map(|p| read_key_script(&p)).transpose()
}

pub fn read_key_script(path: &Path) -> Result<KeyScript, String> {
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

pub fn export_keys_dialog_sync(text: &str, lang: &str) -> Result<Option<String>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka { "კლავიშების სკრიპტის შენახვა" } else { "Export Key Script" };
    let filter_name = if is_ka { "კლავიშების სკრიპტი (TXT)" } else { "Key Script (TXT)" };
    let Some(path) = rfd::FileDialog::new()
        .set_title(title)
        .set_file_name("threadcreator-keys.txt")
        .add_filter(filter_name, &["txt"])
        .save_file()
    else {
        return Ok(None);
    };
    atomic_write(&path, text.as_bytes())?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    Ok(Some(name))
}

pub fn pick_image_dialog_sync(lang: &str) -> Result<Option<PickedImage>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka { "რეფერენს სურათის არჩევა" } else { "Select Reference Image" };
    let filter_name = if is_ka { "სურათები (PNG, JPG, WebP)" } else { "Images (PNG, JPG, WebP)" };
    let Some(path) = rfd::FileDialog::new()
        .set_title(title)
        .add_filter(filter_name, &["png", "jpg", "jpeg", "webp"])
        .pick_file()
    else {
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

pub fn export_ai_pack_dialog_sync(
    suggested_dir: &str,
    blueprint_md: &str,
    level_json: &str,
    greybox_obj: &str,
    images: Vec<PackImage>,
    lang: &str,
) -> Result<Option<ExportedAiPack>, String> {
    let is_ka = lang == "ka";
    let title = if is_ka {
        "აირჩიე საქაღალდე AI რეფერენს-პაკეტის შესანახად"
    } else {
        "Choose Destination Folder for AI Reference Pack"
    };
    let Some(base_dir) = rfd::FileDialog::new().set_title(title).pick_folder() else {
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

    let (norm_json, _) = validate_and_normalize(level_json)?;
    atomic_write(&out_dir.join("level_spec.json"), norm_json.as_bytes())?;
    written.push("level_spec.json".to_string());

    if !greybox_obj.trim().is_empty() {
        atomic_write(&out_dir.join("greybox_3d.obj"), greybox_obj.as_bytes())?;
        written.push("greybox_3d.obj".to_string());
    }

    for img in images {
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
        if !safe_img.is_empty() && !img.png_bytes.is_empty() {
            atomic_write(&out_dir.join(&safe_img), &img.png_bytes)?;
            written.push(safe_img);
        }
    }

    Ok(Some(ExportedAiPack {
        folder: out_dir.to_string_lossy().to_string(),
        files: written,
    }))
}

pub fn mcp_connect_sync(bridge: &McpBridge, key: &str, enable: bool) -> Result<McpStatePayload, String> {
    connect_client(bridge, key, enable)
}

#[derive(Debug, Clone)]
pub struct OpenedTrackData {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct KeyScriptData {
    pub name: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct RefImageData {
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct AiPackShot {
    pub filename: String,
    pub png_bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct AiPackResult {
    pub dir: String,
    pub files: Vec<String>,
}

pub fn open_track_dialog(lang: &str) -> Result<Option<OpenedTrackData>, String> {
    let Some(path) = pick_open_track_dialog(lang) else {
        return Ok(None);
    };
    let st = Storage::open()?;
    let opened = open_track_from_path(&st, path)?;
    Ok(Some(OpenedTrackData {
        path: opened.path,
        content: opened.doc_json,
    }))
}

pub fn save_track_dialog(suggested_name: &str, content: &str, lang: &str) -> Result<Option<String>, String> {
    let Some(path) = pick_save_track_dialog(suggested_name, lang) else {
        return Ok(None);
    };
    let st = Storage::open()?;
    let saved = save_track_to_path(&st, content, path)?;
    Ok(Some(saved.path))
}

pub fn save_track_direct(path: &str, content: &str) -> Result<String, String> {
    let st = Storage::open()?;
    let saved = save_track_to_path(&st, content, PathBuf::from(path))?;
    Ok(saved.path)
}

pub fn export_png_dialog(suggested_name: &str, png_bytes: &[u8], lang: &str) -> Result<Option<String>, String> {
    export_png_dialog_sync(png_bytes, suggested_name, lang)
}

pub fn import_key_script_dialog(lang: &str) -> Result<Option<KeyScriptData>, String> {
    let Some(ks) = import_keys_dialog_sync(lang)? else {
        return Ok(None);
    };
    let Some(content) = ks.text else {
        return Err("Key script file is too large (max 256 KB)".into());
    };
    Ok(Some(KeyScriptData {
        name: ks.name,
        content,
    }))
}

pub fn save_key_script_dialog(content: &str, lang: &str) -> Result<Option<String>, String> {
    export_keys_dialog_sync(content, lang)
}

pub fn pick_ref_image_dialog(lang: &str) -> Result<Option<RefImageData>, String> {
    let Some(img) = pick_image_dialog_sync(lang)? else {
        return Ok(None);
    };
    Ok(Some(RefImageData { path: img.path }))
}

pub fn export_ai_pack(
    folder_name: &str,
    blueprint_md: &str,
    level_json: &str,
    greybox_obj: &str,
    shots: Vec<AiPackShot>,
    lang: &str,
) -> Result<Option<AiPackResult>, String> {
    let images: Vec<PackImage> = shots
        .into_iter()
        .map(|s| PackImage {
            name: s.filename,
            png_bytes: s.png_bytes,
        })
        .collect();
    let Some(res) = export_ai_pack_dialog_sync(
        folder_name,
        blueprint_md,
        level_json,
        greybox_obj,
        images,
        lang,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(AiPackResult {
        dir: res.folder,
        files: res.files,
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
