use std::collections::HashMap;
use std::f64::consts::TAU;

use crate::geom::{add, v2, Point};
use crate::model::Value;
use super::util::value_truthy;

use super::art::Art;
use super::geom::circ;
use super::util::value_list;
use crate::scene::style;

pub fn coins(a: &mut Art, kw: &HashMap<String, Value>, args: &[Value]) {
    let faces = if !args.is_empty() {
        value_list(Some(&args[0]))
    } else {
        value_list(kw.get("faces"))
    };
    let captions = value_list(kw.get("captions"));
    let arrows = kw.get("arrows").map(value_truthy).unwrap_or(false);
    let year = kw
        .get("year")
        .and_then(|v| v.as_f64().map(|n| n as i32))
        .unwrap_or(2025);
    let mut gap: f64 = 1.6;
    if !captions.is_empty() {
        let m = captions.iter().map(|c| c.len()).max().unwrap_or(0) as f64;
        gap = gap.max(m * 0.32 + 0.35);
    }
    for (i, f) in faces.iter().enumerate() {
        let c = v2(i as f64 * gap, 0.0);
        a.path(circ(&c, 0.62, 72), true, Some(style::W), Some("#f2f2f2"), "#000000", None, 1);
        a.path(
            circ(&c, 0.55, 72),
            true,
            Some(style::W * 0.5),
            None,
            "#555555",
            None,
            1,
        );
        let heads = matches!(f.as_str(), "앞면" | "H" | "heads" | "front");
        if heads {
            crane(a, &add(&c, &v2(0.0, 0.1)), 0.48);
            a.text("오백원", &add(&c, &v2(0.0, -0.33)), 0.42, "#000000");
        } else {
            for t in crate::geom::linspace(0.0, TAU, 40) {
                let p = add(&c, &v2(0.5 * t.cos(), 0.5 * t.sin()));
                a.path(
                    circ(&p, 0.012, 6),
                    true,
                    Some(0.0),
                    Some("#444444"),
                    "#000000",
                    None,
                    3,
                );
            }
            a.text(&year.to_string(), &add(&c, &v2(0.0, 0.3)), 0.38, "#000000");
            a.text(r"\mathbf{500}", &add(&c, &v2(0.0, 0.02)), 1.05, "#000000");
            a.text("한국은행", &add(&c, &v2(0.0, -0.3)), 0.36, "#000000");
        }
        a.text(f, &v2(c[0], -0.98), 0.8, "#000000");
        if !captions.is_empty() {
            a.path(
                vec![v2(c[0], -1.25), v2(c[0], -1.7)],
                false,
                Some(style::W * 0.9),
                None,
                "#000000",
                None,
                1,
            );
            a.path(
                vec![v2(c[0] - 0.1, -1.4), v2(c[0], -1.25), v2(c[0] + 0.1, -1.4)],
                false,
                Some(style::W * 0.9),
                None,
                "#000000",
                None,
                1,
            );
            let cap = captions.get(i).map(|s| s.as_str()).unwrap_or("");
            for (li, line) in cap.split("\\n").enumerate() {
                a.text(line, &v2(c[0], -2.0 - 0.42 * li as f64), 0.72, "#000000");
            }
        }
        let _ = arrows;
    }
}

fn crane(a: &mut Art, c: &Point, r: f64) {
    let p = |u: f64, v: f64| v2(c[0] + u * r, c[1] + v * r);
    let wing = vec![
        p(-0.55, 0.05),
        p(-0.3, 0.55),
        p(-0.1, 0.7),
        p(-0.05, 0.35),
        p(0.1, 0.12),
        p(-0.15, 0.0),
    ];
    a.path(wing, true, Some(style::W * 0.6), Some("#bdbdbd"), "#333333", None, 3);
    a.path(vec![p(-0.3, 0.45), p(-0.12, 0.12)], false, Some(style::W * 0.4), None, "#333333", None, 3);
    a.path(vec![p(-0.2, 0.52), p(-0.06, 0.15)], false, Some(style::W * 0.4), None, "#333333", None, 3);
    let body = vec![
        p(-0.5, -0.22),
        p(-0.15, -0.05),
        p(0.25, 0.05),
        p(0.45, 0.12),
        p(0.62, 0.2),
        p(0.45, 0.06),
        p(0.2, -0.12),
        p(-0.2, -0.25),
    ];
    a.path(body, true, Some(style::W * 0.6), Some("#ffffff"), "#333333", None, 3);
    a.path(vec![p(-0.5, -0.22), p(-0.7, -0.35)], false, Some(style::W * 0.5), None, "#333333", None, 3);
    a.path(vec![p(-0.45, -0.25), p(-0.62, -0.42)], false, Some(style::W * 0.5), None, "#333333", None, 3);
}