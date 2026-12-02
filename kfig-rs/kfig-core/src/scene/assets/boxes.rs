use std::collections::HashMap;

use crate::geom::v2;
use crate::model::Value;

use super::art::{merge_scaled, Art};
use super::ball_tile::ball;
use super::util::{items_from_value, value_list};
use crate::scene::style;

pub fn boxes(a: &mut Art, kw: &HashMap<String, Value>, args: &[Value]) {
    let labels = if !args.is_empty() {
        value_list(Some(&args[0]))
    } else {
        value_list(kw.get("labels"))
    };
    let size = kw.get("size").and_then(|v| v.as_f64()).unwrap_or(2.0);
    let depth = kw.get("depth").and_then(|v| v.as_f64()).unwrap_or(2.0);
    let mut sub = Art::new();
    draw_boxes_inner(
        &mut sub,
        &labels,
        kw.get("balls").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32,
        per_counts(kw.get("white"), labels.len()),
        per_counts(kw.get("black"), labels.len()),
        per_counts(kw.get("gray"), labels.len()),
        kw.get("pile").and_then(|v| v.as_f64().map(|n| n as i32)),
        depth,
    );
    merge_scaled(a, &mut sub, size, true);
}

fn per_counts(v: Option<&Value>, n: usize) -> Vec<i32> {
    let Some(v) = v else {
        return vec![0; n];
    };
    match v {
        Value::Num(x) => {
            let mut out = vec![*x as i32];
            out.resize(n, 0);
            out
        }
        Value::List(xs) => {
            let mut out: Vec<i32> = xs.iter().filter_map(|x| x.as_f64().map(|n| n as i32)).collect();
            out.resize(n, 0);
            out
        }
        _ => vec![0; n],
    }
}

fn draw_boxes_inner(
    a: &mut Art,
    labels: &[String],
    balls_: i32,
    white: Vec<i32>,
    black: Vec<i32>,
    gray: Vec<i32>,
    pile: Option<i32>,
    depth: f64,
) {
    let mut x0 = 0.0;
    if pile.is_some() || (balls_ > 0 && white.iter().chain(&black).chain(&gray).all(|&x| x == 0)) {
        let n = pile.unwrap_or(balls_);
        let mut rows = Vec::new();
        let mut k = n;
        while k > 0 {
            rows.push(4.min(k));
            k -= rows.last().copied().unwrap_or(0);
        }
        for (ri, &cnt) in rows.iter().enumerate() {
            for j in 0..cnt {
                ball(
                    a,
                    &[j as f64 * 0.5 + 0.2 * ri as f64, 0.22 + ri as f64 * 0.4],
                    0.18,
                    "gray",
                    None,
                );
            }
        }
        x0 = rows.iter().enumerate().map(|(ri, c)| *c as f64 * 0.5 + 0.2 * ri as f64).fold(0.0_f64, f64::max) + 0.2;
    }
    let w = 0.95;
    let h = 1.0;
    let dx = 0.4 * depth;
    let dy = 0.65 * depth;
    for (i, lab) in labels.iter().enumerate() {
        let x = x0 + i as f64 * (w + dx + 0.3);
        let front = vec![v2(x, 0.0), v2(x + w, 0.0), v2(x + w, h), v2(x, h)];
        let side = vec![
            v2(x + w, 0.0),
            v2(x + w + dx, dy),
            v2(x + w + dx, h + dy),
            v2(x + w, h),
        ];
        a.path(side.clone(), true, Some(style::W), Some("#ffffff"), "#000000", None, 1);
        let rim = vec![v2(x, h), v2(x + w, h), v2(x + w + dx, h + dy), v2(x + dx, h + dy)];
        a.path(rim.clone(), true, Some(style::W), Some("#ffffff"), "#000000", None, 1);
        a.path(
            vec![v2(x + dx, h + dy), v2(x + dx, dy)],
            false,
            Some(style::W * 0.8),
            None,
            "#000000",
            None,
            1,
        );
        let xr = x + w + dx * (dy - h).max(0.0) / dy;
        if xr > x + dx + 1e-6 {
            a.path(
                vec![v2(x + dx, dy), v2(xr, dy)],
                false,
                Some(style::W * 0.8),
                None,
                "#000000",
                None,
                1,
            );
        }
        let mut kinds: Vec<&str> = Vec::new();
        for _ in 0..black.get(i).copied().unwrap_or(0) {
            kinds.push("black");
        }
        for _ in 0..gray.get(i).copied().unwrap_or(0) {
            kinds.push("gray");
        }
        for _ in 0..white.get(i).copied().unwrap_or(0) {
            kinds.push("white");
        }
        if !kinds.is_empty() {
            let cols = if kinds.len() > 4 { 3 } else { 2 };
            let rows = (kinds.len() + cols - 1) / cols;
            let rb = 0.19_f64
                .min(0.5 * w / cols as f64 * 0.98)
                .min(0.5 * dy / rows.max(1) as f64 * 1.15);
            let tm = 0.45_f64.min(rb * 1.05 / dy);
            for (k, kind) in kinds.iter().enumerate() {
                let ri = k / cols;
                let ci = k % cols;
                let t = if rows > 1 {
                    (1.0 - tm) - (1.0 - 2.0 * tm) * (ri as f64 / (rows - 1).max(1) as f64)
                } else {
                    0.5
                };
                let sx = (ci as f64 + 0.5) / cols as f64;
                let c = v2(x + w * sx + dx * t, h + dy * t - rb * 0.55);
                ball(a, &c, rb, kind, None);
            }
            a.path(side, true, Some(style::W), Some("#ffffff"), "#000000", None, 3);
        }
        a.path(front, true, Some(style::W), Some("#ffffff"), "#000000", None, 3);
        if !lab.is_empty() {
            a.text(lab, &v2(x + w / 2.0, h / 2.0), 0.95, "#000000");
        }
    }
}