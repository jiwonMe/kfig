use std::f64::consts::PI;

use super::error::{GeoFail, GeoResult};
use super::types::{GeoObject, LineKind};
use super::vec::{add, linspace, norm, scale, sub, unit, Point};

pub type View = ((f64, f64), (f64, f64));

pub fn split_finite(xs: &[f64], ys: &[f64], y0: f64, y1: f64) -> Vec<Vec<Point>> {
    let lo = y0;
    let hi = y1;
    let mut runs = Vec::new();
    let mut cur: Vec<Point> = Vec::new();
    let ok = |i: usize| ys[i].is_finite() && ys[i] >= lo && ys[i] <= hi;
    for i in 0..xs.len() {
        if ok(i) {
            if cur.is_empty() && i > 0 && ys[i - 1].is_finite() {
                let yb = if ys[i - 1] > hi { hi } else { lo };
                let t = (yb - ys[i - 1]) / (ys[i] - ys[i - 1]);
                cur.push(vec![xs[i - 1] + t * (xs[i] - xs[i - 1]), yb]);
            }
            cur.push(vec![xs[i], ys[i]]);
        } else if !cur.is_empty() {
            if ys[i].is_finite() {
                let yb = if ys[i] > hi { hi } else { lo };
                let t = (yb - ys[i - 1]) / (ys[i] - ys[i - 1]);
                cur.push(vec![xs[i - 1] + t * (xs[i] - xs[i - 1]), yb]);
            }
            if cur.len() > 1 {
                runs.push(cur);
            }
            cur = Vec::new();
        }
    }
    if cur.len() > 1 {
        runs.push(cur);
    }
    runs
}

fn implicit_lines(f: &super::types::ImplicitFn, view: View, nx: usize) -> Vec<Vec<Point>> {
    let ((x0, x1), (y0, y1)) = view;
    let gx: Vec<f64> = linspace(x0, x1, nx);
    let gy: Vec<f64> = linspace(y0, y1, nx);
    let mut z = vec![vec![0.0; nx]; nx];
    for (j, y) in gy.iter().enumerate() {
        for (i, x) in gx.iter().enumerate() {
            let v = f(*x, *y);
            z[j][i] = if v.is_finite() { v } else { 1e9 };
        }
    }
    let mut segments: Vec<Vec<Point>> = Vec::new();
    for j in 0..nx - 1 {
        for i in 0..nx - 1 {
            let v = [z[j][i], z[j][i + 1], z[j + 1][i + 1], z[j + 1][i]];
            let s = v.map(|x| if x > 0.0 { 1 } else if x < 0.0 { -1 } else { 0 });
            if s.iter().all(|&x| x == 0) {
                continue;
            }
            let mut pts = Vec::new();
            let edges = [
                ((gx[i], gy[j]), (gx[i + 1], gy[j]), v[0], v[1]),
                ((gx[i + 1], gy[j]), (gx[i + 1], gy[j + 1]), v[1], v[2]),
                ((gx[i + 1], gy[j + 1]), (gx[i], gy[j + 1]), v[2], v[3]),
                ((gx[i], gy[j + 1]), (gx[i], gy[j]), v[3], v[0]),
            ];
            for ((xa, ya), (xb, yb), z0, z1) in edges {
                if z0 == 0.0 && z1 == 0.0 {
                    continue;
                }
                if z0 * z1 < 0.0 || z0 == 0.0 || z1 == 0.0 {
                    let t = z0 / (z0 - z1);
                    pts.push(vec![xa + t * (xb - xa), ya + t * (yb - ya)]);
                }
            }
            if pts.len() >= 2 {
                segments.push(pts);
            }
        }
    }
    segments
}

pub fn polyline_curve(obj: &GeoObject, view: View, n: usize) -> GeoResult<Vec<Vec<Point>>> {
    let ((x0, x1), (y0, y1)) = view;
    match obj {
        GeoObject::Line(l) => {
            if matches!(l.kind, LineKind::Segment | LineKind::Vector) {
                return Ok(vec![vec![l.p.clone(), l.q.clone()]]);
            }
            let big = 4.0 * (x1 - x0).max(y1 - y0) + norm(&l.p);
            let d = unit(&l.d())?;
            let a = if matches!(l.kind, LineKind::Ray) {
                l.p.clone()
            } else {
                sub(&l.p, &scale(&d, big))
            };
            Ok(vec![vec![a, add(&l.p, &scale(&d, big))]])
        }
        GeoObject::Circle(c) => {
            let ts = linspace(0.0, 2.0 * PI, n + 1);
            let pts: GeoResult<Vec<_>> = ts.into_iter().map(|t| c.at(t)).collect();
            Ok(vec![pts?])
        }
        GeoObject::Arc(a) => Ok(vec![a.sample(n)?]),
        GeoObject::Graph(g) => {
            let lo = g.lo.unwrap_or(x0);
            let hi = g.hi.unwrap_or(x1);
            let xs = linspace(lo, hi, n * 2);
            let ys: Vec<f64> = xs.iter().map(|x| g.f.eval(*x)).collect();
            let dy: Vec<f64> = ys.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            let med = median(&dy);
            let mut jumps = Vec::new();
            for (i, d) in dy.iter().enumerate() {
                if *d > 0.04 * (y1 - y0) && *d > 25.0 * (med + 1e-12) {
                    jumps.push(i);
                }
            }
            let mut out = Vec::new();
            let mut start = 0usize;
            let mut all_jumps = jumps;
            all_jumps.push(xs.len().saturating_sub(1));
            for j in all_jumps {
                out.extend(split_finite(&xs[start..=j], &ys[start..=j], y0, y1));
                start = j + 1;
            }
            Ok(out)
        }
        GeoObject::Implicit(im) => Ok(implicit_lines(&im.f, view, 120)),
        GeoObject::PCurve(pc) => {
            let ts = linspace(pc.lo, pc.hi, n);
            Ok(vec![ts.iter().map(|t| (pc.pts_fn)(*t)).collect()])
        }
        GeoObject::Polygon(pg) => {
            let mut pts = pg.pts.clone();
            if let Some(first) = pts.first() {
                pts.push(first.clone());
            }
            Ok(vec![pts])
        }
        _ => Err(GeoFail::msg(format!(
            "cannot sample {}",
            std::any::type_name::<GeoObject>()
        ))),
    }
}

fn median(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut v = vals.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}