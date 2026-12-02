use std::collections::HashMap;
use std::f64::consts::PI;

use crate::geom::{add, v2, Point};
use crate::model::Value;

use super::art::Art;
use super::ball_tile::{ball, tile};
use super::geom::{catmull, circ, rot_pts};
use super::util::{interleave_items, items_from_value, rows_for, Item};
use crate::scene::style;

pub fn bag(a: &mut Art, kw: &HashMap<String, Value>, _args: &[Value]) {
    let items: Vec<Item> = items_from_value(kw.get("white"), "white")
        .into_iter()
        .chain(items_from_value(kw.get("black"), "black"))
        .chain(items_from_value(kw.get("gray"), "gray"))
        .chain(items_from_value(kw.get("cards"), "card"))
        .collect();
    let n = items.len().max(1);
    let has_cards = items.iter().any(|(_, k)| k == "card");
    let rows: Vec<usize> = if let Some(rv) = kw.get("rows") {
        value_rows(rv)
    } else if has_cards {
        let per = if n <= 5 {
            n
        } else {
            match n {
                6 => 3,
                7 => 4,
                8 => 4,
                9 => 5,
                10 => 5,
                11 => 6,
                12 => 6,
                _ => 6,
            }
        };
        let full = n / per;
        let rem = n % per;
        let mut r = vec![per; full];
        if rem != 0 {
            r.push(rem);
        }
        r
    } else {
        rows_for(n, if n <= 12 { 4 } else { 5 })
    };
    let pitch = if has_cards { 1.05 } else { 1.22 };
    let cw = rows.iter().copied().max().unwrap_or(1) as f64 * pitch;
    let chh = rows.len() as f64 * if has_cards { 1.25 } else { 1.0 };
    let hw = (cw / 2.0 + 1.0).max(2.3);
    let hh = (chh + 1.3).max(2.7);
    let top = hh + 0.15;
    let nb = 0.55;
    let body = catmull(
        &[
            v2(-nb, top),
            v2(-nb - 0.35, top - 0.25),
            v2(-hw * 0.8, hh * 0.72),
            v2(-hw, hh * 0.38),
            v2(-hw * 0.93, hh * 0.08),
            v2(-hw * 0.6, -0.12),
            v2(0.0, -0.2),
            v2(hw * 0.6, -0.12),
            v2(hw * 0.93, hh * 0.08),
            v2(hw, hh * 0.38),
            v2(hw * 0.8, hh * 0.72),
            v2(nb + 0.35, top - 0.25),
            v2(nb, top),
        ],
        12,
    );
    a.path(
        body,
        false,
        Some(style::W),
        Some("#ffffff"),
        "#000000",
        None,
        0,
    );
    let ht = 0.75;
    let rw = nb * 2.3;
    for sgn in [-1.0_f64, 1.0] {
        a.path(
            catmull(
                &[
                    v2(sgn * nb, top),
                    v2(sgn * nb * 0.95, top + 0.2),
                    v2(sgn * rw * 0.85, top + ht * 0.8),
                    v2(sgn * rw, top + ht),
                ],
                8,
            ),
            false,
            Some(style::W),
            None,
            "#000000",
            None,
            0,
        );
    }
    let rim: Vec<Point> = crate::geom::linspace(0.0, 2.0 * PI, 110)
        .into_iter()
        .map(|t| v2(rw * t.cos(), top + ht + 0.2 * t.sin() + 0.045 * (11.0 * t).cos()))
        .collect();
    a.path(rim, true, Some(style::W), Some("#ffffff"), "#000000", None, 0);
    a.path(
        crate::geom::linspace(PI * 0.08, PI * 0.92, 30)
            .into_iter()
            .map(|t| v2(rw * 0.82 * t.cos(), top + ht + 0.13 * t.sin()))
            .collect(),
        false,
        Some(style::W * 0.55),
        None,
        "#555555",
        None,
        0,
    );
    for k in 0..8 {
        let u = -1.0 + 2.0 * (k as f64 + 0.5) / 8.0;
        a.path(
            vec![v2(nb * 0.9 * u, top + 0.12), v2(rw * 0.8 * u, top + ht - 0.12)],
            false,
            Some(style::W * 0.45),
            None,
            "#777777",
            None,
            0,
        );
    }
    let yb = top + 0.08;
    let step = if has_cards { 1.28 } else { 1.12 };
    let ys: Vec<f64> = rows
        .iter()
        .enumerate()
        .map(|(ri, _)| hh * 0.42 + step * ((rows.len() - 1) as f64 / 2.0 - ri as f64))
        .collect();
    let ytop = ys[0] + if has_cards { 0.6 } else { 0.5 };
    for k in 0..7 {
        let x = -nb + 2.0 * nb * (k as f64 + 0.5) / 7.0;
        let sq = vec![
            v2(x - 0.09, yb - 0.06),
            v2(x + 0.09, yb - 0.06),
            v2(x + 0.09, yb + 0.06),
            v2(x - 0.09, yb + 0.06),
        ];
        a.path(
            rot_pts(&sq, &v2(x, yb), 0.6),
            true,
            Some(style::W * 0.5),
            Some("#bdbdbd"),
            "#000000",
            None,
            1,
        );
    }
    for j in 0..2 {
        let ex = -(cw / 2.0 + 0.05).max(nb + 0.9) - 0.32 * j as f64;
        let ey = (ytop + 0.35 - 0.15 * j as f64).max(top - 1.5);
        let end = v2(ex, ey);
        let p0 = v2(-nb + 0.05, yb);
        let cord = catmull(
            &[
                p0.clone(),
                v2(p0[0] - 0.3, yb - 0.15),
                v2((p0[0] + end[0]) / 2.0 - 0.05, (yb + end[1]) / 2.0 + 0.05),
                end.clone(),
            ],
            10,
        );
        a.path(cord.clone(), false, Some(style::W * 3.2), None, "#5a5a5a", None, 3);
        a.path(cord, false, Some(style::W * 2.0), None, "#c8c8c8", None, 3);
        let end0 = end.clone();
        for t in crate::geom::linspace(-0.12, 0.12, 4) {
            a.path(
                vec![end0.clone(), v2(end0[0] + t - 0.08, end0[1] - 0.22)],
                false,
                Some(style::W * 0.6),
                None,
                "#444444",
                None,
                3,
            );
        }
    }
    let mut by: HashMap<String, Vec<Item>> = HashMap::new();
    for it in &items {
        by.entry(it.1.clone()).or_default().push(it.clone());
    }
    let order = interleave_items(by);
    let mut k = 0;
    for (ri, &cnt) in rows.iter().enumerate() {
        for ci in 0..cnt {
            if k >= order.len() {
                break;
            }
            let x = (ci as f64 - (cnt - 1) as f64 / 2.0) * pitch;
            let (txt, kind) = &order[k];
            k += 1;
            if kind == "card" {
                tile(
                    a,
                    &[x, ys[ri]],
                    0.82,
                    txt.as_deref(),
                    0.0,
                    false,
                    1.3,
                    true,
                    0.12,
                    None,
                    1.25,
                );
            } else {
                let jit = 0.08 * (2.3 * k as f64 + ri as f64).sin();
                ball(
                    a,
                    &[x + if ri % 2 == 1 { 0.3 } else { -0.1 }, ys[ri] + jit],
                    0.45,
                    kind,
                    txt.as_deref(),
                );
            }
        }
    }
}

fn value_rows(v: &Value) -> Vec<usize> {
    match v {
        Value::List(xs) => xs.iter().filter_map(|x| x.as_f64().map(|n| n as usize)).collect(),
        _ => vec![],
    }
}

pub fn balls(a: &mut Art, kw: &HashMap<String, Value>, _args: &[Value]) {
    let items: Vec<Item> = items_from_value(kw.get("white"), "white")
        .into_iter()
        .chain(items_from_value(kw.get("black"), "black"))
        .chain(items_from_value(kw.get("gray"), "gray"))
        .collect();
    let cluster = kw
        .get("cluster")
        .map(super::util::value_truthy)
        .unwrap_or(false);
    if cluster {
        let n = items.len();
        let mut rows = Vec::new();
        let mut sum = 0;
        while sum < n {
            let next = (rows.len() + 3).min(n - sum);
            rows.push(next);
            sum += next;
        }
        let mut k = 0;
        for (ri, &cnt) in rows.iter().enumerate() {
            for j in 0..cnt {
                if k >= items.len() {
                    break;
                }
                let (_, ref kind) = items[k];
                ball(
                    a,
                    &[j as f64 * 0.62 + 0.31 * ri as f64, -(ri as f64) * 0.5],
                    0.3,
                    kind,
                    items[k].0.as_deref(),
                );
                k += 1;
            }
        }
        return;
    }
    for (i, (txt, kind)) in items.iter().enumerate() {
        ball(a, &[i as f64 * 1.25, 0.0], 0.5, kind, txt.as_deref());
    }
}