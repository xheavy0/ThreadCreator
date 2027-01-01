//! Interactive Road Elevation Profile Strip (`ui/strip.js` native Rust + Rune `Shape` port).
//! Supports single & multi-point amber-gold selection (click, Shift/Ctrl+click, Shift+drag sweep,
//! marquee box), simultaneous 2D vertical Z (blue) & tangential slide (coral) transform arrows,
//! floating obsidian delta readout pill, Alt+drag straight-line leveling, and wheel zoom/pan.

use crate::catalog::{feat_def, kind_color};
use crate::i18n::{pick, Lang};
use crate::road_geo::{mod_f64, r4, sample_at, SUB};
use crate::road_ops::{
    grab_points, lift_grabbed_to, liquid_color_look, move_grabbed_by, warp_grabbed, GeoCache,
    GrabEntry, Place, PointSide,
};
use crate::theme::{parse_hex_a as parse_hex, rgb, rgba_u8 as rgba, AMBER, AMBER_HOV, AXIS_X, AXIS_Z, WHITE};
use crate::track::{Road, TrackDoc};
use crate::viewport2d::{circle_poly, draw_dashed_rect};
use rune::{Color, LineCap, Shape};
use std::collections::{BTreeSet, HashSet};

const PL: f64 = 48.0;
const PR: f64 = 14.0;
const PT: f64 = 38.0;
const PB: f64 = 20.0;
const ARM: f64 = 32.0;
const GAP: f64 = 9.0;
const HEAD: f64 = 9.0;
const HW: f64 = 5.2;

const COL_Z: Color = rgb(0x4da6ff);
const COL_Z_HOV: Color = rgb(0x99d1ff);
const COL_H: Color = rgb(0xff5a6b);
const COL_H_HOV: Color = rgb(0xff94a0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripHitPart {
    ZArrow,
    SlideArrow,
    Pivot,
    Point,
}

#[derive(Debug, Clone, Copy)]
pub struct StripHit {
    pub part: StripHitPart,
    pub index: usize,
}

#[derive(Debug, Clone)]
pub struct StripLabel {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: Color,
    pub align_right: bool,
    pub align_center: bool,
}

#[derive(Debug, Clone)]
pub struct StripReadout {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub accent: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct StripViewport {
    pub road_id: u64,
    pub len: f64,
    pub s0: f64,
    pub sl: f64,
    pub z_min: f64,
    pub z_max: f64,
    pub w: f64,
    pub h: f64,
    pub ww: f64,
    pub hh: f64,
}

impl StripViewport {
    #[inline]
    pub fn x_of(&self, s: f64) -> f64 {
        PL + ((s - self.s0) / self.sl.max(1e-6)) * self.ww
    }
    #[inline]
    pub fn y_of(&self, z: f64) -> f64 {
        PT + (self.hh * (self.z_max - z)) / (self.z_max - self.z_min).max(1e-6)
    }
    #[inline]
    pub fn s_of(&self, x: f64) -> f64 {
        (self.s0 + ((x - PL) / self.ww.max(1.0)) * self.sl).clamp(0.0, self.len)
    }
    #[inline]
    pub fn z_per_px(&self) -> f64 {
        (self.z_max - self.z_min) / self.hh.max(1.0)
    }
}

#[derive(Debug, Clone)]
enum StripAction {
    Pan { x0: f64, a0: f64 },
    Marquee { x0: f64, y0: f64, x1: f64, y1: f64, moved: bool, additive: bool, base: Vec<usize> },
    Sweep { x0: f64, y0: f64, start_i: usize, last_s: f64, picked: BTreeSet<usize>, moved: bool },
    Line { x0: f64, y0: f64, idx: usize, z0: f64, metres: Vec<f64>, line: Option<[f64; 4]>, moved: bool },
    Transform {
        x0: f64,
        y0: f64,
        way: Option<TransformWay>,
        pts: Vec<Place>,
        tangents: Vec<(f64, f64, f64, f64)>,
        min_dz: f64,
        max_dz: f64,
        dz: f64,
        min_ds: f64,
        max_ds: f64,
        ds: f64,
        sl: f64,
        ms_one: Vec<GrabEntry>,
        ms_soft: Option<Vec<GrabEntry>>,
        soft_active: bool,
        z_min: f64,
        z_max: f64,
        moved: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransformWay {
    Z,
    Slide,
}

#[derive(Debug, Clone, Default)]
pub struct StripState {
    pub zoom_road_id: u64,
    pub zoom: f64,
    pub s0: f64,
    pub hov_s: Option<f64>,
    pub hov_part: Option<StripHitPart>,
    pub hov_idx: Option<usize>,
    pub last_view: Option<StripViewport>,
    action: Option<StripAction>,
}

impl StripState {
    pub fn new() -> Self {
        Self {
            zoom: 1.0,
            ..Self::default()
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.action.is_some()
    }

    fn set_zoom(&mut self, len: f64, z: f64, a: f64) {
        let max_z = (len / 30.0).max(1.0);
        self.zoom = z.clamp(1.0, max_z);
        let max_a = (len - len / self.zoom).max(0.0);
        self.s0 = a.clamp(0.0, max_a);
    }

    pub fn selected_indices(road: &Road, psel: &[Place]) -> Vec<usize> {
        let mut set = BTreeSet::new();
        for q in psel {
            if q.r == road.id && q.k == PointSide::Center && q.i < road.pts.len() {
                set.insert(q.i);
            }
        }
        set.into_iter().collect()
    }

    /// Pure read-only viewport calculation for `view()` rendering without cloning `StripState`.
    pub fn preview_view(&self, road: &Road, cache: &mut GeoCache, w: f64, h: f64) -> Option<StripViewport> {
        if w < 80.0 || h < 60.0 || road.pts.len() < 2 {
            return None;
        }
        let g = cache.get_rc(road);
        let (zoom, s0) = if self.zoom_road_id != road.id {
            (1.0, 0.0)
        } else if self.action.is_none() {
            let max_z = (g.len / 30.0).max(1.0);
            let z = self.zoom.clamp(1.0, max_z);
            let max_a = (g.len - g.len / z).max(0.0);
            (z, self.s0.clamp(0.0, max_a))
        } else {
            (self.zoom.max(1.0), self.s0)
        };
        let sl = (g.len / zoom.max(1.0)).max(1.0);
        let mut z_min = f64::INFINITY;
        let mut z_max = f64::NEG_INFINITY;
        for i in 0..g.n {
            if g.s[(i + 1).min(g.n - 1)] >= s0 && g.s[i.saturating_sub(1)] <= s0 + sl {
                z_min = z_min.min(g.z[i]);
                z_max = z_max.max(g.z[i]);
            }
        }
        if !z_min.is_finite() {
            z_min = 0.0;
            z_max = 10.0;
        }
        let least = (12.0 / zoom.sqrt().max(1.0)).max(4.0);
        if z_max - z_min < least {
            let mid = (z_min + z_max) * 0.5;
            z_min = mid - least * 0.5;
            z_max = mid + least * 0.5;
        } else {
            let pad = (z_max - z_min) * 0.14;
            z_min -= pad;
            z_max += pad;
        }
        if let Some(StripAction::Transform { z_min: az, z_max: bz, .. }) = &self.action {
            z_min = *az;
            z_max = *bz;
        }
        Some(StripViewport {
            road_id: road.id,
            len: g.len,
            s0,
            sl,
            z_min,
            z_max,
            w,
            h,
            ww: (w - PL - PR).max(1.0),
            hh: (h - PT - PB).max(1.0),
        })
    }

    pub fn compute_view(&mut self, road: &Road, cache: &mut GeoCache, w: f64, h: f64) -> Option<StripViewport> {
        if w < 80.0 || h < 60.0 || road.pts.len() < 2 {
            self.last_view = None;
            return None;
        }
        let g = cache.get_rc(road);
        if self.zoom_road_id != road.id {
            self.zoom_road_id = road.id;
            self.zoom = 1.0;
            self.s0 = 0.0;
        }
        if self.action.is_none() {
            self.set_zoom(g.len, self.zoom, self.s0);
        }
        let v = self.preview_view(road, cache, w, h)?;
        self.last_view = Some(v);
        Some(v)
    }

    fn arrow_anchor(v: &StripViewport, r: &Road, g: &crate::road_geo::RoadGeo, idxs: &[usize]) -> Option<(f64, f64, bool)> {
        if idxs.is_empty() {
            return None;
        }
        if idxs.len() == 1 {
            let i = idxs[0];
            let px = v.x_of(g.s[(i * SUB).min(g.n - 1)]);
            let py = v.y_of(r.pts[i][2]);
            return if px >= PL - 4.0 && px <= v.w - PR + 4.0 {
                Some((px, py, false))
            } else {
                None
            };
        }
        let (mut sx, mut sy) = (0.0, 0.0);
        for &i in idxs {
            sx += v.x_of(g.s[(i * SUB).min(g.n - 1)]);
            sy += v.y_of(r.pts[i][2]);
        }
        let ax = sx / idxs.len() as f64;
        let ay = sy / idxs.len() as f64;
        if ax >= PL - 4.0 && ax <= v.w - PR + 4.0 {
            Some((ax, ay, true))
        } else {
            None
        }
    }

    fn arrow_arms(v: &StripViewport, px: f64, py: f64) -> (Option<(f64, f64)>, Option<(f64, f64)>, Option<(f64, f64)>, Option<(f64, f64)>) {
        let min_y = (PT - 6.0).min(34.0);
        let max_y = v.h - 15.0;
        let min_x: f64 = 16.0;
        let max_x = v.w - 4.0;
        let up_tip = min_y.max(py - ARM);
        let dn_tip = max_y.min(py + ARM);
        let lt_tip = min_x.max(px - ARM);
        let rt_tip = max_x.min(px + ARM);
        let min_len = GAP + 4.0;
        let up = (py - up_tip >= min_len).then_some((py - GAP, up_tip));
        let dn = (dn_tip - py >= min_len).then_some((py + GAP, dn_tip));
        let lt = (px - lt_tip >= min_len).then_some((px - GAP, lt_tip));
        let rt = (rt_tip - px >= min_len).then_some((px + GAP, rt_tip));
        (up, dn, lt, rt)
    }

    fn dist_seg(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let l2 = dx * dx + dy * dy;
        if l2 < 1e-6 {
            return (px - x1).hypot(py - y1);
        }
        let t = (((px - x1) * dx + (py - y1) * dy) / l2).clamp(0.0, 1.0);
        (px - (x1 + dx * t)).hypot(py - (y1 + dy * t))
    }

    pub fn hit_test(&self, r: &Road, cache: &mut GeoCache, psel: &[Place], x: f64, y: f64) -> Option<StripHit> {
        let v = self.last_view?;
        let g = cache.get(r).clone();
        let idxs = Self::selected_indices(r, psel);
        if let Some((px, py, multi)) = Self::arrow_anchor(&v, r, &g, &idxs) {
            let (up, dn, lt, rt) = Self::arrow_arms(&v, px, py);
            let dc = (x - px).hypot(y - py);
            let dz = up
                .map(|(y0, y1)| Self::dist_seg(x, y, px, y0, px, y1))
                .unwrap_or(1e9)
                .min(dn.map(|(y0, y1)| Self::dist_seg(x, y, px, y0, px, y1)).unwrap_or(1e9));
            let dh = lt
                .map(|(x0, x1)| Self::dist_seg(x, y, x0, py, x1, py))
                .unwrap_or(1e9)
                .min(rt.map(|(x0, x1)| Self::dist_seg(x, y, x0, py, x1, py)).unwrap_or(1e9));
            if dc > 6.0 && (dz <= 10.0 || dh <= 10.0) {
                return Some(StripHit {
                    part: if dz <= dh { StripHitPart::ZArrow } else { StripHitPart::SlideArrow },
                    index: idxs[0],
                });
            }
            if dc <= 10.0 {
                return Some(StripHit {
                    part: if multi { StripHitPart::Pivot } else { StripHitPart::Point },
                    index: idxs[0],
                });
            }
        }
        let mut best: Option<(usize, f64)> = None;
        for i in 0..r.pts.len() {
            let sx = g.s[(i * SUB).min(g.n - 1)];
            if sx < v.s0 - v.sl * 0.05 || sx > v.s0 + v.sl * 1.05 {
                continue;
            }
            let d = (x - v.x_of(sx)).hypot(y - v.y_of(r.pts[i][2]));
            if d < 15.0 && best.is_none_or(|b| d < b.1) {
                best = Some((i, d));
            }
        }
        best.map(|(index, _)| StripHit { part: StripHitPart::Point, index })
    }

    pub fn on_wheel(&mut self, x: f64, delta_y: f64) {
        let Some(v) = self.last_view else { return };
        if delta_y.abs() < 1e-4 {
            return;
        }
        let at_s = v.s_of(x);
        // Rune WheelEvent.dy is positive when scrolling UP (zoom in), negative when scrolling DOWN (zoom out).
        let factor = if delta_y > 0.0 { 1.25 } else { 0.8 };
        let nz = (self.zoom * factor).clamp(1.0, (v.len / 30.0).max(1.0));
        let nsl = v.len / nz;
        let frac = ((x - PL) / v.ww).clamp(0.0, 1.0);
        self.set_zoom(v.len, nz, at_s - frac * nsl);
    }

    pub fn on_pointer_down(
        &mut self,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        road_id: u64,
        psel: &mut Vec<Place>,
        x: f64,
        y: f64,
        button_right_or_mid: bool,
        shift: bool,
        ctrl: bool,
        alt: bool,
        zsoft: f64,
        esoft: f64,
    ) -> bool {
        let Some(v) = self.last_view else { return false };
        let Some(r) = doc.road(road_id) else { return false };
        if button_right_or_mid {
            self.action = Some(StripAction::Pan { x0: x, a0: self.s0 });
            return true;
        }
        let g = cache.get(r).clone();
        if alt {
            let metres: Vec<f64> = (0..r.pts.len()).map(|i| g.s[(i * SUB).min(g.n - 1)]).collect();
            let target_s = v.s_of(x);
            let idx = metres
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| (*a - target_s).abs().total_cmp(&(*b - target_s).abs()))
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.action = Some(StripAction::Line {
                x0: x,
                y0: y,
                idx,
                z0: r.pts[idx][2],
                metres,
                line: None,
                moved: false,
            });
            return true;
        }

        let hit = self.hit_test(r, cache, psel, x, y);
        let cur_idxs = Self::selected_indices(r, psel);
        let cur_pts: Vec<Place> = cur_idxs.iter().map(|&i| Place { r: road_id, i, k: PointSide::Center }).collect();

        let start_transform = |cache: &mut GeoCache, pts: Vec<Place>, way: Option<TransformWay>| {
            let z0s: Vec<f64> = pts.iter().map(|q| r.pts[q.i][2]).collect();
            let min_z = z0s.iter().copied().fold(f64::INFINITY, f64::min);
            let max_z = z0s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let tangents = pts
                .iter()
                .map(|q| {
                    let j0 = (q.i * SUB).min(g.n - 1);
                    let tl = g.tx[j0].hypot(g.ty[j0]).max(1e-6);
                    (r.pts[q.i][0], r.pts[q.i][1], g.tx[j0] / tl, g.ty[j0] / tl)
                })
                .collect();
            let ms_one = grab_points(doc, cache, &pts, 0.0, 0.0, false);
            let ms_soft = if zsoft > 0.0 {
                Some(grab_points(doc, cache, &pts, zsoft, esoft, false))
            } else {
                None
            };
            StripAction::Transform {
                x0: x,
                y0: y,
                way,
                pts,
                tangents,
                min_dz: -500.0 - min_z,
                max_dz: 1000.0 - max_z,
                dz: 0.0,
                min_ds: -40.0,
                max_ds: 40.0,
                ds: 0.0,
                sl: v.sl,
                ms_one,
                ms_soft,
                soft_active: false,
                z_min: v.z_min,
                z_max: v.z_max,
                moved: false,
            }
        };

        if let Some(h) = hit {
            match h.part {
                StripHitPart::ZArrow if !cur_pts.is_empty() => {
                    self.action = Some(start_transform(cache, cur_pts, Some(TransformWay::Z)));
                    return true;
                }
                StripHitPart::SlideArrow if !cur_pts.is_empty() => {
                    self.action = Some(start_transform(cache, cur_pts, Some(TransformWay::Slide)));
                    return true;
                }
                StripHitPart::Pivot if cur_pts.len() >= 2 => {
                    self.action = Some(start_transform(cache, cur_pts, None));
                    return true;
                }
                StripHitPart::Point => {
                    if ctrl {
                        let mut next = cur_idxs.clone();
                        if let Some(pos) = next.iter().position(|&j| j == h.index) {
                            next.remove(pos);
                        } else {
                            next.push(h.index);
                        }
                        *psel = next.into_iter().map(|i| Place { r: road_id, i, k: PointSide::Center }).collect();
                        return true;
                    }
                    if shift {
                        let mut picked: BTreeSet<usize> = cur_idxs.into_iter().collect();
                        picked.insert(h.index);
                        *psel = picked.iter().map(|&i| Place { r: road_id, i, k: PointSide::Center }).collect();
                        self.action = Some(StripAction::Sweep {
                            x0: x,
                            y0: y,
                            start_i: h.index,
                            last_s: g.s[(h.index * SUB).min(g.n - 1)],
                            picked,
                            moved: false,
                        });
                        return true;
                    }
                    let active = if cur_idxs.len() >= 2 && cur_idxs.contains(&h.index) {
                        cur_pts
                    } else {
                        let single = vec![Place { r: road_id, i: h.index, k: PointSide::Center }];
                        *psel = single.clone();
                        single
                    };
                    self.action = Some(start_transform(cache, active, None));
                    return true;
                }
                _ => {}
            }
        }

        // Empty space -> marquee box drag
        self.action = Some(StripAction::Marquee {
            x0: x,
            y0: y,
            x1: x,
            y1: y,
            moved: false,
            additive: shift || ctrl,
            base: cur_idxs,
        });
        true
    }

    /// Updates hover or active drag. Returns `true` if the road geometry mutated.
    pub fn on_pointer_move(
        &mut self,
        doc: &mut TrackDoc,
        cache: &mut GeoCache,
        road_id: u64,
        psel: &mut Vec<Place>,
        x: f64,
        y: f64,
        shift: bool,
    ) -> bool {
        let Some(v) = self.last_view else { return false };
        if self.action.is_none() {
            if let Some(r) = doc.road(road_id) {
                let hit = self.hit_test(r, cache, psel, x, y);
                self.hov_part = hit.map(|h| h.part);
                self.hov_idx = hit.map(|h| h.index);
                self.hov_s = if hit.is_some_and(|h| matches!(h.part, StripHitPart::ZArrow | StripHitPart::SlideArrow | StripHitPart::Pivot)) {
                    None
                } else {
                    Some(v.s_of(x))
                };
            }
            return false;
        }
        self.hov_s = None;
        let mut act = self.action.take().unwrap();
        let mut mutated = false;
        match &mut act {
            StripAction::Pan { x0, a0 } => {
                self.set_zoom(v.len, self.zoom, *a0 - ((x - *x0) / v.ww) * v.sl);
            }
            StripAction::Marquee { x0, y0, x1, y1, moved, additive, base } => {
                *x1 = x;
                *y1 = y;
                if *moved || (x - *x0).hypot(y - *y0) >= 4.0 {
                    *moved = true;
                    if let Some(r) = doc.road(road_id) {
                        let g = cache.get(r).clone();
                        let bx0 = x0.min(*x1);
                        let bx1 = x0.max(*x1);
                        let by0 = y0.min(*y1);
                        let by1 = y0.max(*y1);
                        let mut hit_idx = BTreeSet::new();
                        if *additive {
                            for &b in base.iter() {
                                hit_idx.insert(b);
                            }
                        }
                        for i in 0..r.pts.len() {
                            let px = v.x_of(g.s[(i * SUB).min(g.n - 1)]);
                            let py = v.y_of(r.pts[i][2]);
                            if px >= bx0 && px <= bx1 && py >= by0 - 18.0 && py <= by1 + 18.0 {
                                hit_idx.insert(i);
                            }
                        }
                        *psel = hit_idx.into_iter().map(|i| Place { r: road_id, i, k: PointSide::Center }).collect();
                    }
                }
            }
            StripAction::Sweep { x0, y0, start_i, last_s, picked, moved } => {
                if *moved || (x - *x0).hypot(y - *y0) >= 4.0 {
                    *moved = true;
                    if let Some(r) = doc.road(road_id) {
                        let g = cache.get(r).clone();
                        let cur_s = v.s_of(x);
                        let s_lo = last_s.min(cur_s);
                        let s_hi = last_s.max(cur_s);
                        picked.insert(*start_i);
                        for i in 0..r.pts.len() {
                            let si = g.s[(i * SUB).min(g.n - 1)];
                            if (si >= s_lo - 0.01 && si <= s_hi + 0.01)
                                || (x - v.x_of(si)).hypot(y - v.y_of(r.pts[i][2])) <= 16.0
                            {
                                picked.insert(i);
                            }
                        }
                        *last_s = cur_s;
                        *psel = picked.iter().map(|&i| Place { r: road_id, i, k: PointSide::Center }).collect();
                    }
                }
            }
            StripAction::Line { y0, idx, z0, metres, line, moved, .. } => {
                *moved = true;
                let s0 = metres[*idx];
                let s1 = v.s_of(x);
                let dir = if s1 >= s0 { 1.0 } else { -1.0 };
                let dy = y - *y0;
                let z1 = if shift || dy.abs() < 7.0 { *z0 } else { *z0 - dy * v.z_per_px() };
                *line = Some([s0, *z0, s1, z1]);
                let len = (s1 - s0).abs().max(0.1) * dir;
                let targets: Vec<Place> = (0..metres.len())
                    .filter(|&i| i != *idx && (metres[i] - s0) * dir > 0.0 && (s1 - metres[i]) * dir >= -0.01)
                    .map(|i| Place { r: road_id, i, k: PointSide::Center })
                    .collect();
                if !targets.is_empty() {
                    let ms = grab_points(doc, cache, &targets, 0.0, 0.0, false);
                    let lifts: Vec<([f64; 3], f64)> = targets
                        .iter()
                        .filter_map(|q| {
                            let r = doc.road(road_id)?;
                            let p = &r.pts[q.i];
                            let zt = r4(*z0 + ((z1 - *z0) * (metres[q.i] - s0)) / len);
                            Some(([p[0], p[1], p[2]], zt))
                        })
                        .collect();
                    lift_grabbed_to(doc, cache, &ms, &lifts);
                    mutated = true;
                }
            }
            StripAction::Transform {
                x0,
                y0,
                way,
                tangents,
                min_dz,
                max_dz,
                dz,
                min_ds,
                max_ds,
                ds,
                sl,
                ms_one,
                ms_soft,
                soft_active,
                moved,
                ..
            } => {
                if way.is_none() {
                    let dx = (x - *x0).abs();
                    let dy = (y - *y0).abs();
                    if dx >= 6.0 || dy >= 4.0 {
                        *way = Some(if dx > dy { TransformWay::Slide } else { TransformWay::Z });
                    }
                }
                if let Some(w_mode) = *way {
                    *moved = true;
                    match w_mode {
                        TransformWay::Z => {
                            let raw_dz = -(y - *y0) * v.z_per_px();
                            *dz = ((raw_dz * 10.0).round() / 10.0).clamp(*min_dz, *max_dz);
                            let want_soft = shift && ms_soft.is_some();
                            if want_soft != *soft_active {
                                if let Some(ms) = ms_soft.as_ref() {
                                    move_grabbed_by(doc, cache, ms, 0.0, 0.0, 0.0);
                                }
                                *soft_active = want_soft;
                            }
                            let ms = if want_soft { ms_soft.as_ref().unwrap() } else { ms_one };
                            move_grabbed_by(doc, cache, ms, 0.0, 0.0, *dz);
                            mutated = true;
                        }
                        TransformWay::Slide => {
                            let raw_ds = ((x - *x0) / v.ww) * *sl;
                            *ds = ((raw_ds * 10.0).round() / 10.0).clamp(*min_ds, *max_ds);
                            if tangents.len() == 1 {
                                let (_, _, tx, ty) = tangents[0];
                                move_grabbed_by(doc, cache, ms_one, r4(tx * *ds), r4(ty * *ds), 0.0);
                            } else {
                                let ds_v = *ds;
                                let ts = tangents.clone();
                                warp_grabbed(
                                    doc,
                                    cache,
                                    ms_one,
                                    move |px, py| {
                                        let best = ts
                                            .iter()
                                            .min_by(|a, b| {
                                                ((px - a.0).powi(2) + (py - a.1).powi(2))
                                                    .total_cmp(&((px - b.0).powi(2) + (py - b.1).powi(2)))
                                            })
                                            .copied()
                                            .unwrap_or((px, py, 1.0, 0.0));
                                        [px + best.2 * ds_v, py + best.3 * ds_v]
                                    },
                                    0.0,
                                );
                            }
                            mutated = true;
                        }
                    }
                }
            }
        }
        self.action = Some(act);
        mutated
    }

    /// Finishes drag. Returns `true` if a document commit should be pushed to undo history.
    pub fn on_pointer_up(&mut self, psel: &mut Vec<Place>) -> bool {
        let Some(act) = self.action.take() else { return false };
        match act {
            StripAction::Marquee { moved: false, additive: false, .. } => {
                psel.clear();
                false
            }
            StripAction::Transform { moved, .. } | StripAction::Line { moved, .. } => moved,
            _ => false,
        }
    }

    /// Builds the vector `Shape`, axis labels, and optional floating drag readout pill for the strip.
    pub fn build_shape(
        &self,
        road: Option<&Road>,
        cache: &mut GeoCache,
        psel: &[Place],
        w: f64,
        h: f64,
        lang: Lang,
    ) -> (Shape, Vec<StripLabel>, Option<StripReadout>) {
        let mut s = Shape::with_capacity(128);
        let mut labels = Vec::new();
        let mut readout = None;
        s = s.rect([0.0, 0.0, w as f32, h as f32], rgba(17, 18, 20, 1.0));

        let Some(r) = road else {
            return (s.view_box(w as f32, h as f32), labels, None);
        };
        let Some(v) = self.preview_view(r, cache, w, h) else {
            return (s.view_box(w as f32, h as f32), labels, None);
        };
        let g = cache.get_rc(r);
        let fl = (h - PB) as f32;
        let end_s = v.s0 + v.sl;
        let idxs = Self::selected_indices(r, psel);
        let sel_set: HashSet<usize> = idxs.iter().copied().collect();
        let unit_m = pick(lang, "მ", "m");

        // Horizontal Z gridlines & labels
        let z_steps = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
        let zs = z_steps
            .iter()
            .copied()
            .find(|&q| (q / (v.z_max - v.z_min)) * v.hh >= 20.0)
            .unwrap_or(100.0);
        let mut z = (v.z_min / zs).ceil() * zs;
        while z <= v.z_max {
            let py = v.y_of(z) as f32;
            s = s.segment([PL as f32, py], [(w - PR) as f32, py], 1.0, LineCap::Butt, rgba(31, 33, 38, 1.0));
            labels.push(StripLabel {
                x: (PL - 6.0) as f32,
                y: py,
                text: format!("{}{unit_m}", r4(z)),
                color: rgba(134, 137, 148, 1.0),
                align_right: true,
                align_center: false,
            });
            z += zs;
        }

        // Distance X tick labels
        let d_steps = [5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0];
        let ds = d_steps
            .iter()
            .copied()
            .find(|&q| (q / v.sl) * v.ww >= 60.0)
            .unwrap_or(2000.0);
        let mut dist_s = (v.s0 / ds).ceil() * ds;
        while dist_s <= end_s + 0.01 {
            labels.push(StripLabel {
                x: v.x_of(dist_s) as f32,
                y: (h - 9.0) as f32,
                text: format!("{}{unit_m}", dist_s.round() as i64),
                color: rgba(134, 137, 148, 1.0),
                align_right: false,
                align_center: true,
            });
            dist_s += ds;
        }

        // Curve fill & stroke
        let mut i0 = 0usize;
        let mut i1 = g.n.saturating_sub(1);
        while i0 + 1 < g.n && g.s[i0 + 1] < v.s0 {
            i0 += 1;
        }
        while i1 > 0 && g.s[i1 - 1] > end_s {
            i1 -= 1;
        }
        let road_hex = if r.is_wet() { liquid_color_look(r).c } else { kind_color(&r.kind) };
        let fill_col = parse_hex(road_hex, 0.44);
        let mut poly = Vec::with_capacity((i1 - i0) + 3);
        let mut curve = Vec::with_capacity((i1 - i0) + 1);
        poly.push([v.x_of(g.s[i0]) as f32, fl]);
        for i in i0..=i1 {
            let pt = [v.x_of(g.s[i]) as f32, v.y_of(g.z[i]) as f32];
            poly.push(pt);
            curve.push(pt);
        }
        poly.push([v.x_of(g.s[i1]) as f32, fl]);
        if poly.len() >= 3 {
            s = s.fill(poly, fill_col);
        }

        // Feature bands under curve
        for f in &r.feats {
            if f.t == "verge" || f.t == "fence" {
                continue;
            }
            let f_col = feat_def(&f.t).map(|d| parse_hex(d.color, 0.52)).unwrap_or(rgba(255, 255, 255, 0.3));
            let spans: Vec<(f64, f64)> = if f.b < f.a {
                vec![(f.a, g.len), (0.0, f.b)]
            } else {
                vec![(f.a, f.b)]
            };
            for (sa, sb) in spans {
                if sb < v.s0 || sa > end_s {
                    continue;
                }
                let mut fpoly = vec![[v.x_of(sa.max(v.s0)) as f32, fl]];
                for k in 0..=12 {
                    let ss_val = sa + (sb - sa) * (k as f64 / 12.0);
                    let q = sample_at(r, &g, ss_val.min(g.len - 0.001));
                    fpoly.push([v.x_of(ss_val) as f32, v.y_of(q.z) as f32]);
                }
                fpoly.push([v.x_of(sb.min(end_s)) as f32, fl]);
                s = s.fill(fpoly, if f.t == "gap" { rgba(13, 14, 16, 1.0) } else { f_col });
            }
        }

        // White profile curve
        if curve.len() >= 2 {
            s = s.stroke(curve, 1.7, WHITE);
        }

        // Amber-gold highlight along contiguous selected runs
        if idxs.len() >= 2 {
            for pair in idxs.windows(2) {
                if pair[1] == pair[0] + 1 {
                    let ja = pair[0] * SUB;
                    let jb = (pair[1] * SUB).min(g.n - 1);
                    let run_pts: Vec<[f32; 2]> = (ja..=jb).map(|j| [v.x_of(g.s[j]) as f32, v.y_of(g.z[j]) as f32]).collect();
                    s = s.stroke(run_pts, 3.0, AMBER);
                }
            }
        }

        // Control point dots
        let stride = ((8.0 / ((v.ww * self.zoom) / r.pts.len().max(1) as f64)).ceil() as usize).max(1);
        for i in 0..r.pts.len() {
            let is_sel = sel_set.contains(&i);
            let is_hov = self.hov_part == Some(StripHitPart::Point) && self.hov_idx == Some(i);
            if i % stride != 0 && !is_sel && !is_hov {
                continue;
            }
            let px = v.x_of(g.s[(i * SUB).min(g.n - 1)]) as f32;
            if px < PL as f32 - 6.0 || px > (w - PR) as f32 + 6.0 {
                continue;
            }
            let py = v.y_of(r.pts[i][2]) as f32;
            if is_sel {
                s = s.fill(circle_poly(px, py, 7.0, 14), rgba(13, 14, 16, 0.94));
                s = s.fill(circle_poly(px, py, 5.2, 14), if is_hov { AMBER_HOV } else { AMBER });
                s = s.stroke_with(circle_poly(px, py, 5.2, 14), true, 1.7, LineCap::Round, WHITE);
            } else if is_hov {
                s = s.fill(circle_poly(px, py, 5.0, 12), rgba(13, 14, 16, 0.9));
                s = s.fill(circle_poly(px, py, 4.0, 12), AMBER_HOV);
                s = s.stroke_with(circle_poly(px, py, 4.0, 12), true, 1.3, LineCap::Round, WHITE);
            } else {
                s = s.fill(circle_poly(px, py, 2.7, 8), WHITE);
            }
        }

        // Straight-line leveling guide
        if let Some(StripAction::Line { line: Some([a, za, b, zb]), .. }) = &self.action {
            let pa = [v.x_of(*a) as f32, v.y_of(*za) as f32];
            let pb = [v.x_of(*b) as f32, v.y_of(*zb) as f32];
            s = s.segment(pa, pb, 2.5, LineCap::Round, AMBER_HOV);
            s = s.fill(circle_poly(pa[0], pa[1], 5.0, 10), AMBER_HOV);
            s = s.fill(circle_poly(pb[0], pb[1], 5.0, 10), AMBER_HOV);
        }

        // Marquee selection box
        if let Some(StripAction::Marquee { x0, y0, x1, y1, moved: true, .. }) = &self.action {
            let bx0 = x0.min(*x1) as f32;
            let by0 = y0.min(*y1) as f32;
            let bx1 = x0.max(*x1) as f32;
            let by1 = y0.max(*y1) as f32;
            s = s.rect([bx0, by0, bx1 - bx0, by1 - by0], rgba(255, 255, 255, 0.12));
            s = draw_dashed_rect(s, bx0, by0, bx1, by1, 5.0, 4.0, 1.3, WHITE);
        }

        // 2D Transform Arrows (Blue Z + Coral Sideways) around single point or multi-point centroid
        let show_arrows = !matches!(
            self.action,
            Some(StripAction::Marquee { .. } | StripAction::Sweep { .. })
        );
        if show_arrows {
            if let Some((px, py, multi)) = Self::arrow_anchor(&v, r, &g, &idxs) {
                let (up, dn, lt, rt) = Self::arrow_arms(&v, px, py);
                let z_act = matches!(self.action, Some(StripAction::Transform { way: Some(TransformWay::Z), .. }))
                    || (self.action.is_none() && self.hov_part == Some(StripHitPart::ZArrow));
                let h_act = matches!(self.action, Some(StripAction::Transform { way: Some(TransformWay::Slide), .. }))
                    || (self.action.is_none() && self.hov_part == Some(StripHitPart::SlideArrow));
                let cz = if z_act { COL_Z_HOV } else { COL_Z };
                let ch = if h_act { COL_H_HOV } else { COL_H };
                let draw_arm = |mut sh: Shape, x0: f32, y0: f32, x1: f32, y1: f32, col: Color, active: bool| -> Shape {
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let len = dx.hypot(dy);
                    if len < 3.0 {
                        return sh;
                    }
                    let ux = dx / len;
                    let uy = dy / len;
                    let hd = (if active { HEAD + 1.0 } else { HEAD } as f32).min((len * 0.72).max(5.0));
                    let hw = (if active { HW + 0.7 } else { HW }) as f32;
                    let bx = x1 - ux * hd;
                    let by = y1 - uy * hd;
                    let nx = -uy * hw;
                    let ny = ux * hw;
                    if len > hd + 1.0 {
                        sh = sh.segment([x0, y0], [bx, by], if active { 5.8 } else { 4.8 }, LineCap::Round, rgba(13, 14, 16, 0.92));
                        sh = sh.segment([x0, y0], [bx, by], if active { 2.8 } else { 2.2 }, LineCap::Round, col);
                    }
                    sh = sh.fill(vec![[x1, y1], [bx + nx, by + ny], [bx - nx, by - ny]], col);
                    sh
                };
                let (pfx, pfy) = (px as f32, py as f32);
                if let Some((x0, x1)) = lt { s = draw_arm(s, x0 as f32, pfy, x1 as f32, pfy, ch, h_act); }
                if let Some((x0, x1)) = rt { s = draw_arm(s, x0 as f32, pfy, x1 as f32, pfy, ch, h_act); }
                if let Some((y0, y1)) = up { s = draw_arm(s, pfx, y0 as f32, pfx, y1 as f32, cz, z_act); }
                if let Some((y0, y1)) = dn { s = draw_arm(s, pfx, y0 as f32, pfx, y1 as f32, cz, z_act); }

                if multi {
                    let dr = 6.8_f32;
                    let diamond = vec![[pfx, pfy - dr], [pfx + dr, pfy], [pfx, pfy + dr], [pfx - dr, pfy]];
                    s = s.fill(diamond.clone(), AMBER);
                    s = s.stroke_with(diamond, true, 1.6, LineCap::Round, WHITE);
                }

                // Floating drag delta readout pill
                if let Some(StripAction::Transform { way: Some(w_mode), moved: true, dz, ds, pts, .. }) = &self.action {
                    let cnt = pts.len();
                    let (txt, acc) = match w_mode {
                        TransformWay::Z => {
                            let d_txt = format!("{:+.1}", dz);
                            if cnt == 1 {
                                let cur_z = r.pts[pts[0].i][2];
                                (format!("Z {:.1} {unit_m} (Δ {d_txt})", cur_z), AXIS_Z)
                            } else {
                                (format!("{cnt} pts · ΔZ {d_txt} {unit_m}"), AXIS_Z)
                            }
                        }
                        TransformWay::Slide => {
                            let d_txt = format!("{:+.1}", ds);
                            if cnt == 1 {
                                (format!("↔ {d_txt} {unit_m}"), AXIS_X)
                            } else {
                                (format!("{cnt} pts · ↔ {d_txt} {unit_m}"), AXIS_X)
                            }
                        }
                    };
                    readout = Some(StripReadout {
                        x: (pfx + 36.0).clamp(PL as f32 + 4.0, (w - PR) as f32 - 140.0),
                        y: (pfy - 12.0).clamp(32.0, (h - PB) as f32 - 26.0),
                        text: txt,
                        accent: acc,
                    });
                }
            }
        }

        // Zoom scrollbar indicator along bottom edge
        if self.zoom > 1.001 {
            s = s.rect([PL as f32, (h - 3.0) as f32, v.ww as f32, 3.0], rgba(31, 33, 38, 1.0));
            let bx = PL + (v.ww * v.s0) / g.len.max(1.0);
            let bw = (v.ww / self.zoom).max(12.0);
            s = s.rect([bx as f32, (h - 3.0) as f32, bw as f32, 3.0], WHITE);
        }

        // Header summary label
        if idxs.is_empty() {
            let hi = g.z.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let lo = g.z.iter().copied().fold(f64::INFINITY, f64::min);
            labels.push(StripLabel {
                x: PL as f32,
                y: 12.0,
                text: format!("{} · {:.1}{unit_m} .. {:.1}{unit_m} · {:.0}{unit_m}", r.name, lo, hi, g.len),
                color: WHITE,
                align_right: false,
                align_center: false,
            });
            if let Some(hs) = self.hov_s {
                let q = sample_at(r, &g, hs.min(g.len - 0.001));
                let qa = sample_at(r, &g, (hs - 5.0).max(0.0));
                let qb = sample_at(r, &g, (hs + 5.0).min(g.len - 0.001));
                let grade = (((qb.z - qa.z) / (qb.s - qa.s).max(1.0)) * 100.0).round() as i64;
                labels.push(StripLabel {
                    x: PL as f32,
                    y: 26.0,
                    text: format!("{:.0}{unit_m} · Z {:.1}{unit_m} · {grade:+}%", hs, q.z),
                    color: rgba(203, 213, 225, 0.9),
                    align_right: false,
                    align_center: false,
                });
            }
        }

        let _ = mod_f64;
        (s.view_box(w as f32, h as f32), labels, readout)
    }
}
