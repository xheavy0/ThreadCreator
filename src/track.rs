//! Typed ThreadCreator level document model, JSON schema validator, docguard, and RaceEdit import.

use crate::catalog::{
    feat_def, item_def, ARENA_MATS, ARENA_SHAPES, BLOCK_SHAPES, FLOW_KINDS, HAZARD_MATS, LIQUIDS,
    PORTAL_PAIRS, PRIORITIES, ROCK_FORMS, ROCK_TONES, SCALE_REF_KINDS, WEAPONS,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const VALID_KINDS: &[&str] = &[
    "earth", "wood", "stone", "asphalt", "metal", "sand", "field", "river", "rail", "ball",
];

pub const VALID_FEATS: &[&str] = &[
    "up", "down", "gap", "drop", "dip", "hump", "tl", "tr", "verge", "brw", "brl", "brs", "tun",
    "block", "wet", "ice", "fence", "wfall",
];

pub const VALID_ITEMS: &[&str] = &[
    "kick", "start", "finish", "saw", "laser", "thorns", "cata", "blue", "orange", "box", "turbo",
    "ghump", "gdip", "turnl", "turnr", "note", "mount", "rock", "bldg", "bunker", "wall", "arena",
    "pine", "waterfall", "cave", "mineshaft", "train", "vfx_rain", "vfx_snow", "vfx_lightning",
    "vfx_storm", "vfx_tornado", "spawn", "sprace", "sparena", "spworld", "spchal", "boss",
    "weapon", "heal", "shield", "portal", "jpad", "rtrap", "mine", "flame", "crusher", "hazard",
    "easter", "secretwall", "switch", "zone", "prompt_pin", "cam_pin", "scale_ref", "flow_arrow",
    "grandstand", "gate", "lighttower", "fueltank", "container", "crane", "helipad", "garage",
    "safezone", "deathzone", "blockout", "group", "bcube", "bcone", "bdome", "bcyl", "bcap",
];

pub const MAP_MIN: f64 = 40.0;
pub const MAP_MAX: f64 = 4000.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackSummary {
    pub name: String,
    pub mode: String,
    pub road_count: usize,
    pub feature_count: usize,
    pub item_count: usize,
    pub point_count: usize,
    pub spawn_count: usize,
    pub trap_count: usize,
    pub easter_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct MapSize {
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DocGroup {
    pub id: u64,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlazaSpec {
    pub t: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub a: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EndShape {
    pub l: [f64; 2],
    pub r: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RoadFeat {
    #[serde(default)]
    pub id: u64,
    pub t: String,
    #[serde(default)]
    pub a: f64,
    #[serde(default)]
    pub b: f64,
    #[serde(default)]
    pub h: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thru: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mt: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Road {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub closed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond: Option<String>,
    #[serde(default)]
    pub pts: Vec<Vec<f64>>,
    #[serde(default)]
    pub feats: Vec<RoadFeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deep: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rim: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hz: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plz: Option<PlazaSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e0: Option<EndShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e1: Option<EndShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fam: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grp: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub par: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Road {
    pub fn is_wet(&self) -> bool {
        self.kind == "river"
    }
    pub fn is_ball(&self) -> bool {
        self.kind == "ball"
    }
    pub fn is_soft(&self) -> bool {
        matches!(self.kind.as_str(), "field" | "river" | "ball")
    }
    pub fn is_full(&self) -> bool {
        self.closed && self.fill == Some(true)
    }
    pub fn is_pool(&self) -> bool {
        self.kind == "river" && self.closed && self.fill == Some(true)
    }
    pub fn is_hidden(&self) -> bool {
        self.hide == Some(true)
    }
    pub fn is_locked(&self) -> bool {
        self.lock == Some(true)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackItem {
    #[serde(default)]
    pub id: u64,
    pub t: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_item_size")]
    pub size: f64,
    #[serde(default)]
    pub rot: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
    #[serde(default, rename = "zOff", skip_serializing_if = "Option::is_none")]
    pub z_off: Option<f64>,
    #[serde(default, rename = "wallH", skip_serializing_if = "Option::is_none")]
    pub wall_h: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pair: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(default, rename = "refKind", skip_serializing_if = "Option::is_none")]
    pub ref_kind: Option<String>,
    #[serde(default, rename = "flowKind", skip_serializing_if = "Option::is_none")]
    pub flow_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dist: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flat: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cars: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destructible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, rename = "targetTag", skip_serializing_if = "Option::is_none")]
    pub target_tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, rename = "aiPrompt", skip_serializing_if = "Option::is_none")]
    pub ai_prompt: Option<String>,
    #[serde(default, rename = "refImage", skip_serializing_if = "Option::is_none")]
    pub ref_image: Option<String>,
    #[serde(default, rename = "refImageData", skip_serializing_if = "Option::is_none")]
    pub ref_image_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grp: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub par: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gnd: Option<bool>,
    /// A trap or a prize that is not tied to the road: it goes anywhere and keeps its height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

fn default_item_size() -> f64 {
    8.0
}

impl TrackItem {
    pub fn new(id: u64, t: &str, x: f64, y: f64) -> Self {
        let def = item_def(t);
        Self {
            id,
            t: t.to_string(),
            x,
            y,
            size: def.map(|d| d.size).unwrap_or(8.0),
            rot: 0.0,
            w: def.and_then(|d| d.w),
            d: def.and_then(|d| d.d),
            h: def.and_then(|d| d.h),
            z_off: None,
            wall_h: def.and_then(|d| d.wall_h),
            shape: def.and_then(|d| d.shape).map(String::from),
            mat: def.and_then(|d| d.mat).map(String::from),
            weapon: def.and_then(|d| d.weapon).map(String::from),
            pair: def.and_then(|d| d.pair).map(String::from),
            form: def.and_then(|d| d.form).map(String::from),
            tone: def.and_then(|d| d.tone).map(String::from),
            color: def.and_then(|d| d.color).map(String::from),
            priority: def.and_then(|d| d.priority).map(String::from),
            ref_kind: def.and_then(|d| d.ref_kind).map(String::from),
            flow_kind: def.and_then(|d| d.flow_kind).map(String::from),
            pitch: def.and_then(|d| d.pitch),
            dist: None,
            flat: None,
            cars: def.and_then(|d| d.cars).map(|v| v as f64),
            speed: def.and_then(|d| d.speed),
            destructible: def.filter(|d| d.destructible).map(|_| true),
            hidden: def.filter(|d| d.hidden).map(|_| true),
            tag: None,
            target_tag: None,
            title: None,
            hint: None,
            reward: None,
            text: None,
            ai_prompt: None,
            ref_image: None,
            ref_image_data: None,
            r: None,
            s: None,
            side: None,
            grp: None,
            par: None,
            hide: None,
            lock: None,
            gnd: None,
            free: None,
            seed: None,
            extra: BTreeMap::new(),
        }
    }

    pub fn is_hidden(&self) -> bool {
        self.hide == Some(true)
    }
    pub fn is_locked(&self) -> bool {
        self.lock == Some(true)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackDoc {
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_mood")]
    pub mood: String,
    #[serde(default = "default_biome")]
    pub biome: String,
    #[serde(default = "default_weather")]
    pub weather: String,
    #[serde(default = "default_laps")]
    pub laps: u32,
    #[serde(default = "default_next")]
    pub next: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<MapSize>,
    #[serde(default)]
    pub roads: Vec<Road>,
    #[serde(default)]
    pub items: Vec<TrackItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<DocGroup>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpar: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

fn default_mode() -> String { "racing".to_string() }
fn default_mood() -> String { "day".to_string() }
fn default_biome() -> String { "temperate".to_string() }
fn default_weather() -> String { "clear".to_string() }
fn default_laps() -> u32 { 3 }
fn default_next() -> u64 { 1 }

impl TrackDoc {
    pub fn blank(name: impl Into<String>, mode: &str) -> Self {
        Self {
            name: name.into(),
            mode: mode.to_string(),
            mood: "day".to_string(),
            biome: "temperate".to_string(),
            weather: "clear".to_string(),
            laps: if mode == "arena" { 1 } else { 3 },
            next: 1,
            size: None,
            roads: Vec::new(),
            items: Vec::new(),
            groups: None,
            dpar: None,
            extra: BTreeMap::new(),
        }
    }

    pub fn nid(&mut self) -> u64 {
        let id = self.next.max(1);
        self.next = id + 1;
        id
    }

    pub fn road(&self, id: u64) -> Option<&Road> {
        self.roads.iter().find(|r| r.id == id)
    }

    pub fn road_mut(&mut self, id: u64) -> Option<&mut Road> {
        self.roads.iter_mut().find(|r| r.id == id)
    }

    pub fn item(&self, id: u64) -> Option<&TrackItem> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: u64) -> Option<&mut TrackItem> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn to_json_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn from_json_str(raw: &str) -> Result<(Self, Vec<String>), String> {
        let val: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
        normalize_doc_value(val, false)
    }
}

pub fn to_num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
        _ => None,
    }
}

pub fn clean_size(v: &Value) -> Option<MapSize> {
    let obj = v.as_object()?;
    let w = to_num(obj.get("w")?)?;
    let h = to_num(obj.get("h")?)?;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    Some(MapSize {
        w: w.clamp(MAP_MIN, MAP_MAX).round(),
        h: h.clamp(MAP_MIN, MAP_MAX).round(),
    })
}

fn is_hex6(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(|c| c.is_ascii_hexdigit())
}

/// Convert RaceEdit map conventions (`bcube`/`bcone`/etc., `pa`, `lift`, `order`, `name`/`z` on items) to ThreadCreator format.
pub fn from_race_edit(mut raw: Value) -> Value {
    let Some(obj) = raw.as_object_mut() else {
        return raw;
    };
    if !obj.get("roads").is_some_and(|v| v.is_array()) || !obj.get("items").is_some_and(|v| v.is_array()) {
        return raw;
    }
    let fix_common = |m: &mut Map<String, Value>| {
        if let Some(pa) = m.remove("pa") {
            if !m.contains_key("par") {
                if let Some(n) = to_num(&pa) {
                    if n > 0.0 {
                        m.insert("par".into(), Value::from(n as u64));
                    }
                }
            }
        }
        for k in ["hide", "lock", "gnd", "free"] {
            if let Some(v) = m.get(k).cloned() {
                let truthy = match v {
                    Value::Bool(b) => b,
                    Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
                    _ => false,
                };
                if truthy {
                    m.insert(k.into(), Value::Bool(true));
                } else {
                    m.remove(k);
                }
            }
        }
    };

    if let Some(roads) = obj.get_mut("roads").and_then(|v| v.as_array_mut()) {
        for r in roads.iter_mut() {
            if let Some(m) = r.as_object_mut() {
                fix_common(m);
                if let Some(lift) = m.remove("lift") {
                    let gnd = m.get("gnd").and_then(|v| v.as_bool()).unwrap_or(false);
                    if to_num(&lift).unwrap_or(0.0) > 0.0 && !gnd {
                        m.insert("air".into(), Value::Bool(true));
                    }
                }
                m.remove("gnd");
            }
        }
    }

    if let Some(items) = obj.get_mut("items").and_then(|v| v.as_array_mut()) {
        for it in items.iter_mut() {
            if let Some(m) = it.as_object_mut() {
                fix_common(m);
                if let Some(name) = m.remove("name") {
                    if !m.contains_key("title") {
                        if let Some(s) = name.as_str() {
                            if !s.is_empty() {
                                m.insert("title".into(), Value::String(s.to_string()));
                            }
                        }
                    }
                }
                if let Some(z) = m.remove("z") {
                    if !m.contains_key("zOff") {
                        if let Some(n) = to_num(&z) {
                            if n != 0.0 {
                                m.insert("zOff".into(), Value::from(n));
                            }
                        }
                    }
                }
                let t = m.get("t").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if t == "group" && m.get("size").and_then(to_num).unwrap_or(0.0) <= 0.0 {
                    m.insert("size".into(), Value::from(28.0));
                }
                let shape = match t.as_str() {
                    "bcube" => Some("box"),
                    "bcone" => Some("cone"),
                    "bdome" => Some("dome"),
                    "bcyl" => Some("cyl"),
                    "bcap" => Some("cap"),
                    _ => None,
                };
                if let Some(sh) = shape {
                    let w = m.get("size").and_then(to_num).filter(|v| *v > 0.0).unwrap_or(20.0);
                    let d = if t == "bcube" {
                        m.get("w").and_then(to_num).filter(|v| *v > 0.0).unwrap_or(w)
                    } else {
                        w
                    };
                    let h = m.get("h").and_then(to_num).unwrap_or(20.0);
                    m.insert("d".into(), Value::from(d));
                    m.insert("w".into(), Value::from(w));
                    m.insert("h".into(), Value::from(h));
                    m.insert("shape".into(), Value::String(sh.to_string()));
                    if !m.contains_key("color") {
                        m.insert("color".into(), Value::String("#c9b99b".to_string()));
                    }
                    if !m.contains_key("destructible") {
                        m.insert("destructible".into(), Value::Bool(false));
                    }
                    m.insert("t".into(), Value::String("blockout".to_string()));
                }
            }
        }
    }

    if let Some(order) = obj.remove("order").and_then(|v| v.as_array().cloned()) {
        let mut at: HashMap<u64, usize> = HashMap::new();
        for (idx, v) in order.iter().enumerate() {
            if let Some(id) = to_num(v) {
                at.insert(id as u64, idx);
            }
        }
        let sort_key = |v: &Value| -> usize {
            v.get("id")
                .and_then(to_num)
                .and_then(|id| at.get(&(id as u64)).copied())
                .unwrap_or(usize::MAX)
        };
        if let Some(roads) = obj.get_mut("roads").and_then(|v| v.as_array_mut()) {
            roads.sort_by_key(sort_key);
        }
        if let Some(items) = obj.get_mut("items").and_then(|v| v.as_array_mut()) {
            items.sort_by_key(sort_key);
        }
    }

    raw
}

pub fn apply_liquid(road: &mut Road, spec: &Map<String, Value>) -> Vec<String> {
    let mut bad = Vec::new();
    if let Some(v) = spec.get("liq") {
        let s = v.as_str().unwrap_or("");
        if !LIQUIDS.contains(&s) {
            bad.push(format!("liq must be one of {}", LIQUIDS.join(", ")));
        } else if s == "water" {
            road.liq = None;
        } else {
            road.liq = Some(s.to_string());
        }
    }
    if let Some(v) = spec.get("lc") {
        if let Some(s) = v.as_str() {
            if is_hex6(s) {
                road.lc = Some(s.to_string());
            } else {
                bad.push("lc must be a #rrggbb hex color".to_string());
            }
        } else {
            bad.push("lc must be a #rrggbb hex color".to_string());
        }
    }
    for (k, lo, hi) in [("low", 0.0, 60.0), ("deep", 0.5, 60.0), ("dmg", 0.0, 1000.0)] {
        if let Some(v) = spec.get(k) {
            match to_num(v) {
                Some(n) => {
                    let c = n.clamp(lo, hi);
                    match k {
                        "low" => road.low = Some(c),
                        "deep" => road.deep = Some(c),
                        "dmg" => road.dmg = Some(c),
                        _ => {}
                    }
                }
                None => bad.push(format!("{k} must be a number")),
            }
        }
    }
    if let Some(v) = spec.get("rim") {
        if v.as_bool() == Some(true) {
            road.rim = Some(true);
        } else {
            road.rim = None;
        }
    }
    bad
}

pub fn apply_item_spec(item: &mut TrackItem, spec: &Map<String, Value>) -> Vec<String> {
    let mut refused = Vec::new();
    let num_fields = ["size", "w", "d", "h", "zOff", "rot", "wallH", "cars", "speed", "pitch", "dist"];
    for k in num_fields {
        if let Some(v) = spec.get(k) {
            match to_num(v) {
                None => refused.push(format!("{}.{k}: must be a number", item.t)),
                Some(n) if matches!(k, "size" | "w" | "d") && n <= 0.0 => {
                    refused.push(format!("{}.{k}: must be greater than 0", item.t));
                }
                Some(n) => match k {
                    "size" => item.size = n,
                    "w" => item.w = Some(n),
                    "d" => item.d = Some(n),
                    "h" => item.h = Some(n),
                    "zOff" => item.z_off = Some(n),
                    "rot" => item.rot = n,
                    "wallH" => item.wall_h = Some(n),
                    "cars" => item.cars = Some(n),
                    "speed" => item.speed = Some(n),
                    "pitch" => item.pitch = Some(n),
                    "dist" => item.dist = Some(n),
                    _ => {}
                },
            }
        }
    }
    let text_fields = ["aiPrompt", "refImage", "tag", "targetTag", "title", "hint", "reward", "text"];
    for k in text_fields {
        if let Some(v) = spec.get(k) {
            let s = v.as_str().map(String::from).unwrap_or_else(|| if v.is_null() { String::new() } else { v.to_string() });
            match k {
                "aiPrompt" => item.ai_prompt = Some(s),
                "refImage" => item.ref_image = Some(s),
                "tag" => item.tag = Some(s),
                "targetTag" => item.target_tag = Some(s),
                "title" => item.title = Some(s),
                "hint" => item.hint = Some(s),
                "reward" => item.reward = Some(s),
                "text" => item.text = Some(s),
                _ => {}
            }
        }
    }
    for k in ["destructible", "hidden", "flat"] {
        if let Some(v) = spec.get(k) {
            let b = v.as_bool() == Some(true) || v.as_str() == Some("true");
            match k {
                "destructible" => item.destructible = Some(b),
                "hidden" => item.hidden = Some(b),
                "flat" if item.t == "cam_pin" => item.flat = if b { Some(true) } else { None },
                _ => {}
            }
        }
    }
    if spec.contains_key("free") && !crate::road_hold::has_tie(&item.t) {
        refused.push(format!("{}.free: only traps and prizes have it", item.t));
    }
    let check_enum = |k: &str, allowed: Option<&[&str]>, refused: &mut Vec<String>| -> Option<String> {
        let v = spec.get(k)?;
        let Some(allowed) = allowed else {
            refused.push(format!("{}.{k}: not used by this type", item.t));
            return None;
        };
        let s = v.as_str().unwrap_or("");
        if allowed.contains(&s) {
            Some(s.to_string())
        } else {
            refused.push(format!("{}.{k}: must be one of {}", item.t, allowed.join(", ")));
            None
        }
    };
    let shape_allowed = match item.t.as_str() {
        "arena" => Some(ARENA_SHAPES),
        "zone" => Some(&["circle", "rect"][..]),
        "blockout" => Some(BLOCK_SHAPES),
        _ => None,
    };
    if let Some(v) = check_enum("shape", shape_allowed, &mut refused) { item.shape = Some(v); }
    let mat_allowed = match item.t.as_str() {
        "arena" => Some(ARENA_MATS),
        "hazard" => Some(HAZARD_MATS),
        _ => None,
    };
    if let Some(v) = check_enum("mat", mat_allowed, &mut refused) { item.mat = Some(v); }
    if let Some(v) = check_enum("form", if item.t == "rock" { Some(ROCK_FORMS) } else { None }, &mut refused) { item.form = Some(v); }
    if let Some(v) = check_enum("tone", if item.t == "rock" { Some(ROCK_TONES) } else { None }, &mut refused) { item.tone = Some(v); }
    if let Some(v) = check_enum("weapon", Some(WEAPONS), &mut refused) { item.weapon = Some(v); }
    if let Some(v) = check_enum("pair", Some(PORTAL_PAIRS), &mut refused) { item.pair = Some(v); }
    if let Some(v) = check_enum("priority", Some(PRIORITIES), &mut refused) { item.priority = Some(v); }
    if let Some(v) = check_enum("refKind", Some(SCALE_REF_KINDS), &mut refused) { item.ref_kind = Some(v); }
    if let Some(v) = check_enum("flowKind", Some(FLOW_KINDS), &mut refused) { item.flow_kind = Some(v); }

    if let Some(v) = spec.get("color") {
        if let Some(s) = v.as_str() {
            if is_hex6(s) {
                item.color = Some(s.to_string());
            } else {
                refused.push(format!("{}.color: must be a #rrggbb hex color", item.t));
            }
        } else {
            refused.push(format!("{}.color: must be a #rrggbb hex color", item.t));
        }
    }
    refused
}

pub fn clean_points(pts: &Value, label: &str) -> Result<Vec<Vec<f64>>, String> {
    let arr = pts
        .as_array()
        .filter(|a| a.len() >= 2)
        .ok_or_else(|| format!("{label}: pts must have at least 2 [x, y, z, width] points"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, p) in arr.iter().enumerate() {
        let pa = p
            .as_array()
            .ok_or_else(|| format!("{label}: point #{i} needs numeric x and y"))?;
        let x = pa.first().and_then(to_num).ok_or_else(|| format!("{label}: point #{i} needs numeric x and y"))?;
        let y = pa.get(1).and_then(to_num).ok_or_else(|| format!("{label}: point #{i} needs numeric x and y"))?;
        let z = pa.get(2).and_then(to_num).unwrap_or(0.0);
        let w = pa.get(3).and_then(to_num).filter(|v| *v > 0.0).unwrap_or(24.0);
        let mut row = vec![x, y, z, w];
        if pa.len() > 4 {
            let take = pa.len().min(11) - 4;
            let more: Vec<f64> = (0..take).map(|k| pa.get(4 + k).and_then(to_num).unwrap_or(0.0)).collect();
            if more.iter().any(|v| *v != 0.0) {
                row.extend(more);
            }
        }
        out.push(row);
    }
    Ok(out)
}

pub fn clean_feats(feats: Option<&Value>, issues: &mut Vec<String>, label: &str) -> Vec<RoadFeat> {
    let mut out = Vec::new();
    let Some(arr) = feats.and_then(|v| v.as_array()) else {
        return out;
    };
    for f in arr {
        let t = f.get("t").and_then(|v| v.as_str()).unwrap_or("");
        let Some(def) = feat_def(t) else {
            issues.push(format!("{label}: unknown feature \"{t}\" skipped"));
            continue;
        };
        let a = f.get("a").and_then(to_num);
        let b = f.get("b").and_then(to_num);
        let (Some(a), Some(b)) = (a, b) else {
            issues.push(format!("{label}: feature \"{t}\" skipped, needs numeric a and b"));
            continue;
        };
        let mut rf: RoadFeat = serde_json::from_value(f.clone()).unwrap_or(RoadFeat {
            id: 0,
            t: t.to_string(),
            a,
            b,
            h: def.default_h,
            w: None,
            sd: None,
            on: None,
            thru: None,
            by: None,
            mt: None,
            extra: BTreeMap::new(),
        });
        rf.a = a;
        rf.b = b;
        rf.h = f.get("h").and_then(to_num).unwrap_or(def.default_h);
        if def.side {
            rf.w = Some(f.get("w").and_then(to_num).unwrap_or(def.default_w));
            let sd = rf.sd.as_deref().unwrap_or("both");
            rf.sd = Some(if matches!(sd, "both" | "left" | "right") { sd } else { "both" }.to_string());
        }
        if def.fence {
            let sd = rf.sd.as_deref().unwrap_or("both");
            rf.sd = Some(if matches!(sd, "both" | "left" | "right") { sd } else { "both" }.to_string());
            let on = rf.on.as_deref().unwrap_or("road");
            rf.on = Some(if on == "verge" { "verge" } else { "road" }.to_string());
        }
        out.push(rf);
    }
    out
}

/// Full document normalization matching `docguard.js` + `raceedit.js`.
pub fn normalize_doc_value(raw: Value, strict: bool) -> Result<(TrackDoc, Vec<String>), String> {
    if !raw.is_object() {
        return Err("Map must be a JSON object".to_string());
    }
    let raw = from_race_edit(raw);
    let obj = raw.as_object().ok_or_else(|| "Map must be a JSON object".to_string())?;
    let mut issues = Vec::new();
    let mut used: HashSet<u64> = HashSet::new();
    let mut max_used: u64 = 0;

    let mut claim_id = |id_opt: Option<u64>| -> Option<u64> {
        if let Some(id) = id_opt {
            if id > 0 && !used.contains(&id) {
                used.insert(id);
                max_used = max_used.max(id);
                return Some(id);
            }
        }
        None
    };

    let mut roads = Vec::new();
    let mut road_ids = HashSet::new();
    if let Some(raw_roads) = obj.get("roads").and_then(|v| v.as_array()) {
        for (i, rv) in raw_roads.iter().enumerate() {
            let label = format!("road #{i}");
            let res: Result<Road, String> = (|| {
                let kind = rv.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                if !VALID_KINDS.contains(&kind) {
                    return Err(format!("{label}: unknown kind \"{kind}\""));
                }
                let pts = clean_points(rv.get("pts").unwrap_or(&Value::Null), &label)?;
                let feats = clean_feats(rv.get("feats"), &mut issues, &label);
                let mut road: Road = serde_json::from_value(rv.clone()).unwrap_or(Road {
                    id: 0,
                    name: String::new(),
                    kind: kind.to_string(),
                    closed: false,
                    fill: None,
                    cond: None,
                    pts: Vec::new(),
                    feats: Vec::new(),
                    own: None,
                    step: None,
                    every: None,
                    speed: None,
                    slow: None,
                    liq: None,
                    lc: None,
                    low: None,
                    deep: None,
                    dmg: None,
                    rim: None,
                    auto: None,
                    hz: None,
                    ring: None,
                    plz: None,
                    e0: None,
                    e1: None,
                    fam: None,
                    lane: None,
                    grp: None,
                    par: None,
                    hide: None,
                    lock: None,
                    air: None,
                    extra: BTreeMap::new(),
                });
                road.kind = kind.to_string();
                road.pts = pts;
                road.feats = feats;
                if road.e0.as_ref().and_then(|e| e.one) == Some(true) {
                    road.e0 = None;
                }
                if road.e1.as_ref().and_then(|e| e.one) == Some(true) {
                    road.e1 = None;
                }
                if let Some(id) = claim_id(rv.get("id").and_then(to_num).map(|n| n as u64)) {
                    road.id = id;
                    road_ids.insert(id);
                } else {
                    road.id = 0;
                }
                Ok(road)
            })();
            match res {
                Ok(r) => roads.push(r),
                Err(e) => {
                    if strict {
                        return Err(e);
                    }
                    issues.push(e);
                }
            }
        }
    }

    let mut items = Vec::new();
    if let Some(raw_items) = obj.get("items").and_then(|v| v.as_array()) {
        for (i, iv) in raw_items.iter().enumerate() {
            let t = iv.get("t").and_then(|v| v.as_str()).unwrap_or("");
            let Some(def) = item_def(t) else {
                issues.push(format!("item #{i}: unknown type \"{t}\" skipped"));
                continue;
            };
            let mut it: TrackItem = serde_json::from_value(iv.clone()).unwrap_or_else(|_| {
                TrackItem::new(0, t, iv.get("x").and_then(to_num).unwrap_or(0.0), iv.get("y").and_then(to_num).unwrap_or(0.0))
            });
            it.t = t.to_string();
            if it.size <= 0.0 || !it.size.is_finite() {
                it.size = def.size;
            }
            if !it.rot.is_finite() {
                it.rot = 0.0;
            }
            if let Some(rid) = it.r {
                if !road_ids.contains(&rid) {
                    it.r = None;
                    it.s = None;
                    it.side = None;
                } else {
                    it.s.get_or_insert(0.0);
                    it.side.get_or_insert(0.0);
                }
            }
            if let Some(id) = claim_id(iv.get("id").and_then(to_num).map(|n| n as u64)) {
                it.id = id;
            } else {
                it.id = 0;
            }
            items.push(it);
        }
    }

    for r in &mut roads {
        for f in &mut r.feats {
            if let Some(id) = claim_id(if f.id > 0 { Some(f.id) } else { None }) {
                f.id = id;
            } else {
                f.id = 0;
            }
        }
    }

    let mut next = obj
        .get("next")
        .and_then(to_num)
        .map(|n| n.max(1.0) as u64)
        .unwrap_or(1)
        .max(max_used + 1);
    for r in &mut roads {
        if r.id == 0 {
            r.id = next;
            next += 1;
        }
        for f in &mut r.feats {
            if f.id == 0 {
                f.id = next;
                next += 1;
            }
        }
    }
    for it in &mut items {
        if it.id == 0 {
            it.id = next;
            next += 1;
        }
    }

    let mut groups_map: HashMap<u64, DocGroup> = HashMap::new();
    if let Some(arr) = obj.get("groups").and_then(|v| v.as_array()) {
        for g in arr {
            if let Some(id) = g.get("id").and_then(to_num).map(|n| n as u64).filter(|&n| n > 0) {
                groups_map.entry(id).or_insert_with(|| DocGroup {
                    id,
                    name: g.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                });
            }
        }
    }
    for r in &mut roads {
        if let Some(g) = r.grp {
            if !groups_map.contains_key(&g) { r.grp = None; }
        }
    }
    for it in &mut items {
        if let Some(g) = it.grp {
            if !groups_map.contains_key(&g) { it.grp = None; }
        }
    }

    // Break parent cycles & dangling parents
    let mut par_map: HashMap<u64, Option<u64>> = HashMap::new();
    for r in &roads { par_map.insert(r.id, r.par); }
    for it in &items { par_map.insert(it.id, it.par); }
    let valid_par = |id: u64, par: u64| -> bool {
        if !par_map.contains_key(&par) || id == par {
            return false;
        }
        let mut cur = Some(par);
        let mut steps = 0;
        while let Some(c) = cur {
            if c == id { return false; }
            steps += 1;
            if steps > par_map.len() + 2 { return false; }
            cur = par_map.get(&c).copied().flatten();
        }
        true
    };
    for r in &mut roads {
        if let Some(p) = r.par {
            if !valid_par(r.id, p) { r.par = None; }
        }
    }
    for it in &mut items {
        if let Some(p) = it.par {
            if !valid_par(it.id, p) { it.par = None; }
        }
    }

    let size = obj.get("size").and_then(clean_size);
    let groups = if groups_map.is_empty() {
        None
    } else {
        let mut gv: Vec<DocGroup> = groups_map.into_values().collect();
        gv.sort_by_key(|g| g.id);
        Some(gv)
    };
    let mode = obj
        .get("mode")
        .and_then(|v| v.as_str())
        .filter(|m| matches!(*m, "racing" | "arena" | "hybrid"))
        .unwrap_or("racing")
        .to_string();
    let mood = obj
        .get("mood")
        .and_then(|v| v.as_str())
        .filter(|m| matches!(*m, "day" | "sunset" | "night" | "neon" | "fog"))
        .unwrap_or("day")
        .to_string();
    let biome = obj
        .get("biome")
        .and_then(|v| v.as_str())
        .filter(|b| matches!(*b, "temperate" | "desert" | "arctic" | "urban" | "volcanic"))
        .unwrap_or("temperate")
        .to_string();
    let weather = obj
        .get("weather")
        .and_then(|v| v.as_str())
        .filter(|w| matches!(*w, "clear" | "rain" | "snow" | "lightning" | "storm"))
        .unwrap_or("clear")
        .to_string();
    let name = obj.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let laps = obj.get("laps").and_then(to_num).map(|n| n.round().max(1.0) as u32).unwrap_or(1);
    let dpar = obj.get("dpar").and_then(to_num).map(|n| n as u64).filter(|id| par_map.contains_key(id));

    Ok((
        TrackDoc {
            name,
            mode,
            mood,
            biome,
            weather,
            laps,
            next,
            size,
            roads,
            items,
            groups,
            dpar,
            extra: BTreeMap::new(),
        },
        issues,
    ))
}

/// Validates and normalizes a ThreadCreator JSON string (100% backward-compatible with track_drawer.html).
pub fn validate_and_normalize(raw_json: &str) -> Result<(String, TrackSummary), String> {
    let mut doc: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid JSON: {e}"))?;

    let obj = doc
        .as_object_mut()
        .ok_or_else(|| "Track root must be a JSON object".to_string())?;

    let name = obj
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Untitled Track")
        .to_string();

    let mode = obj
        .get("mode")
        .and_then(|v| v.as_str())
        .filter(|m| matches!(*m, "racing" | "arena" | "hybrid"))
        .unwrap_or("racing")
        .to_string();

    let roads = obj
        .get_mut("roads")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| "Track file is missing 'roads' array".to_string())?;

    let mut feature_count = 0usize;
    let mut point_count = 0usize;

    for (idx, road) in roads.iter_mut().enumerate() {
        let robj = road
            .as_object_mut()
            .ok_or_else(|| format!("Road #{idx} must be an object"))?;

        let kind = robj
            .get("kind")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Road #{idx} is missing 'kind'"))?;
        if !VALID_KINDS.contains(&kind) {
            return Err(format!("Road #{idx} has unsupported kind '{kind}'"));
        }

        let pts = robj
            .get("pts")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("Road #{idx} is missing 'pts'"))?;
        if pts.len() < 2 {
            return Err(format!("Road #{idx} must have at least 2 points"));
        }
        point_count += pts.len();

        if let Some(feats) = robj.get_mut("feats").and_then(|v| v.as_array_mut()) {
            feats.retain(|f| {
                f.get("t")
                    .and_then(|v| v.as_str())
                    .is_some_and(|t| VALID_FEATS.contains(&t))
            });
            feature_count += feats.len();
        } else {
            robj.insert("feats".to_string(), Value::Array(Vec::new()));
        }
    }

    let road_count = roads.len();

    let items = obj
        .get_mut("items")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| "Track file is missing 'items' array".to_string())?;

    items.retain(|it| {
        it.get("t")
            .and_then(|v| v.as_str())
            .is_some_and(|t| VALID_ITEMS.contains(&t))
    });

    let mut spawn_count = 0usize;
    let mut trap_count = 0usize;
    let mut easter_count = 0usize;
    for it in items.iter() {
        if let Some(t) = it.get("t").and_then(|v| v.as_str()) {
            if matches!(t, "spawn" | "sprace" | "sparena" | "spworld" | "spchal") {
                spawn_count += 1;
            }
            if matches!(
                t,
                "saw" | "laser" | "thorns" | "cata" | "rtrap" | "mine" | "flame" | "crusher" | "hazard"
            ) {
                trap_count += 1;
            }
            if matches!(t, "easter" | "secretwall") {
                easter_count += 1;
            }
        }
    }

    let item_count = items.len();
    let normalized = serde_json::to_string(&doc).map_err(|e| format!("Serialize error: {e}"))?;
    Ok((
        normalized,
        TrackSummary {
            name,
            mode,
            road_count,
            feature_count,
            item_count,
            point_count,
            spawn_count,
            trap_count,
            easter_count,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_blank_and_preset_tracks() {
        let blank = TrackDoc::blank("Test Map", "arena");
        let raw = blank.to_json_string();
        let (norm, summary) = validate_and_normalize(&raw).expect("blank track must be valid");
        assert_eq!(summary.road_count, 0);
        assert_eq!(summary.item_count, 0);
        assert!(!norm.is_empty());

        let col = crate::presets::build_preset("coliseum", crate::i18n::Lang::En, "");
        let (doc, _) = normalize_doc_value(col, false).expect("coliseum preset must normalize");
        assert!(!doc.roads.is_empty());
        assert!(!doc.items.is_empty());
    }

    #[test]
    fn validates_twisted_metal_arena_objects() {
        let raw = r#"{
            "name": "Coliseum",
            "mode": "arena",
            "laps": 1,
            "next": 20,
            "roads": [],
            "items": [
                {"id": 1, "t": "arena", "x": 0, "y": 0, "size": 180, "shape": "oct", "wallH": 12, "mat": "concrete"},
                {"id": 2, "t": "mount", "x": 220, "y": 140, "size": 120, "h": 85},
                {"id": 3, "t": "bldg", "x": -90, "y": 40, "w": 32, "d": 28, "h": 45, "destructible": true},
                {"id": 4, "t": "spawn", "x": 0, "y": -60, "size": 10, "rot": 90},
                {"id": 5, "t": "rtrap", "x": 25, "y": 10, "size": 12},
                {"id": 6, "t": "easter", "x": -40, "y": -40, "size": 5, "title": "Sweet Tooth Trophy", "hidden": true},
                {"id": 7, "t": "secretwall", "x": -30, "y": -40, "w": 18, "h": 10}
            ]
        }"#;
        let (_, summary) = validate_and_normalize(raw).expect("arena track must validate");
        assert_eq!(summary.mode, "arena");
        assert_eq!(summary.item_count, 7);
        assert_eq!(summary.spawn_count, 1);
        assert_eq!(summary.trap_count, 1);
        assert_eq!(summary.easter_count, 2);
    }

    #[test]
    fn validates_raceedit_conversion() {
        let raw = r#"{
            "name": "RaceEdit map",
            "roads": [{"id": 1, "name": "A", "kind": "asphalt", "pa": 9, "lift": 4, "gnd": 1, "pts": [[0,0,0,20],[50,0,0,20]], "feats": []}],
            "items": [
                {"id": 2, "t": "sprace", "x": 0, "y": 0, "size": 8, "rot": 90},
                {"id": 6, "t": "bcube", "x": 40, "y": 0, "size": 20, "w": 12, "h": 9},
                {"id": 9, "t": "group", "x": 0, "y": 0}
            ]
        }"#;
        let (doc, _) = TrackDoc::from_json_str(raw).expect("RaceEdit map converts");
        assert_eq!(doc.roads[0].par, Some(9));
        let b = doc.item(6).unwrap();
        assert_eq!(b.t, "blockout");
        assert_eq!(b.shape.as_deref(), Some("box"));
    }

    #[test]
    fn rejects_invalid_track() {
        assert!(validate_and_normalize("{}").is_err());
        assert!(
            validate_and_normalize(
                r#"{"roads":[{"kind":"lava","pts":[[0,0,0,10],[1,1,0,10]]}],"items":[]}"#
            )
            .is_err()
        );
    }
}
