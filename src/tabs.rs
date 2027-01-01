//! Multi-tab project management with per-tab undo/redo stacks, dirty state, zero-tab support, and session persistence.

use crate::track::TrackDoc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ProjectTab {
    pub id: u64,
    pub doc: TrackDoc,
    pub last_snapshot: String,
    pub saved_snapshot: String,
    pub file_path: Option<String>,
    pub hist: Vec<String>,
    pub fut: Vec<String>,
}

impl ProjectTab {
    pub fn new(id: u64, doc: TrackDoc, file_path: Option<String>, clean: bool) -> Self {
        let snap = doc.to_json_string();
        let saved = if clean { snap.clone() } else { String::new() };
        Self {
            id,
            doc,
            last_snapshot: snap,
            saved_snapshot: saved,
            file_path,
            hist: Vec::new(),
            fut: Vec::new(),
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.last_snapshot != self.saved_snapshot
    }

    pub fn doc_snapshot_dirty(&self) -> bool {
        self.is_dirty()
    }

    pub fn is_empty(&self) -> bool {
        self.doc.roads.is_empty() && self.doc.items.is_empty()
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedTabs {
    v: u32,
    on: usize,
    list: Vec<PersistedTabEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedTabEntry {
    #[serde(default)]
    on: Option<u8>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    clean: Option<bool>,
    #[serde(default)]
    doc: Option<String>,
}

pub struct TabManager {
    pub tabs: Vec<ProjectTab>,
    pub active_idx: usize,
    next_id: u64,
    blank_fallback: TrackDoc,
}

const MAX_HISTORY: usize = 60;

impl TabManager {
    pub fn empty() -> Self {
        Self {
            tabs: Vec::new(),
            active_idx: 0,
            next_id: 1,
            blank_fallback: TrackDoc::blank("Untitled Map", "racing"),
        }
    }

    pub fn new(initial: TrackDoc, file_path: Option<String>, clean: bool) -> Self {
        Self {
            tabs: vec![ProjectTab::new(1, initial, file_path, clean)],
            active_idx: 0,
            next_id: 2,
            blank_fallback: TrackDoc::blank("Untitled Map", "racing"),
        }
    }

    pub fn has_open_tab(&self) -> bool {
        !self.tabs.is_empty()
    }

    pub fn active_opt(&self) -> Option<&ProjectTab> {
        self.tabs.get(self.active_idx)
    }

    pub fn active_mut_opt(&mut self) -> Option<&mut ProjectTab> {
        self.tabs.get_mut(self.active_idx)
    }

    pub fn ensure_open_tab(&mut self, name: &str, mode: &str) {
        if self.tabs.is_empty() {
            let id = self.next_id;
            self.next_id += 1;
            self.tabs.push(ProjectTab::new(id, TrackDoc::blank(name, mode), None, true));
            self.active_idx = 0;
        }
    }

    pub fn doc(&self) -> &TrackDoc {
        self.tabs
            .get(self.active_idx)
            .map(|t| &t.doc)
            .unwrap_or(&self.blank_fallback)
    }

    pub fn doc_mut(&mut self) -> &mut TrackDoc {
        if let Some(tab) = self.tabs.get_mut(self.active_idx) {
            &mut tab.doc
        } else {
            &mut self.blank_fallback
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.active_opt().map(|t| t.is_dirty()).unwrap_or(false)
    }

    pub fn commit(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active_idx) else {
            return;
        };
        let snap = tab.doc.to_json_string();
        if snap != tab.last_snapshot {
            let prev = std::mem::replace(&mut tab.last_snapshot, snap);
            tab.hist.push(prev);
            if tab.hist.len() > MAX_HISTORY {
                tab.hist.remove(0);
            }
            if !tab.fut.is_empty() {
                tab.fut.clear();
                tab.fut.shrink_to_fit();
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(tab) = self.tabs.get_mut(self.active_idx) else {
            return false;
        };
        let Some(prev) = tab.hist.pop() else {
            return false;
        };
        if let Ok((doc, _)) = TrackDoc::from_json_str(&prev) {
            let cur = std::mem::replace(&mut tab.last_snapshot, prev);
            tab.fut.push(cur);
            if tab.fut.len() > MAX_HISTORY {
                tab.fut.remove(0);
            }
            tab.doc = doc;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        let Some(tab) = self.tabs.get_mut(self.active_idx) else {
            return false;
        };
        let Some(next) = tab.fut.pop() else {
            return false;
        };
        if let Ok((doc, _)) = TrackDoc::from_json_str(&next) {
            let cur = std::mem::replace(&mut tab.last_snapshot, next);
            tab.hist.push(cur);
            if tab.hist.len() > MAX_HISTORY {
                tab.hist.remove(0);
            }
            tab.doc = doc;
            true
        } else {
            false
        }
    }

    pub fn replace_doc(&mut self, doc: TrackDoc, mark_clean: bool) {
        if self.tabs.is_empty() {
            self.open(doc, None, mark_clean, true);
            return;
        }
        let tab = &mut self.tabs[self.active_idx];
        let prev = tab.last_snapshot.clone();
        let snap = doc.to_json_string();
        if !mark_clean && snap != prev {
            tab.hist.push(prev);
            if tab.hist.len() > MAX_HISTORY {
                tab.hist.remove(0);
            }
            if !tab.fut.is_empty() {
                tab.fut.clear();
                tab.fut.shrink_to_fit();
            }
        }
        tab.doc = doc;
        tab.last_snapshot = snap.clone();
        if mark_clean {
            tab.saved_snapshot = snap;
        }
    }

    pub fn add_tab(&mut self, doc: TrackDoc, file_path: Option<String>) -> usize {
        let clean = file_path.is_some();
        self.open(doc, file_path, clean, true)
    }

    pub fn switch(&mut self, idx: usize) -> bool {
        self.switch_to(idx)
    }

    pub fn close_tab(&mut self, idx: usize) {
        self.close_force(idx);
    }

    pub fn mark_saved(&mut self, file_path: Option<String>) {
        let Some(tab) = self.tabs.get_mut(self.active_idx) else {
            return;
        };
        if let Some(p) = file_path {
            tab.file_path = Some(p);
        }
        let snap = tab.doc.to_json_string();
        tab.last_snapshot = snap.clone();
        tab.saved_snapshot = snap;
    }

    pub fn names(&self) -> Vec<serde_json::Value> {
        self.mcp_names()
    }

    pub fn switch_to(&mut self, idx: usize) -> bool {
        if idx < self.tabs.len() && idx != self.active_idx {
            self.active_idx = idx;
            true
        } else {
            false
        }
    }

    pub fn step(&mut self, delta: isize) -> bool {
        if self.tabs.len() < 2 {
            return false;
        }
        let n = self.tabs.len() as isize;
        let next = ((self.active_idx as isize + delta).rem_euclid(n)) as usize;
        self.switch_to(next)
    }

    pub fn open(&mut self, doc: TrackDoc, file_path: Option<String>, clean: bool, always_new: bool) -> usize {
        if let Some(ref fp) = file_path {
            if let Some(idx) = self.tabs.iter().position(|t| t.file_path.as_deref() == Some(fp.as_str())) {
                self.active_idx = idx;
                return idx;
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        let tab = ProjectTab::new(id, doc, file_path, clean);
        if self.tabs.is_empty() {
            self.tabs.push(tab);
            self.active_idx = 0;
            return 0;
        }
        let cur = &self.tabs[self.active_idx];
        if !always_new && cur.is_empty() && cur.hist.is_empty() && cur.file_path.is_none() {
            self.tabs[self.active_idx] = tab;
            return self.active_idx;
        }
        let pos = self.active_idx + 1;
        self.tabs.insert(pos, tab);
        self.active_idx = pos;
        pos
    }

    pub fn close_force(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        self.tabs.remove(idx);
        if self.tabs.is_empty() {
            self.active_idx = 0;
        } else if self.active_idx >= self.tabs.len() {
            self.active_idx = self.tabs.len() - 1;
        } else if idx < self.active_idx {
            self.active_idx -= 1;
        }
    }

    pub fn duplicate(&mut self, idx: usize, copy_suffix: &str) {
        if idx >= self.tabs.len() {
            return;
        }
        let mut doc = self.tabs[idx].doc.clone();
        doc.name = format!("{} {copy_suffix}", doc.name);
        self.open(doc, None, false, true);
    }

    pub fn free_name(&self, base: &str) -> String {
        let mut n = 1usize;
        loop {
            let cand = if n == 1 { base.to_string() } else { format!("{base} {n}") };
            if !self.tabs.iter().any(|t| t.doc.name == cand) {
                return cand;
            }
            n += 1;
        }
    }

    pub fn serialize_tabs(&self) -> String {
        if self.tabs.is_empty() {
            return serde_json::to_string(&PersistedTabs { v: 1, on: 0, list: Vec::new() }).unwrap_or_default();
        }
        let list: Vec<PersistedTabEntry> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                if i == self.active_idx {
                    PersistedTabEntry { on: Some(1), name: None, file: None, clean: None, doc: None }
                } else {
                    PersistedTabEntry {
                        on: None,
                        name: Some(t.doc.name.clone()),
                        file: t.file_path.clone(),
                        clean: Some(!t.is_dirty()),
                        doc: Some(t.last_snapshot.clone()),
                    }
                }
            })
            .collect();
        serde_json::to_string(&PersistedTabs { v: 1, on: self.active_idx, list }).unwrap_or_default()
    }

    pub fn restore_tabs(&mut self, raw: &str) {
        if self.tabs.is_empty() {
            return;
        }
        let Ok(parsed) = serde_json::from_str::<PersistedTabs>(raw) else { return };
        if parsed.list.len() <= 1 || parsed.list.get(parsed.on).and_then(|e| e.on) != Some(1) {
            return;
        }
        let active_tab = self.tabs[self.active_idx].clone();
        let mut restored = Vec::new();
        let mut new_active = 0usize;
        for (i, entry) in parsed.list.into_iter().enumerate() {
            if i == parsed.on {
                new_active = restored.len();
                restored.push(active_tab.clone());
            } else if let Some(ref doc_str) = entry.doc {
                if let Ok((doc, _)) = TrackDoc::from_json_str(doc_str) {
                    let id = self.next_id;
                    self.next_id += 1;
                    restored.push(ProjectTab::new(id, doc, entry.file, entry.clean.unwrap_or(false)));
                }
            }
        }
        if !restored.is_empty() {
            self.tabs = restored;
            self.active_idx = new_active;
        }
    }

    pub fn mcp_names(&self) -> Vec<serde_json::Value> {
        self.tabs
            .iter()
            .enumerate()
            .map(|(i, t)| serde_json::json!({ "id": t.id, "name": t.doc.name, "active": i == self.active_idx }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_manager_and_closing_last_tab_returns_empty() {
        let mut tm = TabManager::empty();
        assert!(!tm.has_open_tab());
        assert!(!tm.is_dirty());
        assert!(!tm.undo());

        tm.open(TrackDoc::blank("Arena 1", "arena"), None, true, true);
        assert!(tm.has_open_tab());
        assert_eq!(tm.tabs.len(), 1);
        assert_eq!(tm.doc().name, "Arena 1");

        tm.close_tab(0);
        assert!(!tm.has_open_tab());
        assert!(tm.tabs.is_empty());
        assert_eq!(tm.active_idx, 0);
    }
}
