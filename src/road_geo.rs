//! Road spline geometry, Catmull-Rom XY, monotone cubic Z, mitred sharp corners, pulled edges,
//! shaped ends, spatial queries (`at`, `near`, `inside`, `surf`, `lean`, `arena_poly`), and resampling.
//! Direct faithful port of `ui/roadgeo.js` and road geometry helpers in `ui/app.js`.

use crate::catalog::feat_def;
use crate::track::{PlazaSpec, Road, RoadFeat, TrackItem};
use std::f64::consts::{PI, TAU};

pub const SUB: usize = 4;
pub const STEP: f64 = 10.0;
pub const WATER_LOW: f64 = 1.2;

#[inline]
pub fn mod_f64(a: f64, n: f64) -> f64 {
    if n <= 0.0 { return 0.0; }
    ((a % n) + n) % n
}

#[inline]
pub fn mod_i(a: isize, n: usize) -> usize {
    a.rem_euclid(n as isize) as usize
}

#[inline]
pub fn ss(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn r4(v: f64) -> f64 {
    (v * 1e4).round() / 1e4
}

#[inline]
pub fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[inline]
pub fn wrap_a(a: f64) -> f64 {
    mod_f64(a + PI, TAU) - PI
}

#[inline]
pub fn wrap_deg(d: f64) -> f64 {
    let v = mod_f64(d, 360.0);
    if v > 180.0 { v - 360.0 } else { v }
}

#[inline]
pub fn is_sharp(p: &[f64]) -> bool {
    p.get(10).copied().unwrap_or(0.0) != 0.0
}

pub fn poly_area(pts: &[Vec<f64>]) -> f64 {
    let n = pts.len();
    let mut s = 0.0;
    for i in 0..n {
        let a = &pts[i];
        let b = &pts[(i + 1) % n];
        s += a[0] * b[1] - b[0] * a[1];
    }
    s
}

#[derive(Debug, Clone)]
pub struct RoadGeo {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub w: Vec<f64>,
    pub s: Vec<f64>,
    pub d: Vec<f64>,
    pub lx: Vec<f64>,
    pub ly: Vec<f64>,
    pub rx: Vec<f64>,
    pub ry: Vec<f64>,
    pub tx: Vec<f64>,
    pub ty: Vec<f64>,
    pub n: usize,
    pub len: f64,
    pub len3: f64,
    pub bbox: [f64; 4],
    pub own: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct RoadSample {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub a: f64,
    pub s: f64,
    pub tx: f64,
    pub ty: f64,
    pub lx: f64,
    pub ly: f64,
    pub rx: f64,
    pub ry: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct NearRoad {
    pub road_id: u64,
    pub s: f64,
    pub d: f64,
    pub side: f64,
    pub w: f64,
    pub x: f64,
    pub y: f64,
}

pub fn idx_along(g: &RoadGeo, s: f64) -> f64 {
    if g.n < 2 {
        return 0.0;
    }
    let mut a = 0usize;
    let mut b = g.n - 1;
    while b - a > 1 {
        let m = (a + b) >> 1;
        if g.s[m] <= s {
            a = m;
        } else {
            b = m;
        }
    }
    let denom = g.s[b] - g.s[a];
    let t = if denom.abs() > 1e-12 { ((s - g.s[a]) / denom).clamp(0.0, 1.0) } else { 0.0 };
    a as f64 + t
}

#[inline]
pub fn lerp_arr(arr: &[f64], u: f64) -> f64 {
    if arr.len() < 2 {
        return arr.first().copied().unwrap_or(0.0);
    }
    let i = (u.floor() as isize).clamp(0, (arr.len() - 2) as isize) as usize;
    let frac = u - i as f64;
    arr[i] + (arr[i + 1] - arr[i]) * frac
}

pub fn end_dir(g: &RoadGeo, end: usize) -> f64 {
    if g.n < 2 {
        return 0.0;
    }
    if end != 0 {
        (g.y[g.n - 1] - g.y[g.n - 2]).atan2(g.x[g.n - 1] - g.x[g.n - 2])
    } else {
        (g.y[1] - g.y[0]).atan2(g.x[1] - g.x[0])
    }
}

/// Build smooth road curve, monotone cubic heights, and both edges (SUB samples per control point).
pub fn build_geo(r: &Road) -> RoadGeo {
    let p = &r.pts;
    let n = p.len();
    if n < 2 {
        return RoadGeo {
            x: vec![0.0; 2], y: vec![0.0; 2], z: vec![0.0; 2], w: vec![20.0; 2],
            s: vec![0.0, 0.001], d: vec![0.0, 0.001],
            lx: vec![0.0; 2], ly: vec![0.0; 2], rx: vec![0.0; 2], ry: vec![0.0; 2],
            tx: vec![1.0; 2], ty: vec![0.0; 2],
            n: 2, len: 0.001, len3: 0.001, bbox: [0.0, 0.0, 0.0, 0.0], own: false,
        };
    }
    let c = r.closed;
    let m = if c { n } else { n - 1 };
    let big_n = m * SUB + 1;

    let mut x = vec![0.0; big_n];
    let mut y = vec![0.0; big_n];
    let mut z = vec![0.0; big_n];
    let mut w = vec![0.0; big_n];
    let mut s = vec![0.0; big_n];
    let mut d = vec![0.0; big_n];
    let mut bbox = [1e9_f64, 1e9, -1e9, -1e9];

    let mut grow = |px: f64, py: f64| {
        if px < bbox[0] { bbox[0] = px; }
        if py < bbox[1] { bbox[1] = py; }
        if px > bbox[2] { bbox[2] = px; }
        if py > bbox[3] { bbox[3] = py; }
    };

    let fl = |u: &[f64], v: &[f64]| -> [f64; 2] { [2.0 * u[0] - v[0], 2.0 * u[1] - v[1]] };
    let pc = |i: usize| -> &Vec<f64> {
        if c { &p[i % n] } else { &p[i.min(n - 1)] }
    };
    let q_xy = |i: isize| -> [f64; 2] {
        if c {
            let pt = &p[mod_i(i, n)];
            [pt[0], pt[1]]
        } else if i < 0 {
            fl(&p[0], &p[1])
        } else if (i as usize) >= n {
            fl(&p[n - 1], &p[n - 2])
        } else {
            let pt = &p[i as usize];
            [pt[0], pt[1]]
        }
    };

    for j in 0..big_n {
        let i = j / SUB;
        let u = (j as f64 / SUB as f64) - i as f64;
        let b = pc(i);
        if u == 0.0 {
            x[j] = b[0];
            y[j] = b[1];
            z[j] = b[2];
            w[j] = b[3];
        } else {
            let dv = pc(i + 1);
            let a = if is_sharp(b) { fl(b, dv) } else { q_xy(i as isize - 1) };
            let e = if is_sharp(dv) { fl(dv, b) } else { q_xy(i as isize + 2) };
            let t2 = u * u;
            let t3 = t2 * u;
            let cr = |a0: f64, b0: f64, d0: f64, e0: f64| -> f64 {
                0.5 * (2.0 * b0
                    + (d0 - a0) * u
                    + (2.0 * a0 - 5.0 * b0 + 4.0 * d0 - e0) * t2
                    + (3.0 * b0 - a0 - 3.0 * d0 + e0) * t3)
            };
            x[j] = cr(a[0], b[0], dv[0], e[0]);
            y[j] = cr(a[1], b[1], dv[1], e[1]);
            z[j] = b[2] + (dv[2] - b[2]) * u;
            w[j] = b[3] + (dv[3] - b[3]) * u;
        }
        if j > 0 {
            s[j] = s[j - 1] + (x[j] - x[j - 1]).hypot(y[j] - y[j - 1]);
        }
        let hw = w[j] * 0.5;
        grow(x[j] - hw, y[j] - hw);
        grow(x[j] + hw, y[j] + hw);
    }

    // Monotone cubic Hermite Z interpolation
    let mut seg_len = Vec::with_capacity(m);
    let mut seg_slope = Vec::with_capacity(m);
    for i in 0..m {
        let l = (s[(i + 1) * SUB] - s[i * SUB]).max(1e-6);
        seg_len.push(l);
        seg_slope.push((pc(i + 1)[2] - pc(i)[2]) / l);
    }
    let tan = |i: usize| -> f64 {
        if !c && (i == 0 || i == m) {
            return seg_slope[if i != 0 { m - 1 } else { 0 }];
        }
        let a = mod_i(i as isize - 1, m);
        let b = i % m;
        if seg_slope[a] * seg_slope[b] <= 0.0 {
            return 0.0;
        }
        let u = 2.0 * seg_len[b] + seg_len[a];
        let v = seg_len[b] + 2.0 * seg_len[a];
        (u + v) / (u / seg_slope[a] + v / seg_slope[b])
    };
    for i in 0..m {
        let ta = tan(i);
        let tb = tan(i + 1);
        if (ta - seg_slope[i]).abs() < 1e-12 && (tb - seg_slope[i]).abs() < 1e-12 {
            continue;
        }
        let z0 = pc(i)[2];
        let z1 = pc(i + 1)[2];
        let li = seg_len[i];
        for k in 1..SUB {
            let j = i * SUB + k;
            let t = (s[j] - s[i * SUB]) / li;
            let t2 = t * t;
            let t3 = t2 * t;
            z[j] = (2.0 * t3 - 3.0 * t2 + 1.0) * z0
                + (t3 - 2.0 * t2 + t) * li * ta
                + (3.0 * t2 - 2.0 * t3) * z1
                + (t3 - t2) * li * tb;
        }
    }
    for j in 1..big_n {
        d[j] = d[j - 1] + (s[j] - s[j - 1]).hypot(z[j] - z[j - 1]);
    }

    let mut lx = vec![0.0; big_n];
    let mut ly = vec![0.0; big_n];
    let mut rx = vec![0.0; big_n];
    let mut ry = vec![0.0; big_n];
    let mut tx = vec![0.0; big_n];
    let mut ty = vec![0.0; big_n];

    for i in 0..big_n {
        let a = if c && (i == 0 || i == big_n - 1) { big_n - 2 } else { i.saturating_sub(1) };
        let b = if c && (i == 0 || i == big_n - 1) { 1 } else { (i + 1).min(big_n - 1) };
        let dx = x[b] - x[a];
        let dy = y[b] - y[a];
        let l = dx.hypot(dy).max(1e-9);
        let hw = w[i] * 0.5;
        tx[i] = dx / l;
        ty[i] = dy / l;
        lx[i] = x[i] - ty[i] * hw;
        ly[i] = y[i] + tx[i] * hw;
        rx[i] = x[i] + ty[i] * hw;
        ry[i] = y[i] - tx[i] * hw;
    }

    let own = r.own == Some(true) || p.iter().any(|v| v.len() > 4);
    let len = s[big_n - 1];
    let len3 = d[big_n - 1];
    let mut g = RoadGeo {
        x, y, z, w, s, d, lx, ly, rx, ry, tx, ty, n: big_n, len, len3, bbox, own,
    };

    if own {
        apply_own_edges(r, &mut g);
    }
    if !c {
        shape_ends(r, &mut g);
    }
    g
}

fn apply_own_edges(r: &Road, g: &mut RoadGeo) {
    let p = &r.pts;
    let n = p.len();
    let c = r.closed;
    let big_n = g.n;
    let mm = if c { big_n - 1 } else { big_n };
    let o_idx = |i: isize| -> usize { if c { mod_i(i, mm) } else { i as usize } };

    // Mitred sharp corners
    for (k0, pp) in p.iter().enumerate() {
        if !is_sharp(pp) || (!c && (k0 == 0 || k0 == n - 1)) {
            continue;
        }
        let v = k0 * SUB;
        let a = o_idx(v as isize - 1);
        let b = o_idx(v as isize + 1);
        let aa = (g.y[v] - g.y[a]).atan2(g.x[v] - g.x[a]);
        let bb = (g.y[b] - g.y[v]).atan2(g.x[b] - g.x[v]);
        let turn = wrap_a(bb - aa);
        let ang = aa + turn * 0.5;
        let co = (turn * 0.5).cos().max(0.35);
        let h = g.w[v] * 0.5 / co;
        let cx = ang.cos();
        let cy = ang.sin();
        let set = |arr: &mut Vec<f64>, idx: usize, val: f64| {
            arr[idx] = val;
            if c && idx == 0 { arr[big_n - 1] = val; }
        };
        set(&mut g.tx, v, cx);
        set(&mut g.ty, v, cy);
        set(&mut g.lx, v, g.x[v] - cy * h);
        set(&mut g.ly, v, g.y[v] + cx * h);
        set(&mut g.rx, v, g.x[v] + cy * h);
        set(&mut g.ry, v, g.y[v] - cx * h);
        let left = turn > 0.0;
        let (mx, my) = if left { (g.lx[v], g.ly[v]) } else { (g.rx[v], g.ry[v]) };
        let re = (g.w[v] * 0.5) * (turn.abs() * 0.5).min(1.2).tan();
        for dir in [-1isize, 1] {
            for k in 1..(mm / 2) {
                let j = v as isize + dir * k as isize;
                if !c && (j < 0 || j as usize >= big_n) { break; }
                let idx = o_idx(j);
                let mut sd = (g.s[idx] - g.s[v]).abs();
                if c { sd = sd.min(g.len - sd); }
                if sd >= re || (idx % SUB == 0 && p.get(idx / SUB).is_some_and(|q| is_sharp(q))) {
                    break;
                }
                if left {
                    set(&mut g.lx, idx, mx);
                    set(&mut g.ly, idx, my);
                } else {
                    set(&mut g.rx, idx, mx);
                    set(&mut g.ry, idx, my);
                }
            }
        }
    }

    // Apply per-point pulled edge offsets (indices 4,5 for left; 7,8 for right)
    for i in 0..big_n {
        let k = i / SUB;
        let t = (i as f64 / SUB as f64) - k as f64;
        let u = &p[if c { k % n } else { k.min(n - 1) }];
        let v = &p[if c { (k + 1) % n } else { (k + 1).min(n - 1) }];
        let e = |j: usize| u.get(j).copied().unwrap_or(0.0) * (1.0 - t) + v.get(j).copied().unwrap_or(0.0) * t;
        let tx = g.tx[i];
        let ty = g.ty[i];
        g.lx[i] += tx * e(4) - ty * e(5);
        g.ly[i] += ty * e(4) + tx * e(5);
        g.rx[i] += tx * e(7) - ty * e(8);
        g.ry[i] += ty * e(7) + tx * e(8);
        for &(px, py) in &[(g.lx[i], g.ly[i]), (g.rx[i], g.ry[i])] {
            g.bbox[0] = g.bbox[0].min(px);
            g.bbox[1] = g.bbox[1].min(py);
            g.bbox[2] = g.bbox[2].max(px);
            g.bbox[3] = g.bbox[3].max(py);
        }
    }
}

fn shape_ends(r: &Road, g: &mut RoadGeo) {
    for (e, qe_opt) in [(0usize, &r.e0), (1usize, &r.e1)] {
        let Some(qe) = qe_opt else { continue };
        let i0 = if e != 0 { g.n - 1 } else { 0 };
        let w = g.w[i0];
        let span = (w * 0.75).min(g.len * 0.45);
        if span <= 1e-4 { continue; }
        let a = end_dir(g, e);
        let ca = a.cos();
        let sa = a.sin();
        let mut js = Vec::new();
        let mut j = i0 as isize;
        while j >= 0 && (j as usize) < g.n && (g.s[j as usize] - g.s[i0]).abs() < span {
            js.push(j as usize);
            j += if e != 0 { -1 } else { 1 };
        }
        if js.is_empty() { continue; }
        for (is_left, d) in [(true, qe.l), (false, qe.r)] {
            let a0 = if is_left { g.lx.clone() } else { g.rx.clone() };
            let b0 = if is_left { g.ly.clone() } else { g.ry.clone() };
            let wx = ca * d[0] - sa * d[1];
            let wy = sa * d[0] + ca * d[1];
            for (k, &jj) in js.iter().enumerate() {
                let t = 1.0 - (k as f64 / js.len() as f64);
                let target_s = if e != 0 { g.len - span + span * t } else { span - span * t };
                let u = idx_along(g, target_s);
                let nx = lerp_arr(&a0, u) + wx * t;
                let ny = lerp_arr(&b0, u) + wy * t;
                if is_left { g.lx[jj] = nx; g.ly[jj] = ny; } else { g.rx[jj] = nx; g.ry[jj] = ny; }
            }
        }
    }
}

pub fn has_feat(r: &Road, g: &RoadGeo, f: &RoadFeat, s: f64) -> bool {
    if r.closed && f.b < f.a {
        let s = mod_f64(s, g.len);
        s >= f.a || s <= f.b
    } else {
        s >= f.a && s <= f.b
    }
}

pub fn feat_len(r: &Road, g: &RoadGeo, f: &RoadFeat) -> f64 {
    if r.closed && f.b < f.a {
        g.len - f.a + f.b
    } else {
        (f.b - f.a).max(0.0)
    }
}

pub fn sample_at(r: &Road, g: &RoadGeo, s_in: f64) -> RoadSample {
    let s = if r.closed { mod_f64(s_in, g.len) } else { s_in.clamp(0.0, g.len) };
    let u = idx_along(g, s);
    let x = lerp_arr(&g.x, u);
    let y = lerp_arr(&g.y, u);
    let z = lerp_arr(&g.z, u);
    let w = lerp_arr(&g.w, u);
    let tx = lerp_arr(&g.tx, u);
    let ty = lerp_arr(&g.ty, u);
    let lx = lerp_arr(&g.lx, u);
    let ly = lerp_arr(&g.ly, u);
    let rx = lerp_arr(&g.rx, u);
    let ry = lerp_arr(&g.ry, u);
    let a = ty.atan2(tx);
    RoadSample { x, y, z, w, a, s, tx, ty, lx, ly, rx, ry }
}

pub fn lean_at(r: &Road, g: &RoadGeo, s: f64, w: f64) -> [f64; 2] {
    let mut l = 0.0;
    let mut q = 0.0;
    if g.own && r.pts.len() >= 2 {
        let u = idx_along(g, s) / SUB as f64;
        let i = (u.floor() as usize).min(r.pts.len() - 1);
        let k = u - i as f64;
        let n = r.pts.len();
        let a = &r.pts[i % n];
        let b = &r.pts[if r.closed { (i + 1) % n } else { (i + 1).min(n - 1) }];
        l = a.get(6).copied().unwrap_or(0.0) * (1.0 - k) + b.get(6).copied().unwrap_or(0.0) * k;
        q = a.get(9).copied().unwrap_or(0.0) * (1.0 - k) + b.get(9).copied().unwrap_or(0.0) * k;
    }
    for f in &r.feats {
        let Some(fd) = feat_def(&f.t) else { continue };
        if fd.tilt == 0 || !has_feat(r, g, f, s) { continue; }
        let fl = feat_len(r, g, f);
        let u = if r.closed { mod_f64(s - f.a, g.len) } else { s - f.a };
        let e = ss(u.min(fl - u) / (15.0_f64).min((fl / 3.0).max(0.1))) * w * f.h.to_radians().sin();
        if fd.tilt > 0 { q += e; } else { l += e; }
    }
    [l, q]
}

pub fn surf_z(r: &Road, g: &RoadGeo, s: f64, side: f64) -> f64 {
    let p = sample_at(r, g, s);
    let [l, q] = lean_at(r, g, p.s, p.w);
    let t = (side / p.w.max(0.1) + 0.5).clamp(0.0, 1.0);
    p.z + l * t + q * (1.0 - t)
}

pub fn edge_xy(p: &RoadSample, o: f64, out: f64) -> [f64; 2] {
    if o > 0.0 {
        [p.lx - p.ty * out, p.ly + p.tx * out]
    } else if o < 0.0 {
        [p.rx + p.ty * out, p.ry - p.tx * out]
    } else {
        [p.x, p.y]
    }
}

pub fn near_road(r: &Road, g: &RoadGeo, x: f64, y: f64, max_dist: f64) -> Option<NearRoad> {
    if x < g.bbox[0] - max_dist || y < g.bbox[1] - max_dist || x > g.bbox[2] + max_dist || y > g.bbox[3] + max_dist {
        return None;
    }
    let mut best_d2 = max_dist * max_dist;
    let mut best: Option<(usize, f64)> = None;
    for i in 0..g.n.saturating_sub(1) {
        let ax = g.x[i];
        let ay = g.y[i];
        let vx = g.x[i + 1] - ax;
        let vy = g.y[i + 1] - ay;
        let l2 = vx * vx + vy * vy;
        let t = if l2 > 1e-12 { (((x - ax) * vx + (y - ay) * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let px = ax + vx * t;
        let py = ay + vy * t;
        let d2 = (x - px) * (x - px) + (y - py) * (y - py);
        if d2 < best_d2 {
            best_d2 = d2;
            best = Some((i, t));
        }
    }
    let (i, t) = best?;
    let s = g.s[i] + (g.s[i + 1] - g.s[i]) * t;
    let px = g.x[i] + (g.x[i + 1] - g.x[i]) * t;
    let py = g.y[i] + (g.y[i + 1] - g.y[i]) * t;
    let w = g.w[i] + (g.w[i + 1] - g.w[i]) * t;
    let tx = g.tx[i] + (g.tx[i + 1] - g.tx[i]) * t;
    let ty = g.ty[i] + (g.ty[i + 1] - g.ty[i]) * t;
    let tl = tx.hypot(ty).max(1e-9);
    let side = -(x - px) * (ty / tl) + (y - py) * (tx / tl);
    Some(NearRoad {
        road_id: r.id,
        s,
        d: best_d2.sqrt(),
        side,
        w,
        x: px,
        y: py,
    })
}

pub fn pt_in_poly(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let n = poly.len();
    if n < 3 { return false; }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn inside_road(r: &Road, g: &RoadGeo, x: f64, y: f64) -> bool {
    if !r.closed || r.fill != Some(true) {
        return false;
    }
    if x < g.bbox[0] || y < g.bbox[1] || x > g.bbox[2] || y > g.bbox[3] {
        return false;
    }
    let poly: Vec<[f64; 2]> = r.pts.iter().map(|p| [p[0], p[1]]).collect();
    pt_in_poly(&poly, x, y)
}

pub fn arena_poly(it: &TrackItem) -> Vec<[f64; 2]> {
    let shape = it.shape.as_deref().unwrap_or("oct");
    let rad = (if it.size > 0.0 { it.size } else { 180.0 }) * 0.5;
    let a0 = it.rot.to_radians();
    let ca = a0.cos();
    let sa = a0.sin();
    let rot = |u: f64, v: f64| [it.x + u * ca - v * sa, it.y + u * sa + v * ca];
    if shape == "rect" {
        let hw = it.w.unwrap_or(it.size) * 0.5;
        let hd = it.d.unwrap_or(it.size * 0.78) * 0.5;
        return vec![rot(-hw, -hd), rot(hw, -hd), rot(hw, hd), rot(-hw, hd)];
    }
    let sides = if shape == "circle" { 24 } else { 8 };
    let offset = if shape == "oct" { PI / 8.0 } else { 0.0 };
    (0..sides)
        .map(|i| {
            let a = (i as f64 / sides as f64) * TAU + offset;
            rot(a.cos() * rad, a.sin() * rad)
        })
        .collect()
}

pub fn plaza_pts(q: &PlazaSpec) -> Vec<Vec<f64>> {
    let w = 8.0_f64.min(q.w / 3.0).min(q.h / 3.0).max(2.0);
    let a = (q.w - w) * 0.5;
    let b = (q.h - w) * 0.5;
    let si = q.a.to_radians().sin();
    let co = q.a.to_radians().cos();
    let mut out = Vec::new();
    let mut put = |x: f64, y: f64, sharp: bool| {
        let wx = r4(q.x + x * co - y * si);
        let wy = r4(q.y + x * si + y * co);
        if sharp {
            out.push(vec![wx, wy, 0.0, r4(w), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        } else {
            out.push(vec![wx, wy, 0.0, r4(w)]);
        }
    };
    if q.t == "o" {
        let n = ((PI * (a + b)) / STEP).round().max(24.0) as usize;
        for i in 0..n {
            let ang = (i as f64 / n as f64) * TAU;
            put(a * ang.cos(), b * ang.sin(), false);
        }
    } else {
        let v = [[-a, -b], [a, -b], [a, b], [-a, b]];
        for i in 0..4 {
            let p = v[i];
            let o = v[(i + 1) % 4];
            let n = ((o[0] - p[0]).hypot(o[1] - p[1]) / STEP).round().max(2.0) as usize;
            for j in 0..n {
                let t = j as f64 / n as f64;
                put(p[0] + (o[0] - p[0]) * t, p[1] + (o[1] - p[1]) * t, j == 0);
            }
        }
    }
    out
}

/// Evenly resample control points along a newly drawn road.
pub fn resample_road(r: &mut Road, step: f64) {
    let g = build_geo(r);
    if g.len < 2.0 {
        return;
    }
    let st = r.step.map(|s| s as f64).unwrap_or(step).max(3.0);
    let count = if r.closed {
        (g.len / st).round().max(6.0) as usize
    } else {
        (g.len / st).round().max(2.0) as usize
    };
    let mut pts = Vec::with_capacity(count + 1);
    let end = if r.closed { count } else { count + 1 };
    for i in 0..end {
        let s = if r.closed {
            (g.len * i as f64) / count as f64
        } else {
            (g.len * i as f64) / count.max(1) as f64
        };
        let p = sample_at(r, &g, s);
        pts.push(vec![r4(p.x), r4(p.y), r4(p.z), r4(p.w)]);
    }
    r.pts = pts;
}

/// Smooth a freehand polyline before converting it into road control points.
pub fn smooth_polyline(raw: &[[f64; 2]], closed: bool, spacing: f64) -> Vec<[f64; 2]> {
    if raw.len() < 2 {
        return raw.to_vec();
    }
    let mut out = vec![raw[0]];
    let min_d = spacing.max(4.0);
    for &p in &raw[1..] {
        let last = *out.last().unwrap();
        if (p[0] - last[0]).hypot(p[1] - last[1]) >= min_d {
            out.push(p);
        }
    }
    if !closed && out.len() >= 2 {
        let last = *raw.last().unwrap();
        let prev = *out.last().unwrap();
        if (last[0] - prev[0]).hypot(last[1] - prev[1]) > 1.0 {
            out.push(last);
        }
    }
    // 2 Chaikin-style smoothing passes preserving endpoints
    for _ in 0..2 {
        if out.len() < 3 { break; }
        let mut next = out.clone();
        let n = out.len();
        for i in 0..n {
            if !closed && (i == 0 || i == n - 1) { continue; }
            let a = out[(i + n - 1) % n];
            let b = out[i];
            let c = out[(i + 1) % n];
            next[i] = [0.25 * a[0] + 0.5 * b[0] + 0.25 * c[0], 0.25 * a[1] + 0.5 * b[1] + 0.25 * c[1]];
        }
        out = next;
    }
    out
}

/// Ear-clipping polygon triangulation returning triangles of 3D points.
pub fn ear_clip(pts: &[[f64; 3]]) -> Vec<[[f64; 3]; 3]> {
    let n = pts.len();
    if n < 3 { return Vec::new(); }
    let mut ids: Vec<usize> = (0..n).collect();
    let mut area = 0.0;
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        area += a[0] * b[1] - b[0] * a[1];
    }
    if area < 0.0 {
        ids.reverse();
    }
    let cr = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut out = Vec::with_capacity(n.saturating_sub(2));
    let mut guard = 0;
    while ids.len() > 3 && guard < n * 4 {
        guard += 1;
        let mut clipped = false;
        let m = ids.len();
        for i in 0..m {
            let a = pts[ids[(i + m - 1) % m]];
            let b = pts[ids[i]];
            let c = pts[ids[(i + 1) % m]];
            if cr(a, b, c) <= 1e-9 { continue; }
            let has_inside = ids.iter().any(|&j| {
                if j == ids[(i + m - 1) % m] || j == ids[i] || j == ids[(i + 1) % m] { return false; }
                let p = pts[j];
                cr(a, b, p) >= 0.0 && cr(b, c, p) >= 0.0 && cr(c, a, p) >= 0.0
            });
            if has_inside { continue; }
            out.push([a, b, c]);
            ids.remove(i);
            clipped = true;
            break;
        }
        if !clipped { break; }
    }
    if ids.len() == 3 {
        out.push([pts[ids[0]], pts[ids[1]], pts[ids[2]]]);
    }
    out
}

/// Points of an angled/rounded road through vertices `v`.
pub fn turn_pts(v: &[[f64; 2]], closed: bool, rad: f64, w: f64) -> Vec<Vec<f64>> {
    let n = v.len();
    if n < 2 { return Vec::new(); }
    let ang = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]).atan2(b[0] - a[0]);
    let plain = |x: f64, y: f64| vec![r4(x), r4(y), 0.0, r4(w)];
    let corner = |x: f64, y: f64| vec![r4(x), r4(y), 0.0, r4(w), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];

    let mut corners: Vec<Vec<Vec<f64>>> = Vec::with_capacity(n);
    for i in 0..n {
        let p = v[i];
        if !closed && (i == 0 || i == n - 1) {
            corners.push(vec![plain(p[0], p[1])]);
            continue;
        }
        let a = v[(i + n - 1) % n];
        let b = v[(i + 1) % n];
        let d0 = ang(a, p);
        let t = wrap_a(ang(p, b) - d0);
        let at = t.abs();
        if at < 0.01 {
            corners.push(vec![plain(p[0], p[1])]);
        } else if rad <= 0.0 || at > 3.1 {
            corners.push(vec![corner(p[0], p[1])]);
        } else {
            let max_tt = 0.49 * (a[0] - p[0]).hypot(a[1] - p[1]).min((b[0] - p[0]).hypot(b[1] - p[1]));
            let tt = (rad * (at * 0.5).tan()).min(max_tt);
            let rr = tt / (at * 0.5).tan();
            let s = t.signum();
            let sx = p[0] - d0.cos() * tt;
            let sy = p[1] - d0.sin() * tt;
            let cx = sx - d0.sin() * rr * s;
            let cy = sy + d0.cos() * rr * s;
            let m = ((at / 0.22).max((at * rr) / STEP)).ceil().max(2.0) as usize;
            let arc = (0..=m)
                .map(|j| {
                    let q = d0 + (t * j as f64) / m as f64;
                    plain(cx + q.sin() * rr * s, cy - q.cos() * rr * s)
                })
                .collect();
            corners.push(arc);
        }
    }
    let mut out = Vec::new();
    for i in 0..n {
        out.extend(corners[i].iter().cloned());
        if !closed && i == n - 1 { break; }
        let a = corners[i].last().unwrap();
        let b = &corners[(i + 1) % n][0];
        let m = ((b[0] - a[0]).hypot(b[1] - a[1]) / STEP).round() as usize;
        for j in 1..m {
            let f = j as f64 / m as f64;
            out.push(plain(a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f));
        }
    }
    out
}

/// Pool outer shore ring in CCW order.
pub fn pool_ring(r: &Road, g: &RoadGeo) -> Vec<[f64; 3]> {
    let n = g.n.saturating_sub(1);
    if n < 3 { return Vec::new(); }
    let st = if n > 700 { 4 } else if n > 220 { 2 } else { 1 };
    let mut area = 0.0;
    for i in 0..n {
        area += g.x[i] * g.y[i + 1] - g.x[i + 1] * g.y[i];
    }
    let (xs, ys) = if area > 0.0 { (&g.rx, &g.ry) } else { (&g.lx, &g.ly) };
    let mut o: Vec<[f64; 3]> = Vec::new();
    let mut i = 0;
    while i < n {
        let pt = [xs[i], ys[i], g.z[i]];
        if o.last().is_none_or(|l| (l[0] - pt[0]).hypot(l[1] - pt[1]) > 0.05) {
            o.push(pt);
        }
        i += st;
    }
    if o.len() > 3 {
        let f = o[0];
        let l = *o.last().unwrap();
        if (f[0] - l[0]).hypot(f[1] - l[1]) < 0.05 {
            o.pop();
        }
    }
    if area < 0.0 {
        o.reverse();
    }
    let _ = r;
    o
}

pub fn ring_dist(ring: &[[f64; 3]], x: f64, y: f64) -> f64 {
    let n = ring.len();
    if n < 2 { return 1e9; }
    let mut best = 1e18_f64;
    let mut j = n - 1;
    for i in 0..n {
        let vx = ring[i][0] - ring[j][0];
        let vy = ring[i][1] - ring[j][1];
        let l2 = vx * vx + vy * vy;
        let u = if l2 > 1e-12 { (((x - ring[j][0]) * vx + (y - ring[j][1]) * vy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let dx = x - ring[j][0] - vx * u;
        let dy = y - ring[j][1] - vy * u;
        best = best.min(dx * dx + dy * dy);
        j = i;
    }
    best.sqrt()
}

pub fn in_ring3(ring: &[[f64; 3]], x: f64, y: f64) -> bool {
    let n = ring.len();
    if n < 3 { return false; }
    let mut c = false;
    let mut j = n - 1;
    for i in 0..n {
        if ((ring[i][1] > y) != (ring[j][1] > y))
            && (x < (ring[j][0] - ring[i][0]) * (y - ring[i][1]) / (ring[j][1] - ring[i][1]) + ring[i][0])
        {
            c = !c;
        }
        j = i;
    }
    c
}
