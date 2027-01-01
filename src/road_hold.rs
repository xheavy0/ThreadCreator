//! How objects hold on to roads: what stands on a road stays on it while it is moved, goes over to
//! the next road of about the same height, stops at the edge and only comes loose far away from it.

use crate::catalog::{feat_def, item_def};
use crate::mesh3d::Scene3D;
use crate::road_geo::{
    has_feat, inside_road, near_road, r2, r4, sample_at, surf_z, wrap_deg, NearRoad, RoadGeo,
};
use crate::road_ops::{item_pos, GeoCache};
use crate::track::{Road, TrackDoc, TrackItem};
use std::rc::Rc;

/// A turn sign stands this far behind the edge of the road.
const BEHIND: f64 = 1.0;
/// A mouse has to pull an object this far past the edge before it comes loose.
pub const LOOSE_PULL: f64 = 30.0;
/// The same for typed numbers and MCP.
pub const LOOSE_TYPED: f64 = 6.0;
/// Roads farther above or below than this are another level.
const LEVEL: f64 = 8.0;

fn group_of(t: &str) -> &'static str {
    item_def(t).map(|d| d.group).unwrap_or("")
}
fn is_sign(t: &str) -> bool {
    group_of(t) == "sign"
}
fn is_spawn(t: &str) -> bool {
    matches!(t, "spawn" | "sprace" | "sparena" | "spworld" | "spchal")
}
fn is_build(t: &str) -> bool {
    t == "blockout"
}
/// Start and finish always stand on the middle line.
fn on_middle(t: &str) -> bool {
    matches!(t, "start" | "finish")
}
/// Objects that belong on a road and take hold of it.
pub fn for_road(t: &str) -> bool {
    t != "note" && (matches!(group_of(t), "trap" | "prize" | "race" | "jump" | "sign") || is_spawn(t))
}
/// Traps and prizes carry the switch "attached to the road".
pub fn has_tie(t: &str) -> bool {
    matches!(group_of(t), "trap" | "prize")
}

fn can_hold(r: &Road) -> bool {
    !r.is_wet() && !r.is_ball() && !r.is_hidden()
}

/// Width of the verge beside the road at `s`, on the side `o` (+1 left, -1 right).
fn verge_widths(r: &Road, g: &RoadGeo, s: f64, o: f64) -> Vec<f64> {
    r.feats
        .iter()
        .filter(|f| f.t == "verge" && has_feat(r, g, f, s))
        .filter(|f| match f.sd.as_deref() {
            Some("left") => o > 0.0,
            Some("right") => o < 0.0,
            _ => true,
        })
        .map(|f| f.w.unwrap_or_else(|| feat_def("verge").map_or(12.0, |d| d.default_w)))
        .collect()
}

pub fn sign_rot(side: f64) -> f64 {
    if side < 0.0 { -68.0 } else { 68.0 }
}

/// Behind the edge of the road or of its verge, whichever is nearer to `side`.
pub fn sign_side(r: &Road, g: &RoadGeo, s: f64, side: f64) -> f64 {
    let o = if side < 0.0 { -1.0 } else { 1.0 };
    let w = sample_at(r, g, s).w * 0.5;
    let mut e = w;
    for v in verge_widths(r, g, s, o) {
        if (side.abs() - w - v - BEHIND).abs() < (side.abs() - e - BEHIND).abs() {
            e = w + v;
        }
    }
    r4(o * (e + BEHIND))
}

/// Like `near_road`, but only looks along the road within `win.1` metres of `win.0`.
pub fn near_in(r: &Road, g: &RoadGeo, x: f64, y: f64, win: (f64, f64)) -> Option<NearRoad> {
    let mut best: Option<(f64, usize, f64)> = None;
    for i in 0..g.n.saturating_sub(1) {
        let mid = (g.s[i] + g.s[i + 1]) * 0.5;
        let mut away = (mid - win.0).abs();
        if r.closed {
            away = away.min(g.len - away);
        }
        if away > win.1 {
            continue;
        }
        let (vx, vy) = (g.x[i + 1] - g.x[i], g.y[i + 1] - g.y[i]);
        let l2 = vx * vx + vy * vy;
        let t = if l2 > 1e-12 { (((x - g.x[i]) * vx + (y - g.y[i]) * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let d = (x - g.x[i] - vx * t).hypot(y - g.y[i] - vy * t);
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, i, t));
        }
    }
    let (d, i, t) = best?;
    let p = sample_at(r, g, g.s[i] + (g.s[i + 1] - g.s[i]) * t);
    let side = (y - p.y) * p.a.cos() - (x - p.x) * p.a.sin();
    Some(NearRoad { road_id: r.id, s: p.s, d, side, w: p.w, x: p.x, y: p.y })
}

/// The exact place on the road that belongs to x, y, and how far x, y lies past the end of the road.
fn foot(r: &Road, g: &RoadGeo, x: f64, y: f64, win: Option<(f64, f64)>) -> Option<(NearRoad, f64)> {
    let raw = match win {
        Some(w) => near_in(r, g, x, y, w)?,
        None => near_road(r, g, x, y, 1e9)?,
    };
    let mut q = raw;
    let (mut v, mut best) = (raw.s, f64::MAX);
    for k in 0..14 {
        let p = sample_at(r, g, v);
        let (s, c) = p.a.sin_cos();
        let l = (x - p.x) * c + (y - p.y) * s;
        if l.abs() < best {
            best = l.abs();
            q.s = p.s;
            q.side = (y - p.y) * c - (x - p.x) * s;
            q.d = q.side.abs();
            q.w = p.w;
        }
        let w = v + if k < 4 { l } else { l / 3.0 };
        v = if r.closed { w.rem_euclid(g.len) } else { w.clamp(0.0, g.len) };
    }
    // Inside a sharp bend the steps may jump about: then the corner is good enough.
    if best > 0.6 && (r.closed || (raw.s > 0.01 && raw.s < g.len - 0.01)) {
        return Some((raw, 0.0));
    }
    Some((q, best))
}

/// Looks at one document; `doc` is never changed here.
pub struct Holder<'a> {
    pub doc: &'a TrackDoc,
    pub scene: &'a Scene3D,
    pub cache: &'a mut GeoCache,
}

impl Holder<'_> {
    fn geo(&mut self, r: &Road) -> Rc<RoadGeo> {
        self.cache.get_rc(r)
    }

    /// The highest filled square under x, y: (road, height).
    fn deck(&mut self, x: f64, y: f64) -> Option<(u64, f64)> {
        let doc = self.doc;
        let mut best: Option<(u64, f64)> = None;
        for r in doc.roads.iter().filter(|r| r.is_full() && can_hold(r)) {
            let g = self.geo(r);
            if inside_road(r, &g, x, y) {
                let z = near_road(r, &g, x, y, 1e9).map_or(0.0, |q| sample_at(r, &g, q.s).z);
                if best.is_none_or(|b| z > b.1) {
                    best = Some((r.id, z));
                }
            }
        }
        best
    }

    /// Of several roads above one another the one nearest to the level `z`.
    fn at_level(&mut self, x: f64, y: f64, z: f64, reach: f64, skip: Option<u64>, squares: bool) -> Option<(f64, NearRoad)> {
        let doc = self.doc;
        let mut best: Option<(f64, NearRoad)> = None;
        for r in doc.roads.iter().filter(|r| can_hold(r) && Some(r.id) != skip && (squares || !r.is_full())) {
            let g = self.geo(r);
            let Some(q) = near_road(r, &g, x, y, 250.0) else { continue };
            if q.d >= q.w * 0.5 + reach {
                continue;
            }
            let h = (surf_z(r, &g, q.s, q.side) - z).abs() + if r.kind == "field" { 5.0 } else { 0.0 };
            if best.is_none_or(|b| h < b.0) {
                best = Some((h, q));
            }
        }
        best
    }

    /// The road a turn sign takes hold of: the one whose edge is nearest.
    fn sign_road(&mut self, x: f64, y: f64) -> Option<NearRoad> {
        let doc = self.doc;
        let mut best: Option<(f64, NearRoad)> = None;
        for r in doc.roads.iter().filter(|r| can_hold(r) && !r.is_full()) {
            let g = self.geo(r);
            let Some(q) = near_road(r, &g, x, y, 250.0) else { continue };
            let e = (q.d - (sign_side(r, &g, q.s, q.side).abs() - BEHIND)).abs();
            if (q.d < q.w * 0.5 || e < 10.0) && best.is_none_or(|b| e < b.0) {
                best = Some((e, q));
            }
        }
        best.map(|b| b.1)
    }

    /// The road an object that has none takes hold of at x, y.
    fn under(&mut self, t: &str, x: f64, y: f64, z: f64, reach: f64) -> Option<NearRoad> {
        if is_sign(t) {
            return self.sign_road(x, y);
        }
        if is_build(t) {
            return self.at_level(x, y, z, 0.0, None, false).filter(|q| q.0 < LEVEL).map(|q| q.1);
        }
        if !for_road(t) {
            return None;
        }
        let squares = !is_spawn(t);
        self.at_level(x, y, z, 0.0, None, squares)
            .or_else(|| self.at_level(x, y, z, reach, None, squares))
            .map(|q| q.1)
    }

    /// Where an object that stands on a road ends up when it is moved to x, y. None: it comes loose.
    fn ride(&mut self, it: &TrackItem, x: f64, y: f64, far: f64) -> Option<NearRoad> {
        let doc = self.doc;
        let own = doc.road(it.r?)?;
        let g = self.geo(own);
        let (s0, side0) = (it.s.unwrap_or(0.0), it.side.unwrap_or(0.0));
        let (px, py, _) = item_pos(doc, self.cache, it);
        let z0 = surf_z(own, &g, s0, side0);
        let sign = is_sign(&it.t);
        // The verge counts as road, and what already stood farther out may stay there.
        let edge = |q: &NearRoad| {
            if sign {
                return sign_side(own, &g, q.s, q.side).abs();
            }
            let o = if q.side < 0.0 { -1.0 } else { 1.0 };
            (q.w * 0.5 + verge_widths(own, &g, q.s, o).into_iter().fold(0.0, f64::max)).max(side0.abs())
        };
        let own_at = |win: Option<(f64, f64)>| {
            foot(own, &g, x, y, win).map(|(q, past)| {
                let e = edge(&q);
                (q, e, (q.d - e).max(0.0).hypot(if past > 0.6 { past } else { 0.0 }))
            })
        };
        let mut a = own_at(Some((s0, (x - px).hypot(y - py) * 2.0 + 40.0)));
        if a.as_ref().is_none_or(|q| q.2 > 0.0) {
            if let Some(q) = own_at(None) {
                let same_level = (surf_z(own, &g, q.0.s, 0.0) - z0).abs() < LEVEL;
                if same_level && a.as_ref().is_none_or(|a| q.2 < a.2) {
                    a = Some(q);
                }
            }
        }
        if let Some(q) = a.as_ref().filter(|q| q.2 == 0.0) {
            return Some(q.0);
        }
        if let Some((_, q)) = self.at_level(x, y, z0, 0.0, Some(own.id), true).filter(|q| q.0 < LEVEL) {
            return Some(q);
        }
        // The middle of a square is as good as a road, but it has no place along one.
        if self.deck(x, y).is_some_and(|d| (d.1 - z0).abs() < LEVEL) {
            return None;
        }
        let (mut q, e, out) = a?;
        if out > far {
            return None;
        }
        q.side = q.side.clamp(-e, e);
        q.d = q.side.abs();
        Some(q)
    }

    fn attach(&mut self, it: &mut TrackItem, q: &NearRoad) {
        let doc = self.doc;
        let Some(r) = doc.road(q.road_id) else { return };
        let g = self.geo(r);
        let fresh = it.r.is_none();
        let was = if fresh { 0.0 } else { it.side.unwrap_or(0.0) };
        if fresh {
            // The heading in the world stays as it was; only signs turn to the driver.
            it.rot = r2(wrap_deg(it.rot - sample_at(r, &g, q.s).a.to_degrees()));
        }
        it.r = Some(q.road_id);
        it.s = Some(r2(q.s.clamp(0.0, g.len)));
        it.side = Some(if on_middle(&it.t) { 0.0 } else { r2(q.side) });
        if is_sign(&it.t) {
            if was * q.side <= 0.0 {
                it.rot = if fresh { sign_rot(q.side) } else { -it.rot };
            }
            it.side = Some(sign_side(r, &g, q.s, q.side));
        }
    }

    /// Takes the object off its road without moving or turning it.
    fn loosen(&mut self, it: &mut TrackItem) {
        if it.r.is_some() {
            let (x, y, a) = item_pos(self.doc, self.cache, it);
            it.x = r2(x);
            it.y = r2(y);
            it.rot = r2(wrap_deg(a.to_degrees()));
            it.r = None;
            it.s = None;
            it.side = None;
        }
    }

    /// Keeps the height `z` in the world.
    fn keep_z(&mut self, it: &mut TrackItem, z: f64) {
        let base = self.scene.base_item_z(self.doc, self.cache, it);
        let v = r2(z - base);
        it.z_off = (v.abs() >= 0.02).then_some(v);
    }

    /// Attached: on a road, or standing on a square without being set free.
    pub fn tied(&mut self, it: &TrackItem) -> bool {
        it.r.is_some() || (it.free != Some(true) && self.deck(it.x, it.y).is_some())
    }

    /// A tied object pulled over the rim of a square stops at the rim.
    fn rim(&mut self, it: &TrackItem, x: f64, y: f64) -> Option<[f64; 2]> {
        let (id, _) = self.deck(it.x, it.y)?;
        let doc = self.doc;
        let r = doc.road(id)?;
        let g = self.geo(r);
        let q = near_road(r, &g, x, y, 1e9)?;
        let p = sample_at(r, &g, q.s);
        let l = (it.x - p.x).hypot(it.y - p.y).max(1e-6);
        (0..40)
            .map(|k| {
                let t = (k as f64 * 0.5 / l).min(1.0);
                [r2(p.x + (it.x - p.x) * t), r2(p.y + (it.y - p.y) * t)]
            })
            .find(|p| inside_road(r, &g, p[0], p[1]))
    }

    /// The object `it` moved to x, y. `it` is the state before the move, so a whole drag can be
    /// computed from its start again and again.
    pub fn moved(&mut self, it: &TrackItem, x: f64, y: f64, far: f64) -> TrackItem {
        let mut out = it.clone();
        let tie = has_tie(&it.t);
        let z = self.scene.item_z(self.doc, self.cache, it);
        if tie && !self.tied(it) {
            out.x = r2(x);
            out.y = r2(y);
            if it.free == Some(true) && it.z_off.is_some() {
                let low = z < self.scene.ground_at(it.x, it.y) - 0.1;
                let floor = if low { z } else { z.max(self.scene.ground_at(x, y)) };
                self.keep_z(&mut out, floor);
            }
            return out;
        }
        let on_road = it.r.is_some_and(|r| self.doc.road(r).is_some());
        let mut q = if on_road { self.ride(it, x, y, far) } else { None };
        if q.is_none() {
            q = self.under(&it.t, x, y, z, 4.0);
        }
        if q.is_none() && tie && on_road && self.deck(x, y).is_none() {
            q = self.ride(it, x, y, f64::MAX);
        }
        if let Some(q) = q {
            self.attach(&mut out, &q);
            return out;
        }
        self.loosen(&mut out);
        let (mut x, mut y) = (x, y);
        let deck = self.deck(x, y);
        if tie && deck.is_none() {
            let p = self.rim(it, x, y).unwrap_or([it.x, it.y]);
            (x, y) = (p[0], p[1]);
        }
        out.x = r2(x);
        out.y = r2(y);
        // From a road onto a square: the square carries it, not the ground below.
        if on_road {
            if let Some((_, dz)) = deck {
                self.keep_z(&mut out, dz + it.z_off.unwrap_or(0.0));
            }
        }
        out
    }

    /// A new object on the road under it. `heading`: its rotation is a heading in the world that
    /// has to stay; otherwise it looks along the road.
    pub fn placed(&mut self, mut it: TrackItem, z: f64, heading: bool) -> TrackItem {
        let doc = self.doc;
        let reach = if on_middle(&it.t) || it.t == "kick" { 24.0 } else { 6.0 };
        let Some(q) = self.under(&it.t, it.x, it.y, z, reach) else { return it };
        let Some(r) = doc.road(q.road_id) else { return it };
        let g = self.geo(r);
        if !is_sign(&it.t) && (surf_z(r, &g, q.s, q.side) - z).abs() > LEVEL {
            return it;
        }
        let rot = it.rot;
        self.attach(&mut it, &q);
        if heading {
            it.rot = r2(wrap_deg(rot - sample_at(r, &g, q.s).a.to_degrees()));
        } else if !is_sign(&it.t) {
            it.rot = 0.0;
        }
        it
    }

    /// Switches the tie to the road. None: there is no road to hold on to.
    pub fn tie(&mut self, it: &TrackItem, on: bool) -> Option<TrackItem> {
        let mut out = it.clone();
        let z = self.scene.item_z(self.doc, self.cache, it);
        if !on {
            self.loosen(&mut out);
            out.free = Some(true);
            self.keep_z(&mut out, z);
            return Some(out);
        }
        out.free = None;
        if it.r.is_some() {
            return Some(out);
        }
        let (x, y) = (it.x, it.y);
        let mut q = self.under(&it.t, x, y, z, 4.0);
        if q.is_none() && self.deck(x, y).is_some_and(|d| (d.1 - z).abs() < LEVEL) {
            return Some(out);
        }
        if q.is_none() {
            let doc = self.doc;
            for r in doc.roads.iter().filter(|r| can_hold(r)) {
                let g = self.geo(r);
                if let Some(n) = near_road(r, &g, x, y, 1e9) {
                    if q.as_ref().is_none_or(|b| n.d - n.w * 0.5 < b.d - b.w * 0.5) {
                        q = Some(n);
                    }
                }
            }
        }
        let mut q = q?;
        q.side = q.side.clamp(-q.w * 0.5, q.w * 0.5);
        out.z_off = None;
        self.attach(&mut out, &q);
        Some(out)
    }
}

/// The race comes from the other side now: turn signs look there and point the other way.
pub fn flip_signs(doc: &mut TrackDoc, road_id: u64) {
    for it in doc.items.iter_mut().filter(|i| i.r == Some(road_id) && is_sign(&i.t)) {
        it.rot = r2(-wrap_deg(it.rot + 180.0));
        it.t = if it.t == "turnl" { "turnr" } else { "turnl" }.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road_draw::blank_road;

    fn straight(id: u64, y: f64, z: f64, w: f64) -> Road {
        let pts = (0..=20).map(|i| vec![i as f64 * 10.0, y, z, w]).collect();
        blank_road(id, format!("R{id}"), "asphalt", pts)
    }
    fn doc_of(roads: Vec<Road>) -> TrackDoc {
        let mut d = TrackDoc::blank("t", "race");
        d.roads = roads;
        d.items.clear();
        d
    }
    fn on(d: &TrackDoc, f: impl FnOnce(&mut Holder) -> TrackItem) -> TrackItem {
        f(&mut Holder { doc: d, scene: &Scene3D::new(), cache: &mut GeoCache::default() })
    }
    fn at(d: &TrackDoc, it: &TrackItem) -> (f64, f64) {
        let p = item_pos(d, &mut GeoCache::default(), it);
        (p.0, p.1)
    }
    fn near(a: (f64, f64), x: f64, y: f64) {
        assert!((a.0 - x).abs() < 0.1 && (a.1 - y).abs() < 0.1, "{a:?} is not at {x}, {y}");
    }
    fn put(d: &TrackDoc, t: &str, x: f64, y: f64, z: f64) -> TrackItem {
        on(d, |h| h.placed(TrackItem::new(900, t, x, y), z, false))
    }

    #[test]
    fn trap_stays_on_its_road() {
        let d = doc_of(vec![straight(1, 0.0, 12.0, 20.0)]);
        let saw = put(&d, "saw", 50.0, 3.0, 12.0);
        assert_eq!(saw.r, Some(1));
        // Along the road, past the edge (it stops there), and very far away.
        let a = on(&d, |h| h.moved(&saw, 120.0, -4.0, LOOSE_PULL));
        assert_eq!(a.r, Some(1));
        near(at(&d, &a), 120.0, -4.0);
        let b = on(&d, |h| h.moved(&saw, 120.0, 25.0, LOOSE_PULL));
        near(at(&d, &b), 120.0, 10.0);
        let c = on(&d, |h| h.moved(&saw, 120.0, 400.0, LOOSE_PULL));
        assert_eq!(c.r, Some(1), "a tied trap never leaves the road");
    }

    #[test]
    fn free_trap_goes_anywhere_and_keeps_its_height() {
        let d = doc_of(vec![straight(1, 0.0, 12.0, 20.0)]);
        let saw = put(&d, "saw", 50.0, 3.0, 12.0);
        let free = on(&d, |h| h.tie(&saw, false).unwrap());
        assert_eq!((free.r, free.free), (None, Some(true)));
        near(at(&d, &free), 50.0, 3.0);
        let scene = Scene3D::new();
        let z = scene.item_z(&d, &mut GeoCache::default(), &free);
        assert!((z - 12.0).abs() < 0.1, "{z}");
        let far = on(&d, |h| h.moved(&free, 50.0, 300.0, LOOSE_PULL));
        near(at(&d, &far), 50.0, 300.0);
        assert!((scene.item_z(&d, &mut GeoCache::default(), &far) - 12.0).abs() < 0.1);
        let back = on(&d, |h| h.tie(&far, true).unwrap());
        assert_eq!((back.r, back.free), (Some(1), None));
    }

    #[test]
    fn kicker_comes_loose_only_far_away() {
        let d = doc_of(vec![straight(1, 0.0, 0.0, 20.0)]);
        let k = put(&d, "kick", 50.0, 0.0, 0.0);
        assert_eq!(on(&d, |h| h.moved(&k, 60.0, 35.0, LOOSE_PULL)).r, Some(1));
        assert_eq!(on(&d, |h| h.moved(&k, 60.0, 45.0, LOOSE_PULL)).r, None);
        assert_eq!(on(&d, |h| h.moved(&k, 60.0, 18.0, LOOSE_TYPED)).r, None);
    }

    #[test]
    fn goes_over_to_a_road_of_the_same_height_only() {
        let d = doc_of(vec![straight(1, 0.0, 0.0, 20.0), straight(2, 40.0, 2.0, 20.0), straight(3, -40.0, 30.0, 20.0)]);
        let saw = put(&d, "saw", 50.0, 0.0, 0.0);
        assert_eq!(on(&d, |h| h.moved(&saw, 50.0, 40.0, LOOSE_PULL)).r, Some(2));
        assert_eq!(on(&d, |h| h.moved(&saw, 50.0, -40.0, LOOSE_PULL)).r, Some(1));
    }

    #[test]
    fn turn_sign_stands_behind_the_edge_and_faces_the_driver() {
        let d = doc_of(vec![straight(1, 0.0, 0.0, 20.0)]);
        let s = put(&d, "turnl", 50.0, 14.0, 0.0);
        assert_eq!((s.r, s.side, s.rot), (Some(1), Some(11.0), 68.0));
        let o = on(&d, |h| h.moved(&s, 80.0, -6.0, LOOSE_PULL));
        assert_eq!((o.side, o.rot), (Some(-11.0), -68.0));
    }

    #[test]
    fn road_far_above_does_not_catch_what_lies_below() {
        let d = doc_of(vec![straight(1, 0.0, 30.0, 20.0)]);
        assert_eq!(put(&d, "mine", 50.0, 0.0, 0.0).r, None);
    }

    #[test]
    fn reversed_road_keeps_its_things_in_place() {
        for closed in [false, true] {
            let mut r = straight(1, 0.0, 0.0, 20.0);
            if closed {
                r.pts = crate::road_draw::ring_points([0.0, 0.0], 80.0, 0.0, 20.0);
                r.closed = true;
            }
            let mut d = doc_of(vec![r]);
            let (x, y) = if closed { (0.0, 84.0) } else { (50.0, 4.0) };
            let saw = put(&d, "saw", x, y, 0.0);
            let was = at(&d, &saw);
            d.items.push(saw);
            assert!(crate::road_ops::reverse_road(&mut d, &mut GeoCache::default(), 1));
            let now = at(&d, &d.items[0]);
            assert!((was.0 - now.0).abs() < 0.3 && (was.1 - now.1).abs() < 0.3, "{was:?} {now:?}");
        }
    }

    #[test]
    fn free_survives_saving_and_comes_from_raceedit() {
        let raw = r#"{"name":"m","roads":[],"items":[{"id":1,"t":"saw","x":1,"y":2,"size":6,"free":1,"z":3}]}"#;
        let (norm, _) = crate::track::validate_and_normalize(raw).unwrap();
        let (d, _) = TrackDoc::from_json_str(&norm).unwrap();
        assert_eq!((d.items[0].free, d.items[0].z_off), (Some(true), Some(3.0)));
    }
}
