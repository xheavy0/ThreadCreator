//! Complete ThreadCreator catalogs: road kinds, features, items, moods, biomes, tool slots, colors.

#[derive(Debug, Clone, Copy)]
pub struct WorldMoodSpec {
    pub id: &'static str,
    pub sky: [f32; 3],
    pub amb: f32,
    pub sun: f32,
    pub rim: f32,
    pub fog_start: f32,
    pub sun_dir: [f32; 3],
}

pub const WORLD_MOODS: &[WorldMoodSpec] = &[
    WorldMoodSpec { id: "day",    sky: [0.22, 0.27, 0.31], amb: 0.46, sun: 0.62, rim: 0.14, fog_start: 0.32, sun_dir: [-0.45, -0.35, 0.82] },
    WorldMoodSpec { id: "sunset", sky: [0.34, 0.19, 0.16], amb: 0.42, sun: 0.66, rim: 0.24, fog_start: 0.26, sun_dir: [-0.82, -0.32, 0.42] },
    WorldMoodSpec { id: "night",  sky: [0.06, 0.08, 0.13], amb: 0.26, sun: 0.28, rim: 0.26, fog_start: 0.24, sun_dir: [0.35, -0.45, 0.82] },
    WorldMoodSpec { id: "neon",   sky: [0.09, 0.07, 0.16], amb: 0.30, sun: 0.34, rim: 0.36, fog_start: 0.22, sun_dir: [0.55, 0.40, 0.72] },
    WorldMoodSpec { id: "fog",    sky: [0.27, 0.31, 0.34], amb: 0.50, sun: 0.36, rim: 0.10, fog_start: 0.12, sun_dir: [-0.30, -0.25, 0.90] },
];

pub fn world_mood(id: &str) -> WorldMoodSpec {
    WORLD_MOODS.iter().copied().find(|m| m.id == id).unwrap_or(WORLD_MOODS[0])
}

#[derive(Debug, Clone, Copy)]
pub struct BiomeSpec {
    pub id: &'static str,
    pub low: [u8; 3],
    pub mid: [u8; 3],
    pub high: [u8; 3],
}

pub const BIOMES: &[BiomeSpec] = &[
    BiomeSpec { id: "temperate", low: [48, 66, 54],   mid: [86, 82, 66],   high: [120, 118, 124] },
    BiomeSpec { id: "desert",    low: [118, 94, 62],  mid: [148, 110, 72], high: [156, 134, 108] },
    BiomeSpec { id: "arctic",    low: [116, 136, 152],mid: [176, 198, 214],high: [224, 238, 248] },
    BiomeSpec { id: "urban",     low: [42, 46, 52],   mid: [58, 63, 72],   high: [86, 92, 102] },
    BiomeSpec { id: "volcanic",  low: [34, 32, 36],   mid: [62, 44, 42],   high: [108, 64, 52] },
];

pub fn biome_palette(id: &str) -> BiomeSpec {
    BIOMES.iter().copied().find(|b| b.id == id).unwrap_or(BIOMES[0])
}

pub const WEATHERS: &[&str] = &["clear", "rain", "snow", "lightning", "storm"];
pub const ROAD_KINDS: &[&str] = &["earth", "wood", "stone", "asphalt", "metal", "sand", "field", "river", "rail", "ball"];
pub const ROAD_CONDS: &[&str] = &["dry", "wet", "ice"];
pub const LIQUIDS: &[&str] = &["water", "lava", "acid", "poison", "oil", "mud", "swamp", "custom"];
pub const ROCK_FORMS: &[&str] = &["boulder", "slab", "spire", "pile", "pillars", "arch", "pebbles"];
pub const ROCK_TONES: &[&str] = &["grey", "sand", "dark", "red", "moss"];
pub const ARENA_SHAPES: &[&str] = &["oct", "circle", "rect"];
pub const ARENA_MATS: &[&str] = &["concrete", "asphalt", "metal", "sand", "earth"];
pub const HAZARD_MATS: &[&str] = &["lava", "acid", "electric"];
pub const WEAPONS: &[&str] = &["missile", "homing", "napalm", "mg", "freeze", "ricochet", "lightning"];
pub const PORTAL_PAIRS: &[&str] = &["A", "B", "C", "D"];
pub const PRIORITIES: &[&str] = &["hero", "gameplay", "detail"];
pub const SCALE_REF_KINDS: &[&str] = &["car", "truck", "human"];
pub const FLOW_KINDS: &[&str] = &["route", "flank", "sightline", "ambush"];
pub const BLOCK_SHAPES: &[&str] = &["box", "cyl", "ramp", "cone", "dome", "cap"];
pub const RANDOM_TRAP_POOL: &[&str] = &["rtrap", "mine", "flame", "saw", "thorns", "laser", "crusher", "hazard", "cata"];

pub const SWATCHES: &[&str] = &[
    "#d4ff3a", "#38bdf8", "#c084fc", "#fb923c", "#ff4d6d", "#47d98c",
    "#f5c451", "#60a5fa", "#a855f7", "#f97316", "#ef4444", "#14b8a6",
    "#fde047", "#93c5fd", "#e9d5ff", "#fdba74", "#fda4af", "#86efac",
    "#f1f2f4", "#94a3b8", "#64748b", "#475569", "#2b2f3a", "#16181f",
];

pub fn kind_color(kind: &str) -> &'static str {
    match kind {
        "earth" => "#94795a",
        "wood" => "#b27a43",
        "stone" => "#8c9399",
        "asphalt" => "#424852",
        "metal" => "#667584",
        "sand" => "#c9a66b",
        "field" => "#5d8a45",
        "river" => "#1d8cd8",
        "rail" => "#59534c",
        "ball" => "#6b5440",
        _ => "#424852",
    }
}

pub fn arena_mat_color(mat: &str) -> &'static str {
    match mat {
        "concrete" => "#5c626b",
        "asphalt" => "#373c44",
        "metal" => "#536270",
        "sand" => "#b5945d",
        "earth" => "#866c50",
        _ => "#5c626b",
    }
}

pub fn hazard_colors(mat: &str) -> [&'static str; 3] {
    match mat {
        "acid" => ["#76e619", "#d4ff3a", "#1d3614"],
        "electric" => ["#22b8ff", "#a8f0ff", "#13283d"],
        _ => ["#ff4d1a", "#ffaa2b", "#4d1b10"],
    }
}

pub fn weapon_color(w: &str) -> &'static str {
    match w {
        "missile" => "#ff5238",
        "homing" => "#ffd34d",
        "napalm" => "#ff8c24",
        "mg" => "#74e864",
        "freeze" => "#58d6ff",
        "ricochet" => "#c084fc",
        "lightning" => "#fff066",
        _ => "#ff6b35",
    }
}

pub fn portal_color(pair: &str) -> &'static str {
    match pair {
        "A" => "#38bdf8",
        "B" => "#e879f9",
        "C" => "#d4ff3a",
        "D" => "#fb923c",
        _ => "#c084fc",
    }
}

pub fn flow_color(kind: &str) -> &'static str {
    match kind {
        "flank" => "#d4ff3a",
        "sightline" => "#ff5c6c",
        "ambush" => "#f5c451",
        _ => "#38bdf8",
    }
}

pub fn spawn_tint(t: &str) -> Option<&'static str> {
    match t {
        "sprace" => Some("#2fae62"),
        "sparena" => Some("#e0402f"),
        "spworld" => Some("#2f8fe0"),
        "spchal" => Some("#e0a21c"),
        _ => None,
    }
}

pub fn rock_tones_rgb(tone: &str) -> [&'static str; 3] {
    match tone {
        "sand" => ["#8f7650", "#a98d63", "#c7ad83"],
        "dark" => ["#2c2f36", "#3f444e", "#59606c"],
        "red" => ["#6e3a2b", "#8a4a36", "#a9654c"],
        "moss" => ["#4b5347", "#5f6a58", "#6f8a4e"],
        _ => ["#58616b", "#6b747f", "#8a949f"],
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LiquidLook {
    pub c: &'static str,
    pub edge: &'static str,
    pub hi: &'static str,
    pub bank: &'static str,
    pub default_dmg: f64,
}

pub fn liquid_look(liq: &str) -> LiquidLook {
    match liq {
        "lava" => LiquidLook { c: "#ff5416", edge: "#6b1f0c", hi: "#ffd34d", bank: "#3a2a26", default_dmg: 40.0 },
        "acid" => LiquidLook { c: "#86d916", edge: "#2f5208", hi: "#ecffa0", bank: "#5a6142", default_dmg: 25.0 },
        "poison" => LiquidLook { c: "#9a4fd6", edge: "#3f1763", hi: "#e5c2ff", bank: "#544a5e", default_dmg: 15.0 },
        "oil" => LiquidLook { c: "#1f2029", edge: "#0b0b10", hi: "#7b6fb0", bank: "#45423d", default_dmg: 0.0 },
        "mud" => LiquidLook { c: "#6a4a2c", edge: "#38250f", hi: "#9a7550", bank: "#57432c", default_dmg: 0.0 },
        "swamp" => LiquidLook { c: "#4d6438", edge: "#232f17", hi: "#9db566", bank: "#4a4a30", default_dmg: 5.0 },
        _ => LiquidLook { c: "#1d8cd8", edge: "#0e4c73", hi: "#bae6fd", bank: "#6f7b72", default_dmg: 0.0 },
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FeatDef {
    pub id: &'static str,
    pub color: &'static str,
    pub step: i8,   // +1 up, -1 down/gap/drop/wfall, 0 none
    pub bell: i8,   // +1 hump, -1 dip, 0 none
    pub tilt: i8,   // +1 tl, -1 tr, 0 none
    pub side: bool, // verge
    pub fence: bool,
    pub hole: bool, // gap
    pub default_h: f64,
    pub default_w: f64,
    pub default_d: f64,
}

pub const FEAT_DEFS: &[FeatDef] = &[
    FeatDef { id: "up",    color: "#ff9a4d", step: 1,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 8.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "down",  color: "#58b7ff", step: -1, bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 8.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "gap",   color: "#ff5470", step: -1, bell: 0,  tilt: 0,  side: false, fence: false, hole: true,  default_h: 3.0,  default_w: 0.0,  default_d: 14.0 },
    FeatDef { id: "drop",  color: "#d774ff", step: -1, bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 5.0,  default_w: 0.0,  default_d: 10.0 },
    FeatDef { id: "dip",   color: "#4fd0c4", step: 0,  bell: -1, tilt: 0,  side: false, fence: false, hole: false, default_h: 2.0,  default_w: 0.0,  default_d: 40.0 },
    FeatDef { id: "hump",  color: "#e6c14d", step: 0,  bell: 1,  tilt: 0,  side: false, fence: false, hole: false, default_h: 2.0,  default_w: 0.0,  default_d: 40.0 },
    FeatDef { id: "tl",    color: "#ffd9f0", step: 0,  bell: 0,  tilt: 1,  side: false, fence: false, hole: false, default_h: 15.0, default_w: 0.0,  default_d: 50.0 },
    FeatDef { id: "tr",    color: "#c9e4ff", step: 0,  bell: 0,  tilt: -1, side: false, fence: false, hole: false, default_h: 15.0, default_w: 0.0,  default_d: 50.0 },
    FeatDef { id: "verge", color: "#8fcf6a", step: 0,  bell: 0,  tilt: 0,  side: true,  fence: false, hole: false, default_h: 40.0, default_w: 12.0, default_d: 80.0 },
    FeatDef { id: "brw",   color: "#d59a5b", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 40.0 },
    FeatDef { id: "brl",   color: "#c98a4a", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 90.0 },
    FeatDef { id: "brs",   color: "#b9c2c6", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 50.0 },
    FeatDef { id: "tun",   color: "#8d86c9", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "block", color: "#ff4b3a", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 40.0 },
    FeatDef { id: "wet",   color: "#38bdf8", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "ice",   color: "#a5f3fc", step: 0,  bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 0.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "fence", color: "#f2c46b", step: 0,  bell: 0,  tilt: 0,  side: false, fence: true,  hole: false, default_h: 2.0,  default_w: 0.0,  default_d: 60.0 },
    FeatDef { id: "wfall", color: "#bfe9ff", step: -1, bell: 0,  tilt: 0,  side: false, fence: false, hole: false, default_h: 10.0, default_w: 0.0,  default_d: 2.0 },
];

pub fn feat_def(id: &str) -> Option<&'static FeatDef> {
    FEAT_DEFS.iter().find(|f| f.id == id)
}

#[derive(Debug, Clone, Copy)]
pub struct ItemDef {
    pub id: &'static str,
    pub group: &'static str,
    pub size: f64,
    pub w: Option<f64>,
    pub d: Option<f64>,
    pub h: Option<f64>,
    pub wall_h: Option<f64>,
    pub shape: Option<&'static str>,
    pub mat: Option<&'static str>,
    pub weapon: Option<&'static str>,
    pub pair: Option<&'static str>,
    pub form: Option<&'static str>,
    pub tone: Option<&'static str>,
    pub color: Option<&'static str>,
    pub priority: Option<&'static str>,
    pub ref_kind: Option<&'static str>,
    pub flow_kind: Option<&'static str>,
    pub pitch: Option<f64>,
    pub cars: Option<u32>,
    pub speed: Option<f64>,
    pub destructible: bool,
    pub hidden: bool,
    pub one: bool,     // start / finish arch
    pub gap: f64,      // row spacing when dragged
    pub scatter_r: bool, // brush scatter (pine)
}

const fn item(id: &'static str, group: &'static str, size: f64) -> ItemDef {
    ItemDef {
        id, group, size,
        w: None, d: None, h: None, wall_h: None,
        shape: None, mat: None, weapon: None, pair: None,
        form: None, tone: None, color: None, priority: None,
        ref_kind: None, flow_kind: None, pitch: None, cars: None, speed: None,
        destructible: false, hidden: false, one: false, gap: 0.0, scatter_r: false,
    }
}

pub const ITEM_DEFS: &[ItemDef] = &[
    ItemDef { w: Some(7.0), h: Some(2.5), ..item("kick", "jump", 10.0) },
    ItemDef { h: Some(18.0), ..item("jpad", "jump", 10.0) },
    ItemDef { one: true, ..item("start", "race", 8.0) },
    ItemDef { one: true, ..item("finish", "race", 8.0) },
    item("spawn", "combat", 10.0),
    item("sprace", "combat", 8.0),
    item("sparena", "combat", 8.0),
    item("spworld", "combat", 8.0),
    item("spchal", "combat", 8.0),
    item("boss", "combat", 16.0),
    ItemDef { weapon: Some("missile"), ..item("weapon", "combat", 6.0) },
    item("heal", "combat", 9.0),
    item("shield", "combat", 8.0),
    ItemDef { pair: Some("A"), ..item("portal", "combat", 10.0) },
    item("rtrap", "trap", 12.0),
    item("saw", "trap", 6.0),
    item("laser", "trap", 14.0),
    item("thorns", "trap", 8.0),
    item("cata", "trap", 7.0),
    ItemDef { gap: 16.0, ..item("mine", "trap", 6.0) },
    item("flame", "trap", 9.0),
    ItemDef { h: Some(15.0), ..item("crusher", "trap", 20.0) },
    ItemDef { h: Some(1.0), mat: Some("lava"), ..item("hazard", "hazard", 32.0) },
    ItemDef { w: Some(180.0), d: Some(140.0), h: Some(0.0), wall_h: Some(10.0), shape: Some("oct"), mat: Some("concrete"), ..item("arena", "arena", 180.0) },
    ItemDef { h: Some(80.0), ..item("mount", "world", 120.0) },
    ItemDef { h: Some(14.0), form: Some("boulder"), tone: Some("grey"), ..item("rock", "world", 22.0) },
    ItemDef { w: Some(32.0), d: Some(28.0), h: Some(46.0), destructible: true, ..item("bldg", "world", 32.0) },
    ItemDef { w: Some(20.0), d: Some(12.0), h: Some(8.0), destructible: true, ..item("bunker", "world", 20.0) },
    ItemDef { w: Some(28.0), d: Some(3.5), h: Some(10.0), ..item("wall", "world", 28.0) },
    ItemDef { gap: 16.0, scatter_r: true, ..item("pine", "world", 12.0) },
    ItemDef { w: Some(22.0), h: Some(24.0), ..item("waterfall", "world", 22.0) },
    ItemDef { w: Some(28.0), d: Some(24.0), h: Some(18.0), ..item("cave", "world", 28.0) },
    ItemDef { w: Some(18.0), d: Some(18.0), h: Some(12.0), ..item("mineshaft", "world", 18.0) },
    ItemDef { cars: Some(3), speed: Some(16.0), ..item("train", "world", 14.0) },
    item("vfx_rain", "vfx", 70.0),
    item("vfx_snow", "vfx", 70.0),
    item("vfx_lightning", "vfx", 55.0),
    item("vfx_storm", "vfx", 85.0),
    ItemDef { h: Some(46.0), ..item("vfx_tornado", "vfx", 32.0) },
    item("group", "blueprint", 28.0),
    ItemDef { shape: Some("circle"), color: Some("#c084fc"), ..item("zone", "blueprint", 150.0) },
    ItemDef { priority: Some("hero"), ..item("prompt_pin", "blueprint", 10.0) },
    ItemDef { h: Some(18.0), pitch: Some(28.0), ..item("cam_pin", "blueprint", 12.0) },
    ItemDef { ref_kind: Some("car"), ..item("scale_ref", "blueprint", 6.0) },
    ItemDef { w: Some(42.0), flow_kind: Some("route"), ..item("flow_arrow", "blueprint", 42.0) },
    ItemDef { w: Some(60.0), d: Some(22.0), h: Some(20.0), destructible: true, ..item("grandstand", "world", 60.0) },
    ItemDef { w: Some(28.0), d: Some(6.0), h: Some(18.0), destructible: true, ..item("gate", "world", 28.0) },
    ItemDef { h: Some(34.0), destructible: true, ..item("lighttower", "world", 10.0) },
    ItemDef { w: Some(18.0), d: Some(10.0), h: Some(10.0), destructible: true, ..item("fueltank", "world", 18.0) },
    ItemDef { w: Some(14.0), d: Some(6.0), h: Some(6.0), color: Some("#fb923c"), destructible: true, ..item("container", "world", 14.0) },
    ItemDef { w: Some(46.0), h: Some(48.0), ..item("crane", "world", 46.0) },
    ItemDef { h: Some(1.5), ..item("helipad", "world", 30.0) },
    ItemDef { w: Some(26.0), d: Some(20.0), h: Some(12.0), ..item("garage", "world", 26.0) },
    item("safezone", "blueprint", 210.0),
    ItemDef { w: Some(50.0), d: Some(50.0), ..item("deathzone", "blueprint", 50.0) },
    ItemDef { w: Some(24.0), d: Some(24.0), h: Some(24.0), shape: Some("box"), color: Some("#8fb6ff"), ..item("blockout", "world", 24.0) },
    ItemDef { hidden: true, ..item("easter", "secret", 6.0) },
    ItemDef { w: Some(22.0), d: Some(4.0), h: Some(12.0), destructible: true, ..item("secretwall", "secret", 22.0) },
    item("switch", "secret", 7.0),
    ItemDef { h: Some(0.0), gap: 10.0, ..item("blue", "prize", 2.0) },
    ItemDef { h: Some(0.0), gap: 10.0, ..item("orange", "prize", 2.0) },
    item("box", "prize", 2.5),
    item("turbo", "prize", 7.0),
    ItemDef { h: Some(5.0), ..item("ghump", "ground", 60.0) },
    ItemDef { h: Some(5.0), ..item("gdip", "ground", 60.0) },
    ItemDef { gap: 5.7, ..item("turnl", "sign", 3.7) },
    ItemDef { gap: 5.7, ..item("turnr", "sign", 3.7) },
    item("note", "race", 8.0),
];

pub fn item_def(id: &str) -> Option<&'static ItemDef> {
    ITEM_DEFS.iter().find(|it| it.id == id)
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSlot {
    pub id: &'static str,
    pub zone: usize,
    pub def_key: &'static str,
    pub glyph: &'static str,
    pub color: &'static str,
    pub items: &'static [&'static str],
}

pub const TOOL_SLOTS: &[ToolSlot] = &[
    ToolSlot { id: "road",     zone: 0, def_key: "KeyP", glyph: "━", color: "#d4ff3a", items: &["pen", "ang", "arc", "ring", "plr", "plo", "join", "wid", "wet", "ice", "field", "verge", "fence", "turnl", "turnr", "block"] },
    ToolSlot { id: "arena",    zone: 0, def_key: "KeyA", glyph: "⬡", color: "#f1f2f4", items: &["arena", "wall"] },
    ToolSlot { id: "elev",     zone: 0, def_key: "KeyH", glyph: "⛰", color: "#ff9a4d", items: &["up", "down", "gap", "drop", "dip", "hump", "kick", "tl", "tr"] },
    ToolSlot { id: "bridge",   zone: 0, def_key: "KeyB", glyph: "⛩", color: "#d59a5b", items: &["brw", "brl", "brs", "tun"] },

    ToolSlot { id: "world",    zone: 1, def_key: "KeyN", glyph: "▲", color: "#93c5fd", items: &["mount", "rock", "rock_brush", "pool", "river", "wfall", "bldg", "bunker", "pine", "waterfall", "cave", "mineshaft", "rail", "train"] },
    ToolSlot { id: "blockout", zone: 1, def_key: "KeyO", glyph: "▣", color: "#8fb6ff", items: &["blockout", "grandstand", "gate", "lighttower", "fueltank", "container", "crane", "helipad", "garage"] },
    ToolSlot { id: "vfx",      zone: 1, def_key: "",     glyph: "✦", color: "#38bdf8", items: &["vfx_rain", "vfx_snow", "vfx_lightning", "vfx_storm", "vfx_tornado"] },

    ToolSlot { id: "combat",   zone: 2, def_key: "KeyK", glyph: "◎", color: "#47d98c", items: &["spawn", "sprace", "sparena", "spworld", "spchal", "boss", "weapon", "heal", "shield", "portal", "jpad"] },
    ToolSlot { id: "traps",    zone: 2, def_key: "KeyT", glyph: "⚠", color: "#f5c451", items: &["rtrap", "rtrap_brush", "mine", "flame", "crusher", "hazard", "saw", "laser", "thorns", "cata", "ball"] },
    ToolSlot { id: "secrets",  zone: 2, def_key: "KeyU", glyph: "★", color: "#ffd84d", items: &["easter", "secretwall", "switch"] },
    ToolSlot { id: "prizes",   zone: 2, def_key: "KeyI", glyph: "⚑", color: "#39f0d8", items: &["start", "finish", "blue", "orange", "box", "turbo"] },

    ToolSlot { id: "blueprint",zone: 3, def_key: "KeyJ", glyph: "⌘", color: "#c084fc", items: &["group", "zone", "prompt_pin", "cam_pin", "scale_ref", "flow_arrow", "safezone", "deathzone"] },
    ToolSlot { id: "measure",  zone: 3, def_key: "KeyM", glyph: "⌖", color: "#b9bbc2", items: &["rule", "note"] },
    ToolSlot { id: "erase",    zone: 3, def_key: "KeyD", glyph: "✕", color: "#ff6b6b", items: &["erase"] },
];

pub fn slot_for_tool(tool: &str) -> Option<&'static ToolSlot> {
    TOOL_SLOTS.iter().find(|s| s.items.contains(&tool))
}

pub fn item_color(t: &str, custom_color: Option<&str>, mat: Option<&str>, weapon: Option<&str>, pair: Option<&str>, flow_kind: Option<&str>) -> &'static str {
    if let Some(st) = spawn_tint(t) {
        return st;
    }
    match t {
        "arena" => arena_mat_color(mat.unwrap_or("concrete")),
        "hazard" => hazard_colors(mat.unwrap_or("lava"))[0],
        "weapon" => weapon_color(weapon.unwrap_or("missile")),
        "portal" => portal_color(pair.unwrap_or("A")),
        "flow_arrow" => flow_color(flow_kind.unwrap_or("route")),
        "mount" => "#8c9aa8",
        "rock" => "#7b848f",
        "bldg" => "#607085",
        "bunker" => "#747e8a",
        "wall" => "#9aa6b5",
        "pine" => "#47b36b",
        "waterfall" => "#38bdf8",
        "cave" => "#6c7886",
        "mineshaft" => "#b27a43",
        "train" => "#e05246",
        "vfx_rain" | "vfx_storm" => "#38bdf8",
        "vfx_snow" => "#bae6fd",
        "vfx_lightning" => "#fde047",
        "vfx_tornado" => "#9aa6b5",
        "group" | "safezone" | "cam_pin" => "#38bdf8",
        "zone" => "#c084fc",
        "prompt_pin" => "#f4f5f7",
        "scale_ref" => "#fde047",
        "deathzone" | "boss" => "#ff4d6d",
        "grandstand" | "gate" | "garage" => "#94a3b8",
        "lighttower" | "crane" | "helipad" => "#f5c451",
        "fueltank" => "#e05246",
        "container" => "#fb923c",
        "blockout" => if custom_color.is_some() { "#8fb6ff" } else { "#8fb6ff" },
        "spawn" | "jpad" | "switch" => "#d4ff3a",
        "heal" => "#47d98c",
        "shield" => "#38bdf8",
        "rtrap" | "crusher" | "kick" | "turnl" | "turnr" => "#f5c451",
        "mine" | "laser" => "#ff4d4d",
        "flame" => "#ff6a1a",
        "saw" => "#cfd5da",
        "thorns" | "cata" => "#c39a63",
        "easter" => "#ffd84d",
        "secretwall" => "#a78bfa",
        "start" => "#22c55e",
        "finish" => "#f4f5f7",
        "blue" => "#39aef5",
        "orange" => "#ff9430",
        "box" => "#a45cf0",
        "turbo" => "#39f0d8",
        "ghump" => "#e6c14d",
        "gdip" => "#4fd0c4",
        "note" => "#f4f5f7",
        _ => "#b9bbc2",
    }
}
