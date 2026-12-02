use std::collections::HashMap;
use crate::geom::v2;
use crate::model::Value;

use super::art::Art;
use super::geom::rrect;
use super::util::value_list;
use crate::scene::style;

pub fn flipcard(a: &mut Art, kw: &HashMap<String, Value>, args: &[Value]) {
    let front = args
        .first()
        .and_then(|v| match v {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let back = args
        .get(1)
        .and_then(|v| match v {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let captions = value_list(kw.get("captions"));
    let caps = if captions.is_empty() {
        vec!["앞면".into(), "뒷면".into()]
    } else {
        captions
    };
    for (i, t) in [front.as_str(), back.as_str()].iter().enumerate() {
        let x = i as f64 * 3.0;
        a.path(
            rrect(x - 0.9, -1.2, x + 0.9, 1.2, 0.12, 6),
            true,
            Some(style::W),
            Some("#9a9a9a"),
            "#000000",
            None,
            1,
        );
        a.path(
            rrect(x - 0.72, -1.0, x + 0.72, 1.0, 0.05, 6),
            true,
            Some(style::W * 0.6),
            Some("#ffffff"),
            "#000000",
            None,
            1,
        );
        a.text(t, &v2(x, 0.0), 1.6, "#000000");
        if let Some(cap) = caps.get(i) {
            a.text(cap, &v2(x, -1.65), 1.2, "#000000");
        }
    }
    let arc: Vec<_> = crate::geom::linspace(-2.6, 2.6, 30)
        .into_iter()
        .map(|t| v2(1.5 + 0.38 * t.cos(), 0.1 + 0.3 * t.sin()))
        .collect();
    a.path(arc.clone(), false, Some(style::W * 2.2), None, "#000000", None, 1);
    if let Some(e) = arc.first() {
        a.path(
            vec![v2(e[0] - 0.05, e[1] + 0.22), e.clone(), v2(e[0] + 0.22, e[1] + 0.02)],
            false,
            Some(style::W * 2.2),
            None,
            "#000000",
            None,
            1,
        );
    }
}