//! Native 3D scene mesh generator, terrain heightfield, frustum-culling chunks, camera projection,
//! 3D ray picking, and terrain-following 3D scene lines.
//! Faithful Rust port of the 3D engine in `ui/app.js`, `ui/liquids.js`, and `ui/rocks.js`.

use crate::catalog::{
    arena_mat_color, biome_palette, feat_def, flow_color, hazard_colors, item_def, kind_color,
    portal_color, rock_tones_rgb, spawn_tint, weapon_color,
};
use crate::road_geo::{
    arena_poly, ear_clip, feat_len, has_feat, idx_along, in_ring3, inside_road, lean_at, near_road,
    pt_in_poly, ring_dist, sample_at, ss, surf_z, RoadGeo, SUB,
};
use crate::road_ops::{
    build_pool_ring_info, doc_bounds, edge_at_sample, fence_runs, find_joints, item_pos,
    liquid_color_look, low_of, pool_spots, rim_stones, rock_parts, GeoCache, PoolRingInfo,
};
use crate::theme::{mix_u8, pack_rgb, parse_hex_u8, scale_u8};
use crate::track::{Road, RoadFeat, TrackDoc, TrackItem};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

pub const PERSP: f64 = 0.41421356237309503; // tan(PI / 8)

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct TriVert {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub packed_color: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct LineInst {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub col: [f32; 4],
    pub wide: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct MeshChunk {
    pub first: u32,
    pub count: u32,
    pub center: [f64; 3],
    pub half: [f64; 3],
    pub cam_id: u64,
}

#[derive(Debug, Clone)]
pub struct RoadSection {
    pub l: Vec<[f64; 3]>,
    pub r: Vec<[f64; 3]>,
    pub off: Vec<bool>,
}

#[derive(Debug, Clone)]
pub struct PoolDigEntry {
    pub road_id: u64,
    pub info: PoolRingInfo,
    pub low: f64,
    pub deep: f64,
    pub bank_hex: String,
    pub d_slope: f64,
}

#[derive(Debug, Clone)]
pub struct LandField {
    pub x: f64,
    pub y: f64,
    pub c: f64,
    pub n: usize,
    pub m: usize,
    pub h: Vec<f64>,
    pub h1: Vec<f64>,
    pub up: Option<Vec<f64>>,
    pub base: f64,
    pub pools: Vec<PoolDigEntry>,
    pub mount_bases: HashMap<u64, [f64; 3]>,
}

impl LandField {
    pub fn bilinear(&self, grid: &[f64], x: f64, y: f64) -> f64 {
        if self.n < 2 || self.m < 2 || grid.len() < self.n * self.m {
            return self.base;
        }
        let a = ((x - self.x) / self.c).clamp(0.0, self.n as f64 - 1.001);
        let b = ((y - self.y) / self.c).clamp(0.0, self.m as f64 - 1.001);
        let i = a.floor() as usize;
        let j = b.floor() as usize;
        let u = a - i as f64;
        let v = b - j as f64;
        let q = j * self.n + i;
        let h00 = grid[q];
        let h10 = grid[q + 1];
        let h01 = grid[q + self.n];
        let h11 = grid[q + self.n + 1];
        (h00 * (1.0 - u) + h10 * u) * (1.0 - v) + (h01 * (1.0 - u) + h11 * u) * v
    }

    pub fn ground_at(&self, x: f64, y: f64) -> f64 {
        for p in &self.pools {
            let b = p.info.bbox;
            if x > b[0] && x < b[2] && y > b[1] && y < b[3] && in_ring3(&p.info.ring, x, y) {
                return p.info.avg_z - p.low - p.deep;
            }
        }
        self.bilinear(&self.h, x, y)
    }

    pub fn land0(&self, x: f64, y: f64) -> f64 {
        self.bilinear(&self.h1, x, y)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraPose {
    pub x: f64,
    pub y: f64,
    pub tz: f64,
    pub k: f64,      // pixels per meter
    pub yaw: f64,    // radians
    pub pitch: f64,  // radians
    pub ortho: f64,  // 0.0 = perspective, 1.0 = orthographic
}

impl Default for CameraPose {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            tz: 0.0,
            k: 1.6,
            yaw: -PI / 2.0,
            pitch: 0.82,
            ortho: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraFrame {
    pub d: f64,
    pub r: [f64; 3],
    pub u: [f64; 3],
    pub f: [f64; 3],
    pub e: [f64; 3],
    pub near: f64,
    pub far: f64,
    pub fog: f64,
    pub t3: f64,
    pub k_lod: f64,
    pub aspect: f64,
    pub vw: f64,
    pub vh: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Pick3Hit {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub hit: bool,
}

#[inline]
pub fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cam_basis(yaw: f64, pitch: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let cp = pitch.cos();
    let sp = pitch.sin();
    let cy = yaw.cos();
    let sy = yaw.sin();
    let r = [-sy, cy, 0.0];
    let u = [-sp * cy, -sp * sy, cp];
    let f = [-cp * cy, -cp * sy, -sp];
    (r, u, f)
}

impl CameraFrame {
    pub fn build(
        pose: CameraPose,
        vw: f64,
        vh: f64,
        scene_box: ([f64; 3], [f64; 3]),
        land: Option<&LandField>,
    ) -> Self {
        let vw = vw.max(1.0);
        let vh = vh.max(1.0);
        let k = pose.k.max(0.02);
        let flat = (1.0 / 30.0_f64).min(vh / 2.0 / k / 50000.0);
        let t3 = if pose.ortho > 0.001 {
            (PERSP.ln() + (flat.ln() - PERSP.ln()) * pose.ortho.clamp(0.0, 1.0)).exp()
        } else {
            PERSP
        };
        let d = vh / 2.0 / t3 / k;
        let (r, u, f) = cam_basis(pose.yaw, pose.pitch);
        let e = [pose.x - f[0] * d, pose.y - f[1] * d, pose.tz - f[2] * d];
        let mut dist = vh / 2.0 / PERSP / k;
        let (near, far, fog) = if pose.ortho > 0.001 {
            let n = (d * 0.02).max(d - 9000.0).max(0.3);
            let ff = d + 9000.0;
            let fg = (dist * 10.0 + 7000.0) * (d / dist.max(1.0));
            (n, ff, fg)
        } else {
            let out_x = (scene_box.0[0] - e[0]).max(0.0).max(e[0] - scene_box.1[0]);
            let out_y = (scene_box.0[1] - e[1]).max(0.0).max(e[1] - scene_box.1[1]);
            let out_z = (scene_box.0[2] - e[2]).max(0.0).max(e[2] - scene_box.1[2]);
            let out = (out_x * out_x + out_y * out_y + out_z * out_z).sqrt();
            let base = land.map(|l| l.base).unwrap_or(0.0);
            dist = (1.37 * (e[2] - base)).max(out).max(15.0);
            let g_at_e = land.map(|l| l.ground_at(e[0], e[1])).unwrap_or(-2.0);
            let n = 0.25_f64.max(dist.min(1.4 * (e[2] - g_at_e).max(0.0) + 2.0) * 0.01);
            let ff = dist * 10.0 + 7000.0;
            (n, ff, ff)
        };
        Self {
            d,
            r,
            u,
            f,
            e,
            near,
            far,
            fog,
            t3,
            k_lod: vh / 2.0 / PERSP / dist.max(1.0),
            aspect: vw / vh,
            vw,
            vh,
        }
    }

    /// Column-major 4x4 projection matrix for WGSL (Vulkan/DX12/Metal depth [0, 1] range!).
    /// Input position in shader is `q = world_pos - E`.
    pub fn matrix_col_major(&self) -> [f32; 16] {
        let x = 1.0 / self.t3 / self.aspect;
        let y = 1.0 / self.t3;
        // Depth in [0, 1]: z_ndc = (F * w_view - F * n) / ((F - n) * w_view)
        // Maps w_view = near -> z_ndc = 0.0, w_view = far -> z_ndc = 1.0.
        let a = self.far / (self.far - self.near);
        let d = -(self.far * self.near) / (self.far - self.near);
        let r = self.r;
        let u = self.u;
        let f = self.f;
        [
            (r[0] * x) as f32,
            (u[0] * y) as f32,
            (f[0] * a) as f32,
            f[0] as f32,
            (r[1] * x) as f32,
            (u[1] * y) as f32,
            (f[1] * a) as f32,
            f[1] as f32,
            (r[2] * x) as f32,
            (u[2] * y) as f32,
            (f[2] * a) as f32,
            f[2] as f32,
            0.0,
            0.0,
            d as f32,
            0.0,
        ]
    }

    /// Projects world `(x, y, z)` to local viewport pixels `[sx, sy, px_per_m]`.
    pub fn project(&self, x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
        let q = [x - self.e[0], y - self.e[1], z - self.e[2]];
        let w = dot3(q, self.f);
        if w < self.near {
            return None;
        }
        let sx = self.vw * 0.5 + ((dot3(q, self.r) / w / self.t3) * self.vh) * 0.5;
        let sy = self.vh * 0.5 - ((dot3(q, self.u) / w / self.t3) * self.vh) * 0.5;
        Some([sx, sy, self.vh * 0.5 / self.t3 / w])
    }

    /// Ray direction from camera eye through viewport pixel `(sx, sy)`.
    pub fn ray(&self, sx: f64, sy: f64) -> [f64; 3] {
        let a = ((sx - self.vw * 0.5) / (self.vh * 0.5)) * self.t3;
        let b = -((sy - self.vh * 0.5) / (self.vh * 0.5)) * self.t3;
        [
            self.f[0] + self.r[0] * a + self.u[0] * b,
            self.f[1] + self.r[1] * a + self.u[1] * b,
            self.f[2] + self.r[2] * a + self.u[2] * b,
        ]
    }

    /// Frustum-culls chunks into coalesced draw ranges `(first_vertex, vertex_count)`.
    pub fn seen_runs(&self, chunks: &[MeshChunk], hide_cam_id: Option<u64>) -> Vec<(u32, u32)> {
        let planes: [[f64; 3]; 4] = [
            [
                self.f[0] * self.t3 * self.aspect + self.r[0],
                self.f[1] * self.t3 * self.aspect + self.r[1],
                self.f[2] * self.t3 * self.aspect + self.r[2],
            ],
            [
                self.f[0] * self.t3 * self.aspect - self.r[0],
                self.f[1] * self.t3 * self.aspect - self.r[1],
                self.f[2] * self.t3 * self.aspect - self.r[2],
            ],
            [
                self.f[0] * self.t3 + self.u[0],
                self.f[1] * self.t3 + self.u[1],
                self.f[2] * self.t3 + self.u[2],
            ],
            [
                self.f[0] * self.t3 - self.u[0],
                self.f[1] * self.t3 - self.u[1],
                self.f[2] * self.t3 - self.u[2],
            ],
        ];
        let mut out: Vec<(u32, u32)> = Vec::new();
        let mut gap = false;
        for q in chunks {
            if q.cam_id != 0 && hide_cam_id == Some(q.cam_id) {
                gap = true;
                continue;
            }
            let dx = q.center[0] - self.e[0];
            let dy = q.center[1] - self.e[1];
            let dz = q.center[2] - self.e[2];
            let mut visible = true;
            for p in &planes {
                if dx * p[0]
                    + dy * p[1]
                    + dz * p[2]
                    + q.half[0] * p[0].abs()
                    + q.half[1] * p[1].abs()
                    + q.half[2] * p[2].abs()
                    < 0.0
                {
                    visible = false;
                    break;
                }
            }
            if visible {
                let w = dx * self.f[0] + dy * self.f[1] + dz * self.f[2];
                let h = q.half[0] * self.f[0].abs()
                    + q.half[1] * self.f[1].abs()
                    + q.half[2] * self.f[2].abs();
                visible = w + h > self.near && w - h < self.far;
            }
            if !visible {
                continue;
            }
            if let Some(last) = out.last_mut() {
                if !gap && q.first >= last.0 + last.1 && q.first - (last.0 + last.1) < 240 {
                    last.1 = q.first + q.count - last.0;
                    continue;
                }
            }
            out.push((q.first, q.count));
            gap = false;
        }
        out
    }
}

pub fn hit_tri(o: [f64; 3], d: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let f = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let p = [
        d[1] * f[2] - d[2] * f[1],
        d[2] * f[0] - d[0] * f[2],
        d[0] * f[1] - d[1] * f[0],
    ];
    let det = dot3(e, p);
    if det.abs() < 1e-9 {
        return 1e9;
    }
    let tt = [o[0] - a[0], o[1] - a[1], o[2] - a[2]];
    let u = dot3(tt, p) / det;
    if !(0.0..=1.0).contains(&u) {
        return 1e9;
    }
    let q = [
        tt[1] * e[2] - tt[2] * e[1],
        tt[2] * e[0] - tt[0] * e[2],
        tt[0] * e[1] - tt[1] * e[0],
    ];
    let v = dot3(d, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return 1e9;
    }
    let s = dot3(f, q) / det;
    if s > 0.0 { s } else { 1e9 }
}

/* ---- Mesh Builder Accumulator ---- */

struct MeshBuilder {
    verts: Vec<TriVert>,
    chunks: Vec<MeshChunk>,
    ch0: usize,
}

impl MeshBuilder {
    fn new() -> Self {
        Self {
            verts: Vec::with_capacity(65536),
            chunks: Vec::with_capacity(256),
            ch0: 0,
        }
    }

    #[inline]
    fn tri(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], k: f32) {
        self.verts.push(TriVert { x: a[0] as f32, y: a[1] as f32, z: a[2] as f32, packed_color: k });
        self.verts.push(TriVert { x: b[0] as f32, y: b[1] as f32, z: b[2] as f32, packed_color: k });
        self.verts.push(TriVert { x: c[0] as f32, y: c[1] as f32, z: c[2] as f32, packed_color: k });
    }

    #[inline]
    fn quad(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], k: f32) {
        self.tri(a, b, c, k);
        self.tri(a, c, d, k);
    }

    fn piece(&mut self, cam_id: u64) {
        let end = self.verts.len();
        if end == self.ch0 {
            return;
        }
        let (mut x0, mut y0, mut z0) = (1e9_f64, 1e9_f64, 1e9_f64);
        let (mut x1, mut y1, mut z1) = (-1e9_f64, -1e9_f64, -1e9_f64);
        for v in &self.verts[self.ch0..end] {
            let (vx, vy, vz) = (v.x as f64, v.y as f64, v.z as f64);
            x0 = x0.min(vx);
            x1 = x1.max(vx);
            y0 = y0.min(vy);
            y1 = y1.max(vy);
            z0 = z0.min(vz);
            z1 = z1.max(vz);
        }
        self.chunks.push(MeshChunk {
            first: self.ch0 as u32,
            count: (end - self.ch0) as u32,
            center: [(x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5],
            half: [(x1 - x0) * 0.5, (y1 - y0) * 0.5, (z1 - z0) * 0.5],
            cam_id,
        });
        self.ch0 = end;
    }

    fn box3(
        &mut self,
        f: &Frame3,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        e: f64,
        g: f64,
        k: f32,
        k2: Option<f32>,
    ) {
        let p = [
            f.at(a, c, e),
            f.at(b, c, e),
            f.at(b, d, e),
            f.at(a, d, e),
            f.at(a, c, g),
            f.at(b, c, g),
            f.at(b, d, g),
            f.at(a, d, g),
        ];
        self.quad(p[4], p[5], p[6], p[7], k2.unwrap_or(k));
        self.quad(p[0], p[1], p[2], p[3], k);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad(p[i], p[j], p[j + 4], p[i + 4], k);
        }
    }

    fn cone3(
        &mut self,
        f: &Frame3,
        x: f64,
        y: f64,
        z0: f64,
        z1: f64,
        r0: f64,
        r1: f64,
        n: usize,
        k: f32,
        dx: f64,
        dy: f64,
    ) {
        for i in 0..n {
            let a = (i as f64 / n as f64) * TAU;
            let b = ((i + 1) as f64 / n as f64) * TAU;
            let pa = f.at(x + a.cos() * r0, y + a.sin() * r0, z0);
            let pc = f.at(x + b.cos() * r0, y + b.sin() * r0, z0);
            let pd = f.at(x + b.cos() * r1 + dx, y + b.sin() * r1 + dy, z1);
            let pe = f.at(x + a.cos() * r1 + dx, y + a.sin() * r1 + dy, z1);
            if r1 > 1e-6 {
                self.quad(pa, pc, pd, pe, k);
                self.tri(pe, pd, f.at(x + dx, y + dy, z1), k);
            } else {
                self.tri(pa, pc, pe, k);
            }
        }
    }

    fn ball3(&mut self, f: &Frame3, x: f64, y: f64, z: f64, r: f64, k: f32, spike: Option<f32>) {
        let n = 8usize;
        let m = 5usize;
        let pt = |i: usize, j: usize| {
            let a = (i as f64 / n as f64) * TAU;
            let b = (j as f64 / m as f64) * PI;
            f.at(
                x + a.cos() * b.sin() * r,
                y + a.sin() * b.sin() * r,
                z + b.cos() * r,
            )
        };
        for i in 0..n {
            for j in 0..m {
                self.quad(pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1), k);
            }
        }
        if let Some(sk) = spike {
            for i in 0..n {
                for j in 1..m {
                    let a = ((i as f64 + 0.5) / n as f64) * TAU;
                    let b = (j as f64 / m as f64) * PI;
                    let u = [a.cos() * b.sin(), a.sin() * b.sin(), b.cos()];
                    let q = |d: f64, s: f64, tt: f64| {
                        f.at(
                            x + u[0] * r * d - a.sin() * s,
                            y + u[1] * r * d + a.cos() * s,
                            z + u[2] * r * d + tt,
                        )
                    };
                    self.tri(q(0.9, -r * 0.14, 0.0), q(0.9, r * 0.14, 0.0), q(1.45, 0.0, 0.0), sk);
                    self.tri(q(0.9, 0.0, -r * 0.14), q(0.9, 0.0, r * 0.14), q(1.45, 0.0, 0.0), sk);
                }
            }
        }
    }

    fn disc3(&mut self, f: &Frame3, z: f64, r: f64, tt: f64, teeth: usize, k: f32, k2: f32) {
        let pt = |i: usize, x: f64| {
            let a = (i as f64 / (teeth * 2) as f64) * TAU;
            let q = if i % 2 == 1 { r * 0.8 } else { r };
            f.at(x, a.cos() * q, z + a.sin() * q)
        };
        for i in 0..teeth * 2 {
            for x in [-tt, tt] {
                self.tri(f.at(x, 0.0, z), pt(i, x), pt(i + 1, x), k);
            }
            self.quad(pt(i, -tt), pt(i + 1, -tt), pt(i + 1, tt), pt(i, tt), k2);
        }
        let hub = |i: usize, x: f64| {
            let a = (i as f64 / 12.0) * TAU;
            f.at(x, a.cos() * r * 0.25, z + a.sin() * r * 0.25)
        };
        let red1 = kh("#d5382b");
        let red2 = kh("#8a2119");
        for i in 0..12 {
            for x in [-tt * 1.6, tt * 1.6] {
                self.tri(f.at(x, 0.0, z), hub(i, x), hub(i + 1, x), red1);
                self.quad(hub(i, x), hub(i + 1, x), hub(i + 1, 0.0), hub(i, 0.0), red2);
            }
        }
    }

    fn flat_poly(&mut self, x: f64, y: f64, z: f64, a: f64, u: f64, v: f64, n: usize, k: f32) {
        let co = a.cos();
        let si = a.sin();
        let p = |i: usize| {
            let q = (i as f64 / n as f64) * TAU;
            let e = q.cos() * u;
            let f = q.sin() * v;
            [x + e * co - f * si, y + e * si + f * co, z]
        };
        let p0 = p(0);
        for i in 1..n.saturating_sub(1) {
            self.tri(p0, p(i), p(i + 1), k);
        }
    }

    fn tuft(&mut self, x: f64, y: f64, z: f64, h: f64) {
        let a = (x * 7.0 + y * 3.0) % TAU;
        let k1 = kh("#a7d177");
        let k2 = kh("#7fb354");
        for i in 0..3 {
            let q = a + i as f64 * 2.1;
            let c = q.cos() * h * 0.22;
            let s = q.sin() * h * 0.22;
            self.tri(
                [x - s, y + c, z],
                [x + s, y - c, z],
                [x + c * 2.0, y + s * 2.0, z + h],
                if i % 2 == 1 { k1 } else { k2 },
            );
        }
    }
}

#[derive(Clone, Copy)]
struct Frame3 {
    x: f64,
    y: f64,
    z: f64,
    c: f64,
    n: f64,
    s: f64,
}

impl Frame3 {
    fn new(x: f64, y: f64, z: f64, a: f64, s: f64) -> Self {
        Self {
            x,
            y,
            z,
            c: a.cos() * s,
            n: a.sin() * s,
            s,
        }
    }
    #[inline]
    fn at(&self, u: f64, v: f64, w: f64) -> [f64; 3] {
        [
            self.x + u * self.c - v * self.n,
            self.y + u * self.n + v * self.c,
            self.z + w * self.s,
        ]
    }
}

#[inline]
fn kh(hex: &str) -> f32 {
    pack_rgb(parse_hex_u8(hex))
}

fn road_color_hex<'a>(r: &'a Road) -> &'a str {
    if r.is_wet() {
        if r.liq.as_deref() == Some("custom") {
            return r.lc.as_deref().unwrap_or("#35c4b5");
        }
        return liquid_color_look(r).c;
    }
    kind_color(&r.kind)
}

/* ---- Master 3D Scene Container ---- */

#[derive(Debug, Default)]
pub struct Scene3D {
    pub land: Option<LandField>,
    pub land_verts: Vec<TriVert>,
    pub land_chunks: Vec<MeshChunk>,
    pub body_verts: Vec<TriVert>,
    pub body_chunks: Vec<MeshChunk>,
    pub grid_lines: Vec<LineInst>,
    pub edge_lines: Vec<LineInst>,
    pub sections: HashMap<u64, RoadSection>,
    pub tops: Vec<[[f64; 3]; 3]>,
    pub land_dirty: bool,
    pub mesh_dirty: bool,
    pub lines_dirty: bool,
    pub land_version: u64,
    pub body_version: u64,
    pub lines_version: u64,
}

impl Scene3D {
    pub fn new() -> Self {
        Self {
            land_dirty: true,
            mesh_dirty: true,
            lines_dirty: true,
            ..Self::default()
        }
    }

    pub fn mark_all_dirty(&mut self) {
        self.land_dirty = true;
        self.mesh_dirty = true;
        self.lines_dirty = true;
    }

    pub fn mark_mesh_dirty(&mut self) {
        self.mesh_dirty = true;
        self.lines_dirty = true;
    }

    pub fn ground_at(&self, x: f64, y: f64) -> f64 {
        self.land.as_ref().map(|l| l.ground_at(x, y)).unwrap_or(-2.0)
    }

    pub fn arena_z_at(doc: &TrackDoc, x: f64, y: f64, skip_id: Option<u64>) -> Option<f64> {
        let mut top: Option<f64> = None;
        for it in &doc.items {
            if it.t != "arena" || it.is_hidden() || skip_id == Some(it.id) {
                continue;
            }
            let poly = arena_poly(it);
            if pt_in_poly(&poly, x, y) {
                let h = it.h.unwrap_or(0.0);
                top = Some(top.map_or(h, |cur| cur.max(h)));
            }
        }
        top
    }

    pub fn base_item_z(&self, doc: &TrackDoc, cache: &mut GeoCache, it: &TrackItem) -> f64 {
        if it.t == "arena" {
            return it.h.unwrap_or(0.0);
        }
        if let Some(rid) = it.r {
            if let Some(r) = doc.road(rid) {
                let g = cache.get(r).clone();
                return surf_z(r, &g, it.s.unwrap_or(0.0), it.side.unwrap_or(0.0));
            }
        }
        if it.t != "mount" {
            if let Some(az) = Self::arena_z_at(doc, it.x, it.y, Some(it.id)) {
                return az + 0.15;
            }
        }
        let g = self.ground_at(it.x, it.y);
        if it.gnd == Some(true) {
            if let Some(land) = &self.land {
                if let Some(up) = &land.up {
                    return g - land.bilinear(up, it.x, it.y);
                }
            }
        }
        g
    }

    pub fn item_z(&self, doc: &TrackDoc, cache: &mut GeoCache, it: &TrackItem) -> f64 {
        if it.t == "arena" {
            return it.h.unwrap_or(0.0);
        }
        self.base_item_z(doc, cache, it) + it.z_off.unwrap_or(0.0)
    }

    pub fn top_z(&self, doc: &TrackDoc, cache: &mut GeoCache, x: f64, y: f64) -> f64 {
        let mut best = self.ground_at(x, y);
        if let Some(az) = Self::arena_z_at(doc, x, y, None) {
            best = best.max(az);
        }
        for r in &doc.roads {
            if r.is_hidden() || r.is_ball() || r.is_wet() {
                continue;
            }
            let g = cache.get(r).clone();
            if let Some(hit) = near_road(r, &g, x, y, 40.0) {
                if hit.d < hit.w * 0.5 + 0.5 {
                    best = best.max(surf_z(r, &g, hit.s, hit.side));
                }
            }
            if inside_road(r, &g, x, y) {
                best = best.max(r.pts.first().map(|p| p[2]).unwrap_or(0.0));
            }
        }
        best
    }

    pub fn scene_box(&self, doc: &TrackDoc, cache: &mut GeoCache) -> ([f64; 3], [f64; 3]) {
        let b = doc_bounds(doc, cache);
        let z0 = self.land.as_ref().map(|l| l.base - 10.0).unwrap_or(-20.0);
        let mut z1 = 40.0_f64;
        for r in &doc.roads {
            for p in &r.pts {
                z1 = z1.max(p[2] + 15.0);
            }
        }
        for it in &doc.items {
            z1 = z1.max(it.h.unwrap_or(20.0) + it.z_off.unwrap_or(0.0) + 10.0);
        }
        ([b[0], b[1], z0], [b[2], b[3], z1])
    }

    pub fn pick3(&self, cam: &CameraFrame, sx: f64, sy: f64, plane_z: Option<f64>) -> Pick3Hit {
        let o = cam.e;
        let d = cam.ray(sx, sy);
        let at_t = |t: f64| [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
        if let Some(pz) = plane_z {
            if d[2].abs() > 1e-7 {
                let t = (pz - o[2]) / d[2];
                if t > 0.0 && t < cam.far {
                    let p = at_t(t);
                    return Pick3Hit { x: p[0], y: p[1], z: p[2], hit: true };
                }
            }
            let p = at_t(cam.d);
            return Pick3Hit { x: p[0], y: p[1], z: pz, hit: false };
        }
        let mut best_t = 1e9_f64;
        for sec in self.sections.values() {
            let n = sec.l.len();
            for i in 0..n.saturating_sub(1) {
                if sec.off[i] {
                    continue;
                }
                best_t = best_t.min(hit_tri(o, d, sec.l[i], sec.r[i], sec.r[i + 1]));
                best_t = best_t.min(hit_tri(o, d, sec.l[i], sec.r[i + 1], sec.l[i + 1]));
            }
        }
        for tri in &self.tops {
            best_t = best_t.min(hit_tri(o, d, tri[0], tri[1], tri[2]));
        }
        let end = best_t.min(cam.far);
        let mut a = 0.0_f64;
        let mut t = 1.0_f64;
        while t < end {
            let p = at_t(t);
            if p[2] < self.ground_at(p[0], p[1]) {
                let (mut lo, mut hi) = (a, t);
                for _ in 0..14 {
                    let mid = (lo + hi) * 0.5;
                    let q = at_t(mid);
                    if q[2] < self.ground_at(q[0], q[1]) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                best_t = best_t.min(hi);
                break;
            }
            a = t;
            t += 1.5 + t * 0.015;
        }
        let mut hit = best_t < 1e8;
        if !hit {
            let base = self.land.as_ref().map(|l| l.base).unwrap_or(0.0);
            if d[2].abs() > 1e-7 {
                let tp = (base - o[2]) / d[2];
                if tp > 0.0 && tp < cam.far {
                    best_t = tp;
                    hit = true;
                } else {
                    best_t = cam.d;
                }
            } else {
                best_t = cam.d;
            }
        }
        let p = at_t(best_t);
        Pick3Hit { x: p[0], y: p[1], z: p[2], hit }
    }

    pub fn ensure_built(
        &mut self,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        live_road: Option<&Road>,
        show_slope: bool,
        show_secrets: bool,
        imul: f64,
        view_k: f64,
        dragging_skip_land: bool,
    ) {
        if self.land_dirty && (!dragging_skip_land || self.land.is_none()) {
            self.rebuild_land(doc, cache);
        }
        if self.mesh_dirty {
            self.rebuild_body(doc, cache, live_road, show_slope, show_secrets, imul, view_k);
        }
        if self.lines_dirty {
            self.rebuild_lines(doc, cache);
        }
    }

    pub fn land_f32_slice(&self) -> &[f32] {
        bytemuck::cast_slice(&self.land_verts)
    }

    pub fn body_f32_slice(&self) -> &[f32] {
        bytemuck::cast_slice(&self.body_verts)
    }

    fn rebuild_land(&mut self, doc: &TrackDoc, cache: &mut GeoCache) {
        let b = doc_bounds(doc, cache);
        let x = b[0] - 180.0;
        let y = b[1] - 180.0;
        let w = b[2] - b[0] + 360.0;
        let h_span = b[3] - b[1] + 360.0;
        let c = (w.max(h_span) / 92.0).max(8.0);
        let n = (w / c).ceil() as usize + 1;
        let m = (h_span / c).ceil() as usize + 1;
        let mut h = vec![0.0_f64; n * m];

        let mut base = 1e9_f64;
        let mut src: Vec<[f64; 3]> = Vec::new();
        for r in &doc.roads {
            if r.is_pool() || r.air == Some(true) || r.is_ball() || r.is_hidden() {
                continue;
            }
            let g = cache.get(r).clone();
            let step = (r.pts.len() / 90).max(1);
            for (i, p) in r.pts.iter().enumerate() {
                base = base.min(p[2]);
                if i % step != 0 || r.kind == "wood" || r.kind == "metal" {
                    continue;
                }
                let s = g.s[(i * SUB).min(g.n.saturating_sub(1))];
                if r.feats.iter().any(|f| {
                    (f.t.starts_with("br") || f.t == "gap" || f.t == "tun") && has_feat(r, &g, f, s)
                }) {
                    continue;
                }
                src.push([p[0], p[1], p[2]]);
            }
        }
        for it in &doc.items {
            if it.t == "arena" && it.h.unwrap_or(0.0) <= 4.0 {
                base = base.min(it.h.unwrap_or(0.0) - 1.0);
            }
        }
        base = if base > 1e8 { -1.5 } else { base - 2.0 };

        for j in 0..m {
            let gy = y + j as f64 * c;
            for i in 0..n {
                let gx = x + i as f64 * c;
                let mut a = 0.0;
                let mut q = 0.0;
                let mut min_d2 = 1e12_f64;
                for p in &src {
                    let dx = p[0] - gx;
                    let dy = p[1] - gy;
                    let e = dx * dx + dy * dy;
                    let v = 1.0 / ((e + 60.0) * (e + 60.0));
                    a += v * p[2];
                    q += v;
                    if e < min_d2 {
                        min_d2 = e;
                    }
                }
                let z = if q > 0.0 {
                    let avg = a / q - 1.2;
                    avg + (base - avg) * ss((min_d2.sqrt() - 35.0) / 280.0)
                } else {
                    base
                };
                h[j * n + i] = z;
            }
        }

        let apply_near = |h: &mut [f64], cx: f64, cy: f64, rad: f64, f: &dyn Fn(&mut f64, usize, f64)| {
            let r2 = rad * rad;
            let j0 = ((cy - rad - y) / c).floor().max(0.0) as usize;
            let j1 = (((cy + rad - y) / c).ceil().max(0.0) as usize).min(m - 1);
            let i0 = ((cx - rad - x) / c).floor().max(0.0) as usize;
            let i1 = (((cx + rad - x) / c).ceil().max(0.0) as usize).min(n - 1);
            for j in j0..=j1 {
                let dy = y + j as f64 * c - cy;
                let dy2 = dy * dy;
                for i in i0..=i1 {
                    let dx = x + i as f64 * c - cx;
                    let d2 = dx * dx + dy2;
                    if d2 <= r2 {
                        let q = j * n + i;
                        f(&mut h[q], q, d2.sqrt());
                    }
                }
            }
        };

        for o in &doc.items {
            if o.is_hidden() {
                continue;
            }
            if item_def(&o.t).is_some_and(|d| d.group == "ground") {
                let sign = if o.t == "ghump" { 1.0 } else { -1.0 };
                let rad = (o.size * 0.5).max(1.0);
                let oh = o.h.unwrap_or(6.0);
                apply_near(&mut h, o.x, o.y, rad, &|cell, _, d| {
                    *cell += sign * oh * ss((1.0 - d / rad) / 0.8);
                });
            } else if o.t == "mount" {
                let rad = (if o.size > 0.0 { o.size } else { 120.0 }) * 0.72;
                let mh = o.h.unwrap_or(80.0);
                apply_near(&mut h, o.x, o.y, rad, &|cell, _, d| {
                    let tt = 1.0 - d / rad;
                    *cell += mh * 0.28 * ss(tt);
                });
            }
        }

        // Waterfall terrain step shaping
        let mut wfall_steps: Vec<(u64, RoadFeat, f64, f64, f64, f64, f64, f64)> = Vec::new();
        for r in &doc.roads {
            if !r.is_wet() || r.is_hidden() {
                continue;
            }
            let g = cache.get(r).clone();
            for f in &r.feats {
                if f.t == "wfall" {
                    let p = sample_at(r, &g, f.a);
                    let q = sample_at(r, &g, f.b);
                    wfall_steps.push((r.id, f.clone(), p.x, p.y, p.z, p.a, p.w, q.z));
                }
            }
        }
        for &(_, _, px, py, pz, pa, pw, qz) in &wfall_steps {
            let rad = (pw * 2.2).clamp(35.0, 90.0);
            let ca = pa.cos();
            let sa = pa.sin();
            apply_near(&mut h, px, py, rad, &|cell, k, d| {
                let gx = x + (k % n) as f64 * c;
                let gy = y + (k / n) as f64 * c;
                let e = (gx - px) * ca + (gy - py) * sa;
                let z = pz + (qz - pz) * (e / c + 0.4).clamp(0.0, 1.0) - 0.8;
                *cell += (z - *cell) * ss(((1.0 - d / rad) * 1.8).clamp(0.0, 1.0));
            });
        }

        // Snapshot mountain base heights before road carving
        let temp_land = LandField {
            x,
            y,
            c,
            n,
            m,
            h: h.clone(),
            h1: Vec::new(),
            up: None,
            base,
            pools: Vec::new(),
            mount_bases: HashMap::new(),
        };
        let mut mount_bases = HashMap::new();
        for it in &doc.items {
            if it.t == "mount" {
                mount_bases.insert(it.id, [it.x, it.y, temp_land.bilinear(&temp_land.h, it.x, it.y) - 6.0]);
            }
        }

        // Lifted objects with ground-follow (`gnd: true`)
        let has_gnd = doc.items.iter().any(|i| i.gnd == Some(true) && i.z_off.unwrap_or(0.0) != 0.0 && i.r.is_none());
        let h0_snap = if has_gnd { Some(h.clone()) } else { None };
        let mut up_grid = if has_gnd { Some(vec![0.0_f64; n * m]) } else { None };
        if let Some(ref mut up) = up_grid {
            for it in &doc.items {
                let zo = it.z_off.unwrap_or(0.0);
                if it.gnd != Some(true) || zo == 0.0 || it.r.is_some() {
                    continue;
                }
                let rad = it
                    .w
                    .map(|ww| ww.hypot(it.d.unwrap_or(ww)))
                    .unwrap_or(it.size.max(10.0))
                    * 0.5
                    + c;
                let out = (zo.abs() * 1.6).max(2.0 * c);
                let total_r = rad + out;
                let j0 = ((it.y - total_r - y) / c).floor().max(0.0) as usize;
                let j1 = (((it.y + total_r - y) / c).ceil().max(0.0) as usize).min(m - 1);
                let i0 = ((it.x - total_r - x) / c).floor().max(0.0) as usize;
                let i1 = (((it.x + total_r - x) / c).ceil().max(0.0) as usize).min(n - 1);
                for j in j0..=j1 {
                    let dy = y + j as f64 * c - it.y;
                    for i in i0..=i1 {
                        let dx = x + i as f64 * c - it.x;
                        let d = dx.hypot(dy);
                        if d <= total_r {
                            let v = zo * ss(1.0 - (d - rad) / out);
                            let q = j * n + i;
                            if v.abs() > up[q].abs() {
                                up[q] = v;
                            }
                        }
                    }
                }
            }
            for q in 0..up.len() {
                h[q] += up[q];
            }
        }

        // Road & arena carving
        for r in &doc.roads {
            if r.is_pool() || r.is_ball() || r.is_hidden() {
                continue;
            }
            let g = cache.get(r).clone();
            let mut i = 0;
            while i < g.n {
                let mut extra = 0.0_f64;
                let mut lo = if r.is_wet() { low_of(r) + r.deep.unwrap_or(2.0) } else { 1.2 };
                for f in &r.feats {
                    if has_feat(r, &g, f, g.s[i]) {
                        if f.t == "verge" {
                            extra = extra.max(f.w.unwrap_or(10.0));
                        }
                        if f.t.starts_with("br") || f.t == "gap" {
                            lo = 5.0;
                        }
                        if f.t == "tun" {
                            lo = -99.0;
                        }
                    }
                }
                if r.kind == "wood" || r.kind == "metal" {
                    lo = lo.max(5.0);
                }
                let carve_z = g.z[i] - lo;
                let rad = g.w[i] * 0.5 + extra + c * 1.35;
                apply_near(&mut h, g.x[i], g.y[i], rad, &|cell, _, _| {
                    *cell = cell.min(carve_z);
                });
                i += 2;
            }
            if r.is_full() {
                let min_z = r.pts.iter().map(|p| p[2]).fold(1e9_f64, f64::min) - 1.2;
                for j in 0..m {
                    for i in 0..n {
                        if inside_road(r, &g, x + i as f64 * c, y + j as f64 * c) {
                            h[j * n + i] = h[j * n + i].min(min_z);
                        }
                    }
                }
            }
        }
        for ar in &doc.items {
            if ar.t != "arena" || ar.is_hidden() {
                continue;
            }
            let poly = arena_poly(ar);
            let z_lim = ar.h.unwrap_or(0.0) - 0.8;
            let rad = (if ar.size > 0.0 { ar.size } else { 180.0 }) * 0.65;
            apply_near(&mut h, ar.x, ar.y, rad, &|cell, q, _| {
                let j = q / n;
                let i = q % n;
                if pt_in_poly(&poly, x + i as f64 * c, y + j as f64 * c) {
                    *cell = cell.min(z_lim);
                }
            });
        }

        if let (Some(up), Some(h0)) = (&mut up_grid, &h0_snap) {
            for q in 0..up.len() {
                up[q] = h[q] - h0[q].min(h[q] - up[q].min(0.0));
            }
        }

        let h1 = h.clone();
        let mut field = LandField {
            x,
            y,
            c,
            n,
            m,
            h,
            h1,
            up: up_grid,
            base,
            pools: Vec::new(),
            mount_bases,
        };

        // Dig liquid pools & build terrain mesh
        let mut pool_entries = Vec::new();
        for r in &doc.roads {
            if !r.is_pool() || r.is_hidden() {
                continue;
            }
            let g = cache.get(r).clone();
            let info = build_pool_ring_info(r, &g);
            if info.ring.len() < 3 {
                continue;
            }
            // Skip if poured on top of an arena floor
            let on_arena = doc.items.iter().any(|a| {
                if a.t != "arena" || info.avg_z - low_of(r) <= a.h.unwrap_or(0.0) - 0.05 {
                    return false;
                }
                let poly = arena_poly(a);
                [0, 1, 2].iter().all(|&k| {
                    let pt = info.ring[(info.ring.len() * k) / 3];
                    pt_in_poly(&poly, pt[0], pt[1])
                })
            });
            if on_arena {
                continue;
            }
            let mut off = 0.0_f64;
            let mut idx = 0;
            while idx < info.ring.len() {
                let p = info.ring[idx];
                off = off.max((p[2] - field.land0(p[0], p[1])).abs());
                idx += 4;
            }
            let d_slope = (c * 3.0).max(off * 1.7 + c * 1.6);
            pool_entries.push(PoolDigEntry {
                road_id: r.id,
                info,
                low: low_of(r),
                deep: r.deep.unwrap_or(2.0),
                bank_hex: liquid_color_look(r).bank.to_string(),
                d_slope,
            });
        }

        let mut mesh_h = field.h1.clone();
        if !pool_entries.is_empty() {
            let mut vis_h = field.h1.clone();
            for p in &pool_entries {
                let b = p.info.bbox;
                let i0 = ((b[0] - p.d_slope - x) / c).floor().max(0.0) as usize;
                let i1 = (((b[2] + p.d_slope - x) / c).ceil().max(0.0) as usize).min(n - 1);
                let j0 = ((b[1] - p.d_slope - y) / c).floor().max(0.0) as usize;
                let j1 = (((b[3] + p.d_slope - y) / c).ceil().max(0.0) as usize).min(m - 1);
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let gx = x + i as f64 * c;
                        let gy = y + j as f64 * c;
                        let k = j * n + i;
                        let inside_p = in_ring3(&p.info.ring, gx, gy);
                        let d = if inside_p { 0.0 } else { ring_dist(&p.info.ring, gx, gy) };
                        if d >= p.d_slope {
                            continue;
                        }
                        vis_h[k] = if inside_p {
                            p.info.avg_z
                        } else {
                            p.info.avg_z + (field.h1[k] - p.info.avg_z) * ss(d / p.d_slope)
                        };
                        if d < p.d_slope - c * 1.5 {
                            mesh_h[k] = mesh_h[k].min(p.info.avg_z).min(vis_h[k]) - p.low - p.deep - 0.5;
                        }
                    }
                }
            }
            field.h = vis_h;
        }
        field.pools = pool_entries;

        let top = field.h1.iter().copied().fold(base + 1.0, f64::max);
        let bp = biome_palette(&doc.biome);
        let (low_c, mid_c, hi_c) = (bp.low, bp.mid, bp.high);
        let col_at = |z: f64| -> f32 {
            let tt = ((z - base) / (top - base).max(25.0)).clamp(0.0, 1.0) as f32;
            let rgb = if tt < 0.5 {
                mix_u8(low_c, mid_c, tt * 2.0)
            } else {
                mix_u8(mid_c, hi_c, tt * 2.0 - 1.0)
            };
            pack_rgb(rgb)
        };

        let mut mb = MeshBuilder::new();
        let mut j0 = 0;
        while j0 < m.saturating_sub(1) {
            let mut i0 = 0;
            while i0 < n.saturating_sub(1) {
                for j in j0..(j0 + 8).min(m - 1) {
                    for i in i0..(i0 + 8).min(n - 1) {
                        let pt = |da: usize, db: usize| {
                            [
                                x + (i + da) as f64 * c,
                                y + (j + db) as f64 * c,
                                mesh_h[(j + db) * n + i + da],
                            ]
                        };
                        let a = pt(0, 0);
                        let d = pt(1, 0);
                        let e = pt(1, 1);
                        let f = pt(0, 1);
                        mb.quad(a, d, e, f, col_at((a[2] + e[2]) * 0.5));
                    }
                }
                mb.piece(0);
                i0 += 8;
            }
            j0 += 8;
        }

        // Pool shoreline slopes
        for p in &field.pools {
            let bank = kh(&p.bank_hex);
            let ds = [
                0.0,
                2.4_f64.min(p.d_slope * 0.2),
                p.d_slope * 0.3,
                p.d_slope * 0.48,
                p.d_slope * 0.66,
                p.d_slope * 0.83,
                p.d_slope,
            ];
            let cols: Vec<Vec<[f64; 3]>> = p
                .info
                .rays
                .iter()
                .map(|&(o, nx, ny)| {
                    ds.iter()
                        .map(|&d| {
                            let gx = o[0] + nx * d;
                            let gy = o[1] + ny * d;
                            let z = o[2] + (field.land0(gx, gy) - o[2]) * ss(d / p.d_slope);
                            [gx, gy, z]
                        })
                        .collect()
                })
                .collect();
            for i in 0..cols.len() {
                let a = &cols[i];
                let b = &cols[(i + 1) % cols.len()];
                for j in 0..ds.len() - 1 {
                    let k = if j == 0 { bank } else { col_at((a[j][2] + b[j + 1][2]) * 0.5) };
                    mb.quad(a[j], b[j], b[j + 1], a[j + 1], k);
                }
            }
            mb.piece(0);
        }

        self.land = Some(field);
        self.land_verts = mb.verts;
        self.land_chunks = mb.chunks;
        self.land_dirty = false;
        self.land_version = self.land_version.wrapping_add(1);
    }

    fn mount_base(&self, it: &TrackItem) -> f64 {
        if let Some(land) = &self.land {
            if let Some(&b) = land.mount_bases.get(&it.id) {
                if (b[0] - it.x).abs() < 1e-4 && (b[1] - it.y).abs() < 1e-4 {
                    return b[2];
                }
            }
        }
        self.ground_at(it.x, it.y) - 6.0
    }

    fn mount_faces(&self, it: &TrackItem) -> Vec<([f64; 3], [f64; 3], [f64; 3], usize)> {
        let rad = (if it.size > 0.0 { it.size } else { 120.0 }) * 0.5;
        let h = it.h.unwrap_or(80.0);
        let seed = it.seed.unwrap_or(it.id as i64 * 17 + it.x.round() as i64);
        let n = 9usize;
        let z = self.mount_base(it);
        let mut a_ring = Vec::with_capacity(n);
        let mut c_ring = Vec::with_capacity(n);
        for j in 0..n {
            let ang = (j as f64 / n as f64) * TAU;
            let u = 0.8 + ((seed + j as i64 * 13).rem_euclid(7) as f64 / 7.0) * 0.35;
            let v = 0.34 + ((seed + j as i64 * 19).rem_euclid(5) as f64 / 5.0) * 0.16;
            a_ring.push([it.x + ang.cos() * rad * u, it.y + ang.sin() * rad * u, z]);
            c_ring.push([
                it.x + (ang + 0.18).cos() * rad * v,
                it.y + (ang + 0.18).sin() * rad * v,
                z + h * 0.64,
            ]);
        }
        let peak = [
            it.x + ((seed.rem_euclid(5) - 2) as f64) * 2.5,
            it.y + (((seed * 3).rem_euclid(5) - 2) as f64) * 2.5,
            z + h,
        ];
        let mut out = Vec::with_capacity(n * 3);
        for j in 0..n {
            let k = (j + 1) % n;
            let w = if j % 2 == 1 { 0 } else { 1 };
            out.push((a_ring[j], a_ring[k], c_ring[k], w));
            out.push((a_ring[j], c_ring[k], c_ring[j], w));
            out.push((c_ring[j], c_ring[k], peak, 2));
        }
        out
    }

    pub fn rock_above(&self, doc: &TrackDoc, x: f64, y: f64, z: f64, only_id: Option<u64>) -> f64 {
        let mut top = -1e9_f64;
        for it in &doc.items {
            if it.t != "mount" || it.is_hidden() || only_id.is_some_and(|oid| oid != it.id) {
                continue;
            }
            let rad = if it.size > 0.0 { it.size } else { 120.0 };
            if (x - it.x).hypot(y - it.y) > rad * 0.6 + 4.0 {
                continue;
            }
            for (a, b, c, _) in self.mount_faces(it) {
                let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
                if det.abs() < 1e-9 {
                    continue;
                }
                let u = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / det;
                let v = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / det;
                if u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 {
                    top = top.max(u * a[2] + v * b[2] + (1.0 - u - v) * c[2]);
                }
            }
        }
        top - z
    }

    fn rebuild_body(
        &mut self,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        live_road: Option<&Road>,
        show_slope: bool,
        show_secrets: bool,
        imul: f64,
        view_k: f64,
    ) {
        let mut mb = MeshBuilder::new();
        self.sections.clear();
        self.tops.clear();

        // 1. Arenas first (so picking TOPS has arena decks ready)
        for it in &doc.items {
            if !it.is_hidden() && it.t == "arena" {
                self.build_item_3d(&mut mb, doc, cache, it, show_secrets, imul);
                mb.piece(0);
            }
        }

        // 2. Visible roads
        for r in &doc.roads {
            if r.is_hidden() {
                continue;
            }
            self.build_road_3d(&mut mb, doc, cache, r, show_slope, imul, view_k, false);
            mb.piece(0);
        }

        // 3. Auto-joints between welded roads
        let joints = find_joints(doc, cache);
        for j in &joints {
            let Some(ra) = doc.road(j.a) else { continue };
            let base = parse_hex_u8(kind_color(&ra.kind));
            let k1 = pack_rgb(base);
            let k2 = pack_rgb(scale_u8(base, 0.62));
            let lift = |p: [f64; 3]| [p[0], p[1], p[2] + 0.015];
            for i in 1..j.rows.len() {
                let r0 = lift(j.rows[i - 1][0]);
                let r1 = lift(j.rows[i - 1][1]);
                let n0 = lift(j.rows[i][0]);
                let n1 = lift(j.rows[i][1]);
                mb.quad(r0, r1, n1, n0, k1);
                self.tops.push([r0, r1, n1]);
                self.tops.push([r0, n1, n0]);
            }
            if let Some(ref fe) = j.free_edge {
                for i in 0..fe.len().saturating_sub(1) {
                    if !j.hid.get(i).copied().unwrap_or(false) {
                        let lo = |p: [f64; 3]| [p[0], p[1], (p[2] - 2.5).min(self.ground_at(p[0], p[1]) - 0.6)];
                        mb.quad(lift(fe[i]), lift(fe[i + 1]), lo(fe[i + 1]), lo(fe[i]), k2);
                    }
                }
            }
        }
        mb.piece(0);

        // 4. Live preview road while drawing
        if let Some(lr) = live_road {
            self.build_road_3d(&mut mb, doc, cache, lr, show_slope, imul, view_k, true);
            mb.piece(0);
        }

        // 5. All other items
        for it in &doc.items {
            if !it.is_hidden() && it.t != "arena" {
                self.build_item_3d(&mut mb, doc, cache, it, show_secrets, imul);
                mb.piece(if it.t == "cam_pin" { it.id } else { 0 });
            }
        }

        self.body_verts = mb.verts;
        self.body_chunks = mb.chunks;
        self.mesh_dirty = false;
        self.body_version = self.body_version.wrapping_add(1);
    }

    fn build_road_3d(
        &mut self,
        mb: &mut MeshBuilder,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        r: &Road,
        show_slope: bool,
        imul: f64,
        view_k: f64,
        is_live: bool,
    ) {
        let g = if is_live { crate::road_geo::build_geo(r) } else { cache.get(r).clone() };
        if g.n < 2 {
            return;
        }
        let n = g.n;
        let mut l_pts = Vec::with_capacity(n);
        let mut r_pts = Vec::with_capacity(n);
        let mut off = vec![false; n];
        for i in 0..n {
            let [el, er] = if !r.feats.is_empty() || g.own {
                lean_at(r, &g, g.s[i], g.w[i])
            } else {
                [0.0, 0.0]
            };
            l_pts.push([g.lx[i], g.ly[i], g.z[i] + el]);
            r_pts.push([g.rx[i], g.ry[i], g.z[i] + er]);
            if i + 1 < n {
                let sm = (g.s[i] + g.s[i + 1]) * 0.5;
                if r.feats.iter().any(|f| f.t == "gap" && has_feat(r, &g, f, sm)) {
                    off[i] = true;
                }
            }
        }
        if !is_live {
            self.sections.insert(r.id, RoadSection { l: l_pts.clone(), r: r_pts.clone(), off: off.clone() });
        }

        // Ball way
        if r.is_ball() {
            self.build_ball_way_3d(mb, doc, cache, r, &g, imul);
            return;
        }

        // Liquid pool
        if r.is_pool() {
            self.build_pool_3d(mb, doc, r, &g, is_live);
            return;
        }

        let lq = liquid_color_look(r);
        let low3 = low_of(r);
        let wood = r.kind == "wood";
        let metal = r.kind == "metal";
        let field = r.kind == "field";
        let river = r.kind == "river";
        let rail = r.kind == "rail";
        let base_rgb = parse_hex_u8(road_color_hex(r));

        let low_z = |p: [f64; 3], br: bool| {
            if br || r.air == Some(true) {
                p[2] - if wood { 1.3 } else { 2.2 }
            } else {
                (p[2] - 2.5).min(self.ground_at(p[0], p[1]) - 0.6)
            }
        };

        for i in 0..n - 1 {
            if i % 24 == 0 {
                mb.piece(0);
            }
            if off[i] {
                continue;
            }
            let s = (g.s[i] + g.s[i + 1]) * 0.5;
            let mut c = base_rgb;
            let mut br = wood || metal;
            let mut tp: Option<&str> = None;
            let mut patch_cond = r.cond.as_deref().unwrap_or("dry");
            for f in &r.feats {
                if has_feat(r, &g, f, s) {
                    let fd = feat_def(&f.t);
                    if f.t.starts_with("br") {
                        br = true;
                        tp = Some(f.t.as_str());
                        if let Some(d) = fd {
                            c = parse_hex_u8(d.color);
                        }
                    } else if f.t == "tun" {
                        tp = Some("tun");
                    } else if f.t == "wet" {
                        patch_cond = "wet";
                    } else if f.t == "ice" {
                        patch_cond = "ice";
                    } else if f.t == "block" {
                        c = mix_u8(c, [255, 75, 58], 0.55);
                    } else if let Some(d) = fd {
                        if d.step != 0 || d.bell != 0 {
                            c = mix_u8(c, parse_hex_u8(d.color), 0.5);
                        } else if d.tilt != 0 {
                            c = mix_u8(c, parse_hex_u8(d.color), 0.35);
                        }
                    }
                }
            }
            if !river && !rail && !field {
                if patch_cond == "wet" {
                    c = mix_u8(scale_u8(c, 0.62), [46, 118, 176], if i % 3 == 0 { 0.34 } else { 0.16 });
                } else if patch_cond == "ice" {
                    c = mix_u8(c, [186, 240, 255], if i % 2 == 0 { 0.68 } else { 0.56 });
                }
            }
            let sl = (g.z[i + 1] - g.z[i]) / (g.s[i + 1] - g.s[i]).max(1e-6);
            if !river && !rail && show_slope && sl.abs() > 0.035 {
                c = mix_u8(c, if sl > 0.0 { [255, 154, 77] } else { [74, 168, 245] }, 0.4);
            }
            let wv = if river {
                if i % 2 == 1 { 1.08 } else { 0.92 }
            } else if wood || matches!(tp, Some("brw" | "brl")) {
                if i % 2 == 1 { 1.07 } else { 0.88 }
            } else {
                1.0 + (((i * 37) % 7) as f64 - 3.0) * 0.012
            };
            c = scale_u8(c, wv as f32);

            let a = l_pts[i];
            let b = r_pts[i];
            let d = r_pts[i + 1];
            let e = l_pts[i + 1];
            let k = pack_rgb(c);
            let k2 = pack_rgb(scale_u8(c, 0.62));

            if river {
                if r.feats.iter().any(|f| f.t == "wfall" && s > f.a && s < f.b) {
                    let cols = if r.liq.is_some() {
                        [0.9, 0.35, 0.6, 0.15].map(|v| pack_rgb(mix_u8(parse_hex_u8(lq.c), parse_hex_u8(lq.hi), v)))
                    } else {
                        [kh("#f1faff"), kh("#b5dff5"), kh("#dcf2fd"), kh("#8fcaec")]
                    };
                    let interp = |p: [f64; 3], q: [f64; 3], u: f64| {
                        [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u, p[2] + (q[2] - p[2]) * u - low3]
                    };
                    for j in 0..12 {
                        let u0 = j as f64 / 12.0;
                        let u1 = (j + 1) as f64 / 12.0;
                        mb.quad(interp(a, b, u0), interp(a, b, u1), interp(e, d, u1), interp(e, d, u0), cols[(j * 7) % 4]);
                    }
                    continue;
                }
                let wa = [a[0], a[1], a[2] - low3];
                let wb = [b[0], b[1], b[2] - low3];
                let wd = [d[0], d[1], d[2] - low3];
                let we = [e[0], e[1], e[2] - low3];
                mb.quad(wa, wb, wd, we, k);
                let bk = kh(lq.bank);
                mb.quad(a, e, we, wa, bk);
                mb.quad(b, d, wd, wb, bk);
                if i % 3 == 0 {
                    let m1 = [(wa[0] + wb[0]) * 0.5, (wa[1] + wb[1]) * 0.5, wa[2] + 0.12];
                    let m2 = [(we[0] + wd[0]) * 0.5, (we[1] + wd[1]) * 0.5, we[2] + 0.12];
                    let dx = wb[0] - wa[0];
                    let dy = wb[1] - wa[1];
                    let l = dx.hypot(dy).max(1.0);
                    let fx = (dx / l) * 1.1;
                    let fy = (dy / l) * 1.1;
                    mb.quad(
                        [m1[0] - fx, m1[1] - fy, m1[2]],
                        [m1[0] + fx, m1[1] + fy, m1[2]],
                        [m2[0] + fx, m2[1] + fy, m2[2]],
                        [m2[0] - fx, m2[1] - fy, m2[2]],
                        kh(lq.hi),
                    );
                }
                continue;
            }

            mb.quad(a, b, d, e, k);
            let za = low_z(a, br);
            let zb = low_z(b, br);
            let zd = low_z(d, br);
            let ze = low_z(e, br);
            mb.quad(a, e, [e[0], e[1], ze], [a[0], a[1], za], k2);
            mb.quad(b, d, [d[0], d[1], zd], [b[0], b[1], zb], k2);
            if br {
                mb.quad([a[0], a[1], za], [b[0], b[1], zb], [d[0], d[1], zd], [e[0], e[1], ze], k2);
            }
            let pv: isize = if i > 0 { i as isize - 1 } else if r.closed { n as isize - 2 } else { -1 };
            let nx: isize = if i + 2 < n { i as isize + 1 } else if r.closed { 0 } else { -1 };
            if pv < 0 || off[pv as usize] {
                mb.quad(a, b, [b[0], b[1], zb], [a[0], a[1], za], k2);
            }
            if nx < 0 || off[nx as usize] {
                mb.quad(e, d, [d[0], d[1], zd], [e[0], e[1], ze], k2);
            }

            if rail {
                let rail_k = kh("#d8e2eb");
                for f_off in [0.26_f64, 0.74] {
                    let ptl = |p: [f64; 3], o: [f64; 3], t: f64| {
                        [p[0] + (o[0] - p[0]) * t, p[1] + (o[1] - p[1]) * t, p[2] + (o[2] - p[2]) * t + 0.55]
                    };
                    mb.quad(ptl(a, b, f_off - 0.03), ptl(a, b, f_off + 0.03), ptl(e, d, f_off + 0.03), ptl(e, d, f_off - 0.03), rail_k);
                }
            }

            if br {
                let is_steel = tp == Some("brs") || metal;
                let kr = kh(if is_steel { "#d5dce0" } else { "#d9a05f" });
                let ks = kh(if is_steel { "#838f99" } else { "#8a5a2c" });
                let rh = if tp == Some("brs") { 1.5 } else { 1.1 };
                for (p, o, p2, o2) in [(a, b, e, d), (b, a, d, e)] {
                    let w = g.w[i].max(1.0);
                    let u1 = [p[0] + (o[0] - p[0]) * 0.6 / w, p[1] + (o[1] - p[1]) * 0.6 / w, p[2] + (o[2] - p[2]) * 0.6 / w];
                    let u2 = [p2[0] + (o2[0] - p2[0]) * 0.6 / w, p2[1] + (o2[1] - p2[1]) * 0.6 / w, p2[2] + (o2[2] - p2[2]) * 0.6 / w];
                    let up = |v: [f64; 3]| [v[0], v[1], v[2] + rh];
                    mb.quad(p, p2, up(p2), up(p), ks);
                    mb.quad(u1, u2, up(u2), up(u1), ks);
                    mb.quad(up(p), up(p2), up(u2), up(u1), kr);
                }
                let p_step = if tp == Some("brs") { 8 } else { 5 };
                if i % p_step == 2 {
                    for (p, o) in [(a, b), (b, a)] {
                        let w = g.w[i].max(1.0);
                        let px = p[0] + (o[0] - p[0]) * 1.6 / w;
                        let py = p[1] + (o[1] - p[1]) * 1.6 / w;
                        let gz = self.ground_at(px, py) - 1.0;
                        let top_z = p[2] - 1.0;
                        if top_z - gz >= 2.0 {
                            let f = Frame3::new(px, py, 0.0, (o[1] - p[1]).atan2(o[0] - p[0]), 1.0);
                            let ph = if tp == Some("brs") { 1.8 } else { 0.6 };
                            mb.box3(&f, -ph, ph, -ph, ph, gz, top_z, ks, None);
                        }
                    }
                }
            }

            if tp == Some("tun") && i % 4 < 2 {
                let m_seg = 8usize;
                let arc = |p: [f64; 3], o: [f64; 3], w: f64, rr: f64, j: usize| {
                    let v = (j as f64 / m_seg as f64) * PI;
                    let cx = (p[0] + o[0]) * 0.5;
                    let cy = (p[1] + o[1]) * 0.5;
                    let cz = (p[2] + o[2]) * 0.5;
                    let h = (rr * v.cos()) / (w * 0.5).max(0.5);
                    [cx + (p[0] - cx) * h, cy + (p[1] - cy) * h, cz + v.sin() * rr * 0.8]
                };
                let w1 = g.w[i];
                let w2 = g.w[i + 1];
                for j in 0..m_seg {
                    for (rr, col) in [(0.8, "#4a4568"), (2.4, "#8d86c9")] {
                        mb.quad(
                            arc(a, b, w1, w1 * 0.5 + rr, j),
                            arc(a, b, w1, w1 * 0.5 + rr, j + 1),
                            arc(e, d, w2, w2 * 0.5 + rr, j + 1),
                            arc(e, d, w2, w2 * 0.5 + rr, j),
                            kh(col),
                        );
                    }
                }
            }
        }

        // Filled plaza/field interior
        if r.is_full() {
            let k = pack_rgb(scale_u8(base_rgb, 0.95));
            let low_off = if river { low3 + 0.05 } else { 0.12 };
            let poly: Vec<[f64; 3]> = r.pts.iter().map(|p| [p[0], p[1], p[2] - low_off]).collect();
            for tr in ear_clip(&poly) {
                mb.tri(tr[0], tr[1], tr[2], k);
                self.tops.push(tr);
            }
        }

        // Grass tufts on fields
        if field {
            let mut s = 3.0;
            while s < g.len {
                for o in [-0.4_f64, -0.15, 0.12, 0.38] {
                    let p = sample_at(r, &g, s);
                    let e = o + (s * 3.0 + o * 9.0).sin() * 0.07;
                    let q = edge_at_sample(r, &g, &p, e * 2.0, 0.0);
                    mb.tuft(q[0], q[1], surf_z(r, &g, s, e * p.w), 1.4 * (imul * 0.6).max(1.0));
                }
                s += 7.0;
            }
        }

        // Features: fences, verges, roadblocks
        for f in &r.feats {
            if f.t == "fence" {
                let h = if f.h > 0.0 { f.h } else { 2.0 };
                let w1 = kh("#c08a4c");
                let w2 = kh("#a87439");
                let dark = kh("#6d4524");
                let u = 0.16 * (imul * 0.6).max(1.0);
                for run in fence_runs(doc, cache, r, f) {
                    let mut gone = 1e9_f64;
                    for (idx, p) in run.pts.iter().enumerate() {
                        if idx > 0 {
                            let l = &run.pts[idx - 1];
                            gone += (p.x - l.x).hypot(p.y - l.y);
                            for (ra, rb, rc) in [(0.12, 0.36, w2), (0.42, 0.66, w1), (0.72, 0.96, w2)] {
                                mb.quad(
                                    [l.x, l.y, l.z + h * ra],
                                    [p.x, p.y, p.z + h * ra],
                                    [p.x, p.y, p.z + h * rb],
                                    [l.x, l.y, l.z + h * rb],
                                    rc,
                                );
                            }
                        }
                        if gone < 2.4 && idx + 1 < run.pts.len() {
                            continue;
                        }
                        gone = 0.0;
                        let nxt = &run.pts[(idx + 1).min(run.pts.len() - 1)];
                        let prv = &run.pts[idx.saturating_sub(1)];
                        let fr = Frame3::new(p.x, p.y, p.z, (nxt.y - prv.y).atan2(nxt.x - prv.x), 1.0);
                        mb.box3(&fr, -u, u, -u, u, -0.8, h * 1.06, dark, None);
                    }
                }
            } else if f.t == "verge" {
                let l = feat_len(r, &g, f);
                let segs = (l / 4.0).ceil().max(1.0) as usize;
                let vw = f.w.unwrap_or(12.0);
                for o in [1.0_f64, -1.0] {
                    if (f.sd.as_deref() == Some("left") && o < 0.0) || (f.sd.as_deref() == Some("right") && o > 0.0) {
                        continue;
                    }
                    let mut rows = Vec::with_capacity(segs + 1);
                    for i in 0..=segs {
                        let s = if r.closed {
                            f.a + (l * i as f64) / segs as f64
                        } else {
                            (f.a + (l * i as f64) / segs as f64).min(g.len - 0.001)
                        };
                        let p = sample_at(r, &g, s);
                        let z = surf_z(r, &g, p.s, (o * p.w) * 0.5) - 0.25;
                        let h = vw
                            * if r.closed && l > g.len - 1.0 {
                                1.0
                            } else {
                                (0.25 + (i.min(segs - i) as f64 * 4.0) / vw.max(1.0)).min(1.0)
                            };
                        let e0 = edge_at_sample(r, &g, &p, o, -0.5);
                        let e1 = edge_at_sample(r, &g, &p, o, h);
                        let bz = (z - 2.0).min(self.ground_at(e1[0], e1[1]) - 0.6);
                        rows.push(([e0[0], e0[1], z], [e1[0], e1[1], z - 0.4], [e1[0], e1[1], bz]));
                    }
                    for i in 0..segs {
                        let a = rows[i];
                        let b = rows[i + 1];
                        mb.quad(a.0, a.1, b.1, b.0, kh(if i % 2 == 1 { "#5d8a45" } else { "#588440" }));
                        mb.quad(a.1, a.2, b.2, b.1, kh("#3b5a2c"));
                    }
                }
            } else if f.t == "block" {
                for s in [f.a + 1.5, f.b - 1.5] {
                    let p = sample_at(r, &g, s);
                    let fr = Frame3::new(p.x, p.y, p.z, p.a, 1.0);
                    let h = (p.w * 0.5 - 1.0).max(2.0);
                    let segs = (h / 1.5).round().max(4.0) as usize;
                    for j in 0..segs {
                        let a = -h + (j as f64 * 2.0 * h) / segs as f64;
                        let b = a + (2.0 * h) / segs as f64;
                        mb.box3(&fr, -0.35, 0.35, a, b, 1.5, 2.9, kh(if j % 2 == 1 { "#ff4b3a" } else { "#ffffff" }), None);
                        if j % 2 == 1 {
                            mb.box3(&fr, -0.7, 0.7, a, a + 0.4, 0.0, 1.5, kh("#b8b8b8"), None);
                        }
                    }
                }
            }
        }

        if rail {
            let mut s = 2.0;
            while s < g.len {
                let p = sample_at(r, &g, s);
                let fr = Frame3::new(p.x, p.y, p.z, p.a, 1.0);
                let hw = p.w * 0.44;
                mb.box3(&fr, -0.55, 0.55, -hw, hw, 0.02, 0.42, kh("#6e4826"), Some(kh("#8a5a2c")));
                s += 4.2;
            }
            return;
        }
        if river {
            return;
        }

        // Direction chevrons
        let step_d = (90.0 / view_k.max(0.1)).max(40.0);
        let mut s = step_d * 0.5;
        let chevron_k = kh("#f4efe6");
        while s < g.len {
            let si = (idx_along(&g, s).floor() as usize).min(n.saturating_sub(2));
            if !off[si] {
                let p = sample_at(r, &g, s);
                let z = (p.w * 0.15).clamp(1.8, 4.5);
                let pt = |u: f64, v: f64| {
                    let e = (s + u).clamp(0.0, (g.len - 0.01).max(0.0));
                    let q = sample_at(r, &g, e);
                    [q.x - q.a.sin() * v, q.y + q.a.cos() * v, surf_z(r, &g, e, v) + 0.35]
                };
                mb.tri(pt(z, 0.0), pt(-z * 0.8, z * 0.8), pt(-z * 0.3, 0.0), chevron_k);
                mb.tri(pt(z, 0.0), pt(-z * 0.8, -z * 0.8), pt(-z * 0.3, 0.0), chevron_k);
            }
            s += step_d;
        }
    }

    fn build_ball_way_3d(
        &mut self,
        mb: &mut MeshBuilder,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        r: &Road,
        g: &RoadGeo,
        imul: f64,
    ) {
        let cols = [kh("#6b5440"), kh("#3a2d22"), kh("#6b5440")];
        let mut row = |i: usize| {
            [0.0, 0.14, 0.86, 1.0].map(|k| {
                let x = g.lx[i] + (g.rx[i] - g.lx[i]) * k;
                let y = g.ly[i] + (g.ry[i] - g.ly[i]) * k;
                [x, y, self.top_z(doc, cache, x, y) + 0.25]
            })
        };
        let mut a = row(0);
        for i in 1..g.n {
            let b = row(i);
            for j in 0..3 {
                mb.quad(a[j], a[j + 1], b[j + 1], b[j], cols[j]);
            }
            a = b;
        }
        let s = imul.min(2.5);
        for (e, (_, col, rim)) in [
            ("Spawner", "#8c2f22", "#e0a21c"),
            ("Ender", "#4a3560", "#b07ae0"),
        ]
        .iter()
        .enumerate()
        {
            let p = sample_at(r, g, if e != 0 { g.len } else { 0.0 });
            let z = self.top_z(doc, cache, p.x, p.y);
            let fr = Frame3::new(p.x, p.y, z, if e != 0 { p.a + PI } else { p.a }, s);
            mb.box3(&fr, -3.4, 0.0, -2.0, 2.0, 0.2, 4.0, kh(col), Some(kh(rim)));
        }
        for q in [0.04_f64, 0.5] {
            let p = sample_at(r, g, (g.len * q).max(0.5));
            let z = self.top_z(doc, cache, p.x, p.y) + 0.2;
            let fr = Frame3::new(p.x, p.y, z, p.a, s);
            mb.ball3(&fr, 0.0, 0.0, 1.25, 1.0, kh("#6d747c"), Some(kh("#d9dee2")));
        }
    }

    fn build_pool_3d(&mut self, mb: &mut MeshBuilder, doc: &TrackDoc, r: &Road, g: &RoadGeo, is_live: bool) {
        let info = build_pool_ring_info(r, g);
        if info.ring.len() < 3 {
            return;
        }
        let lq = liquid_color_look(r);
        let c_rgb = parse_hex_u8(road_color_hex(r));
        let hi_rgb = parse_hex_u8(lq.hi);
        let edge_rgb = parse_hex_u8(lq.edge);
        let z = if is_live { info.avg_z + 0.35 } else { info.avg_z - low_of(r) };
        let k = pack_rgb(c_rgb);
        let hi = pack_rgb(hi_rgb);
        let edge = pack_rgb(edge_rgb);
        let bank = kh(lq.bank);

        let poly: Vec<[f64; 3]> = info.ring.iter().map(|p| [p[0], p[1], z]).collect();
        for tr in ear_clip(&poly) {
            mb.tri(tr[0], tr[1], tr[2], k);
            self.tops.push(tr);
        }
        if is_live {
            return;
        }
        let is_lava = r.liq.as_deref() == Some("lava");
        let rim = pack_rgb(mix_u8(c_rgb, if is_lava { edge_rgb } else { hi_rgb }, if is_lava { 0.55 } else { 0.28 }));
        let n = info.ring.len();
        let fl = doc.items.iter().find_map(|a| {
            if a.t != "arena" || info.avg_z - low_of(r) <= a.h.unwrap_or(0.0) - 0.05 {
                return None;
            }
            let poly = arena_poly(a);
            if [0, 1, 2].iter().all(|&i| pt_in_poly(&poly, info.ring[(n * i) / 3][0], info.ring[(n * i) / 3][1])) {
                Some(a.h.unwrap_or(0.0))
            } else {
                None
            }
        });
        for i in 0..n {
            let a = info.ring[i];
            let b = info.ring[(i + 1) % n];
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
            let nx = -(b[1] - a[1]) / l;
            let ny = (b[0] - a[0]) / l;
            mb.quad(a, b, [b[0], b[1], z - 0.6], [a[0], a[1], z - 0.6], bank);
            if let Some(fh) = fl {
                mb.quad([b[0], b[1], b[2]], [a[0], a[1], a[2]], [a[0], a[1], fh], [b[0], b[1], fh], bank);
            }
            let w = (info.area.sqrt() * 0.06).min(1.6);
            mb.quad(
                [a[0], a[1], z + 0.07],
                [b[0], b[1], z + 0.07],
                [b[0] + nx * w, b[1] + ny * w, z + 0.07],
                [a[0] + nx * w, a[1] + ny * w, z + 0.07],
                rim,
            );
        }
        for s in pool_spots(r, &info) {
            match r.liq.as_deref() {
                Some("lava") => {
                    mb.flat_poly(s.x, s.y, z + 0.12, s.a, s.s * 1.7, s.s * 1.15, 6, edge);
                    if s.u > 0.45 {
                        mb.flat_poly(s.x + s.s * 1.6, s.y, z + 0.16, -s.a, s.s * 0.9, s.s * 0.4, 6, hi);
                    }
                }
                Some("oil") => {
                    mb.flat_poly(s.x, s.y, z + 0.1, s.a, s.s * 2.0, s.s * 0.8, 9, pack_rgb(mix_u8(c_rgb, hi_rgb, 0.4)));
                }
                Some("mud") => {
                    let fr = Frame3::new(s.x, s.y, z, s.a, 1.0);
                    mb.cone3(&fr, 0.0, 0.0, 0.0, s.s * 0.22, s.s, s.s * 0.45, 7, pack_rgb(mix_u8(c_rgb, if s.u > 0.5 { hi_rgb } else { edge_rgb }, 0.35)), 0.0, 0.0);
                }
                Some("swamp") => {
                    let col = if s.u > 0.5 { pack_rgb([112, 154, 66]) } else { pack_rgb([88, 128, 58]) };
                    mb.flat_poly(s.x, s.y, z + 0.12, s.a, s.s * 0.8, s.s * 0.7, 9, col);
                }
                None | Some("water") => {
                    mb.flat_poly(s.x, s.y, z + 0.1, 0.5 + s.u * 0.4, s.s * 1.7, s.s * 0.16, 6, pack_rgb(mix_u8(c_rgb, hi_rgb, 0.6)));
                }
                _ => {
                    mb.flat_poly(s.x, s.y, z + 0.1, s.a, s.s * 1.3, s.s * 0.9, 9, pack_rgb(mix_u8(c_rgb, hi_rgb, 0.45)));
                }
            }
        }
        if r.rim == Some(true) {
            for st in rim_stones(r, &info) {
                let fr = Frame3::new(st.x, st.y, st.z + 0.1, st.a, 1.0);
                let sk = kh(st.color);
                mb.cone3(&fr, 0.0, 0.0, -st.s * 0.6, st.s * 0.1, st.s * 0.8, st.s, 6, sk, 0.0, 0.0);
                mb.cone3(&fr, 0.0, 0.0, st.s * 0.1, st.s * 0.8, st.s, st.s * 0.42, 6, sk, st.s * 0.1, 0.0);
            }
        }
    }

    fn build_item_3d(
        &mut self,
        mb: &mut MeshBuilder,
        doc: &TrackDoc,
        cache: &mut GeoCache,
        i: &TrackItem,
        show_secrets: bool,
        imul: f64,
    ) {
        let Some(def) = item_def(&i.t) else {
            return;
        };
        if i.t == "note" || def.group == "ground" {
            return;
        }
        if i.t == "easter" && i.hidden == Some(true) && !show_secrets {
            return;
        }
        let (px, py, pa) = item_pos(doc, cache, i);
        let z = self.item_z(doc, cache, i);
        let scale_m = if matches!(def.group, "prize" | "trap" | "combat" | "secret" | "sign")
            && !matches!(i.t.as_str(), "crusher" | "secretwall")
        {
            imul
        } else {
            1.0
        };
        let sz = i.size;

        match i.t.as_str() {
            "arena" => {
                let poly = arena_poly(i);
                let z_top = i.h.unwrap_or(0.0);
                let z_bot = (z_top - 6.0).min(self.ground_at(i.x, i.y) - 3.0);
                let deck_rgb = parse_hex_u8(arena_mat_color(i.mat.as_deref().unwrap_or("concrete")));
                let deck_k = pack_rgb(deck_rgb);
                let wall_k = pack_rgb(scale_u8(deck_rgb, 0.72));
                let rim_k = kh("#cbd5e1");
                let trim_k = kh("#d4ff3a");
                let top_pts: Vec<[f64; 3]> = poly.iter().map(|pt| [pt[0], pt[1], z_top]).collect();
                for tr in ear_clip(&top_pts) {
                    mb.tri(tr[0], tr[1], tr[2], deck_k);
                    self.tops.push(tr);
                }
                let wall_h = i.wall_h.unwrap_or(0.0);
                for idx in 0..poly.len() {
                    let a = poly[idx];
                    let b = poly[(idx + 1) % poly.len()];
                    mb.quad([a[0], a[1], z_top], [b[0], b[1], z_top], [b[0], b[1], z_bot], [a[0], a[1], z_bot], wall_k);
                    if wall_h > 0.5 {
                        let dx = b[0] - a[0];
                        let dy = b[1] - a[1];
                        let len = dx.hypot(dy).max(1.0);
                        let nx = (dy / len) * 2.2;
                        let ny = (-dx / len) * 2.2;
                        let zw = z_top + wall_h;
                        mb.quad([a[0], a[1], z_top], [b[0], b[1], z_top], [b[0], b[1], zw], [a[0], a[1], zw], wall_k);
                        mb.quad([b[0] + nx, b[1] + ny, z_top], [a[0] + nx, a[1] + ny, z_top], [a[0] + nx, a[1] + ny, zw], [b[0] + nx, b[1] + ny, zw], wall_k);
                        mb.quad([a[0], a[1], zw], [b[0], b[1], zw], [b[0] + nx, b[1] + ny, zw], [a[0] + nx, a[1] + ny, zw], if idx % 2 == 0 { rim_k } else { kh("#8a94a0") });
                        mb.quad([a[0], a[1], zw + 0.15], [b[0], b[1], zw + 0.15], [b[0] + nx * 0.28, b[1] + ny * 0.28, zw + 0.15], [a[0] + nx * 0.28, a[1] + ny * 0.28, zw + 0.15], trim_k);
                    }
                }
            }
            "mount" => {
                let rad = (if sz > 0.0 { sz } else { 120.0 }) * 0.5;
                let h = i.h.unwrap_or(80.0);
                let seed = i.seed.unwrap_or(i.id as i64 * 17 + i.x.round() as i64);
                let base_z = self.mount_base(i);
                let rock_lo = kh("#5b646d");
                let cols = [rock_lo, kh("#78838e"), if h >= 42.0 { kh("#e6eef5") } else { kh("#78838e") }];
                for (a, b, c, w) in self.mount_faces(i) {
                    mb.tri(a, b, c, cols[w]);
                }
                let sh_a = (seed.rem_euclid(6) as f64) * 1.05;
                let fr = Frame3::new(i.x + sh_a.cos() * rad * 0.42, i.y + sh_a.sin() * rad * 0.42, base_z, 0.0, 1.0);
                mb.cone3(&fr, 0.0, 0.0, 0.0, h * 0.62, rad * 0.48, 0.0, 6, rock_lo, 0.0, 0.0);
            }
            "rock" => {
                let rad = (if sz > 0.0 { sz } else { 22.0 }) * 0.5;
                let h = i.h.unwrap_or(rad * 1.1);
                let f = Frame3::new(px, py, z - (h * 0.12).min(1.5), pa, 1.0);
                let tones = rock_tones_rgb(i.tone.as_deref().unwrap_or("grey")).map(kh);
                let mut lump = |x: f64, y: f64, zz: f64, r: f64, tall: f64, k: f32| {
                    mb.cone3(&f, x, y, zz - r * 0.4, zz + tall * 0.45, r * 0.86, r, 6, k, 0.0, 0.0);
                    mb.cone3(&f, x, y, zz + tall * 0.45, zz + tall, r, r * 0.4, 6, k, r * 0.14, -r * 0.08);
                };
                match i.form.as_deref().unwrap_or("boulder") {
                    "slab" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, h * 0.34, rad, rad * 0.94, 7, tones[0], 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, h * 0.34, h * 0.5, rad * 0.94, rad * 0.74, 7, tones[1], rad * 0.05, 0.0);
                        mb.cone3(&f, rad * 0.12, rad * 0.05, h * 0.5, h * 0.72, rad * 0.58, rad * 0.46, 6, tones[2], 0.0, 0.0);
                    }
                    "spire" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, h * 0.8, rad * 0.62, rad * 0.3, 6, tones[1], rad * 0.05, rad * 0.04);
                        mb.cone3(&f, rad * 0.05, rad * 0.04, h * 0.8, h * 1.9, rad * 0.3, 0.0, 6, tones[2], rad * 0.06, -rad * 0.04);
                        mb.cone3(&f, rad * 0.42, -rad * 0.2, 0.0, h * 0.95, rad * 0.36, 0.0, 5, tones[0], 0.0, 0.0);
                    }
                    "pile" => {
                        for p in rock_parts(i) {
                            lump(p.x * rad, p.y * rad, p.z * h, p.s * rad, p.s * h * 1.25, tones[p.tone_idx]);
                        }
                    }
                    "pebbles" => {
                        for p in rock_parts(i) {
                            lump(p.x * rad, p.y * rad, 0.9, p.s * rad, (p.s * rad * 1.1).max(0.5), tones[p.tone_idx]);
                        }
                    }
                    "pillars" => {
                        for p in rock_parts(i) {
                            mb.cone3(&f, p.x * rad, p.y * rad, 0.0, h * p.z * 1.4, p.s * rad, p.s * rad, 6, tones[p.tone_idx], 0.0, 0.0);
                        }
                    }
                    "arch" => {
                        let n = 10usize;
                        let r_arc = rad * 0.74;
                        let hh = h * 1.15;
                        let ww = rad * 0.26;
                        let ring = |j: usize| {
                            let a = (j as f64 / n as f64) * PI;
                            let ca = a.cos();
                            let sa = a.sin().max(0.0);
                            [
                                f.at(ca * (r_arc - ww), -ww, sa * (hh - ww)),
                                f.at(ca * (r_arc + ww), -ww, sa * (hh + ww)),
                                f.at(ca * (r_arc + ww), ww, sa * (hh + ww)),
                                f.at(ca * (r_arc - ww), ww, sa * (hh - ww)),
                            ]
                        };
                        for j in 0..n {
                            let ra = ring(j);
                            let rb = ring(j + 1);
                            for q in 0..4 {
                                mb.quad(ra[q], ra[(q + 1) % 4], rb[(q + 1) % 4], rb[q], tones[(j + q) % 3]);
                            }
                        }
                    }
                    _ => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, h * 0.72, rad, rad * 0.55, 6, tones[1], 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, h * 0.72, h, rad * 0.55, 0.0, 6, tones[2], rad * 0.12, -rad * 0.08);
                        mb.cone3(&f, rad * 0.45, rad * 0.25, 0.0, h * 0.55, rad * 0.55, 0.0, 5, tones[0], 0.0, 0.0);
                    }
                }
            }
            "bldg" => {
                let f = Frame3::new(px, py, z - 2.0, pa, 1.0);
                let hw = i.w.unwrap_or(sz) * 0.5;
                let hd = i.d.unwrap_or(sz * 0.88) * 0.5;
                let h = i.h.unwrap_or(46.0);
                mb.box3(&f, -hw, hw, -hd, hd, 0.0, h, kh("#35404f"), Some(kh("#4b5768")));
                mb.box3(&f, -hw * 0.92, hw * 0.92, -hd * 0.92, hd * 0.92, h, h + 1.8, kh("#586578"), Some(kh("#2b3340")));
                mb.box3(&f, -hw * 0.35, hw * 0.35, -hd * 0.35, hd * 0.35, h + 1.8, h + 5.5, kh("#667488"), Some(kh("#8392a6")));
                let floors = ((h / 7.0) as usize).clamp(2, 10);
                let win_k = kh(if i.destructible == Some(true) { "#ffd84d" } else { "#7dd3fc" });
                for fl in 1..floors {
                    let zw = fl as f64 * (h / floors as f64);
                    mb.box3(&f, -hw * 1.01, hw * 1.01, -hd * 0.84, hd * 0.84, zw - 0.8, zw + 0.9, win_k, None);
                    mb.box3(&f, -hw * 0.84, hw * 0.84, -hd * 1.01, hd * 1.01, zw - 0.8, zw + 0.9, win_k, None);
                }
            }
            "bunker" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(sz) * 0.5;
                let hd = i.d.unwrap_or(sz * 0.6) * 0.5;
                let h = i.h.unwrap_or(8.0);
                mb.box3(&f, -hw, hw, -hd, hd, 0.0, h * 0.72, kh("#5c646e"), Some(kh("#747e8a")));
                mb.box3(&f, -hw * 0.82, hw * 0.82, -hd * 0.78, hd * 0.78, h * 0.72, h, kh("#6f7985"), Some(kh("#8c96a3")));
                mb.box3(&f, -hw * 0.55, hw * 0.55, -hd * 1.02, hd * 1.02, h * 0.42, h * 0.6, kh("#15181c"), None);
            }
            "wall" | "secretwall" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(sz) * 0.5;
                let hd = i.d.unwrap_or(3.5) * 0.5;
                let h = i.h.unwrap_or(10.0);
                let is_sec = i.t == "secretwall";
                mb.box3(&f, -hw, hw, -hd, hd, 0.0, h, kh(if is_sec { "#685f74" } else { "#737f8e" }), Some(kh(if is_sec { "#887c99" } else { "#9aa6b5" })));
                if is_sec {
                    mb.box3(&f, -hw * 0.14, hw * 0.14, -hd * 1.06, hd * 1.06, h * 0.15, h * 0.92, kh("#ffd84d"), None);
                } else if i.destructible == Some(true) {
                    mb.box3(&f, -hw, hw, -hd * 1.04, hd * 1.04, h - 1.4, h, kh("#f5c451"), None);
                }
            }
            "pine" => {
                let f = Frame3::new(px, py, z - 0.5, pa, 1.0);
                let rad = sz * 0.46;
                mb.cone3(&f, 0.0, 0.0, 0.0, sz * 0.45, rad * 0.22, rad * 0.16, 6, kh("#6e4826"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, sz * 0.35, sz * 1.1, rad, 0.0, 7, kh("#2d6b43"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, sz * 0.75, sz * 1.55, rad * 0.78, 0.0, 7, kh("#3a8a56"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, sz * 1.12, sz * 1.9, rad * 0.52, 0.0, 7, kh("#47b36b"), 0.0, 0.0);
            }
            "waterfall" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(sz.max(22.0)) * 0.5;
                let h = i.h.unwrap_or(24.0);
                mb.box3(&f, -hw * 1.28, hw * 1.28, -9.0, -1.5, 0.0, h + 2.5, kh("#4e5964"), Some(kh("#64748b")));
                mb.box3(&f, -hw * 0.92, hw * 0.92, -9.2, 0.8, h - 0.8, h + 1.2, kh("#1d8cd8"), Some(kh("#38bdf8")));
                mb.box3(&f, -hw * 0.88, hw * 0.88, -0.8, 1.4, 0.4, h + 0.6, kh("#22b8ff"), Some(kh("#7dd3fc")));
                mb.cone3(&f, 0.0, hw * 0.45 + 4.0, 0.0, 0.7, hw * 1.15, hw * 1.05, 16, kh("#0ea5e9"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 3.2, 0.7, 1.6, hw * 0.85, hw * 0.6, 12, kh("#e0f2fe"), 0.0, 0.0);
            }
            "cave" => {
                let f = Frame3::new(px, py, z - 1.5, pa, 1.0);
                let hw = i.w.unwrap_or(sz.max(28.0)) * 0.5;
                let hd = i.d.unwrap_or(24.0) * 0.5;
                let h = i.h.unwrap_or(18.0);
                let m = hw.max(hd);
                mb.cone3(&f, -hw * 0.12, 0.0, 0.0, h * 0.92, m * 1.05, m * 0.52, 8, kh("#525c68"), 0.0, 0.0);
                mb.cone3(&f, -hw * 0.15, 0.0, h * 0.92, h * 1.2, m * 0.52, 0.0, 8, kh("#6c7886"), 0.0, 0.0);
                mb.box3(&f, 0.0, hw * 0.82, -hd * 0.82, -hd * 0.36, 0.0, h * 0.78, kh("#47515c"), Some(kh("#64707d")));
                mb.box3(&f, 0.0, hw * 0.82, hd * 0.36, hd * 0.82, 0.0, h * 0.78, kh("#47515c"), Some(kh("#64707d")));
                mb.box3(&f, -hw * 0.1, hw * 0.88, -hd * 0.72, hd * 0.72, h * 0.62, h * 0.92, kh("#5b6673"), Some(kh("#758392")));
                mb.box3(&f, -hw * 0.2, hw * 0.68, -hd * 0.38, hd * 0.38, 0.2, h * 0.64, kh("#090b0f"), None);
            }
            "mineshaft" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(sz.max(18.0)) * 0.5;
                let hd = i.d.unwrap_or(18.0) * 0.5;
                let h = i.h.unwrap_or(12.0);
                mb.cone3(&f, -hw * 0.45, 0.0, 0.0, h * 1.15, hw.max(hd) * 0.95, hw * 0.35, 7, kh("#585552"), 0.0, 0.0);
                mb.box3(&f, -hw * 0.4, hw * 0.55, -hd * 0.42, hd * 0.42, 0.2, h * 0.82, kh("#08090c"), None);
                mb.box3(&f, hw * 0.45, hw * 0.75, -hd * 0.54, -hd * 0.36, 0.0, h * 0.95, kh("#8f5a2b"), Some(kh("#b27a43")));
                mb.box3(&f, hw * 0.45, hw * 0.75, hd * 0.36, hd * 0.54, 0.0, h * 0.95, kh("#8f5a2b"), Some(kh("#b27a43")));
                mb.box3(&f, hw * 0.4, hw * 0.82, -hd * 0.64, hd * 0.64, h * 0.84, h * 1.04, kh("#9e6632"), Some(kh("#c4894d")));
                mb.box3(&f, hw * 0.66, hw * 0.76, -0.7, 0.7, h * 0.62, h * 0.84, kh("#ffd84d"), Some(kh("#fff7b8")));
            }
            "train" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let cars = (i.cars.unwrap_or(3.0).round() as usize).clamp(1, 6);
                let (car_l, car_w, car_h, gap) = (16.0, 6.2, 6.4, 2.6);
                for ci in 0..cars {
                    let cx = -(ci as f64) * (car_l + gap);
                    mb.box3(&f, cx - car_l * 0.5, cx + car_l * 0.5, -car_w * 0.46, car_w * 0.46, 0.5, 1.8, kh("#1e2228"), Some(kh("#333942")));
                    if ci == 0 {
                        mb.box3(&f, cx - car_l * 0.48, cx + car_l * 0.48, -car_w * 0.44, car_w * 0.44, 1.8, car_h * 0.85, kh("#c93d32"), Some(kh("#e05246")));
                        mb.box3(&f, cx - car_l * 0.46, cx - car_l * 0.04, -car_w * 0.48, car_w * 0.48, car_h * 0.72, car_h * 1.18, kh("#a83028"), Some(kh("#d9483b")));
                        mb.cone3(&f, cx + car_l * 0.24, 0.0, car_h * 0.85, car_h * 1.32, 0.9, 1.2, 8, kh("#2d3138"), 0.0, 0.0);
                        mb.box3(&f, cx + car_l * 0.48, cx + car_l * 0.54, -1.2, 1.2, car_h * 0.5, car_h * 0.74, kh("#ffd84d"), Some(kh("#fff7b8")));
                    } else {
                        let c1 = if ci % 2 == 1 { "#475569" } else { "#64748b" };
                        let c2 = if ci % 2 == 1 { "#64748b" } else { "#7c8b9e" };
                        mb.box3(&f, cx - car_l * 0.46, cx + car_l * 0.46, -car_w * 0.46, car_w * 0.46, 1.8, car_h * 0.92, kh(c1), Some(kh(c2)));
                    }
                }
            }
            "vfx_tornado" => {
                let f = Frame3::new(px, py, z, 0.0, 1.0);
                let rad = sz.max(32.0) * 0.5;
                let h = i.h.unwrap_or(46.0);
                for k in 0..6 {
                    let t0 = k as f64 / 6.0;
                    let t1 = (k + 1) as f64 / 6.0;
                    let r0 = rad * (0.14 + t0 * t0 * 0.86);
                    let r1 = rad * (0.14 + t1 * t1 * 0.86);
                    let ox0 = (t0 * 4.5).sin() * rad * 0.14;
                    let oy0 = (t0 * 4.5).cos() * rad * 0.14;
                    let ox1 = (t1 * 4.5).sin() * rad * 0.14;
                    let oy1 = (t1 * 4.5).cos() * rad * 0.14;
                    mb.cone3(&f, ox0, oy0, t0 * h, t1 * h, r0, r1, 12, kh(if k % 2 == 1 { "#7d8998" } else { "#9aa6b5" }), ox1 - ox0, oy1 - oy0);
                }
            }
            "vfx_rain" | "vfx_snow" | "vfx_lightning" | "vfx_storm" => {
                let f = Frame3::new(px, py, z + 0.6, 0.0, 1.0);
                let col = match i.t.as_str() {
                    "vfx_lightning" => "#fde047",
                    "vfx_snow" => "#bae6fd",
                    _ => "#38bdf8",
                };
                mb.cone3(&f, 0.0, 0.0, 0.0, 1.2, 4.5, 2.2, 8, kh(col), 0.0, 0.0);
            }
            "zone" | "safezone" | "deathzone" => {}
            "group" => {
                let f = Frame3::new(px, py, z + 1.5, 0.0, 1.0);
                mb.cone3(&f, 0.0, 0.0, 0.0, 2.6, 2.2, 0.0, 4, kh("#38bdf8"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, 0.0, -2.6, 2.2, 0.0, 4, kh("#0284c7"), 0.0, 0.0);
            }
            "prompt_pin" => {
                let f = Frame3::new(px, py, z, 0.0, 1.0);
                let col = match i.priority.as_deref() {
                    Some("hero") => "#f4f5f7",
                    Some("gameplay") => "#38bdf8",
                    _ => "#c084fc",
                };
                mb.cone3(&f, 0.0, 0.0, 0.0, 10.0, 0.7, 0.7, 6, kh("#64748b"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, 10.0, 15.5, 3.6, 0.0, 6, kh(col), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, 10.0, 6.2, 3.6, 0.0, 6, kh(col), 0.0, 0.0);
            }
            "cam_pin" => {
                let ch = i.h.unwrap_or(18.0);
                let f = Frame3::new(px, py, z + ch, pa, 1.0);
                mb.box3(&f, -3.2, 3.2, -2.4, 2.4, -2.0, 2.0, kh("#1e293b"), Some(kh("#38bdf8")));
                mb.cone3(&f, 3.2, 0.0, 0.0, 0.0, 1.5, 3.6, 4, kh("#7dd3fc"), 5.5, 0.0);
                let mast = Frame3::new(px, py, z, 0.0, 1.0);
                mb.cone3(&mast, 0.0, 0.0, 0.0, (ch - 2.0).max(1.0), 0.5, 0.35, 5, kh("#475569"), 0.0, 0.0);
            }
            "scale_ref" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                match i.ref_kind.as_deref() {
                    Some("human") => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 1.35, 0.35, 0.3, 6, kh("#f5c451"), 0.0, 0.0);
                        mb.ball3(&f, 0.0, 0.0, 1.6, 0.25, kh("#fde68a"), None);
                    }
                    Some("truck") => {
                        mb.box3(&f, -4.75, 1.8, -1.3, 1.3, 0.6, 3.4, kh("#d97706"), Some(kh("#f5c451")));
                        mb.box3(&f, 1.8, 4.75, -1.25, 1.25, 0.6, 2.9, kh("#b45309"), Some(kh("#fbbf24")));
                    }
                    _ => {
                        mb.box3(&f, -2.4, 2.4, -1.05, 1.05, 0.35, 1.0, kh("#eab308"), Some(kh("#fde047")));
                        mb.box3(&f, -1.1, 1.0, -0.9, 0.9, 1.0, 1.55, kh("#ca8a04"), Some(kh("#fef08a")));
                    }
                }
            }
            "flow_arrow" => {
                let f = Frame3::new(px, py, z + 1.2, pa, 1.0);
                let l = i.w.unwrap_or(sz.max(42.0));
                let col = kh(flow_color(i.flow_kind.as_deref().unwrap_or("route")));
                mb.box3(&f, -l * 0.5, l * 0.5 - 7.0, -1.4, 1.4, 0.0, 0.8, col, None);
                mb.tri(f.at(l * 0.5, 0.0, 0.6), f.at(l * 0.5 - 9.0, -4.6, 0.6), f.at(l * 0.5 - 9.0, 4.6, 0.6), col);
            }
            "grandstand" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(60.0) * 0.5;
                let hd = i.d.unwrap_or(22.0) * 0.5;
                let h = i.h.unwrap_or(20.0);
                for t in 0..5 {
                    let y0 = -hd + (t as f64 / 5.0) * hd * 2.0;
                    let y1 = -hd + ((t + 1) as f64 / 5.0) * hd * 2.0;
                    let zh = ((t + 1) as f64 / 5.0) * h * 0.78;
                    mb.box3(&f, -hw, hw, y0, y1, 0.0, zh, kh("#4b5563"), Some(kh(if t % 2 == 1 { "#94a3b8" } else { "#64748b" })));
                }
                mb.box3(&f, -hw, hw, hd - 2.0, hd + 1.0, 0.0, h, kh("#334155"), Some(kh("#475569")));
                mb.box3(&f, -hw * 1.02, hw * 1.02, -hd * 0.55, hd + 1.5, h - 1.2, h + 0.6, kh("#64748b"), Some(kh("#cbd5e1")));
            }
            "gate" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(28.0) * 0.5;
                let hd = i.d.unwrap_or(6.0) * 0.5;
                let h = i.h.unwrap_or(18.0);
                mb.box3(&f, -hw, -hw + 4.5, -hd, hd, 0.0, h, kh("#475569"), Some(kh("#64748b")));
                mb.box3(&f, hw - 4.5, hw, -hd, hd, 0.0, h, kh("#475569"), Some(kh("#64748b")));
                mb.box3(&f, -hw - 1.0, hw + 1.0, -hd * 1.15, hd * 1.15, h - 4.2, h + 1.0, kh("#64748b"), Some(kh("#f5c451")));
            }
            "lighttower" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let h = i.h.unwrap_or(34.0);
                mb.box3(&f, -2.2, 2.2, -2.2, 2.2, 0.0, 2.2, kh("#475569"), Some(kh("#64748b")));
                mb.cone3(&f, 0.0, 0.0, 2.0, h - 3.0, 1.4, 0.7, 4, kh("#64748b"), 0.0, 0.0);
                mb.box3(&f, -5.5, 5.5, -1.6, 1.6, h - 3.0, h + 1.5, kh("#334155"), Some(kh("#475569")));
                mb.box3(&f, -4.8, 4.8, 1.4, 2.1, h - 2.4, h + 0.9, kh("#fef08a"), Some(kh("#ffffff")));
            }
            "fueltank" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let hw = i.w.unwrap_or(18.0) * 0.5;
                let r = i.h.unwrap_or(10.0) * 0.42;
                mb.box3(&f, -hw * 0.65, -hw * 0.45, -r, r, 0.0, r * 0.85, kh("#475569"), None);
                mb.box3(&f, hw * 0.45, hw * 0.65, -r, r, 0.0, r * 0.85, kh("#475569"), None);
                mb.box3(&f, -hw, hw, -r, r, r * 0.65, r * 2.1, kh("#c93d32"), Some(kh("#e05246")));
                mb.box3(&f, -hw * 0.25, hw * 0.25, -r * 1.04, r * 1.04, r * 0.62, r * 2.14, kh("#f5c451"), Some(kh("#fde047")));
            }
            "container" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let hw = i.w.unwrap_or(14.0) * 0.5;
                let hd = i.d.unwrap_or(6.0) * 0.5;
                let h = i.h.unwrap_or(6.0);
                let rgb = parse_hex_u8(i.color.as_deref().unwrap_or("#fb923c"));
                mb.box3(&f, -hw, hw, -hd, hd, 0.0, h, pack_rgb(scale_u8(rgb, 0.82)), Some(pack_rgb(rgb)));
            }
            "crane" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let h = i.h.unwrap_or(48.0);
                let jib = i.w.unwrap_or(46.0);
                mb.box3(&f, -3.5, 3.5, -3.5, 3.5, 0.0, 2.5, kh("#475569"), None);
                mb.box3(&f, -1.8, 1.8, -1.8, 1.8, 2.5, h, kh("#d97706"), Some(kh("#f5c451")));
                mb.box3(&f, -jib * 0.3, jib * 0.72, -1.4, 1.4, h - 2.6, h, kh("#eab308"), Some(kh("#fde047")));
                mb.box3(&f, -jib * 0.32, -jib * 0.16, -2.4, 2.4, h - 4.5, h - 1.2, kh("#475569"), Some(kh("#64748b")));
                mb.cone3(&f, jib * 0.62, 0.0, h - 16.0, h - 2.6, 0.3, 0.3, 4, kh("#cbd5e1"), 0.0, 0.0);
                mb.box3(&f, jib * 0.62 - 1.2, jib * 0.62 + 1.2, -1.2, 1.2, h - 18.0, h - 15.5, kh("#f5c451"), None);
            }
            "helipad" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let rad = sz.max(30.0) * 0.5;
                let h = i.h.unwrap_or(1.5);
                mb.cone3(&f, 0.0, 0.0, -0.5, h, rad + 1.2, rad, 16, kh("#334155"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, h, h + 0.18, rad * 0.86, rad * 0.86, 16, kh("#475569"), 0.0, 0.0);
                mb.box3(&f, -rad * 0.38, -rad * 0.22, -rad * 0.44, rad * 0.44, h + 0.15, h + 0.35, kh("#ffd84d"), None);
                mb.box3(&f, rad * 0.22, rad * 0.38, -rad * 0.44, rad * 0.44, h + 0.15, h + 0.35, kh("#ffd84d"), None);
                mb.box3(&f, -rad * 0.32, rad * 0.32, -rad * 0.1, rad * 0.1, h + 0.15, h + 0.35, kh("#ffd84d"), None);
            }
            "garage" => {
                let f = Frame3::new(px, py, z - 1.0, pa, 1.0);
                let hw = i.w.unwrap_or(26.0) * 0.5;
                let hd = i.d.unwrap_or(20.0) * 0.5;
                let h = i.h.unwrap_or(12.0);
                mb.box3(&f, -hw, hw, -hd, hd, 0.0, h, kh("#334155"), Some(kh("#475569")));
                mb.box3(&f, -hw * 0.9, hw * 0.9, -hd * 1.02, hd * 1.02, h - 1.5, h + 0.8, kh("#47d98c"), Some(kh("#86efac")));
                mb.box3(&f, hw * 0.15, hw * 1.02, -hd * 0.62, hd * 0.62, 0.2, h * 0.72, kh("#0d1210"), None);
            }
            "blockout" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let hw = i.w.unwrap_or(24.0) * 0.5;
                let hd = i.d.unwrap_or(24.0) * 0.5;
                let h = i.h.unwrap_or(24.0);
                let rgb = parse_hex_u8(i.color.as_deref().unwrap_or("#8fb6ff"));
                let c1 = pack_rgb(scale_u8(rgb, 0.78));
                let c2 = pack_rgb(rgb);
                match i.shape.as_deref().unwrap_or("box") {
                    "cyl" => mb.cone3(&f, 0.0, 0.0, 0.0, h, hw.max(hd), hw.max(hd), 16, c2, 0.0, 0.0),
                    "cone" => mb.cone3(&f, 0.0, 0.0, 0.0, h, hw.max(hd), 0.0, 24, c2, 0.0, 0.0),
                    "dome" | "cap" => {
                        let r_m = hw.max(hd);
                        let up = if i.shape.as_deref() == Some("cap") { r_m.min(h) } else { h };
                        let b = h - up;
                        if b > 0.0 {
                            mb.cone3(&f, 0.0, 0.0, 0.0, b, r_m, r_m, 24, c1, 0.0, 0.0);
                        }
                        for j in 0..8 {
                            let p0 = (j as f64 / 16.0) * PI;
                            let p1 = ((j + 1) as f64 / 16.0) * PI;
                            mb.cone3(&f, 0.0, 0.0, b + up * p0.sin(), b + up * p1.sin(), r_m * p0.cos(), if j == 7 { 0.0 } else { r_m * p1.cos() }, 24, c2, 0.0, 0.0);
                        }
                    }
                    "ramp" => {
                        mb.quad(f.at(-hw, -hd, 0.1), f.at(hw, -hd, h), f.at(hw, hd, h), f.at(-hw, hd, 0.1), c2);
                        mb.quad(f.at(hw, -hd, 0.0), f.at(hw, hd, 0.0), f.at(hw, hd, h), f.at(hw, -hd, h), c1);
                        for yy in [-hd, hd] {
                            mb.tri(f.at(-hw, yy, 0.0), f.at(hw, yy, h), f.at(hw, yy, 0.0), c1);
                        }
                    }
                    _ => mb.box3(&f, -hw, hw, -hd, hd, 0.0, h, c1, Some(c2)),
                }
            }
            "hazard" => {
                let pal = hazard_colors(i.mat.as_deref().unwrap_or("lava"));
                let rad = sz.max(32.0) * 0.5;
                let f = Frame3::new(px, py, z, 0.0, 1.0);
                mb.cone3(&f, 0.0, 0.0, -0.5, 0.9, rad + 1.8, rad + 1.3, 18, kh("#2c3038"), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, 0.4, 0.95, rad, rad, 18, kh(pal[0]), 0.0, 0.0);
                mb.cone3(&f, 0.0, 0.0, 0.96, 1.08, rad * 0.65, rad * 0.65, 14, kh(pal[1]), 0.0, 0.0);
            }
            "start" | "finish" => {
                let w_road = i
                    .r
                    .and_then(|rid| doc.road(rid))
                    .map(|r| {
                        let g = cache.get(r);
                        sample_at(r, g, i.s.unwrap_or(0.0)).w
                    })
                    .unwrap_or(30.0);
                let h = w_road * 0.5;
                let f = Frame3::new(px, py, z, pa, 1.0);
                let cols = if i.t == "start" { ["#1f9d57", "#ffffff"] } else { ["#151515", "#ffffff"] };
                let arch_h = (h * 0.55).max(9.0);
                let segs = (h / 1.6).round().max(6.0) as usize;
                for y in [-h - 1.0, h + 1.0] {
                    mb.box3(&f, -1.0, 1.0, y - 1.0, y + 1.0, -3.0, arch_h + 3.4, kh("#7d7589"), Some(kh("#a39bb0")));
                }
                for j in 0..segs {
                    let a = -h + (j as f64 * 2.0 * h) / segs as f64;
                    let b = a + (2.0 * h) / segs as f64;
                    for e in 0..2 {
                        mb.box3(&f, -0.7, 0.7, a, b, arch_h + e as f64 * 1.6, arch_h + 1.6 + e as f64 * 1.6, kh(cols[(j + e) % 2]), None);
                        mb.quad(f.at(e as f64 * 2.0 - 2.0, a, 0.3), f.at(e as f64 * 2.0, a, 0.3), f.at(e as f64 * 2.0, b, 0.3), f.at(e as f64 * 2.0 - 2.0, b, 0.3), kh(cols[(j + e) % 2]));
                    }
                }
            }
            "kick" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let a = sz * 0.5;
                let b = i.w.unwrap_or(6.0) * 0.5;
                let h = i.h.unwrap_or(2.5);
                mb.quad(f.at(-a, -b, 0.1), f.at(a, -b, h), f.at(a, b, h), f.at(-a, b, 0.1), kh("#ffd34d"));
                mb.quad(f.at(a, -b, -1.0), f.at(a, b, -1.0), f.at(a, b, h), f.at(a, -b, h), kh("#c2401f"));
                for q in [-b, b] {
                    mb.tri(f.at(-a, q, 0.1), f.at(a, q, h), f.at(a, q, -1.0), kh("#b8860b"));
                    mb.tri(f.at(-a, q, 0.1), f.at(a, q, -1.0), f.at(-a, q, -1.0), kh("#b8860b"));
                }
            }
            "jpad" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let h = sz * 0.45;
                mb.box3(&f, -sz * 0.5, sz * 0.5, -h, h, -0.3, 0.9, kh("#10383d"), Some(kh("#1d5e57")));
                mb.quad(f.at(-sz * 0.36, -h * 0.72, 1.0), f.at(sz * 0.36, -h * 0.72, 1.6), f.at(sz * 0.36, h * 0.72, 1.6), f.at(-sz * 0.36, h * 0.72, 1.0), kh("#d4ff3a"));
            }
            "crusher" => {
                let f = Frame3::new(px, py, z, pa, 1.0);
                let h = sz * 0.5;
                let top_h = i.h.unwrap_or(15.0);
                for e in [-1.0, 1.0] {
                    mb.box3(&f, -1.6, 1.6, e * h - 1.6, e * h + 1.6, -1.0, top_h, kh("#4b5563"), Some(kh("#6b7280")));
                }
                mb.box3(&f, -2.2, 2.2, -h - 1.6, h + 1.6, top_h - 2.4, top_h + 0.6, kh("#64748b"), Some(kh("#94a3b8")));
                mb.box3(&f, -sz * 0.3, sz * 0.3, -h * 0.72, h * 0.72, top_h * 0.42, top_h * 0.78, kh("#f5c451"), Some(kh("#d97706")));
                for j in -1..=1 {
                    mb.cone3(&f, 0.0, j as f64 * h * 0.4, top_h * 0.42, top_h * 0.2, 1.4, 0.0, 4, kh("#ef4444"), 0.0, 0.0);
                }
            }
            _ => {
                let f = Frame3::new(px, py, z, pa, scale_m);
                match i.t.as_str() {
                    "spawn" | "sprace" | "sparena" | "spworld" | "spchal" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.5, sz * 0.52, sz * 0.46, 8, kh("#1e2918"), 0.0, 0.0);
                        mb.quad(
                            f.at(sz * 0.38, 0.0, 0.65),
                            f.at(-sz * 0.26, -sz * 0.28, 0.65),
                            f.at(-sz * 0.1, 0.0, 0.65),
                            f.at(-sz * 0.26, sz * 0.28, 0.65),
                            kh(spawn_tint(&i.t).unwrap_or("#d4ff3a")),
                        );
                    }
                    "boss" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.6, sz * 0.52, sz * 0.45, 10, kh("#45121d"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 1.0, sz * 0.9, sz * 0.22, 0.0, 6, kh("#ff4d6d"), 0.0, 0.0);
                    }
                    "weapon" => {
                        let col = weapon_color(i.weapon.as_deref().unwrap_or("missile"));
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.4, sz * 0.5, sz * 0.42, 8, kh("#22262e"), 0.0, 0.0);
                        mb.box3(&f, -sz * 0.3, sz * 0.3, -sz * 0.3, sz * 0.3, 1.1, 1.1 + sz * 0.55, kh(col), Some(kh("#ffffff")));
                    }
                    "heal" => {
                        mb.box3(&f, -sz * 0.45, sz * 0.45, -sz * 0.45, sz * 0.45, 0.0, 0.6, kh("#194d34"), Some(kh("#47d98c")));
                        mb.box3(&f, -sz * 0.12, sz * 0.12, -sz * 0.34, sz * 0.34, 0.6, 1.8, kh("#ffffff"), None);
                        mb.box3(&f, -sz * 0.34, sz * 0.34, -sz * 0.12, sz * 0.12, 0.6, 1.8, kh("#ffffff"), None);
                    }
                    "shield" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.5, sz * 0.48, sz * 0.42, 6, kh("#133a4f"), 0.0, 0.0);
                        mb.box3(&f, -sz * 0.12, sz * 0.12, -sz * 0.36, sz * 0.36, 1.0, 1.0 + sz * 0.72, kh("#38bdf8"), Some(kh("#bae6fd")));
                    }
                    "portal" => {
                        let col = kh(portal_color(i.pair.as_deref().unwrap_or("A")));
                        let h = sz * 0.5;
                        mb.box3(&f, -0.7, 0.7, -h, -h + 1.2, 0.0, sz * 1.15, col, None);
                        mb.box3(&f, -0.7, 0.7, h - 1.2, h, 0.0, sz * 1.15, col, None);
                        mb.box3(&f, -0.7, 0.7, -h, h, sz * 1.05, sz * 1.22, col, None);
                        mb.box3(&f, -0.15, 0.15, -h + 1.2, h - 1.2, 0.3, sz * 1.05, kh("#e9d5ff"), None);
                    }
                    "rtrap" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.7, sz * 0.52, sz * 0.44, 8, kh("#3b2f14"), 0.0, 0.0);
                        mb.box3(&f, -sz * 0.24, sz * 0.24, -sz * 0.24, sz * 0.24, 0.8, 0.8 + sz * 0.52, kh("#f5c451"), Some(kh("#fef08a")));
                    }
                    "mine" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.8, sz * 0.46, sz * 0.36, 8, kh("#374151"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 0.8, 1.45, sz * 0.18, 0.05, 8, kh("#ff3b3b"), 0.0, 0.0);
                    }
                    "flame" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.7, sz * 0.48, sz * 0.42, 8, kh("#2e201a"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 0.7, sz * 0.95, sz * 0.3, 0.0, 7, kh("#ff6a1a"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 0.7, sz * 0.65, sz * 0.18, 0.0, 6, kh("#ffd34d"), 0.0, 0.0);
                    }
                    "easter" => {
                        mb.cone3(&f, 0.0, 0.0, 0.0, 0.9, sz * 0.52, sz * 0.4, 8, kh("#24262e"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 0.9, 0.9 + sz * 0.65, sz * 0.34, sz * 0.26, 8, kh("#eab308"), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, 0.9 + sz * 0.65, 0.9 + sz * 1.15, sz * 0.26, 0.0, 8, kh("#fef08a"), 0.0, 0.0);
                    }
                    "switch" => {
                        mb.box3(&f, -sz * 0.36, sz * 0.36, -sz * 0.36, sz * 0.36, 0.0, sz * 0.55, kh("#334155"), Some(kh("#475569")));
                        mb.box3(&f, -sz * 0.18, sz * 0.18, -sz * 0.18, sz * 0.18, sz * 0.55, sz * 0.85, kh("#d4ff3a"), None);
                    }
                    "saw" => {
                        mb.disc3(&f, sz * 0.3, sz * 0.5, 0.22, 16, kh("#cfd5da"), kh("#8d969d"));
                        mb.box3(&f, -0.7, 0.7, -sz * 0.62, sz * 0.62, -0.2, 0.35, kh("#3b4046"), Some(kh("#555c64")));
                    }
                    "turnl" | "turnr" => {
                        let h = sz * 0.5;
                        let u = sz / 3.7;
                        let e = if i.t == "turnl" { 1.0 } else { -1.0 };
                        for y in [-h * 0.62, h * 0.62] {
                            mb.box3(&f, -0.09 * u, 0.09 * u, y - 0.12 * u, y + 0.12 * u, -0.6 * u, 1.4 * u, kh("#c9a21a"), None);
                        }
                        mb.box3(&f, -0.1 * u, 0.1 * u, -h, h, 1.4 * u, 2.8 * u, kh("#2f2a3d"), Some(kh("#5b5470")));
                        for j in -1..=1 {
                            for q in [-1.0, 1.0] {
                                let g = |a: f64, b: f64| f.at(-0.13 * u, (j as f64 * 0.95 + e * a) * u, (2.1 + q * b) * u);
                                mb.quad(g(0.42, 0.0), g(-0.02, 0.0), g(-0.42, 0.55), g(0.02, 0.55), kh("#ffe23a"));
                            }
                        }
                    }
                    "laser" => {
                        let h = sz * 0.5;
                        for e in [-1.0, 1.0] {
                            mb.box3(&f, -0.8, 0.8, e * h - 0.8, e * h + 0.8, -1.0, 5.4, kh("#4b545c"), Some(kh("#7b8790")));
                        }
                        for q in [1.3, 2.8, 4.3] {
                            mb.box3(&f, -0.12, 0.12, -h + 0.8, h - 0.8, q - 0.12, q + 0.12, kh("#ff2a2a"), None);
                        }
                    }
                    "thorns" => {
                        let n = (sz / 0.9).round().max(5.0) as usize;
                        for j in 0..n {
                            let y = -sz * 0.5 + (sz * (j as f64 + 0.5)) / n as f64;
                            let h = 1.0 + ((j * 7) % 5) as f64 * 0.16;
                            mb.cone3(&f, ((j % 3) as f64 - 1.0) * 0.35, y, -0.2, h, 0.24, 0.0, 6, kh(if j % 2 == 1 { "#d9b885" } else { "#c39a63" }), 0.35 * if j % 2 == 1 { 1.0 } else { -1.0 }, 0.15);
                        }
                        mb.box3(&f, -0.9, 0.9, -sz * 0.5, sz * 0.5, -0.3, 0.12, kh("#5d4229"), None);
                    }
                    "cata" => {
                        let w = kh("#8a5a2c");
                        let l = kh("#b27a43");
                        for e in [-1.0, 1.0] {
                            mb.box3(&f, -sz * 0.45, sz * 0.35, e * sz * 0.25 - 0.25, e * sz * 0.25 + 0.25, 0.0, 0.6, w, Some(l));
                            mb.box3(&f, -0.3, 0.3, e * sz * 0.25 - 0.25, e * sz * 0.25 + 0.25, 0.0, sz * 0.5, w, Some(l));
                        }
                        mb.ball3(&f, sz * 0.33, 0.0, sz * 0.75 + 1.1, sz * 0.16, kh("#4a4f55"), Some(kh("#9aa1a8")));
                    }
                    "blue" | "orange" => {
                        let c = if i.t == "blue" { ["#39aef5", "#bfe8ff", "#1c5fa8"] } else { ["#ff9430", "#ffe0b8", "#a8521c"] };
                        let b = i.h.unwrap_or(0.0) / scale_m + 0.7;
                        let q = sz * 0.5;
                        mb.cone3(&f, 0.0, 0.0, b, b + q * 1.7, q * 0.62, q * 0.62, 10, kh(c[0]), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, b + q * 1.7, b + q * 2.2, q * 0.62, q * 0.28, 10, kh(c[1]), 0.0, 0.0);
                        mb.cone3(&f, 0.0, 0.0, b + q * 2.2, b + q * 2.6, q * 0.34, q * 0.34, 8, kh(c[2]), 0.0, 0.0);
                    }
                    "box" => {
                        let q = sz * 0.5;
                        let b = i.h.unwrap_or(0.0) / scale_m + 0.5;
                        mb.box3(&f, -q, q, -q, q, b, b + sz, kh("#7a35c9"), Some(kh("#a45cf0")));
                    }
                    "turbo" => {
                        let h = sz * 0.36;
                        mb.box3(&f, -sz * 0.5, sz * 0.5, -h, h, -0.3, 0.35, kh("#0b2a2e"), Some(kh("#10383d")));
                        for j in 0..3 {
                            let x = -sz * 0.4 + j as f64 * sz * 0.27;
                            for e in [-1.0, 1.0] {
                                mb.quad(f.at(x, e * h * 0.85, 0.5), f.at(x + sz * 0.12, e * h * 0.85, 0.5), f.at(x + sz * 0.3, 0.0, 0.5), f.at(x + sz * 0.18, 0.0, 0.5), kh("#39f0d8"));
                            }
                        }
                    }
                    _ => {
                        mb.box3(&f, -sz * 0.4, sz * 0.4, -sz * 0.4, sz * 0.4, 0.0, sz * 0.8, kh(def.color.unwrap_or("#9aa6b5")), None);
                    }
                }
            }
        }
    }

    fn rebuild_lines(&mut self, doc: &TrackDoc, cache: &mut GeoCache) {
        let base = self.land.as_ref().map(|l| l.base).unwrap_or(0.0);
        let cell = self.land.as_ref().map(|l| l.c * 1.5).unwrap_or(20.0);
        let on = |x: f64, y: f64| [x as f32, y as f32, (self.ground_at(x, y).max(base) + 0.15) as f32];
        let mut grid = Vec::new();
        let lay = |out: &mut Vec<LineInst>, a: [f64; 2], b: [f64; 2], col: [f32; 4], wide: f32, piece: f64, dash: bool| {
            let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / piece.max(4.0)).ceil().max(1.0) as usize;
            for i in 0..n {
                if dash && i % 2 == 1 {
                    continue;
                }
                let u = i as f64 / n as f64;
                let v = (i + 1) as f64 / n as f64;
                out.push(LineInst {
                    a: on(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u),
                    b: on(a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v),
                    col,
                    wide,
                });
            }
        };

        let (ex, ey, step) = if let Some(sz) = doc.size {
            let ex = sz.w * 0.5;
            let ey = sz.h * 0.5;
            let step = if sz.w.max(sz.h) > 1200.0 { 100.0 } else { 50.0 };
            (ex, ey, step)
        } else {
            let b = doc_bounds(doc, cache);
            let span = (b[2] - b[0]).max(b[3] - b[1]).max(400.0);
            let ex = (span * 0.75).max(300.0);
            let step = if ex > 900.0 { 100.0 } else { 50.0 };
            (ex, ex, step)
        };
        let minor = [1.0, 1.0, 1.0, 0.06];
        let major = [1.0, 1.0, 1.0, 0.13];
        let mut v = (-ex / step).ceil() * step;
        while v <= ex {
            if v.abs() > 1e-3 {
                let is_maj = (v / step).round() as i64 % 2 == 0;
                lay(&mut grid, [v, -ey], [v, ey], if is_maj { major } else { minor }, if is_maj { 1.2 } else { 0.9 }, cell, false);
            }
            v += step;
        }
        let mut v = (-ey / step).ceil() * step;
        while v <= ey {
            if v.abs() > 1e-3 {
                let is_maj = (v / step).round() as i64 % 2 == 0;
                lay(&mut grid, [-ex, v], [ex, v], if is_maj { major } else { minor }, if is_maj { 1.2 } else { 0.9 }, cell, false);
            }
            v += step;
        }
        let dash_m = (ex.max(ey) / 45.0).max(6.0);
        lay(&mut grid, [-ex, 0.0], [0.0, 0.0], [1.0, 0.33, 0.4, 0.42], 1.4, dash_m, true);
        lay(&mut grid, [0.0, -ey], [0.0, 0.0], [0.95, 0.96, 0.98, 0.42], 1.4, dash_m, true);
        lay(&mut grid, [0.0, 0.0], [ex, 0.0], [1.0, 0.33, 0.4, 0.95], 2.2, cell, false);
        lay(&mut grid, [0.0, 0.0], [0.0, ey], [0.95, 0.96, 0.98, 0.95], 2.2, cell, false);
        let o = on(0.0, 0.0);
        grid.push(LineInst { a: o, b: [0.0, 0.0, o[2] + 46.0], col: [0.33, 0.67, 1.0, 0.85], wide: 2.0 });

        let mut edge = Vec::new();
        if let Some(sz) = doc.size {
            let hw = sz.w * 0.5;
            let hh = sz.h * 0.5;
            let corners = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
            let col = [0.95, 0.95, 0.96, 0.7];
            for i in 0..4 {
                lay(&mut edge, corners[i], corners[(i + 1) % 4], col, 1.8, cell, false);
            }
            let post = (sz.w.max(sz.h) * 0.02).clamp(3.0, 18.0) as f32;
            for [cx, cy] in corners {
                let q = on(cx, cy);
                edge.push(LineInst { a: q, b: [q[0], q[1], q[2] + post], col, wide: 2.4 });
            }
        }

        self.grid_lines = grid;
        self.edge_lines = edge;
        self.lines_dirty = false;
        self.lines_version = self.lines_version.wrapping_add(1);
    }
}
