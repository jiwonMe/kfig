use std::collections::HashMap;
use std::f64::consts::PI;

use crate::geom::{add, scale, sub, v2, Point};
use crate::model::Value;

use super::art::Art;
use super::geom::unit2;
use crate::scene::style;

pub fn dice(a: &mut Art, kw: &HashMap<String, Value>, args: &[Value]) {
    let top = kw.get("top").and_then(|v| v.as_f64()).unwrap_or(1.0) as i32;
    let left = kw
        .get("left")
        .and_then(|v| v.as_f64().map(|n| n as i32))
        .or_else(|| args.first().and_then(|v| v.as_f64().map(|n| n as i32)))
        .or_else(|| kw.get("k").and_then(|v| v.as_f64().map(|n| n as i32)))
        .unwrap_or(2);
    let right = kw
        .get("right")
        .and_then(|v| v.as_f64().map(|n| n as i32))
        .unwrap_or(3);
    let s = 1.0;
    let c30 = (PI / 6.0).cos() * s;
    let s30 = (PI / 6.0).sin() * s;
    let o = v2(0.0, 0.0);
    let l = vec![o.clone(), v2(-c30, s30), v2(-c30, s30 + s), v2(0.0, s)];
    let r = vec![o.clone(), v2(c30, s30), v2(c30, s30 + s), v2(0.0, s)];
    let t = vec![v2(0.0, s), v2(-c30, s30 + s), v2(0.0, 2.0 * s30 + s), v2(c30, s30 + s)];
    for face in [&l, &r, &t] {
        a.path(face.clone(), true, Some(style::W), Some("#ffffff"), "#000000", None, 1);
    }
    pips(a, &o, &sub(&l[1], &o), &sub(&l[3], &o), left, s);
    pips(a, &o, &sub(&r[1], &o), &sub(&r[3], &o), right, s);
    pips(a, &t[0], &sub(&t[1], &t[0]), &sub(&t[3], &t[0]), top, s);
}

fn pips(a: &mut Art, o: &Point, u: &Point, v: &Point, n: i32, s: f64) {
    let layout: &[&[(f64, f64)]] = &[
        &[(0.5, 0.5)],
        &[(0.25, 0.75), (0.75, 0.25)],
        &[(0.25, 0.75), (0.5, 0.5), (0.75, 0.25)],
        &[(0.27, 0.27), (0.27, 0.73), (0.73, 0.27), (0.73, 0.73)],
        &[
            (0.27, 0.27),
            (0.27, 0.73),
            (0.5, 0.5),
            (0.73, 0.27),
            (0.73, 0.73),
        ],
        &[
            (0.27, 0.25),
            (0.27, 0.5),
            (0.27, 0.75),
            (0.73, 0.25),
            (0.73, 0.5),
            (0.73, 0.75),
        ],
    ];
    let lay = layout[(n.clamp(1, 6) - 1) as usize];
    let r = (if n == 1 { 0.17 } else { 0.085 }) * s;
    let uu = unit2(u);
    let vv = unit2(v);
    for &(ab, bb) in lay {
        let c = add(o, &add(&scale(&uu, ab), &scale(&vv, bb)));
        let pts: Vec<Point> = crate::geom::linspace(0.0, 2.0 * PI, 24)
            .into_iter()
            .map(|t| {
                add(
                    &c,
                    &add(
                        &scale(&uu, r * t.cos()),
                        &scale(&vv, r * t.sin()),
                    ),
                )
            })
            .collect();
        a.path(pts, true, Some(0.0), Some("#000000"), "#000000", None, 2);
    }
}