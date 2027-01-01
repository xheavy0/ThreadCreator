//! Road point operations, corners, plazas, rivers, waterfalls, mountain tunnels, lengthwise lane cuts,
//! auto-joints, fences, liquid pools & pouring, rock procedural parts, parent-child mover, and route solver.
//! Consolidates `ui/roadops.js`, `ui/roadtools.js`, `ui/roadextra.js`, `ui/joints.js`,
//! `ui/liquids.js`, `ui/rocks.js`, `ui/mover.js`, and route solving from `ui/app.js`.

use crate::catalog::{feat_def, item_def, liquid_look, LiquidLook};
use crate::road_geo::{
    arena_poly, build_geo, feat_len, has_feat, idx_along, in_ring3, inside_road, lean_at, lerp_arr,
    mod_f64, mod_i, near_road, plaza_pts, poly_area, pool_ring, pt_in_poly, r2, r4, resample_road,
    ring_dist, sample_at, smooth_polyline, ss, surf_z, wrap_a, wrap_deg, RoadGeo, RoadSample, STEP,
    SUB, WATER_LOW,
};
use crate::road_draw::turn_items_round;
use crate::track::{PlazaSpec, Road, RoadFeat, TrackDoc, TrackItem};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PointSide {
    Center,
    Left,
    Right,
}

impl PointSide {
    pub fn from_mcp(s: &str) -> Option<Self> {
        match s {
            "middle" | "c" | "center" => Some(Self::Center),
            "left" | "l" => Some(Self::Left),
            "right" | "r" => Some(Self::Right),
            _ => None,
        }
    }
    pub fn key_char(self) -> char {
        match self {
            Self::Center => 'c',
            Self::Left => 'l',
            Self::Right => 'r',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place {
    pub r: u64,
    pub i: usize,
    pub k: PointSide,
}

#[derive(Debug, Clone, Copy)]
pub struct EdgeTarget {
    pub i: usize,
    pub k: PointSide,
    pub x: f64,
    pub y: f64,
    pub z: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct GripSnapshot {
    pub feats: Vec<(usize, f64, f64)>,
    pub items: Vec<(u64, f64)>,
}

#[derive(Debug, Clone)]
pub struct GrabEntry {
    pub road_id: u64,
    pub c: Vec<f64>,
    pub edges: Vec<(EdgeTarget, f64)>,
    pub orig_pts: Vec<Vec<f64>>,
    pub grip: GripSnapshot,
    pub glued: bool,
    pub hold_c: HashSet<usize>,
    pub plz: Option<PlazaSpec>,
}

#[derive(Debug, Clone)]
pub struct JointStrip {
    pub a: u64,
    pub b: u64,
    pub rows: Vec<[[f64; 3]; 2]>,
    pub free_edge: Option<Vec<[f64; 3]>>,
    pub hid: Vec<bool>,
    pub sew: bool,
    pub side_m: Option<PointSide>,
    pub s_span: Option<[f64; 2]>,
}

#[derive(Debug, Clone)]
pub struct FencePoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub s: f64,
    pub u: f64,
}

#[derive(Debug, Clone)]
pub struct FenceRun {
    pub side: i32, // 1 left, -1 right
    pub pts: Vec<FencePoint>,
}

#[derive(Debug, Clone)]
pub struct PoolRingInfo {
    pub ring: Vec<[f64; 3]>,
    pub rays: Vec<([f64; 3], f64, f64)>,
    pub avg_z: f64,
    pub bbox: [f64; 4],
    pub area: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct PoolSpot {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub a: f64,
    pub u: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct RimStone {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub s: f64,
    pub color: &'static str,
    pub a: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct RockPart {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub z: f64,
    pub tone_idx: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjRef {
    Road(u64),
    Item(u64),
}

impl ObjRef {
    pub fn id(self) -> u64 {
        match self {
            Self::Road(id) | Self::Item(id) => id,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RouteBranch {
    pub dist: f64,
    pub road_ids: Vec<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct RouteSummary {
    pub min: Option<RouteBranch>,
    pub max: Option<RouteBranch>,
    pub count: usize,
}

/// Reference-counted geometry cache mapping `road.id -> Rc<RoadGeo>`.
/// Cloning `GeoCache` is O(N_roads) cheap pointer copies with zero vector allocations.
#[derive(Debug, Default, Clone)]
pub struct GeoCache {
    map: HashMap<u64, Rc<RoadGeo>>,
}

impl GeoCache {
    pub fn clear(&mut self) {
        self.map.clear();
    }
    pub fn invalidate(&mut self, id: u64) {
        self.map.remove(&id);
    }
    pub fn get<'a>(&'a mut self, r: &Road) -> &'a RoadGeo {
        let rc = self.map.entry(r.id).or_insert_with(|| Rc::new(build_geo(r)));
        &**rc
    }
    pub fn get_rc(&mut self, r: &Road) -> Rc<RoadGeo> {
        Rc::clone(self.map.entry(r.id).or_insert_with(|| Rc::new(build_geo(r))))
    }
    pub fn ensure_all(&mut self, doc: &TrackDoc) {
        for r in &doc.roads {
            self.map.entry(r.id).or_insert_with(|| Rc::new(build_geo(r)));
        }
    }
    pub fn get_cached(&self, id: u64) -> Option<&RoadGeo> {
        self.map.get(&id).map(|g| g.as_ref())
    }
}

pub fn clean_tail(p: &mut Vec<f64>) {
    if p.len() > 4 && p[4..].iter().all(|&v| v == 0.0) {
        p.truncate(4);
    }
}

pub fn low_of(r: &Road) -> f64 {
    r.low.unwrap_or(WATER_LOW)
}

pub fn road_sides(r: &Road) -> Vec<PointSide> {
    if r.is_ball() {
        vec![PointSide::Center]
    } else if r.is_full() {
        if poly_area(&r.pts) > 0.0 {
            vec![PointSide::Center, PointSide::Right]
        } else {
            vec![PointSide::Center, PointSide::Left]
        }
    } else {
        vec![PointSide::Center, PointSide::Left, PointSide::Right]
    }
}

pub fn edge_at_sample(_r: &Road, g: &RoadGeo, p: &RoadSample, side_sign: f64, out: f64) -> [f64; 2] {
    if side_sign == 0.0 {
        return [p.x, p.y];
    }
    let (bx, by) = if side_sign > 0.0 {
        (p.lx, p.ly)
    } else {
        (p.rx, p.ry)
    };
    if out.abs() < 1e-9 {
        return [bx, by];
    }
    let _ = g;
    let dx = bx - p.x;
    let dy = by - p.y;
    let l = dx.hypot(dy).max(1e-6);
    [bx + (dx / l) * out, by + (dy / l) * out]
}

pub fn point_pos(r: &Road, g: &RoadGeo, i: usize, k: PointSide) -> [f64; 3] {
    if r.pts.is_empty() || g.n == 0 {
        return [0.0; 3];
    }
    let idx_pt = i.min(r.pts.len() - 1);
    let j = (idx_pt * SUB).min(g.n - 1);
    let z = r.pts[idx_pt][2];
    match k {
        PointSide::Center => [g.x[j], g.y[j], z],
        PointSide::Left => {
            let [el, _] = lean_at(r, g, g.s[j], g.w[j]);
            [g.lx[j], g.ly[j], z + el]
        }
        PointSide::Right => {
            let [_, er] = lean_at(r, g, g.s[j], g.w[j]);
            [g.rx[j], g.ry[j], z + er]
        }
    }
}

pub fn is_end_place(doc: &TrackDoc, q: Place) -> bool {
    doc.road(q.r)
        .is_some_and(|r| !r.closed && (q.i == 0 || q.i + 1 == r.pts.len()))
}

pub fn end_of(r: &Road, i: usize) -> Option<usize> {
    if r.closed || r.pts.is_empty() {
        None
    } else if i == 0 {
        Some(0)
    } else if i + 1 == r.pts.len() {
        Some(1)
    } else {
        None
    }
}

pub fn last_pt(r: &Road, end: usize) -> Option<&Vec<f64>> {
    if end != 0 {
        r.pts.last()
    } else {
        r.pts.first()
    }
}

pub fn grip_road(doc: &TrackDoc, r: &Road, g: &RoadGeo) -> GripSnapshot {
    let feats = r
        .feats
        .iter()
        .enumerate()
        .map(|(idx, f)| (idx, idx_along(g, f.a), idx_along(g, f.b)))
        .collect();
    let items = doc
        .items
        .iter()
        .filter(|it| it.r == Some(r.id))
        .map(|it| (it.id, idx_along(g, it.s.unwrap_or(0.0))))
        .collect();
    GripSnapshot { feats, items }
}

pub fn regrip_road(doc: &mut TrackDoc, road_id: u64, snap: &GripSnapshot) {
    let Some(r) = doc.road_mut(road_id) else {
        return;
    };
    let g = build_geo(r);
    for &(fi, ua, ub) in &snap.feats {
        if let Some(f) = r.feats.get_mut(fi) {
            f.a = lerp_arr(&g.s, ua);
            f.b = lerp_arr(&g.s, ub);
        }
    }
    for &(item_id, u) in &snap.items {
        if let Some(it) = doc.item_mut(item_id) {
            it.s = Some(lerp_arr(&g.s, u));
        }
    }
}

/// Computes world-space position + heading angle of an item (attached to a road or free).
pub fn item_pos(doc: &TrackDoc, cache: &mut GeoCache, it: &TrackItem) -> (f64, f64, f64) {
    if let Some(rid) = it.r {
        if let Some(r) = doc.road(rid) {
            let g = cache.get(r).clone();
            let p = sample_at(r, &g, it.s.unwrap_or(0.0));
            let side = it.side.unwrap_or(0.0);
            let x = p.x - p.a.sin() * side;
            let y = p.y + p.a.cos() * side;
            return (x, y, p.a + it.rot.to_radians());
        }
    }
    (it.x, it.y, it.rot.to_radians())
}

/// Put edge control points of road `r` at the exact requested coordinates.
pub fn set_edges(r: &mut Road, list: &[EdgeTarget]) {
    if list.is_empty() || r.pts.is_empty() {
        return;
    }
    let wet = r.is_wet();
    let iters = if r.e0.is_some() || r.e1.is_some() { 6 } else { 1 };
    for _ in 0..iters {
        let g = build_geo(r);
        for q in list {
            if q.i >= r.pts.len() || q.k == PointSide::Center {
                continue;
            }
            let j = (q.i * SUB).min(g.n - 1);
            let left = q.k == PointSide::Left;
            let o = if left { 4 } else { 7 };
            let cur_x = if left { g.lx[j] } else { g.rx[j] };
            let cur_y = if left { g.ly[j] } else { g.ry[j] };
            let dx = q.x - cur_x;
            let dy = q.y - cur_y;
            let dz = match q.z {
                Some(tz) if !wet => tz - point_pos(r, &g, q.i, q.k)[2],
                _ => 0.0,
            };
            let p = &mut r.pts[q.i];
            if p.len() < 10 {
                p.resize(10, 0.0);
            }
            p[o] = r4(p[o] + dx * g.tx[j] + dy * g.ty[j]);
            p[o + 1] = r4(p[o + 1] - dx * g.ty[j] + dy * g.tx[j]);
            p[o + 2] = r4(p[o + 2] + dz);
        }
        r.own = Some(true);
        r.plz = None;
    }
}

pub fn mid_point(r: &Road, g: &RoadGeo, s: f64) -> Vec<f64> {
    let q = sample_at(r, g, s);
    let n = r.pts.len();
    let u = idx_along(g, q.s) / SUB as f64;
    let i = (u.floor() as usize).min(n.saturating_sub(1));
    let t = u - i as f64;
    let a = &r.pts[i % n];
    let b = &r.pts[if r.closed { (i + 1) % n } else { (i + 1).min(n - 1) }];
    let mut p = vec![r4(q.x), r4(q.y), r4(q.z), r4(q.w)];
    if g.own {
        for k in 4..10 {
            let av = a.get(k).copied().unwrap_or(0.0);
            let bv = b.get(k).copied().unwrap_or(0.0);
            p.push(r4(av * (1.0 - t) + bv * t));
        }
    }
    clean_tail(&mut p);
    p
}

pub fn straight_edges(r: &mut Road, places: &[(usize, PointSide)]) {
    for &(i, k) in places {
        if k == PointSide::Center || i >= r.pts.len() {
            continue;
        }
        let o = if k == PointSide::Left { 4 } else { 7 };
        let p = &mut r.pts[i];
        if p.len() > 4 {
            for n in 0..3 {
                if o + n < p.len() {
                    p[o + n] = 0.0;
                }
            }
        }
    }
    for p in &mut r.pts {
        clean_tail(p);
    }
}

/// Replace `r.pts` while preserving attached features, items, and pulled edge coordinates.
pub fn keep_places(doc: &mut TrackDoc, road_id: u64, nw: Vec<(Vec<f64>, Option<usize>)>) {
    let Some(r_idx) = doc.roads.iter().position(|r| r.id == road_id) else {
        return;
    };
    let old_geo = build_geo(&doc.roads[r_idx]);
    let old_len = old_geo.len.max(1e-6);
    let sample_pos = |s: f64| {
        let p = sample_at(&doc.roads[r_idx], &old_geo, s);
        (s, p.x, p.y)
    };
    let feats_saved: Vec<(usize, bool, (f64, f64, f64), (f64, f64, f64))> = doc.roads[r_idx]
        .feats
        .iter()
        .enumerate()
        .map(|(fi, f)| {
            let all = feat_len(&doc.roads[r_idx], &old_geo, f) > old_len - 1.0;
            (fi, all, sample_pos(f.a), sample_pos(f.b))
        })
        .collect();
    let items_saved: Vec<(u64, (f64, f64, f64))> = doc
        .items
        .iter()
        .filter(|it| it.r == Some(road_id))
        .map(|it| (it.id, sample_pos(it.s.unwrap_or(0.0))))
        .collect();
    let old_edges: Option<Vec<([f64; 3], [f64; 3])>> = if old_geo.own {
        Some(
            (0..doc.roads[r_idx].pts.len())
                .map(|i| {
                    (
                        point_pos(&doc.roads[r_idx], &old_geo, i, PointSide::Left),
                        point_pos(&doc.roads[r_idx], &old_geo, i, PointSide::Right),
                    )
                })
                .collect(),
        )
    } else {
        None
    };

    doc.roads[r_idx].pts = nw.iter().map(|(p, _)| p.clone()).collect();

    if let Some(old_e) = old_edges {
        for _ in 0..3 {
            let cur_g = build_geo(&doc.roads[r_idx]);
            let mut targets = Vec::new();
            for (new_i, (_, old_i)) in nw.iter().enumerate() {
                if let Some(oi) = old_i {
                    if *oi < old_e.len() {
                        for (k, orig) in [(PointSide::Left, old_e[*oi].0), (PointSide::Right, old_e[*oi].1)] {
                            let v = point_pos(&doc.roads[r_idx], &cur_g, new_i, k);
                            if (v[0] - orig[0]).hypot(v[1] - orig[1]) > 0.002 {
                                targets.push(EdgeTarget {
                                    i: new_i,
                                    k,
                                    x: orig[0],
                                    y: orig[1],
                                    z: Some(orig[2]),
                                });
                            }
                        }
                    }
                }
            }
            set_edges(&mut doc.roads[r_idx], &targets);
        }
    }

    let new_road_clone = doc.roads[r_idx].clone();
    let new_geo = build_geo(&new_road_clone);
    let new_len = new_geo.len.max(1e-6);
    let closed = new_road_clone.closed;
    let map_s = |(s, x, y): (f64, f64, f64)| {
        let v = (s * new_len) / old_len;
        let w = near_road(&new_road_clone, &new_geo, x, y, 1e9)
            .map(|nr| nr.s)
            .unwrap_or(v);
        let mut d = (w - v).abs();
        if closed {
            d = d.min(new_len - d);
        }
        if d > 60.0 { v } else { w }
    };

    for (fi, all, a, b) in feats_saved {
        if let Some(f) = doc.roads[r_idx].feats.get_mut(fi) {
            if all {
                f.a = 0.0;
                f.b = new_len;
            } else {
                f.a = map_s(a);
                f.b = map_s(b);
            }
        }
    }
    for (item_id, s) in items_saved {
        if let Some(it) = doc.item_mut(item_id) {
            it.s = Some(map_s(s));
        }
    }
}

/// Inserts intermediate control points wherever consecutive points stand too far apart.
pub fn refine_road(doc: &mut TrackDoc, road_id: u64) {
    let Some(r) = doc.road(road_id).cloned() else {
        return;
    };
    let g = build_geo(&r);
    let n = r.pts.len();
    if n < 2 {
        return;
    }
    let mut out: Vec<(Vec<f64>, Option<usize>)> = Vec::new();
    let mut edges: Vec<EdgeTarget> = Vec::new();
    let mut more = false;
    for i in 0..n {
        out.push((r.pts[i].clone(), Some(i)));
        if !r.closed && i + 1 == n {
            break;
        }
        let a = g.s[i * SUB];
        let b = g.s[((i + 1) * SUB).min(g.n - 1)];
        let l = b - a;
        let m = if r.step == Some(5) {
            if l > 8.0 { (l / 6.5).ceil() as usize } else { 1 }
        } else if l > 17.0 {
            (l / 13.0).ceil() as usize
        } else {
            1
        };
        for j in 1..m {
            let s = a + (l * j as f64) / m as f64;
            let u = idx_along(&g, s);
            if g.own {
                edges.push(EdgeTarget {
                    i: out.len(),
                    k: PointSide::Left,
                    x: lerp_arr(&g.lx, u),
                    y: lerp_arr(&g.ly, u),
                    z: None,
                });
                edges.push(EdgeTarget {
                    i: out.len(),
                    k: PointSide::Right,
                    x: lerp_arr(&g.rx, u),
                    y: lerp_arr(&g.ry, u),
                    z: None,
                });
            }
            out.push((mid_point(&r, &g, s), None));
            more = true;
        }
    }
    if !more {
        return;
    }
    let saved_plz = r.plz.clone();
    keep_places(doc, road_id, out);
    if let Some(rm) = doc.road_mut(road_id) {
        if !edges.is_empty() {
            set_edges(rm, &edges);
        } else if saved_plz.is_some() {
            rm.plz = saved_plz;
        }
    }
}

/// Rotates a closed road so control point `i` becomes index 0.
pub fn rotate_ring(doc: &mut TrackDoc, road_id: u64, i: usize) {
    if i == 0 {
        return;
    }
    let Some(r_idx) = doc.roads.iter().position(|r| r.id == road_id) else {
        return;
    };
    if !doc.roads[r_idx].closed || i >= doc.roads[r_idx].pts.len() {
        return;
    }
    let g = build_geo(&doc.roads[r_idx]);
    let len = g.len.max(1e-6);
    let s = g.s[(i * SUB).min(g.n - 1)];
    let all_flags: Vec<bool> = doc.roads[r_idx]
        .feats
        .iter()
        .map(|f| feat_len(&doc.roads[r_idx], &g, f) >= len - 1.0)
        .collect();
    for (idx, f) in doc.roads[r_idx].feats.iter_mut().enumerate() {
        if !all_flags[idx] {
            f.a = mod_f64(f.a - s, len);
            f.b = mod_f64(f.b - s, len);
        }
    }
    for it in &mut doc.items {
        if it.r == Some(road_id) {
            it.s = Some(mod_f64(it.s.unwrap_or(0.0) - s, len));
        }
    }
    doc.roads[r_idx].pts.rotate_left(i);
}

/// Recenter centerline control points halfway between their left and right pulled edges.
pub fn recenter_road(doc: &mut TrackDoc, road_id: u64, list: &[usize], hold: &HashSet<usize>) {
    let Some(r) = doc.road(road_id) else {
        return;
    };
    if r.is_full() {
        return;
    }
    let unique: Vec<usize> = list
        .iter()
        .copied()
        .filter(|i| !hold.contains(i) && *i < r.pts.len())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return;
    }
    let g0 = build_geo(r);
    let snap = grip_road(doc, r, &g0);
    let mut all = Vec::with_capacity(r.pts.len() * 2);
    for i in 0..r.pts.len() {
        let pl = point_pos(r, &g0, i, PointSide::Left);
        let pr = point_pos(r, &g0, i, PointSide::Right);
        all.push(EdgeTarget { i, k: PointSide::Left, x: pl[0], y: pl[1], z: Some(pl[2]) });
        all.push(EdgeTarget { i, k: PointSide::Right, x: pr[0], y: pr[1], z: Some(pr[2]) });
    }
    if let Some(rm) = doc.road_mut(road_id) {
        for &i in &unique {
            let a = all[i * 2];
            let b = all[i * 2 + 1];
            let p = &mut rm.pts[i];
            let dz = (p.get(6).copied().unwrap_or(0.0) + p.get(9).copied().unwrap_or(0.0)) * 0.5;
            p[2] = r4(p[2] + dz);
            p[0] = r4((a.x + b.x) * 0.5);
            p[1] = r4((a.y + b.y) * 0.5);
            p[3] = r4((a.x - b.x).hypot(a.y - b.y).max(1.0));
        }
        for _ in 0..3 {
            let cur_g = build_geo(rm);
            let moved: Vec<EdgeTarget> = all
                .iter()
                .copied()
                .filter(|q| {
                    let v = point_pos(rm, &cur_g, q.i, q.k);
                    let dz = q.z.unwrap_or(v[2]) - v[2];
                    ((v[0] - q.x).powi(2) + (v[1] - q.y).powi(2) + dz * dz).sqrt() > 0.005
                })
                .collect();
            if moved.is_empty() {
                break;
            }
            set_edges(rm, &moved);
        }
    }
    regrip_road(doc, road_id, &snap);
}

/// Finds groups of road points (center/left/right) lying on top of one another (welded).
pub fn find_welds(doc: &TrackDoc, cache: &mut GeoCache) -> Vec<Vec<Place>> {
    struct Entry {
        q: Place,
        x: f64,
        y: f64,
        z: f64,
        wet: bool,
        fam: Option<u64>,
        lane: Option<u64>,
        end: bool,
    }
    let mut a = Vec::new();
    for r in &doc.roads {
        if r.is_ball() {
            continue;
        }
        let g = cache.get(r).clone();
        let wet = r.is_wet();
        let sides = road_sides(r);
        for i in 0..r.pts.len() {
            let j = (i * SUB).min(g.n.saturating_sub(1));
            let end = !r.closed && (i == 0 || i + 1 == r.pts.len());
            for &k in &sides {
                let (x, y) = match k {
                    PointSide::Center => (g.x[j], g.y[j]),
                    PointSide::Left => (g.lx[j], g.ly[j]),
                    PointSide::Right => (g.rx[j], g.ry[j]),
                };
                a.push(Entry {
                    q: Place { r: r.id, i, k },
                    x,
                    y,
                    z: g.z[j],
                    wet,
                    fam: r.fam,
                    lane: r.lane,
                    end,
                });
            }
        }
    }
    a.sort_by(|p, q| p.x.total_cmp(&q.x));
    let n = a.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let find_root = |parent: &mut [usize], mut i: usize| {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    };
    let free = |p: &Entry, q: &Entry| {
        p.q.r == q.q.r
            || (p.lane.is_none() && q.lane.is_none())
            || (p.lane != q.lane && (p.fam.is_none() || p.fam != q.fam || (p.end && q.end)))
    };
    for i in 0..n {
        let mut j = i + 1;
        while j < n && a[j].x - a[i].x < 0.3 {
            let p = &a[i];
            let q = &a[j];
            if (q.y - p.y).abs() < 0.3
                && free(p, q)
                && ((q.z - p.z).abs() < 2.0
                    || (p.wet != q.wet
                        && p.q.k != PointSide::Center
                        && q.q.k != PointSide::Center))
            {
                let ri = find_root(&mut parent, i);
                let rj = find_root(&mut parent, j);
                if ri != rj {
                    parent[rj] = ri;
                }
            }
            j += 1;
        }
    }
    let mut groups: HashMap<usize, Vec<Place>> = HashMap::new();
    for i in 0..n {
        let rt = find_root(&mut parent, i);
        groups.entry(rt).or_default().push(a[i].q);
    }
    groups.into_values().filter(|g| g.len() > 1).collect()
}

pub fn hold_center_set(welds: &[Vec<Place>], road_id: u64) -> HashSet<usize> {
    welds
        .iter()
        .flatten()
        .filter(|p| p.r == road_id && p.k == PointSide::Center)
        .map(|p| p.i)
        .collect()
}

/// Family ties between lengthwise-split road halves: `(road_id, end)` -> connected `(road_id, end)` list.
pub fn family_ties(doc: &TrackDoc, welds: &[Vec<Place>]) -> HashMap<(u64, usize), Vec<(u64, usize)>> {
    let mut out: HashMap<(u64, usize), Vec<(u64, usize)>> = HashMap::new();
    if !doc.roads.iter().any(|r| r.fam.is_some()) {
        return out;
    }
    for g in welds {
        let mut ends = Vec::new();
        for q in g {
            if let Some(r) = doc.road(q.r) {
                if r.fam.is_some() {
                    if let Some(e) = end_of(r, q.i) {
                        ends.push((r, e));
                    }
                }
            }
        }
        for &(a, x) in &ends {
            for &(b, y) in &ends {
                if a.id == b.id || a.fam != b.fam || a.lane == b.lane {
                    continue;
                }
                let list = out.entry((a.id, x)).or_default();
                if !list.contains(&(b.id, y)) {
                    list.push((b.id, y));
                }
            }
        }
    }
    out
}

fn family_flow(
    doc: &TrackDoc,
    cache: &mut GeoCache,
    q: Place,
    radius: f64,
    welds: &[Vec<Place>],
) -> HashMap<u64, Vec<f64>> {
    let ties = family_ties(doc, welds);
    let Some(r0) = doc.road(q.r) else {
        return HashMap::new();
    };
    let lv = r0.lane.is_some();
    let mut seen: HashSet<(u64, bool)> = HashSet::new();
    let mut out: HashMap<u64, Vec<f64>> = HashMap::new();

    fn go(
        doc: &TrackDoc,
        cache: &mut GeoCache,
        ties: &HashMap<(u64, usize), Vec<(u64, usize)>>,
        lv: bool,
        radius: f64,
        id: u64,
        from: f64,
        up: bool,
        d0: f64,
        seen: &mut HashSet<(u64, bool)>,
        out: &mut HashMap<u64, Vec<f64>>,
    ) -> f64 {
        if d0 > radius || !seen.insert((id, up)) {
            return 1e18;
        }
        let Some(r) = doc.road(id) else {
            return 1e18;
        };
        let g = cache.get(r).clone();
        let end_dist = d0 + if up { g.len - from } else { from };
        let mut hold = 1e18_f64;
        if let Some(nexts) = ties.get(&(id, if up { 1 } else { 0 })) {
            if lv && nexts.iter().any(|&(o, _)| doc.road(o).is_some_and(|ro| ro.lane.is_none())) {
                hold = end_dist;
            } else {
                for &(o, e) in nexts {
                    let o_len = doc.road(o).map(|ro| cache.get(ro).len).unwrap_or(0.0);
                    let h = go(
                        doc,
                        cache,
                        ties,
                        lv,
                        radius,
                        o,
                        if e != 0 { o_len } else { 0.0 },
                        e == 0,
                        end_dist,
                        seen,
                        out,
                    );
                    hold = hold.min(h);
                }
            }
        }
        let entry = out.entry(id).or_insert_with(|| vec![0.0; r.pts.len()]);
        for i in 0..entry.len() {
            let s = g.s[(i * SUB).min(g.n - 1)];
            if if up { s < from - 1e-6 } else { s > from + 1e-6 } {
                continue;
            }
            let d = d0 + (s - from).abs();
            let m = radius.min(hold);
            let w = if hold - d < 0.01 {
                0.0
            } else if d < 1e-9 || radius > 1e8 {
                1.0
            } else if d >= m {
                0.0
            } else {
                0.5 + 0.5 * ((PI * d) / m).cos()
            };
            entry[i] = entry[i].max(w);
        }
        hold
    }

    let g0 = cache.get(r0).clone();
    let s0 = g0.s[(q.i * SUB).min(g0.n - 1)];
    go(doc, cache, &ties, lv, radius, q.r, s0, true, 0.0, &mut seen, &mut out);
    go(doc, cache, &ties, lv, radius, q.r, s0, false, 0.0, &mut seen, &mut out);
    out
}

/// Grab points with cosine soft falloff across welds and family seams.
pub fn grab_points(
    doc: &TrackDoc,
    cache: &mut GeoCache,
    targets: &[Place],
    soft: f64,
    esoft: f64,
    whole: bool,
) -> Vec<GrabEntry> {
    let ws = find_welds(doc, cache);
    let mut t = targets.to_vec();
    for g in &ws {
        if g.iter().any(|p| targets.contains(p)) {
            for &p in g {
                if !t.contains(&p) {
                    t.push(p);
                }
            }
        }
    }
    struct Weights {
        c: Vec<f64>,
        l: Vec<f64>,
        r: Vec<f64>,
        pin: HashSet<(PointSide, usize)>,
    }
    let mut map: HashMap<u64, Weights> = HashMap::new();
    fn ensure<'a>(map: &'a mut HashMap<u64, Weights>, doc: &TrackDoc, id: u64) -> &'a mut Weights {
        map.entry(id).or_insert_with(|| {
            let n = doc.road(id).map(|r| r.pts.len()).unwrap_or(0);
            Weights {
                c: vec![0.0; n],
                l: vec![0.0; n],
                r: vec![0.0; n],
                pin: HashSet::new(),
            }
        })
    }

    for &q in &t {
        let Some(r) = doc.road(q.r) else {
            continue;
        };
        let g = cache.get(r).clone();
        let rad = if whole {
            1e9
        } else if q.k != PointSide::Center {
            esoft
        } else if r.is_ball() {
            soft.min(g.len / 3.0)
        } else {
            soft
        };
        if q.k == PointSide::Center && r.fam.is_some() && !r.closed {
            for (id, w) in family_flow(doc, cache, q, rad, &ws) {
                let entry = ensure(&mut map, doc, id);
                for (i, &v) in w.iter().enumerate() {
                    if i < entry.c.len() {
                        entry.c[i] = entry.c[i].max(v);
                    }
                }
            }
            continue;
        }
        let entry = ensure(&mut map, doc, q.r);
        let arr = match q.k {
            PointSide::Center => &mut entry.c,
            PointSide::Left => &mut entry.l,
            PointSide::Right => &mut entry.r,
        };
        let sq = g.s[(q.i * SUB).min(g.n.saturating_sub(1))];
        for i in 0..arr.len() {
            let mut d = (g.s[(i * SUB).min(g.n.saturating_sub(1))] - sq).abs();
            if r.closed {
                d = d.min(g.len - d);
            }
            let val = if i == q.i || rad > 1e8 {
                1.0
            } else if d >= rad {
                0.0
            } else {
                0.5 + 0.5 * ((PI * d) / rad).cos()
            };
            arr[i] = arr[i].max(val);
        }
    }

    for _ in 0..2 {
        for g in &ws {
            let mut w = 0.0_f64;
            for p in g {
                if let Some(v) = map.get(&p.r) {
                    let kw = match p.k {
                        PointSide::Center => v.c.get(p.i).copied().unwrap_or(0.0),
                        PointSide::Left => v.l.get(p.i).copied().unwrap_or(0.0),
                        PointSide::Right => v.r.get(p.i).copied().unwrap_or(0.0),
                    };
                    w = w.max(kw).max(v.c.get(p.i).copied().unwrap_or(0.0));
                }
            }
            if w > 0.0 {
                for p in g {
                    let entry = ensure(&mut map, doc, p.r);
                    let arr = match p.k {
                        PointSide::Center => &mut entry.c,
                        PointSide::Left => &mut entry.l,
                        PointSide::Right => &mut entry.r,
                    };
                    if p.i < arr.len() {
                        arr[p.i] = arr[p.i].max(w);
                    }
                }
            }
        }
    }

    let mut glued = HashSet::new();
    for p in ws.iter().flatten() {
        glued.insert(p.r);
        if p.k != PointSide::Center {
            if let Some(entry) = map.get_mut(&p.r) {
                entry.pin.insert((p.k, p.i));
            }
        }
    }

    let mut entries = Vec::new();
    for (id, w) in map {
        let Some(r) = doc.road(id) else {
            continue;
        };
        let g = cache.get(r).clone();
        let mut edges = Vec::new();
        for side in [PointSide::Left, PointSide::Right] {
            let arr = if side == PointSide::Left { &w.l } else { &w.r };
            for i in 0..arr.len() {
                if arr[i] > 0.0 || w.pin.contains(&(side, i)) {
                    let pp = point_pos(r, &g, i, side);
                    edges.push((
                        EdgeTarget { i, k: side, x: pp[0], y: pp[1], z: Some(pp[2]) },
                        arr[i].max(w.c[i]),
                    ));
                }
            }
        }
        entries.push(GrabEntry {
            road_id: id,
            c: w.c,
            edges,
            orig_pts: r.pts.clone(),
            grip: grip_road(doc, r, &g),
            glued: glued.contains(&id),
            hold_c: hold_center_set(&ws, id),
            plz: r.plz.clone(),
        });
    }
    entries
}

fn put_grabbed(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    m: &GrabEntry,
    pts: Vec<Vec<f64>>,
    edges: Vec<EdgeTarget>,
    reshaped: bool,
) {
    if let Some(r) = doc.road_mut(m.road_id) {
        r.pts = pts;
        if !edges.is_empty() {
            set_edges(r, &edges);
        }
        if reshaped {
            r.plz = None;
        } else if m.plz.is_some() {
            r.plz = m.plz.clone();
        }
        if m.glued {
            r.own = Some(true);
        }
    }
    let recenter_list: Vec<usize> = m
        .edges
        .iter()
        .filter(|(q, w)| *w > m.c.get(q.i).copied().unwrap_or(0.0))
        .map(|(q, _)| q.i)
        .collect();
    recenter_road(doc, m.road_id, &recenter_list, &m.hold_c);
    regrip_road(doc, m.road_id, &m.grip);
    cache.invalidate(m.road_id);
}

pub fn move_grabbed_by(doc: &mut TrackDoc, cache: &mut GeoCache, ms: &[GrabEntry], dx: f64, dy: f64, dz: f64) {
    let reshaped = dx != 0.0 || dy != 0.0;
    for m in ms {
        let pts = m
            .orig_pts
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let mut o = q.clone();
                let w = m.c.get(i).copied().unwrap_or(0.0);
                if w != 0.0 {
                    o[0] = r4(o[0] + dx * w);
                    o[1] = r4(o[1] + dy * w);
                    o[2] = r4(o[2] + dz * w);
                }
                o
            })
            .collect();
        let edges = m
            .edges
            .iter()
            .map(|(q, w)| EdgeTarget {
                i: q.i,
                k: q.k,
                x: q.x + dx * w,
                y: q.y + dy * w,
                z: q.z.map(|z| z + dz * w),
            })
            .collect();
        put_grabbed(doc, cache, m, pts, edges, reshaped);
    }
}

pub fn warp_grabbed<F: Fn(f64, f64) -> [f64; 2]>(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    ms: &[GrabEntry],
    f: F,
    dz: f64,
) {
    let apply = |x: f64, y: f64, w: f64| {
        let q = f(x, y);
        [r4(x + (q[0] - x) * w), r4(y + (q[1] - y) * w)]
    };
    for m in ms {
        let pts = m
            .orig_pts
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let mut o = q.clone();
                let w = m.c.get(i).copied().unwrap_or(0.0);
                if w != 0.0 {
                    let v = apply(q[0], q[1], w);
                    o[0] = v[0];
                    o[1] = v[1];
                    if dz != 0.0 {
                        o[2] = r4(o[2] + dz * w);
                    }
                }
                o
            })
            .collect();
        let edges = m
            .edges
            .iter()
            .map(|(q, w)| {
                let v = apply(q.x, q.y, *w);
                EdgeTarget {
                    i: q.i,
                    k: q.k,
                    x: v[0],
                    y: v[1],
                    z: q.z.map(|z| z + dz * w),
                }
            })
            .collect();
        put_grabbed(doc, cache, m, pts, edges, true);
    }
}

pub fn lift_grabbed_to(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    ms: &[GrabEntry],
    targets: &[([f64; 3], f64)],
) {
    if targets.is_empty() {
        return;
    }
    let dl = |x: f64, y: f64| -> f64 {
        let mut best = targets[0];
        let mut bd = (best.0[0] - x).hypot(best.0[1] - y);
        for &t in &targets[1..] {
            let d = (t.0[0] - x).hypot(t.0[1] - y);
            if d < bd {
                bd = d;
                best = t;
            }
        }
        best.1 - best.0[2]
    };
    for m in ms {
        let pts = m
            .orig_pts
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let mut o = q.clone();
                let w = m.c.get(i).copied().unwrap_or(0.0);
                if w != 0.0 {
                    o[2] = r4(o[2] + dl(o[0], o[1]) * w);
                }
                o
            })
            .collect();
        let edges = m
            .edges
            .iter()
            .map(|(q, w)| EdgeTarget {
                i: q.i,
                k: q.k,
                x: q.x,
                y: q.y,
                z: q.z.map(|z| z + dl(q.x, q.y) * w),
            })
            .collect();
        put_grabbed(doc, cache, m, pts, edges, false);
        if let Some(r) = doc.road_mut(m.road_id) {
            if r.is_wet() {
                r.hz = Some(true);
            }
        }
    }
}

/// Drops center control points from a road while preserving features and pulled edges.
pub fn drop_points(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, del: &HashSet<usize>) -> bool {
    let Some(r) = doc.road(road_id) else {
        return false;
    };
    let min_pts = if r.closed { 4 } else { 2 };
    if r.pts.len() < del.len() + min_pts {
        return false;
    }
    let nw: Vec<(Vec<f64>, Option<usize>)> = r
        .pts
        .iter()
        .enumerate()
        .filter(|(i, _)| !del.contains(i))
        .map(|(i, p)| (p.clone(), Some(i)))
        .collect();
    keep_places(doc, road_id, nw);
    if let Some(rm) = doc.road_mut(road_id) {
        rm.own = Some(true);
        rm.plz = None;
    }
    cache.invalidate(road_id);
    true
}

/// Toggles sharp corners on selected center control points.
pub fn toggle_sharp(doc: &mut TrackDoc, cache: &mut GeoCache, psel: &[Place]) -> bool {
    let centers: Vec<Place> = psel.iter().copied().filter(|q| q.k == PointSide::Center).collect();
    if centers.is_empty() {
        return false;
    }
    let all_sharp = centers.iter().all(|q| {
        doc.road(q.r)
            .and_then(|r| r.pts.get(q.i))
            .is_some_and(|p| p.get(10).copied().unwrap_or(0.0) != 0.0)
    });
    let turn_on = !all_sharp;
    for q in &centers {
        if let Some(r) = doc.road_mut(q.r) {
            if let Some(p) = r.pts.get_mut(q.i) {
                if turn_on {
                    if p.len() < 11 {
                        p.resize(11, 0.0);
                    }
                    p[10] = 1.0;
                } else {
                    if p.len() > 10 {
                        p.truncate(10);
                    }
                    clean_tail(p);
                }
                r.own = Some(true);
                r.plz = None;
            }
        }
        cache.invalidate(q.r);
    }
    true
}

/// Smoothly rounds the corner at point index `i` of road `road_id` with radius `rad`.
pub fn round_corner(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, mut idx_pt: usize, rad: f64) -> Option<usize> {
    let r_snapshot = doc.road(road_id)?.clone();
    if r_snapshot.pts.len() < 3 {
        return None;
    }
    if !r_snapshot.closed && (idx_pt == 0 || idx_pt + 1 == r_snapshot.pts.len()) {
        return None;
    }
    let p0 = r_snapshot.pts[idx_pt].clone();
    if r_snapshot.closed {
        let shift = mod_i(idx_pt as isize - (r_snapshot.pts.len() / 2) as isize, r_snapshot.pts.len());
        rotate_ring(doc, road_id, shift);
        cache.invalidate(road_id);
        let r_now = doc.road(road_id)?;
        idx_pt = r_now.pts.iter().position(|q| q[0] == p0[0] && q[1] == p0[1])?;
    }
    let r = doc.road(road_id)?.clone();
    let g = cache.get(&r).clone();
    let len = g.len;
    let s = g.s[(idx_pt * SUB).min(g.n - 1)];
    let lim = s.min(len - s) * 0.96;
    if lim < 1.0 {
        return None;
    }
    let mut d = lim.min((rad * 0.5).max(2.0));
    for _ in 0..40 {
        let a_s = sample_at(&r, &g, (s - d).max(0.0));
        let b_s = sample_at(&r, &g, (s + d).min(len));
        let t = wrap_a(b_s.a - a_s.a).abs();
        d = (d * 0.5 + 0.5 * rad * (t.min(2.9) * 0.5).tan()).clamp(0.5, lim);
    }
    let a = sample_at(&r, &g, (s - d).max(0.0));
    let b = sample_at(&r, &g, (s + d).min(len));
    let t = wrap_a(b.a - a.a);
    if t.abs() < 0.04 {
        return None;
    }
    let sa = a.a.sin();
    let ca = a.a.cos();
    let sb = b.a.sin();
    let cb = b.a.cos();
    let den = ca * sb - sa * cb;
    let (mut u, mut v) = (d, d);
    if den.abs() > 0.02 {
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let pp = (dx * sb - dy * cb) / den;
        let qq = (dy * ca - dx * sa) / den;
        if pp > 0.0 && qq > 0.0 {
            u = pp;
            v = qq;
        }
    }
    let m = t.abs().clamp(0.05, 2.9);
    let f = ((4.0 / 3.0) * (m / 4.0).tan()) / (m / 2.0).tan();
    let p1 = [a.x + ca * u * f, a.y + sa * u * f];
    let p2 = [b.x - cb * v * f, b.y - sb * v * f];
    let mut segs = ((m / 0.2).max((2.0 * d) / STEP)).ceil().max(4.0) as usize;
    if segs % 2 == 1 {
        segs += 1;
    }
    let bez = |q: f64, e: f64, h: f64, k: f64, o: f64| {
        let w = 1.0 - q;
        w * w * w * e + 3.0 * w * w * q * h + 3.0 * w * q * q * k + q * q * q * o
    };
    let arc: Vec<Vec<f64>> = (0..=segs)
        .map(|j| {
            let q = j as f64 / segs as f64;
            let zs = sample_at(&r, &g, (s - d + 2.0 * d * q).clamp(0.0, len));
            vec![
                r4(bez(q, a.x, p1[0], p2[0], b.x)),
                r4(bez(q, a.y, p1[1], p2[1], b.y)),
                r4(zs.z),
                r4(zs.w),
            ]
        })
        .collect();
    let mid_pt = arc[segs / 2].clone();
    let metres: Vec<f64> = (0..r.pts.len()).map(|j| g.s[(j * SUB).min(g.n - 1)]).collect();
    let mut pre: Vec<usize> = (0..r.pts.len()).filter(|&j| metres[j] < s - d - 1.5).collect();
    let mut post: Vec<usize> = (0..r.pts.len()).filter(|&j| metres[j] > s + d + 1.5).collect();
    if !r.closed {
        if pre.is_empty() {
            pre.push(0);
        }
        if post.is_empty() {
            post.push(r.pts.len() - 1);
        }
    }
    let mut nw: Vec<(Vec<f64>, Option<usize>)> = Vec::new();
    for j in pre {
        nw.push((r.pts[j].clone(), Some(j)));
    }
    for p in arc {
        nw.push((p, None));
    }
    for j in post {
        nw.push((r.pts[j].clone(), Some(j)));
    }
    keep_places(doc, road_id, nw);
    if let Some(rm) = doc.road_mut(road_id) {
        rm.plz = None;
        rm.ring = None;
        rm.own = Some(true);
    }
    refine_road(doc, road_id);
    cache.invalidate(road_id);
    doc.road(road_id)?
        .pts
        .iter()
        .position(|q| (q[0] - mid_pt[0]).abs() < 1e-3 && (q[1] - mid_pt[1]).abs() < 1e-3)
}

/// Sets road spacing step to 5m (densified) or 10m (simplified where lossless).
pub fn set_road_step(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, five: bool) -> bool {
    let Some(r) = doc.road(road_id).cloned() else {
        return false;
    };
    if (r.step == Some(5)) == five {
        return false;
    }
    if five {
        if let Some(rm) = doc.road_mut(road_id) {
            rm.step = Some(5);
        }
        refine_road(doc, road_id);
        cache.invalidate(road_id);
        return true;
    }
    let ws = find_welds(doc, cache);
    let weld_idx: HashSet<usize> = ws.iter().flatten().filter(|q| q.r == road_id).map(|q| q.i).collect();
    let g = cache.get(&r).clone();
    let metres: Vec<f64> = (0..r.pts.len()).map(|i| g.s[(i * SUB).min(g.n - 1)]).collect();
    let mut keep: Vec<usize> = (0..r.pts.len()).collect();
    let mut k = 1usize;
    let stay = |i: usize| {
        weld_idx.contains(&i)
            || r.pts[i].get(10).copied().unwrap_or(0.0) != 0.0
            || r.feats.iter().any(|f| {
                feat_def(&f.t).is_some_and(|d| d.step != 0 || d.bell != 0)
                    && ((f.a - metres[i]).abs() < 0.3 || (f.b - metres[i]).abs() < 0.3)
            })
    };
    while k < keep.len().saturating_sub(if r.closed { 0 } else { 1 }) {
        let me = keep[k];
        let q = &r.pts[me];
        let a = &r.pts[keep[k - 1]];
        let b = &r.pts[keep[(k + 1) % keep.len()]];
        let at_idx = k;
        k += 1;
        if stay(me)
            || keep.len() < if r.closed { 8 } else { 4 }
            || (a[0] - q[0]).hypot(a[1] - q[1]) + (b[0] - q[0]).hypot(b[1] - q[1]) > 16.0
        {
            continue;
        }
        let sub_pts: Vec<Vec<f64>> = keep
            .iter()
            .copied()
            .filter(|&j| j != me)
            .map(|j| r.pts[j].clone())
            .collect();
        let mut test_road = r.clone();
        test_road.pts = sub_pts;
        test_road.feats.clear();
        let tg = build_geo(&test_road);
        let nr = near_road(&test_road, &tg, q[0], q[1], 10.0);
        if let Some(hit) = nr {
            let sp = sample_at(&test_road, &tg, hit.s);
            if hit.d < 0.12 && (sp.z - q[2]).abs() < 0.06 && (sp.w - q[3]).abs() < 0.12 {
                keep.remove(at_idx);
                k = at_idx;
            }
        }
    }
    if let Some(rm) = doc.road_mut(road_id) {
        rm.step = None;
    }
    if keep.len() < r.pts.len() {
        let nw = keep.into_iter().map(|i| (r.pts[i].clone(), Some(i))).collect();
        keep_places(doc, road_id, nw);
    }
    cache.invalidate(road_id);
    true
}

/// Gaussian smoothing of road elevation Z over selected points or `[s0, s1]`.
pub fn soften_z(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    road_id: u64,
    selected_indices: &HashSet<usize>,
    s0: f64,
    s1: f64,
) -> usize {
    let Some(r) = doc.road(road_id).cloned() else {
        return 0;
    };
    let ws = find_welds(doc, cache);
    let weld_idx: HashSet<usize> = ws.iter().flatten().filter(|q| q.r == road_id).map(|q| q.i).collect();
    let g = cache.get(&r).clone();
    let len = g.len.max(1e-6);
    let n = r.pts.len();
    let metres: Vec<f64> = (0..n).map(|i| g.s[(i * SUB).min(g.n - 1)]).collect();
    let steps: Vec<&RoadFeat> = r
        .feats
        .iter()
        .filter(|f| matches!(f.t.as_str(), "gap" | "drop" | "wfall"))
        .collect();

    let mut changed = 0usize;
    let mut out_z = Vec::with_capacity(n);
    for i in 0..n {
        let z = r.pts[i][2];
        let in_scope = if selected_indices.len() > 1 {
            selected_indices.contains(&i)
        } else {
            metres[i] >= s0 - 0.01 && metres[i] <= s1 + 0.01
        };
        if !in_scope
            || weld_idx.contains(&i)
            || (!r.closed && (i == 0 || i + 1 == n))
            || steps.iter().any(|f| {
                has_feat(&r, &g, f, metres[i])
                    || (f.a - metres[i]).abs() < 1.0
                    || (f.b - metres[i]).abs() < 1.0
            })
        {
            out_z.push(z);
            continue;
        }
        let mut num = 0.0;
        let mut den = 0.0;
        for j in 0..n {
            let mut d = (metres[j] - metres[i]).abs();
            if r.closed {
                d = d.min(len - d);
            }
            if d > 30.0 {
                continue;
            }
            let seg = mod_f64(metres[(j + 1) % n] - metres[j], len).min(20.0);
            let seg = if seg < 0.01 { 10.0 } else { seg };
            let v = (-d * d / 200.0).exp() * seg;
            num += v * r.pts[j][2];
            den += v;
        }
        let q = if den > 1e-9 { r4(num / den) } else { z };
        if (q - z).abs() > 0.004 {
            changed += 1;
        }
        out_z.push(q);
    }
    if changed > 0 {
        let pinned_edges: Vec<EdgeTarget> = ws
            .iter()
            .flatten()
            .filter(|p| p.r == road_id && p.k != PointSide::Center)
            .map(|p| {
                let pp = point_pos(&r, &g, p.i, p.k);
                EdgeTarget { i: p.i, k: p.k, x: pp[0], y: pp[1], z: Some(pp[2]) }
            })
            .collect();
        if let Some(rm) = doc.road_mut(road_id) {
            for (i, z) in out_z.into_iter().enumerate() {
                rm.pts[i][2] = z;
            }
            if rm.is_wet() {
                rm.hz = Some(true);
            }
            set_edges(rm, &pinned_edges);
        }
        cache.invalidate(road_id);
    }
    changed
}

/// Straighten the road segment between two center control points on the same road.
pub fn straighten_pair(doc: &mut TrackDoc, cache: &mut GeoCache, a: Place, b: Place) -> Option<Place> {
    if a.r != b.r || a.i == b.i {
        return None;
    }
    let r = doc.road(a.r)?.clone();
    let n = r.pts.len();
    let mut i = a.i.min(b.i);
    let mut m = a.i.abs_diff(b.i);
    if r.closed && m * 2 > n {
        i = a.i.max(b.i);
        m = n - m;
    }
    if m < 2 {
        return None;
    }
    let between: Vec<usize> = (1..m).map(|k| (i + k) % n).collect();
    let j = (i + m) % n;
    let ws = find_welds(doc, cache);
    if ws
        .iter()
        .flatten()
        .any(|q| q.r == r.id && q.k == PointSide::Center && between.contains(&q.i))
    {
        return None;
    }
    let g = cache.get(&r).clone();
    let p = point_pos(&r, &g, i, PointSide::Center);
    let q = point_pos(&r, &g, j, PointSide::Center);
    let wide = |x: usize| {
        let u = point_pos(&r, &g, x, PointSide::Left);
        let v = point_pos(&r, &g, x, PointSide::Right);
        (u[0] - v[0]).hypot(u[1] - v[1])
    };
    let w0 = wide(i);
    let w1 = wide(j);
    let far = |x: usize| {
        if r.closed {
            mod_f64(g.s[(x * SUB).min(g.n - 1)] - g.s[(i * SUB).min(g.n - 1)], g.len)
        } else {
            g.s[(x * SUB).min(g.n - 1)] - g.s[(i * SUB).min(g.n - 1)]
        }
    };
    let total = far(j).max(0.01);
    let snap = grip_road(doc, &r, &g);
    let pinned_edges: Vec<EdgeTarget> = ws
        .iter()
        .flatten()
        .filter(|e| e.r == r.id && e.k != PointSide::Center)
        .map(|e| {
            let pp = point_pos(&r, &g, e.i, e.k);
            EdgeTarget { i: e.i, k: e.k, x: pp[0], y: pp[1], z: Some(pp[2]) }
        })
        .collect();
    if let Some(rm) = doc.road_mut(r.id) {
        for &x in &between {
            let t = far(x) / total;
            let z = rm.pts[x][2];
            rm.pts[x] = vec![
                r4(p[0] + (q[0] - p[0]) * t),
                r4(p[1] + (q[1] - p[1]) * t),
                z,
                r4(w0 + (w1 - w0) * t),
            ];
        }
        rm.plz = None;
        rm.ring = None;
        rm.own = Some(true);
        set_edges(rm, &pinned_edges);
    }
    regrip_road(doc, r.id, &snap);
    refine_road(doc, r.id);
    cache.invalidate(r.id);
    let rm = doc.road(r.id)?;
    let best = rm
        .pts
        .iter()
        .enumerate()
        .min_by(|(_, u), (_, v)| {
            (u[0] - q[0])
                .hypot(u[1] - q[1])
                .total_cmp(&(v[0] - q[0]).hypot(v[1] - q[1]))
        })
        .map(|(idx, _)| idx)
        .unwrap_or(0);
    Some(Place { r: r.id, i: best, k: PointSide::Center })
}

/// Pulls the end of a cut road half a meter back so there is a visible clean seam.
fn pull_end_back(r: &mut Road, end: usize) {
    let n = r.pts.len();
    if n < 2 {
        return;
    }
    let idx = if end != 0 { n - 1 } else { 0 };
    let other = if end != 0 { n - 2 } else { 1 };
    let o = r.pts[other].clone();
    let p = &mut r.pts[idx];
    let l = (o[0] - p[0]).hypot(o[1] - p[1]).max(0.01);
    let d = (0.5_f64.min(l * 0.4)) / l;
    for k in 0..4 {
        p[k] = r4(p[k] + (o[k] - p[k]) * d);
    }
    if p.len() > 10 {
        p[10] = 0.0;
    }
}

/// Opens a closed loop into an open road beginning and ending at point `i`.
pub fn open_ring_at(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, i: usize, apart: bool) {
    rotate_ring(doc, road_id, i);
    let Some(r_idx) = doc.roads.iter().position(|r| r.id == road_id) else {
        return;
    };
    let g0 = build_geo(&doc.roads[r_idx]);
    let snap = grip_road(doc, &doc.roads[r_idx], &g0);
    let len0 = g0.len;
    let whole: Vec<bool> = doc.roads[r_idx]
        .feats
        .iter()
        .map(|f| feat_len(&doc.roads[r_idx], &g0, f) >= len0 - 1.0)
        .collect();
    let end_u = (doc.roads[r_idx].pts.len() * SUB) as f64;
    let first = doc.roads[r_idx].pts[0].clone();
    doc.roads[r_idx].pts.push(first);
    doc.roads[r_idx].closed = false;
    doc.roads[r_idx].fill = None;
    doc.roads[r_idx].e0 = None;
    doc.roads[r_idx].e1 = None;
    doc.roads[r_idx].ring = None;
    doc.roads[r_idx].plz = None;
    doc.roads[r_idx].own = Some(true);
    if apart {
        pull_end_back(&mut doc.roads[r_idx], 0);
        pull_end_back(&mut doc.roads[r_idx], 1);
    }
    let g = build_geo(&doc.roads[r_idx]);
    let old_feats = doc.roads[r_idx].feats.clone();
    let mut next_feats = Vec::new();
    for (n, &(fi, mut ux, mut uy)) in snap.feats.iter().enumerate() {
        let f = &old_feats[fi];
        if whole[n] {
            ux = 0.0;
            uy = end_u;
        } else if uy < 1e-6 {
            uy = end_u;
        }
        if uy > ux {
            let mut nf = f.clone();
            nf.a = lerp_arr(&g.s, ux);
            nf.b = lerp_arr(&g.s, uy);
            next_feats.push(nf);
        } else if !feat_def(&f.t).is_some_and(|d| d.bell != 0) {
            let mut p = f.clone();
            p.a = lerp_arr(&g.s, ux);
            p.b = g.len;
            let mut q = f.clone();
            q.id = doc.nid();
            q.a = 0.0;
            q.b = lerp_arr(&g.s, uy);
            if feat_def(&f.t).is_some_and(|d| d.step != 0) {
                let t = ss((p.b - p.a) / ((p.b - p.a) + q.b).max(1e-6));
                p.h = r4(f.h * t);
                q.h = r4(f.h - p.h);
            }
            if p.b - p.a > 4.0 {
                next_feats.push(p);
            }
            if q.b > 4.0 {
                next_feats.push(q);
            }
        }
    }
    doc.roads[r_idx].feats = next_feats;
    for &(item_id, u) in &snap.items {
        if let Some(it) = doc.item_mut(item_id) {
            it.s = Some(lerp_arr(&g.s, u));
        }
    }
    cache.invalidate(road_id);
}

/// Cuts an open road into two roads at center point `i`, returning the new second road's ID.
pub fn cut_open_road(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, i: usize) -> Option<u64> {
    let r_idx = doc.roads.iter().position(|r| r.id == road_id)?;
    let orig = doc.roads[r_idx].clone();
    if orig.closed || i == 0 || i + 1 >= orig.pts.len() {
        return None;
    }
    let g0 = build_geo(&orig);
    let snap = grip_road(doc, &orig, &g0);
    let s_at = g0.s[(i * SUB).min(g0.n - 1)];

    let mut a = orig.clone();
    a.pts = orig.pts[..=i].to_vec();
    a.feats.clear();
    a.own = Some(true);
    a.e1 = None;
    a.plz = None;

    let mut b = orig.clone();
    b.id = doc.nid();
    b.name = format!("{} (2)", orig.name);
    b.pts = orig.pts[i..].to_vec();
    b.feats.clear();
    b.own = Some(true);
    b.e0 = None;
    b.plz = None;

    pull_end_back(&mut a, 1);
    pull_end_back(&mut b, 0);
    let ga = build_geo(&a);
    let gb = build_geo(&b);
    let m = (i * SUB) as f64;

    for &(fi, x, y) in &snap.feats {
        let f = &orig.feats[fi];
        if y <= m {
            let mut nf = f.clone();
            nf.a = lerp_arr(&ga.s, x);
            nf.b = lerp_arr(&ga.s, y);
            a.feats.push(nf);
        } else if x >= m {
            let mut nf = f.clone();
            nf.a = lerp_arr(&gb.s, x - m);
            nf.b = lerp_arr(&gb.s, y - m);
            b.feats.push(nf);
        } else if !feat_def(&f.t).is_some_and(|d| d.bell != 0) {
            let mut p = f.clone();
            p.a = lerp_arr(&ga.s, x);
            p.b = ga.len;
            let mut q = f.clone();
            q.a = 0.0;
            q.b = lerp_arr(&gb.s, y - m);
            if feat_def(&f.t).is_some_and(|d| d.step != 0) {
                let t = ss((s_at - f.a) / (f.b - f.a).max(1e-6));
                p.h = r4(f.h * t);
                q.h = r4(f.h - p.h);
            }
            let two = p.b - p.a > 4.0;
            if q.b - q.a > 4.0 {
                if two {
                    q.id = doc.nid();
                }
                b.feats.push(q);
            }
            if two {
                a.feats.push(p);
            }
        }
    }
    let b_id = b.id;
    for &(item_id, u) in &snap.items {
        if let Some(it) = doc.item_mut(item_id) {
            if u <= m {
                it.s = Some(lerp_arr(&ga.s, u));
            } else {
                it.r = Some(b_id);
                it.s = Some(lerp_arr(&gb.s, u - m));
            }
        }
    }
    doc.roads[r_idx] = a;
    doc.roads.insert(r_idx + 1, b);
    cache.invalidate(road_id);
    cache.invalidate(b_id);
    Some(b_id)
}

/// Cuts roads at all selected center control points (opens loops or splits open roads).
pub fn cut_roads(doc: &mut TrackDoc, cache: &mut GeoCache, psel: &[Place]) -> Option<Place> {
    let mut by_road: HashMap<u64, Vec<usize>> = HashMap::new();
    for q in psel.iter().filter(|q| q.k == PointSide::Center) {
        by_road.entry(q.r).or_default().push(q.i);
    }
    let mut first: Option<Place> = None;
    for (road_id, mut indices) in by_road {
        let Some(r) = doc.road(road_id).cloned() else {
            continue;
        };
        if r.is_ball() || r.is_full() {
            continue;
        }
        let g = cache.get(&r).clone();
        indices.sort_unstable();
        indices.dedup();
        if !r.closed {
            indices.retain(|&i| i > 0 && i + 1 < r.pts.len());
        }
        indices.retain(|&i| {
            let s = g.s[(i * SUB).min(g.n - 1)];
            !r.feats
                .iter()
                .any(|f| matches!(f.t.as_str(), "gap" | "drop" | "wfall") && has_feat(&r, &g, f, s))
        });
        if indices.is_empty() {
            continue;
        }
        if r.closed {
            let o = indices[0];
            open_ring_at(doc, cache, road_id, o, true);
            indices = indices[1..].iter().map(|&i| i.saturating_sub(o)).collect();
            if first.is_none() {
                first = Some(Place { r: road_id, i: 0, k: PointSide::Center });
            }
        }
        for i in indices.into_iter().rev() {
            if cut_open_road(doc, cache, road_id, i).is_some() {
                if first.is_none() || first.unwrap().r == road_id {
                    first = Some(Place { r: road_id, i, k: PointSide::Center });
                }
            }
        }
    }
    first
}

/// Joins two road ends (or closes one road onto itself).
pub fn join_roads(doc: &mut TrackDoc, cache: &mut GeoCache, a_id: u64, a_end: usize, b_id: u64, b_end: usize) -> Option<u64> {
    if a_id == b_id {
        let r = doc.road_mut(a_id)?;
        if r.closed || r.pts.len() < 4 {
            return None;
        }
        if r.pts.len() > 3 {
            let f = &r.pts[0];
            let l = r.pts.last().unwrap();
            if (f[0] - l[0]).hypot(f[1] - l[1]) < 4.0 {
                r.pts.pop();
            }
        }
        r.closed = true;
        r.e0 = None;
        r.e1 = None;
        cache.invalidate(a_id);
        return Some(a_id);
    }
    let idx_a = doc.roads.iter().position(|r| r.id == a_id)?;
    let idx_b = doc.roads.iter().position(|r| r.id == b_id)?;
    let mut ra = doc.roads[idx_a].clone();
    let mut rb = doc.roads[idx_b].clone();
    if ra.closed || rb.closed {
        return None;
    }
    let ga0 = build_geo(&ra);
    if a_end == 0 {
        reverse_road_inner(&mut ra, &ga0);
        turn_items_round(doc, a_id, ga0.len);
    }
    let gb0 = build_geo(&rb);
    if b_end == 1 {
        reverse_road_inner(&mut rb, &gb0);
        turn_items_round(doc, b_id, gb0.len);
    }
    let skip_first = ra
        .pts
        .last()
        .zip(rb.pts.first())
        .is_some_and(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]) < 2.0);
    let seam = if skip_first { ra.pts.len() - 1 } else { ra.pts.len() };
    if skip_first {
        ra.pts.extend(rb.pts.into_iter().skip(1));
    } else {
        ra.pts.extend(rb.pts);
    }
    ra.e1 = rb.e1;
    // Where the second road begins now: a gap between both counts too.
    let joined = build_geo(&ra);
    let offset = joined.s[(seam * SUB).min(joined.n - 1)];
    for mut f in rb.feats {
        f.a += offset;
        f.b += offset;
        ra.feats.push(f);
    }
    if ra.fam.is_none() && rb.fam.is_some() {
        ra.fam = rb.fam;
    }
    if ra.lane.is_none() && rb.lane.is_some() {
        ra.lane = rb.lane;
    }
    for it in &mut doc.items {
        if it.r == Some(b_id) {
            it.r = Some(a_id);
            it.s = Some(it.s.unwrap_or(0.0) + offset);
        }
    }
    doc.roads[idx_a] = ra;
    doc.roads.retain(|r| r.id != b_id);
    cache.invalidate(a_id);
    cache.invalidate(b_id);
    Some(a_id)
}

/// The race goes the other way round on this road; what stands on it stays where it is.
pub fn reverse_road(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64) -> bool {
    let Some(r) = doc.road_mut(road_id).filter(|r| !r.is_wet()) else {
        return false;
    };
    let g = build_geo(r);
    reverse_road_inner(r, &g);
    if r.closed {
        // The first point stays the first one, so that metres only change their direction.
        r.pts.rotate_right(1);
    }
    turn_items_round(doc, road_id, g.len);
    crate::road_hold::flip_signs(doc, road_id);
    cache.invalidate(road_id);
    true
}

fn reverse_road_inner(r: &mut Road, g: &RoadGeo) {
    let len = g.len;
    r.pts.reverse();
    for p in &mut r.pts {
        if p.len() >= 10 {
            let (lx, ly, lz) = (p[4], p[5], p[6]);
            let (rx, ry, rz) = (p[7], p[8], p[9]);
            p[4] = -rx;
            p[5] = -ry;
            p[6] = rz;
            p[7] = -lx;
            p[8] = -ly;
            p[9] = lz;
        }
    }
    for f in &mut r.feats {
        let a = (len - f.b).max(0.0);
        let b = (len - f.a).max(0.0);
        f.a = a;
        f.b = b;
        if f.t == "tl" {
            f.t = "tr".into();
        } else if f.t == "tr" {
            f.t = "tl".into();
        }
        if let Some(sd) = f.sd.as_deref() {
            f.sd = Some(match sd {
                "left" => "right".into(),
                "right" => "left".into(),
                other => other.into(),
            });
        }
    }
    std::mem::swap(&mut r.e0, &mut r.e1);
}

/// Merges selected control points (center or edge) together, optionally snapping to the last picked point.
pub fn merge_points(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    psel: &[Place],
    to_last: bool,
    soft: f64,
) -> Option<Vec<Place>> {
    if psel.len() < 2 {
        return None;
    }
    if psel.iter().any(|q| doc.road(q.r).is_some_and(|r| r.is_ball())) {
        return None;
    }
    let last_q = *psel.last().unwrap();
    let ws = find_welds(doc, cache);
    let mut all = psel.to_vec();
    for g in &ws {
        if g.iter().any(|p| psel.contains(p)) {
            for &p in g {
                if !all.contains(&p) {
                    all.push(p);
                }
            }
        }
    }
    let pos_of = |doc: &TrackDoc, cache: &mut GeoCache, q: Place| -> [f64; 3] {
        doc.road(q.r)
            .map(|r| {
                let g = cache.get(r).clone();
                point_pos(r, &g, q.i, q.k)
            })
            .unwrap_or([0.0; 3])
    };
    let target = if to_last {
        pos_of(doc, cache, last_q)
    } else {
        let mut s = [0.0; 3];
        for &q in &all {
            let p = pos_of(doc, cache, q);
            s[0] += p[0];
            s[1] += p[1];
            s[2] += p[2];
        }
        let inv = 1.0 / all.len() as f64;
        [s[0] * inv, s[1] * inv, s[2] * inv]
    };

    let road_ids: BTreeSet<u64> = all.iter().map(|q| q.r).collect();
    if road_ids.len() == 1 {
        let rid = *road_ids.iter().next().unwrap();
        let centers: Vec<Place> = all.iter().copied().filter(|q| q.k == PointSide::Center).collect();
        let r = doc.road(rid)?;
        // Closing an open road when its two ends are merged
        if !r.closed && all.len() == 2 && centers.len() == 2 && centers[0].i.abs_diff(centers[1].i) + 1 == r.pts.len() {
            if cache.get(r).len > 60.0 {
                join_roads(doc, cache, rid, 1, rid, 0);
                return Some(Vec::new());
            }
            return None;
        }
        if !centers.is_empty() {
            let keep = if last_q.k == PointSide::Center { last_q.i } else { centers[0].i };
            let del: HashSet<usize> = centers.iter().map(|q| q.i).filter(|&i| i != keep).collect();
            if !del.is_empty() && !drop_points(doc, cache, rid, &del) {
                return None;
            }
            let shift = |i: usize| i - del.iter().filter(|&&d| d < i).count();
            let j = shift(keep);
            if let Some(rm) = doc.road_mut(rid) {
                rm.pts[j][0] = r4(target[0]);
                rm.pts[j][1] = r4(target[1]);
                rm.pts[j][2] = r4(target[2]);
                rm.own = Some(true);
                let edges: Vec<EdgeTarget> = all
                    .iter()
                    .filter(|q| q.k != PointSide::Center && !del.contains(&q.i))
                    .map(|q| EdgeTarget {
                        i: shift(q.i),
                        k: q.k,
                        x: target[0],
                        y: target[1],
                        z: Some(target[2]),
                    })
                    .collect();
                set_edges(rm, &edges);
            }
            cache.invalidate(rid);
            return Some(vec![Place { r: rid, i: j, k: PointSide::Center }]);
        } else {
            let edges: Vec<EdgeTarget> = all
                .iter()
                .map(|q| EdgeTarget { i: q.i, k: q.k, x: target[0], y: target[1], z: Some(target[2]) })
                .collect();
            let idx_list: Vec<usize> = edges.iter().map(|e| e.i).collect();
            if let Some(rm) = doc.road_mut(rid) {
                set_edges(rm, &edges);
            }
            recenter_road(doc, rid, &idx_list, &hold_center_set(&ws, rid));
            cache.invalidate(rid);
            return Some(all);
        }
    }

    // Multi-road merge: pull each selected point softly to the shared target
    for &q in &all {
        let cur = pos_of(doc, cache, q);
        let dx = target[0] - cur[0];
        let dy = target[1] - cur[1];
        let dz = target[2] - cur[2];
        let ms = grab_points(doc, cache, &[q], soft, soft, false);
        move_grabbed_by(doc, cache, &ms, dx, dy, dz);
        if let Some(rm) = doc.road_mut(q.r) {
            rm.own = Some(true);
            rm.plz = None;
        }
        cache.invalidate(q.r);
    }
    Some(all)
}

/// Separates welded points back apart by 1m along their road normals/tangents.
pub fn unmerge_points(doc: &mut TrackDoc, cache: &mut GeoCache, psel: &[Place]) -> bool {
    if psel.is_empty() {
        return false;
    }
    let ws = find_welds(doc, cache);
    let matching: Vec<&Vec<Place>> = ws
        .iter()
        .filter(|w| w.iter().any(|p| psel.contains(p)))
        .collect();
    if matching.is_empty() {
        if psel.len() == 1 && psel[0].k == PointSide::Center {
            let q = psel[0];
            if doc.road(q.r).is_some_and(|r| r.closed && r.fill != Some(true)) {
                open_ring_at(doc, cache, q.r, q.i, true);
                return true;
            }
        }
        return false;
    }
    for w in matching {
        for (idx, q) in w.iter().enumerate() {
            if idx == 0 {
                continue;
            }
            let d = 1.0 + (idx as f64 - 1.0) * 0.4;
            if let Some(r) = doc.road_mut(q.r) {
                let g = build_geo(r);
                let j = (q.i * SUB).min(g.n.saturating_sub(1));
                if q.k == PointSide::Center {
                    let n = r.pts.len();
                    if !r.closed && (q.i == 0 || q.i + 1 == n) && n >= 2 {
                        let o = r.pts[if q.i > 0 { n - 2 } else { 1 }].clone();
                        let p = &mut r.pts[q.i];
                        let dist = (o[0] - p[0]).hypot(o[1] - p[1]).max(1.0);
                        let v = d.min(dist * 0.4);
                        p[0] = r4(p[0] + ((o[0] - p[0]) / dist) * v);
                        p[1] = r4(p[1] + ((o[1] - p[1]) / dist) * v);
                        p.truncate(4);
                    } else {
                        let p = &mut r.pts[q.i];
                        p[0] = r4(p[0] - g.ty[j] * d);
                        p[1] = r4(p[1] + g.tx[j] * d);
                    }
                } else {
                    let pp = point_pos(r, &g, q.i, q.k);
                    let s = if q.k == PointSide::Left { 1.0 } else { -1.0 };
                    let v = d.min(r.pts[q.i][3] * 0.3);
                    set_edges(
                        r,
                        &[EdgeTarget {
                            i: q.i,
                            k: q.k,
                            x: pp[0] + g.ty[j] * s * v,
                            y: pp[1] - g.tx[j] * s * v,
                            z: Some(pp[2]),
                        }],
                    );
                }
                r.own = Some(true);
            }
            cache.invalidate(q.r);
        }
    }
    true
}

/// Splits a stretch of road lengthwise into two parallel half-width lanes.
pub fn line_cut(doc: &mut TrackDoc, cache: &mut GeoCache, psel: &[Place]) -> Option<Place> {
    let mids: Vec<Place> = psel.iter().copied().filter(|q| q.k == PointSide::Center).collect();
    if mids.len() < 2 {
        return None;
    }
    let road_id = mids[0].r;
    if mids.iter().any(|q| q.r != road_id) {
        return None;
    }
    let r = doc.road(road_id)?.clone();
    if r.is_wet() || r.is_full() || r.is_ball() || r.kind == "rail" {
        return None;
    }
    let mut idxs: Vec<usize> = mids.iter().map(|q| q.i).collect();
    idxs.sort_unstable();
    idxs.dedup();
    let a = *idxs.first()?;
    let b = *idxs.last()?;
    if b < a + 2 {
        return None;
    }
    let g0 = cache.get(&r).clone();
    let mut cs: Vec<([f64; 3], [f64; 3])> = Vec::with_capacity(r.pts.len());
    for i in 0..r.pts.len() {
        cs.push((point_pos(&r, &g0, i, PointSide::Left), point_pos(&r, &g0, i, PointSide::Right)));
    }
    if (a..=b).any(|i| (cs[i].0[0] - cs[i].1[0]).hypot(cs[i].0[1] - cs[i].1[1]) < 5.99) {
        return None;
    }
    let fam = r.fam.unwrap_or_else(|| doc.nid());
    let lane = doc.nid();
    let mut parts: Vec<Road> = Vec::new();
    let mut make_whole = |x: usize, y: usize, keep_id: bool| {
        let mut q = r.clone();
        q.closed = false;
        q.pts = r.pts[x..=y].to_vec();
        q.feats.clear();
        q.own = Some(true);
        q.fam = Some(fam);
        q.plz = None;
        q.ring = None;
        if !keep_id {
            q.id = doc.nid();
            q.name = format!("{} (2)", r.name);
        }
        q
    };
    if a > 0 {
        parts.push(make_whole(0, a, true));
    }
    if b + 1 < r.pts.len() {
        let keep = parts.is_empty();
        parts.push(make_whole(b, r.pts.len() - 1, keep));
    }
    let mut first_half_id = 0u64;
    let mut first_half_len = 0usize;
    for left in [true, false] {
        let mut q = r.clone();
        q.closed = false;
        q.feats.clear();
        q.e0 = None;
        q.e1 = None;
        q.plz = None;
        q.ring = None;
        q.own = Some(true);
        q.fam = Some(fam);
        q.lane = Some(lane);
        q.id = if left && parts.is_empty() { r.id } else { doc.nid() };
        q.name = format!("{} ({})", r.name, if left { "L" } else { "R" });
        let mut edge_targets = Vec::new();
        q.pts = (a..=b)
            .enumerate()
            .map(|(x, idx)| {
                let (e, f) = cs[idx];
                let c = [(e[0] + f[0]) * 0.5, (e[1] + f[1]) * 0.5, (e[2] + f[2]) * 0.5];
                let (v, w) = if left { (e, c) } else { (c, f) };
                edge_targets.push(EdgeTarget { i: x, k: PointSide::Left, x: v[0], y: v[1], z: Some(v[2]) });
                edge_targets.push(EdgeTarget { i: x, k: PointSide::Right, x: w[0], y: w[1], z: Some(w[2]) });
                vec![
                    r4((v[0] + w[0]) * 0.5),
                    r4((v[1] + w[1]) * 0.5),
                    r4((v[2] + w[2]) * 0.5),
                    r4((v[0] - w[0]).hypot(v[1] - w[1]).max(2.0)),
                ]
            })
            .collect();
        for _ in 0..3 {
            set_edges(&mut q, &edge_targets);
        }
        if left {
            first_half_id = q.id;
            first_half_len = q.pts.len();
        }
        parts.push(q);
    }
    let pos_idx = doc.roads.iter().position(|x| x.id == road_id)?;
    doc.roads.splice(pos_idx..=pos_idx, parts);
    cache.clear();
    Some(Place { r: first_half_id, i: first_half_len / 2, k: PointSide::Center })
}

/* ---- Rivers, Auto-Bridges, Waterfalls & Mountain Tunnels ---- */

/// Keeps a river sloping downhill and 6m underneath any non-soft roads it passes under.
pub fn compute_river_z(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64) {
    let Some(r) = doc.road(road_id).cloned() else {
        return;
    };
    let n = r.pts.len();
    if n == 0 {
        return;
    }
    cache.ensure_all(doc);
    let mut lim = vec![1e9_f64; n];
    let mut z: Vec<Option<f64>> = vec![None; n];
    for (i, p) in r.pts.iter().enumerate() {
        let mut best_d = 160.0;
        for o in &doc.roads {
            if o.id == road_id || o.is_soft() {
                continue;
            }
            let og = cache.get(o).clone();
            if let Some(q) = near_road(o, &og, p[0], p[1], 160.0) {
                let y = sample_at(o, &og, q.s).z - 6.0;
                if q.d < q.w * 0.5 + p[3] * 0.5 + 15.0 {
                    lim[i] = lim[i].min(y);
                }
                if q.d < best_d {
                    best_d = q.d;
                    z[i] = Some(y);
                }
            }
        }
    }
    let known: Vec<usize> = (0..n).filter(|&i| z[i].is_some()).collect();
    let mut zz: Vec<f64> = (0..n)
        .map(|i| {
            if let Some(v) = z[i] {
                return v;
            }
            let prev = known.iter().rev().copied().find(|&j| j < i);
            let next = known.iter().copied().find(|&j| j > i);
            match (prev, next) {
                (None, None) => 0.0,
                (None, Some(b)) => z[b].unwrap(),
                (Some(a), None) => z[a].unwrap(),
                (Some(a), Some(b)) => {
                    let za = z[a].unwrap();
                    let zb = z[b].unwrap();
                    za + (zb - za) * (i - a) as f64 / (b - a) as f64
                }
            }
        })
        .collect();

    if r.closed {
        let min_v = zz.iter().chain(lim.iter()).copied().fold(1e9_f64, f64::min);
        if let Some(rm) = doc.road_mut(road_id) {
            for p in &mut rm.pts {
                p[2] = r4(min_v);
            }
            rm.feats.retain(|f| f.t != "wfall");
        }
        cache.invalidate(road_id);
        return;
    }

    for _ in 0..12 {
        let prev = zz.clone();
        for i in 0..n {
            zz[i] = (prev[i.saturating_sub(1)] + 2.0 * prev[i] + prev[(i + 1).min(n - 1)]) * 0.25;
        }
    }
    for i in 0..n {
        zz[i] = zz[i].min(lim[i]);
    }
    let flip = zz[n - 1] > zz[0];
    if flip {
        zz.reverse();
    }
    for i in 1..n {
        zz[i] = zz[i].min(zz[i - 1]);
    }
    if let Some(rm) = doc.road_mut(road_id) {
        if flip {
            let g0 = build_geo(rm);
            reverse_road_inner(rm, &g0);
        }
        for (p, v) in rm.pts.iter_mut().zip(zz.into_iter()) {
            p[2] = r4(v);
        }
    }
    cache.invalidate(road_id);
}

fn cross_geo(a: &RoadGeo, b: &RoadGeo, near_tol: f64) -> Vec<(f64, f64, f64, usize)> {
    let mut out = Vec::new();
    if a.bbox[0] > b.bbox[2] || b.bbox[0] > a.bbox[2] || a.bbox[1] > b.bbox[3] || b.bbox[1] > a.bbox[3] {
        return out;
    }
    for j in 0..b.n.saturating_sub(1) {
        for i in 0..a.n.saturating_sub(1) {
            let (x, y) = (a.x[i], a.y[i]);
            let (bx0, by0) = (b.x[j], b.y[j]);
            if (x - bx0).abs() > near_tol || (y - by0).abs() > near_tol {
                continue;
            }
            let ax = a.x[i + 1] - x;
            let ay = a.y[i + 1] - y;
            let bx = b.x[j + 1] - bx0;
            let by = b.y[j + 1] - by0;
            let den = ax * by - ay * bx;
            if den.abs() < 1e-9 {
                continue;
            }
            let t = ((bx0 - x) * by - (by0 - y) * bx) / den;
            let u = ((bx0 - x) * ay - (by0 - y) * ax) / den;
            if (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) {
                let sa = a.s[i] + t * (a.s[i + 1] - a.s[i]);
                let sb = b.s[j] + u * (b.s[j + 1] - b.s[j]);
                let sn = den.abs() / (ax.hypot(ay) * bx.hypot(by)).max(1e-6);
                out.push((sa, sb, sn, i));
            }
        }
    }
    out
}

/// Automatically adds bridge features wherever river/pool `water_id` crosses beneath roads.
pub fn update_bridges(doc: &mut TrackDoc, cache: &mut GeoCache, water_id: u64) -> usize {
    for o in &mut doc.roads {
        o.feats.retain(|f| f.by != Some(water_id));
    }
    let Some(w) = doc.road(water_id).cloned() else {
        return 0;
    };
    let a = cache.get(&w).clone();
    let mut added = 0usize;
    let road_ids: Vec<u64> = doc
        .roads
        .iter()
        .filter(|o| o.id != water_id && !o.is_soft())
        .map(|o| o.id)
        .collect();

    for oid in road_ids {
        let o = doc.road(oid).unwrap().clone();
        let b = cache.get(&o).clone();
        let mut new_feats: Vec<RoadFeat> = Vec::new();
        if w.is_pool() {
            let mut runs: Vec<(usize, usize)> = Vec::new();
            let n = b.n.saturating_sub(1);
            for i in 0..=n {
                if inside_road(&w, &a, b.x[i], b.y[i]) {
                    if let Some(last) = runs.last_mut().filter(|l| l.1 + 1 == i) {
                        last.1 = i;
                    } else {
                        runs.push((i, i));
                    }
                }
            }
            if o.closed && runs.len() > 1 && runs[0].0 == 0 && runs.last().unwrap().1 == n {
                let q = runs.pop().unwrap();
                runs[0].0 = q.0;
            }
            for (i, j) in runs {
                if o.closed && i == 0 && j == n {
                    continue;
                }
                let x = b.s[i] - 8.0;
                let y = b.s[j] + 8.0;
                let mid = if o.closed && i > j { 0.0 } else { (b.s[i] + b.s[j]) * 0.5 };
                if o.feats
                    .iter()
                    .any(|f| (f.t.starts_with("br") || f.t == "tun" || f.t == "gap") && has_feat(&o, &b, f, mid))
                {
                    continue;
                }
                new_feats.push(RoadFeat {
                    id: doc.nid(),
                    t: if o.kind == "wood" { "brw".into() } else { "brs".into() },
                    a: if o.closed { mod_f64(x, b.len) } else { x.max(0.0) },
                    b: if o.closed { mod_f64(y, b.len) } else { y.min(b.len) },
                    h: 0.0,
                    w: None,
                    sd: None,
                    on: None,
                    thru: None,
                    by: Some(water_id),
                    mt: None,
                    extra: Default::default(),
                });
                added += 1;
            }
        } else {
            for (_, s, sn, idx_a) in cross_geo(&a, &b, 25.0) {
                if o.feats
                    .iter()
                    .any(|f| (f.t.starts_with("br") || f.t == "tun" || f.t == "gap") && has_feat(&o, &b, f, s))
                {
                    continue;
                }
                let l = (a.w[idx_a] / sn.max(0.35) + 16.0).min(b.len * 0.6);
                let x = s - l * 0.5;
                let y = s + l * 0.5;
                new_feats.push(RoadFeat {
                    id: doc.nid(),
                    t: if o.kind == "wood" { "brw".into() } else { "brs".into() },
                    a: if o.closed { mod_f64(x, b.len) } else { x.max(0.0) },
                    b: if o.closed { mod_f64(y, b.len) } else { y.min(b.len) },
                    h: 0.0,
                    w: None,
                    sd: None,
                    on: None,
                    thru: None,
                    by: Some(water_id),
                    mt: None,
                    extra: Default::default(),
                });
                added += 1;
            }
        }
        if !new_feats.is_empty() {
            if let Some(om) = doc.road_mut(oid) {
                om.feats.extend(new_feats);
            }
        }
    }
    added
}

pub fn update_all_bridges(doc: &mut TrackDoc, cache: &mut GeoCache) {
    let ids: Vec<u64> = doc
        .roads
        .iter()
        .filter(|r| r.is_wet() && r.auto == Some(true))
        .map(|r| r.id)
        .collect();
    for id in ids {
        update_bridges(doc, cache, id);
    }
}

/* ---- Joints & Fences ---- */

pub fn seg_dist_2d(x: f64, y: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 1e-12 {
        (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (x - a[0] - dx * t).hypot(y - a[1] - dy * t)
}

fn edge_p(r: &Road, g: &RoadGeo, j: usize, k: PointSide) -> [f64; 3] {
    let jj = j.min(g.n.saturating_sub(1));
    let [el, er] = lean_at(r, g, g.s[jj], g.w[jj]);
    if k == PointSide::Left {
        [g.lx[jj], g.ly[jj], g.z[jj] + el]
    } else {
        [g.rx[jj], g.ry[jj], g.z[jj] + er]
    }
}

fn mix3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct EdgeHit {
    pub d: f64,
    pub p: [f64; 3],
    pub k: PointSide,
    pub u: f64,
}

pub fn edge_at(r: &Road, g: &RoadGeo, x: f64, y: f64, max: f64) -> Option<EdgeHit> {
    if x < g.bbox[0] - max || y < g.bbox[1] - max || x > g.bbox[2] + max || y > g.bbox[3] + max {
        return None;
    }
    let mut best: Option<(f64, PointSide, usize, f64)> = None;
    for k in road_sides(r) {
        if k == PointSide::Center {
            continue;
        }
        let (ex, ey) = if k == PointSide::Left { (&g.lx, &g.ly) } else { (&g.rx, &g.ry) };
        for n in 0..g.n.saturating_sub(1) {
            let dx = ex[n + 1] - ex[n];
            let dy = ey[n + 1] - ey[n];
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 1e-12 {
                (((x - ex[n]) * dx + (y - ey[n]) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = (x - ex[n] - dx * t).hypot(y - ey[n] - dy * t);
            if d <= max && best.is_none_or(|b| d < b.0) {
                best = Some((d, k, n, t));
            }
        }
    }
    let (d, k, n, t) = best?;
    let p = mix3(edge_p(r, g, n, k), edge_p(r, g, n + 1, k), t);
    Some(EdgeHit { d, p, k, u: n as f64 + t })
}

/// Computes fence runs along road edges, automatically opening at gaps and road junctions.
pub fn fence_runs(doc: &TrackDoc, cache: &mut GeoCache, r: &Road, f: &RoadFeat) -> Vec<FenceRun> {
    let g = cache.get(r).clone();
    let len = g.len.max(1e-6);
    let fl = feat_len(r, &g, f);
    if fl <= 0.1 {
        return Vec::new();
    }
    let on_verge = f.on.as_deref() == Some("verge");
    let sides: Vec<i32> = if r.is_full() {
        vec![if road_sides(r).get(1) == Some(&PointSide::Left) { 1 } else { -1 }]
    } else {
        match f.sd.as_deref() {
            Some("left") => vec![1],
            Some("right") => vec![-1],
            _ => vec![1, -1],
        }
    };
    let mut us = vec![0.0, fl];
    for i in 0..g.n {
        let u = if r.closed { mod_f64(g.s[i] - f.a, len) } else { g.s[i] - f.a };
        if u > 0.05 && u < fl - 0.05 {
            us.push(u);
        }
    }
    us.sort_by(|a, b| a.total_cmp(b));

    let gaps: Vec<&RoadFeat> = r.feats.iter().filter(|q| q.t == "gap").collect();
    let others: Vec<(Road, RoadGeo)> = if f.thru == Some(true) {
        Vec::new()
    } else {
        doc.roads
            .iter()
            .filter(|q| q.id != r.id && !q.is_soft() && !q.is_hidden())
            .map(|q| (q.clone(), cache.get(q).clone()))
            .filter(|(_, qg)| {
                !(g.bbox[0] > qg.bbox[2] + 90.0
                    || qg.bbox[0] > g.bbox[2] + 90.0
                    || g.bbox[1] > qg.bbox[3] + 90.0
                    || qg.bbox[1] > g.bbox[3] + 90.0)
            })
            .collect()
    };

    let mut runs: Vec<FenceRun> = Vec::new();
    for o in sides {
        let mut cur: Option<FenceRun> = None;
        for &u in &us {
            let s = if r.closed {
                mod_f64(f.a + u, len)
            } else {
                (f.a + u).min(len - 0.001)
            };
            let p = sample_at(r, &g, s);
            let mut e = 0.0_f64;
            if on_verge {
                for q in &r.feats {
                    if q.t == "verge" && has_feat(r, &g, q, p.s) {
                        let q_ok = match q.sd.as_deref() {
                            Some("left") => o > 0,
                            Some("right") => o < 0,
                            _ => true,
                        };
                        if q_ok {
                            let vn = feat_len(r, &g, q);
                            let vt = if r.closed { mod_f64(p.s - q.a, len) } else { p.s - q.a };
                            let qw = q.w.unwrap_or(10.0);
                            let taper = if r.closed && vn > len - 1.0 {
                                1.0
                            } else {
                                (0.25 + vt.min(vn - vt) / qw.max(1.0)).min(1.0)
                            };
                            e = e.max(qw * taper);
                        }
                    }
                }
            }
            let [x, y] = edge_at_sample(r, &g, &p, o as f64, e);
            let z = surf_z(r, &g, p.s, (o as f64 * p.w) * 0.5) - if e > 0.0 { 0.6 } else { 0.0 };
            let open = gaps.iter().any(|q| has_feat(r, &g, q, p.s))
                || others.iter().any(|(oq, og)| {
                    if x < og.bbox[0] || y < og.bbox[1] || x > og.bbox[2] || y > og.bbox[3] {
                        return false;
                    }
                    if let Some(hit) = near_road(oq, og, x, y, 70.0) {
                        if hit.d < hit.w * 0.5 - 0.2 && (sample_at(oq, og, hit.s).z - z).abs() < 3.0 {
                            return true;
                        }
                    }
                    inside_road(oq, og, x, y) && (oq.pts[0][2] - z).abs() < 3.0
                });
            if open {
                if let Some(done) = cur.take() {
                    if done.pts.len() > 1 {
                        runs.push(done);
                    }
                }
                continue;
            }
            let pt = FencePoint { x, y, z, s: p.s, u };
            let run = cur.get_or_insert_with(|| FenceRun { side: o, pts: Vec::new() });
            if run
                .pts
                .last()
                .is_none_or(|prev| (prev.x - x).hypot(prev.y - y) >= 0.05)
            {
                run.pts.push(pt);
            }
        }
        if let Some(done) = cur {
            if done.pts.len() > 1 {
                runs.push(done);
            }
        }
    }
    runs
}

/// Finds wedge-closing joint strips where road ends meet other roads or welded edges.
pub fn find_joints(doc: &TrackDoc, cache: &mut GeoCache) -> Vec<JointStrip> {
    let ws = find_welds(doc, cache);
    let cross_welds: Vec<&Vec<Place>> = ws
        .iter()
        .filter(|g| g.iter().any(|p| p.r != g[0].r))
        .collect();
    let mut out = Vec::new();
    let rs: Vec<&Road> = doc
        .roads
        .iter()
        .filter(|r| !r.is_wet() && !r.is_ball() && r.kind != "rail" && !r.is_hidden())
        .collect();
    for &a in &rs {
        if a.closed || a.is_soft() {
            continue;
        }
        let ga = cache.get(a).clone();
        for e in [0usize, 1] {
            let i = if e != 0 { a.pts.len() - 1 } else { 0 };
            let j = if e != 0 { ga.n - 1 } else { 0 };
            let c = [ga.x[j], ga.y[j], ga.z[j]];
            for &b in &rs {
                if b.id <= a.id || b.is_soft() || (a.fam.is_some() && a.fam == b.fam) {
                    continue;
                }
                let cc = cross_welds.iter().find(|w| {
                    w.iter().any(|p| p.r == a.id && p.i == i && p.k == PointSide::Center)
                        && w.iter()
                            .any(|p| p.r == b.id && p.k == PointSide::Center && is_end_place(doc, *p))
                });
                if let Some(w) = cc {
                    let b_place = w.iter().find(|p| p.r == b.id && p.k == PointSide::Center).unwrap();
                    let f_end = if b_place.i > 0 { 1usize } else { 0 };
                    let gb = cache.get(b).clone();
                    let jb = if f_end != 0 { gb.n - 1 } else { 0 };
                    for s in [0usize, 1] {
                        let ka = if (e ^ s) != 0 { PointSide::Right } else { PointSide::Left };
                        let kb = if (f_end ^ s) != 0 { PointSide::Left } else { PointSide::Right };
                        let p = edge_p(a, &ga, j, ka);
                        let q = edge_p(b, &gb, jb, kb);
                        if (p[0] - q[0]).hypot(p[1] - q[1]) < 0.08 {
                            continue;
                        }
                        out.push(JointStrip {
                            a: a.id,
                            b: b.id,
                            rows: vec![[c, p], [c, q]],
                            free_edge: Some(vec![p, q]),
                            hid: vec![false, true],
                            sew: false,
                            side_m: None,
                            s_span: None,
                        });
                    }
                }
            }
        }
    }
    out
}

/* ---- Liquid Pools & Rim Stones ---- */

pub fn liquid_color_look(r: &Road) -> LiquidLook {
    if r.liq.as_deref() == Some("custom") {
        let hex = r.lc.as_deref().unwrap_or("#35c4b5");
        // Return static fallback with custom primary color handled by caller via `r.lc`
        let _ = hex;
        return LiquidLook {
            c: "#35c4b5",
            edge: "#113a35",
            hi: "#b5f5ee",
            bank: "#5d625f",
            default_dmg: 0.0,
        };
    }
    liquid_look(r.liq.as_deref().unwrap_or("water"))
}

pub fn build_pool_ring_info(r: &Road, g: &RoadGeo) -> PoolRingInfo {
    let o = pool_ring(r, g);
    let n = o.len();
    if n < 3 {
        return PoolRingInfo {
            ring: o,
            rays: Vec::new(),
            avg_z: 0.0,
            bbox: [0.0; 4],
            area: 0.0,
        };
    }
    let nrm: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let p = o[i];
            let e = o[(i + 1) % n];
            let l = (e[0] - p[0]).hypot(e[1] - p[1]).max(1e-6);
            [(e[1] - p[1]) / l, -(e[0] - p[0]) / l]
        })
        .collect();
    let mut rays = Vec::new();
    for i in 0..n {
        let p = o[i];
        let a = nrm[(i + n - 1) % n];
        let b = nrm[i];
        let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        let k = if turn > 0.3 { (turn / 0.3).ceil() as usize } else { 1 };
        if k == 1 {
            let x = a[0] + b[0];
            let y = a[1] + b[1];
            let l = x.hypot(y).max(1e-6);
            rays.push((p, x / l, y / l));
        } else {
            let start = a[1].atan2(a[0]);
            for j in 0..=k {
                let ang = start + (turn * j as f64) / k as f64;
                rays.push((p, ang.cos(), ang.sin()));
            }
        }
    }
    let mut bbox = [1e9_f64, 1e9, -1e9, -1e9];
    let mut avg_z = 0.0;
    let mut area = 0.0;
    for i in 0..n {
        let p = o[i];
        let e = o[(i + 1) % n];
        avg_z += p[2] / n as f64;
        area += (p[0] * e[1] - e[0] * p[1]) * 0.5;
        bbox[0] = bbox[0].min(p[0]);
        bbox[1] = bbox[1].min(p[1]);
        bbox[2] = bbox[2].max(p[0]);
        bbox[3] = bbox[3].max(p[1]);
    }
    PoolRingInfo {
        ring: o,
        rays,
        avg_z,
        bbox,
        area: area.abs(),
    }
}

pub fn pool_spots(r: &Road, info: &PoolRingInfo) -> Vec<PoolSpot> {
    if info.ring.len() < 3 || info.area < 4.0 {
        return Vec::new();
    }
    let step = (info.area.sqrt() / 6.5).clamp(5.0, 28.0);
    let rnd = |i: i64| {
        let v = (i as f64 * 91.7 + r.id as f64 * 13.3).sin() * 4375.5;
        v - v.floor()
    };
    let mut out = Vec::new();
    let mut k = 0i64;
    let mut y = info.bbox[1] + step * 0.5;
    while y < info.bbox[3] {
        let mut x = info.bbox[0] + step * 0.5;
        while x < info.bbox[2] {
            k += 5;
            if rnd(k) >= 0.22 && out.len() <= 170 {
                let px = x + (rnd(k + 1) - 0.5) * step * 0.8;
                let py = y + (rnd(k + 2) - 0.5) * step * 0.8;
                let s = step * (0.12 + rnd(k + 3) * 0.2);
                if in_ring3(&info.ring, px, py) && ring_dist(&info.ring, px, py) > s + 1.0 {
                    out.push(PoolSpot {
                        x: px,
                        y: py,
                        s,
                        a: rnd(k + 4) * TAU,
                        u: rnd(k + 6),
                    });
                }
            }
            x += step;
        }
        y += step;
    }
    out
}

pub fn rim_stones(r: &Road, info: &PoolRingInfo) -> Vec<RimStone> {
    const STONES: [&str; 4] = ["#8d867b", "#7d766b", "#6a645b", "#99938a"];
    let n = info.ring.len();
    if n < 3 {
        return Vec::new();
    }
    let rnd = |i: i64| {
        let v = (i as f64 * 57.3 + r.id as f64 * 7.9).sin() * 3571.3;
        v - v.floor()
    };
    let mut out = Vec::new();
    let mut go = 0.0;
    let mut k = 0i64;
    for i in 0..n {
        let p = info.ring[i];
        let e = info.ring[(i + 1) % n];
        let l = (e[0] - p[0]).hypot(e[1] - p[1]).max(1e-6);
        let nx = (e[1] - p[1]) / l;
        let ny = -(e[0] - p[0]) / l;
        while go < l {
            let s = 0.8 + rnd(k) * 1.7;
            let d = 0.2 + rnd(k + 1) * 1.6;
            if out.len() < 420 {
                let ci = ((rnd(k + 2) * 4.0) as usize).min(3);
                out.push(RimStone {
                    x: p[0] + ((e[0] - p[0]) * go) / l + nx * d,
                    y: p[1] + ((e[1] - p[1]) * go) / l + ny * d,
                    z: p[2],
                    s,
                    color: STONES[ci],
                    a: rnd(k + 3) * TAU,
                });
            }
            go += s * (1.5 + rnd(k + 3) * 1.6);
            k += 4;
        }
        go -= l;
    }
    out
}

/// Builds a new pool road from freehand points or a rectangle/oval box.
pub fn make_pool_road(
    id: u64,
    name: String,
    shape: &str,
    p0: [f64; 2],
    p1: [f64; 2],
    raw: &[[f64; 2]],
    liq: &str,
    lc: Option<String>,
    low: f64,
    deep: f64,
    rim: bool,
    even: bool,
) -> Option<Road> {
    let mut r = Road {
        id,
        name,
        kind: "river".into(),
        closed: true,
        fill: Some(true),
        cond: None,
        pts: Vec::new(),
        feats: Vec::new(),
        own: Some(true),
        step: None,
        every: None,
        speed: None,
        slow: None,
        liq: if liq == "water" { None } else { Some(liq.into()) },
        lc: if liq == "custom" { lc } else { None },
        low: if (low - WATER_LOW).abs() > 0.01 { Some(low) } else { None },
        deep: Some(deep),
        dmg: None,
        rim: if rim { Some(true) } else { None },
        auto: Some(true),
        hz: Some(true),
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
    if shape != "free" {
        let mut w = p1[0] - p0[0];
        let mut h = p1[1] - p0[1];
        if even {
            let s = w.abs().max(h.abs());
            w = if w < 0.0 { -s } else { s };
            h = if h < 0.0 { -s } else { s };
        }
        if w.abs() < 5.0 || h.abs() < 5.0 {
            return None;
        }
        let plz = PlazaSpec {
            t: if shape == "r" { "r".into() } else { "o".into() },
            x: r4(p0[0] + w * 0.5),
            y: r4(p0[1] + h * 0.5),
            w: w.abs().round(),
            h: h.abs().round(),
            a: 0.0,
        };
        r.pts = plaza_pts(&plz);
        r.plz = Some(plz);
        return Some(r);
    }
    if raw.len() < 4 {
        return None;
    }
    let mut closed_raw = raw.to_vec();
    closed_raw.push(raw[0]);
    let line = smooth_polyline(&closed_raw, true, 8.0);
    if line.len() < 4 {
        return None;
    }
    r.pts = line.into_iter().map(|p| vec![r4(p[0]), r4(p[1]), 0.0, 4.0]).collect();
    resample_road(&mut r, STEP);
    for p in &mut r.pts {
        p[3] = 4.0;
    }
    Some(r)
}

/* ---- Procedural Rocks (`ui/rocks.js`) ---- */

pub fn rock_parts(it: &TrackItem) -> Vec<RockPart> {
    let rnd = |k: i64| {
        let v = (k as f64 * 78.2 + (it.id.max(1) as f64) * 12.9).sin() * 4375.5;
        v - v.floor()
    };
    let mut out = Vec::new();
    match it.form.as_deref().unwrap_or("boulder") {
        "pile" => {
            let base = [
                (0.0, 0.0, 0.52),
                (0.5, 0.2, 0.42),
                (-0.45, 0.3, 0.44),
                (0.1, -0.55, 0.4),
                (-0.4, -0.4, 0.34),
                (0.55, -0.35, 0.3),
                (0.05, 0.55, 0.36),
            ];
            for (k, (x, y, s)) in base.into_iter().enumerate() {
                out.push(RockPart {
                    x,
                    y,
                    s: s * (0.85 + rnd(k as i64) * 0.3),
                    z: 0.0,
                    tone_idx: k % 3,
                });
            }
            out.push(RockPart { x: 0.06, y: 0.02, s: 0.36, z: 0.55, tone_idx: 2 });
        }
        "pillars" => {
            let coords = [
                (0.0, 0.0),
                (0.42, 0.0),
                (-0.42, 0.0),
                (0.21, 0.36),
                (-0.21, 0.36),
                (0.21, -0.36),
                (-0.21, -0.36),
                (0.62, 0.36),
                (-0.62, -0.36),
            ];
            for (k, (x, y)) in coords.into_iter().enumerate() {
                let h = if k == 0 { 0.9 + rnd(0) * 0.1 } else { 0.35 + rnd(k as i64) * 0.5 };
                out.push(RockPart { x, y, s: 0.235, z: h, tone_idx: k % 3 });
            }
        }
        "pebbles" => {
            for k in 0..14 {
                let a = rnd(k) * TAU;
                let d = rnd(k + 20).sqrt() * 0.88;
                out.push(RockPart {
                    x: a.cos() * d,
                    y: a.sin() * d,
                    s: 0.07 + rnd(k + 40) * 0.12,
                    z: 0.0,
                    tone_idx: (k as usize) % 3,
                });
            }
        }
        _ => {}
    }
    out
}

/* ---- Parent-Child Hierarchy & Multi-Object Mover (`ui/mover.js`) ---- */

/// Returns all objects in `set` plus all recursive descendants (parent-child via `par`).
pub fn with_descendants(doc: &TrackDoc, set: &[ObjRef]) -> Vec<ObjRef> {
    let mut seen: HashSet<ObjRef> = HashSet::new();
    let mut out = Vec::new();
    let mut queue = VecDeque::new();
    for &o in set {
        if seen.insert(o) {
            out.push(o);
            queue.push_back(o.id());
        }
    }
    while let Some(pid) = queue.pop_front() {
        for r in &doc.roads {
            if r.par == Some(pid) && seen.insert(ObjRef::Road(r.id)) {
                out.push(ObjRef::Road(r.id));
                queue.push_back(r.id);
            }
        }
        for it in &doc.items {
            if it.par == Some(pid) && seen.insert(ObjRef::Item(it.id)) {
                out.push(ObjRef::Item(it.id));
                queue.push_back(it.id);
            }
        }
    }
    out
}

/// Scales a single item's dimensional fields uniformly around its original snapshot `was`.
pub fn scale_item(it: &mut TrackItem, was: &TrackItem, factor: f64) {
    let f = factor.clamp(0.1, 10.0);
    it.size = r2((was.size * f).clamp(1.0, 2000.0));
    if let Some(w) = was.w {
        it.w = Some(r2((w * f).clamp(1.0, 2000.0)));
    }
    if let Some(d) = was.d {
        it.d = Some(r2((d * f).clamp(1.0, 2000.0)));
    }
    if let Some(h) = was.h {
        if it.t != "arena" {
            it.h = Some(r2((h * f).clamp(0.5, 500.0)));
        }
    }
}

#[derive(Debug, Clone)]
pub struct MoverItemSnap {
    pub id: u64,
    pub was: TrackItem,
    pub x: f64,
    pub y: f64,
    pub rot_deg: f64,
    pub z: f64,
}

#[derive(Debug, Clone)]
pub struct MoverHandle {
    pub pivot: [f64; 3],
    pub road_ids: HashSet<u64>,
    pub grabs: Vec<GrabEntry>,
    pub items: Vec<MoverItemSnap>,
    pub was_roads: Vec<(u64, Road)>,
    pub was_plazas: Vec<(u64, PlazaSpec)>,
    pub rigid: bool,
}

pub fn mover_center<F: Fn(&TrackItem) -> f64>(
    doc: &TrackDoc,
    cache: &mut GeoCache,
    set: &[ObjRef],
    item_z_fn: F,
) -> [f64; 3] {
    if set.is_empty() {
        return [0.0; 3];
    }
    if set.len() == 1 {
        if let ObjRef::Item(id) = set[0] {
            if let Some(it) = doc.item(id) {
                let (x, y, _) = item_pos(doc, cache, it);
                return [x, y, item_z_fn(it)];
            }
        }
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut z_sum = 0.0;
    let mut count = 0usize;
    for &o in set {
        match o {
            ObjRef::Road(id) => {
                if let Some(r) = doc.road(id) {
                    let g = cache.get(r);
                    x0 = x0.min(g.bbox[0]);
                    y0 = y0.min(g.bbox[1]);
                    x1 = x1.max(g.bbox[2]);
                    y1 = y1.max(g.bbox[3]);
                    let avg_z = if r.pts.is_empty() {
                        0.0
                    } else {
                        r.pts.iter().map(|p| p[2]).sum::<f64>() / r.pts.len() as f64
                    };
                    z_sum += avg_z;
                    count += 1;
                }
            }
            ObjRef::Item(id) => {
                if let Some(it) = doc.item(id) {
                    let (x, y, _) = item_pos(doc, cache, it);
                    let rad = it.w.unwrap_or(0.0).max(it.d.unwrap_or(0.0)).max(it.size) * 0.5;
                    x0 = x0.min(x - rad);
                    y0 = y0.min(y - rad);
                    x1 = x1.max(x + rad);
                    y1 = y1.max(y + rad);
                    z_sum += item_z_fn(it);
                    count += 1;
                }
            }
        }
    }
    if count == 0 {
        return [0.0; 3];
    }
    if set.len() == 1 {
        if let ObjRef::Road(id) = set[0] {
            if let Some(plz) = doc.road(id).and_then(|r| r.plz.as_ref()) {
                return [plz.x, plz.y, z_sum];
            }
        }
    }
    [(x0 + x1) * 0.5, (y0 + y1) * 0.5, z_sum / count as f64]
}

pub fn mover_begin<F: Fn(&TrackItem) -> f64>(
    doc: &TrackDoc,
    cache: &mut GeoCache,
    set: &[ObjRef],
    pivot_override: Option<[f64; 3]>,
    soft: f64,
    esoft: f64,
    item_z_fn: F,
) -> MoverHandle {
    let pivot = pivot_override.unwrap_or_else(|| mover_center(doc, cache, set, &item_z_fn));
    let all = with_descendants(doc, set);
    let mut road_ids = HashSet::new();
    let mut targets = Vec::new();
    let mut was_plazas = Vec::new();
    for &o in &all {
        if let ObjRef::Road(id) = o {
            if let Some(r) = doc.road(id) {
                road_ids.insert(id);
                for i in 0..r.pts.len() {
                    targets.push(Place { r: id, i, k: PointSide::Center });
                }
                if let Some(plz) = &r.plz {
                    was_plazas.push((id, plz.clone()));
                }
            }
        }
    }
    let mut grabs = if targets.is_empty() {
        Vec::new()
    } else {
        grab_points(doc, cache, &targets, soft, esoft, false)
    };
    for m in &mut grabs {
        if road_ids.contains(&m.road_id) && doc.road(m.road_id).is_some_and(|r| r.own != Some(true)) {
            m.edges.clear();
        }
    }
    let was_roads = grabs
        .iter()
        .filter_map(|m| doc.road(m.road_id).map(|r| (r.id, r.clone())))
        .collect();
    let mut items = Vec::new();
    for &o in &all {
        if let ObjRef::Item(id) = o {
            if let Some(it) = doc.item(id) {
                if it.r.is_some_and(|rid| road_ids.contains(&rid)) {
                    continue;
                }
                let (x, y, a) = item_pos(doc, cache, it);
                items.push(MoverItemSnap {
                    id,
                    was: it.clone(),
                    x,
                    y,
                    rot_deg: a.to_degrees(),
                    z: item_z_fn(it),
                });
            }
        }
    }
    let has_mount = items.iter().any(|q| q.was.t == "mount");
    let rigid = all.len() > 1 && !has_mount;
    MoverHandle {
        pivot,
        road_ids,
        grabs,
        items,
        was_roads,
        was_plazas,
        rigid,
    }
}

pub fn mover_apply(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    h: &MoverHandle,
    dx: f64,
    dy: f64,
    dz: f64,
    deg: f64,
    scale_factor: f64,
) {
    let a = deg.to_radians();
    let co = a.cos() * scale_factor;
    let si = a.sin() * scale_factor;
    let [cx, cy, cz] = h.pivot;
    let to = |x: f64, y: f64| -> [f64; 2] {
        [
            cx + (x - cx) * co - (y - cy) * si + dx,
            cy + (x - cx) * si + (y - cy) * co + dy,
        ]
    };
    let still = dx == 0.0 && dy == 0.0 && deg == 0.0 && (scale_factor - 1.0).abs() < 1e-9;

    if !h.grabs.is_empty() {
        warp_grabbed(doc, cache, &h.grabs, to, dz);
    }
    for (rid, plz) in &h.was_plazas {
        if let Some(r) = doc.road_mut(*rid) {
            let q = to(plz.x, plz.y);
            let mut np = plz.clone();
            np.x = r4(q[0]);
            np.y = r4(q[1]);
            np.w = r4(plz.w * scale_factor);
            np.h = r4(plz.h * scale_factor);
            np.a = wrap_deg(plz.a + deg);
            r.plz = Some(np);
        }
    }
    for q in &h.items {
        if let Some(it) = doc.item_mut(q.id) {
            *it = q.was.clone();
            if still && dz == 0.0 {
                continue;
            }
            if (scale_factor - 1.0).abs() > 1e-6 {
                scale_item(it, &q.was, scale_factor);
            }
            if !still {
                let p = to(q.x, q.y);
                it.r = None;
                it.s = None;
                it.side = None;
                it.x = r2(p[0]);
                it.y = r2(p[1]);
                if deg != 0.0 || q.was.r.is_some() {
                    it.rot = r2(mod_f64(q.rot_deg + deg, 360.0));
                }
            }
            if it.t == "arena" {
                let h0 = q.was.h.unwrap_or(0.0);
                let nh = if h.rigid && (scale_factor - 1.0).abs() > 1e-6 {
                    cz + (h0 - cz) * scale_factor + dz
                } else {
                    h0 + dz
                };
                if dz != 0.0 || (h.rigid && (scale_factor - 1.0).abs() > 1e-6) {
                    it.h = Some(r2(nh.clamp(-30.0, 140.0)));
                }
            } else if dz != 0.0 {
                let nz = r2((q.was.z_off.unwrap_or(0.0) + dz).clamp(-40.0, 220.0));
                it.z_off = if nz.abs() < 0.02 { None } else { Some(nz) };
            }
        }
    }
}

pub fn mover_cancel(doc: &mut TrackDoc, cache: &mut GeoCache, h: &MoverHandle) {
    for (rid, was) in &h.was_roads {
        if let Some(r) = doc.road_mut(*rid) {
            *r = was.clone();
        }
        cache.invalidate(*rid);
    }
    for q in &h.items {
        if let Some(it) = doc.item_mut(q.id) {
            *it = q.was.clone();
        }
    }
}

/* ---- Route Solver (`routes()` from `ui/app.js`) ---- */

pub fn solve_routes(doc: &TrackDoc, cache: &mut GeoCache) -> RouteSummary {
    let mut summary = RouteSummary::default();
    let drivable: Vec<&Road> = doc
        .roads
        .iter()
        .filter(|r| !r.is_soft() && r.kind != "rail" && !r.is_hidden())
        .collect();
    if drivable.is_empty() {
        return summary;
    }
    let start = doc.items.iter().find(|i| i.t == "start");
    let finish = doc.items.iter().find(|i| i.t == "finish");
    if let (Some(st), Some(fi)) = (start, finish) {
        if let (Some(sr), Some(fr)) = (st.r, fi.r) {
            if sr == fr {
                if let Some(r) = doc.road(sr) {
                    let g = cache.get(r);
                    let d = if r.closed {
                        let d = mod_f64(fi.s.unwrap_or(0.0) - st.s.unwrap_or(0.0), g.len);
                        if d < 1.0 { g.len3 } else { d }
                    } else {
                        (fi.s.unwrap_or(0.0) - st.s.unwrap_or(0.0)).abs()
                    };
                    let br = RouteBranch { dist: d, road_ids: vec![sr] };
                    summary.min = Some(br.clone());
                    summary.max = Some(br);
                    summary.count = 1;
                    return summary;
                }
            }
        }
    }
    // Fallback: sum closed main loop or longest drivable road
    let mut lens: Vec<(f64, u64)> = drivable
        .iter()
        .map(|r| (cache.get(r).len3, r.id))
        .collect();
    lens.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let (Some(&(mn, mn_id)), Some(&(mx, mx_id))) = (lens.first(), lens.last()) {
        summary.min = Some(RouteBranch { dist: mn, road_ids: vec![mn_id] });
        summary.max = Some(RouteBranch { dist: mx, road_ids: vec![mx_id] });
        summary.count = lens.len();
    }
    summary
}

/// Scatter random traps inside the primary arena or map bounds (matches `scatterRandomTraps`).
pub fn scatter_random_traps(
    doc: &mut TrackDoc,
    count: usize,
    pool: &[String],
    center_x: Option<f64>,
    center_y: Option<f64>,
    radius: Option<f64>,
    min_spacing: f64,
) -> Vec<u64> {
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }
    let arena = doc.items.iter().find(|i| i.t == "arena" && !i.is_hidden()).cloned();
    let cx = center_x.unwrap_or_else(|| arena.as_ref().map(|a| a.x).unwrap_or(0.0));
    let cy = center_y.unwrap_or_else(|| arena.as_ref().map(|a| a.y).unwrap_or(0.0));
    let rad = radius.unwrap_or_else(|| {
        arena
            .as_ref()
            .map(|a| a.size * 0.44)
            .unwrap_or_else(|| doc.size.map(|s| s.w.min(s.h) * 0.4).unwrap_or(140.0))
    });
    let poly = arena.as_ref().map(arena_poly);
    let mut seed: u64 = (doc.items.len() as u64)
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
        ^ (count as u64 * 0x9e3779b97f4a7c15);
    let mut next_f = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 11) as f64) / ((1u64 << 53) as f64)
    };

    let mut placed_ids = Vec::new();
    let mut attempts = 0usize;
    let max_attempts = count * 40;
    while placed_ids.len() < count && attempts < max_attempts {
        attempts += 1;
        let ang = next_f() * TAU;
        let r_dist = next_f().sqrt() * rad;
        let x = r2(cx + ang.cos() * r_dist);
        let y = r2(cy + ang.sin() * r_dist);
        if let Some(ref p) = poly {
            if center_x.is_none() && center_y.is_none() && !pt_in_poly(p, x, y) {
                continue;
            }
        }
        let too_close = doc.items.iter().any(|it| {
            it.t != "arena"
                && it.t != "zone"
                && (it.x - x).hypot(it.y - y) < min_spacing
        });
        if too_close {
            continue;
        }
        let kind = &pool[(next_f() * pool.len() as f64) as usize % pool.len()];
        let id = doc.nid();
        let mut it = TrackItem::new(id, kind, x, y);
        it.rot = r2(next_f() * 360.0);
        if let Some(def) = item_def(kind) {
            it.size = def.size;
        }
        doc.items.push(it);
        placed_ids.push(id);
    }
    placed_ids
}

/// Computes which objects fall outside `doc.size` bounds.
pub fn outside_map_ids(doc: &TrackDoc, cache: &mut GeoCache) -> Vec<u64> {
    let Some(sz) = doc.size else {
        return Vec::new();
    };
    let hw = sz.w * 0.5;
    let hh = sz.h * 0.5;
    let mut out = Vec::new();
    for r in &doc.roads {
        let g = cache.get(r);
        if g.bbox[0] < -hw - 1.0 || g.bbox[2] > hw + 1.0 || g.bbox[1] < -hh - 1.0 || g.bbox[3] > hh + 1.0 {
            out.push(r.id);
        }
    }
    for it in &doc.items {
        if it.r.is_none() && (it.x.abs() > hw + 1.0 || it.y.abs() > hh + 1.0) {
            out.push(it.id);
        }
    }
    out
}

/// Computes bounding box `[min_x, min_y, max_x, max_y]` of all visible content.
pub fn doc_bounds(doc: &TrackDoc, cache: &mut GeoCache) -> [f64; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
    for r in &doc.roads {
        if r.is_hidden() {
            continue;
        }
        let g = cache.get(r);
        x0 = x0.min(g.bbox[0]);
        y0 = y0.min(g.bbox[1]);
        x1 = x1.max(g.bbox[2]);
        y1 = y1.max(g.bbox[3]);
    }
    for it in &doc.items {
        if it.is_hidden() {
            continue;
        }
        let rad = it.w.unwrap_or(0.0).max(it.d.unwrap_or(0.0)).max(it.size) * 0.5;
        x0 = x0.min(it.x - rad);
        y0 = y0.min(it.y - rad);
        x1 = x1.max(it.x + rad);
        y1 = y1.max(it.y + rad);
    }
    if x0 > x1 {
        if let Some(sz) = doc.size {
            return [-sz.w * 0.5, -sz.h * 0.5, sz.w * 0.5, sz.h * 0.5];
        }
        return [-160.0, -160.0, 160.0, 160.0];
    }
    [x0, y0, x1, y1]
}
