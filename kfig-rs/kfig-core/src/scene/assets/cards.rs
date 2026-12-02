use std::collections::HashMap;

use crate::geom::v2;
use crate::model::Value;
use super::util::value_truthy;

use super::art::Art;
use super::ball_tile::tile;
use super::util::value_list;
use crate::scene::style;

pub fn cards(a: &mut Art, kw: &HashMap<String, Value>, args: &[Value]) {
    let items = if let Some(v) = args.first() {
        value_list(Some(v))
    } else {
        value_list(kw.get("items"))
    };
    let tilt = kw.get("tilt").map(value_truthy).unwrap_or(false);
    let captions = value_list(kw.get("captions"));
    let arrows = kw.get("arrows").map(value_truthy).unwrap_or(false);
    let double = kw.get("double").map(value_truthy).unwrap_or(false);
    let shape = kw
        .get("shape")
        .and_then(|v| match v {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .unwrap_or("portrait");
    let aspect = match shape {
        "tall" => 1.4,
        "square" => 1.0,
        "landscape" => 0.8,
        _ => 1.22,
    };
    let corner = kw
        .get("corner")
        .and_then(|v| match v {
            Value::Str(s) if s == "sharp" => Some(0.02),
            _ => None,
        })
        .unwrap_or(0.12);
    let shadow = kw.get("shadow").map(value_truthy);
    let shadow = shadow.unwrap_or(tilt);
    let pattern = kw.get("pattern").and_then(|v| match v {
        Value::Str(s) => Some(s.as_str()),
        _ => None,
    });
    for (i, t) in items.iter().enumerate() {
        let y = if tilt {
            if i % 2 == 0 {
                0.32
            } else {
                -0.32
            }
        } else {
            0.0
        };
        let c = [i as f64 * 1.3, y];
        let tt = if tilt {
            let sgn = if i % 2 == 0 { -0.28 } else { 0.3 };
            sgn * if (i / 2) % 2 == 0 { 1.0 } else { 0.7 }
        } else {
            0.0
        };
        tile(
            a,
            &c,
            0.9,
            Some(t),
            tt,
            double,
            aspect,
            shadow,
            corner,
            pattern,
            1.3,
        );
        if !captions.is_empty() {
            let cap = captions.get(i).map(|s| s.as_str()).unwrap_or("");
            let y0 = -0.55 * aspect - 0.1;
            if arrows {
                a.path(
                    vec![v2(c[0], y0 - 0.08), v2(c[0], y0 - 0.42)],
                    false,
                    Some(style::W * 0.8),
                    None,
                    "#000000",
                    None,
                    1,
                );
                a.path(
                    vec![v2(c[0] - 0.05, y0 - 0.2), v2(c[0], y0 - 0.06), v2(c[0] + 0.05, y0 - 0.2)],
                    true,
                    Some(style::W * 0.5),
                    Some("#000000"),
                    "#000000",
                    None,
                    1,
                );
            }
            for (li, line) in cap.split("\\n").enumerate() {
                let yy = (y0 - if arrows { 0.72 } else { 0.35 }) - 0.42 * li as f64;
                a.text(line, &v2(c[0], yy), 0.8, "#000000");
            }
        }
    }
}