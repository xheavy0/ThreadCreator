use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const VALID_KINDS: &[&str] = &[
    "earth", "wood", "stone", "asphalt", "metal", "sand", "field", "river", "rail", "ball",
];

pub const VALID_FEATS: &[&str] = &[
    "up", "down", "gap", "drop", "dip", "hump", "tl", "tr", "verge", "brw", "brl", "brs", "tun",
    "block", "wet", "ice", "fence", "wfall",
];

pub const VALID_ITEMS: &[&str] = &[
    // Original racing items
    "kick",
    "start",
    "finish",
    "saw",
    "laser",
    "thorns",
    "cata",
    "blue",
    "orange",
    "box",
    "turbo",
    "ghump",
    "gdip",
    "turnl",
    "turnr",
    "note",
    // World, mountains, buildings, water, underground, railway & arena geometry
    "mount",
    "rock",
    "bldg",
    "bunker",
    "wall",
    "arena",
    "pine",
    "waterfall",
    "cave",
    "mineshaft",
    "train",
    // VFX & weather emitters
    "vfx_rain",
    "vfx_snow",
    "vfx_lightning",
    "vfx_storm",
    "vfx_tornado",
    // Twisted Metal vehicular combat spawns, pickups & traversal
    "spawn",
    "sprace",
    "sparena",
    "spworld",
    "spchal",
    "boss",
    "weapon",
    "heal",
    "shield",
    "portal",
    "jpad",
    // Expanded & randomized traps
    "rtrap",
    "mine",
    "flame",
    "crusher",
    "hazard",
    // Easter eggs & secrets
    "easter",
    "secretwall",
    "switch",
    // AI Blueprint & reference annotations
    "zone",
    "prompt_pin",
    "cam_pin",
    "scale_ref",
    "flow_arrow",
    // Greybox / Blockout arena landmarks & tactical volumes
    "grandstand",
    "gate",
    "lighttower",
    "fueltank",
    "container",
    "crane",
    "helipad",
    "garage",
    "safezone",
    "deathzone",
    "blockout",
    // Hierarchy / Parent Container
    "group",
    // Simple buildings of RaceEdit maps; the editor turns them into blockouts when it opens the file
    "bcube",
    "bcone",
    "bdome",
    "bcyl",
    "bcap",
];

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
    fn validates_embedded_default_track() {
        let raw = include_str!("../data/default_track.json");
        let (norm, summary) = validate_and_normalize(raw).expect("default track must be valid");
        assert!(summary.road_count >= 5);
        assert!(summary.item_count >= 50);
        assert!(summary.point_count > 100);
        assert!(!norm.is_empty());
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
    fn validates_water_vfx_rail_cave_and_surfaces() {
        let raw = r#"{
            "name": "Storm Canyon",
            "mode": "hybrid",
            "weather": "lightning",
            "laps": 2,
            "next": 30,
            "roads": [
                {"id": 1, "name": "Ice Road", "kind": "asphalt", "cond": "ice", "closed": false, "pts": [[0,0,0,24],[80,0,0,24]], "feats": [{"id": 2, "t": "wet", "a": 5, "b": 30, "h": 0}, {"id": 3, "t": "ice", "a": 35, "b": 70, "h": 0}]},
                {"id": 4, "name": "River", "kind": "river", "closed": false, "pts": [[0,40,0,28],[80,60,0,28]], "feats": []},
                {"id": 5, "name": "Rail", "kind": "rail", "closed": false, "pts": [[-50,-30,0,10],[90,-30,0,10]], "feats": []}
            ],
            "items": [
                {"id": 10, "t": "waterfall", "x": 10, "y": 40, "w": 22, "h": 26},
                {"id": 11, "t": "cave", "x": -40, "y": 20, "w": 28, "d": 24, "h": 18},
                {"id": 12, "t": "mineshaft", "x": 50, "y": 20, "w": 18, "d": 18, "h": 12},
                {"id": 13, "t": "train", "x": 20, "y": -30, "cars": 4, "speed": 18},
                {"id": 14, "t": "vfx_rain", "x": 0, "y": 0, "size": 60},
                {"id": 15, "t": "vfx_snow", "x": 40, "y": 0, "size": 60},
                {"id": 16, "t": "vfx_lightning", "x": -20, "y": 10, "size": 45},
                {"id": 17, "t": "vfx_storm", "x": 30, "y": 30, "size": 70},
                {"id": 18, "t": "vfx_tornado", "x": 0, "y": -10, "size": 32, "h": 42}
            ]
        }"#;
        let (_, summary) = validate_and_normalize(raw).expect("world & VFX track must validate");
        assert_eq!(summary.road_count, 3);
        assert_eq!(summary.feature_count, 2);
        assert_eq!(summary.item_count, 9);
    }

    #[test]
    fn validates_turn_signs_and_ball_way() {
        let raw = r#"{
            "name": "Bend",
            "next": 10,
            "roads": [
                {"id": 1, "name": "Road", "kind": "asphalt", "closed": false, "pts": [[0,0,0,24],[80,0,0,24]], "feats": []},
                {"id": 2, "name": "Ball way 1", "kind": "ball", "closed": false, "step": 5, "every": 3, "speed": 50, "pts": [[10,-20,0,3],[10,20,0,3]], "feats": []}
            ],
            "items": [
                {"id": 3, "t": "turnl", "x": 0, "y": 0, "size": 3.7, "rot": 68, "r": 1, "s": 40, "side": 13},
                {"id": 4, "t": "turnr", "x": 0, "y": 0, "size": 3.7, "rot": -68, "r": 1, "s": 40, "side": -13}
            ]
        }"#;
        let (json, summary) = validate_and_normalize(raw).expect("signs and a ball way must validate");
        assert_eq!((summary.road_count, summary.item_count), (2, 2));
        assert!(json.to_string().contains("every"));
    }

    #[test]
    fn validates_ai_blueprint_and_greybox_kit() {
        let raw = r#"{
            "name": "AI Arena Blueprint",
            "mode": "arena",
            "mood": "neon",
            "biome": "urban",
            "weather": "rain",
            "laps": 1,
            "next": 40,
            "roads": [],
            "items": [
                {"id": 1, "t": "zone", "x": 0, "y": 0, "size": 160, "title": "Industrial Core", "aiPrompt": "Rusty cyberpunk refinery"},
                {"id": 2, "t": "prompt_pin", "x": 20, "y": 30, "title": "Hero Bridge", "aiPrompt": "Collapsed steel bridge", "priority": "hero", "refImage": "C:\\refs\\bridge.png"},
                {"id": 3, "t": "cam_pin", "x": -90, "y": -90, "h": 18, "rot": 45, "title": "Entry Hero Shot"},
                {"id": 4, "t": "scale_ref", "x": 10, "y": 0, "refKind": "car"},
                {"id": 5, "t": "flow_arrow", "x": -30, "y": 20, "w": 45, "flowKind": "flank"},
                {"id": 6, "t": "grandstand", "x": 0, "y": 110, "w": 64, "d": 22, "h": 20},
                {"id": 7, "t": "gate", "x": 0, "y": -110, "w": 28, "h": 18},
                {"id": 8, "t": "lighttower", "x": 85, "y": 85, "h": 34},
                {"id": 9, "t": "fueltank", "x": -40, "y": 15, "w": 18, "d": 10, "h": 10, "destructible": true},
                {"id": 10, "t": "container", "x": 40, "y": -20, "w": 14, "d": 6, "h": 6},
                {"id": 11, "t": "crane", "x": -80, "y": 70, "w": 46, "h": 48},
                {"id": 12, "t": "helipad", "x": 90, "y": -75, "size": 30},
                {"id": 13, "t": "garage", "x": -90, "y": -10, "w": 26, "d": 20, "h": 12},
                {"id": 14, "t": "safezone", "x": 0, "y": 0, "size": 210},
                {"id": 15, "t": "deathzone", "x": 140, "y": 0, "w": 40, "d": 90},
                {"id": 16, "t": "blockout", "x": 15, "y": -55, "w": 24, "d": 24, "h": 30, "shape": "box", "title": "Hero Statue"}
            ]
        }"#;
        let (_, summary) = validate_and_normalize(raw).expect("AI blueprint doc must validate");
        assert_eq!(summary.item_count, 16);
    }

    #[test]
    fn validates_raceedit_spawns_and_simple_buildings() {
        let raw = r#"{
            "name": "RaceEdit map",
            "roads": [{"id": 1, "name": "A", "kind": "asphalt", "pa": 9, "lift": 4, "gnd": 1, "pts": [[0,0,0,20],[50,0,0,20]], "feats": []}],
            "items": [
                {"id": 2, "t": "sprace", "x": 0, "y": 0, "size": 8, "rot": 90},
                {"id": 3, "t": "sparena", "x": 10, "y": 0, "size": 8},
                {"id": 4, "t": "spworld", "x": 20, "y": 0, "size": 8},
                {"id": 5, "t": "spchal", "x": 30, "y": 0, "size": 8},
                {"id": 6, "t": "bcube", "x": 40, "y": 0, "size": 20, "w": 12, "h": 9},
                {"id": 9, "t": "group", "x": 0, "y": 0}
            ]
        }"#;
        let (norm, summary) = validate_and_normalize(raw).expect("RaceEdit map must validate");
        assert_eq!(summary.item_count, 6);
        assert_eq!(summary.spawn_count, 4);
        // What the editor converts must reach it untouched.
        assert!(norm.contains("\"pa\""));
        assert!(norm.contains("\"lift\""));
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

    #[test]
    fn strips_unknown_items_and_features() {
        let raw = r#"{
            "name": "Test",
            "laps": 3,
            "next": 10,
            "roads": [{
                "id": 1,
                "name": "R1",
                "kind": "asphalt",
                "closed": false,
                "pts": [[0,0,0,20],[10,0,0,20]],
                "feats": [
                    {"id": 2, "t": "up", "a": 0, "b": 10, "h": 5},
                    {"id": 3, "t": "unknown_feat", "a": 0, "b": 5, "h": 1}
                ]
            }],
            "items": [
                {"id": 4, "t": "start", "x": 0, "y": 0, "size": 8, "rot": 0},
                {"id": 5, "t": "mystery_item", "x": 1, "y": 1, "size": 5, "rot": 0}
            ]
        }"#;
        let (_, summary) = validate_and_normalize(raw).expect("should normalize cleanly");
        assert_eq!(summary.road_count, 1);
        assert_eq!(summary.feature_count, 1);
        assert_eq!(summary.item_count, 1);
    }
}
