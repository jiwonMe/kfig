use std::collections::HashMap;

use crate::ast::Stmt;
use crate::error::KFigError;
use crate::geom::{v2, Misc};
use crate::model::Value;
use crate::scene::scene::Scene;
use crate::scene::tex::is_plain;
use crate::scene::types::{Label, LabelData};
use super::art::{offset_art, Art};
use super::dispatch::draw_asset;
use super::params::unpack_misc;
pub fn layout_assets(scene: &mut Scene) -> Result<(), KFigError> {
    let items: Vec<(Stmt, Misc)> = scene.assets.drain(..).collect();
    let mut x = 0.0;
    for (st, d) in items {
        let Some(payload) = unpack_misc(&d) else {
            continue;
        };
        let mut a = Art::new();
        draw_asset(&mut a, &payload).map_err(|e| KFigError::with_hint(st.line, e.msg, e.hint.unwrap_or_default()))?;
        let (lo, hi) = a.bbox();
        let sh = v2(x - lo[0], -(lo[1] + hi[1]) / 2.0);
        let (prims, labels) = offset_art(&a, &sh);
        scene.prims.extend(prims);
        scene.labels.extend(labels);
        if let Some(cap) = payload.caption {
            let tex = if cap.starts_with('\\') || is_plain(&cap) {
                cap
            } else {
                format!(r"\mathrm{{{}}}", cap)
            };
            let mut data = LabelData::default();
            data.p = Some(v2(x + (hi[0] - lo[0]) / 2.0, lo[1] + sh[1] - 0.55));
            scene.labels.push(Label::new(tex, "fixed", data));
        }
        x += hi[0] - lo[0] + 1.0;
    }
    if scene.points.is_empty()
        && scene.axes.is_none()
        && scene
            .draw_vals
            .iter()
            .all(|(_, v)| matches!(v, Some(Value::Misc(_))))
    {
        scene.unit_scale = Some(40.0);
    }
    Ok(())
}

pub fn misc_bag(scene: &mut Scene, m: &Misc) -> Result<(), KFigError> {
    let mut a = Art::new();
    let kw: HashMap<String, Value> = m
        .data
        .iter()
        .map(|(k, s)| (k.clone(), super::params::decode_value(s)))
        .collect();
    super::bag::bag(&mut a, &kw, &[]);
    let (lo, hi) = a.bbox();
    let sh = v2(-lo[0], -(lo[1] + hi[1]) / 2.0);
    let (prims, labels) = offset_art(&a, &sh);
    scene.prims.extend(prims);
    scene.labels.extend(labels);
    Ok(())
}