use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::geom::v2;
use crate::model::Value;

use super::art::{merge_scaled, Art};
use super::util::value_list;
use crate::scene::style;

pub fn chairs(a: &mut Art, _kw: &HashMap<String, Value>, args: &[Value]) {
    let numbers = if !args.is_empty() {
        value_list(Some(&args[0]))
    } else {
        vec![]
    };
    let mut sub = Art::new();
    draw_chairs(&mut sub, &numbers, None);
    merge_scaled(a, &mut sub, 1.7, false);
}

fn draw_chairs(a: &mut Art, numbers: &[String], start: Option<f64>) {
    let n = numbers.len();
    let r = 2.15;
    let k = 0.62;
    let p3 = |x: f64, y: f64, z: f64| v2(x, y * k + z);
    for j in 0..8 {
        let col = (0xf6 - j as i32 * (0xf6 - 0xe6) / 7) as u8;
        let rr = 3.0 * (1.0 - j as f64 * 0.07);
        a.path(
            crate::geom::linspace(0.0, TAU, 96)
                .into_iter()
                .map(|t| p3(rr * t.cos(), rr * t.sin() + 0.15, -0.05))
                .collect(),
            true,
            Some(0.0),
            Some(&format!("#{:02x}{:02x}{:02x}", col, col, col)),
            "#00000000",
            None,
            0,
        );
    }
    let t0 = if n % 2 == 0 {
        FRAC_PI_2 + start.unwrap_or(PI / n as f64)
    } else {
        FRAC_PI_2
    };
    let mut chairs: Vec<(f64, f64, String)> = numbers
        .iter()
        .enumerate()
        .map(|(i, num)| {
            let t = t0 + TAU * i as f64 / n as f64;
            (t.sin(), t, num.clone())
        })
        .collect();
    chairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let g = style::W;
    for (rank, (_, t, num)) in chairs.iter().enumerate() {
        let cx = r * t.cos();
        let cy = r * t.sin();
        let mut dx = -t.cos();
        let mut dy = -t.sin() - 0.45;
        let nn = (dx * dx + dy * dy).sqrt();
        dx /= nn;
        dy /= nn;
        let ex = -dy;
        let ey = dx;
        let (hw, sd, sh, bh0, bh1) = (0.34, 0.62, 0.62, 0.74, 1.38);
        let l = |u: f64, v: f64, z: f64| p3(cx + ex * u + dx * v, cy + ey * u + dy * v, z);
        let lay = 1 + rank as i32 * 4;
        let front = dy < 0.05;
        let tube = |a: &mut Art, pts: Vec<_>, layer: i32| {
            a.path(pts.clone(), false, Some(g * 2.6), None, "#3a3a3a", None, layer);
            a.path(pts, false, Some(g * 1.3), None, "#c8c8c8", None, layer);
        };
        let seatpoly = |z: f64, shrink: f64| {
            let rad = 0.07;
            let corners = [
                (hw - rad, sd / 2.0 - rad, 0.0),
                (-hw + rad, sd / 2.0 - rad, 90.0),
                (-hw + rad, -sd / 2.0 + rad, 180.0),
                (hw - rad, -sd / 2.0 + rad, 270.0),
            ];
            let mut pts = Vec::new();
            for (cu, cv, a0) in corners {
                for a in crate::geom::linspace(a0, a0 + 90.0, 4) {
                    let tr = a.to_radians();
                    pts.push(l(
                        cu + rad * tr.cos() - shrink,
                        cv + rad * tr.sin(),
                        z,
                    ));
                }
            }
            pts
        };
        let tilt = |z: f64| -sd / 2.0 - 0.12 * (z - sh) / (bh1 - sh);
        for u in [-hw - 0.02, hw + 0.02] {
            tube(
                a,
                vec![
                    l(u, tilt(bh1 - 0.05), bh1 - 0.05),
                    l(u, sd / 2.0 + 0.12, 0.0),
                ],
                lay + 1,
            );
            tube(
                a,
                vec![l(u, sd / 2.0 - 0.04, sh), l(u, -sd / 2.0 - 0.2, 0.0)],
                lay + 1,
            );
        }
        tube(
            a,
            vec![l(-hw, sd / 2.0 + 0.03, 0.14), l(hw, sd / 2.0 + 0.03, 0.14)],
            lay + 1,
        );
        let (seat_lay, back_lay) = if front {
            (lay + 3, lay + 2)
        } else {
            (lay + 2, lay + 3)
        };
        a.path(
            seatpoly(sh - 0.035, 0.0),
            true,
            Some(g),
            Some("#9e9e9e"),
            "#000000",
            None,
            seat_lay,
        );
        a.path(
            seatpoly(sh, 0.0),
            true,
            Some(g),
            Some("#d2d2d2"),
            "#000000",
            None,
            seat_lay,
        );
        let back = rounded_panel(
            &l,
            -hw - 0.03,
            hw + 0.03,
            bh0,
            bh1,
            0.12,
            &tilt,
        );
        a.path(
            back.clone(),
            true,
            Some(g),
            Some(if front { "#e2e2e2" } else { "#c4c4c4" }),
            "#000000",
            None,
            back_lay,
        );
        if front && !num.is_empty() {
            let mx: f64 = back.iter().map(|p| p[0]).sum::<f64>() / back.len() as f64;
            let my: f64 = back.iter().map(|p| p[1]).sum::<f64>() / back.len() as f64;
            a.text(num, &[mx, my], 0.95, "#000000");
        }
    }
}

fn rounded_panel(
    l: &dyn Fn(f64, f64, f64) -> Vec<f64>,
    u0: f64,
    u1: f64,
    z0: f64,
    z1: f64,
    rad: f64,
    vz: &dyn Fn(f64) -> f64,
) -> Vec<Vec<f64>> {
    let corners = [
        (u1 - rad, z1 - rad, 0.0),
        (u0 + rad, z1 - rad, 90.0),
        (u0 + rad, z0 + rad, 180.0),
        (u1 - rad, z0 + rad, 270.0),
    ];
    let mut pts = Vec::new();
    for (cu, cz, a0) in corners {
        for a in crate::geom::linspace(a0, a0 + 90.0, 5) {
            let tr = a.to_radians();
            let uu = cu + rad * tr.cos();
            let zz = cz + rad * tr.sin();
            pts.push(l(uu, vz(zz), zz));
        }
    }
    pts
}