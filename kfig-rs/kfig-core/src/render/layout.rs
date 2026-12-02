use crate::geom::{add, norm, scale, sub, unit, v2, Point};
use crate::scene::{Label, ARC_R};

pub fn layout(prims: &[crate::scene::Prim], pts: &std::collections::HashMap<String, Point>, labels: &mut [Label], dots: &[Point], hol: &[Point]) {
    let obs = sample_obstacles(prims, 2.0);
    let mut ptarr: Vec<Point> = pts.values().cloned().collect();
    ptarr.extend(dots.iter().cloned());
    ptarr.extend(hol.iter().cloned());
    let center = if obs.is_empty() && ptarr.is_empty() {
        v2(0.0, 0.0)
    } else {
        let all: Vec<Point> = obs.iter().chain(ptarr.iter()).cloned().collect();
        v2(
            all.iter().map(|p| p[0]).sum::<f64>() / all.len() as f64,
            all.iter().map(|p| p[1]).sum::<f64>() / all.len() as f64,
        )
    };
    let mut order: Vec<usize> = (0..labels.len()).collect();
    order.sort_by_key(|&i| match labels[i].kind.as_str() {
        "fixed" => 0,
        "xtick" | "ytick" | "axis" | "origin" => 1,
        "angle" => 2,
        "point" | "free" => 3,
        "segment" => 4,
        "region" => 5,
        "curve" => 6,
        _ => 9,
    });
    let mut boxes: std::collections::HashMap<usize, (Point, f64, f64)> = std::collections::HashMap::new();
    for &i in &order {
        place_label(i, labels, &obs, &ptarr, &center, &mut boxes);
    }
}

fn sample_obstacles(prims: &[crate::scene::Prim], step: f64) -> Vec<Point> {
    let mut out = Vec::new();
    for p in prims {
        if p.width <= 0.02 && p.kind != "head" {
            continue;
        }
        let mut pts = p.pts.clone();
        if p.closed && !pts.is_empty() {
            pts.push(pts[0].clone());
        }
        for i in 0..pts.len().saturating_sub(1) {
            let a = &pts[i];
            let b = &pts[i + 1];
            let n = (norm(&sub(b, a)) / step).max(1.0) as usize;
            for k in 0..n {
                let t = k as f64 / n as f64;
                out.push(add(a, &scale(&sub(b, a), t)));
            }
        }
        if let Some(last) = pts.last() {
            out.push(last.clone());
        }
    }
    out
}

fn box_hits(obs: &[Point], c: &Point, w: f64, h: f64, pad: f64) -> i32 {
    obs.iter()
        .filter(|p| (p[0] - c[0]).abs() < w / 2.0 + pad && (p[1] - c[1]).abs() < h / 2.0 + pad)
        .count() as i32
}

fn offset_center(p: &Point, d: &Point, w: f64, h: f64, gap: f64) -> Point {
    let dx = d[0].abs() + 1e-9;
    let dy = d[1].abs() + 1e-9;
    let t = (w / 2.0 / dx).min(h / 2.0 / dy);
    add(p, &scale(d, t + gap))
}

fn place_label(
    i: usize,
    labels: &mut [Label],
    obs: &[Point],
    ptarr: &[Point],
    center: &Point,
    boxes: &mut std::collections::HashMap<usize, (Point, f64, f64)>,
) {
    let cost = |c: &Point, l: &Label, extra: f64| -> f64 {
        let mut cst = 60.0 * box_hits(obs, c, l.w, l.h, 1.5) as f64 + extra;
        cst += 300.0
            * ptarr
                .iter()
                .filter(|p| {
                    (p[0] - c[0]).abs() < l.w / 2.0 + 3.0 && (p[1] - c[1]).abs() < l.h / 2.0 + 3.0
                })
                .count() as f64;
        cst
    };
    let kind = labels[i].kind.clone();
    let tex = labels[i].tex.clone();
    let w = labels[i].w;
    let h = labels[i].h;
    match kind.as_str() {
        "fixed" => {
            if let Some(p) = labels[i].data.p.clone() {
                labels[i].center = Some(p);
            }
        }
        "point" | "free" => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            let g = v2(1.0, 1.0);
            let u = unit(&g).unwrap_or(v2(0.707, 0.707));
            labels[i].center = Some(offset_center(&p, &u, w, h, 5.0));
        }
        "segment" => {
            if let (Some(a), Some(b)) = (labels[i].data.a.clone(), labels[i].data.b.clone()) {
                let m = scale(&add(&a, &b), 0.5);
                let t = unit(&sub(&b, &a)).unwrap_or(v2(1.0, 0.0));
                let mut n = v2(-t[1], t[0]);
                if dot2(&sub(&m, center), &n) < 0.0 {
                    n = scale(&n, -1.0);
                }
                labels[i].center = Some(offset_center(&m, &n, w, h, 3.0));
            }
        }
        "angle" => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            let dir = labels[i]
                .data
                .dir
                .as_ref()
                .and_then(|d| match d {
                    crate::scene::LabelDir::Vec(v) => Some(v.clone()),
                    _ => None,
                })
                .unwrap_or(v2(1.0, 0.0));
            let r = labels[i].data.r.unwrap_or(ARC_R) + 5.0;
            labels[i].center = Some(offset_center(&add(&p, &scale(&dir, r)), &dir, w, h, 0.5));
        }
        "xtick" => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            labels[i].center = Some(add(&p, &v2(0.0, -(h / 2.0 + 4.0))));
        }
        "ytick" => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            labels[i].center = Some(add(&p, &v2(-(w / 2.0 + 5.0), 0.0)));
        }
        "axis" | "origin" => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            labels[i].center = Some(add(&p, &v2(-w / 2.0 - 4.0, -h / 2.0 - 4.0)));
        }
        _ => {
            let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
            let mut best = (1e9_f64, p.clone());
            for k in 0..16 {
                let a = std::f64::consts::TAU * k as f64 / 16.0;
                let u = v2(a.cos(), a.sin());
                let c = offset_center(&p, &u, w, h, 6.0);
                let cst = cost(&c, &labels[i], 0.0);
                if cst < best.0 {
                    best = (cst, c);
                }
            }
            labels[i].center = Some(best.1);
        }
    }
    if let Some(c) = &labels[i].center {
        boxes.insert(i, (c.clone(), w, h));
    }
}

fn dot2(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}