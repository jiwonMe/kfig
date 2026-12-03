use std::collections::HashMap;

use crate::geom::{add, norm, scale, sub, unit, v2, Point};
use crate::scene::{Label, LabelDir, ARC_R, FONT};

use super::layout_gap::{box_overlap, largest_gap_dir};
use super::{box_hits, offset_center, sample_obstacles};

const DIRV: &[(&str, [f64; 2])] = &[
    ("left", [-1.0, 0.0]),
    ("right", [1.0, 0.0]),
    ("top", [0.0, 1.0]),
    ("bottom", [0.0, -1.0]),
    ("above", [0.0, 1.0]),
    ("below", [0.0, -1.0]),
    ("up", [0.0, 1.0]),
    ("down", [0.0, -1.0]),
    ("topleft", [-0.707, 0.707]),
    ("topright", [0.707, 0.707]),
    ("bottomleft", [-0.707, -0.707]),
    ("bottomright", [0.707, -0.707]),
];

fn dir_named(s: &str) -> Point {
    DIRV
        .iter()
        .find(|(k, _)| *k == s)
        .map(|(_, v)| v.to_vec())
        .unwrap_or_else(|| unit(&v2(1.0, 1.0)).unwrap())
}

pub fn place_all(
    prims: &[crate::scene::Prim],
    pts: &HashMap<String, Point>,
    labels: &mut [Label],
    dots: &[Point],
    hol: &[Point],
) {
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
    let mut boxes: HashMap<usize, (Point, f64, f64)> = HashMap::new();
    let mut cur: Option<usize> = None;
    let cost_box = |c: &Point, l: &Label, extra: f64, ptarr: &[Point], boxes: &HashMap<usize, (Point, f64, f64)>, cur: Option<usize>| -> f64 {
        let mut cst = 60.0 * box_hits(&obs, c, l.w, l.h, 1.5) as f64 + extra;
        cst += 300.0
            * ptarr
                .iter()
                .filter(|p| (p[0] - c[0]).abs() < l.w / 2.0 + 3.0 && (p[1] - c[1]).abs() < l.h / 2.0 + 3.0)
                .count() as f64;
        for (jj, (_, w2, h2)) in boxes {
            if Some(*jj) != cur {
                let c2 = boxes[jj].0.clone();
                if box_overlap(c, l.w, l.h, &c2, *w2, *h2, 3.0) {
                    cst += 150.0;
                }
            }
        }
        cst
    };
    for &i in &order {
        cur = Some(i);
        let l = &labels[i];
        match l.kind.as_str() {
            "fixed" => {
                if let Some(p) = l.data.p.clone() {
                    labels[i].center = Some(p);
                }
            }
            "xtick" => place_xtick(i, labels),
            "ytick" => place_ytick(i, labels),
            "axis" | "origin" => place_origin_axis(i, labels),
            "point" | "free" => place_point(i, labels, &obs, &ptarr, &boxes, &cost_box),
            "angle" => place_angle(i, labels, &boxes, &cost_box),
            "segment" => place_segment(i, labels, &center, &boxes, &cost_box),
            "curve" => super::layout_curve::place_curve(i, labels, &obs, &boxes, &cost_box),
            _ => place_generic(i, labels, &center, &boxes, &cost_box),
        }
        if let Some(c) = &labels[i].center {
            boxes.insert(i, (c.clone(), labels[i].w, labels[i].h));
        }
    }
    for _ in 0..2 {
        for &i in &order {
            if labels[i].kind != "fixed" {
                cur = Some(i);
                match labels[i].kind.as_str() {
                    "point" | "free" => place_point(i, labels, &obs, &ptarr, &boxes, &cost_box),
                    "angle" => place_angle(i, labels, &boxes, &cost_box),
                    "curve" => super::layout_curve::place_curve(i, labels, &obs, &boxes, &cost_box),
                    "segment" => place_segment(i, labels, &center, &boxes, &cost_box),
                    _ => {}
                }
                if let Some(c) = &labels[i].center {
                    boxes.insert(i, (c.clone(), labels[i].w, labels[i].h));
                }
            }
        }
    }
}

fn place_xtick(i: usize, labels: &mut [Label]) {
    let p = labels[i].data.p.clone().unwrap_or(v2(0.0, 0.0));
    let h = labels[i].h;
    labels[i].center = Some(add(&p, &v2(0.0, -(h / 2.0 + 4.0))));
}

fn place_ytick(i: usize, labels: &mut [Label]) {
    let p = labels[i].data.p.clone().unwrap_or(v2(0.0, 0.0));
    let w = labels[i].w;
    labels[i].center = Some(add(&p, &v2(-(w / 2.0 + 5.0), 0.0)));
}

fn place_origin_axis(i: usize, labels: &mut [Label]) {
    let p = labels[i].data.p.clone().unwrap_or(v2(0.0, 0.0));
    let w = labels[i].w;
    let h = labels[i].h;
    labels[i].center = Some(add(&p, &v2(-w / 2.0 - 4.0, -h / 2.0 - 4.0)));
}

fn place_point(
    i: usize,
    labels: &mut [Label],
    obs: &[Point],
    ptarr: &[Point],
    boxes: &HashMap<usize, (Point, f64, f64)>,
    cost_box: &dyn Fn(&Point, &Label, f64, &[Point], &HashMap<usize, (Point, f64, f64)>, Option<usize>) -> f64,
) {
    let p = labels[i].data.p.clone().unwrap_or(v2(0.0, 0.0));
    let l = &labels[i];
    let r = 3.2 * FONT;
    let (g, _) = largest_gap_dir(obs, &p, r);
    let mut gdir = g;
    if let Some(LabelDir::Named(ref w)) = labels[i].data.dir {
        gdir = dir_named(w);
    }
    let mut best = (1e9_f64, p.clone());
    let onaxis = labels[i].data.onaxis.as_deref();
    for k in 0..32 {
        let a = std::f64::consts::TAU * k as f64 / 32.0;
        let u = v2(a.cos(), a.sin());
        let dev = (u[0] * gdir[0] + u[1] * gdir[1]).clamp(-1.0, 1.0).acos();
        if labels[i].data.dir.is_some() && onaxis != Some("O") && dev > std::f64::consts::FRAC_PI_3 + 1e-9 {
            continue;
        }
        for (gp, extra) in [(2.0, 0.0), (5.0, 8.0), (9.0, 20.0)] {
            let c = offset_center(&p, &u, l.w, l.h, gp);
            let mut ex = extra + 12.0 * dev;
            if onaxis == Some("x") && labels[i].data.dir.is_none() {
                ex += 45.0 * (0.0_f64).max(u[1] + 0.15);
                ex += 35.0 * (1.0 - (-c[1].abs() / 10.0).exp());
            }
            if onaxis == Some("y") && labels[i].data.dir.is_none() {
                ex += 22.0 * (0.0_f64).max(u[0] + 0.15);
                ex += 35.0 * (1.0 - (-c[0].abs() / 10.0).exp());
            }
            if onaxis == Some("O") && labels[i].data.dir.is_none() {
                gdir = v2(-0.707, -0.707);
                ex += 90.0 * dev;
            }
            if labels[i].data.dir.is_some() && onaxis != Some("O") {
                ex += 40.0 * dev;
            }
            let cst = cost_box(&c, l, ex, ptarr, boxes, Some(i));
            if cst < best.0 {
                best = (cst, c);
            }
        }
    }
    labels[i].center = Some(best.1);
}

fn place_angle(
    i: usize,
    labels: &mut [Label],
    boxes: &HashMap<usize, (Point, f64, f64)>,
    cost_box: &dyn Fn(&Point, &Label, f64, &[Point], &HashMap<usize, (Point, f64, f64)>, Option<usize>) -> f64,
) {
    let l = &labels[i];
    let p = l.data.p.clone().unwrap_or(v2(0.0, 0.0));
    let base = l
        .data
        .dir
        .as_ref()
        .and_then(|d| match d {
            LabelDir::Vec(v) => Some(v.clone()),
            LabelDir::Named(s) => Some(dir_named(s)),
        })
        .map(|v| v[1].atan2(v[0]))
        .unwrap_or(0.0);
    let sp = l.data.span.unwrap_or(0.5);
    let mut best = (1e9_f64, p.clone());
    for k in [0, 1, 2, 3, 5, 8] {
        for da in [0.0, 0.3, -0.3] {
            let ang = base + da * sp;
            let u = v2(ang.cos(), ang.sin());
            let r = l.data.r.unwrap_or(ARC_R) + 2.0 + k as f64 * 3.0;
            let c = offset_center(&add(&p, &scale(&u, r)), &u, l.w, l.h, 0.5);
            let cst = cost_box(&c, l, k as f64 * 14.0 + da.abs() * 20.0, &[], boxes, Some(i));
            if cst < best.0 {
                best = (cst, c);
            }
        }
    }
    labels[i].center = Some(best.1);
}

fn place_segment(
    i: usize,
    labels: &mut [Label],
    center: &Point,
    boxes: &HashMap<usize, (Point, f64, f64)>,
    cost_box: &dyn Fn(&Point, &Label, f64, &[Point], &HashMap<usize, (Point, f64, f64)>, Option<usize>) -> f64,
) {
    let (Some(a), Some(b)) = (labels[i].data.a.clone(), labels[i].data.b.clone()) else {
        return;
    };
    let m = scale(&add(&a, &b), 0.5);
    let t = unit(&sub(&b, &a)).unwrap_or(v2(1.0, 0.0));
    let mut n = v2(-t[1], t[0]);
    if dot(&sub(&m, center), &n) < 0.0 {
        n = scale(&n, -1.0);
    }
    let l = &labels[i];
    let mut best = (1e9_f64, m.clone());
    for (s, pen) in [(n.clone(), 0.0), (scale(&n, -1.0), 25.0)] {
        for f in [0.5, 0.42, 0.58, 0.35, 0.65] {
            let c = offset_center(&add(&a, &scale(&sub(&b, &a), f)), &s, l.w, l.h, 3.0);
            let cst = cost_box(&c, l, pen + 30.0 * (f - 0.5).abs(), &[], boxes, Some(i));
            if cst < best.0 {
                best = (cst, c);
            }
        }
    }
    labels[i].center = Some(best.1);
}

fn place_generic(
    i: usize,
    labels: &mut [Label],
    center: &Point,
    boxes: &HashMap<usize, (Point, f64, f64)>,
    cost_box: &dyn Fn(&Point, &Label, f64, &[Point], &HashMap<usize, (Point, f64, f64)>, Option<usize>) -> f64,
) {
    let p = labels[i].data.p.clone().unwrap_or_else(|| center.clone());
    let l = &labels[i];
    let mut best = (1e9_f64, p.clone());
    for k in 0..16 {
        let a = std::f64::consts::TAU * k as f64 / 16.0;
        let u = v2(a.cos(), a.sin());
        let c = offset_center(&p, &u, l.w, l.h, 6.0);
        let cst = cost_box(&c, l, 0.0, &[], boxes, Some(i));
        if cst < best.0 {
            best = (cst, c);
        }
    }
    labels[i].center = Some(best.1);
}

fn dot(a: &Point, b: &Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}