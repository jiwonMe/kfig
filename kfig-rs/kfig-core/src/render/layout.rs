use crate::geom::{add, norm, scale, sub, Point};
use crate::scene::Label;

#[path = "layout_gap.rs"]
mod layout_gap;
#[path = "layout_curve.rs"]
mod layout_curve;
#[path = "layout_place.rs"]
mod layout_place;

pub fn layout(
    prims: &[crate::scene::Prim],
    pts: &std::collections::HashMap<String, Point>,
    labels: &mut [Label],
    dots: &[Point],
    hol: &[Point],
) {
    layout_place::place_all(prims, pts, labels, dots, hol);
}

pub(crate) use layout_gap::{box_overlap, largest_gap_dir};

pub(crate) fn sample_obstacles(prims: &[crate::scene::Prim], step: f64) -> Vec<Point> {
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

pub(crate) fn box_hits(obs: &[Point], c: &Point, w: f64, h: f64, pad: f64) -> i32 {
    obs.iter()
        .filter(|p| (p[0] - c[0]).abs() < w / 2.0 + pad && (p[1] - c[1]).abs() < h / 2.0 + pad)
        .count() as i32
}

pub(crate) fn offset_center(p: &Point, d: &Point, w: f64, h: f64, gap: f64) -> Point {
    let dx = d[0].abs() + 1e-9;
    let dy = d[1].abs() + 1e-9;
    let t = (w / 2.0 / dx).min(h / 2.0 / dy);
    add(p, &scale(d, t + gap))
}
