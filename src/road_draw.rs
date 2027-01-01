//! Drawing helpers of the road tools: ends that find other roads, roads that become one, pieces set
//! along a road, the eraser circle, the way of the ball and copies of whole roads.

use crate::catalog::feat_def;
use crate::road_geo::{
    build_geo, feat_len, inside_road, lerp_arr, mod_f64, near_road, r2, r4, resample_road,
    sample_at, ss, wrap_a, RoadGeo, STEP, SUB,
};
use crate::road_ops::{
    drop_points, edge_at, find_welds, grab_points, grip_road, hold_center_set, is_end_place,
    item_pos, join_roads, keep_places, last_pt, move_grabbed_by, point_pos, recenter_road, set_edges,
    EdgeTarget, GeoCache, ObjRef, Place, PointSide,
};
use crate::track::{Road, RoadFeat, TrackDoc};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{PI, TAU};

pub fn blank_road(id: u64, name: String, kind: &str, pts: Vec<Vec<f64>>) -> Road {
    Road {
        id,
        name,
        kind: kind.to_string(),
        closed: false,
        fill: None,
        cond: None,
        pts,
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
        extra: Default::default(),
    }
}

fn hyp(a: f64, b: f64) -> f64 {
    a.hypot(b)
}
fn dir(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[1] - a[1]).atan2(b[0] - a[0])
}
fn end_index(r: &Road, end: usize) -> usize {
    if end == 1 { r.pts.len() - 1 } else { 0 }
}

/* ---- Roads of straight pieces with exact turns ---- */

/// A road drawn corner by corner.
#[derive(Debug, Clone, Default)]
pub struct Poly {
    pub v: Vec<[f64; 2]>,
    /// It goes on from the end of this road: (road, end).
    pub ext: Option<(u64, usize)>,
    /// Direction the road already has where the first piece begins.
    pub a0: Option<f64>,
}

pub struct NextVertex {
    pub p: [f64; 2],
    pub close: bool,
    pub len: f64,
    pub turn: Option<f64>,
}

impl Poly {
    /// The next corner for a cursor at x, y: the turn goes by `step_deg`, the length by whole metres.
    pub fn next(&self, x: f64, y: f64, step_deg: f64, free: bool, close_d: f64) -> Option<NextVertex> {
        let l = *self.v.last()?;
        let before = if self.v.len() > 1 { Some(dir(self.v[self.v.len() - 2], l)) } else { self.a0 };
        if self.ext.is_none() && self.v.len() > 2 && hyp(self.v[0][0] - x, self.v[0][1] - y) < close_d {
            return Some(NextVertex { p: self.v[0], close: true, len: 0.0, turn: None });
        }
        let mut a = (y - l[1]).atan2(x - l[0]);
        let mut d = hyp(x - l[0], y - l[1]);
        if !free {
            let b = before.unwrap_or(0.0);
            let st = step_deg.max(1.0).to_radians();
            let e = b + (wrap_a(a - b) / st).round() * st;
            d *= (a - e).cos().max(0.2);
            a = e;
        }
        d = d.round().max(1.0);
        Some(NextVertex {
            p: [l[0] + a.cos() * d, l[1] + a.sin() * d],
            close: false,
            len: d,
            turn: before.map(|b| wrap_a(a - b).to_degrees()),
        })
    }
}

/// An exact circle.
pub fn ring_points(c: [f64; 2], rad: f64, z: f64, w: f64) -> Vec<Vec<f64>> {
    let n = ((TAU * rad / STEP).round() as usize).max(6);
    (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            vec![r4(c[0] + rad * a.cos()), r4(c[1] + rad * a.sin()), r4(z), r4(w)]
        })
        .collect()
}

/// The way of the ball from Spawner to Ender: straight, with a point every 5 m to bend it by.
pub fn ball_way(id: u64, name: String, a: [f64; 2], b: [f64; 2], mut top: impl FnMut(f64, f64) -> f64) -> Option<Road> {
    if hyp(a[0] - b[0], a[1] - b[1]) < 8.0 {
        return None;
    }
    let pts = [a, b].iter().map(|p| vec![r2(p[0]), r2(p[1]), 0.0, 3.0]).collect();
    let mut r = blank_road(id, name, "ball", pts);
    r.step = Some(5);
    r.every = Some(3.0);
    r.speed = Some(50.0);
    resample_road(&mut r, 5.0);
    for p in &mut r.pts {
        p[2] = r4(top(p[0], p[1]));
    }
    Some(r)
}

/* ---- Ends ---- */

/// The open end of a road near x, y from which drawing goes on.
pub fn end_near(doc: &TrackDoc, x: f64, y: f64, reach: f64, kind: &str) -> Option<(u64, usize)> {
    let class = |k: &str| match k {
        "field" | "river" | "rail" | "ball" => k.to_string(),
        _ => "road".to_string(),
    };
    let mut best: Option<(f64, (u64, usize))> = None;
    for r in doc.roads.iter().filter(|r| !r.closed && !r.is_ball() && !r.is_hidden() && !r.is_locked()) {
        if class(&r.kind) != class(kind) {
            continue;
        }
        for end in [0, 1] {
            let Some(p) = last_pt(r, end) else { continue };
            let d = hyp(p[0] - x, p[1] - y);
            if d < reach && best.is_none_or(|b| d < b.0) {
                best = Some((d, (r.id, end)));
            }
        }
    }
    best.map(|b| b.1)
}

/// Makes a road longer at one end; `add` goes outwards from the end.
pub fn extend_end(doc: &mut TrackDoc, cache: &mut GeoCache, id: u64, end: usize, mut add: Vec<Vec<f64>>) {
    let Some(r) = doc.road_mut(id) else { return };
    if add.is_empty() {
        return;
    }
    if end == 1 {
        r.e1 = None;
    } else {
        r.e0 = None;
    }
    let old: Vec<(Vec<f64>, Option<usize>)> = r.pts.iter().cloned().enumerate().map(|(i, p)| (p, Some(i))).collect();
    let mut nw = Vec::with_capacity(old.len() + add.len());
    if end == 1 {
        nw.extend(old);
        nw.extend(add.into_iter().map(|p| (p, None)));
    } else {
        add.reverse();
        nw.extend(add.into_iter().map(|p| (p, None)));
        nw.extend(old);
    }
    keep_places(doc, id, nw);
    cache.invalidate(id);
}

/// An end that comes near a road goes onto its middle line. Gives back the height found there.
pub fn snap_end(doc: &mut TrackDoc, cache: &mut GeoCache, id: u64, end: usize) -> Option<f64> {
    let p = last_pt(doc.road(id)?, end)?.clone();
    let mut best: Option<(f64, [f64; 3], bool)> = None;
    for o in doc.roads.iter().filter(|o| o.id != id && !o.is_wet() && !o.is_ball() && !o.is_hidden()) {
        let g = cache.get_rc(o);
        let inner = inside_road(o, &g, p[0], p[1]);
        let Some(q) = near_road(o, &g, p[0], p[1], if inner { 1e9 } else { o.pts[0][3] * 0.5 + 60.0 }) else { continue };
        if !inner && q.d >= q.w * 0.5 + 8.0 {
            continue;
        }
        let d = if inner { 0.0 } else { q.d };
        if best.is_none_or(|b| d < b.0) {
            let c = sample_at(o, &g, q.s);
            best = Some((d, [c.x, c.y, c.z], inner));
        }
    }
    let (_, c, inner) = best?;
    let r = doc.road_mut(id)?;
    let n = r.pts.len();
    let i = end_index(r, end);
    r.pts[i][2] = r4(c[2]);
    if !inner {
        r.pts[i][0] = r4(c[0]);
        r.pts[i][1] = r4(c[1]);
        if n > 3 {
            let (k, a) = if end == 1 { (n - 2, n - 3) } else { (1, 2) };
            let (ax, ay) = (r.pts[a][0], r.pts[a][1]);
            r.pts[k][0] = r4((c[0] + ax) * 0.5);
            r.pts[k][1] = r4((c[1] + ay) * 0.5);
        }
    }
    cache.invalidate(id);
    Some(c[2])
}

/// Two ends of the same kind and width that lie together and look at each other become one road.
/// `was`: where the ends stood before they were moved (empty for a road just drawn).
pub fn unite_ends(
    doc: &mut TrackDoc,
    cache: &mut GeoCache,
    ends: &[(u64, usize)],
    was: &HashMap<(u64, usize), [f64; 2]>,
) -> Option<u64> {
    let last = |r: &Road, g: &RoadGeo, e: usize| -> ([f64; 4], [f64; 2]) {
        let p = &r.pts[end_index(r, e)];
        let b = sample_at(r, g, if e == 1 { (g.len - 15.0).max(0.0) } else { 15.0_f64.min(g.len) });
        let l = hyp(p[0] - b.x, p[1] - b.y).max(0.01);
        ([p[0], p[1], p[2], p[3]], [(p[0] - b.x) / l, (p[1] - b.y) / l])
    };
    let mut best: Option<(f64, (u64, usize), (u64, usize), f64)> = None;
    for &(id, e) in ends {
        let Some(r) = doc.road(id) else { continue };
        if r.closed || r.is_ball() || r.kind == "field" || r.pts.len() < 2 {
            continue;
        }
        let g = cache.get_rc(r);
        let (p, dp) = last(r, &g, e);
        for o in doc.roads.iter().filter(|o| !o.closed && o.kind == r.kind && o.cond == r.cond && !o.is_hidden() && !o.is_locked() && o.pts.len() >= 2) {
            let og = cache.get_rc(o);
            for f in [0, 1] {
                if o.id == id && (f == e || r.is_wet() || g.len <= 100.0) {
                    continue;
                }
                let (q, dq) = last(o, &og, f);
                if (p[3] - q[3]).abs() > 0.6 || dp[0] * dq[0] + dp[1] * dq[1] > -0.26 {
                    continue;
                }
                let (vx, vy) = (p[0] - q[0], p[1] - q[1]);
                let (along, across) = (vx * dq[0] + vy * dq[1], (vx * dq[1] - vy * dq[0]).abs());
                let t = (p[3] * 0.5).clamp(6.0, 12.0);
                let d = hyp(vx, vy);
                if across > t || along > t || along < if o.id == id { -t } else { -25.0 } {
                    continue;
                }
                if let Some(a) = was.get(&(id, e)) {
                    // Only what was brought together joins, not what always lay like this.
                    let b = was.get(&(o.id, f)).copied().unwrap_or([q[0], q[1]]);
                    if d > hyp(a[0] - b[0], a[1] - b[1]) - 0.01 {
                        continue;
                    }
                }
                // A third road there makes it a crossing.
                let crossing = doc.roads.iter().any(|c| {
                    c.id != id && c.id != o.id && !c.is_soft() && {
                        let cg = cache.get_rc(c);
                        near_road(c, &cg, q[0], q[1], 40.0)
                            .is_some_and(|n| n.d < n.w * 0.5 && (sample_at(c, &cg, n.s).z - q[2]).abs() < 3.0)
                    }
                });
                if !crossing && best.is_none_or(|b| d < b.0) {
                    best = Some((d, (id, e), (o.id, f), q[2] - p[2]));
                }
            }
        }
    }
    let (_, (id, e), (oid, f), dz) = best?;
    if dz.abs() > 3.0 {
        return None;
    }
    let (q, dq) = {
        let o = doc.road(oid)?;
        let og = cache.get_rc(o);
        last(o, &og, f)
    };
    let r = doc.road(id)?;
    let n = r.pts.len();
    let at = |k: usize| if e == 1 { n - 1 - k } else { k };
    let gap = r.step.map_or(STEP, |s| s as f64) * 0.5;
    if id == oid {
        // The same road: its end lies on its beginning, one point for both.
        let i = at(0);
        let (x, y) = ((r.pts[i][0] + q[0]) * 0.5, (r.pts[i][1] + q[1]) * 0.5);
        let j = end_index(r, f);
        let z = (r.pts[i][2] + r.pts[j][2]) * 0.5;
        let r = doc.road_mut(id)?;
        for k in [i, j] {
            r.pts[k][0] = r4(x);
            r.pts[k][1] = r4(y);
            r.pts[k][2] = r4(z);
        }
        cache.invalidate(id);
        return join_roads(doc, cache, id, 1, id, 0);
    }
    // Points of the moved road past the other end, or right beside it, are not needed.
    let mut del = HashSet::new();
    for k in 0..n.saturating_sub(2) {
        let p = &r.pts[at(k)];
        if (p[0] - q[0]) * dq[0] + (p[1] - q[1]) * dq[1] < gap {
            del.insert(at(k));
        } else {
            break;
        }
    }
    if !del.is_empty() && !drop_points(doc, cache, id, &del) {
        return None;
    }
    if dz.abs() > 1e-6 {
        let r = doc.road_mut(id)?;
        let g = build_geo(r);
        for i in 0..r.pts.len() {
            let s = g.s[(i * SUB).min(g.n - 1)];
            let d = if e == 1 { g.len - s } else { s };
            r.pts[i][2] = r4(r.pts[i][2] + dz * (1.0 - ss((d / 60.0).min(1.0))));
        }
        cache.invalidate(id);
    }
    join_roads(doc, cache, oid, f, id, e)
}

/// Corners of a chosen end that stand near the edge of another road go exactly onto that edge.
pub fn cling_ends(doc: &mut TrackDoc, cache: &mut GeoCache, psel: &[Place], reach: f64, zsoft: f64) -> usize {
    let mut ends: Vec<(u64, usize)> = Vec::new();
    for q in psel {
        if doc.road(q.r).is_some_and(|r| !r.closed && !r.is_wet() && !r.is_ball()) && is_end_place(doc, *q) {
            let e = (q.r, (q.i > 0) as usize);
            if !ends.contains(&e) {
                ends.push(e);
            }
        }
    }
    let mut done = 0;
    for (id, e) in ends {
        let fam = doc.road(id).and_then(|r| r.fam);
        let look = |doc: &TrackDoc, cache: &mut GeoCache, ws: &[Vec<Place>]| -> Vec<EdgeTarget> {
            let Some(r) = doc.road(id) else { return Vec::new() };
            let g = cache.get_rc(r);
            let i = end_index(r, e);
            let c = point_pos(r, &g, i, PointSide::Center);
            let w = r.pts[i][3];
            let mut best: Option<(f64, Vec<EdgeTarget>)> = None;
            for b in doc.roads.iter() {
                if b.id == id || b.is_wet() || b.is_ball() || b.is_hidden() || (fam.is_some() && b.fam == fam) {
                    continue;
                }
                let bg = cache.get_rc(b);
                // Only where the end really stands at the edge, not where the road runs on into the other one.
                if edge_at(b, &bg, c[0], c[1], w * 0.6 + reach).is_none() {
                    continue;
                }
                let (mut sum, mut l, mut off_level) = (0.0, Vec::new(), false);
                for k in [PointSide::Left, PointSide::Right] {
                    let p = point_pos(r, &g, i, k);
                    let Some(h) = edge_at(b, &bg, p[0], p[1], reach) else {
                        sum += 100.0;
                        continue;
                    };
                    let dz = (h.p[2] - p[2]).abs();
                    off_level |= dz > 15.0;
                    sum += h.d + dz * 0.2;
                    if !ws.iter().flatten().any(|q| *q == Place { r: id, i, k }) {
                        l.push(EdgeTarget { i, k, x: h.p[0], y: h.p[1], z: Some(h.p[2]) });
                    }
                }
                // Both corners in one place would shut the road.
                let shut = l.len() == 2 && hyp(l[0].x - l[1].x, l[0].y - l[1].y) < w * 0.4;
                if !off_level && !l.is_empty() && !shut && best.as_ref().is_none_or(|b| sum < b.0) {
                    best = Some((sum, l));
                }
            }
            best.map_or(Vec::new(), |b| b.1)
        };
        let ws = find_welds(doc, cache);
        let mut l = look(doc, cache, &ws);
        if l.is_empty() {
            continue;
        }
        let height = |doc: &TrackDoc, cache: &mut GeoCache, q: &EdgeTarget| {
            doc.road(id).map_or([0.0; 3], |r| {
                let g = cache.get_rc(r);
                point_pos(r, &g, q.i, q.k)
            })
        };
        let dz = l.iter().map(|q| q.z.unwrap_or(0.0) - height(doc, cache, q)[2]).sum::<f64>() / l.len() as f64;
        if dz.abs() > 0.3 {
            // Another height: the road climbs there softly, not in one step.
            let t = [Place { r: id, i: l[0].i, k: PointSide::Center }];
            let grabs: Vec<_> = grab_points(doc, cache, &t, zsoft.max(dz.abs() * 8.0), 0.0, false)
                .into_iter()
                .filter(|m| m.road_id == id)
                .collect();
            move_grabbed_by(doc, cache, &grabs, 0.0, 0.0, dz);
            l = look(doc, cache, &ws);
        }
        let off = l.iter().any(|q| {
            let p = height(doc, cache, q);
            hyp(p[0] - q.x, p[1] - q.y) > 0.005 || (p[2] - q.z.unwrap_or(p[2])).abs() > 0.005
        });
        if off {
            let hold = hold_center_set(&ws, id);
            let i = l[0].i;
            if let Some(r) = doc.road_mut(id) {
                set_edges(r, &l);
            }
            recenter_road(doc, id, &[i], &hold);
            cache.invalidate(id);
            done += 1;
        } else if dz.abs() > 0.3 {
            done += 1;
        }
    }
    done
}

/* ---- Pieces set by pulling along the road ---- */

/// Height a piece adds at `s`; on a closed road a climb is given back evenly over the rest of the lap.
pub fn feat_lift(r: &Road, g: &RoadGeo, f: &RoadFeat, s: f64) -> f64 {
    let Some(d) = feat_def(&f.t) else { return 0.0 };
    let len = feat_len(r, g, f).max(1e-6);
    let u = if r.closed { mod_f64(s - f.a + 1e-6, g.len) } else { s - f.a };
    if d.bell != 0 {
        let t = u / len;
        return if t <= 0.0 || t >= 1.0 { 0.0 } else { d.bell as f64 * f.h * ss(t.min(1.0 - t) / 0.35) };
    }
    if d.step != 0 && u > 0.0 {
        let k = d.step as f64 * f.h;
        return if u < len {
            k * ss(u / len)
        } else if r.closed {
            k * (1.0 - (u - len) / (g.len - len).max(1.0))
        } else {
            k
        };
    }
    0.0
}

pub fn raise_by(r: &mut Road, f: &RoadFeat, sign: f64) {
    let g = build_geo(r);
    let l: Vec<f64> = (0..r.pts.len()).map(|i| feat_lift(r, &g, f, g.s[(i * SUB).min(g.n - 1)])).collect();
    for (p, v) in r.pts.iter_mut().zip(l) {
        p[2] = r4(p[2] + sign * v);
    }
}

/// A piece pulled along a road from `s0`; `cur` is how far it was pulled, also over the start of a closed road.
pub fn stretch_span(closed: bool, len: f64, s0: f64, cur: f64, default_d: f64) -> (f64, f64) {
    if cur.abs() < 6.0 {
        let d = default_d.min(if closed { len * 0.8 } else { len });
        if closed {
            let a = mod_f64(s0 - d * 0.5, len);
            return (r2(a), r2(mod_f64(a + d, len)));
        }
        let a = (s0 - d * 0.5).clamp(0.0, (len - d).max(0.0));
        return (r2(a), r2(a + d));
    }
    let (a, b) = (s0 + cur.min(0.0), s0 + cur.max(0.0));
    if closed { (r2(mod_f64(a, len)), r2(mod_f64(b, len))) } else { (r2(a.max(0.0)), r2(b.min(len))) }
}

/// Dips and humps begin and end at points of the road, otherwise their height would get lost between them.
pub fn snap_bell(r: &Road, g: &RoadGeo, f: &mut RoadFeat) {
    if feat_def(&f.t).is_none_or(|d| d.bell == 0) || r.pts.len() < 3 {
        return;
    }
    let d = g.len / if r.closed { r.pts.len() } else { r.pts.len() - 1 } as f64;
    f.a = (f.a / d).round() * d;
    f.b = (f.b / d).round() * d;
    if feat_len(r, g, f) < 2.0 * d {
        f.b = f.a + 2.0 * d;
    }
    if r.closed {
        f.a = mod_f64(f.a, g.len);
        f.b = mod_f64(f.b, g.len);
    } else if f.b > g.len {
        f.b = g.len;
        f.a = f.a.min(g.len - 2.0 * d).max(0.0);
    }
}

/// Adds a piece to a road and lifts the road by it.
pub fn add_feat(doc: &mut TrackDoc, cache: &mut GeoCache, road_id: u64, mut f: RoadFeat) -> bool {
    let Some(r) = doc.road_mut(road_id) else { return false };
    let g = build_geo(r);
    snap_bell(r, &g, &mut f);
    raise_by(r, &f, 1.0);
    r.feats.push(f);
    cache.invalidate(road_id);
    true
}

/// Changes the width between `a` and `b`, with 15 m of transition at both ends.
pub fn set_width(r: &mut Road, a: f64, b: f64, wid: f64) {
    let g = build_geo(r);
    let len = if r.closed { mod_f64(b - a, g.len) } else { b - a };
    for i in 0..r.pts.len() {
        let s = g.s[(i * SUB).min(g.n - 1)];
        let u = if r.closed { mod_f64(s - a + 15.0, g.len) } else { s - a + 15.0 };
        if u < 0.0 || u > len + 30.0 {
            continue;
        }
        let t = ss((u.min(len + 30.0 - u) / 15.0).min(1.0));
        let w = r.pts[i][3];
        r.pts[i][3] = ((w + (wid - w) * t) * 10.0).round() / 10.0;
    }
    r.plz = None;
}

/* ---- Eraser ---- */

/// Cuts a round hole into a road. What is left becomes one or more roads and keeps its pieces and objects.
pub fn cut_circle(doc: &mut TrackDoc, cache: &mut GeoCache, id: u64, x: f64, y: f64, rad: f64) -> bool {
    let Some(ri) = doc.roads.iter().position(|r| r.id == id) else { return false };
    let n = doc.roads[ri].pts.len();
    let bad: Vec<bool> = doc.roads[ri].pts.iter().map(|p| hyp(p[0] - x, p[1] - y) < rad.max(6.0)).collect();
    let Some(first) = bad.iter().position(|b| *b) else { return false };
    let r = doc.roads[ri].clone();
    let g = build_geo(&r);
    let grip = grip_road(doc, &r, &g);
    let o = if r.closed { first } else { 0 };
    let mut runs: Vec<Vec<usize>> = Vec::new();
    let mut c: Vec<usize> = Vec::new();
    for k in 0..n {
        let i = (o + k) % n;
        if bad[i] {
            if c.len() > 1 {
                runs.push(std::mem::take(&mut c));
            }
            c.clear();
        } else {
            c.push(i);
        }
    }
    if c.len() > 1 {
        runs.push(c);
    }
    doc.roads.remove(ri);
    cache.invalidate(id);
    let mut moved: HashSet<u64> = HashSet::new();
    let mut at = ri;
    for (j, run) in runs.iter().enumerate() {
        let nid = doc.nid();
        let mut nr = r.clone();
        nr.id = nid;
        nr.closed = false;
        nr.fill = None;
        nr.ring = None;
        nr.plz = None;
        nr.feats = Vec::new();
        nr.e0 = if run[0] == 0 && !r.closed { r.e0.clone() } else { None };
        nr.e1 = if *run.last().unwrap() == n - 1 && !r.closed { r.e1.clone() } else { None };
        if runs.len() > 1 {
            nr.name = format!("{} ({})", r.name, j + 1);
        }
        nr.pts = run.iter().map(|i| r.pts[*i].clone()).collect();
        let ng = build_geo(&nr);
        // Place on the old road (in samples) -> metre on the new one.
        let to = |v: f64| -> Option<f64> {
            let v = v / SUB as f64 - run[0] as f64;
            let w = if r.closed { mod_f64(v, n as f64) } else { v };
            (w >= 0.0 && w <= (run.len() - 1) as f64).then(|| lerp_arr(&ng.s, w * SUB as f64))
        };
        for &(fi, a, b) in &grip.feats {
            if let (Some(a), Some(b)) = (to(a), to(b)) {
                if b > a {
                    let mut f = r.feats[fi].clone();
                    f.id = doc.nid();
                    f.a = r2(a);
                    f.b = r2(b);
                    nr.feats.push(f);
                }
            }
        }
        for &(iid, s) in &grip.items {
            if let Some(v) = to(s) {
                if moved.insert(iid) {
                    if let Some(it) = doc.item_mut(iid) {
                        it.r = Some(nid);
                        it.s = Some(r2(v));
                    }
                }
            }
        }
        doc.roads.insert(at, nr);
        at += 1;
    }
    doc.items.retain(|i| i.r != Some(id));
    true
}

/// Rubs out everything within `rad` of x, y. Roads only when `roads` is set.
pub fn erase_circle(doc: &mut TrackDoc, cache: &mut GeoCache, x: f64, y: f64, rad: f64, roads: bool) -> bool {
    let mut gone: HashSet<u64> = HashSet::new();
    for it in doc.items.iter().filter(|i| !i.is_locked() && !i.is_hidden() && i.t != "arena") {
        let (px, py, _) = item_pos(doc, cache, it);
        if hyp(px - x, py - y) <= rad + it.size.min(8.0) * 0.5 {
            gone.insert(it.id);
        }
    }
    let mut any = !gone.is_empty();
    doc.items.retain(|i| !gone.contains(&i.id));
    for r in doc.roads.iter_mut().filter(|r| !r.is_locked() && !r.is_hidden()) {
        for f in r.feats.clone() {
            let g = build_geo(r);
            let p = sample_at(r, &g, f.a + feat_len(r, &g, &f) * 0.5);
            if hyp(p.x - x, p.y - y) < rad {
                raise_by(r, &f, -1.0);
                r.feats.retain(|q| q.id != f.id);
                cache.invalidate(r.id);
                any = true;
            }
        }
    }
    if roads {
        let ids: Vec<u64> = doc.roads.iter().filter(|r| !r.is_locked() && !r.is_hidden()).map(|r| r.id).collect();
        for id in ids {
            let Some(r) = doc.road(id) else { continue };
            if r.is_ball() {
                let hit = [0, 1].iter().filter_map(|e| last_pt(r, *e)).any(|p| hyp(p[0] - x, p[1] - y) < rad);
                if hit {
                    doc.roads.retain(|o| o.id != id);
                    cache.invalidate(id);
                    any = true;
                }
            } else {
                any |= cut_circle(doc, cache, id, x, y, rad);
            }
        }
    }
    any
}

/* ---- Copies ---- */

/// Copies objects and whole roads, with everything that stands on them, out of `src` into `doc`.
pub fn insert_copies(doc: &mut TrackDoc, src: &TrackDoc, set: &[ObjRef], copy_word: &str) -> Vec<ObjRef> {
    let road_ids: Vec<u64> = set.iter().filter_map(|o| if let ObjRef::Road(id) = o { Some(*id) } else { None }).collect();
    let items: Vec<_> = src
        .items
        .iter()
        .filter(|i| set.contains(&ObjRef::Item(i.id)) || i.r.is_some_and(|r| road_ids.contains(&r)))
        // There is only one start and one finish.
        .filter(|i| !matches!(i.t.as_str(), "start" | "finish"))
        .cloned()
        .collect();
    let mut m: HashMap<u64, u64> = HashMap::new();
    for id in road_ids.iter().copied().chain(items.iter().map(|i| i.id)) {
        m.insert(id, doc.nid());
    }
    for id in &road_ids {
        let Some(r) = src.road(*id) else { continue };
        for k in [r.fam, r.lane].into_iter().flatten() {
            if !m.contains_key(&k) {
                m.insert(k, doc.nid());
            }
        }
    }
    for id in &road_ids {
        let Some(r) = src.road(*id) else { continue };
        let mut q = r.clone();
        q.id = m[id];
        q.par = q.par.map(|p| m.get(&p).copied().unwrap_or(p));
        q.fam = q.fam.map(|f| m[&f]);
        q.lane = q.lane.map(|f| m[&f]);
        let mark = format!(" ({copy_word}");
        let base = r.name.split(&mark).next().unwrap_or("").to_string();
        let mut n = 1;
        q.name = loop {
            let s = if n == 1 { format!("{base}{mark})") } else { format!("{base}{mark} {n})") };
            if !doc.roads.iter().any(|r| r.name == s) {
                break s;
            }
            n += 1;
        };
        // Bridges over rivers and tunnels through mountains belong to the old place.
        q.feats.retain(|f| f.by.is_none() && f.mt.is_none_or(|t| m.contains_key(&t)));
        for f in &mut q.feats {
            f.id = doc.nid();
            f.mt = f.mt.map(|t| m[&t]);
        }
        doc.roads.push(q);
    }
    for mut i in items {
        i.id = m[&i.id];
        i.par = i.par.map(|p| m.get(&p).copied().unwrap_or(p));
        i.r = i.r.map(|r| m.get(&r).copied().unwrap_or(r));
        doc.items.push(i);
    }
    set.iter()
        .filter_map(|o| match o {
            ObjRef::Road(id) => m.get(id).filter(|n| doc.road(**n).is_some()).map(|n| ObjRef::Road(*n)),
            ObjRef::Item(id) => m.get(id).map(|n| ObjRef::Item(*n)),
        })
        .collect()
}

/// Turns a road round: what stands on it stays where it is.
pub fn turn_items_round(doc: &mut TrackDoc, road_id: u64, len: f64) {
    for it in doc.items.iter_mut().filter(|i| i.r == Some(road_id)) {
        it.s = Some(r2((len - it.s.unwrap_or(0.0)).max(0.0)));
        it.side = Some(r2(-it.side.unwrap_or(0.0)));
        it.rot = r2(crate::road_geo::wrap_deg(it.rot + 180.0));
    }
}

/// Heading of a road at one of its ends, looking outwards.
pub fn out_dir(g: &RoadGeo, end: usize) -> f64 {
    let a = crate::road_geo::end_dir(g, end);
    if end == 1 { a } else { wrap_a(a + PI) }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::TrackItem;

    fn line(id: u64, a: [f64; 2], b: [f64; 2], z: f64) -> Road {
        let n = (hyp(a[0] - b[0], a[1] - b[1]) / 10.0).round().max(1.0) as usize;
        let at = |i: usize, k: usize| a[k] + (b[k] - a[k]) * i as f64 / n as f64;
        blank_road(id, format!("R{id}"), "asphalt", (0..=n).map(|i| vec![at(i, 0), at(i, 1), z, 20.0]).collect())
    }
    fn doc_of(roads: Vec<Road>) -> TrackDoc {
        let mut d = TrackDoc::blank("t", "race");
        d.next = 100;
        d.roads = roads;
        d.items.clear();
        d
    }
    fn on_road(id: u64, r: u64, s: f64) -> TrackItem {
        let mut i = TrackItem::new(id, "saw", 0.0, 0.0);
        (i.r, i.s, i.side) = (Some(r), Some(s), Some(0.0));
        i
    }

    #[test]
    fn exact_corner() {
        let p = Poly { v: vec![[0.0, 0.0], [100.0, 0.0]], ..Default::default() };
        let q = p.next(160.0, 62.0, 15.0, false, 10.0).unwrap();
        assert!((q.turn.unwrap() - 45.0).abs() < 1e-6, "{:?}", q.turn);
        let t = Poly { v: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]], ..Default::default() };
        assert!(t.next(3.0, 3.0, 15.0, false, 10.0).unwrap().close);
    }

    #[test]
    fn two_ends_become_one_road() {
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [100.0, 0.0], 0.0), line(2, [105.0, 1.0], [200.0, 0.0], 2.0)]);
        d.items.push(on_road(50, 2, 60.0));
        let mut c = GeoCache::default();
        let (x0, y0, _) = item_pos(&d, &mut c, &d.items[0]);
        let id = unite_ends(&mut d, &mut c, &[(2, 0)], &HashMap::new()).expect("they join");
        assert_eq!((id, d.roads.len()), (1, 1));
        let (x1, y1, _) = item_pos(&d, &mut c, &d.items[0]);
        assert!(hyp(x1 - x0, y1 - y0) < 1.5, "{x0} {x1}");
        let g = build_geo(&d.roads[0]);
        assert!((g.len - 200.0).abs() < 2.0, "{}", g.len);
    }

    #[test]
    fn crossing_ends_and_other_heights_do_not_join() {
        let mut c = GeoCache::default();
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [100.0, 0.0], 0.0), line(2, [102.0, 0.0], [102.0, 100.0], 0.0)]);
        assert!(unite_ends(&mut d, &mut c, &[(2, 0)], &HashMap::new()).is_none());
        let mut c = GeoCache::default();
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [100.0, 0.0], 0.0), line(2, [104.0, 0.0], [200.0, 0.0], 9.0)]);
        assert!(unite_ends(&mut d, &mut c, &[(2, 0)], &HashMap::new()).is_none());
    }

    #[test]
    fn end_clings_to_the_edge() {
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [200.0, 0.0], 5.0), line(2, [100.0, 12.0], [100.0, 120.0], 5.0)]);
        let mut c = GeoCache::default();
        let p = [Place { r: 2, i: 0, k: PointSide::Center }];
        assert_eq!(cling_ends(&mut d, &mut c, &p, 5.0, 30.0), 1);
        let g = build_geo(&d.roads[1]);
        for k in [PointSide::Left, PointSide::Right] {
            let q = point_pos(&d.roads[1], &g, 0, k);
            assert!((q[1] - 10.0).abs() < 0.05 && (q[2] - 5.0).abs() < 0.05, "{q:?}");
        }
    }

    #[test]
    fn climb_lifts_the_road() {
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [200.0, 0.0], 0.0)]);
        let (a, b) = stretch_span(false, 200.0, 50.0, 60.0, 60.0);
        assert_eq!((a, b), (50.0, 110.0));
        let f: RoadFeat = serde_json::from_str(&format!(r#"{{"id":7,"t":"up","a":{a},"b":{b},"h":8}}"#)).unwrap();
        assert!(add_feat(&mut d, &mut GeoCache::default(), 1, f));
        let z: Vec<f64> = d.roads[0].pts.iter().map(|p| p[2]).collect();
        assert!(z[4] == 0.0 && (z[12] - 8.0).abs() < 1e-6 && z[8] > 1.0 && z[8] < 7.0, "{z:?}");
        assert_eq!(stretch_span(true, 300.0, 290.0, 40.0, 60.0), (290.0, 30.0));
        assert_eq!(stretch_span(true, 300.0, 10.0, -40.0, 60.0), (270.0, 10.0));
    }

    #[test]
    fn width_changes_only_where_it_was_pulled() {
        let mut r = line(1, [0.0, 0.0], [200.0, 0.0], 0.0);
        set_width(&mut r, 80.0, 120.0, 32.0);
        assert_eq!((r.pts[10][3], r.pts[0][3], r.pts[20][3]), (32.0, 20.0, 20.0));
    }

    #[test]
    fn eraser_cuts_a_road_in_two() {
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [200.0, 0.0], 0.0)]);
        d.items.extend([on_road(50, 1, 20.0), on_road(51, 1, 100.0), on_road(52, 1, 170.0)]);
        let mut c = GeoCache::default();
        assert!(erase_circle(&mut d, &mut c, 100.0, 0.0, 15.0, true));
        assert_eq!((d.roads.len(), d.items.len()), (2, 2));
        let (x, _, _) = item_pos(&d, &mut c, &d.items[1]);
        assert!((x - 170.0).abs() < 0.5, "{x}");
        assert!(!erase_circle(&mut d, &mut c, 100.0, 90.0, 15.0, true));
    }

    #[test]
    fn copy_takes_the_things_along() {
        let mut d = doc_of(vec![line(1, [0.0, 0.0], [100.0, 0.0], 0.0)]);
        d.items.push(on_road(50, 1, 20.0));
        let src = d.clone();
        let new = insert_copies(&mut d, &src, &[ObjRef::Road(1)], "copy");
        assert_eq!((new.len(), d.roads.len(), d.items.len()), (1, 2, 2));
        assert_eq!(d.items[1].r, Some(d.roads[1].id));
        assert_eq!(d.roads[1].name, "R1 (copy)");
    }

    #[test]
    fn ball_lies_on_what_is_under_it() {
        let r = ball_way(9, "b".into(), [0.0, 0.0], [40.0, 0.0], |x, _| if x > 20.0 { 6.0 } else { 0.0 }).unwrap();
        assert_eq!((r.pts.len(), r.step, r.pts[0][2], r.pts[8][2]), (9, Some(5), 0.0, 6.0));
        assert!(ball_way(9, "b".into(), [0.0, 0.0], [4.0, 0.0], |_, _| 0.0).is_none());
    }

    #[test]
    fn longer_at_either_end() {
        for end in [0, 1] {
            let mut d = doc_of(vec![line(1, [0.0, 0.0], [100.0, 0.0], 0.0)]);
            d.items.push(on_road(50, 1, 20.0));
            let mut c = GeoCache::default();
            let s = if end == 1 { 1.0 } else { -1.0 };
            let x0 = if end == 1 { 100.0 } else { 0.0 };
            extend_end(&mut d, &mut c, 1, end, (1..4).map(|i| vec![x0 + s * 10.0 * i as f64, 0.0, 0.0, 20.0]).collect());
            assert!((build_geo(&d.roads[0]).len - 130.0).abs() < 0.1);
            let (x, _, _) = item_pos(&d, &mut c, &d.items[0]);
            assert!((x - 20.0).abs() < 0.1, "{end}: {x}");
        }
    }
}
