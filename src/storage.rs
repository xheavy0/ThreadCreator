use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPrefs {
    pub lang: String,
    pub view_3d: bool,
    pub sidebar_hidden: bool,
    pub inspector_hidden: bool,
    pub profile_hidden: bool,
    pub profile_height: u32,
    pub overlays_collapsed: bool,
    pub show_pts: bool,
    pub show_names: bool,
    pub show_slope: bool,
    pub show_vfx: bool,
    pub last_file: Option<String>,
    pub recent_files: Vec<String>,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            lang: "en".to_string(),
            view_3d: true,
            sidebar_hidden: false,
            inspector_hidden: false,
            profile_hidden: false,
            profile_height: 156,
            overlays_collapsed: false,
            show_pts: true,
            show_names: true,
            show_slope: false,
            show_vfx: true,
            last_file: None,
            recent_files: Vec::new(),
        }
    }
}

pub struct Storage {
    dir: PathBuf,
}

impl Storage {
    pub fn open() -> Result<Self, String> {
        let base = env::var_os("LOCALAPPDATA")
            .or_else(|| env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join("ThreadTrack");
        fs::create_dir_all(&dir).map_err(|e| format!("Could not create app data dir: {e}"))?;
        Ok(Self { dir })
    }

    fn prefs_path(&self) -> PathBuf {
        self.dir.join("prefs.json")
    }

    fn autosave_path(&self) -> PathBuf {
        self.dir.join("autosave.json")
    }

    pub fn load_prefs(&self) -> AppPrefs {
        let path = self.prefs_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return AppPrefs::default();
        };
        let mut prefs: AppPrefs = serde_json::from_str(&raw).unwrap_or_default();
        if prefs.lang != "ka" && prefs.lang != "en" {
            prefs.lang = "en".to_string();
        }
        prefs.profile_height = prefs.profile_height.clamp(72, 460);
        prefs.recent_files.retain(|p| Path::new(p).is_file());
        if let Some(ref last) = prefs.last_file {
            if !Path::new(last).is_file() {
                prefs.last_file = None;
            }
        }
        prefs
    }

    pub fn save_prefs(&self, prefs: &AppPrefs) -> Result<(), String> {
        let json = serde_json::to_string_pretty(prefs)
            .map_err(|e| format!("Failed to serialize prefs: {e}"))?;
        atomic_write(&self.prefs_path(), json.as_bytes())
    }

    pub fn push_recent(&self, path: &str) -> Result<AppPrefs, String> {
        let mut prefs = self.load_prefs();
        let normalized = path.to_string();
        prefs.recent_files.retain(|p| !p.eq_ignore_ascii_case(&normalized));
        prefs.recent_files.insert(0, normalized.clone());
        prefs.recent_files.truncate(10);
        prefs.last_file = Some(normalized);
        self.save_prefs(&prefs)?;
        Ok(prefs)
    }

    pub fn clear_recent(&self) -> Result<AppPrefs, String> {
        let mut prefs = self.load_prefs();
        prefs.recent_files.clear();
        self.save_prefs(&prefs)?;
        Ok(prefs)
    }

    /// The other open projects; the one that is worked on is in the autosave.
    pub fn load_tabs(&self) -> Option<String> {
        fs::read_to_string(self.dir.join("tabs.json")).ok()
    }

    pub fn save_tabs(&self, json: &str) -> Result<(), String> {
        atomic_write(&self.dir.join("tabs.json"), json.as_bytes())
    }

    pub fn load_autosave(&self) -> Option<String> {
        fs::read_to_string(self.autosave_path()).ok()
    }

    pub fn save_autosave(&self, json: &str) -> Result<(), String> {
        atomic_write(&self.autosave_path(), json.as_bytes())
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string();
    if cleaned.is_empty() {
        "track".to_string()
    } else {
        cleaned
    }
}

pub fn load_prefs() -> serde_json::Value {
    let Ok(st) = Storage::open() else {
        return serde_json::json!({});
    };
    let path = st.dir.join("prefs_ui.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            return v;
        }
    }
    let legacy = st.load_prefs();
    serde_json::to_value(legacy).unwrap_or_else(|_| serde_json::json!({}))
}

pub fn save_prefs(val: &serde_json::Value) -> Result<(), String> {
    let st = Storage::open()?;
    let json = serde_json::to_string_pretty(val)
        .map_err(|e| format!("Failed to serialize prefs: {e}"))?;
    atomic_write(&st.dir.join("prefs_ui.json"), json.as_bytes())
}

pub fn load_autosave() -> Option<String> {
    Storage::open().ok().and_then(|st| st.load_autosave())
}

pub fn save_autosave(json: &str) -> Result<(), String> {
    let st = Storage::open()?;
    st.save_autosave(json)
}

pub fn clear_autosave() {
    if let Ok(st) = Storage::open() {
        let _ = fs::remove_file(st.autosave_path());
        let _ = fs::remove_file(st.dir.join("tabs.json"));
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {e}"))?;
    }
    // Append to the full name: "level.tmp" next to "level.json" could be the user's own file.
    let mut tmp_name = path
        .file_name()
        .ok_or_else(|| "Target path has no file name".to_string())?
        .to_os_string();
    tmp_name.push(".~tmp");
    let tmp = path.with_file_name(tmp_name);
    fs::write(&tmp, bytes).map_err(|e| format!("Failed to write temp file: {e}"))?;
    if let Err(_) = fs::rename(&tmp, path) {
        // On Windows, fs::rename may fail if target is locked momentarily or cross-device; fallback copy+remove.
        fs::write(path, bytes).map_err(|e| format!("Failed to write file: {e}"))?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_leaves_neighbouring_tmp_file_alone() {
        let dir = env::temp_dir().join(format!("threadcreator-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let neighbour = dir.join("level.tmp");
        fs::write(&neighbour, b"mine").unwrap();
        atomic_write(&dir.join("level.json"), b"{}").unwrap();
        assert_eq!(fs::read(&neighbour).unwrap(), b"mine");
        assert_eq!(fs::read(dir.join("level.json")).unwrap(), b"{}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_dir_all(&dir).unwrap();
    }
}
