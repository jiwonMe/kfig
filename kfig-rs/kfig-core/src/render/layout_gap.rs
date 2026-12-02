use crate::geom::{norm, scale, sub, unit, v2, Point};

pub fn largest_gap_dir(obs: &[Point], p: &Point, r: f64) -> (Point, f64) {
    if obs.is_empty() {
        return (scale(&unit(&v2(1.0, 1.0)).unwrap(), 1.0), std::f64::consts::TAU);
    }
    let mut ang: Vec<f64> = obs
        .iter()
        .filter_map(|q| {
            let d = sub(q, p);
            let dist = norm(&d);
            if dist > 1.0 && dist < r {
                Some(d[1].atan2(d[0]))
            } else {
                None
            }
        })
        .collect();
    if ang.is_empty() {
        return (scale(&unit(&v2(1.0, 1.0)).unwrap(), 1.0), std::f64::consts::TAU);
    }
    ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut gaps: Vec<f64> = ang
        .windows(2)
        .map(|w| w[1] - w[0])
        .chain(std::iter::once(*ang.first().unwrap() + std::f64::consts::TAU - ang.last().unwrap()))
        .collect();
    let (i, &gmax) = gaps
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .unwrap();
    let mid = ang[i] + gmax / 2.0;
    (v2(mid.cos(), mid.sin()), gmax)
}

pub fn box_overlap(c1: &Point, w1: f64, h1: f64, c2: &Point, w2: f64, h2: f64, pad: f64) -> bool {
    (c1[0] - c2[0]).abs() < (w1 + w2) / 2.0 + pad && (c1[1] - c2[1]).abs() < (h1 + h2) / 2.0 + pad
}