//! Physical-key shortcut registry & Key Script (`.txt` / `.json`) importer/exporter.
//! Identical semantics to `ui/keys.js` — works identically across Georgian and English keyboard layouts.

use crate::catalog::TOOL_SLOTS;
use crate::i18n::{group_name, pick, tool_name, Lang};
use crate::storage::atomic_write;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

const MAX_KEYS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCtx {
    Main,
    Mouse,
    Points,
    Fly,
}

#[derive(Debug, Clone)]
pub struct ActionSpec {
    pub id: String,
    pub group: &'static str,
    pub ctx: KeyCtx,
    pub def: Vec<String>,
    pub label_ka: String,
    pub label_en: String,
}

impl ActionSpec {
    pub fn label(&self, lang: Lang) -> &str {
        if lang.is_ka() { &self.label_ka } else { &self.label_en }
    }
}

#[derive(Debug, Clone)]
pub struct ScriptBadLine {
    pub line: usize,
    pub why: &'static str,
    pub what: String,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    pub file_name: String,
    pub changed: Vec<String>,
    pub bad: Vec<ScriptBadLine>,
    pub previous_own: BTreeMap<String, Vec<String>>,
}

pub struct KeyRegistry {
    pub actions: Vec<ActionSpec>,
    pub own: BTreeMap<String, Vec<String>>,
    index: HashMap<(KeyCtx, String), String>,
    pub last_import: Option<ImportReport>,
}

fn is_fixed(combo: &str) -> bool {
    matches!(
        combo,
        "Escape" | "Shift+Escape" | "Enter" | "Shift+Enter" | "NumpadEnter" | "Shift+NumpadEnter"
            | "Space" | "Shift+Space" | "Alt+F4" | "Mouse0" | "Ctrl+Mouse0" | "KeyX" | "KeyY" | "KeyZ"
    ) || combo.starts_with("Arrow")
        || combo.starts_with("Shift+Arrow")
        || (combo.starts_with("Alt+Digit") && combo.len() == 10)
}

fn code_of_word(word: &str) -> Option<String> {
    let w: String = word.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    let mapped = match w.as_str() {
        "esc" | "escape" => "Escape",
        "del" | "delete" => "Delete",
        "ins" | "insert" => "Insert",
        "backspace" => "Backspace",
        "enter" => "Enter",
        "tab" => "Tab",
        "space" => "Space",
        "home" => "Home",
        "end" => "End",
        "pgup" | "pageup" => "PageUp",
        "pgdn" | "pagedown" => "PageDown",
        "up" | "arrowup" | "↑" => "ArrowUp",
        "down" | "arrowdown" | "↓" => "ArrowDown",
        "left" | "arrowleft" | "←" => "ArrowLeft",
        "right" | "arrowright" | "→" => "ArrowRight",
        "-" | "−" | "minus" => "Minus",
        "=" | "+" | "plus" | "equal" => "Equal",
        "[" | "bracketleft" => "BracketLeft",
        "]" | "bracketright" => "BracketRight",
        ";" | "semicolon" => "Semicolon",
        "'" | "quote" => "Quote",
        "`" | "backquote" => "Backquote",
        "\\" | "backslash" => "Backslash",
        "," | "comma" => "Comma",
        "." | "period" => "Period",
        "/" | "slash" => "Slash",
        "num+" | "numpadadd" => "NumpadAdd",
        "num-" | "num−" | "numpadsubtract" => "NumpadSubtract",
        "num*" | "numpadmultiply" => "NumpadMultiply",
        "num/" | "numpaddivide" => "NumpadDivide",
        "num." | "numpaddecimal" => "NumpadDecimal",
        "numenter" | "numpadenter" => "NumpadEnter",
        "lmb" | "mouse0" => "Mouse0",
        "mmb" | "mouse1" => "Mouse1",
        "rmb" | "mouse2" => "Mouse2",
        "mouse3" => "Mouse3",
        "mouse4" => "Mouse4",
        _ => "",
    };
    if !mapped.is_empty() {
        return Some(mapped.to_string());
    }
    let rest = w.strip_prefix("key").unwrap_or(&w);
    if rest.len() == 1 && rest.as_bytes()[0].is_ascii_lowercase() {
        return Some(format!("Key{}", rest.to_ascii_uppercase()));
    }
    let rest_d = w.strip_prefix("digit").unwrap_or(&w);
    if rest_d.len() == 1 && rest_d.as_bytes()[0].is_ascii_digit() {
        return Some(format!("Digit{rest_d}"));
    }
    if let Some(d) = w.strip_prefix("numpad").or_else(|| w.strip_prefix("num")) {
        if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() {
            return Some(format!("Numpad{d}"));
        }
    }
    if let Some(f) = w.strip_prefix('f') {
        if let Ok(n) = f.parse::<u8>() {
            if (1..=24).contains(&n) {
                return Some(format!("F{n}"));
            }
        }
    }
    None
}

pub fn read_combo(text: &str) -> Option<String> {
    let mut s = text.trim().to_string();
    if s.ends_with("++") {
        s.truncate(s.len() - 1);
        s.push_str("Equal");
    }
    let mut parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
    let last = parts.pop()?;
    let key = code_of_word(last)?;
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut space = false;
    for p in parts {
        match p.to_lowercase().as_str() {
            "ctrl" | "control" | "cmd" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "space" => space = true,
            _ => return None,
        }
    }
    let mut out = String::new();
    if ctrl { out.push_str("Ctrl+"); }
    if alt { out.push_str("Alt+"); }
    if shift { out.push_str("Shift+"); }
    if space { out.push_str("Space+"); }
    out.push_str(&key);
    Some(out)
}

pub fn write_combo(combo: &str) -> String {
    combo
        .split('+')
        .map(|p| match p {
            "Mouse0" => "LMB".to_string(),
            "Mouse1" => "MMB".to_string(),
            "Mouse2" => "RMB".to_string(),
            s if s.starts_with("Key") && s.len() == 4 => s[3..].to_string(),
            s if s.starts_with("Digit") && s.len() == 6 => s[5..].to_string(),
            s if s.starts_with("Numpad") && s.len() == 7 => format!("Num{}", &s[6..]),
            s => s.to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub fn combo_display(combo: &str, lang: Lang) -> String {
    combo
        .split('+')
        .map(|p| match p {
            "Escape" => "Esc".to_string(),
            "Delete" => "Del".to_string(),
            "Minus" => "−".to_string(),
            "Equal" => "+".to_string(),
            "BracketLeft" => "[".to_string(),
            "BracketRight" => "]".to_string(),
            "Comma" => ",".to_string(),
            "Period" => ".".to_string(),
            "NumpadAdd" => "Num +".to_string(),
            "NumpadSubtract" => "Num −".to_string(),
            "NumpadDecimal" => "Num .".to_string(),
            "Mouse0" => pick(lang, "მარცხენა", "LMB").to_string(),
            "Mouse1" => pick(lang, "შუა", "MMB").to_string(),
            "Mouse2" => pick(lang, "მარჯვენა", "RMB").to_string(),
            s if s.starts_with("Key") && s.len() == 4 => s[3..].to_string(),
            s if s.starts_with("Digit") && s.len() == 6 => s[5..].to_string(),
            s if s.starts_with("Numpad") && s.len() == 7 => format!("Num {}", &s[6..]),
            s => s.to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn default_actions() -> Vec<ActionSpec> {
    let mut a = Vec::new();
    let mut push = |id: &str, group: &'static str, ctx: KeyCtx, def: &[&str], ka: &str, en: &str| {
        a.push(ActionSpec {
            id: id.to_string(),
            group,
            ctx,
            def: def.iter().map(|s| s.to_string()).collect(),
            label_ka: ka.to_string(),
            label_en: en.to_string(),
        });
    };

    // Mouse
    push("mouse.orbit", "mouse", KeyCtx::Mouse, &["Shift+Mouse0", "Mouse1", "Mouse2", "Alt+Mouse0"], "ტრიალი", "Orbit");
    push("mouse.pan", "mouse", KeyCtx::Mouse, &["Space+Mouse0", "Shift+Mouse1", "Shift+Mouse2"], "გაწევა", "Pan");
    push("mouse.zoom", "mouse", KeyCtx::Mouse, &["Ctrl+Mouse1", "Ctrl+Mouse2"], "ზუმი", "Zoom");
    push("mouse.copy", "mouse", KeyCtx::Mouse, &["Ctrl+Alt+Mouse0"], "ასლის გაწევა", "Drag a copy");

    // View
    push("view.fit", "view", KeyCtx::Main, &["Digit0", "Home"], "მთელი რუკის ჩვენება", "Show Whole Map");
    push("view.focus", "view", KeyCtx::Main, &["KeyF", "NumpadDecimal"], "მონიშნულთან მიახლოება", "Zoom to Selection");
    push("view.3d", "view", KeyCtx::Main, &["KeyV"], "3D / 2D ხედი", "Toggle 3D / 2D");
    push("view.quad", "view", KeyCtx::Main, &["F5"], "ოთხი ხედი ერთად", "Quad View");
    push("view.top", "view", KeyCtx::Main, &["Numpad7"], "ზემოდან", "Top View");
    push("view.front", "view", KeyCtx::Main, &["Numpad1"], "წინიდან", "Front View");
    push("view.right", "view", KeyCtx::Main, &["Numpad3"], "მარჯვნიდან", "Right View");
    push("view.back", "view", KeyCtx::Main, &["Ctrl+Numpad1"], "უკნიდან", "Back View");
    push("view.left", "view", KeyCtx::Main, &["Ctrl+Numpad3"], "მარცხნიდან", "Left View");
    push("view.ortho", "view", KeyCtx::Main, &["Numpad5"], "ორთოგრაფიული ხედი", "Perspective / Ortho");
    push("view.in", "view", KeyCtx::Main, &["Equal", "NumpadAdd"], "მიახლოება", "Zoom In");
    push("view.out", "view", KeyCtx::Main, &["Minus", "NumpadSubtract"], "დაშორება", "Zoom Out");
    push("cam.view", "view", KeyCtx::Main, &["Numpad0"], "კამერის ხედი", "Camera View");
    push("cam.add", "view", KeyCtx::Main, &["Shift+KeyC"], "კამერა ამ ხედიდან", "Camera from View");
    push("cam.prev", "view", KeyCtx::Main, &["BracketLeft"], "წინა კამერა", "Previous Camera");
    push("cam.next", "view", KeyCtx::Main, &["BracketRight"], "შემდეგი კამერა", "Next Camera");

    // Edit
    push("edit.undo", "edit", KeyCtx::Main, &["Ctrl+KeyZ"], "უკან", "Undo");
    push("edit.redo", "edit", KeyCtx::Main, &["Ctrl+KeyY", "Ctrl+Shift+KeyZ"], "წინ", "Redo");
    push("edit.cut", "edit", KeyCtx::Main, &["Ctrl+KeyX"], "ამოჭრა", "Cut");
    push("edit.copy", "edit", KeyCtx::Main, &["Ctrl+KeyC"], "კოპირება", "Copy");
    push("edit.paste", "edit", KeyCtx::Main, &["Ctrl+KeyV"], "ჩასმა", "Paste");
    push("edit.dup", "edit", KeyCtx::Main, &["Ctrl+KeyD"], "დუბლირება", "Duplicate");
    push("edit.del", "edit", KeyCtx::Main, &["Delete", "Backspace"], "წაშლა", "Delete");
    push("edit.all", "edit", KeyCtx::Main, &["Ctrl+KeyA"], "ყველას მონიშვნა", "Select All");
    push("edit.group", "edit", KeyCtx::Main, &["Ctrl+KeyG"], "ფერენტ ჯგუფი", "Group into Parent");
    push("edit.ungroup", "edit", KeyCtx::Main, &["Ctrl+Shift+KeyG"], "ჯგუფის დაშლა", "Ungroup");
    push("edit.parent", "edit", KeyCtx::Main, &["Ctrl+KeyP"], "ფერენტზე მიბმა", "Parent Selected");
    push("edit.unparent", "edit", KeyCtx::Main, &["Ctrl+Shift+KeyP"], "ფერენტის მოხსნა", "Unparent");
    push("edit.hide", "edit", KeyCtx::Main, &["Ctrl+KeyH"], "დამალვა", "Hide Selected");
    push("edit.showAll", "edit", KeyCtx::Main, &["Ctrl+Shift+KeyH"], "ყველას ჩვენება", "Show All Hidden");
    push("edit.lock", "edit", KeyCtx::Main, &["Ctrl+KeyL"], "ჩაკეტვა", "Lock Selected");
    push("edit.unlockAll", "edit", KeyCtx::Main, &["Ctrl+Shift+KeyL"], "ყველას გახსნა", "Unlock All");
    push("edit.rename", "edit", KeyCtx::Main, &["F2"], "სახელის შეცვლა", "Rename");
    push("edit.points", "edit", KeyCtx::Main, &["Tab"], "წერტილების რედაქტირება / პანელები", "Edit Points / Panels");
    push("edit.grab", "edit", KeyCtx::Main, &["KeyG"], "გადატანა კურსორით", "Modal Grab");
    push("edit.turn45", "edit", KeyCtx::Main, &["KeyR"], "მობრუნება 45°", "Rotate 45°");
    push("edit.space", "edit", KeyCtx::Main, &["KeyL"], "სამყარო / ლოკალური", "World / Local Space");

    // Files
    push("file.new", "files", KeyCtx::Main, &["Ctrl+KeyN"], "ახალი რუკა", "New Map");
    push("file.add", "files", KeyCtx::Main, &["Ctrl+KeyT"], "ახალი ჩანართი", "New Tab");
    push("file.open", "files", KeyCtx::Main, &["Ctrl+KeyO"], "გახსნა", "Open");
    push("file.save", "files", KeyCtx::Main, &["Ctrl+KeyS"], "შენახვა", "Save");
    push("file.saveAs", "files", KeyCtx::Main, &["Ctrl+Shift+KeyS"], "შენახვა სხვა სახელით", "Save As");
    push("file.next", "files", KeyCtx::Main, &["Ctrl+Tab"], "შემდეგი ჩანართი", "Next Tab");
    push("file.prev", "files", KeyCtx::Main, &["Ctrl+Shift+Tab"], "წინა ჩანართი", "Previous Tab");
    push("file.close", "files", KeyCtx::Main, &["Ctrl+KeyW"], "ჩანართის დახურვა", "Close Tab");
    push("win.settings", "files", KeyCtx::Main, &["Ctrl+Comma"], "პარამეტრები", "Settings");
    push("win.help", "files", KeyCtx::Main, &["F1"], "დახმარება", "Help");

    // Add & Gizmo & Slots
    push("add.menu", "add", KeyCtx::Main, &["Shift+KeyA"], "ინსტრუმენტის ძებნა", "Add Menu");
    push("add.find", "add", KeyCtx::Main, &["Ctrl+KeyF"], "ძებნა სცენაში", "Find in Scene");
    push("gizmo.all", "add", KeyCtx::Main, &["KeyQ"], "მონიშვნა (ყველა ღერძი)", "Universal Gizmo");
    push("gizmo.move", "add", KeyCtx::Main, &["KeyW"], "გაწევა", "Move Gizmo");
    push("gizmo.rotate", "add", KeyCtx::Main, &["KeyE"], "ტრიალი", "Rotate Gizmo");
    push("gizmo.scale", "add", KeyCtx::Main, &["KeyS"], "ზომა", "Scale Gizmo");

    for slot in TOOL_SLOTS {
        let def: Vec<&str> = if slot.def_key.is_empty() { vec![] } else { vec![slot.def_key] };
        push(
            &format!("slot.{}", slot.id),
            "add",
            KeyCtx::Main,
            &def,
            &format!("ჯგუფი: {}", group_name(Lang::Ka, slot.id)),
            &format!("Family: {}", group_name(Lang::En, slot.id)),
        );
    }

    // Quick digit tools
    for (id, key) in [
        ("sel", "Digit1"),
        ("pen", "Digit2"),
        ("arena", "Digit3"),
        ("mount", "Digit4"),
        ("bldg", "Digit5"),
        ("rtrap", "Digit6"),
        ("easter", "Digit7"),
        ("cam_pin", "KeyC"),
    ] {
        push(
            &format!("tool.{id}"),
            "tools",
            KeyCtx::Main,
            &[key],
            tool_name(Lang::Ka, id),
            tool_name(Lang::En, id),
        );
    }

    // Points context
    push("points.done", "points", KeyCtx::Points, &["Tab"], "დასრულება", "Done");
    push("points.merge", "points", KeyCtx::Points, &["KeyM"], "შეერთება", "Merge");
    push("points.unmerge", "points", KeyCtx::Points, &["KeyU"], "გახსნა", "Unmerge");
    push("points.cut", "points", KeyCtx::Points, &["KeyC"], "ჩაჭრა", "Cut");
    push("points.line", "points", KeyCtx::Points, &["Shift+KeyC"], "სიგრძეზე გაჭრა", "Cut Lengthwise");
    push("points.del", "points", KeyCtx::Points, &["Delete", "Backspace"], "წაშლა", "Delete");

    // Fly context
    push("fly.fwd", "fly", KeyCtx::Fly, &["KeyW"], "წინ", "Forward");
    push("fly.back", "fly", KeyCtx::Fly, &["KeyS"], "უკან", "Back");
    push("fly.left", "fly", KeyCtx::Fly, &["KeyA"], "მარცხნივ", "Left");
    push("fly.right", "fly", KeyCtx::Fly, &["KeyD"], "მარჯვნივ", "Right");
    push("fly.up", "fly", KeyCtx::Fly, &["KeyE"], "ზემოთ", "Up");
    push("fly.down", "fly", KeyCtx::Fly, &["KeyQ"], "ქვემოთ", "Down");

    a
}

impl KeyRegistry {
    pub fn new() -> Self {
        Self::load(None)
    }

    pub fn load_from_value(&mut self, val: &serde_json::Value) {
        if let Some(map) = val.as_object() {
            let valid_ids: HashMap<&str, &ActionSpec> = self.actions.iter().map(|a| (a.id.as_str(), a)).collect();
            for (id, v) in map {
                if valid_ids.contains_key(id.as_str()) {
                    if let Some(arr) = v.as_array() {
                        let clean: Vec<String> = arr
                            .iter()
                            .filter_map(|x| x.as_str())
                            .filter(|c| !c.is_empty() && !is_fixed(c))
                            .take(MAX_KEYS)
                            .map(String::from)
                            .collect();
                        self.own.insert(id.clone(), clean);
                    }
                }
            }
            self.rebuild_index();
        }
    }

    pub fn export_overrides_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.own).unwrap_or_else(|_| serde_json::json!({}))
    }

    pub fn rebind(&mut self, id: &str, combo: &str) {
        if combo.is_empty() {
            return;
        }
        let Some(spec) = self.actions.iter().find(|a| a.id == id).cloned() else { return };
        if is_fixed(combo) && !spec.def.iter().any(|c| c == combo) {
            return;
        }
        for other in &self.actions {
            if other.id != id && other.ctx == spec.ctx {
                let mut cur = self.own.get(&other.id).unwrap_or(&other.def).clone();
                if cur.iter().any(|c| c == combo) {
                    cur.retain(|c| c != combo);
                    if cur == other.def { self.own.remove(&other.id); } else { self.own.insert(other.id.clone(), cur); }
                }
            }
        }
        let next = vec![combo.to_string()];
        if next == spec.def {
            self.own.remove(id);
        } else {
            self.own.insert(id.to_string(), next);
        }
        self.last_import = None;
        self.rebuild_index();
    }

    pub fn lookup(&self, ctx: KeyCtx, combo: &str) -> Option<&str> {
        self.find(combo, ctx)
    }

    pub fn combos_for(&self, id: &str) -> Vec<String> {
        self.list(id).iter().map(|c| write_combo(c)).collect()
    }

    pub fn load(path: Option<&Path>) -> Self {
        let actions = default_actions();
        let mut own: BTreeMap<String, Vec<String>> = BTreeMap::new();
        if let Some(p) = path {
            if let Ok(raw) = std::fs::read_to_string(p) {
                if let Ok(parsed) = serde_json::from_str::<BTreeMap<String, Vec<String>>>(&raw) {
                    let valid_ids: HashMap<&str, &ActionSpec> = actions.iter().map(|a| (a.id.as_str(), a)).collect();
                    for (id, list) in parsed {
                        if valid_ids.contains_key(id.as_str()) {
                            let clean: Vec<String> = list
                                .into_iter()
                                .filter(|c| !c.is_empty() && !is_fixed(c))
                                .take(MAX_KEYS)
                                .collect();
                            own.insert(id, clean);
                        }
                    }
                }
            }
        }
        let mut reg = Self {
            actions,
            own,
            index: HashMap::new(),
            last_import: None,
        };
        reg.rebuild_index();
        reg
    }

    pub fn save(&self, path: &Path) {
        if let Ok(raw) = serde_json::to_string_pretty(&self.own) {
            let _ = atomic_write(path, raw.as_bytes());
        }
    }

    fn rebuild_index(&mut self) {
        self.index.clear();
        for a in &self.actions {
            let list = self.own.get(&a.id).unwrap_or(&a.def);
            for c in list {
                self.index.entry((a.ctx, c.clone())).or_insert_with(|| a.id.clone());
            }
        }
    }

    pub fn list(&self, id: &str) -> &[String] {
        if let Some(v) = self.own.get(id) {
            return v;
        }
        self.actions.iter().find(|a| a.id == id).map(|a| a.def.as_slice()).unwrap_or(&[])
    }

    pub fn find(&self, combo: &str, ctx: KeyCtx) -> Option<&str> {
        self.index.get(&(ctx, combo.to_string())).map(|s| s.as_str())
    }

    pub fn primary_label(&self, id: &str, lang: Lang) -> String {
        self.list(id).first().map(|c| combo_display(c, lang)).unwrap_or_default()
    }

    pub fn any_changed(&self) -> bool {
        !self.own.is_empty()
    }

    pub fn give(&mut self, id: &str, combo: String) {
        let Some(spec) = self.actions.iter().find(|a| a.id == id).cloned() else { return };
        if is_fixed(&combo) && !spec.def.contains(&combo) {
            return;
        }
        for other in &self.actions {
            if other.id != id && other.ctx == spec.ctx {
                let mut cur = self.own.get(&other.id).unwrap_or(&other.def).clone();
                if cur.contains(&combo) {
                    cur.retain(|c| c != &combo);
                    if cur == other.def { self.own.remove(&other.id); } else { self.own.insert(other.id.clone(), cur); }
                }
            }
        }
        let mut cur = self.own.get(id).unwrap_or(&spec.def).clone();
        if !cur.contains(&combo) {
            cur.push(combo);
        }
        cur.truncate(MAX_KEYS);
        if cur == spec.def { self.own.remove(id); } else { self.own.insert(id.to_string(), cur); }
        self.last_import = None;
        self.rebuild_index();
    }

    pub fn drop_combo(&mut self, id: &str, combo: &str) {
        let Some(spec) = self.actions.iter().find(|a| a.id == id).cloned() else { return };
        let mut cur = self.own.get(id).unwrap_or(&spec.def).clone();
        cur.retain(|c| c != combo);
        if cur == spec.def { self.own.remove(id); } else { self.own.insert(id.to_string(), cur); }
        self.last_import = None;
        self.rebuild_index();
    }

    pub fn reset_action(&mut self, id: &str) {
        self.own.remove(id);
        self.last_import = None;
        self.rebuild_index();
    }

    pub fn reset_all(&mut self) {
        self.own.clear();
        self.last_import = None;
        self.rebuild_index();
    }

    pub fn import_script(&mut self, file_name: String, text: &str) -> ImportReport {
        let prev = self.own.clone();
        let mut bad = Vec::new();
        let mut rows: Vec<(usize, String, Vec<String>)> = Vec::new();
        let s = text.trim_start_matches('\u{feff}');
        let split_keys = |v: &str| -> Vec<String> {
            let t = v.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("none") {
                return Vec::new();
            }
            t.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
        };

        if s.trim_start().starts_with('{') {
            match serde_json::from_str::<serde_json::Value>(s) {
                Ok(val) => {
                    let obj = val.get("keys").and_then(|v| v.as_object()).or_else(|| val.as_object());
                    if let Some(map) = obj {
                        for (id, v) in map {
                            let ks = if let Some(arr) = v.as_array() {
                                arr.iter().filter_map(|x| x.as_str().map(String::from)).collect()
                            } else {
                                split_keys(v.as_str().unwrap_or(""))
                            };
                            rows.push((0, id.clone(), ks));
                        }
                    }
                }
                Err(_) => bad.push(ScriptBadLine { line: 0, why: "json", what: String::new() }),
            }
        } else {
            for (idx, raw_line) in s.lines().enumerate() {
                let no_comment = raw_line.split('#').next().unwrap_or("").split("//").next().unwrap_or("").trim();
                if no_comment.is_empty() { continue; }
                if let Some((id, rhs)) = no_comment.split_once('=').or_else(|| no_comment.split_once(':')) {
                    rows.push((idx + 1, id.trim().to_string(), split_keys(rhs)));
                } else {
                    bad.push(ScriptBadLine { line: idx + 1, why: "line", what: no_comment.chars().take(48).collect() });
                }
            }
        }

        let mut changed = Vec::new();
        for (line, id, keys) in rows {
            let Some(spec) = self.actions.iter().find(|a| a.id.eq_ignore_ascii_case(&id)).cloned() else {
                bad.push(ScriptBadLine { line, why: "action", what: id });
                continue;
            };
            let mut next_list = Vec::new();
            for k in &keys {
                match read_combo(k) {
                    None => bad.push(ScriptBadLine { line, why: "key", what: k.clone() }),
                    Some(c) if is_fixed(&c) && !spec.def.contains(&c) => {
                        bad.push(ScriptBadLine { line, why: "fixed", what: k.clone() });
                    }
                    Some(c) => {
                        if !next_list.contains(&c) && next_list.len() < MAX_KEYS {
                            next_list.push(c);
                        }
                    }
                }
            }
            if !next_list.is_empty() || keys.is_empty() {
                let before = self.own.get(&spec.id).unwrap_or(&spec.def).clone();
                if next_list != before {
                    if next_list == spec.def { self.own.remove(&spec.id); } else { self.own.insert(spec.id.clone(), next_list); }
                    changed.push(spec.id);
                }
            }
        }
        self.rebuild_index();
        let report = ImportReport { file_name, changed, bad, previous_own: prev };
        self.last_import = Some(report.clone());
        report
    }

    pub fn undo_import(&mut self) {
        if let Some(rep) = self.last_import.take() {
            self.own = rep.previous_own;
            self.rebuild_index();
        }
    }

    pub fn export_script(&self, lang: Lang) -> String {
        let mut out = String::new();
        out.push_str("# ThreadCreator Key Script\r\n");
        out.push_str("# action = key, another key (none = unbound)\r\n");
        let wide = self.actions.iter().map(|a| a.id.len()).max().unwrap_or(16);
        let mut cur_group = "";
        for a in &self.actions {
            if a.group != cur_group {
                cur_group = a.group;
                out.push_str(&format!("\r\n# ---- {} ----\r\n", cur_group));
            }
            let rhs = {
                let l = self.list(&a.id);
                if l.is_empty() { "none".to_string() } else { l.iter().map(|c| write_combo(c)).collect::<Vec<_>>().join(", ") }
            };
            let lhs = format!("{:<width$} = {rhs}", a.id, width = wide);
            out.push_str(&format!("{:<pad$} # {}\r\n", lhs, a.label(lang), pad = wide + 28));
        }
        out
    }
}
