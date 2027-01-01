//! GPU-accelerated 2D Top-Down viewport, 3D vector overlays (transform gizmos, road control points,
//! parent-child & portal links, zones, camera frustums, marquee, live tool previews, 60 FPS VFX),
//! and the interactive 3D Coordinate Axes Triad using `rune::Shape`.

use crate::catalog::{
    arena_mat_color, feat_def, flow_color, hazard_colors, item_def, kind_color, portal_color,
    rock_tones_rgb, spawn_tint, weapon_color,
};
use crate::mesh3d::{CameraFrame, CameraPose, Scene3D};
use crate::road_geo::{arena_poly, has_feat};
use crate::road_ops::{
    build_pool_ring_info, fence_runs, item_pos, liquid_color_look, pool_spots, point_pos,
    rim_stones, rock_parts, road_sides, GeoCache, ObjRef, Place, PointSide,
};
use crate::theme::{parse_hex_a as parse_hex, rgba_u8 as rgba, AMBER, AMBER_HOV, AXIS_X, AXIS_Y, AXIS_Z, CYAN, LIME, WHITE};
use crate::track::{TrackDoc, TrackItem};
use rune::{Color, LineCap, Shape};
use std::collections::HashSet;
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoMode {
    All,
    Move,
    Rotate,
    Scale,
}

impl GizmoMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Move => "move",
            Self::Rotate => "rotate",
            Self::Scale => "scale",
        }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "all" => Some(Self::All),
            "move" => Some(Self::Move),
            "rotate" => Some(Self::Rotate),
            "scale" => Some(Self::Scale),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoSpace {
    World,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoHandle {
    MoveX,
    MoveY,
    MoveZ,
    PlaneXY,
    RotateZ,
    ScaleUniform,
    ScaleX,
    ScaleY,
}

#[derive(Debug, Clone)]
pub struct WorldLabel {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: Color,
    pub bg: Option<Color>,
}

#[derive(Debug, Clone, Copy)]
pub struct GizmoFrame {
    pub origin: [f64; 3],
    pub ax_x: [f64; 3],
    pub ax_y: [f64; 3],
    pub ax_z: [f64; 3],
    pub len: f64,
}

/// Transform parameters for 2D/3D projection inside a viewport.
#[derive(Debug, Clone, Copy)]
pub struct View2D {
    pub x: f64,
    pub y: f64,
    pub k: f64,
    pub vw: f64,
    pub vh: f64,
}

impl View2D {
    #[inline]
    pub fn sx(&self, wx: f64) -> f32 {
        (self.vw * 0.5 + (wx - self.x) * self.k) as f32
    }
    #[inline]
    pub fn sy(&self, wy: f64) -> f32 {
        (self.vh * 0.5 - (wy - self.y) * self.k) as f32
    }
    #[inline]
    pub fn wx(&self, sx: f64) -> f64 {
        self.x + (sx - self.vw * 0.5) / self.k.max(1e-4)
    }
    #[inline]
    pub fn wy(&self, sy: f64) -> f64 {
        self.y - (sy - self.vh * 0.5) / self.k.max(1e-4)
    }
}

pub fn circle_poly(cx: f32, cy: f32, r: f32, segs: usize) -> Vec<[f32; 2]> {
    (0..segs)
        .map(|i| {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            [cx + a.cos() * r, cy + a.sin() * r]
        })
        .collect()
}

pub fn ellipse_poly(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, segs: usize) -> Vec<[f32; 2]> {
    let (s, c) = rot.sin_cos();
    (0..segs)
        .map(|i| {
            let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
            let ex = a.cos() * rx;
            let ey = a.sin() * ry;
            [cx + ex * c - ey * s, cy + ex * s + ey * c]
        })
        .collect()
}

pub fn draw_dashed_line(mut s: Shape, a: [f32; 2], b: [f32; 2], dash: f32, gap: f32, w: f32, col: Color) -> Shape {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 0.5 {
        return s;
    }
    let ux = dx / len;
    let uy = dy / len;
    let step = (dash + gap).max(1.0);
    let mut t = 0.0_f32;
    while t < len {
        let t1 = (t + dash).min(len);
        s = s.segment([a[0] + ux * t, a[1] + uy * t], [a[0] + ux * t1, a[1] + uy * t1], w, LineCap::Butt, col);
        t += step;
    }
    s
}

pub fn draw_dashed_rect(mut s: Shape, x0: f32, y0: f32, x1: f32, y1: f32, dash: f32, gap: f32, w: f32, col: Color) -> Shape {
    s = draw_dashed_line(s, [x0, y0], [x1, y0], dash, gap, w, col);
    s = draw_dashed_line(s, [x1, y0], [x1, y1], dash, gap, w, col);
    s = draw_dashed_line(s, [x1, y1], [x0, y1], dash, gap, w, col);
    s = draw_dashed_line(s, [x0, y1], [x0, y0], dash, gap, w, col);
    s
}

pub fn draw_arrow_2d(mut s: Shape, a: [f32; 2], b: [f32; 2], shaft_w: f32, head_len: f32, head_w: f32, col: Color) -> Shape {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 2.0 {
        return s;
    }
    let ux = dx / len;
    let uy = dy / len;
    let hl = head_len.min(len * 0.65);
    let bx = b[0] - ux * hl;
    let by = b[1] - uy * hl;
    let nx = -uy * head_w;
    let ny = ux * head_w;
    s = s.segment(a, [bx, by], shaft_w, LineCap::Round, col);
    s = s.fill(vec![b, [bx + nx, by + ny], [bx - nx, by - ny]], col);
    s
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color { r: c.r, g: c.g, b: c.b, a }
}

/// Computes the 3D/2D transform gizmo coordinate frame for the current selection.
pub fn compute_gizmo_frame(
    doc: &TrackDoc,
    cache: &mut GeoCache,
    scene: &Scene3D,
    selected: &[ObjRef],
    space: GizmoSpace,
    cam_opt: Option<&CameraFrame>,
    view2d: View2D,
) -> Option<GizmoFrame> {
    if selected.is_empty() {
        return None;
    }
    cache.ensure_all(doc);
    let item_zs: std::collections::HashMap<u64, f64> = doc
        .items
        .iter()
        .map(|it| (it.id, scene.item_z(doc, cache, it)))
        .collect();
    let origin = crate::road_ops::mover_center(doc, cache, selected, |it| {
        item_zs.get(&it.id).copied().unwrap_or(0.0)
    });
    let mut rot_rad = 0.0_f64;
    if space == GizmoSpace::Local && selected.len() == 1 {
        if let ObjRef::Item(id) = selected[0] {
            if let Some(it) = doc.item(id) {
                rot_rad = item_pos(doc, cache, it).2;
            }
        }
    }
    let ca = rot_rad.cos();
    let sa = rot_rad.sin();
    let px_per_m = if let Some(cam) = cam_opt {
        cam.project(origin[0], origin[1], origin[2])
            .map(|p| p[2])
            .unwrap_or(view2d.k)
    } else {
        view2d.k
    };
    let len = (74.0 / px_per_m.max(0.05)).clamp(4.0, 260.0);
    Some(GizmoFrame {
        origin: [origin[0], origin[1], origin[2] + if cam_opt.is_some() { 1.5 } else { 0.0 }],
        ax_x: [ca, sa, 0.0],
        ax_y: [-sa, ca, 0.0],
        ax_z: [0.0, 0.0, 1.0],
        len,
    })
}

fn seg_dist_f32(px: f32, py: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-6 {
        return (px - a[0]).hypot(py - a[1]);
    }
    let t = (((px - a[0]) * dx + (py - a[1]) * dy) / l2).clamp(0.0, 1.0);
    (px - (a[0] + dx * t)).hypot(py - (a[1] + dy * t))
}

/// Hit-tests the active transform gizmo handles in viewport pixel coordinates.
pub fn hit_test_gizmo(
    frame: &GizmoFrame,
    mode: GizmoMode,
    is_3d: bool,
    cam_opt: Option<&CameraFrame>,
    view2d: View2D,
    mx: f32,
    my: f32,
) -> Option<GizmoHandle> {
    let proj = |p: [f64; 3]| -> Option<[f32; 2]> {
        if is_3d {
            let q = cam_opt?.project(p[0], p[1], p[2])?;
            Some([q[0] as f32, q[1] as f32])
        } else {
            Some([view2d.sx(p[0]), view2d.sy(p[1])])
        }
    };
    let o = proj(frame.origin)?;
    let tip = |ax: [f64; 3], scale: f64| {
        proj([
            frame.origin[0] + ax[0] * frame.len * scale,
            frame.origin[1] + ax[1] * frame.len * scale,
            frame.origin[2] + ax[2] * frame.len * scale,
        ])
    };
    let dc = (mx - o[0]).hypot(my - o[1]);
    if dc <= 12.0 {
        return Some(if mode == GizmoMode::Scale {
            GizmoHandle::ScaleUniform
        } else {
            GizmoHandle::PlaneXY
        });
    }
    let show_move = matches!(mode, GizmoMode::All | GizmoMode::Move);
    let show_rot = matches!(mode, GizmoMode::All | GizmoMode::Rotate);
    let show_scale = matches!(mode, GizmoMode::All | GizmoMode::Scale);

    if show_move {
        if let Some(tx) = tip(frame.ax_x, 1.0) {
            if seg_dist_f32(mx, my, o, tx) <= 9.0 {
                return Some(GizmoHandle::MoveX);
            }
        }
        if let Some(ty) = tip(frame.ax_y, 1.0) {
            if seg_dist_f32(mx, my, o, ty) <= 9.0 {
                return Some(GizmoHandle::MoveY);
            }
        }
        if is_3d {
            if let Some(tz) = tip(frame.ax_z, 1.0) {
                if seg_dist_f32(mx, my, o, tz) <= 9.0 {
                    return Some(GizmoHandle::MoveZ);
                }
            }
        }
    }
    if show_scale {
        let s_pos = if mode == GizmoMode::All { 0.62 } else { 0.92 };
        if let Some(sx) = tip(frame.ax_x, s_pos) {
            if (mx - sx[0]).hypot(my - sx[1]) <= 10.0 {
                return Some(GizmoHandle::ScaleX);
            }
        }
        if let Some(sy) = tip(frame.ax_y, s_pos) {
            if (mx - sy[0]).hypot(my - sy[1]) <= 10.0 {
                return Some(GizmoHandle::ScaleY);
            }
        }
    }
    if show_rot {
        let r_scale = 0.82;
        let segs = 32usize;
        let mut prev: Option<[f32; 2]> = None;
        for i in 0..=segs {
            let a = (i as f64 / segs as f64) * TAU;
            let p = [
                frame.origin[0] + (frame.ax_x[0] * a.cos() + frame.ax_y[0] * a.sin()) * frame.len * r_scale,
                frame.origin[1] + (frame.ax_x[1] * a.cos() + frame.ax_y[1] * a.sin()) * frame.len * r_scale,
                frame.origin[2],
            ];
            if let Some(cur) = proj(p) {
                if let Some(pr) = prev {
                    if seg_dist_f32(mx, my, pr, cur) <= 9.0 {
                        return Some(GizmoHandle::RotateZ);
                    }
                }
                prev = Some(cur);
            }
        }
    }
    None
}

/// Parameters controlling viewport 2D + 3D overlay painting.
pub struct OverlayInput<'a> {
    pub doc: &'a TrackDoc,
    pub scene: &'a Scene3D,
    pub is_3d: bool,
    pub view2d: View2D,
    pub cam: Option<CameraFrame>,
    pub pose: CameraPose,
    pub selected: &'a [ObjRef],
    pub point_edit_road: Option<u64>,
    pub psel: &'a [Place],
    pub welds: &'a HashSet<Place>,
    pub hovered_place: Option<Place>,
    pub show_grid: bool,
    pub show_labels: bool,
    pub show_secrets: bool,
    pub gizmo_mode: GizmoMode,
    pub gizmo_space: GizmoSpace,
    pub gizmo_hover: Option<GizmoHandle>,
    pub gizmo_active: Option<GizmoHandle>,
    pub marquee: Option<[f32; 4]>,
    pub ruler: Option<([f64; 2], [f64; 2])>,
    pub live_pts: &'a [[f64; 2]],
    pub live_tag: Option<&'a str>,
    pub time_sec: f64,
    pub active_cam_id: Option<u64>,
}

/// Builds the complete 2D top-down vector map (when `!is_3d`) + 3D/2D overlays + gizmos + VFX + labels.
pub fn build_viewport_overlay(
    cache: &mut GeoCache,
    inp: &OverlayInput<'_>,
) -> (Shape, Vec<WorldLabel>) {
    let mut s = Shape::with_capacity(512);
    let mut labels = Vec::new();
    let v = inp.view2d;
    let doc = inp.doc;
    let sel_roads: HashSet<u64> = inp
        .selected
        .iter()
        .filter_map(|o| match *o {
            ObjRef::Road(id) => Some(id),
            _ => None,
        })
        .collect();
    let sel_items: HashSet<u64> = inp
        .selected
        .iter()
        .filter_map(|o| match *o {
            ObjRef::Item(id) => Some(id),
            _ => None,
        })
        .collect();

    // ────────────────────────────────────────────────────────────────────────
    // 1. FULL 2D TOP-DOWN MAP RENDERING (when in 2D mode)
    // ────────────────────────────────────────────────────────────────────────
    if !inp.is_3d {
        s = s.rect([0.0, 0.0, v.vw as f32, v.vh as f32], rgba(14, 15, 18, 1.0));

        // 2D Grid + origin X/Y axes
        if inp.show_grid {
            let step = if v.k < 0.35 {
                200.0
            } else if v.k < 0.9 {
                100.0
            } else if v.k < 2.2 {
                50.0
            } else {
                20.0
            };
            let x_min = (v.wx(0.0) / step).floor() * step;
            let x_max = (v.wx(v.vw) / step).ceil() * step;
            let y_min = (v.wy(v.vh) / step).floor() * step;
            let y_max = (v.wy(0.0) / step).ceil() * step;
            let minor = rgba(255, 255, 255, 0.045);
            let major = rgba(255, 255, 255, 0.11);
            let mut gx = x_min;
            while gx <= x_max {
                let px = v.sx(gx);
                let is_maj = (gx / step).round() as i64 % 2 == 0;
                if gx.abs() > 1e-3 {
                    s = s.segment([px, 0.0], [px, v.vh as f32], 1.0, LineCap::Butt, if is_maj { major } else { minor });
                }
                gx += step;
            }
            let mut gy = y_min;
            while gy <= y_max {
                let py = v.sy(gy);
                let is_maj = (gy / step).round() as i64 % 2 == 0;
                if gy.abs() > 1e-3 {
                    s = s.segment([0.0, py], [v.vw as f32, py], 1.0, LineCap::Butt, if is_maj { major } else { minor });
                }
                gy += step;
            }
            // Origin axes
            let ox = v.sx(0.0);
            let oy = v.sy(0.0);
            s = s.segment([0.0, oy], [v.vw as f32, oy], 1.5, LineCap::Butt, with_alpha(AXIS_X, 0.65));
            s = s.segment([ox, 0.0], [ox, v.vh as f32], 1.5, LineCap::Butt, with_alpha(AXIS_Y, 0.65));
        }

        // Map Size Border
        if let Some(sz) = doc.size {
            let x0 = v.sx(-sz.w * 0.5);
            let y0 = v.sy(sz.h * 0.5);
            let x1 = v.sx(sz.w * 0.5);
            let y1 = v.sy(-sz.h * 0.5);
            s = draw_dashed_rect(s, x0, y0, x1, y1, 8.0, 6.0, 1.8, rgba(244, 245, 247, 0.72));
        }

        // Arena floor slabs
        for it in &doc.items {
            if it.is_hidden() || it.t != "arena" {
                continue;
            }
            let poly: Vec<[f32; 2]> = arena_poly(it).into_iter().map(|p| [v.sx(p[0]), v.sy(p[1])]).collect();
            let col = parse_hex(arena_mat_color(it.mat.as_deref().unwrap_or("concrete")), 0.88);
            let on = sel_items.contains(&it.id);
            s = s.fill(poly.clone(), col);
            s = s.stroke_with(poly, true, if on { 3.0 } else { 2.0 }, LineCap::Round, if on { LIME } else { rgba(212, 255, 58, 0.5) });
        }

        // Roads, Rivers, Liquid Pools, Verges, Fences
        for r in &doc.roads {
            if r.is_hidden() {
                continue;
            }
            let on = sel_roads.contains(&r.id);
            let g = cache.get(r).clone();
            if g.n < 2 {
                continue;
            }
            if r.is_pool() {
                let info = build_pool_ring_info(r, &g);
                if info.ring.len() >= 3 {
                    let lq = liquid_color_look(r);
                    let pts: Vec<[f32; 2]> = info.ring.iter().map(|p| [v.sx(p[0]), v.sy(p[1])]).collect();
                    let fill_col = parse_hex(if r.liq.as_deref() == Some("custom") { r.lc.as_deref().unwrap_or(lq.c) } else { lq.c }, 0.9);
                    s = s.fill(pts.clone(), fill_col);
                    s = s.stroke_with(pts, true, if on { 3.6 } else { (4.8 * v.k as f32).max(2.5) }, LineCap::Round, if on { LIME } else { parse_hex(lq.bank, 1.0) });
                    if v.k > 0.25 {
                        for sp in pool_spots(r, &info).into_iter().take(60) {
                            let ep = ellipse_poly(v.sx(sp.x), v.sy(sp.y), (sp.s * v.k).max(1.0) as f32, (sp.s * 0.55 * v.k).max(0.8) as f32, -sp.a as f32, 8);
                            s = s.fill(ep, parse_hex(lq.hi, 0.35));
                        }
                    }
                    if r.rim == Some(true) && v.k > 0.22 {
                        for st in rim_stones(r, &info).into_iter().take(120) {
                            s = s.fill(circle_poly(v.sx(st.x), v.sy(st.y), (st.s * v.k).max(1.2) as f32, 6), parse_hex(st.color, 1.0));
                        }
                    }
                }
                continue;
            }

            // Road surface ribbon as polygon (left forward + right backward)
            let base_hex = if r.is_wet() { liquid_color_look(r).c } else { kind_color(&r.kind) };
            let road_col = parse_hex(base_hex, 0.92);
            if r.is_full() {
                let poly: Vec<[f32; 2]> = r.pts.iter().map(|p| [v.sx(p[0]), v.sy(p[1])]).collect();
                s = s.fill(poly.clone(), road_col);
                s = s.stroke_with(poly, true, if on { 3.0 } else { 1.6 }, LineCap::Round, if on { LIME } else { rgba(255, 255, 255, 0.22) });
            } else {
                let mut ribbon = Vec::with_capacity(g.n * 2);
                for i in 0..g.n {
                    ribbon.push([v.sx(g.lx[i]), v.sy(g.ly[i])]);
                }
                for i in (0..g.n).rev() {
                    ribbon.push([v.sx(g.rx[i]), v.sy(g.ry[i])]);
                }
                let mut tris_pts = Vec::with_capacity((g.n - 1) * 6);
                let mut tris_col = Vec::with_capacity((g.n - 1) * 2);
                for i in 0..g.n - 1 {
                    let a = [v.sx(g.lx[i]), v.sy(g.ly[i])];
                    let b = [v.sx(g.rx[i]), v.sy(g.ry[i])];
                    let c = [v.sx(g.rx[i + 1]), v.sy(g.ry[i + 1])];
                    let d = [v.sx(g.lx[i + 1]), v.sy(g.ly[i + 1])];
                    let sm = (g.s[i] + g.s[i + 1]) * 0.5;
                    let mut seg_col = road_col;
                    let mut is_gap = false;
                    for f in &r.feats {
                        if has_feat(r, &g, f, sm) {
                            if f.t == "gap" {
                                is_gap = true;
                            } else if let Some(fd) = feat_def(&f.t) {
                                if f.t.starts_with("br") || f.t == "tun" || f.t == "block" || f.t == "wet" || f.t == "ice" {
                                    seg_col = parse_hex(fd.color, 0.92);
                                }
                            }
                        }
                    }
                    if !is_gap {
                        tris_pts.extend_from_slice(&[a, b, c, a, c, d]);
                        tris_col.push(seg_col);
                        tris_col.push(seg_col);
                    }
                }
                if !tris_pts.is_empty() {
                    s = s.triangles(tris_pts, tris_col);
                }
                let l_line: Vec<[f32; 2]> = (0..g.n).map(|i| [v.sx(g.lx[i]), v.sy(g.ly[i])]).collect();
                let r_line: Vec<[f32; 2]> = (0..g.n).map(|i| [v.sx(g.rx[i]), v.sy(g.ry[i])]).collect();
                let edge_col = if on { LIME } else { rgba(255, 255, 255, 0.28) };
                let ew = if on { 2.4 } else { 1.1 };
                s = s.stroke_with(l_line, r.closed, ew, LineCap::Round, edge_col);
                s = s.stroke_with(r_line, r.closed, ew, LineCap::Round, edge_col);

                // Fences along road in 2D
                for f in &r.feats {
                    if f.t == "fence" {
                        for run in fence_runs(doc, cache, r, f) {
                            let fpts: Vec<[f32; 2]> = run.pts.iter().map(|p| [v.sx(p.x), v.sy(p.y)]).collect();
                            s = s.stroke(fpts, 2.0, parse_hex("#f2c46b", 0.95));
                        }
                    }
                }
            }
        }

        // 2D Items & Vector Glyphs
        for it in &doc.items {
            if it.is_hidden() || it.t == "arena" {
                continue;
            }
            if it.t == "easter" && it.hidden == Some(true) && !inp.show_secrets {
                continue;
            }
            let on = sel_items.contains(&it.id);
            let (px, py, pa) = item_pos(doc, cache, it);
            let cx = v.sx(px);
            let cy = v.sy(py);
            let r_px = ((it.size * 0.5) * v.k).clamp(5.0, 140.0) as f32;
            let outline = if on { LIME } else { rgba(20, 22, 26, 0.9) };
            let ow = if on { 2.2 } else { 1.0 };

            match it.t.as_str() {
                "zone" | "safezone" | "deathzone" => {
                    let col = parse_hex(
                        it.color.as_deref().unwrap_or(match it.t.as_str() {
                            "safezone" => "#47d98c",
                            "deathzone" => "#ff4d6d",
                            _ => "#c084fc",
                        }),
                        0.18,
                    );
                    let stroke_col = with_alpha(col, if on { 1.0 } else { 0.85 });
                    if it.shape.as_deref() == Some("rect") {
                        let hw = (it.w.unwrap_or(it.size) * 0.5 * v.k) as f32;
                        let hd = (it.d.unwrap_or(it.size) * 0.5 * v.k) as f32;
                        s = s.rect([cx - hw, cy - hd, hw * 2.0, hd * 2.0], col);
                        s = draw_dashed_rect(s, cx - hw, cy - hd, cx + hw, cy + hd, 6.0, 4.0, if on { 2.4 } else { 1.5 }, stroke_col);
                    } else {
                        let poly = circle_poly(cx, cy, r_px, 28);
                        s = s.fill(poly.clone(), col);
                        s = s.stroke_with(poly, true, if on { 2.4 } else { 1.5 }, LineCap::Round, stroke_col);
                    }
                    if inp.show_labels {
                        labels.push(WorldLabel {
                            x: cx,
                            y: cy,
                            text: it.title.clone().unwrap_or_else(|| it.t.clone()),
                            color: stroke_col,
                            bg: Some(rgba(13, 14, 16, 0.8)),
                        });
                    }
                }
                "mount" => {
                    let poly = circle_poly(cx, cy, r_px, 9);
                    s = s.fill(poly.clone(), parse_hex("#64707d", 0.85));
                    s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                    s = s.fill(circle_poly(cx, cy, r_px * 0.36, 7), parse_hex("#e6eef5", 0.9));
                }
                "rock" => {
                    let tones = rock_tones_rgb(it.tone.as_deref().unwrap_or("grey"));
                    let parts = rock_parts(it);
                    if parts.is_empty() {
                        let poly = circle_poly(cx, cy, r_px, 7);
                        s = s.fill(poly.clone(), parse_hex(tones[1], 0.92));
                        s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                    } else {
                        for p in parts {
                            let sx = cx + (p.x as f32) * r_px;
                            let sy = cy - (p.y as f32) * r_px;
                            let poly = circle_poly(sx, sy, (p.s as f32 * r_px).max(2.0), 6);
                            s = s.fill(poly, parse_hex(tones[p.tone_idx], 0.92));
                        }
                    }
                }
                "bldg" | "bunker" | "wall" | "secretwall" | "grandstand" | "gate" | "garage" | "container" | "blockout" | "fueltank" => {
                    let hw = (it.w.unwrap_or(it.size) * 0.5 * v.k).max(4.0) as f32;
                    let hd = (it.d.unwrap_or(it.size * 0.7) * 0.5 * v.k).max(3.0) as f32;
                    let (sa, ca) = (-pa as f32).sin_cos();
                    let rot = |u: f32, w: f32| [cx + u * ca - w * sa, cy + u * sa + w * ca];
                    let poly = vec![rot(-hw, -hd), rot(hw, -hd), rot(hw, hd), rot(-hw, hd)];
                    let col = parse_hex(
                        it.color
                            .as_deref()
                            .or_else(|| item_def(&it.t).and_then(|d| d.color))
                            .unwrap_or("#64748b"),
                        0.9,
                    );
                    s = s.fill(poly.clone(), col);
                    s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                }
                "pine" => {
                    let poly = circle_poly(cx, cy, r_px.max(4.0), 7);
                    s = s.fill(poly.clone(), parse_hex("#3a8a56", 0.92));
                    s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                }
                "hazard" => {
                    let pal = hazard_colors(it.mat.as_deref().unwrap_or("lava"));
                    let poly = circle_poly(cx, cy, r_px, 18);
                    s = s.fill(poly.clone(), parse_hex(pal[0], 0.88));
                    s = s.stroke_with(poly, true, ow, LineCap::Round, if on { LIME } else { parse_hex(pal[1], 0.9) });
                }
                "cam_pin" => {
                    let dir_x = pa.cos() as f32;
                    let dir_y = -pa.sin() as f32;
                    let cone_l = 32.0;
                    let nx = -dir_y * 16.0;
                    let ny = dir_x * 16.0;
                    let cone = vec![[cx, cy], [cx + dir_x * cone_l + nx, cy + dir_y * cone_l + ny], [cx + dir_x * cone_l - nx, cy + dir_y * cone_l - ny]];
                    s = s.fill(cone, rgba(56, 189, 248, 0.22));
                    let dot = circle_poly(cx, cy, 7.0, 10);
                    s = s.fill(dot.clone(), CYAN);
                    s = s.stroke_with(dot, true, ow, LineCap::Round, outline);
                }
                "flow_arrow" => {
                    let l = (it.w.unwrap_or(it.size) * 0.5 * v.k).max(12.0) as f32;
                    let dx = pa.cos() as f32 * l;
                    let dy = -pa.sin() as f32 * l;
                    let col = parse_hex(flow_color(it.flow_kind.as_deref().unwrap_or("route")), 0.95);
                    s = draw_arrow_2d(s, [cx - dx, cy - dy], [cx + dx, cy + dy], 3.0, 10.0, 6.0, col);
                }
                "note" | "prompt_pin" => {
                    let col = if it.t == "prompt_pin" { parse_hex("#c084fc", 0.95) } else { AMBER };
                    let poly = vec![[cx, cy - 8.0], [cx + 7.0, cy], [cx, cy + 8.0], [cx - 7.0, cy]];
                    s = s.fill(poly.clone(), col);
                    s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                    if inp.show_labels {
                        let txt = it.title.as_deref().or(it.text.as_deref()).unwrap_or(&it.t);
                        labels.push(WorldLabel {
                            x: cx + 10.0,
                            y: cy - 10.0,
                            text: txt.to_string(),
                            color: WHITE,
                            bg: Some(rgba(13, 14, 16, 0.88)),
                        });
                    }
                }
                _ => {
                    let col = match it.t.as_str() {
                        "weapon" => parse_hex(weapon_color(it.weapon.as_deref().unwrap_or("missile")), 0.95),
                        "portal" => parse_hex(portal_color(it.pair.as_deref().unwrap_or("A")), 0.95),
                        t if spawn_tint(t).is_some() => parse_hex(spawn_tint(t).unwrap(), 0.95),
                        _ => parse_hex(item_def(&it.t).and_then(|d| d.color).unwrap_or("#d4ff3a"), 0.95),
                    };
                    let rad = r_px.clamp(5.5, 16.0);
                    let poly = circle_poly(cx, cy, rad, 12);
                    s = s.fill(poly.clone(), col);
                    s = s.stroke_with(poly, true, ow, LineCap::Round, outline);
                }
            }
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // 2. SHARED 2D / 3D PROJECTION HELPER FOR ALL OVERLAYS
    // ────────────────────────────────────────────────────────────────────────
    let to_scr = |p: [f64; 3]| -> Option<[f32; 2]> {
        if inp.is_3d {
            let q = inp.cam?.project(p[0], p[1], p[2])?;
            Some([q[0] as f32, q[1] as f32])
        } else {
            Some([v.sx(p[0]), v.sy(p[1])])
        }
    };

    // 3D Zone / Safezone / Deathzone ring outlines + labels
    if inp.is_3d {
        for it in &doc.items {
            if it.is_hidden() {
                continue;
            }
            if matches!(it.t.as_str(), "zone" | "safezone" | "deathzone") {
                let z = inp.scene.item_z(doc, cache, it) + 0.8;
                let col = parse_hex(
                    it.color.as_deref().unwrap_or(match it.t.as_str() {
                        "safezone" => "#47d98c",
                        "deathzone" => "#ff4d6d",
                        _ => "#c084fc",
                    }),
                    if sel_items.contains(&it.id) { 1.0 } else { 0.85 },
                );
                let mut ring_pts = Vec::new();
                if it.shape.as_deref() == Some("rect") {
                    let hw = it.w.unwrap_or(it.size) * 0.5;
                    let hd = it.d.unwrap_or(it.size) * 0.5;
                    let a = it.rot.to_radians();
                    let (sa, ca) = a.sin_cos();
                    for [u, w] in [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]] {
                        if let Some(p) = to_scr([it.x + u * ca - w * sa, it.y + u * sa + w * ca, z]) {
                            ring_pts.push(p);
                        }
                    }
                } else {
                    let rad = it.size * 0.5;
                    for k in 0..32 {
                        let a = (k as f64 / 32.0) * TAU;
                        if let Some(p) = to_scr([it.x + a.cos() * rad, it.y + a.sin() * rad, z]) {
                            ring_pts.push(p);
                        }
                    }
                }
                if ring_pts.len() >= 3 {
                    s = s.stroke_with(ring_pts, true, if sel_items.contains(&it.id) { 2.6 } else { 1.6 }, LineCap::Round, col);
                }
                if inp.show_labels {
                    if let Some(sp) = to_scr([it.x, it.y, z + 3.0]) {
                        labels.push(WorldLabel {
                            x: sp[0],
                            y: sp[1],
                            text: it.title.clone().unwrap_or_else(|| it.t.clone()),
                            color: col,
                            bg: Some(rgba(13, 14, 16, 0.82)),
                        });
                    }
                }
            } else if inp.show_labels && matches!(it.t.as_str(), "note" | "prompt_pin" | "cam_pin") && inp.active_cam_id != Some(it.id) {
                let (px, py, _) = item_pos(doc, cache, it);
                let z = inp.scene.item_z(doc, cache, it) + if it.t == "cam_pin" { it.h.unwrap_or(18.0) + 4.0 } else { 16.0 };
                if let Some(sp) = to_scr([px, py, z]) {
                    let txt = it.title.as_deref().or(it.text.as_deref()).unwrap_or(&it.t);
                    if !txt.is_empty() {
                        labels.push(WorldLabel {
                            x: sp[0],
                            y: sp[1],
                            text: txt.to_string(),
                            color: if it.t == "cam_pin" { CYAN } else { WHITE },
                            bg: Some(rgba(13, 14, 16, 0.85)),
                        });
                    }
                }
            }
        }
    }

    // Parent-Child Cyan Dashed Connectors
    for it in &doc.items {
        if it.is_hidden() {
            continue;
        }
        if let Some(pid) = it.par {
            let parent_pt = doc.item(pid).map(|p| {
                let (px, py, _) = item_pos(doc, cache, p);
                [px, py, inp.scene.item_z(doc, cache, p) + 2.0]
            });
            if let Some(p3) = parent_pt {
                let (cx, cy, _) = item_pos(doc, cache, it);
                let c3 = [cx, cy, inp.scene.item_z(doc, cache, it) + 2.0];
                if let (Some(a), Some(b)) = (to_scr(p3), to_scr(c3)) {
                    s = draw_dashed_line(s, a, b, 5.0, 4.0, 1.3, with_alpha(CYAN, 0.65));
                }
            }
        }
    }

    // Portal Pair Arcs
    let portals: Vec<&TrackItem> = doc.items.iter().filter(|i| i.t == "portal" && !i.is_hidden()).collect();
    for i in 0..portals.len() {
        for j in (i + 1)..portals.len() {
            if portals[i].pair == portals[j].pair {
                let col = parse_hex(portal_color(portals[i].pair.as_deref().unwrap_or("A")), 0.72);
                let a3 = [portals[i].x, portals[i].y, inp.scene.item_z(doc, cache, portals[i]) + 4.0];
                let b3 = [portals[j].x, portals[j].y, inp.scene.item_z(doc, cache, portals[j]) + 4.0];
                if let (Some(a), Some(b)) = (to_scr(a3), to_scr(b3)) {
                    s = draw_dashed_line(s, a, b, 7.0, 5.0, 1.6, col);
                }
            }
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // 3. ROAD CONTROL POINTS (Tab Point-Edit Mode)
    // ────────────────────────────────────────────────────────────────────────
    if let Some(ed_id) = inp.point_edit_road {
        let psel_set: HashSet<Place> = inp.psel.iter().copied().collect();
        for r in &doc.roads {
            if r.is_hidden() {
                continue;
            }
            let is_active = r.id == ed_id;
            if !is_active && !psel_set.iter().any(|p| p.r == r.id) {
                continue;
            }
            let g = cache.get(r).clone();
            let sides = road_sides(r);
            // Center spline guide line
            let c_pts: Vec<[f32; 2]> = (0..g.n)
                .filter_map(|j| to_scr([g.x[j], g.y[j], g.z[j] + 0.35]))
                .collect();
            if c_pts.len() >= 2 {
                s = s.stroke_with(c_pts, r.closed, 1.4, LineCap::Round, rgba(255, 255, 255, 0.45));
            }
            for i in 0..r.pts.len() {
                for &k in &sides {
                    let place = Place { r: r.id, i, k };
                    let pos3 = point_pos(r, &g, i, k);
                    let Some(sp) = to_scr([pos3[0], pos3[1], pos3[2] + 0.4]) else { continue };
                    let is_sel = psel_set.contains(&place);
                    let is_hov = inp.hovered_place == Some(place);
                    let is_weld = inp.welds.contains(&place);
                    let rad = if is_sel {
                        6.0
                    } else if k == PointSide::Center {
                        4.2
                    } else {
                        3.2
                    };
                    if is_sel || is_hov {
                        s = s.fill(circle_poly(sp[0], sp[1], rad + 2.5, 14), rgba(13, 14, 16, 0.92));
                    }
                    let fill = if is_sel {
                        if is_hov { AMBER_HOV } else { AMBER }
                    } else if is_hov {
                        WHITE
                    } else if k == PointSide::Center {
                        rgba(241, 242, 244, 0.92)
                    } else {
                        rgba(148, 163, 184, 0.78)
                    };
                    s = s.fill(circle_poly(sp[0], sp[1], rad, 12), fill);
                    if is_sel {
                        s = s.stroke_with(circle_poly(sp[0], sp[1], rad, 12), true, 1.6, LineCap::Round, WHITE);
                    } else if is_weld {
                        s = s.stroke_with(circle_poly(sp[0], sp[1], rad + 2.2, 12), true, 1.5, LineCap::Round, CYAN);
                    }
                }
            }
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // 4. TRANSFORM GIZMO (Move / Rotate / Scale)
    // ────────────────────────────────────────────────────────────────────────
    if inp.point_edit_road.is_none() && !inp.selected.is_empty() {
        if let Some(gf) = compute_gizmo_frame(
            doc,
            cache,
            inp.scene,
            inp.selected,
            inp.gizmo_space,
            inp.cam.as_ref(),
            v,
        ) {
            if let Some(o) = to_scr(gf.origin) {
                let tip = |ax: [f64; 3], sc: f64| {
                    to_scr([
                        gf.origin[0] + ax[0] * gf.len * sc,
                        gf.origin[1] + ax[1] * gf.len * sc,
                        gf.origin[2] + ax[2] * gf.len * sc,
                    ])
                };
                let show_move = matches!(inp.gizmo_mode, GizmoMode::All | GizmoMode::Move);
                let show_rot = matches!(inp.gizmo_mode, GizmoMode::All | GizmoMode::Rotate);
                let show_scale = matches!(inp.gizmo_mode, GizmoMode::All | GizmoMode::Scale);

                if show_rot {
                    let mut rpts = Vec::with_capacity(33);
                    for k in 0..=32 {
                        let a = (k as f64 / 32.0) * TAU;
                        if let Some(p) = to_scr([
                            gf.origin[0] + (gf.ax_x[0] * a.cos() + gf.ax_y[0] * a.sin()) * gf.len * 0.82,
                            gf.origin[1] + (gf.ax_x[1] * a.cos() + gf.ax_y[1] * a.sin()) * gf.len * 0.82,
                            gf.origin[2],
                        ]) {
                            rpts.push(p);
                        }
                    }
                    let hot = inp.gizmo_hover == Some(GizmoHandle::RotateZ) || inp.gizmo_active == Some(GizmoHandle::RotateZ);
                    if rpts.len() >= 3 {
                        s = s.stroke(rpts, if hot { 3.2 } else { 2.0 }, if hot { AMBER_HOV } else { rgba(255, 211, 77, 0.78) });
                    }
                }
                if show_move {
                    if let Some(tx) = tip(gf.ax_x, 1.0) {
                        let hot = inp.gizmo_hover == Some(GizmoHandle::MoveX) || inp.gizmo_active == Some(GizmoHandle::MoveX);
                        s = draw_arrow_2d(s, o, tx, if hot { 3.4 } else { 2.4 }, 11.0, 5.5, if hot { WHITE } else { AXIS_X });
                    }
                    if let Some(ty) = tip(gf.ax_y, 1.0) {
                        let hot = inp.gizmo_hover == Some(GizmoHandle::MoveY) || inp.gizmo_active == Some(GizmoHandle::MoveY);
                        s = draw_arrow_2d(s, o, ty, if hot { 3.4 } else { 2.4 }, 11.0, 5.5, if hot { WHITE } else { AXIS_Y });
                    }
                    if inp.is_3d {
                        if let Some(tz) = tip(gf.ax_z, 1.0) {
                            let hot = inp.gizmo_hover == Some(GizmoHandle::MoveZ) || inp.gizmo_active == Some(GizmoHandle::MoveZ);
                            s = draw_arrow_2d(s, o, tz, if hot { 3.4 } else { 2.4 }, 11.0, 5.5, if hot { WHITE } else { AXIS_Z });
                        }
                    }
                }
                if show_scale {
                    let sp = if inp.gizmo_mode == GizmoMode::All { 0.62 } else { 0.92 };
                    for (ax, handle, col) in [
                        (gf.ax_x, GizmoHandle::ScaleX, AXIS_X),
                        (gf.ax_y, GizmoHandle::ScaleY, AXIS_Y),
                    ] {
                        if let Some(pt) = tip(ax, sp) {
                            let hot = inp.gizmo_hover == Some(handle) || inp.gizmo_active == Some(handle);
                            let sz = if hot { 6.0 } else { 4.5 };
                            s = s.rect([pt[0] - sz, pt[1] - sz, sz * 2.0, sz * 2.0], if hot { WHITE } else { col });
                        }
                    }
                }
                // Center pivot dot
                let c_hot = matches!(
                    inp.gizmo_hover.or(inp.gizmo_active),
                    Some(GizmoHandle::PlaneXY | GizmoHandle::ScaleUniform)
                );
                s = s.fill(circle_poly(o[0], o[1], 7.0, 14), rgba(13, 14, 16, 0.9));
                s = s.fill(circle_poly(o[0], o[1], 5.0, 14), if c_hot { AMBER } else { WHITE });
            }
        }
    }

    // ────────────────────────────────────────────────────────────────────────
    // 5. LIVE DRAWING PREVIEW, RULER, MARQUEE, & 60 FPS WEATHER VFX
    // ────────────────────────────────────────────────────────────────────────
    if inp.live_pts.len() >= 2 {
        let pts: Vec<[f32; 2]> = inp
            .live_pts
            .iter()
            .filter_map(|p| to_scr([p[0], p[1], inp.scene.ground_at(p[0], p[1]) + 0.5]))
            .collect();
        if pts.len() >= 2 {
            if let Some(t) = inp.live_tag {
                let l = pts[pts.len() - 1];
                labels.push(WorldLabel {
                    x: l[0],
                    y: l[1] - 18.0,
                    text: t.to_string(),
                    color: LIME,
                    bg: Some(rgba(13, 14, 16, 0.92)),
                });
            }
            s = s.stroke(pts, 2.5, LIME);
        }
    }

    if let Some((a, b)) = inp.ruler {
        let za = inp.scene.ground_at(a[0], a[1]) + 0.6;
        let zb = inp.scene.ground_at(b[0], b[1]) + 0.6;
        if let (Some(sa), Some(sb)) = (to_scr([a[0], a[1], za]), to_scr([b[0], b[1], zb])) {
            s = s.segment(sa, sb, 2.4, LineCap::Round, AMBER);
            s = s.fill(circle_poly(sa[0], sa[1], 4.5, 10), AMBER);
            s = s.fill(circle_poly(sb[0], sb[1], 4.5, 10), AMBER);
            let dist = (b[0] - a[0]).hypot(b[1] - a[1]);
            labels.push(WorldLabel {
                x: (sa[0] + sb[0]) * 0.5,
                y: (sa[1] + sb[1]) * 0.5 - 14.0,
                text: format!("{dist:.1} m"),
                color: AMBER_HOV,
                bg: Some(rgba(13, 14, 16, 0.92)),
            });
        }
    }

    if let Some(m) = inp.marquee {
        let x0 = m[0].min(m[2]);
        let y0 = m[1].min(m[3]);
        let x1 = m[0].max(m[2]);
        let y1 = m[1].max(m[3]);
        s = s.rect([x0, y0, x1 - x0, y1 - y0], rgba(255, 255, 255, 0.11));
        s = draw_dashed_rect(s, x0, y0, x1, y1, 5.0, 4.0, 1.3, WHITE);
    }

    // Weather VFX overlay (rain / snow / storm / lightning)
    let w_mode = doc.weather.as_str();
    if matches!(w_mode, "rain" | "snow" | "storm" | "lightning") {
        let t = inp.time_sec as f32;
        let vw = v.vw as f32;
        let vh = v.vh as f32;
        let count = if w_mode == "storm" { 90 } else if w_mode == "rain" { 65 } else if w_mode == "snow" { 55 } else { 25 };
        for i in 0..count {
            let fi = i as f32;
            let h1 = ((fi * 73.13).sin() * 4375.5).fract().abs();
            let h2 = ((fi * 19.71).sin() * 2341.7).fract().abs();
            if w_mode == "snow" {
                let x = ((h1 * vw + (t * 24.0 + fi).sin() * 18.0) % vw + vw) % vw;
                let y = ((h2 * vh + t * (48.0 + h1 * 32.0)) % vh + vh) % vh;
                s = s.fill(circle_poly(x, y, 1.8 + h1 * 1.6, 6), rgba(226, 240, 255, 0.72));
            } else {
                let speed = if w_mode == "storm" { 560.0 } else { 420.0 };
                let slant = if w_mode == "storm" { -10.0 } else { -4.0 };
                let x = ((h1 * vw + t * slant * 8.0) % vw + vw) % vw;
                let y = ((h2 * vh + t * speed) % vh + vh) % vh;
                s = s.segment([x, y], [x + slant, y + 18.0], 1.1, LineCap::Butt, rgba(165, 216, 255, 0.42));
            }
        }
        if matches!(w_mode, "lightning" | "storm") && ((t * 1.7).sin() > 0.96) {
            let bx = vw * (0.2 + ((t.floor() * 37.3).sin().abs() * 0.6));
            let pts = vec![
                [bx, 0.0],
                [bx - 18.0, vh * 0.22],
                [bx + 12.0, vh * 0.42],
                [bx - 8.0, vh * 0.65],
            ];
            s = s.stroke(pts, 2.6, rgba(254, 240, 138, 0.92));
        }
    }

    (s.view_box(v.vw as f32, v.vh as f32), labels)
}

/// Builds the Blender/Unreal-style 3D Coordinate Axes Triad widget (`84 x 84` px).
pub fn build_axes_triad(pose: CameraPose) -> (Shape, Vec<(f32, f32, &'static str, Color)>) {
    let mut s = Shape::with_capacity(24);
    let (r, u, f) = crate::mesh3d::cam_basis(pose.yaw, pose.pitch);
    let cx = 42.0_f32;
    let cy = 42.0_f32;
    let rad = 28.0_f32;

    s = s.fill(circle_poly(cx, cy, 38.0, 28), rgba(16, 17, 20, 0.82));
    s = s.stroke_with(circle_poly(cx, cy, 38.0, 28), true, 1.0, LineCap::Round, rgba(255, 255, 255, 0.14));

    let axes: [([f64; 3], &str, Color, bool); 6] = [
        ([1.0, 0.0, 0.0], "X", AXIS_X, true),
        ([0.0, 1.0, 0.0], "Y", AXIS_Y, true),
        ([0.0, 0.0, 1.0], "Z", AXIS_Z, true),
        ([-1.0, 0.0, 0.0], "-X", with_alpha(AXIS_X, 0.45), false),
        ([0.0, -1.0, 0.0], "-Y", with_alpha(AXIS_Y, 0.45), false),
        ([0.0, 0.0, -1.0], "-Z", with_alpha(AXIS_Z, 0.45), false),
    ];
    let mut projected: Vec<(f32, f32, f32, &str, Color, bool)> = axes
        .iter()
        .map(|&(v, lbl, col, pos)| {
            let sx = (v[0] * r[0] + v[1] * r[1] + v[2] * r[2]) as f32;
            let sy = (v[0] * u[0] + v[1] * u[1] + v[2] * u[2]) as f32;
            let depth = (v[0] * f[0] + v[1] * f[1] + v[2] * f[2]) as f32;
            (depth, cx + sx * rad, cy - sy * rad, lbl, col, pos)
        })
        .collect();
    // Draw furthest first (painter's order: larger dot with forward is further away)
    projected.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut lbls = Vec::new();
    for &(_depth, px, py, lbl, col, positive) in &projected {
        if positive {
            s = s.segment([cx, cy], [px, py], 2.0, LineCap::Round, col);
            s = s.fill(circle_poly(px, py, 7.5, 14), col);
            lbls.push((px, py, lbl, rgba(13, 14, 16, 1.0)));
        } else {
            s = s.fill(circle_poly(px, py, 4.5, 10), col);
        }
    }
    (s.view_box(84.0, 84.0), lbls)
}
