use crate::geom::{add, v2, Point};

use super::art::Art;
use super::geom::{circ, clamp_x, rot_pts, rrect};
use crate::scene::style;

pub fn ball(a: &mut Art, c: &[f64], r: f64, kind: &str, txt: Option<&str>) {
    let fill = match kind {
        "white" => "#ffffff",
        "black" => "#3a3a3a",
        _ => "#bdbdbd",
    };
    a.path(
        circ(c, r, 72),
        true,
        Some(style::W),
        Some(fill),
        "#000000",
        None,
        2,
    );
    if kind == "gray" || kind == "black" {
        let (lo, hi) = if kind == "gray" { (0xbd, 0xf2) } else { (0x3a, 0x6a) };
        for j in 1..9 {
            let f = 1.0 - j as f64 / 9.5;
            let t = lo + (hi - lo) * j / 8;
            let col = format!("#{:02x}{:02x}{:02x}", t, t, t);
            let cc = add(c, &v2(-0.28 * r * (1.0 - f), 0.3 * r * (1.0 - f)));
            a.path(
                circ(&cc, r * f, 48),
                true,
                Some(0.0),
                Some(&col),
                "#00000000",
                None,
                2,
            );
        }
    }
    if let Some(t) = txt {
        if !t.is_empty() {
            let col = if kind == "black" { "#ffffff" } else { "#000000" };
            a.text(t, c, 0.95, col);
        }
    }
}

pub fn tile(
    a: &mut Art,
    c: &[f64],
    s: f64,
    txt: Option<&str>,
    tilt: f64,
    double: bool,
    aspect: f64,
    shadow: bool,
    corner: f64,
    pattern: Option<&str>,
    text_scale: f64,
) {
    let w = s / 2.0;
    let h = s * aspect / 2.0;
    let rad = corner.max(0.005) * s;
    let mut pts = rrect(c[0] - w, c[1] - h, c[0] + w, c[1] + h, rad, 6);
    if shadow {
        let sh: Vec<Point> = rot_pts(&pts, c, tilt)
            .into_iter()
            .map(|p| v2(p[0] + 0.06 * s, p[1] - 0.06 * s))
            .collect();
        a.path(sh, true, Some(0.0), Some("#9c9c9c"), "#00000000", None, 2);
    }
    a.path(
        rot_pts(&pts, c, tilt),
        true,
        Some(style::W),
        Some("#ffffff"),
        "#000000",
        None,
        2,
    );
    if double {
        let q = rrect(
            c[0] - w * 0.8,
            c[1] - h * 0.8,
            c[0] + w * 0.8,
            c[1] + h * 0.8,
            0.08 * s,
            6,
        );
        a.path(
            rot_pts(&q, c, tilt),
            true,
            Some(style::W * 0.7),
            None,
            "#000000",
            None,
            2,
        );
    }
    let txt_c = if pattern == Some("wave") {
        let r = s / 8.0;
        let base = c[1] - h + 0.02 * s;
        for row in 0..2 {
            let y = base + row as f64 * r * 0.55;
            let mut x = c[0] - w + r * if row == 0 { 1.0 } else { 0.5 };
            while x < c[0] + w - r * 0.4 {
                for kk in 0..3 {
                    let rr = r * [1.0, 0.66, 0.33][kk];
                    let arc: Vec<Point> = crate::geom::linspace(0.0, std::f64::consts::PI, 14)
                        .into_iter()
                        .map(|t| v2(x + rr * t.cos(), y + rr * t.sin()))
                        .map(|p| clamp_x(p, c[0] - w, c[0] + w))
                        .collect();
                    a.path(
                        rot_pts(&arc, c, tilt),
                        false,
                        Some(style::W * 0.35),
                        None,
                        "#555555",
                        None,
                        2,
                    );
                }
                x += r * 2.0;
            }
        }
        a.path(
            rot_pts(
                &[v2(c[0] - w, base + r * 1.5), v2(c[0] + w, base + r * 1.5)],
                c,
                tilt,
            ),
            false,
            Some(0.01),
            None,
            "#00000000",
            None,
            2,
        );
        v2(c[0], c[1] + 0.08 * s * aspect)
    } else {
        c.to_vec()
    };
    if let Some(t) = txt {
        a.text(t, &txt_c, text_scale, "#000000");
    }
    let _ = pts;
}