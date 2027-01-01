//! Central ThreadCreator editor state, camera & interaction controller, background I/O tasks,
//! keyboard shortcut dispatch, and `Render3DState` integration with the DX12 GPU compositor.

use crate::blueprint::{buffers_to_obj, generate_blueprint_md};
use crate::catalog::{item_def, RANDOM_TRAP_POOL, TOOL_SLOTS};
use crate::commands::{
    export_ai_pack, export_png_dialog, import_key_script_dialog, open_track_dialog,
    pick_ref_image_dialog, save_key_script_dialog, save_track_dialog, save_track_direct,
    AiPackShot,
};
use crate::editor_tools::{PlaceRow, Stretch};
use crate::gpu_renderer::{
    Render3DState, SlotViewSpec, SnapshotJob, SLOT_MAIN, SLOT_QUAD_0, SLOT_QUAD_1, SLOT_QUAD_2,
    SLOT_QUAD_3, SLOT_VIEWFINDER,
};
use crate::i18n::{pick, tool_name, Lang};
use crate::keys::{KeyCtx, KeyRegistry};
use crate::mcp::{self, McpBridge};
use crate::mesh3d::{CameraFrame, CameraPose, Scene3D};
use crate::presets::build_preset;
use crate::road_draw::Poly;
use crate::road_geo::{
    arena_poly, build_geo, near_road, plaza_pts, pt_in_poly, r2, r4, resample_road,
    smooth_polyline, STEP, WATER_LOW,
};
use crate::road_ops::{
    compute_river_z, cut_roads, doc_bounds, drop_points, find_welds, grab_points, item_pos,
    line_cut, make_pool_road, merge_points, move_grabbed_by, mover_apply, mover_begin,
    point_pos, round_corner, scatter_random_traps, set_road_step, soften_z,
    straighten_pair, toggle_sharp, unmerge_points, update_all_bridges, update_bridges, GeoCache,
    GrabEntry, MoverHandle, ObjRef, Place, PointSide,
};
use crate::storage;
use crate::strip::StripState;
use crate::tabs::TabManager;
use crate::track::{MapSize, PlazaSpec, Road, TrackDoc, TrackItem};
use crate::viewport2d::{
    compute_gizmo_frame, hit_test_gizmo, GizmoHandle, GizmoMode, GizmoSpace, View2D,
};
use rune::{Key, KeyEvent, Mods, Phase, Pixels, PointerButton, TextEdit, Tx, Waker};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::f64::consts::PI;
use std::sync::{mpsc, Arc};

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockTab {
    Props,
    Map,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Keys,
    Mcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymMode {
    Off,
    X,
    Y,
    R4,
}

impl SymMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::X,
            Self::X => Self::Y,
            Self::Y => Self::R4,
            Self::R4 => Self::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::X => "X",
            Self::Y => "Y",
            Self::R4 => "4x",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    NewMap,
    Presets,
    Settings(SettingsTab),
    AiPack,
    Help,
    Note,
    UnsavedClose(usize),
}

#[derive(Debug, Clone)]
pub struct ToastMsg {
    pub kind: String,
    pub text: String,
    pub expires_at: f64,
}

pub enum BgResult {
    OpenedTrack { path: String, content: String },
    SavedTrack { path: String },
    ExportedPng { path: String },
    ExportedObj { path: String },
    ExportedAiPack { dir: String, count: usize },
    ImportedKeyScript { text: String },
    ExportedKeyScript { path: String },
    PickedRefImage { item_id: u64, path: String },
    McpUpdated { msg: String, ok: bool },
    Error(String),
}

#[derive(Debug, Clone)]
pub enum ViewportDrag {
    Orbit {
        x0: f32,
        y0: f32,
        yaw0: f64,
        pitch0: f64,
        moved: bool,
        pending_toggle: Option<ObjRef>,
    },
    Pan2D { x0: f32, y0: f32, wx0: f64, wy0: f64 },
    Pan3D { x0: f32, y0: f32, vx0: f64, vy0: f64, tz0: f64 },
    Marquee { x0: f32, y0: f32, x1: f32, y1: f32, additive: bool },
    Gizmo {
        handle: GizmoHandle,
        x0: f32,
        y0: f32,
        w0: [f64; 3],
        ax_x: [f64; 3],
        ax_y: [f64; 3],
        mover: MoverHandle,
        moved: bool,
    },
    MoveDirect {
        w0: [f64; 3],
        mover: MoverHandle,
        moved: bool,
        /// Copies made for this drag: without a move they go away again.
        copied: Vec<ObjRef>,
    },
    DragPoints {
        w0: [f64; 3],
        grabs: Vec<GrabEntry>,
        z_mode: bool,
        moved: bool,
        /// Shift + a second middle point: without a move the road between both becomes straight.
        line: Option<(Place, Place)>,
    },
    DrawFree {
        pts: Vec<[f64; 2]>,
        kind: String,
        closed: bool,
        fill: bool,
        ext: Option<(u64, usize)>,
    },
    DrawBox {
        p0: [f64; 2],
        p1: [f64; 2],
        shape: String,
        is_pool: bool,
    },
    Ruler {
        p0: [f64; 2],
        p1: [f64; 2],
    },
    PaintBrush {
        last: [f64; 2],
        tool: String,
    },
    Erase { last: [f64; 2], any: bool },
    Stretch(Stretch),
    Place(PlaceRow),
    Circle { c: [f64; 2] },
    Ball { a: [f64; 2] },
}

pub struct EditorState {
    pub tabs: TabManager,
    pub cache: GeoCache,
    pub scene: Scene3D,
    pub strip: StripState,
    pub keys: KeyRegistry,
    pub mcp: Arc<McpBridge>,
    pub mcp_state: Value,
    pub waker: Option<Waker>,

    pub lang: Lang,
    pub lang_explicit: bool,
    pub pending_close_after_save: Option<usize>,
    pub is_3d: bool,
    pub quad_view: bool,
    pub show_grid: bool,
    pub show_labels: bool,
    pub show_slope: bool,
    pub show_secrets: bool,
    pub show_toolbar: bool,
    pub show_profile: bool,
    pub show_dock: bool,
    pub two_col_tools: bool,
    pub dock_tab: DockTab,
    pub profile_h: f32,
    pub outliner_h: f32,
    pub pan_mode: bool,
    pub sym: SymMode,

    pub tool: String,
    pub slot_tool: HashMap<&'static str, String>,

    // Tool options
    pub road_kind: String,
    pub road_cond: String,
    pub road_w: f64,
    pub road_closed: bool,
    pub liquid: String,
    pub liquid_color: String,
    pub pool_shape: String,
    pub pool_low: f64,
    pub pool_deep: f64,
    pub pool_rim: bool,
    pub arena_shape: String,
    pub arena_mat: String,
    pub arena_size: f64,
    pub arena_wall_h: f64,
    pub hazard_mat: String,
    pub weapon: String,
    pub portal_pair: String,
    pub rock_form: String,
    pub rock_tone: String,
    pub block_shape: String,
    pub block_color: String,
    pub priority: String,
    pub scale_ref_kind: String,
    pub flow_kind: String,
    pub feat_h: f64,
    pub feat_w: f64,
    pub feat_sd: String,
    pub soft_r: f64,
    pub esoft_r: f64,
    pub zsoft_r: f64,
    pub round_r: f64,
    pub ang_step: f64,
    pub arc_r: f64,
    pub wid_w: f64,
    pub erase_brush: bool,
    pub erase_r: f64,
    pub erase_roads: bool,

    // Selection & point-edit
    pub selected: Vec<ObjRef>,
    pub point_edit_road: Option<u64>,
    pub psel: Vec<Place>,
    pub welds_cache: HashSet<Place>,
    pub hovered_place: Option<Place>,
    pub clipboard: Option<(TrackDoc, Vec<ObjRef>)>,

    // Camera & viewport geometry
    pub pose: CameraPose,
    pub active_cam_id: Option<u64>,
    pub pilot_cam: bool,
    pub fly_keys: HashSet<String>,
    pub viewport_rect: [f32; 4],
    pub strip_rect: [f32; 4],
    pub cursor_world: [f64; 3],
    pub gizmo_mode: GizmoMode,
    pub gizmo_space: GizmoSpace,
    pub gizmo_snap: bool,
    pub axis_lock: Option<char>,
    pub move_entire_road: bool,
    pub gizmo_hover: Option<GizmoHandle>,
    pub gizmo_active: Option<GizmoHandle>,
    pub drag: Option<ViewportDrag>,
    pub live_road: Option<Road>,
    pub live_pts: Vec<[f64; 2]>,
    pub live_tag: Option<String>,
    pub poly: Option<Poly>,
    pub ball_start: Option<[f64; 2]>,
    pub ruler_pts: Option<([f64; 2], [f64; 2])>,
    pub splitter_drag_h0: Option<f32>,
    pub outliner_drag_h0: Option<f32>,

    // Menus, popovers & modals
    pub open_menu: Option<&'static str>,
    pub open_flyout: Option<&'static str>,
    pub add_popover_open: bool,
    pub modal: ActiveModal,
    pub rebind_action: Option<String>,
    pub collapsed_cats: HashSet<String>,
    pub collapsed_props: HashSet<&'static str>,

    // TextEdit inputs
    pub outliner_search: TextEdit,
    pub add_search: TextEdit,
    pub map_name_edit: TextEdit,
    pub prop_title_edit: TextEdit,
    pub prop_prompt_edit: TextEdit,
    pub prop_tag_edit: TextEdit,
    pub note_edit: TextEdit,
    pub new_map_name: TextEdit,
    pub new_map_w: TextEdit,
    pub new_map_h: TextEdit,
    pub new_map_mode: String,
    pub key_search_edit: TextEdit,

    // Feedback, timers, channels & branding
    pub status_msg: String,
    pub last_window_title: String,
    pub toasts: Vec<ToastMsg>,
    pub time_sec: f64,
    pub last_poll_sec: f64,
    pub bg_tx: mpsc::Sender<BgResult>,
    pub bg_rx: mpsc::Receiver<BgResult>,
    pub autosave_tx: mpsc::Sender<String>,
    pub snapshot_queue: VecDeque<SnapshotJob>,
    pub logo_pixels: Option<Pixels>,
}

impl EditorState {
    pub fn new(mcp: Arc<McpBridge>) -> Self {
        let prefs = storage::load_prefs();
        let lang_explicit = prefs
            .get("lang_explicit")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let prefs_lang = if lang_explicit
            && prefs.get("lang").and_then(|v| v.as_str()) == Some("ka")
        {
            Lang::Ka
        } else {
            Lang::En
        };

        // Start cleanly with no auto-loaded demo map; user creates or opens a project tab.
        let tabs = TabManager::empty();

        let mut slot_tool = HashMap::new();
        for sl in TOOL_SLOTS {
            slot_tool.insert(sl.id, sl.items.first().copied().unwrap_or("sel").to_string());
        }

        let mut keys = KeyRegistry::new();
        if let Some(kb) = prefs.get("keys") {
            keys.load_from_value(kb);
        }

        let (bg_tx, bg_rx) = mpsc::channel();
        let (autosave_tx, autosave_rx) = mpsc::channel::<String>();
        if !rune::is_headless() {
            std::thread::Builder::new()
                .name("tc-autosave".into())
                .spawn(move || {
                    while let Ok(mut latest) = autosave_rx.recv() {
                        // Drain bursty edits so we only write the newest state once
                        while let Ok(newer) = autosave_rx.try_recv() {
                            latest = newer;
                        }
                        let _ = storage::save_autosave(&latest);
                    }
                })
                .ok();
        }
        let mcp_state = serde_json::to_value(mcp.state_payload()).unwrap_or_default();

        let logo_pixels = decode_png_to_pixels(LOGO_PNG);

        let st = Self {
            tabs,
            cache: GeoCache::default(),
            scene: Scene3D::new(),
            strip: StripState::new(),
            keys,
            mcp,
            mcp_state,
            waker: None,

            lang: prefs_lang,
            lang_explicit,
            pending_close_after_save: None,
            is_3d: true,
            quad_view: false,
            show_grid: prefs.get("show_grid").and_then(|v| v.as_bool()).unwrap_or(true),
            show_labels: prefs.get("show_labels").and_then(|v| v.as_bool()).unwrap_or(true),
            show_slope: prefs.get("show_slope").and_then(|v| v.as_bool()).unwrap_or(false),
            show_secrets: prefs.get("show_secrets").and_then(|v| v.as_bool()).unwrap_or(true),
            show_toolbar: true,
            show_profile: true,
            show_dock: true,
            two_col_tools: false,
            dock_tab: DockTab::Props,
            profile_h: 168.0,
            outliner_h: 310.0,
            pan_mode: false,
            sym: SymMode::Off,

            tool: "sel".to_string(),
            slot_tool,

            road_kind: "asphalt".to_string(),
            road_cond: "dry".to_string(),
            road_w: 16.0,
            road_closed: false,
            liquid: "water".to_string(),
            liquid_color: "#35c4b5".to_string(),
            pool_shape: "free".to_string(),
            pool_low: WATER_LOW,
            pool_deep: 2.0,
            pool_rim: false,
            arena_shape: "oct".to_string(),
            arena_mat: "concrete".to_string(),
            arena_size: 180.0,
            arena_wall_h: 10.0,
            hazard_mat: "lava".to_string(),
            weapon: "missile".to_string(),
            portal_pair: "A".to_string(),
            rock_form: "boulder".to_string(),
            rock_tone: "grey".to_string(),
            block_shape: "box".to_string(),
            block_color: "#8fb6ff".to_string(),
            priority: "hero".to_string(),
            scale_ref_kind: "car".to_string(),
            flow_kind: "route".to_string(),
            feat_h: 8.0,
            feat_w: 12.0,
            feat_sd: "both".to_string(),
            soft_r: 35.0,
            esoft_r: 20.0,
            zsoft_r: 25.0,
            round_r: 28.0,
            ang_step: 15.0,
            arc_r: 30.0,
            wid_w: 20.0,
            erase_brush: false,
            erase_r: 15.0,
            erase_roads: false,

            selected: Vec::new(),
            point_edit_road: None,
            psel: Vec::new(),
            welds_cache: HashSet::new(),
            hovered_place: None,
            clipboard: None,

            pose: CameraPose { yaw: -PI / 2.0 + 0.36, pitch: 0.78, ..CameraPose::default() },
            active_cam_id: None,
            pilot_cam: false,
            fly_keys: HashSet::new(),
            viewport_rect: [52.0, 100.0, 1080.0, 620.0],
            strip_rect: [52.0, 725.0, 1080.0, 168.0],
            cursor_world: [0.0; 3],
            gizmo_mode: GizmoMode::All,
            gizmo_space: GizmoSpace::World,
            gizmo_snap: false,
            axis_lock: None,
            move_entire_road: false,
            gizmo_hover: None,
            gizmo_active: None,
            drag: None,
            live_road: None,
            live_pts: Vec::new(),
            live_tag: None,
            poly: None,
            ball_start: None,
            ruler_pts: None,
            splitter_drag_h0: None,
            outliner_drag_h0: None,

            open_menu: None,
            open_flyout: None,
            add_popover_open: false,
            modal: ActiveModal::None,
            rebind_action: None,
            collapsed_cats: HashSet::new(),
            collapsed_props: HashSet::new(),

            outliner_search: TextEdit::default(),
            add_search: TextEdit::default(),
            map_name_edit: TextEdit::default(),
            prop_title_edit: TextEdit::default(),
            prop_prompt_edit: TextEdit::default(),
            prop_tag_edit: TextEdit::default(),
            note_edit: TextEdit::default(),
            new_map_name: TextEdit::new("New Battle Arena"),
            new_map_w: TextEdit::new("600"),
            new_map_h: TextEdit::new("600"),
            new_map_mode: "arena".to_string(),
            key_search_edit: TextEdit::default(),

            status_msg: String::new(),
            last_window_title: String::new(),
            toasts: Vec::new(),
            time_sec: 0.0,
            last_poll_sec: 0.0,
            bg_tx,
            bg_rx,
            autosave_tx,
            snapshot_queue: VecDeque::new(),
            logo_pixels,
        };
        st
    }

    pub fn open_new_tab(&mut self, doc: TrackDoc, file_path: Option<String>, clean: bool) {
        self.tabs.open(doc, file_path, clean, true);
        self.selected.clear();
        self.point_edit_road = None;
        self.psel.clear();
        self.drag = None;
        self.live_road = None;
        self.poly = None;
        self.ball_start = None;
        self.clear_live();
        self.ruler_pts = None;
        self.active_cam_id = None;
        self.pilot_cam = false;
        self.sync_map_text_fields();
        self.mark_dirty_all();
        self.fit_view();
    }

    pub fn request_close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.tabs.len() {
            return;
        }
        if self.tabs.tabs[idx].doc_snapshot_dirty() {
            self.modal = ActiveModal::UnsavedClose(idx);
        } else {
            self.force_close_tab(idx);
        }
    }

    pub fn force_close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.tabs.len() {
            return;
        }
        self.tabs.close_tab(idx);
        self.modal = ActiveModal::None;
        self.pending_close_after_save = None;
        self.selected.clear();
        self.point_edit_road = None;
        self.psel.clear();
        self.welds_cache.clear();
        self.hovered_place = None;
        self.drag = None;
        self.live_road = None;
        self.poly = None;
        self.ball_start = None;
        self.clear_live();
        self.ruler_pts = None;
        self.active_cam_id = None;
        self.pilot_cam = false;
        self.axis_lock = None;
        if self.tabs.has_open_tab() {
            self.sync_map_text_fields();
            self.mark_dirty_all();
            self.fit_view();
        } else {
            self.cache.clear();
            self.scene.mark_all_dirty();
            self.map_name_edit = TextEdit::default();
            self.status_msg.clear();
            if !rune::is_headless() {
                storage::clear_autosave();
            }
        }
    }

    pub fn save_and_close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.tabs.len() {
            return;
        }
        self.tabs.switch(idx);
        self.pending_close_after_save = Some(idx);
        self.modal = ActiveModal::None;
        self.trigger_save(false);
    }

    pub fn doc(&self) -> &TrackDoc {
        self.tabs.doc()
    }

    pub fn doc_mut(&mut self) -> &mut TrackDoc {
        self.tabs.doc_mut()
    }

    pub fn wake(&self) {
        if let Some(w) = &self.waker {
            w();
        }
    }

    pub fn toast(&mut self, kind: &str, msg: impl Into<String>) {
        let text = msg.into();
        self.toasts.push(ToastMsg {
            kind: kind.to_string(),
            text,
            expires_at: self.time_sec + 3.4,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn mark_dirty_all(&mut self) {
        // Another map or another state of it: a half-drawn road does not belong to it.
        self.poly = None;
        self.ball_start = None;
        self.clear_live();
        self.cache.clear();
        let doc = self.doc().clone();
        self.cache.ensure_all(&doc);
        self.scene.mark_all_dirty();
    }

    pub fn commit(&mut self) {
        if !self.tabs.has_open_tab() {
            return;
        }
        self.tabs.commit();
        self.cache.clear();
        let doc = self.doc().clone();
        self.cache.ensure_all(&doc);
        self.scene.mark_all_dirty();
        self.refresh_welds();
        if let Some(tab) = self.tabs.active_opt() {
            let _ = self.autosave_tx.send(tab.last_snapshot.clone());
        }
    }

    pub fn persist_prefs(&self) {
        if rune::is_headless() {
            return;
        }
        let prefs = json!({
            "lang": self.lang.as_str(),
            "lang_explicit": self.lang_explicit,
            "keys": self.keys.export_overrides_value(),
            "show_grid": self.show_grid,
            "show_labels": self.show_labels,
            "show_slope": self.show_slope,
            "show_secrets": self.show_secrets,
        });
        let _ = storage::save_prefs(&prefs);
    }

    pub fn sync_map_text_fields(&mut self) {
        let name = self.doc().name.clone();
        self.map_name_edit = TextEdit::new(&name);
    }

    pub fn sync_prop_text_fields(&mut self) {
        if self.selected.len() == 1 {
            match self.selected[0] {
                ObjRef::Road(id) => {
                    if let Some(r) = self.doc().road(id) {
                        self.prop_title_edit = TextEdit::new(&r.name);
                        self.prop_prompt_edit = TextEdit::default();
                        self.prop_tag_edit = TextEdit::default();
                    }
                }
                ObjRef::Item(id) => {
                    if let Some(it) = self.doc().item(id).cloned() {
                        self.prop_title_edit = TextEdit::new(it.title.as_deref().unwrap_or(""));
                        self.prop_prompt_edit = TextEdit::new(it.ai_prompt.as_deref().unwrap_or(""));
                        self.prop_tag_edit = TextEdit::new(it.tag.as_deref().unwrap_or(""));
                    }
                }
            }
        }
    }

    pub fn refresh_welds(&mut self) {
        let doc = self.doc().clone();
        let ws = find_welds(&doc, &mut self.cache);
        self.welds_cache = ws.into_iter().flatten().collect();
    }

    pub fn refresh_mcp_state(&mut self) {
        self.mcp_state = serde_json::to_value(self.mcp.state_payload()).unwrap_or_default();
    }

    pub fn build_blueprint_md(&mut self) -> String {
        let doc = self.doc().clone();
        let bounds = doc_bounds(&doc, &mut self.cache);
        let mut road_lengths = HashMap::new();
        for r in &doc.roads {
            let g = self.cache.get(r);
            road_lengths.insert(r.id, g.len3);
        }
        let mut item_zs: HashMap<u64, f64> = HashMap::new();
        for it in &doc.items {
            let z = self.scene.item_z(&doc, &mut self.cache, it);
            item_zs.insert(it.id, z);
        }
        generate_blueprint_md(&doc, bounds, &road_lengths, |it| {
            *item_zs.get(&it.id).unwrap_or(&0.0)
        })
    }

    pub fn set_tool(&mut self, id: &str) {
        self.tool = id.to_string();
        self.pan_mode = false;
        self.poly = None;
        self.ball_start = None;
        self.clear_live();
        self.open_flyout = None;
        self.add_popover_open = false;
        self.open_menu = None;
        for sl in TOOL_SLOTS {
            if sl.items.contains(&id) {
                self.slot_tool.insert(sl.id, id.to_string());
                break;
            }
        }
        if id != "sel" {
            self.point_edit_road = None;
            self.psel.clear();
        }
        if id != "rule" {
            self.ruler_pts = None;
        }
        self.status_msg = tool_name(self.lang, id).to_string();
    }

    pub fn commit_map_name(&mut self) {
        let n = self.map_name_edit.text.trim().to_string();
        if !n.is_empty() && n != self.doc().name {
            self.doc_mut().name = n;
            self.commit();
        }
    }

    pub fn commit_road_name(&mut self, rid: u64) {
        let val = self.prop_title_edit.text.trim().to_string();
        if !val.is_empty() {
            let changed = self.doc().road(rid).is_some_and(|r| r.name != val);
            if changed {
                if let Some(r) = self.doc_mut().road_mut(rid) {
                    r.name = val;
                }
                self.commit();
            }
        }
    }

    pub fn commit_item_title(&mut self, iid: u64) {
        let val = self.prop_title_edit.text.trim().to_string();
        let next = if val.is_empty() { None } else { Some(val) };
        let changed = self.doc().item(iid).is_some_and(|i| i.title != next);
        if changed {
            if let Some(i) = self.doc_mut().item_mut(iid) {
                i.title = next;
            }
            self.commit();
        }
    }

    pub fn commit_item_prompt(&mut self, iid: u64) {
        let val = self.prop_prompt_edit.text.trim().to_string();
        let next = if val.is_empty() { None } else { Some(val) };
        let changed = self.doc().item(iid).is_some_and(|i| i.ai_prompt != next);
        if changed {
            if let Some(i) = self.doc_mut().item_mut(iid) {
                i.ai_prompt = next;
            }
            self.commit();
        }
    }

    pub fn trigger_mcp_connect_all(&self) {
        let bridge = Arc::clone(&self.mcp);
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let mut ok_cnt = 0usize;
            let mut errs = Vec::new();
            for c in ["claude", "codex", "antigravity"] {
                match mcp::connect_client(&bridge, c, true) {
                    Ok(_) => ok_cnt += 1,
                    Err(e) => errs.push(format!("{c}: {e}")),
                }
            }
            let msg = if errs.is_empty() {
                format!("Connected {ok_cnt}/3 MCP AI agents")
            } else {
                format!("Connected {ok_cnt}/3 ({})", errs.join("; "))
            };
            let _ = tx.send(BgResult::McpUpdated { msg, ok: errs.is_empty() });
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn select_only(&mut self, obj: Option<ObjRef>) {
        self.selected = obj.into_iter().collect();
        self.sync_prop_text_fields();
        if let Some(ObjRef::Road(id)) = obj {
            self.strip.zoom_road_id = id;
        }
    }

    pub fn active_road_id(&self) -> Option<u64> {
        if let Some(id) = self.point_edit_road {
            if self.doc().road(id).is_some() {
                return Some(id);
            }
        }
        for s in &self.selected {
            if let ObjRef::Road(id) = *s {
                if self.doc().road(id).is_some() {
                    return Some(id);
                }
            }
        }
        self.doc().roads.first().map(|r| r.id)
    }

    pub fn toggle_point_edit(&mut self) {
        if self.point_edit_road.is_some() {
            self.point_edit_road = None;
            self.psel.clear();
            return;
        }
        if let Some(rid) = self.active_road_id() {
            self.tool = "sel".to_string();
            self.point_edit_road = Some(rid);
            self.select_only(Some(ObjRef::Road(rid)));
            self.refresh_welds();
            self.toast("info", pick(self.lang, "წერტილების რედაქტირება (Tab — გამოსვლა)", "Point Edit Mode (Tab to exit)"));
        }
    }

    pub fn fit_view(&mut self) {
        let doc = self.doc().clone();
        let b = doc_bounds(&doc, &mut self.cache);
        let cx = (b[0] + b[2]) * 0.5;
        let cy = (b[1] + b[3]) * 0.5;
        let span = (b[2] - b[0]).max(b[3] - b[1]).max(120.0);
        let vw = (self.viewport_rect[2] as f64).max(800.0);
        let vh = (self.viewport_rect[3] as f64).max(520.0);
        self.pose.x = cx;
        self.pose.y = cy;
        self.pose.tz = self.content_z();
        self.pose.k = (vw.min(vh) * 0.72 / span).clamp(0.12, 8.0);
        self.active_cam_id = None;
        self.pilot_cam = false;
    }

    pub fn content_z(&self) -> f64 {
        let mut sum = 0.0;
        let mut cnt = 0usize;
        for r in &self.doc().roads {
            for p in &r.pts {
                sum += p[2];
                cnt += 1;
            }
        }
        for it in &self.doc().items {
            if it.t == "arena" {
                sum += it.h.unwrap_or(0.0);
                cnt += 1;
            }
        }
        if cnt > 0 { sum / cnt as f64 } else { 0.0 }
    }

    pub fn camera_altitude_m(&self) -> i64 {
        let vh = (self.viewport_rect[3] as f64).max(300.0);
        let d = (vh / 2.0 / crate::mesh3d::PERSP / self.pose.k.max(0.05)).max(1.0);
        (self.pose.tz + d * self.pose.pitch.sin()).round() as i64
    }

    pub fn nudge_selected_points_z(&mut self, dz: f64) {
        if self.psel.is_empty() {
            return;
        }
        let mut doc = self.doc().clone();
        let grabs = grab_points(&doc, &mut self.cache, &self.psel, 0.0, 0.0, false);
        move_grabbed_by(&mut doc, &mut self.cache, &grabs, 0.0, 0.0, dz);
        *self.doc_mut() = doc;
        self.commit();
    }

    pub fn view_2d(&self) -> View2D {
        View2D {
            x: self.pose.x,
            y: self.pose.y,
            k: self.pose.k,
            vw: (self.viewport_rect[2] as f64).max(1.0),
            vh: (self.viewport_rect[3] as f64).max(1.0),
        }
    }

    pub fn camera_frame(&mut self) -> CameraFrame {
        let sbox = self.scene_box_3d();
        CameraFrame::build(
            self.pose,
            (self.viewport_rect[2] as f64).max(1.0),
            (self.viewport_rect[3] as f64).max(1.0),
            sbox,
            self.scene.land.as_ref(),
        )
    }

    pub fn quad_poses(&self) -> [CameraPose; 4] {
        let mut top = self.pose;
        top.yaw = -PI / 2.0;
        top.pitch = 1.56;
        top.ortho = 1.0;

        let mut front = self.pose;
        front.yaw = -PI / 2.0;
        front.pitch = 0.02;
        front.ortho = 1.0;

        let mut right = self.pose;
        right.yaw = 0.0;
        right.pitch = 0.02;
        right.ortho = 1.0;

        [self.pose, top, front, right]
    }

    pub fn camera_bookmark_pose(&mut self, cam_item: &TrackItem) -> CameraPose {
        let doc = self.doc().clone();
        let (x, y, a) = item_pos(&doc, &mut self.cache, cam_item);
        let z = self.scene.item_z(&doc, &mut self.cache, cam_item) + cam_item.h.unwrap_or(18.0);
        let pitch_deg = cam_item.pitch.unwrap_or(28.0).clamp(2.0, 88.0);
        let pitch = pitch_deg.to_radians();
        let yaw = a + PI;
        let d = cam_item.dist.unwrap_or(60.0).max(10.0);
        let (_, _, f) = crate::mesh3d::cam_basis(yaw, pitch);
        CameraPose {
            x: x + f[0] * d,
            y: y + f[1] * d,
            tz: z + f[2] * d,
            k: ((self.viewport_rect[3] as f64).max(300.0) / 2.0 / crate::mesh3d::PERSP / d).clamp(0.1, 10.0),
            yaw,
            pitch,
            ortho: 0.0,
        }
    }

    pub fn jump_to_camera(&mut self, cam_id: u64) {
        let Some(cam_it) = self.doc().item(cam_id).cloned() else { return };
        if cam_it.t != "cam_pin" {
            return;
        }
        self.is_3d = true;
        self.pose = self.camera_bookmark_pose(&cam_it);
        self.active_cam_id = Some(cam_id);
        self.pilot_cam = true;
        self.toast("info", cam_it.title.unwrap_or_else(|| format!("Camera #{cam_id}")));
    }

    pub fn exit_camera_view(&mut self) {
        self.active_cam_id = None;
        self.pilot_cam = false;
    }

    pub fn add_camera_from_view(&mut self) {
        let frame = self.camera_frame();
        let id = self.doc_mut().nid();
        let num = self.doc().items.iter().filter(|i| i.t == "cam_pin").count() + 1;
        let mut it = TrackItem::new(id, "cam_pin", r2(frame.e[0]), r2(frame.e[1]));
        let g = self.scene.ground_at(frame.e[0], frame.e[1]);
        it.h = Some(r2((frame.e[2] - g).max(2.0)));
        it.rot = r2((self.pose.yaw + PI).to_degrees().rem_euclid(360.0));
        it.pitch = Some(r2(self.pose.pitch.to_degrees().clamp(2.0, 85.0)));
        it.dist = Some(r2(frame.d.max(12.0)));
        it.title = Some(format!("Camera {num}"));
        self.doc_mut().items.push(it);
        self.select_only(Some(ObjRef::Item(id)));
        self.commit();
        self.toast("ok", format!("Added Camera {num}"));
    }

    pub fn step_camera_bookmark(&mut self, delta: isize) {
        let cams: Vec<u64> = self
            .doc()
            .items
            .iter()
            .filter(|i| i.t == "cam_pin")
            .map(|i| i.id)
            .collect();
        if cams.is_empty() {
            return;
        }
        let next_idx = if let Some(cur) = self.active_cam_id {
            if let Some(p) = cams.iter().position(|&id| id == cur) {
                ((p as isize + delta).rem_euclid(cams.len() as isize)) as usize
            } else {
                0
            }
        } else {
            0
        };
        self.jump_to_camera(cams[next_idx]);
    }

    pub fn load_preset(&mut self, preset_id: &str, custom_name: &str, map_size: Option<MapSize>) {
        let is_blank = preset_id == "blank" || preset_id == "blank_arena";
        let resolved = if preset_id == "cyberlands" { "derby" } else { preset_id };
        let val = build_preset(resolved, self.lang, custom_name);
        let mut doc = crate::track::normalize_doc_value(val, false)
            .map(|(d, _)| d)
            .unwrap_or_else(|_| TrackDoc::blank("New Map", "arena"));
        if !custom_name.is_empty() {
            doc.name = custom_name.to_string();
        }
        if let Some(sz) = map_size {
            doc.size = Some(sz);
        }
        self.tabs.open(doc, None, is_blank, is_blank);
        self.selected.clear();
        self.point_edit_road = None;
        self.psel.clear();
        self.drag = None;
        self.live_road = None;
        self.poly = None;
        self.ball_start = None;
        self.clear_live();
        self.ruler_pts = None;
        self.active_cam_id = None;
        self.pilot_cam = false;
        self.sync_map_text_fields();
        self.mark_dirty_all();
        self.fit_view();
        self.modal = ActiveModal::None;
        let name = self.doc().name.clone();
        self.toast("ok", name);
    }

    pub fn undo(&mut self) {
        if self.tabs.undo() {
            self.selected.clear();
            self.psel.clear();
            self.sync_map_text_fields();
            self.mark_dirty_all();
            self.toast("info", pick(self.lang, "უკან დაბრუნება", "Undo"));
        }
    }

    pub fn redo(&mut self) {
        if self.tabs.redo() {
            self.selected.clear();
            self.psel.clear();
            self.sync_map_text_fields();
            self.mark_dirty_all();
            self.toast("info", pick(self.lang, "წინ გადაყვანა", "Redo"));
        }
    }

    pub fn delete_selected(&mut self) {
        if self.point_edit_road.is_some() && !self.psel.is_empty() {
            let mut by_r: HashMap<u64, HashSet<usize>> = HashMap::new();
            for q in &self.psel {
                if q.k == PointSide::Center {
                    by_r.entry(q.r).or_default().insert(q.i);
                }
            }
            let mut any = false;
            for (rid, set) in by_r {
                let mut doc = self.doc().clone();
                if drop_points(&mut doc, &mut self.cache, rid, &set) {
                    *self.doc_mut() = doc;
                    any = true;
                }
            }
            if any {
                self.psel.clear();
                self.commit();
            }
            return;
        }
        if self.selected.is_empty() {
            return;
        }
        let r_ids: HashSet<u64> = self
            .selected
            .iter()
            .filter_map(|o| match *o {
                ObjRef::Road(id) => Some(id),
                _ => None,
            })
            .collect();
        let i_ids: HashSet<u64> = self
            .selected
            .iter()
            .filter_map(|o| match *o {
                ObjRef::Item(id) => Some(id),
                _ => None,
            })
            .collect();
        let doc = self.doc_mut();
        doc.roads.retain(|r| !r_ids.contains(&r.id) || r.is_locked());
        doc.items.retain(|i| {
            (!i_ids.contains(&i.id) || i.is_locked())
                && !i.r.is_some_and(|rid| r_ids.contains(&rid))
        });
        self.selected.clear();
        self.commit();
    }

    pub fn duplicate_selected(&mut self) {
        let (src, set) = (self.doc().clone(), self.selected.clone());
        if !self.paste_from(&src, &set, 15.0, 15.0).is_empty() {
            self.commit();
            self.sync_prop_text_fields();
        }
    }

    pub fn add_parent_group(&mut self) {
        let id = self.doc_mut().nid();
        let mut g = TrackItem::new(id, "group", r2(self.pose.x), r2(self.pose.y));
        g.title = Some(format!("Group {id}"));
        self.doc_mut().items.push(g);
        self.select_only(Some(ObjRef::Item(id)));
        self.commit();
    }

    /* ---- Background native dialogs & exports (never blocks UI thread) ---- */

    pub fn trigger_open_dialog(&self) {
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        let lang = self.lang.as_str().to_string();
        std::thread::spawn(move || {
            match open_track_dialog(&lang) {
                Ok(Some(res)) => {
                    let _ = tx.send(BgResult::OpenedTrack { path: res.path, content: res.content });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_save(&mut self, force_as: bool) {
        if !self.tabs.has_open_tab() {
            return;
        }
        let content = self.doc().to_json_string();
        let name = self.doc().name.clone();
        let lang = self.lang.as_str().to_string();
        let existing = if force_as {
            None
        } else {
            self.tabs.active_opt().and_then(|t| t.file_path.clone())
        };
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let res = if let Some(p) = existing {
                save_track_direct(&p, &content).map(Some)
            } else {
                save_track_dialog(&name, &content, &lang)
            };
            match res {
                Ok(Some(path)) => {
                    let _ = tx.send(BgResult::SavedTrack { path });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_export_png(&mut self) {
        if !self.tabs.has_open_tab() {
            return;
        }
        let (stx, srx) = mpsc::channel();
        let w = (self.viewport_rect[2] as u32).clamp(640, 2560);
        let h = (self.viewport_rect[3] as u32).clamp(400, 1440);
        self.snapshot_queue.push_back(SnapshotJob {
            pose: self.pose,
            width: w,
            height: h,
            clean: false,
            hide_cam_id: self.active_cam_id,
            reply: stx,
        });
        let name = self.doc().name.clone();
        let lang = self.lang.as_str().to_string();
        let bg_tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            match srx.recv() {
                Ok(Ok(png_bytes)) => {
                    match export_png_dialog(&name, &png_bytes, &lang) {
                        Ok(Some(path)) => {
                            let _ = bg_tx.send(BgResult::ExportedPng { path });
                        }
                        Ok(None) => {}
                        Err(e) => {
                            let _ = bg_tx.send(BgResult::Error(e));
                        }
                    }
                }
                Ok(Err(e)) => {
                    let _ = bg_tx.send(BgResult::Error(e));
                }
                Err(_) => {}
            }
            if let Some(w) = waker {
                w();
            }
        });
        self.wake();
    }

    pub fn trigger_export_obj(&mut self) {
        if !self.tabs.has_open_tab() {
            return;
        }
        self.sync_scene_for_gpu();
        let obj = buffers_to_obj(
            self.scene.land_f32_slice(),
            self.scene.body_f32_slice(),
            &self.doc().name,
        );
        let name = self.doc().name.clone();
        let bg_tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let safe = storage::sanitize_filename(&name);
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(format!("{safe}.obj"))
                .add_filter("Wavefront OBJ", &["obj"])
                .save_file()
            {
                match storage::atomic_write(&path, obj.as_bytes()) {
                    Ok(()) => {
                        let _ = bg_tx.send(BgResult::ExportedObj {
                            path: path.to_string_lossy().to_string(),
                        });
                    }
                    Err(e) => {
                        let _ = bg_tx.send(BgResult::Error(e));
                    }
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_export_ai_pack(&mut self) {
        if !self.tabs.has_open_tab() {
            return;
        }
        self.sync_scene_for_gpu();
        let blueprint_md = self.build_blueprint_md();
        let doc = self.doc().clone();
        let obj_text = buffers_to_obj(
            self.scene.land_f32_slice(),
            self.scene.body_f32_slice(),
            &doc.name,
        );
        let track_json = doc.to_json_string();
        let folder_name = doc.name.clone();
        let lang = self.lang.as_str().to_string();

        // Capture hero perspective shot + top-down shot + every camera bookmark
        let cams: Vec<TrackItem> = doc.items.iter().filter(|i| i.t == "cam_pin").cloned().collect();
        let mut cam_poses: Vec<(String, CameraPose, Option<u64>)> = Vec::new();
        cam_poses.push(("hero_3d.png".to_string(), self.pose, self.active_cam_id));
        let mut top_pose = self.pose;
        top_pose.pitch = 1.56;
        top_pose.yaw = -PI / 2.0;
        top_pose.ortho = 1.0;
        cam_poses.push(("topdown_2d.png".to_string(), top_pose, None));
        for (idx, c) in cams.iter().enumerate() {
            let p = self.camera_bookmark_pose(c);
            cam_poses.push((format!("cam_{:02}.png", idx + 1), p, Some(c.id)));
        }

        let mut shot_rxs: Vec<(String, mpsc::Receiver<Result<Vec<u8>, String>>)> = Vec::new();
        for (fname, pose, hide_cam) in cam_poses {
            let (tx, rx) = mpsc::channel();
            self.snapshot_queue.push_back(SnapshotJob {
                pose,
                width: 1280,
                height: 720,
                clean: true,
                hide_cam_id: hide_cam,
                reply: tx,
            });
            shot_rxs.push((fname, rx));
        }

        let bg_tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let mut shots = Vec::new();
            for (fname, rx) in shot_rxs {
                if let Ok(Ok(bytes)) = rx.recv() {
                    shots.push(AiPackShot {
                        filename: fname,
                        png_bytes: bytes,
                    });
                }
            }
            match export_ai_pack(&folder_name, &blueprint_md, &track_json, &obj_text, shots, &lang) {
                Ok(Some(res)) => {
                    let _ = bg_tx.send(BgResult::ExportedAiPack {
                        dir: res.dir,
                        count: res.files.len(),
                    });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = bg_tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
        self.wake();
    }

    pub fn trigger_mcp_connect(&self, client: &'static str, enable: bool) {
        let bridge = Arc::clone(&self.mcp);
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let res = mcp::connect_client(&bridge, client, enable);
            match res {
                Ok(_) => {
                    let _ = tx.send(BgResult::McpUpdated {
                        msg: format!(
                            "{} {}",
                            client,
                            if enable { "connected" } else { "disconnected" }
                        ),
                        ok: true,
                    });
                }
                Err(e) => {
                    let _ = tx.send(BgResult::McpUpdated { msg: e, ok: false });
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_import_keys(&self) {
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        let lang = self.lang.as_str().to_string();
        std::thread::spawn(move || {
            match import_key_script_dialog(&lang) {
                Ok(Some(res)) => {
                    let _ = tx.send(BgResult::ImportedKeyScript { text: res.content });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_export_keys(&self) {
        let script = self.keys.export_script(self.lang);
        let lang = self.lang.as_str().to_string();
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            match save_key_script_dialog(&script, &lang) {
                Ok(Some(path)) => {
                    let _ = tx.send(BgResult::ExportedKeyScript { path });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn trigger_pick_ref_image(&self, item_id: u64) {
        let tx = self.bg_tx.clone();
        let waker = self.waker.clone();
        let lang = self.lang.as_str().to_string();
        std::thread::spawn(move || {
            match pick_ref_image_dialog(&lang) {
                Ok(Some(res)) => {
                    let _ = tx.send(BgResult::PickedRefImage { item_id, path: res.path });
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = tx.send(BgResult::Error(e));
                }
            }
            if let Some(w) = waker {
                w();
            }
        });
    }

    /* ---- Viewport pointer / drag / wheel interaction ---- */

    pub fn screen_to_world(&mut self, sx: f32, sy: f32) -> [f64; 3] {
        if self.is_3d {
            let cam = self.camera_frame();
            let hit = self.scene.pick3(&cam, sx as f64, sy as f64, None);
            [hit.x, hit.y, hit.z]
        } else {
            let v = self.view_2d();
            let x = v.wx(sx as f64);
            let y = v.wy(sy as f64);
            [x, y, self.scene.ground_at(x, y)]
        }
    }

    pub fn screen_to_world_on_plane(&mut self, sx: f32, sy: f32, plane_z: f64) -> [f64; 3] {
        if self.is_3d {
            let cam = self.camera_frame();
            let hit = self.scene.pick3(&cam, sx as f64, sy as f64, Some(plane_z));
            [hit.x, hit.y, plane_z]
        } else {
            let v = self.view_2d();
            [v.wx(sx as f64), v.wy(sy as f64), plane_z]
        }
    }

    pub fn on_viewport_hover(&mut self, sx: f32, sy: f32) {
        self.cursor_world = self.screen_to_world(sx, sy);
        let [wx, wy, _] = self.cursor_world;
        if self.poly.is_some() {
            let free = self.fly_keys.contains("ShiftLeft") || self.fly_keys.contains("ShiftRight");
            self.poly_hover(wx, wy, free);
        } else if let Some(a) = self.ball_start {
            self.live_pts = vec![a, [wx, wy]];
            self.live_tag = Some(format!("{:.0} m", (wx - a[0]).hypot(wy - a[1])));
        } else if self.tool == "erase" && self.erase_brush {
            self.show_eraser(wx, wy);
        }
        if self.point_edit_road.is_some() {
            self.hovered_place = self.pick_control_point(sx, sy);
            self.gizmo_hover = None;
        } else if !self.selected.is_empty() && self.tool == "sel" && !self.pan_mode {
            let v = self.view_2d();
            let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
            let doc = self.doc().clone();
            self.gizmo_hover = compute_gizmo_frame(
                &doc,
                &mut self.cache,
                &self.scene,
                &self.selected,
                self.gizmo_space,
                cam.as_ref(),
                v,
            )
            .and_then(|gf| hit_test_gizmo(&gf, self.gizmo_mode, self.is_3d, cam.as_ref(), v, sx, sy));
        } else {
            self.gizmo_hover = None;
        }
    }

    pub fn on_viewport_wheel(&mut self, sx: f32, sy: f32, dy: f32) {
        if dy.abs() < 1e-4 {
            return;
        }
        // Rune WheelEvent.dy > 0 on scroll UP (zoom IN), < 0 on scroll DOWN (zoom OUT).
        let steps = (dy.abs() / 40.0).clamp(0.45, 2.5) as f64;
        let factor = if dy > 0.0 { 1.16_f64.powf(steps) } else { (1.0 / 1.16_f64).powf(steps) };
        if !self.is_3d {
            let v0 = self.view_2d();
            let wx = v0.wx(sx as f64);
            let wy = v0.wy(sy as f64);
            self.pose.k = (self.pose.k * factor).clamp(0.06, 18.0);
            let v1 = self.view_2d();
            self.pose.x += wx - v1.wx(sx as f64);
            self.pose.y += wy - v1.wy(sy as f64);
        } else {
            // Zoom toward the cursor's ground/plane intersection for natural 3D studio feel
            let before = self.screen_to_world_on_plane(sx, sy, self.pose.tz);
            self.pose.k = (self.pose.k * factor).clamp(0.06, 18.0);
            let after = self.screen_to_world_on_plane(sx, sy, self.pose.tz);
            let dx = (before[0] - after[0]).clamp(-240.0, 240.0);
            let dy_w = (before[1] - after[1]).clamp(-240.0, 240.0);
            self.pose.x += dx;
            self.pose.y += dy_w;
        }
    }

    fn pick_control_point(&mut self, sx: f32, sy: f32) -> Option<Place> {
        let ed_id = self.point_edit_road?;
        let r = self.doc().road(ed_id)?.clone();
        let g = self.cache.get(&r).clone();
        let v = self.view_2d();
        let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
        let sides = crate::road_ops::road_sides(&r);
        let mut best: Option<(Place, f32)> = None;
        for i in 0..r.pts.len() {
            for &k in &sides {
                let p = point_pos(&r, &g, i, k);
                let sp = if self.is_3d {
                    cam.as_ref()?.project(p[0], p[1], p[2] + 0.4).map(|q| [q[0] as f32, q[1] as f32])
                } else {
                    Some([v.sx(p[0]), v.sy(p[1])])
                };
                if let Some([px, py]) = sp {
                    let d = (sx - px).hypot(sy - py);
                    if d < 12.0 && best.is_none_or(|b| d < b.1) {
                        best = Some((Place { r: r.id, i, k }, d));
                    }
                }
            }
        }
        best.map(|(p, _)| p)
    }

    fn pick_object_at(&mut self, sx: f32, sy: f32) -> Option<ObjRef> {
        let doc = self.doc().clone();
        let v = self.view_2d();
        let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
        let w = self.screen_to_world(sx, sy);

        // 1. Check non-arena items first by screen proximity
        let mut best_it: Option<(u64, f32)> = None;
        for it in &doc.items {
            if it.is_hidden() || it.is_locked() || it.t == "arena" {
                continue;
            }
            let (px, py, _) = item_pos(&doc, &mut self.cache, it);
            let pz = self.scene.item_z(&doc, &mut self.cache, it);
            let sp = if self.is_3d {
                cam.as_ref().and_then(|c| c.project(px, py, pz)).map(|q| [q[0] as f32, q[1] as f32])
            } else {
                Some([v.sx(px), v.sy(py)])
            };
            if let Some([ix, iy]) = sp {
                let d = (sx - ix).hypot(sy - iy);
                let hit_r = ((it.size * 0.45 * self.pose.k) as f32).clamp(12.0, 44.0);
                if d < hit_r && best_it.is_none_or(|b| d < b.1) {
                    best_it = Some((it.id, d));
                }
            }
        }
        if let Some((id, _)) = best_it {
            return Some(ObjRef::Item(id));
        }

        // 2. Roads by world proximity
        let mut best_road: Option<(u64, f64)> = None;
        for r in &doc.roads {
            if r.is_hidden() || r.is_locked() {
                continue;
            }
            let g = self.cache.get(r).clone();
            if let Some(nr) = near_road(r, &g, w[0], w[1], 40.0) {
                if nr.d < nr.w * 0.55 + 4.0 && best_road.is_none_or(|b| nr.d < b.1) {
                    best_road = Some((r.id, nr.d));
                }
            } else if crate::road_geo::inside_road(r, &g, w[0], w[1]) {
                best_road = Some((r.id, 0.0));
            }
        }
        if let Some((id, _)) = best_road {
            return Some(ObjRef::Road(id));
        }

        // 3. Arenas last (largest floor surfaces)
        for it in &doc.items {
            if it.is_hidden() || it.is_locked() || it.t != "arena" {
                continue;
            }
            if pt_in_poly(&arena_poly(it), w[0], w[1]) {
                return Some(ObjRef::Item(it.id));
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn on_viewport_drag(
        &mut self,
        phase: Phase,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        clicks: u32,
        cancelled: bool,
        button: PointerButton,
        mods: Mods,
    ) {
        self.open_menu = None;
        self.open_flyout = None;
        self.add_popover_open = false;

        match phase {
            Phase::Down => {
                let space_held = self.fly_keys.contains("Space");
                let want_pan = (button == PointerButton::Primary && (self.pan_mode || space_held || (mods.alt && !mods.ctrl)))
                    || (button == PointerButton::Middle && mods.shift)
                    || (button == PointerButton::Secondary && mods.shift)
                    || (!self.is_3d && matches!(button, PointerButton::Secondary | PointerButton::Middle));
                if want_pan {
                    if self.is_3d {
                        self.drag = Some(ViewportDrag::Pan3D {
                            x0: x,
                            y0: y,
                            vx0: self.pose.x,
                            vy0: self.pose.y,
                            tz0: self.pose.tz,
                        });
                    } else {
                        self.drag = Some(ViewportDrag::Pan2D {
                            x0: x,
                            y0: y,
                            wx0: self.pose.x,
                            wy0: self.pose.y,
                        });
                    }
                    return;
                }

                // 3D Orbit: Right drag, Middle drag, or Shift+Left drag (when not in point edit)
                let want_orbit = self.is_3d
                    && (matches!(button, PointerButton::Secondary | PointerButton::Middle)
                        || (button == PointerButton::Primary
                            && mods.shift
                            && self.point_edit_road.is_none()
                            && self.tool == "sel"));
                if want_orbit {
                    let pending_toggle = if button == PointerButton::Primary && mods.shift {
                        self.pick_object_at(x, y)
                    } else {
                        None
                    };
                    self.drag = Some(ViewportDrag::Orbit {
                        x0: x,
                        y0: y,
                        yaw0: self.pose.yaw,
                        pitch0: self.pose.pitch,
                        moved: false,
                        pending_toggle,
                    });
                    return;
                }

                // Primary button down — route by active tool
                let w = self.screen_to_world(x, y);
                let tool = self.tool.clone();

                // Eraser
                if tool == "erase" && self.erase_brush {
                    let any = self.erase_at(w[0], w[1]);
                    self.drag = Some(ViewportDrag::Erase { last: [w[0], w[1]], any });
                    return;
                }
                if tool == "erase" {
                    if let Some(hit) = self.pick_object_at(x, y) {
                        self.selected = vec![hit];
                        self.delete_selected();
                    }
                    return;
                }

                // Ruler
                if tool == "rule" {
                    self.ruler_pts = Some(([w[0], w[1]], [w[0], w[1]]));
                    self.drag = Some(ViewportDrag::Ruler { p0: [w[0], w[1]], p1: [w[0], w[1]] });
                    return;
                }

                // Roads with exact corners go by clicks, the circle and the ball from point to point
                if matches!(tool.as_str(), "ang" | "arc") {
                    self.poly_click(w[0], w[1], mods.shift, clicks >= 2);
                    return;
                }
                if tool == "ring" {
                    self.drag = Some(ViewportDrag::Circle { c: [w[0], w[1]] });
                    return;
                }
                if tool == "ball" {
                    let a = self.ball_start.take().unwrap_or([w[0], w[1]]);
                    self.drag = Some(ViewportDrag::Ball { a });
                    return;
                }

                // Road drawing tools
                if matches!(tool.as_str(), "pen" | "river" | "field" | "rail") {
                    let kind = match tool.as_str() {
                        "river" => "river",
                        "field" => "field",
                        "rail" => "rail",
                        _ => self.road_kind.as_str(),
                    }
                    .to_string();
                    let closed = tool == "field" || self.road_closed;
                    let fill = tool == "field";
                    let on = if closed { None } else { self.pen_start(&kind, w[0], w[1]) };
                    let first = on.map_or([w[0], w[1]], |o| o.2);
                    self.live_pts = vec![first];
                    self.drag = Some(ViewportDrag::DrawFree {
                        pts: vec![first],
                        kind,
                        closed,
                        fill,
                        ext: on.map(|o| (o.0, o.1)),
                    });
                    return;
                }

                // Box/Plaza/Pool tools
                if matches!(tool.as_str(), "plr" | "plo" | "pool") {
                    let is_pool = tool == "pool";
                    let shape = if tool == "plr" {
                        "r".to_string()
                    } else if tool == "plo" {
                        "o".to_string()
                    } else {
                        self.pool_shape.clone()
                    };
                    if is_pool && shape == "free" {
                        self.live_pts = vec![[w[0], w[1]]];
                        self.drag = Some(ViewportDrag::DrawFree {
                            pts: vec![[w[0], w[1]]],
                            kind: "river".into(),
                            closed: true,
                            fill: true,
                            ext: None,
                        });
                    } else {
                        self.drag = Some(ViewportDrag::DrawBox {
                            p0: [w[0], w[1]],
                            p1: [w[0], w[1]],
                            shape,
                            is_pool,
                        });
                    }
                    return;
                }

                // Brushes (trees, rocks, scatter traps)
                if matches!(tool.as_str(), "pine" | "rock_brush" | "rtrap_brush") {
                    self.place_brush_stamp(&tool, w[0], w[1]);
                    self.drag = Some(ViewportDrag::PaintBrush { last: [w[0], w[1]], tool });
                    return;
                }

                // Single-click item placement & road tools
                if tool != "sel" {
                    if tool == "wid" {
                        self.start_stretch(&tool, w[0], w[1]);
                        return;
                    }
                    if tool == "join" {
                        if let Some(ObjRef::Road(rid)) = self.pick_object_at(x, y) {
                            self.select_only(Some(ObjRef::Road(rid)));
                            self.point_edit_road = Some(rid);
                            self.refresh_welds();
                            self.toast("info", pick(self.lang, "მონიშნეთ 2 წერტილი და დააჭირეთ M შეერთებისთვის", "Select 2 road points and press M to join"));
                        } else {
                            self.toast("warn", pick(self.lang, "დააკლიკეთ გზაზე შეერთებისთვის", "Click a road to edit & join points"));
                        }
                        return;
                    }
                    if item_def(&tool).is_some() {
                        self.start_placing(&tool, w);
                        return;
                    }
                    // Feature tools (bridges, tunnels, ramps, banks, fences, etc.): pull along the road
                    if crate::catalog::feat_def(&tool).is_some() {
                        self.start_stretch(&tool, w[0], w[1]);
                        return;
                    }
                }

                // Select & Move tool
                // 1) Point-edit mode
                if let Some(ed_rid) = self.point_edit_road {
                    if let Some(pl) = self.pick_control_point(x, y) {
                        let line = match self.psel[..] {
                            [a] if mods.shift
                                && !mods.ctrl
                                && a != pl
                                && a.r == pl.r
                                && a.k == PointSide::Center
                                && pl.k == PointSide::Center => Some((a, pl)),
                            _ => None,
                        };
                        if mods.shift || mods.ctrl {
                            if let Some(pos) = self.psel.iter().position(|p| *p == pl) {
                                self.psel.remove(pos);
                            } else {
                                self.psel.push(pl);
                            }
                        } else if !self.psel.contains(&pl) {
                            self.psel = vec![pl];
                        }
                        let doc = self.doc().clone();
                        let grabs = if self.move_entire_road {
                            let all_pts: Vec<Place> = doc
                                .road(ed_rid)
                                .map(|r| (0..r.pts.len()).map(|i| Place { r: ed_rid, i, k: PointSide::Center }).collect())
                                .unwrap_or_else(|| self.psel.clone());
                            grab_points(&doc, &mut self.cache, &all_pts, 0.0, 0.0, false)
                        } else {
                            grab_points(&doc, &mut self.cache, &self.psel, self.soft_r, self.esoft_r, false)
                        };
                        let p0 = doc
                            .road(pl.r)
                            .map(|r| {
                                let g = self.cache.get(r).clone();
                                point_pos(r, &g, pl.i, pl.k)
                            })
                            .unwrap_or(w);
                        let w_plane = self.screen_to_world_on_plane(x, y, p0[2]);
                        self.drag = Some(ViewportDrag::DragPoints {
                            w0: w_plane,
                            grabs,
                            z_mode: mods.shift || self.axis_lock == Some('Z'),
                            moved: false,
                            line,
                        });
                    } else {
                        let additive = mods.shift || mods.ctrl;
                        if !additive {
                            self.psel.clear();
                        }
                        self.drag = Some(ViewportDrag::Marquee { x0: x, y0: y, x1: x, y1: y, additive });
                    }
                    return;
                }

                // 2) Gizmo handle hit
                if !self.selected.is_empty() {
                    let v = self.view_2d();
                    let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
                    let doc = self.doc().clone();
                    if let Some(gf) = compute_gizmo_frame(
                        &doc,
                        &mut self.cache,
                        &self.scene,
                        &self.selected,
                        self.gizmo_space,
                        cam.as_ref(),
                        v,
                    ) {
                        if let Some(handle) = hit_test_gizmo(&gf, self.gizmo_mode, self.is_3d, cam.as_ref(), v, x, y) {
                            self.gizmo_active = Some(handle);
                            let mover = self.begin_mover_for_selected(Some(gf.origin));
                            let w_plane = self.screen_to_world_on_plane(x, y, gf.origin[2]);
                            self.drag = Some(ViewportDrag::Gizmo {
                                handle,
                                x0: x,
                                y0: y,
                                w0: w_plane,
                                ax_x: gf.ax_x,
                                ax_y: gf.ax_y,
                                mover,
                                moved: false,
                            });
                            return;
                        }
                    }
                }

                // 3) Object picking
                if let Some(hit) = self.pick_object_at(x, y) {
                    // Double-click a road -> enter Point-Edit mode
                    if clicks >= 2 {
                        if let ObjRef::Road(rid) = hit {
                            self.select_only(Some(hit));
                            self.point_edit_road = Some(rid);
                            self.psel.clear();
                            self.refresh_welds();
                            self.toast("info", pick(self.lang, "წერტილების რედაქტირება (Tab — გამოსვლა)", "Point Edit Mode (Tab to exit)"));
                            return;
                        }
                    }
                    let copy = mods.ctrl && mods.alt;
                    if copy {
                        if !self.selected.contains(&hit) {
                            self.select_only(Some(hit));
                        }
                    } else if mods.shift || mods.ctrl {
                        if let Some(pos) = self.selected.iter().position(|o| *o == hit) {
                            self.selected.remove(pos);
                        } else {
                            self.selected.push(hit);
                        }
                    } else if !self.selected.contains(&hit) {
                        self.select_only(Some(hit));
                    }
                    self.sync_prop_text_fields();
                    let copied = if copy {
                        let (src, set) = (self.doc().clone(), self.selected.clone());
                        self.paste_from(&src, &set, 0.0, 0.0)
                    } else {
                        Vec::new()
                    };
                    let mover = if copy { self.rigid_mover(&copied) } else { self.begin_mover_for_selected(None) };
                    let w_plane = self.screen_to_world_on_plane(x, y, mover.pivot[2]);
                    self.drag = Some(ViewportDrag::MoveDirect { w0: w_plane, mover, moved: false, copied });
                } else {
                    if !mods.shift && !mods.ctrl {
                        self.selected.clear();
                    }
                    self.drag = Some(ViewportDrag::Marquee {
                        x0: x,
                        y0: y,
                        x1: x,
                        y1: y,
                        additive: mods.shift || mods.ctrl,
                    });
                }
            }
            Phase::Move => {
                let Some(mut d) = self.drag.take() else { return };
                match &mut d {
                    ViewportDrag::Orbit { yaw0, pitch0, moved, .. } => {
                        if dx.hypot(dy) >= 3.0 {
                            *moved = true;
                        }
                        if *moved {
                            self.pose.yaw = *yaw0 - (dx as f64) * 0.0065;
                            self.pose.pitch = (*pitch0 + (dy as f64) * 0.0065).clamp(0.05, 1.56);
                            if self.pose.ortho > 0.0 {
                                self.pose.ortho = 0.0;
                            }
                        }
                    }
                    ViewportDrag::Pan2D { wx0, wy0, .. } => {
                        self.pose.x = *wx0 - (dx as f64) / self.pose.k.max(0.01);
                        self.pose.y = *wy0 + (dy as f64) / self.pose.k.max(0.01);
                    }
                    ViewportDrag::Pan3D { vx0, vy0, tz0, .. } => {
                        let (r, u, _) = crate::mesh3d::cam_basis(self.pose.yaw, self.pose.pitch);
                        let scale = 1.0 / self.pose.k.max(0.02);
                        let sx = -(dx as f64) * scale;
                        let sy = (dy as f64) * scale;
                        self.pose.x = *vx0 + r[0] * sx + u[0] * sy;
                        self.pose.y = *vy0 + r[1] * sx + u[1] * sy;
                        self.pose.tz = *tz0 + u[2] * sy * 0.6;
                    }
                    ViewportDrag::Marquee { x1, y1, .. } => {
                        *x1 = x;
                        *y1 = y;
                    }
                    ViewportDrag::Gizmo { handle, w0, ax_x, ax_y, mover, moved, .. } => {
                        *moved = true;
                        let w = self.screen_to_world_on_plane(x, y, w0[2]);
                        let raw_dx = w[0] - w0[0];
                        let raw_dy = w[1] - w0[1];
                        let (mut ddx, mut ddy, mut ddz, mut deg, mut sc) = (0.0, 0.0, 0.0, 0.0, 1.0);
                        let snap = |v: f64| if self.gizmo_snap { v.round() } else { v };
                        match *handle {
                            GizmoHandle::MoveX => {
                                let t = snap(raw_dx * ax_x[0] + raw_dy * ax_x[1]);
                                ddx = ax_x[0] * t;
                                ddy = ax_x[1] * t;
                            }
                            GizmoHandle::MoveY => {
                                let t = snap(raw_dx * ax_y[0] + raw_dy * ax_y[1]);
                                ddx = ax_y[0] * t;
                                ddy = ax_y[1] * t;
                            }
                            GizmoHandle::MoveZ => ddz = snap(-(dy as f64) / self.pose.k.max(0.1)),
                            GizmoHandle::PlaneXY => {
                                ddx = snap(raw_dx);
                                ddy = snap(raw_dy);
                            }
                            GizmoHandle::RotateZ => {
                                deg = (dx as f64) * 0.8;
                                if self.gizmo_snap {
                                    deg = (deg / 15.0).round() * 15.0;
                                }
                            }
                            GizmoHandle::ScaleUniform | GizmoHandle::ScaleX | GizmoHandle::ScaleY => {
                                sc = (1.0 + (dx as f64) * 0.006).clamp(0.15, 6.0);
                            }
                        }
                        let mut doc = self.doc().clone();
                        mover_apply(&mut doc, &mut self.cache, mover, ddx, ddy, ddz, deg, sc);
                        self.hold_moved(&mut doc, mover, deg);
                        *self.doc_mut() = doc;
                        self.scene.mark_mesh_dirty();
                    }
                    ViewportDrag::MoveDirect { w0, mover, moved, .. } => {
                        if *moved || dx.hypot(dy) > 3.0 {
                            *moved = true;
                            let w = self.screen_to_world_on_plane(x, y, w0[2]);
                            let mut ddx = w[0] - w0[0];
                            let mut ddy = w[1] - w0[1];
                            let mut ddz = 0.0;
                            match self.axis_lock {
                                Some('X') => ddy = 0.0,
                                Some('Y') => ddx = 0.0,
                                Some('Z') => {
                                    ddx = 0.0;
                                    ddy = 0.0;
                                    ddz = -(dy as f64) / self.pose.k.max(0.1);
                                }
                                _ => {}
                            }
                            if self.gizmo_snap {
                                ddx = ddx.round();
                                ddy = ddy.round();
                                ddz = ddz.round();
                            }
                            let mut doc = self.doc().clone();
                            mover_apply(&mut doc, &mut self.cache, mover, ddx, ddy, ddz, 0.0, 1.0);
                            self.hold_moved(&mut doc, mover, 0.0);
                            *self.doc_mut() = doc;
                            self.scene.mark_mesh_dirty();
                        }
                    }
                    ViewportDrag::DragPoints { w0, grabs, z_mode, moved, .. } => {
                        if !*moved && dx.hypot(dy) <= 3.0 {
                            self.drag = Some(d);
                            return;
                        }
                        *moved = true;
                        let mut doc = self.doc().clone();
                        if *z_mode {
                            let dz = -(dy as f64) / self.pose.k.max(0.1);
                            move_grabbed_by(&mut doc, &mut self.cache, grabs, 0.0, 0.0, dz);
                        } else {
                            let w = self.screen_to_world_on_plane(x, y, w0[2]);
                            let mut ddx = w[0] - w0[0];
                            let mut ddy = w[1] - w0[1];
                            if self.axis_lock == Some('X') { ddy = 0.0; }
                            if self.axis_lock == Some('Y') { ddx = 0.0; }
                            move_grabbed_by(&mut doc, &mut self.cache, grabs, ddx, ddy, 0.0);
                        }
                        *self.doc_mut() = doc;
                        self.scene.mark_mesh_dirty();
                    }
                    ViewportDrag::DrawFree { pts, .. } => {
                        let w = self.screen_to_world(x, y);
                        if pts.last().is_none_or(|p| (p[0] - w[0]).hypot(p[1] - w[1]) >= 4.0) {
                            pts.push([w[0], w[1]]);
                            self.live_pts = pts.clone();
                        }
                    }
                    ViewportDrag::DrawBox { p0, p1, .. } => {
                        let w = self.screen_to_world(x, y);
                        *p1 = [w[0], w[1]];
                        self.live_pts = vec![*p0, [p1[0], p0[1]], *p1, [p0[0], p1[1]], *p0];
                    }
                    ViewportDrag::Ruler { p0, p1 } => {
                        let w = self.screen_to_world(x, y);
                        *p1 = [w[0], w[1]];
                        self.ruler_pts = Some((*p0, *p1));
                    }
                    ViewportDrag::PaintBrush { last, tool } => {
                        let w = self.screen_to_world(x, y);
                        if (w[0] - last[0]).hypot(w[1] - last[1]) >= 18.0 {
                            *last = [w[0], w[1]];
                            let tl = tool.clone();
                            self.place_brush_stamp(&tl, w[0], w[1]);
                        }
                    }
                    ViewportDrag::Erase { last, any } => {
                        let w = self.screen_to_world(x, y);
                        if (w[0] - last[0]).hypot(w[1] - last[1]) >= self.erase_r * 0.3 {
                            *last = [w[0], w[1]];
                            *any |= self.erase_at(w[0], w[1]);
                        } else {
                            self.show_eraser(w[0], w[1]);
                        }
                    }
                    ViewportDrag::Stretch(a) => {
                        let w = self.screen_to_world(x, y);
                        self.go_on_stretching(a, w[0], w[1]);
                    }
                    ViewportDrag::Place(p) => {
                        let w = self.screen_to_world(x, y);
                        self.go_on_placing(p, w);
                    }
                    ViewportDrag::Circle { c } => {
                        let w = self.screen_to_world(x, y);
                        self.draw_circle(*c, w[0], w[1]);
                    }
                    ViewportDrag::Ball { a } => {
                        let w = self.screen_to_world(x, y);
                        self.live_pts = vec![*a, [w[0], w[1]]];
                        self.live_tag = Some(format!("{:.0} m", (w[0] - a[0]).hypot(w[1] - a[1])));
                    }
                }
                self.drag = Some(d);
            }
            Phase::Up => {
                self.gizmo_active = None;
                let Some(d) = self.drag.take() else { return };
                if cancelled {
                    self.clear_live();
                    match d {
                        ViewportDrag::MoveDirect { copied, .. } if !copied.is_empty() => {
                            self.remove_objects(&copied);
                            self.selected.clear();
                        }
                        ViewportDrag::Erase { any: true, .. } => self.commit(),
                        ViewportDrag::Place(p) => {
                            let set: Vec<ObjRef> = p.ids.iter().map(|i| ObjRef::Item(*i)).collect();
                            self.remove_objects(&set);
                        }
                        ViewportDrag::Gizmo { mover, moved: true, .. }
                        | ViewportDrag::MoveDirect { mover, moved: true, .. } => {
                            let mut doc = self.doc().clone();
                            mover_apply(&mut doc, &mut self.cache, &mover, 0.0, 0.0, 0.0, 0.0, 1.0);
                            *self.doc_mut() = doc;
                            self.mark_dirty_all();
                        }
                        ViewportDrag::DragPoints { grabs, moved: true, .. } => {
                            let mut doc = self.doc().clone();
                            move_grabbed_by(&mut doc, &mut self.cache, &grabs, 0.0, 0.0, 0.0);
                            *self.doc_mut() = doc;
                            self.mark_dirty_all();
                        }
                        _ => {}
                    }
                    return;
                }
                match d {
                    ViewportDrag::Orbit { moved: false, pending_toggle: Some(hit), .. } => {
                        if let Some(pos) = self.selected.iter().position(|o| *o == hit) {
                            self.selected.remove(pos);
                        } else {
                            self.selected.push(hit);
                        }
                        self.sync_prop_text_fields();
                    }
                    ViewportDrag::MoveDirect { moved: false, copied, .. } if !copied.is_empty() => {
                        self.remove_objects(&copied);
                        self.selected.clear();
                    }
                    ViewportDrag::Gizmo { moved, mover, .. } | ViewportDrag::MoveDirect { moved, mover, .. } => {
                        if moved {
                            let mut doc = self.doc().clone();
                            update_all_bridges(&mut doc, &mut self.cache);
                            *self.doc_mut() = doc;
                            self.unite_moved(&mover);
                            self.commit();
                        }
                    }
                    ViewportDrag::DragPoints { moved: false, line: Some((a, b)), .. } => self.straighten_to(a, b),
                    ViewportDrag::DragPoints { moved, z_mode, grabs, .. } => {
                        if moved {
                            if !z_mode {
                                let mut was = HashMap::new();
                                for g in &grabs {
                                    if let (Some(a), Some(b)) = (g.orig_pts.first(), g.orig_pts.last()) {
                                        was.insert((g.road_id, 0), [a[0], a[1]]);
                                        was.insert((g.road_id, 1), [b[0], b[1]]);
                                    }
                                }
                                self.settle_points(&was);
                            }
                            self.commit();
                        }
                    }
                    ViewportDrag::Erase { any, .. } => {
                        if any {
                            self.commit();
                        }
                    }
                    ViewportDrag::Stretch(a) => {
                        self.clear_live();
                        self.end_stretch(a, mods.shift);
                    }
                    ViewportDrag::Place(p) => {
                        self.select_only(p.ids.last().map(|i| ObjRef::Item(*i)));
                        self.commit();
                    }
                    ViewportDrag::Circle { c } => {
                        let w = self.screen_to_world(x, y);
                        self.finish_circle(c, w[0], w[1]);
                    }
                    ViewportDrag::Ball { a } => {
                        let w = self.screen_to_world(x, y);
                        self.finish_ball(a, w[0], w[1]);
                    }
                    ViewportDrag::Marquee { x0, y0, x1, y1, .. } if self.point_edit_road.is_some() => {
                        if (x1 - x0).hypot(y1 - y0) > 6.0 {
                            self.pick_points_in([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]);
                        }
                    }
                    ViewportDrag::Marquee { x0, y0, x1, y1, additive } => {
                        if (x1 - x0).hypot(y1 - y0) > 6.0 {
                            let bx0 = x0.min(x1);
                            let bx1 = x0.max(x1);
                            let by0 = y0.min(y1);
                            let by1 = y0.max(y1);
                            let v = self.view_2d();
                            let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
                            let doc = self.doc().clone();
                            let mut picked = if additive { self.selected.clone() } else { Vec::new() };
                            for it in &doc.items {
                                if it.is_hidden() || it.is_locked() || it.t == "arena" {
                                    continue;
                                }
                                let (px, py, _) = item_pos(&doc, &mut self.cache, it);
                                let pz = self.scene.item_z(&doc, &mut self.cache, it);
                                let sp = if self.is_3d {
                                    cam.as_ref().and_then(|c| c.project(px, py, pz)).map(|q| [q[0] as f32, q[1] as f32])
                                } else {
                                    Some([v.sx(px), v.sy(py)])
                                };
                                if let Some([ix, iy]) = sp {
                                    if ix >= bx0 && ix <= bx1 && iy >= by0 && iy <= by1 {
                                        let o = ObjRef::Item(it.id);
                                        if !picked.contains(&o) {
                                            picked.push(o);
                                        }
                                    }
                                }
                            }
                            // A road is chosen when all of it lies in the frame.
                            for r in doc.roads.iter().filter(|r| !r.is_hidden() && !r.is_locked()) {
                                let inside = r.pts.iter().all(|p| {
                                    let sp = if self.is_3d {
                                        cam.as_ref().and_then(|c| c.project(p[0], p[1], p[2])).map(|q| [q[0] as f32, q[1] as f32])
                                    } else {
                                        Some([v.sx(p[0]), v.sy(p[1])])
                                    };
                                    sp.is_some_and(|q| q[0] >= bx0 && q[0] <= bx1 && q[1] >= by0 && q[1] <= by1)
                                });
                                let o = ObjRef::Road(r.id);
                                if inside && !r.pts.is_empty() && !picked.contains(&o) {
                                    picked.push(o);
                                }
                            }
                            self.selected = picked;
                            self.sync_prop_text_fields();
                        }
                    }
                    ViewportDrag::DrawFree { pts, kind, closed, fill, ext } => {
                        self.clear_live();
                        let back = ext.is_none() && !closed && kind != "river" && self.pen_closes(&pts);
                        let closed = closed || back;
                        if let (Some((id, end)), true) = (ext, pts.len() >= 2) {
                            let line = smooth_polyline(&pts, false, 8.0);
                            if line.len() >= 2 {
                                self.finish_extension(id, end, &line);
                            }
                        } else if pts.len() >= 2 {
                            let smoothed = smooth_polyline(&pts, closed, 8.0);
                            if smoothed.len() >= 2 {
                                let is_pool = kind == "river" && closed && fill;
                                let id = self.doc_mut().nid();
                                let name = format!("{} {}", crate::i18n::kind_name(self.lang, &kind), self.doc().roads.len() + 1);
                                let road = if is_pool {
                                    make_pool_road(
                                        id,
                                        name,
                                        "free",
                                        pts[0],
                                        *pts.last().unwrap(),
                                        &pts,
                                        &self.liquid,
                                        Some(self.liquid_color.clone()),
                                        self.pool_low,
                                        self.pool_deep,
                                        self.pool_rim,
                                        false,
                                    )
                                } else {
                                    let w = if kind == "ball" { 3.0 } else { self.road_w };
                                    let rpts: Vec<Vec<f64>> = smoothed
                                        .iter()
                                        .map(|p| vec![r4(p[0]), r4(p[1]), r4(self.scene.ground_at(p[0], p[1]).max(0.0)), r4(w)])
                                        .collect();
                                    let mut r = Road {
                                        id,
                                        name,
                                        kind: kind.clone(),
                                        closed,
                                        fill: if fill { Some(true) } else { None },
                                        cond: if self.road_cond == "dry" { None } else { Some(self.road_cond.clone()) },
                                        pts: rpts,
                                        feats: Vec::new(),
                                        own: None,
                                        step: if kind == "ball" { Some(5) } else { None },
                                        every: if kind == "ball" { Some(3.0) } else { None },
                                        speed: if kind == "ball" { Some(50.0) } else { None },
                                        slow: None,
                                        liq: if kind == "river" && self.liquid != "water" { Some(self.liquid.clone()) } else { None },
                                        lc: if kind == "river" && self.liquid == "custom" { Some(self.liquid_color.clone()) } else { None },
                                        low: None,
                                        deep: if kind == "river" { Some(self.pool_deep) } else { None },
                                        dmg: None,
                                        rim: None,
                                        auto: if kind == "river" { Some(true) } else { None },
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
                                        extra: Default::default(),
                                    };
                                    resample_road(&mut r, STEP);
                                    Some(r)
                                };
                                if let Some(r) = road {
                                    let rid = r.id;
                                    let is_wet = r.is_wet();
                                    self.doc_mut().roads.push(r);
                                    if is_wet {
                                        let mut doc = self.doc().clone();
                                        compute_river_z(&mut doc, &mut self.cache, rid);
                                        update_bridges(&mut doc, &mut self.cache, rid);
                                        *self.doc_mut() = doc;
                                    }
                                    let rid = if kind == "field" { rid } else { self.finish_new_road(rid) };
                                    self.select_only(Some(ObjRef::Road(rid)));
                                    self.commit();
                                }
                            }
                        }
                    }
                    ViewportDrag::DrawBox { p0, p1, shape, is_pool } => {
                        self.live_pts.clear();
                        let w = (p1[0] - p0[0]).abs();
                        let h = (p1[1] - p0[1]).abs();
                        if w >= 6.0 && h >= 6.0 {
                            let id = self.doc_mut().nid();
                            if is_pool {
                                let name = format!("Pool {}", self.doc().roads.len() + 1);
                                if let Some(r) = make_pool_road(
                                    id,
                                    name,
                                    &shape,
                                    p0,
                                    p1,
                                    &[],
                                    &self.liquid,
                                    Some(self.liquid_color.clone()),
                                    self.pool_low,
                                    self.pool_deep,
                                    self.pool_rim,
                                    mods.shift,
                                ) {
                                    self.doc_mut().roads.push(r);
                                    let mut doc = self.doc().clone();
                                    update_bridges(&mut doc, &mut self.cache, id);
                                    *self.doc_mut() = doc;
                                    self.select_only(Some(ObjRef::Road(id)));
                                    self.commit();
                                }
                            } else {
                                let plz = PlazaSpec {
                                    t: shape,
                                    x: r4((p0[0] + p1[0]) * 0.5),
                                    y: r4((p0[1] + p1[1]) * 0.5),
                                    w: w.round(),
                                    h: h.round(),
                                    a: 0.0,
                                };
                                let r = Road {
                                    id,
                                    name: format!("Plaza {}", self.doc().roads.len() + 1),
                                    kind: self.road_kind.clone(),
                                    closed: true,
                                    fill: Some(true),
                                    cond: if self.road_cond == "dry" { None } else { Some(self.road_cond.clone()) },
                                    pts: plaza_pts(&plz),
                                    feats: Vec::new(),
                                    own: Some(true),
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
                                    plz: Some(plz),
                                    e0: None,
                                    e1: None,
                                    fam: None,
                                    lane: None,
                                    grp: None,
                                    par: None,
                                    hide: None,
                                    lock: None,
                                    air: None,
                                    extra: Default::default(),
                                };
                                self.doc_mut().roads.push(r);
                                self.select_only(Some(ObjRef::Road(id)));
                                self.commit();
                            }
                        }
                    }
                    ViewportDrag::PaintBrush { .. } => {
                        self.commit();
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn begin_mover_for_selected(&mut self, pivot: Option<[f64; 3]>) -> MoverHandle {
        let doc = self.doc().clone();
        self.cache.ensure_all(&doc);
        let item_zs: HashMap<u64, f64> = doc
            .items
            .iter()
            .map(|it| (it.id, self.scene.item_z(&doc, &mut self.cache, it)))
            .collect();
        let soft = if self.move_entire_road { 0.0 } else { self.soft_r };
        let esoft = if self.move_entire_road { 0.0 } else { self.esoft_r };
        mover_begin(&doc, &mut self.cache, &self.selected, pivot, soft, esoft, |it| {
            item_zs.get(&it.id).copied().unwrap_or(0.0)
        })
    }

    pub fn place_new_items(&mut self, t: &str, x: f64, y: f64, z: f64) -> Vec<u64> {
        let coords = self.sym_points(x, y);
        let mut ids = Vec::new();
        for (px, py) in coords {
            let id = self.doc_mut().nid();
            let mut it = TrackItem::new(id, t, r2(px), r2(py));
            match t {
                "arena" => {
                    it.shape = Some(self.arena_shape.clone());
                    it.mat = Some(self.arena_mat.clone());
                    it.size = self.arena_size;
                    it.wall_h = Some(self.arena_wall_h);
                }
                "hazard" => it.mat = Some(self.hazard_mat.clone()),
                "weapon" => it.weapon = Some(self.weapon.clone()),
                "portal" => it.pair = Some(self.portal_pair.clone()),
                "rock" => {
                    it.form = Some(self.rock_form.clone());
                    it.tone = Some(self.rock_tone.clone());
                }
                "blockout" => {
                    it.shape = Some(self.block_shape.clone());
                    it.color = Some(self.block_color.clone());
                }
                "prompt_pin" => {
                    it.priority = Some(self.priority.clone());
                    it.title = Some(format!("Pin {id}"));
                }
                "cam_pin" => {
                    it.title = Some(format!("Camera {}", self.doc().items.iter().filter(|i| i.t == "cam_pin").count() + 1));
                    it.h = Some(22.0);
                    it.pitch = Some(28.0);
                }
                "scale_ref" => it.ref_kind = Some(self.scale_ref_kind.clone()),
                "flow_arrow" => it.flow_kind = Some(self.flow_kind.clone()),
                "note" => it.text = Some(pick(self.lang, "შენიშვნა", "Note").to_string()),
                _ => {}
            }
            let it = self.attach_new(it, z, false);
            self.doc_mut().items.push(it);
            ids.push(id);
        }
        ids
    }

    fn place_brush_stamp(&mut self, tool: &str, x: f64, y: f64) {
        match tool {
            "pine" => {
                let id = self.doc_mut().nid();
                let mut it = TrackItem::new(id, "pine", r2(x), r2(y));
                it.size = 10.0 + ((id * 17) % 10) as f64;
                self.doc_mut().items.push(it);
                self.scene.mark_mesh_dirty();
            }
            "rock_brush" => {
                let id = self.doc_mut().nid();
                let mut it = TrackItem::new(id, "rock", r2(x), r2(y));
                it.form = Some(self.rock_form.clone());
                it.tone = Some(self.rock_tone.clone());
                it.size = 12.0 + ((id * 13) % 14) as f64;
                it.rot = ((id * 53) % 360) as f64;
                self.doc_mut().items.push(it);
                self.scene.mark_mesh_dirty();
            }
            "rtrap_brush" => {
                let pool: Vec<String> = RANDOM_TRAP_POOL.iter().map(|s| s.to_string()).collect();
                let mut doc = self.doc().clone();
                scatter_random_traps(&mut doc, 3, &pool, Some(x), Some(y), Some(38.0), 14.0);
                *self.doc_mut() = doc;
                self.scene.mark_mesh_dirty();
            }
            _ => {}
        }
    }

    /// Adds all points of the edited road that lie in the frame to the chosen ones.
    fn pick_points_in(&mut self, b: [f32; 4]) {
        let Some(r) = self.point_edit_road.and_then(|id| self.doc().road(id)).cloned() else { return };
        let g = self.cache.get_rc(&r);
        let v = self.view_2d();
        let cam = if self.is_3d { Some(self.camera_frame()) } else { None };
        for i in 0..r.pts.len() {
            for k in crate::road_ops::road_sides(&r) {
                let p = point_pos(&r, &g, i, k);
                let sp = if self.is_3d {
                    cam.as_ref().and_then(|c| c.project(p[0], p[1], p[2] + 0.4)).map(|q| [q[0] as f32, q[1] as f32])
                } else {
                    Some([v.sx(p[0]), v.sy(p[1])])
                };
                let q = Place { r: r.id, i, k };
                if sp.is_some_and(|s| s[0] >= b[0] && s[0] <= b[2] && s[1] >= b[1] && s[1] <= b[3]) && !self.psel.contains(&q) {
                    self.psel.push(q);
                }
            }
        }
    }

    fn sym_points(&self, x: f64, y: f64) -> Vec<(f64, f64)> {
        match self.sym {
            SymMode::Off => vec![(x, y)],
            SymMode::X => vec![(x, y), (-x, y)],
            SymMode::Y => vec![(x, y), (x, -y)],
            SymMode::R4 => vec![(x, y), (-y, x), (-x, -y), (y, -x)],
        }
    }

    /* ---- Point-Edit toolbar actions ---- */

    pub fn run_point_op(&mut self, op: &str) {
        let mut doc = self.doc().clone();
        let mut changed = false;
        if op == "merge" && self.merge_one_end() {
            return;
        }
        match op {
            "merge" | "merge_last" => {
                if let Some(new_sel) = merge_points(&mut doc, &mut self.cache, &self.psel, op == "merge_last", self.soft_r) {
                    self.psel = new_sel;
                    changed = true;
                }
            }
            "unmerge" => {
                changed = unmerge_points(&mut doc, &mut self.cache, &self.psel);
            }
            "cut" => {
                if let Some(first) = cut_roads(&mut doc, &mut self.cache, &self.psel) {
                    self.point_edit_road = Some(first.r);
                    self.psel = vec![first];
                    changed = true;
                }
            }
            "cut_lengthwise" => {
                if let Some(first) = line_cut(&mut doc, &mut self.cache, &self.psel) {
                    self.point_edit_road = Some(first.r);
                    self.psel = vec![first];
                    changed = true;
                }
            }
            "straighten" => {
                let mids: Vec<Place> = self.psel.iter().copied().filter(|q| q.k == PointSide::Center).collect();
                if mids.len() == 2 {
                    if let Some(p) = straighten_pair(&mut doc, &mut self.cache, mids[0], mids[1]) {
                        self.psel = vec![p];
                        changed = true;
                    }
                }
            }
            "sharp" => {
                changed = toggle_sharp(&mut doc, &mut self.cache, &self.psel);
            }
            "round" => {
                let mids: Vec<Place> = self.psel.iter().copied().filter(|q| q.k == PointSide::Center).collect();
                let mut next_sel = Vec::new();
                for q in mids {
                    if let Some(ni) = round_corner(&mut doc, &mut self.cache, q.r, q.i, self.round_r) {
                        next_sel.push(Place { r: q.r, i: ni, k: PointSide::Center });
                        changed = true;
                    }
                }
                if !next_sel.is_empty() {
                    self.psel = next_sel;
                }
            }
            "soft_z" | "soften" => {
                if let Some(rid) = self.active_road_id() {
                    let sel_i: HashSet<usize> = self
                        .psel
                        .iter()
                        .filter(|q| q.r == rid && q.k == PointSide::Center)
                        .map(|q| q.i)
                        .collect();
                    let len = doc.road(rid).map(|r| build_geo(r).len).unwrap_or(0.0);
                    let cnt = soften_z(&mut doc, &mut self.cache, rid, &sel_i, 0.0, len);
                    changed = cnt > 0;
                }
            }
            "step5" | "step10" => {
                if let Some(rid) = self.active_road_id() {
                    changed = set_road_step(&mut doc, &mut self.cache, rid, op == "step5");
                }
            }
            "dz_up" | "dz_dn" => {
                if !self.psel.is_empty() {
                    let dz = if op == "dz_up" { 1.0 } else { -1.0 };
                    let grabs = grab_points(&doc, &mut self.cache, &self.psel, 0.0, 0.0, false);
                    move_grabbed_by(&mut doc, &mut self.cache, &grabs, 0.0, 0.0, dz);
                    changed = true;
                }
            }
            _ => {}
        }
        if changed {
            *self.doc_mut() = doc;
            self.commit();
        }
    }

    /* ---- Keyboard shortcuts & fly camera ---- */

    pub fn on_key_down(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        // Rebind capture inside Settings -> Keys
        if let Some(action_id) = self.rebind_action.clone() {
            if matches!(ev.key, Key::Escape) {
                self.rebind_action = None;
                return true;
            }
            if let Some(pk) = tx.physical_key() {
                if let Some(code) = rune::dom_code(pk) {
                    let combo = format_combo(code, ev.mods);
                    self.keys.rebind(&action_id, &combo);
                    self.rebind_action = None;
                    self.persist_prefs();
                    return true;
                }
            }
        }

        // Ignore single-key shortcuts while typing inside a TextEdit
        if tx.text_focused() {
            if matches!(ev.key, Key::Escape) {
                tx.blur();
                return true;
            }
            return false;
        }

        if matches!(ev.key, Key::Escape) {
            if self.modal != ActiveModal::None {
                self.modal = ActiveModal::None;
                return true;
            }
            if self.open_menu.is_some() || self.open_flyout.is_some() || self.add_popover_open {
                self.open_menu = None;
                self.open_flyout = None;
                self.add_popover_open = false;
                return true;
            }
            if self.poly.is_some() || self.ball_start.is_some() {
                self.poly = None;
                self.ball_start = None;
                self.clear_live();
                return true;
            }
            if self.point_edit_road.is_some() {
                self.toggle_point_edit();
                return true;
            }
            self.selected.clear();
            self.set_tool("sel");
            return true;
        }

        let code = tx
            .physical_key()
            .and_then(rune::dom_code)
            .unwrap_or("");
        if !code.is_empty() {
            self.fly_keys.insert(code.to_string());
        }
        let combo = format_combo(code, ev.mods);
        if self.poly.is_some() && matches!(code, "Enter" | "NumpadEnter") {
            self.poly_end(false);
            return true;
        }

        // Point-edit context first
        if self.point_edit_road.is_some() {
            if let Some(act) = self.keys.lookup(KeyCtx::Points, &combo).map(|s| s.to_string()) {
                match act.as_str() {
                    "points.done" => { self.toggle_point_edit(); return true; }
                    "points.merge" | "ptMerge" => { self.run_point_op("merge"); return true; }
                    "ptMergeLast" => { self.run_point_op("merge_last"); return true; }
                    "points.unmerge" | "ptUnmerge" => { self.run_point_op("unmerge"); return true; }
                    "points.cut" | "ptCut" => { self.run_point_op("cut"); return true; }
                    "points.line" | "ptCutLen" => { self.run_point_op("cut_lengthwise"); return true; }
                    "points.del" => { self.delete_selected(); return true; }
                    "ptStraight" => { self.run_point_op("straighten"); return true; }
                    "ptSharp" => { self.run_point_op("sharp"); return true; }
                    "ptRound" => { self.run_point_op("round"); return true; }
                    _ => {}
                }
            }
        }

        if let Some(act) = self.keys.lookup(KeyCtx::Main, &combo).map(|s| s.to_string()) {
            return self.execute_action(&act);
        }

        // Standard direct fallbacks
        match code {
            "Space" if !ev.mods.ctrl && !ev.mods.alt => {
                // Keep Space held in fly_keys for Space+Left pan without clicking focused controls
                true
            }
            "KeyX" if !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift && self.modal == ActiveModal::None => {
                self.axis_lock = if self.axis_lock == Some('X') { None } else { Some('X') };
                true
            }
            "KeyY" if !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift && self.modal == ActiveModal::None => {
                self.axis_lock = if self.axis_lock == Some('Y') { None } else { Some('Y') };
                true
            }
            "KeyZ" if !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift && self.modal == ActiveModal::None => {
                self.axis_lock = if self.axis_lock == Some('Z') { None } else { Some('Z') };
                true
            }
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown"
                if !ev.mods.ctrl && !ev.mods.alt && self.modal == ActiveModal::None =>
            {
                self.arrow_key(code, ev.mods.shift)
            }
            "Tab" => { self.toggle_point_edit(); true }
            "Delete" | "Backspace" => { self.delete_selected(); true }
            "Numpad7" => { self.pose.yaw = -PI / 2.0; self.pose.pitch = 1.56; self.pose.ortho = 1.0; true }
            "Numpad1" => { self.pose.yaw = -PI / 2.0; self.pose.pitch = 0.02; self.pose.ortho = 1.0; true }
            "Numpad3" => { self.pose.yaw = 0.0; self.pose.pitch = 0.02; self.pose.ortho = 1.0; true }
            "Numpad5" => { self.pose.ortho = if self.pose.ortho > 0.5 { 0.0 } else { 1.0 }; true }
            "KeyF" if !ev.mods.ctrl => { self.fit_view(); true }
            _ => false,
        }
    }

    pub fn on_key_up(&mut self, _ev: &KeyEvent, tx: &mut Tx) -> bool {
        if let Some(code) = tx.physical_key().and_then(rune::dom_code) {
            self.fly_keys.remove(code);
        }
        false
    }

    pub fn execute_action(&mut self, act: &str) -> bool {
        match act {
            "edit.undo" | "undo" => self.undo(),
            "edit.redo" | "redo" => self.redo(),
            "file.save" | "save" => self.trigger_save(false),
            "file.saveAs" | "saveAs" => self.trigger_save(true),
            "file.open" | "open" => self.trigger_open_dialog(),
            "file.new" | "newMap" => self.modal = ActiveModal::NewMap,
            "file.add" | "newTab" => {
                let name = self.tabs.free_name("Untitled Map");
                let d = TrackDoc::blank(name, "arena");
                self.open_new_tab(d, None, true);
            }
            "file.next" => {
                if self.tabs.step(1) {
                    self.selected.clear();
                    self.sync_map_text_fields();
                    self.mark_dirty_all();
                    self.fit_view();
                }
            }
            "file.prev" => {
                if self.tabs.step(-1) {
                    self.selected.clear();
                    self.sync_map_text_fields();
                    self.mark_dirty_all();
                    self.fit_view();
                }
            }
            "file.close" => {
                if self.tabs.has_open_tab() {
                    let idx = self.tabs.active_idx;
                    self.request_close_tab(idx);
                }
            }
            "edit.del" | "del" => self.delete_selected(),
            "edit.dup" | "dup" => self.duplicate_selected(),
            "edit.copy" => {
                let n = self.copy_to_clipboard();
                if n > 0 {
                    self.toast("info", format!("Copied {n} object(s)"));
                }
            }
            "edit.cut" => {
                self.copy_to_clipboard();
                self.delete_selected();
            }
            "edit.paste" => {
                if let Some((src, set)) = self.clipboard.clone() {
                    if !self.paste_from(&src, &set, 14.0, 14.0).is_empty() {
                        self.sync_prop_text_fields();
                        self.commit();
                    }
                }
            }
            "edit.all" => {
                let mut all = Vec::new();
                for r in &self.doc().roads {
                    if !r.is_hidden() && !r.is_locked() {
                        all.push(ObjRef::Road(r.id));
                    }
                }
                for it in &self.doc().items {
                    if !it.is_hidden() && !it.is_locked() {
                        all.push(ObjRef::Item(it.id));
                    }
                }
                self.selected = all;
                self.sync_prop_text_fields();
            }
            "edit.hide" => {
                let sel = self.selected.clone();
                for o in sel {
                    match o {
                        ObjRef::Road(id) => if let Some(r) = self.doc_mut().road_mut(id) { r.hide = Some(true); },
                        ObjRef::Item(id) => if let Some(i) = self.doc_mut().item_mut(id) { i.hide = Some(true); },
                    }
                }
                self.selected.clear();
                self.commit();
            }
            "edit.showAll" => {
                for r in &mut self.doc_mut().roads { r.hide = None; }
                for i in &mut self.doc_mut().items { i.hide = None; }
                self.commit();
            }
            "edit.lock" => {
                let sel = self.selected.clone();
                for o in sel {
                    match o {
                        ObjRef::Road(id) => if let Some(r) = self.doc_mut().road_mut(id) { r.lock = Some(true); },
                        ObjRef::Item(id) => if let Some(i) = self.doc_mut().item_mut(id) { i.lock = Some(true); },
                    }
                }
                self.selected.clear();
                self.commit();
            }
            "edit.unlockAll" => {
                for r in &mut self.doc_mut().roads { r.lock = None; }
                for i in &mut self.doc_mut().items { i.lock = None; }
                self.commit();
            }
            "edit.turn45" => {
                let sel = self.selected.clone();
                for o in sel {
                    if let ObjRef::Item(id) = o {
                        if let Some(it) = self.doc_mut().item_mut(id) {
                            it.rot = r2((it.rot + 45.0).rem_euclid(360.0));
                        }
                    }
                }
                self.commit();
            }
            "edit.group" => self.add_parent_group(),
            "edit.points" | "pointEdit" => self.toggle_point_edit(),
            "edit.space" | "gizSpace" => {
                self.gizmo_space = match self.gizmo_space {
                    GizmoSpace::World => GizmoSpace::Local,
                    GizmoSpace::Local => GizmoSpace::World,
                };
            }
            "cam.view" => {
                if self.active_cam_id.is_some() {
                    self.exit_camera_view();
                } else {
                    self.step_camera_bookmark(0);
                }
            }
            "view.3d" | "view3d" => { self.is_3d = !self.is_3d; }
            "view.quad" | "quadView" => { self.quad_view = !self.quad_view; if self.quad_view { self.is_3d = true; } }
            "view.ortho" | "ortho" => { self.pose.ortho = if self.pose.ortho > 0.5 { 0.0 } else { 1.0 }; }
            "view.fit" | "view.focus" | "fit" => self.fit_view(),
            "view.top" => { self.pose.yaw = -PI / 2.0; self.pose.pitch = 1.56; self.pose.ortho = 1.0; }
            "view.front" => { self.pose.yaw = -PI / 2.0; self.pose.pitch = 0.02; self.pose.ortho = 1.0; }
            "view.back" => { self.pose.yaw = PI / 2.0; self.pose.pitch = 0.02; self.pose.ortho = 1.0; }
            "view.right" => { self.pose.yaw = 0.0; self.pose.pitch = 0.02; self.pose.ortho = 1.0; }
            "view.left" => { self.pose.yaw = PI; self.pose.pitch = 0.02; self.pose.ortho = 1.0; }
            "view.in" => { self.pose.k = (self.pose.k * 1.18).clamp(0.15, 25.0); }
            "view.out" => { self.pose.k = (self.pose.k / 1.18).clamp(0.15, 25.0); }
            "cam.add" => { self.add_camera_from_view(); }
            "cam.prev" => { self.step_camera_bookmark(-1); }
            "cam.next" => { self.step_camera_bookmark(1); }
            "grid" => { self.show_grid = !self.show_grid; self.persist_prefs(); }
            "labels" => { self.show_labels = !self.show_labels; self.persist_prefs(); }
            "slope" => { self.show_slope = !self.show_slope; self.scene.mark_mesh_dirty(); }
            "gizmo.all" | "gizAll" => self.gizmo_mode = GizmoMode::All,
            "gizmo.move" | "gizMove" => self.gizmo_mode = GizmoMode::Move,
            "gizmo.rotate" | "gizRot" => self.gizmo_mode = GizmoMode::Rotate,
            "gizmo.scale" | "gizScale" => self.gizmo_mode = GizmoMode::Scale,
            "gizSnap" => self.gizmo_snap = !self.gizmo_snap,
            "sym" => self.sym = self.sym.next(),
            "add.menu" | "addMenu" => self.add_popover_open = !self.add_popover_open,
            "win.help" | "help" => self.modal = ActiveModal::Help,
            "win.settings" | "settings" => self.modal = ActiveModal::Settings(SettingsTab::General),
            "presets" => self.modal = ActiveModal::Presets,
            "aiPack" => self.modal = ActiveModal::AiPack,
            s if s.starts_with("slot.") => {
                let sid = &s[5..];
                if let Some(tid) = self.slot_tool.get(sid).cloned() {
                    self.set_tool(&tid);
                }
            }
            t if t.starts_with("tool.") => {
                let id = &t[5..];
                self.set_tool(id);
            }
            _ => return false,
        }
        true
    }

    /* ---- Frame poll (MCP inbox, background dialogs, fly camera, toasts) ---- */

    pub fn poll(&mut self, now_sec: f64, tx: &mut Tx) -> bool {
        let dt = (now_sec - self.last_poll_sec).clamp(0.0, 0.1);
        self.last_poll_sec = now_sec;
        self.time_sec = now_sec;
        let mut changed = false;

        // 1. Prune expired toasts and arm exact one-shot wake so idle CPU stays 0%
        let prev_toasts = self.toasts.len();
        self.toasts.retain(|t| t.expires_at > now_sec);
        if self.toasts.len() != prev_toasts {
            changed = true;
        }
        if let Some(next_due) = self.toasts.iter().map(|t| t.expires_at).reduce(f64::min) {
            tx.wake_at(next_due);
        }

        // 2. Drain background file dialog & export results
        while let Ok(res) = self.bg_rx.try_recv() {
            changed = true;
            match res {
                BgResult::OpenedTrack { path, content } => match TrackDoc::from_json_str(&content) {
                    Ok((doc, _)) => {
                        self.tabs.add_tab(doc, Some(path.clone()));
                        self.sync_map_text_fields();
                        self.mark_dirty_all();
                        self.fit_view();
                        self.toast("ok", format!("Opened {path}"));
                    }
                    Err(e) => self.toast("err", e),
                },
                BgResult::SavedTrack { path } => {
                    self.tabs.mark_saved(Some(path.clone()));
                    self.toast("ok", format!("Saved {path}"));
                    if let Some(idx) = self.pending_close_after_save.take() {
                        self.force_close_tab(idx);
                    }
                }
                BgResult::ExportedPng { path } => self.toast("ok", format!("PNG: {path}")),
                BgResult::ExportedObj { path } => self.toast("ok", format!("OBJ: {path}")),
                BgResult::ExportedAiPack { dir, count } => {
                    self.modal = ActiveModal::None;
                    self.toast("ok", format!("AI Pack ({count} files) → {dir}"));
                }
                BgResult::ImportedKeyScript { text } => {
                    let rep = self.keys.import_script("keys.txt".to_string(), &text);
                    self.persist_prefs();
                    self.toast("ok", format!("Imported {} bindings ({} errors)", rep.changed.len(), rep.bad.len()));
                }
                BgResult::ExportedKeyScript { path } => self.toast("ok", format!("Keys: {path}")),
                BgResult::PickedRefImage { item_id, path } => {
                    if let Some(it) = self.doc_mut().item_mut(item_id) {
                        it.ref_image = Some(path);
                        self.commit();
                    }
                }
                BgResult::McpUpdated { msg, ok } => {
                    self.refresh_mcp_state();
                    self.toast(if ok { "ok" } else { "err" }, msg);
                }
                BgResult::Error(e) => self.toast("err", e),
            }
        }

        // 3. Refresh MCP state when sessions connect/disconnect
        if self.mcp.take_sessions_dirty() {
            self.refresh_mcp_state();
            changed = true;
        }

        // 4. Drain & execute live MCP tool calls
        let incoming = self.mcp.drain_inbox();
        if !incoming.is_empty() {
            changed = true;
            for req in incoming {
                crate::mcp_ops::handle_mcp_request(self, req);
            }
        }

        // 5. Fly camera while RMB held + WASD/EQ
        if matches!(self.drag, Some(ViewportDrag::Orbit { .. })) && self.is_3d && dt > 0.0 {
            let speed = (160.0 / self.pose.k.max(0.25)).clamp(40.0, 500.0) * dt;
            let (r, _, f) = crate::mesh3d::cam_basis(self.pose.yaw, self.pose.pitch);
            let mut moved = false;
            if self.fly_keys.contains("KeyW") {
                self.pose.x += f[0] * speed;
                self.pose.y += f[1] * speed;
                self.pose.tz += f[2] * speed;
                moved = true;
            }
            if self.fly_keys.contains("KeyS") {
                self.pose.x -= f[0] * speed;
                self.pose.y -= f[1] * speed;
                self.pose.tz -= f[2] * speed;
                moved = true;
            }
            if self.fly_keys.contains("KeyD") {
                self.pose.x += r[0] * speed;
                self.pose.y += r[1] * speed;
                moved = true;
            }
            if self.fly_keys.contains("KeyA") {
                self.pose.x -= r[0] * speed;
                self.pose.y -= r[1] * speed;
                moved = true;
            }
            if self.fly_keys.contains("KeyE") {
                self.pose.tz += speed;
                moved = true;
            }
            if self.fly_keys.contains("KeyQ") {
                self.pose.tz -= speed;
                moved = true;
            }
            if moved {
                changed = true;
            }
        }

        // 6. Keep animating when weather VFX is active
        if self.tabs.has_open_tab() && self.doc().weather != "clear" {
            changed = true;
        }

        // Keep window title in sync without redundant allocations or Win32 calls
        let wanted_title = if self.tabs.has_open_tab() {
            let dirty_mark = if self.tabs.is_dirty() { " •" } else { "" };
            format!("ThreadCreator — {}{dirty_mark}", self.doc().name)
        } else {
            "ThreadCreator".to_string()
        };
        if wanted_title != self.last_window_title {
            self.last_window_title = wanted_title.clone();
            tx.set_title(wanted_title);
        }

        changed
    }
}

impl Render3DState for EditorState {
    fn sync_scene_for_gpu(&mut self) {
        if !self.tabs.has_open_tab() {
            return;
        }
        let doc = self.doc().clone();
        let dragging = self.drag.is_some() || self.strip.is_dragging();
        let live = self.live_road.clone();
        self.scene.ensure_built(
            &doc,
            &mut self.cache,
            live.as_ref(),
            self.show_slope,
            self.show_secrets,
            1.0,
            self.pose.k,
            dragging,
        );
    }

    fn scene_3d(&self) -> &Scene3D {
        &self.scene
    }

    fn scene_box_3d(&self) -> ([f64; 3], [f64; 3]) {
        let mut tmp_cache = self.cache.clone();
        self.scene.scene_box(self.doc(), &mut tmp_cache)
    }

    fn mood_name(&self) -> &str {
        &self.doc().mood
    }

    fn active_3d_slots(&self) -> Vec<SlotViewSpec> {
        let mut out = Vec::new();
        if !self.tabs.has_open_tab() {
            return out;
        }
        if self.is_3d {
            if self.quad_view {
                let poses = self.quad_poses();
                let keys = ["vp3d_0", "vp3d_1", "vp3d_2", "vp3d_3"];
                let slots = [SLOT_QUAD_0, SLOT_QUAD_1, SLOT_QUAD_2, SLOT_QUAD_3];
                for i in 0..4 {
                    out.push(SlotViewSpec {
                        slot: slots[i],
                        key: keys[i],
                        pose: poses[i],
                        show_grid: self.show_grid,
                        clean: false,
                        hide_cam_id: if i == 0 { self.active_cam_id } else { None },
                    });
                }
            } else {
                out.push(SlotViewSpec {
                    slot: SLOT_MAIN,
                    key: "vp3d",
                    pose: self.pose,
                    show_grid: self.show_grid,
                    clean: false,
                    hide_cam_id: self.active_cam_id,
                });
            }
        }
        // Camera Viewfinder PIP when a cam_pin is selected (and not currently piloting it)
        if self.selected.len() == 1 {
            if let ObjRef::Item(cid) = self.selected[0] {
                if self.active_cam_id != Some(cid) {
                    if let Some(cam_it) = self.doc().item(cid).cloned() {
                        if cam_it.t == "cam_pin" {
                            let mut tmp = self.cache.clone();
                            let (x, y, a) = item_pos(self.doc(), &mut tmp, &cam_it);
                            let z = self.scene.item_z(self.doc(), &mut tmp, &cam_it) + cam_it.h.unwrap_or(18.0);
                            let pitch = cam_it.pitch.unwrap_or(28.0).clamp(2.0, 88.0).to_radians();
                            let yaw = a + PI;
                            let d = cam_it.dist.unwrap_or(60.0).max(10.0);
                            let (_, _, f) = crate::mesh3d::cam_basis(yaw, pitch);
                            out.push(SlotViewSpec {
                                slot: SLOT_VIEWFINDER,
                                key: "viewfinder",
                                pose: CameraPose {
                                    x: x + f[0] * d,
                                    y: y + f[1] * d,
                                    tz: z + f[2] * d,
                                    k: (200.0 / 2.0 / crate::mesh3d::PERSP / d).clamp(0.1, 8.0),
                                    yaw,
                                    pitch,
                                    ortho: 0.0,
                                },
                                show_grid: false,
                                clean: true,
                                hide_cam_id: Some(cid),
                            });
                        }
                    }
                }
            }
        }
        out
    }

    fn is_animating_3d(&self) -> bool {
        (self.tabs.has_open_tab() && self.doc().weather != "clear")
            || !self.snapshot_queue.is_empty()
            || matches!(self.drag, Some(ViewportDrag::Orbit { .. })) && !self.fly_keys.is_empty()
    }

    fn take_snapshot_job(&mut self) -> Option<SnapshotJob> {
        self.snapshot_queue.pop_front()
    }

    fn record_viewport_rect(&mut self, slot: u32, rect: [f32; 4]) {
        if slot == SLOT_MAIN {
            self.viewport_rect = rect;
        }
    }
}

fn format_combo(code: &str, mods: Mods) -> String {
    if code.is_empty() {
        return String::new();
    }
    let mut parts = Vec::new();
    if mods.ctrl {
        parts.push("Ctrl");
    }
    if mods.alt {
        parts.push("Alt");
    }
    if mods.shift {
        parts.push("Shift");
    }
    parts.push(code);
    parts.join("+")
}

fn decode_png_to_pixels(bytes: &'static [u8]) -> Option<Pixels> {
    let cache = rune::ImageCache::new(Arc::new(|| {}));
    let img = cache.load(bytes);
    img.wait().ok()?;
    Some(img.pixels().clone())
}
