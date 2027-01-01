//! The drawing tools of the editor: pieces pulled along roads, roads with exact angles, circles, the
//! way of the ball, the eraser brush, copies, and everything that keeps objects on their roads.

use crate::catalog::{feat_def, item_def};
use crate::editor::{EditorState, ViewportDrag};
use crate::i18n::{kind_name, pick};
use crate::road_draw::{
    add_feat, ball_way, blank_road, cling_ends, end_near, erase_circle, extend_end, insert_copies,
    out_dir, ring_points, set_width, snap_end, stretch_span, unite_ends, Poly,
};
use crate::road_geo::{near_road, r2, r4, sample_at, ss, turn_pts};
use crate::road_hold::{for_road, near_in, Holder, LOOSE_PULL, LOOSE_TYPED};
use crate::road_ops::{
    compute_river_z, is_end_place, item_pos, last_pt, mover_apply, reverse_road, straighten_pair,
    update_bridges, MoverHandle, ObjRef, Place, PointSide,
};
use crate::track::{RoadFeat, TrackDoc, TrackItem};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

/// A piece that is being pulled along a road.
#[derive(Debug, Clone)]
pub struct Stretch {
    pub tool: String,
    pub road_id: u64,
    pub s0: f64,
    pub cur: f64,
    pub last: [f64; 2],
}

/// Objects that are being placed while the button is held.
#[derive(Debug, Clone)]
pub struct PlaceRow {
    pub tool: String,
    pub last: [f64; 2],
    pub ids: Vec<u64>,
}

fn metres(v: f64) -> String {
    format!("{v:.0} m")
}

impl EditorState {
    /// How close to an end or to the start a click counts as on it.
    fn close_d(&self, least: f64, px: f64) -> f64 {
        least.max(px / self.pose.k.max(0.01))
    }

    /// Height of what the cursor is on: in the plan view the topmost road, in 3D what was hit.
    fn hit_z(&mut self, w: [f64; 3]) -> f64 {
        if self.is_3d {
            return w[2];
        }
        let doc = self.doc().clone();
        self.scene.top_z(&doc, &mut self.cache, w[0], w[1])
    }

    fn say(&mut self, kind: &str, ka: &'static str, en: &'static str) {
        let t = pick(self.lang, ka, en);
        self.toast(kind, t);
    }

    /* ---- Objects stay on their roads ---- */

    /// After the mover has put everything at its free place: what stands on a road stays on it.
    pub fn hold_moved(&mut self, doc: &mut TrackDoc, mover: &MoverHandle, deg: f64) {
        for q in &mover.items {
            let was = &q.was;
            if was.r.is_none() && !for_road(&was.t) && was.t != "blockout" {
                continue;
            }
            let Some(cur) = doc.item(q.id).cloned() else { continue };
            if cur.r.is_some() || (cur.x == was.x && cur.y == was.y && was.r.is_none()) {
                continue;
            }
            let mut from = cur.clone();
            (from.r, from.s, from.side) = (was.r, was.s, was.side);
            (from.x, from.y, from.rot, from.z_off) = (was.x, was.y, was.rot, was.z_off);
            let mut out = Holder { doc, scene: &self.scene, cache: &mut self.cache }.moved(&from, cur.x, cur.y, LOOSE_PULL);
            if deg != 0.0 {
                out.rot = r2(crate::road_geo::wrap_deg(out.rot + deg));
            }
            let dz = cur.z_off.unwrap_or(0.0) - was.z_off.unwrap_or(0.0);
            if dz != 0.0 {
                let z = r2(out.z_off.unwrap_or(0.0) + dz);
                out.z_off = (z.abs() >= 0.02).then_some(z);
            }
            if let Some(it) = doc.item_mut(q.id) {
                *it = out;
            }
        }
    }

    /// Moves one object to an exact place. Gives back where it really stands now.
    pub fn move_item_to(&mut self, id: u64, x: f64, y: f64) -> Option<(f64, f64)> {
        let doc = self.doc().clone();
        let it = doc.item(id)?;
        let out = Holder { doc: &doc, scene: &self.scene, cache: &mut self.cache }.moved(it, x, y, LOOSE_TYPED);
        let (px, py, _) = item_pos(&doc, &mut self.cache, &out);
        *self.doc_mut().item_mut(id)? = out;
        Some((px, py))
    }

    pub fn nudge_item(&mut self, id: u64, dx: f64, dy: f64) {
        let doc = self.doc().clone();
        let Some(it) = doc.item(id) else { return };
        let (x, y, _) = item_pos(&doc, &mut self.cache, it);
        self.move_item_to(id, x + dx, y + dy);
        self.commit();
    }

    /// World place of an object, also when it stands on a road.
    pub fn item_place(&self, it: &TrackItem) -> (f64, f64) {
        let p = item_pos(self.doc(), &mut self.cache.clone(), it);
        (p.0, p.1)
    }

    pub fn item_tied(&self, it: &TrackItem) -> bool {
        Holder { doc: self.doc(), scene: &self.scene, cache: &mut self.cache.clone() }.tied(it)
    }

    /// The switch "attached to the road". False: there is no road to hold on to.
    pub fn set_item_tie(&mut self, id: u64, on: bool) -> bool {
        let doc = self.doc().clone();
        let Some(it) = doc.item(id) else { return false };
        let out = Holder { doc: &doc, scene: &self.scene, cache: &mut self.cache }.tie(it, on);
        let Some(out) = out else { return false };
        if let Some(it) = self.doc_mut().item_mut(id) {
            *it = out;
        }
        true
    }

    pub fn toggle_item_tie(&mut self, id: u64) {
        let Some(it) = self.doc().item(id).cloned() else { return };
        let on = !self.item_tied(&it);
        if self.set_item_tie(id, on) {
            self.commit();
        } else {
            self.say("warn", "ახლოს გზა არ არის", "There is no road to attach to");
        }
    }

    /// A new object, on the road under it if it belongs on one.
    pub fn attach_new(&mut self, it: TrackItem, z: f64, heading: bool) -> TrackItem {
        let doc = self.doc().clone();
        Holder { doc: &doc, scene: &self.scene, cache: &mut self.cache }.placed(it, z, heading)
    }

    pub fn start_placing(&mut self, tool: &str, w: [f64; 3]) {
        if item_def(tool).is_some_and(|d| d.one) {
            // There is only one start and one finish.
            self.doc_mut().items.retain(|i| i.t != tool);
        }
        let z = self.hit_z(w);
        let ids = self.place_new_items(tool, w[0], w[1], z);
        self.scene.mark_mesh_dirty();
        self.drag = Some(ViewportDrag::Place(PlaceRow { tool: tool.to_string(), last: [w[0], w[1]], ids }));
    }

    /// While the button is held: a row of things, or the one thing goes along with the cursor.
    pub fn go_on_placing(&mut self, p: &mut PlaceRow, w: [f64; 3]) {
        let gap = item_def(&p.tool).map_or(0.0, |d| d.gap);
        let d = (w[0] - p.last[0]).hypot(w[1] - p.last[1]);
        if gap > 0.0 {
            if d >= gap {
                p.last = [w[0], w[1]];
                let z = self.hit_z(w);
                let more = self.place_new_items(&p.tool, w[0], w[1], z);
                p.ids.extend(more);
            }
        } else if p.ids.len() == 1 && d * self.pose.k > 4.0 {
            p.last = [w[0], w[1]];
            let z = self.hit_z(w);
            if let Some(mut it) = self.doc().item(p.ids[0]).cloned() {
                (it.r, it.s, it.side) = (None, None, None);
                (it.x, it.y, it.rot) = (r2(w[0]), r2(w[1]), 0.0);
                let it = self.attach_new(it, z, false);
                if let Some(old) = self.doc_mut().item_mut(p.ids[0]) {
                    *old = it;
                }
            }
        }
        self.scene.mark_mesh_dirty();
    }

    /* ---- Pieces pulled along a road ---- */

    pub fn start_stretch(&mut self, tool: &str, x: f64, y: f64) {
        let doc = self.doc().clone();
        let mut best: Option<(u64, f64, f64)> = None;
        for r in doc.roads.iter().filter(|r| !r.is_ball() && !r.is_hidden() && !r.is_locked()) {
            let g = self.cache.get_rc(r);
            if let Some(q) = near_road(r, &g, x, y, 32.0) {
                if best.is_none_or(|b| q.d < b.2) {
                    best = Some((r.id, q.s, q.d));
                }
            }
        }
        let Some((road_id, s0, _)) = best else {
            self.say("warn", "დააჭირეთ გზას და გასწიეთ მის გასწვრივ", "Press on a road and pull along it");
            return;
        };
        self.drag = Some(ViewportDrag::Stretch(Stretch { tool: tool.to_string(), road_id, s0, cur: 0.0, last: [x, y] }));
    }

    pub fn go_on_stretching(&mut self, a: &mut Stretch, x: f64, y: f64) {
        let Some(r) = self.doc().road(a.road_id).cloned() else { return };
        let g = self.cache.get_rc(&r);
        let went = (x - a.last[0]).hypot(y - a.last[1]);
        a.last = [x, y];
        let mut s = a.s0 + a.cur;
        if r.closed {
            s = s.rem_euclid(g.len);
        }
        let Some(q) = near_in(&r, &g, x, y, (s, 45.0 + went * 2.0)) else { return };
        let mut d = q.s - a.s0 - a.cur;
        if r.closed {
            d = (d + g.len * 0.5).rem_euclid(g.len) - g.len * 0.5;
            a.cur = (a.cur + d).clamp(-g.len * 0.95, g.len * 0.95);
        } else {
            a.cur += d;
        }
        let n = (a.cur.abs() / 4.0).ceil().max(1.0) as usize;
        self.live_pts = (0..=n)
            .map(|i| {
                let p = sample_at(&r, &g, a.s0 + a.cur * i as f64 / n as f64);
                [p.x, p.y]
            })
            .collect();
        self.live_tag = Some(metres(a.cur.abs()));
    }

    pub fn end_stretch(&mut self, a: Stretch, shift: bool) {
        let Some(r) = self.doc().road(a.road_id).cloned() else { return };
        let g = self.cache.get_rc(&r);
        if a.tool == "wid" {
            if let Some(rm) = self.doc_mut().road_mut(a.road_id) {
                if a.cur.abs() < 6.0 {
                    let delta = if shift { -2.0 } else { 2.0 };
                    for p in &mut rm.pts {
                        p[3] = (p[3] + delta).clamp(2.0, 120.0);
                    }
                }
            }
            if a.cur.abs() >= 6.0 {
                let (x, y) = stretch_span(r.closed, g.len, a.s0, a.cur, 30.0);
                let wid = self.wid_w;
                if let Some(rm) = self.doc_mut().road_mut(a.road_id) {
                    set_width(rm, x, y, wid);
                }
            }
        } else if let Some(fd) = feat_def(&a.tool) {
            let (x, y) = stretch_span(r.closed, g.len, a.s0, a.cur, fd.default_d.max(10.0));
            let feat = RoadFeat {
                id: self.doc_mut().nid(),
                t: a.tool.clone(),
                a: x,
                b: y,
                h: if fd.default_h != 0.0 { fd.default_h } else { self.feat_h },
                w: fd.side.then_some(self.feat_w),
                sd: (fd.side || fd.fence).then(|| self.feat_sd.clone()),
                on: None,
                thru: None,
                by: None,
                mt: None,
                extra: Default::default(),
            };
            let mut doc = self.doc().clone();
            add_feat(&mut doc, &mut self.cache, a.road_id, feat);
            *self.doc_mut() = doc;
        }
        self.select_only(Some(ObjRef::Road(a.road_id)));
        self.commit();
    }

    /* ---- Exact corners ---- */

    fn corner_r(&self) -> f64 {
        if self.tool == "arc" { self.arc_r.max(self.road_w * 0.5 + 1.0) } else { 0.0 }
    }

    pub fn poly_click(&mut self, x: f64, y: f64, free: bool, double: bool) {
        let Some(p) = self.poly.clone() else {
            let doc = self.doc().clone();
            let reach = self.close_d(8.0, 14.0);
            let kind = self.road_kind.clone();
            let mut p = Poly { v: vec![[r4(x), r4(y)]], ..Default::default() };
            if let Some((id, end)) = end_near(&doc, x, y, reach, &kind) {
                if let Some(r) = doc.road(id) {
                    let g = self.cache.get_rc(r);
                    let l = last_pt(r, end).cloned().unwrap_or_default();
                    p = Poly { v: vec![[l[0], l[1]]], ext: Some((id, end)), a0: Some(out_dir(&g, end)) };
                }
            }
            self.poly = Some(p);
            return;
        };
        let l = p.v[p.v.len() - 1];
        if double || (l[0] - x).hypot(l[1] - y) * self.pose.k < 8.0 {
            self.poly_end(false);
            return;
        }
        let Some(q) = p.next(x, y, self.ang_step, free, self.close_d(10.0, 14.0)) else { return };
        if q.close {
            self.poly_end(true);
            return;
        }
        if let Some(p) = &mut self.poly {
            p.v.push([r4(q.p[0]), r4(q.p[1])]);
        }
        self.poly_hover(x, y, free);
    }

    pub fn poly_hover(&mut self, x: f64, y: f64, free: bool) {
        let Some(p) = &self.poly else { return };
        let Some(q) = p.next(x, y, self.ang_step, free, self.close_d(10.0, 14.0)) else { return };
        let mut v = p.v.clone();
        if !q.close {
            v.push(q.p);
        }
        let mut l: Vec<[f64; 2]> = turn_pts(&v, q.close, self.corner_r(), self.road_w).iter().map(|p| [p[0], p[1]]).collect();
        if q.close {
            l.push(v[0]);
        }
        self.live_pts = l;
        self.live_tag = Some(if q.close {
            pick(self.lang, "შეკვრა", "Close").to_string()
        } else {
            let len = metres(q.len);
            match q.turn {
                Some(t) if t.abs() >= 0.5 => format!(
                    "{:.0}° {}, {len}",
                    t.abs(),
                    if t > 0.0 { pick(self.lang, "მარცხნივ", "left") } else { pick(self.lang, "მარჯვნივ", "right") }
                ),
                _ => len,
            }
        });
    }

    pub fn clear_live(&mut self) {
        self.live_pts.clear();
        self.live_tag = None;
    }

    pub fn poly_end(&mut self, close: bool) {
        self.clear_live();
        let Some(a) = self.poly.take() else { return };
        if a.v.len() < 2 {
            return;
        }
        let mut doc = self.doc().clone();
        let w = a
            .ext
            .and_then(|(id, e)| doc.road(id).and_then(|r| last_pt(r, e)).map(|p| (p[2], p[3])));
        let mut pts = turn_pts(&a.v, close, self.corner_r(), w.map_or(self.road_w, |w| w.1));
        let id = if let (Some((id, end)), Some((z, _))) = (a.ext, w) {
            let first = crate::road_geo::wrap_a((a.v[1][1] - a.v[0][1]).atan2(a.v[1][0] - a.v[0][0]) - a.a0.unwrap_or(0.0));
            let mut add = pts.split_off(1);
            for p in &mut add {
                p[2] = z;
            }
            let n = add.len();
            extend_end(&mut doc, &mut self.cache, id, end, add);
            if let Some(r) = doc.road_mut(id) {
                r.own = Some(true);
                r.plz = None;
                if first.abs() > 0.01 {
                    // The road turns where it was made longer: a sharp corner.
                    let i = if end == 1 { r.pts.len() - 1 - n } else { n };
                    r.pts[i].resize(11, 0.0);
                    r.pts[i][10] = 1.0;
                }
            }
            id
        } else {
            let id = doc.nid();
            let word = if close { pick(self.lang, "წრე", "Loop") } else { kind_name(self.lang, &self.road_kind) };
            let name = format!("{word} {}", doc.roads.len() + 1);
            for p in &mut pts {
                p[2] = r4(self.scene.ground_at(p[0], p[1]).max(0.0));
            }
            let mut r = blank_road(id, name, &self.road_kind, pts);
            r.closed = close;
            r.own = Some(true);
            r.cond = (self.road_cond != "dry").then(|| self.road_cond.clone());
            doc.roads.push(r);
            if !close {
                self.land_ends(&mut doc, id);
            }
            id
        };
        *self.doc_mut() = doc;
        self.select_only(Some(ObjRef::Road(id)));
        self.commit();
    }

    /// Open ends of a new road that touch another road go onto it, and the road climbs there softly.
    fn land_ends(&mut self, doc: &mut TrackDoc, id: u64) {
        for end in [0, 1] {
            let Some(old) = doc.road(id).and_then(|r| last_pt(r, end)).map(|p| p[2]) else { return };
            let Some(z) = snap_end(doc, &mut self.cache, id, end) else { continue };
            let Some(r) = doc.road_mut(id) else { return };
            let g = crate::road_geo::build_geo(r);
            let dz = z - old;
            let reach = (dz.abs() * 8.0).max(60.0).min(g.len.max(1.0));
            let (n, last) = (r.pts.len(), if end == 1 { r.pts.len() - 1 } else { 0 });
            for i in 0..n {
                if i == last {
                    continue;
                }
                let s = g.s[(i * crate::road_geo::SUB).min(g.n - 1)];
                let d = if end == 1 { g.len - s } else { s };
                r.pts[i][2] = r4(r.pts[i][2] + dz * (1.0 - ss((d / reach).min(1.0))));
            }
            self.cache.invalidate(id);
        }
    }

    /* ---- Freehand roads, circles, the ball ---- */

    /// An open end under the cursor: drawing goes on from there.
    pub fn pen_start(&self, kind: &str, x: f64, y: f64) -> Option<(u64, usize, [f64; 2])> {
        let (id, end) = end_near(self.doc(), x, y, self.close_d(8.0, 14.0), kind)?;
        let p = last_pt(self.doc().road(id)?, end)?;
        Some((id, end, [p[0], p[1]]))
    }

    /// The line came back to where it began.
    pub fn pen_closes(&self, pts: &[[f64; 2]]) -> bool {
        let len: f64 = pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        let (Some(a), Some(b)) = (pts.first(), pts.last()) else { return false };
        len > 100.0 && (a[0] - b[0]).hypot(a[1] - b[1]) < self.close_d(15.0, 16.0)
    }

    /// The pen went on from the end of a road.
    pub fn finish_extension(&mut self, id: u64, end: usize, line: &[[f64; 2]]) {
        let mut doc = self.doc().clone();
        let Some(l) = doc.road(id).and_then(|r| last_pt(r, end)).cloned() else { return };
        let add: Vec<Vec<f64>> = line[1..].iter().map(|p| vec![r4(p[0]), r4(p[1]), l[2], l[3]]).collect();
        extend_end(&mut doc, &mut self.cache, id, end, add);
        let wet = doc.road(id).is_some_and(|r| r.is_wet());
        let mut out = id;
        if wet {
            compute_river_z(&mut doc, &mut self.cache, id);
            update_bridges(&mut doc, &mut self.cache, id);
        } else {
            snap_end(&mut doc, &mut self.cache, id, end);
            if let Some(n) = unite_ends(&mut doc, &mut self.cache, &[(id, end)], &HashMap::new()) {
                out = n;
            }
        }
        *self.doc_mut() = doc;
        self.select_only(Some(ObjRef::Road(out)));
        self.commit();
    }

    /// A road just drawn: its ends go onto the roads they touch, or it becomes one with the next one.
    pub fn finish_new_road(&mut self, id: u64) -> u64 {
        let mut doc = self.doc().clone();
        if doc.road(id).is_none_or(|r| r.closed || r.is_wet() || r.is_ball()) {
            return id;
        }
        let out = unite_ends(&mut doc, &mut self.cache, &[(id, 0), (id, 1)], &HashMap::new());
        if out.is_none() {
            self.land_ends(&mut doc, id);
        }
        *self.doc_mut() = doc;
        out.unwrap_or(id)
    }

    pub fn draw_circle(&mut self, c: [f64; 2], x: f64, y: f64) {
        let rad = (x - c[0]).hypot(y - c[1]);
        let n = 64;
        self.live_pts = (0..=n)
            .map(|i| {
                let a = TAU * i as f64 / n as f64;
                [c[0] + rad * a.cos(), c[1] + rad * a.sin()]
            })
            .collect();
        self.live_tag = Some(format!("R {}", metres(rad)));
    }

    pub fn finish_circle(&mut self, c: [f64; 2], x: f64, y: f64) {
        self.clear_live();
        let rad = (x - c[0]).hypot(y - c[1]);
        if rad <= 12.0 {
            return;
        }
        let doc = self.doc().clone();
        // A circle that touches a road lies at its height.
        let mut near: Option<(f64, f64)> = None;
        for p in ring_points(c, rad, 0.0, self.road_w) {
            for r in doc.roads.iter().filter(|r| !r.is_soft() && !r.is_hidden()) {
                let g = self.cache.get_rc(r);
                if let Some(q) = near_road(r, &g, p[0], p[1], r.pts[0][3] * 0.5 + 12.0) {
                    if near.is_none_or(|n| q.d < n.0) {
                        near = Some((q.d, sample_at(r, &g, q.s).z));
                    }
                }
            }
        }
        let z = near.map_or_else(|| self.scene.ground_at(c[0], c[1]).max(0.0), |n| n.1);
        let id = self.doc_mut().nid();
        let name = format!("{} {}", pick(self.lang, "წრე", "Circle"), doc.roads.len() + 1);
        let mut r = blank_road(id, name, &self.road_kind, ring_points(c, rad, z, self.road_w));
        r.closed = true;
        r.ring = Some(true);
        r.cond = (self.road_cond != "dry").then(|| self.road_cond.clone());
        self.doc_mut().roads.push(r);
        self.select_only(Some(ObjRef::Road(id)));
        self.commit();
    }

    pub fn finish_ball(&mut self, a: [f64; 2], x: f64, y: f64) {
        self.clear_live();
        let mut doc = self.doc().clone();
        let id = doc.nid();
        let name = format!("{} {}", kind_name(self.lang, "ball"), doc.roads.iter().filter(|r| r.is_ball()).count() + 1);
        let made = {
            let (scene, cache) = (&self.scene, &mut self.cache);
            let snap = doc.clone();
            ball_way(id, name, a, [x, y], |x, y| scene.top_z(&snap, cache, x, y))
        };
        let Some(r) = made else {
            self.ball_start = Some(a);
            self.say("info", "Spawner დაიდგა. ახლა დააჭირეთ იქ, სადაც ბურთი უნდა გაქრეს (Ender)", "Spawner is set. Now click where the ball should vanish (Ender)");
            return;
        };
        self.ball_start = None;
        doc.roads.push(r);
        *self.doc_mut() = doc;
        self.select_only(Some(ObjRef::Road(id)));
        self.commit();
        self.say("info", "მოსაღუნად დააჭირეთ Tab-ს", "Press Tab to bend the way");
    }

    /* ---- Ends brought together by hand ---- */

    /// Ends of moved roads that were brought to other ends become one road with them.
    pub fn unite_moved(&mut self, mover: &MoverHandle) {
        let mut was = HashMap::new();
        for (id, r) in &mover.was_roads {
            for e in [0, 1] {
                if let Some(p) = last_pt(r, e) {
                    was.insert((*id, e), [p[0], p[1]]);
                }
            }
        }
        let ends: Vec<(u64, usize)> = mover.road_ids.iter().flat_map(|r| [(*r, 0), (*r, 1)]).collect();
        let mut doc = self.doc().clone();
        if let Some(id) = unite_ends(&mut doc, &mut self.cache, &ends, &was) {
            *self.doc_mut() = doc;
            self.selected = vec![ObjRef::Road(id)];
            self.say("info", "გზები გაერთიანდა", "The roads became one");
        }
    }

    /// After points were pulled: an end goes onto a road, joins another end, or clings to an edge.
    pub fn settle_points(&mut self, was: &HashMap<(u64, usize), [f64; 2]>) {
        let mut doc = self.doc().clone();
        if let [q] = self.psel[..] {
            let loose = doc.road(q.r).is_some_and(|r| r.own != Some(true) && !r.is_ball());
            if q.k == PointSide::Center && loose && is_end_place(&doc, q) {
                let end = (q.i > 0) as usize;
                let z = doc.road(q.r).and_then(|r| last_pt(r, end)).map(|p| p[2]);
                if snap_end(&mut doc, &mut self.cache, q.r, end).is_some() {
                    if let (Some(z), Some(r)) = (z, doc.road_mut(q.r)) {
                        r.pts[q.i][2] = z;
                    }
                }
            }
        }
        let ends: Vec<(u64, usize)> = self
            .psel
            .iter()
            .filter(|q| q.k == PointSide::Center && is_end_place(&doc, **q))
            .map(|q| (q.r, (q.i > 0) as usize))
            .collect();
        if let Some(id) = unite_ends(&mut doc, &mut self.cache, &ends, was) {
            self.point_edit_road = Some(id);
            self.psel.clear();
            self.say("info", "გზები გაერთიანდა", "The roads became one");
        } else {
            let reach = (12.0 / self.pose.k.max(0.01)).clamp(2.0, 5.0);
            if cling_ends(&mut doc, &mut self.cache, &self.psel, reach, self.zsoft_r) > 0 {
                self.say("info", "ბოლო გზის ნაპირს მიეკრა", "The end clings to the edge of the road");
            }
        }
        *self.doc_mut() = doc;
    }

    /// M with one end chosen: it joins the end beside it or goes onto the edge beside it.
    pub fn merge_one_end(&mut self) -> bool {
        let Some(first) = self.psel.first().copied() else { return false };
        if !self.psel.iter().all(|q| q.r == first.r && q.i == first.i) || !is_end_place(self.doc(), first) {
            return false;
        }
        let end = (first.i > 0) as usize;
        let mut doc = self.doc().clone();
        let Some(p) = doc.road(first.r).and_then(|r| last_pt(r, end)).cloned() else { return false };
        let beside = doc.roads.iter().any(|o| {
            !o.closed
                && [0, 1].iter().any(|f| {
                    (o.id != first.r || *f != end)
                        && last_pt(o, *f).is_some_and(|l| (l[0] - p[0]).hypot(l[1] - p[1]) < 2.0)
                })
        });
        if beside {
            if let Some(id) = unite_ends(&mut doc, &mut self.cache, &[(first.r, end)], &HashMap::new()) {
                *self.doc_mut() = doc;
                self.point_edit_road = Some(id);
                self.psel.clear();
                self.commit();
                return true;
            }
        }
        if cling_ends(&mut doc, &mut self.cache, &self.psel, 7.0, self.zsoft_r) > 0 {
            *self.doc_mut() = doc;
            self.commit();
            return true;
        }
        if self.psel.len() == 1 {
            self.say("warn", "ახლოს სხვა გზის ნაპირი არ არის. მონიშნეთ ორი წერტილი (Ctrl)", "No edge of another road is near. Select two points (Ctrl)");
            return true;
        }
        false
    }

    /// Shift + a second middle point: the road between both becomes straight.
    pub fn straighten_to(&mut self, a: Place, b: Place) {
        let mut doc = self.doc().clone();
        if let Some(p) = straighten_pair(&mut doc, &mut self.cache, a, b) {
            *self.doc_mut() = doc;
            self.psel = vec![p];
            self.commit();
        }
    }

    pub fn reverse_road(&mut self, id: u64) {
        let mut doc = self.doc().clone();
        if reverse_road(&mut doc, &mut self.cache, id) {
            *self.doc_mut() = doc;
            self.commit();
        }
    }

    /* ---- Eraser ---- */

    pub fn show_eraser(&mut self, x: f64, y: f64) {
        let n = 32;
        self.live_pts = (0..=n)
            .map(|i| {
                let a = TAU * i as f64 / n as f64;
                [x + self.erase_r * a.cos(), y + self.erase_r * a.sin()]
            })
            .collect();
    }

    pub fn erase_at(&mut self, x: f64, y: f64) -> bool {
        let mut doc = self.doc().clone();
        let any = erase_circle(&mut doc, &mut self.cache, x, y, self.erase_r, self.erase_roads);
        if any {
            *self.doc_mut() = doc;
            let doc = self.doc();
            let keep: Vec<ObjRef> = self
                .selected
                .iter()
                .copied()
                .filter(|o| match o {
                    ObjRef::Road(id) => doc.road(*id).is_some(),
                    ObjRef::Item(id) => doc.item(*id).is_some(),
                })
                .collect();
            self.selected = keep;
            self.scene.mark_mesh_dirty();
        }
        self.show_eraser(x, y);
        any
    }

    /* ---- Copies ---- */

    pub fn copy_to_clipboard(&mut self) -> usize {
        let n = self.selected.len();
        if n > 0 {
            self.clipboard = Some((self.doc().clone(), self.selected.clone()));
        }
        n
    }

    /// Puts copies of `set` from `src` into the map, moved by dx, dy, and selects them.
    pub fn paste_from(&mut self, src: &TrackDoc, set: &[ObjRef], dx: f64, dy: f64) -> Vec<ObjRef> {
        if !self.tabs.has_open_tab() {
            return Vec::new();
        }
        let word = pick(self.lang, "ასლი", "copy");
        let mut doc = self.doc().clone();
        // What stood on a road that this map does not have stands freely at the same place.
        let mut src = src.clone();
        let mut src_cache = crate::road_ops::GeoCache::default();
        let places = src.clone();
        for it in &mut src.items {
            let stays = it.r.is_none_or(|r| doc.road(r) == places.road(r) || set.contains(&ObjRef::Road(r)));
            if !stays {
                let (x, y, a) = item_pos(&places, &mut src_cache, it);
                (it.x, it.y, it.rot) = (r2(x), r2(y), r2(a.to_degrees()));
                (it.r, it.s, it.side) = (None, None, None);
            }
        }
        let new = insert_copies(&mut doc, &src, set, word);
        *self.doc_mut() = doc;
        self.cache.clear();
        if (dx != 0.0 || dy != 0.0) && !new.is_empty() {
            let mover = self.rigid_mover(&new);
            let mut doc = self.doc().clone();
            mover_apply(&mut doc, &mut self.cache, &mover, dx, dy, 0.0, 0.0, 1.0);
            self.hold_moved(&mut doc, &mover, 0.0);
            *self.doc_mut() = doc;
        }
        self.selected = new.clone();
        new
    }

    /// Moves only these objects, not what lies at the same place, as the original of a copy does.
    pub fn rigid_mover(&mut self, set: &[ObjRef]) -> MoverHandle {
        let keep = std::mem::replace(&mut self.selected, set.to_vec());
        let mut m = self.begin_mover_for_selected(None);
        self.selected = keep;
        let ids: HashSet<u64> = m.road_ids.clone();
        m.grabs.retain(|g| ids.contains(&g.road_id));
        m.was_roads.retain(|r| ids.contains(&r.0));
        m
    }

    pub fn remove_objects(&mut self, set: &[ObjRef]) {
        let doc = self.doc_mut();
        doc.roads.retain(|r| !set.contains(&ObjRef::Road(r.id)));
        doc.items.retain(|i| !set.contains(&ObjRef::Item(i.id)) && !i.r.is_some_and(|r| set.contains(&ObjRef::Road(r))));
        self.mark_dirty_all();
    }

    /* ---- Arrow keys ---- */

    /// Objects go by 1 m (Shift: 5 m). Chosen points go up and down.
    pub fn arrow_key(&mut self, code: &str, shift: bool) -> bool {
        let step = if shift { 5.0 } else { 1.0 };
        let (dx, dy) = match code {
            "ArrowLeft" => (-step, 0.0),
            "ArrowRight" => (step, 0.0),
            "ArrowUp" => (0.0, step),
            "ArrowDown" => (0.0, -step),
            _ => return false,
        };
        if self.point_edit_road.is_some() {
            if dy == 0.0 || self.psel.is_empty() {
                return false;
            }
            self.nudge_selected_points_z(dy);
            return true;
        }
        if self.selected.is_empty() {
            return false;
        }
        let mover = self.begin_mover_for_selected(None);
        let mut doc = self.doc().clone();
        mover_apply(&mut doc, &mut self.cache, &mover, dx, dy, 0.0, 0.0, 1.0);
        self.hold_moved(&mut doc, &mover, 0.0);
        *self.doc_mut() = doc;
        self.commit();
        true
    }
}


/// A small map drawn with the tools themselves, as the mouse would do it (picture scene "tools").
pub fn show_tools(s: &mut EditorState) {
    use rune::{Mods, Phase, PointerButton};
    let doc = TrackDoc::blank("Tools", "race");
    s.tabs.add_tab(doc, None);
    s.scene.land = None;
    s.mark_dirty_all();
    s.is_3d = false;
    (s.pose.x, s.pose.y, s.pose.k) = (0.0, 0.0, 1.6);
    let pull = |s: &mut EditorState, line: &[[f64; 2]], mods: Mods| {
        let scr = |s: &EditorState, p: [f64; 2]| {
            let v = s.view_2d();
            (v.sx(p[0]), v.sy(p[1]))
        };
        let (x0, y0) = scr(s, line[0]);
        s.on_viewport_drag(Phase::Down, x0, y0, 0.0, 0.0, 1, false, PointerButton::Primary, mods);
        for w in line.windows(2) {
            for i in 1..=12 {
                let t = i as f64 / 12.0;
                let (x, y) = scr(s, [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]);
                s.on_viewport_drag(Phase::Move, x, y, x - x0, y - y0, 1, false, PointerButton::Primary, mods);
            }
        }
        let (x, y) = scr(s, line[line.len() - 1]);
        s.on_viewport_drag(Phase::Up, x, y, x - x0, y - y0, 1, false, PointerButton::Primary, mods);
    };
    let none = Mods::default();
    s.road_w = 20.0;
    // Exact corners by clicks, then a freehand road that goes on from its end.
    s.set_tool("arc");
    for p in [[-200.0, -100.0], [-40.0, -100.0], [-40.0, 20.0], [60.0, 20.0]] {
        pull(s, &[p], none);
    }
    s.poly_end(false);
    s.set_tool("pen");
    pull(s, &[[60.0, 20.0], [130.0, 30.0], [190.0, 90.0]], none);
    s.set_tool("ring");
    pull(s, &[[150.0, -70.0], [195.0, -70.0]], none);
    // A climb and a verge pulled along the road, a row of bottles, a trap moved far past the edge.
    s.set_tool("up");
    pull(s, &[[-180.0, -100.0], [-110.0, -100.0]], none);
    s.set_tool("verge");
    pull(s, &[[-20.0, 20.0], [40.0, 20.0]], none);
    s.set_tool("blue");
    pull(s, &[[-35.0, -60.0], [-35.0, 0.0]], none);
    s.set_tool("turnl");
    pull(s, &[[-55.0, -40.0]], none);
    s.set_tool("saw");
    pull(s, &[[10.0, 20.0]], none);
    s.set_tool("sel");
    pull(s, &[[10.0, 20.0], [25.0, 75.0]], none);
    s.set_tool("ball");
    pull(s, &[[-120.0, 60.0]], none);
    pull(s, &[[20.0, 90.0]], none);
    s.set_tool("sel");
    let saw = s.doc().items.iter().find(|i| i.t == "saw").map(|i| ObjRef::Item(i.id));
    s.select_only(saw);
    s.toasts.clear();
}
