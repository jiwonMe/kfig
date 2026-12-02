use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::geom::{add, scale, v2, Point};
use crate::geom::Misc;

use super::art::Art;
use super::geom::circ;
use crate::scene::Scene;
use crate::scene::Prim;
use crate::error::KFigError;

pub fn roundtable_art(a: &mut Art, n: usize, seats: bool, _shape: &str) {
    let r = 2.0;
    a.path(
        crate::geom::linspace(0.0, TAU, 160)
            .into_iter()
            .map(|t| v2(r * t.cos(), r * t.sin()))
            .collect(),
        true,
        None,
        Some("#ffffff"),
        "#000000",
        None,
        1,
    );
    let off = if n % 2 == 1 {
        FRAC_PI_2
    } else {
        FRAC_PI_2 - PI / n as f64
    };
    if seats {
        for k in 0..n {
            let t = off + TAU * k as f64 / n as f64;
            let c = scale(&v2(t.cos(), t.sin()), 1.42 * r);
            a.path(
                circ(&c, 0.26 * r, 72),
                true,
                None,
                Some("#d4d4d4"),
                "#000000",
                None,
                1,
            );
        }
    }
}

pub fn misc_roundtable(scene: &mut Scene, m: &Misc) -> Result<(), KFigError> {
    let n: usize = m.data.get("n").and_then(|s| s.parse().ok()).unwrap_or(6);
    let r: f64 = m.data.get("r").and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let seat_fill = m
        .data
        .get("seats")
        .map(|s| if s == "white" { "#ffffff" } else { "#d4d4d4" })
        .unwrap_or("#d4d4d4");
    let pts: Vec<Point> = crate::geom::linspace(0.0, TAU, 241)
        .into_iter()
        .map(|t| v2(r * t.cos(), r * t.sin()))
        .collect();
    let mut pr = Prim::path(pts);
    pr.closed = true;
    scene.prims.push(pr);
    let off = if n % 2 == 1 {
        FRAC_PI_2
    } else {
        FRAC_PI_2 - PI / n as f64
    };
    for k in 0..n {
        let t = off + TAU * k as f64 / n as f64;
        let c = scale(&v2(t.cos(), t.sin()), 1.42 * r);
        let rr = 0.26 * r;
        let seat: Vec<Point> = crate::geom::linspace(0.0, TAU, 97)
            .into_iter()
            .map(|s| add(&c, &scale(&v2(s.cos(), s.sin()), rr)))
            .collect();
        let mut pr = Prim::path(seat);
        pr.closed = true;
        pr.fill = Some(seat_fill.to_string());
        scene.prims.push(pr);
    }
    Ok(())
}