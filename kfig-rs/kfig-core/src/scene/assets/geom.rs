use std::f64::consts::{PI, TAU};

use crate::geom::{add, rotate2, v2, Point};

pub fn circ(c: &[f64], r: f64, n: usize) -> Vec<Point> {
    crate::geom::linspace(0.0, TAU, n)
        .into_iter()
        .map(|t| add(c, &v2(r * t.cos(), r * t.sin())))
        .collect()
}

pub fn rrect(x0: f64, y0: f64, x1: f64, y1: f64, rad: f64, n: usize) -> Vec<Point> {
    let corners = [
        (x1 - rad, y1 - rad, 0.0_f64),
        (x0 + rad, y1 - rad, 90.0),
        (x0 + rad, y0 + rad, 180.0),
        (x1 - rad, y0 + rad, 270.0),
    ];
    let mut pts = Vec::new();
    for (cx, cy, a0) in corners {
        for t in crate::geom::linspace(a0, a0 + 90.0, n) {
            let tr = t.to_radians();
            pts.push(v2(cx + rad * tr.cos(), cy + rad * tr.sin()));
        }
    }
    pts
}

pub fn rot_pts(pts: &[Point], c: &[f64], t: f64) -> Vec<Point> {
    pts.iter().map(|p| rotate2(p, c, t)).collect()
}

pub fn catmull(ctrl: &[Point], n: usize) -> Vec<Point> {
    if ctrl.is_empty() {
        return vec![];
    }
    if ctrl.len() == 1 {
        return vec![ctrl[0].clone()];
    }
    let mut out = Vec::new();
    for i in 0..ctrl.len() - 1 {
        let p0 = &ctrl[i.saturating_sub(1)];
        let p1 = &ctrl[i];
        let p2 = &ctrl[i + 1];
        let p3 = &ctrl[(i + 2).min(ctrl.len() - 1)];
        for t in crate::geom::linspace(0.0, 1.0, n) {
            let t2 = t * t;
            let t3 = t2 * t;
            let v = v2(
                0.5 * ((2.0 * p1[0])
                    + (-p0[0] + p2[0]) * t
                    + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2
                    + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3),
                0.5 * ((2.0 * p1[1])
                    + (-p0[1] + p2[1]) * t
                    + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2
                    + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3),
            );
            out.push(v);
        }
    }
    out.push(ctrl.last().unwrap().clone());
    out
}

pub fn unit2(v: &[f64]) -> Point {
    let n = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if n > 1e-12 {
        v2(v[0] / n, v[1] / n)
    } else {
        v.to_vec()
    }
}

pub fn arc_pts(cx: f64, cy: f64, rr: f64, a0: f64, a1: f64, n: usize) -> Vec<Point> {
    crate::geom::linspace(a0, a1, n)
        .into_iter()
        .map(|t| v2(cx + rr * t.cos(), cy + rr * t.sin()))
        .collect()
}

pub fn clamp_x(p: Point, x0: f64, x1: f64) -> Point {
    v2(p[0].clamp(x0, x1), p[1])
}

pub fn cos30() -> f64 {
    (PI / 6.0).cos()
}

pub fn sin30() -> f64 {
    (PI / 6.0).sin()
}

pub fn scale_pts(pts: &[Point], s: f64) -> Vec<Point> {
    pts.iter().map(|p| crate::geom::scale(p, s)).collect()
}

pub fn scale_pt(p: &[f64], s: f64) -> Point {
    crate::geom::scale(p, s)
}