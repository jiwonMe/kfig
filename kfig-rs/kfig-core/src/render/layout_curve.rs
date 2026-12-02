use crate::geom::{add, norm, scale, sub, unit, v2, Point};
use crate::scene::{Label, LabelDir};

use super::offset_center;

pub fn place_curve(
    i: usize,
    labels: &mut [Label],
    obs: &[Point],
    boxes: &std::collections::HashMap<usize, (Point, f64, f64)>,
    cost_box: &dyn Fn(&Point, &Label, f64, &[Point], &std::collections::HashMap<usize, (Point, f64, f64)>, Option<usize>) -> f64,
) {
    let l = &labels[i];
    let pls = match &l.data.pls {
        Some(p) if !p.is_empty() => p.clone(),
        _ => {
            return;
        }
    };
    if let Some(ref ft) = l.data.foot {
        if l.data.dir.is_none() {
            let mut best = (1e9_f64, ft.clone());
            let hw = l.w / 2.0;
            let hh = l.h / 2.0;
            for (off, pen) in [
                (v2(0.0, -(hh + 5.0)), 0.0),
                (v2(hw + 6.0, -(hh + 5.0)), 6.0),
                (v2(-(hw + 6.0), -(hh + 5.0)), 6.0),
            ] {
                let c = add(ft, &off);
                let cst = cost_box(&c, l, pen, &[], boxes, Some(i));
                if cst < best.0 {
                    best = (cst, c);
                }
            }
            if best.0 < 60.0 {
                labels[i].center = Some(best.1);
                return;
            }
        }
    }
    let mut best: Option<(f64, Point)> = None;
    let isline = l.data.line;
    for pl in &pls {
        let n = pl.len();
        if n < 2 {
            continue;
        }
        let closed = norm(&sub(&pl[0], &pl[n - 1])) < 1e-3 * (1.0 + norm(&pl[0]));
        let mut seglens = Vec::with_capacity(n - 1);
        let mut acc = 0.0;
        for j in 1..n {
            let d = norm(&sub(&pl[j], &pl[j - 1]));
            seglens.push(d);
            acc += d;
        }
        let total = acc.max(1e-9);
        let fr: Vec<f64> = if closed || isline {
            (0..=40).map(|k| k as f64 / 40.0).collect()
        } else {
            let mut v: Vec<f64> = (0..9).map(|k| k as f64 * 0.2 / 8.0).collect();
            v.extend((0..23).map(|k| 0.45 + k as f64 * 0.55 / 22.0));
            v
        };
        let top_end = if pl[n - 1][1] >= pl[0][1] - 1e-9 { 1.0 } else { 0.0 };
        for f in fr {
            let target = f * total;
            let mut j = 1usize;
            let mut run = 0.0;
            while j < n && run + seglens[j - 1] < target {
                run += seglens[j - 1];
                j += 1;
            }
            j = j.clamp(1, n - 1);
            let seg = seglens[j - 1].max(1e-9);
            let t = (target - run) / seg;
            let p = add(&pl[j - 1], &scale(&sub(&pl[j], &pl[j - 1]), t));
            let tangent = unit(&sub(&pl[j], &pl[j - 1])).unwrap_or(v2(1.0, 0.0));
            let nn = v2(-tangent[1], tangent[0]);
            for sgn in [1.0, -1.0] {
                let mut u = scale(&nn, sgn);
                if f > 0.97 && !closed {
                    u = unit(&add(&u, &scale(&tangent, 0.8))).unwrap_or(u);
                }
                if f < 0.03 && !closed {
                    u = unit(&add(&scale(&u, -1.0), &scale(&tangent, -0.8))).unwrap_or(u);
                }
                let gps: &[(f64, f64)] = if !closed && !isline && (f > 0.97 || f < 0.03) {
                    &[(7.0, 0.0), (12.0, 6.0), (20.0, 16.0)]
                } else {
                    &[(4.0, 0.0), (10.0, 6.0), (20.0, 16.0)]
                };
                for &(gp, gpen) in gps {
                    let u_dir = unit(&u).unwrap_or_else(|_| u.clone());
                    let c = offset_center(&p, &u_dir, l.w, l.h, gp);
                    let mut pref = gpen;
                    if isline {
                        let vert = (pl[n - 1][0] - pl[0][0]).abs() < 0.25 * (pl[n - 1][1] - pl[0][1]).abs();
                        let endness = f.min(1.0 - f);
                        pref += 40.0 * endness + if vert { 12.0 * f } else { 0.0 };
                    } else if !closed {
                        pref += 45.0 * (top_end - f).abs();
                    }
                    if closed {
                        let cen = pl.iter().fold(v2(0.0, 0.0), |a, p| add(&a, p));
                        let cen = scale(&cen, 1.0 / pl.len() as f64);
                        if dot(&sub(&c, &cen), &u_dir) < 0.0 {
                            pref += 30.0;
                        }
                    }
                    if let Some(LabelDir::Named(ref want)) = l.data.dir {
                        let lo = pl.iter().fold([f64::INFINITY; 2], |lo, p| [lo[0].min(p[0]), lo[1].min(p[1])]);
                        let hi = pl.iter().fold([f64::NEG_INFINITY; 2], |hi, p| [hi[0].max(p[0]), hi[1].max(p[1])]);
                        let mid = v2((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
                        let g = dir_named(want);
                        let du = dot(&unit(&sub(&c, &mid)).unwrap_or(v2(1.0, 0.0)), &g);
                        pref += 60.0 * (1.0 - du);
                    }
                    let cst = cost_box(&c, l, pref, &[], boxes, Some(i));
                    if best.as_ref().map(|b| cst < b.0).unwrap_or(true) {
                        best = Some((cst, c));
                    }
                }
            }
        }
    }
    let center = match best {
        Some((_, c)) => c,
        None => v2(0.0, 0.0),
    };
    labels[i].center = Some(center);
}

fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn dir_named(s: &str) -> Point {
    match s {
        "left" => v2(-1.0, 0.0),
        "right" => v2(1.0, 0.0),
        "top" | "above" | "up" => v2(0.0, 1.0),
        "bottom" | "below" | "down" => v2(0.0, -1.0),
        _ => unit(&v2(1.0, 1.0)).unwrap(),
    }
}