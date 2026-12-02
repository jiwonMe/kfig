use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::{v3, Point};
use crate::geom::linspace;
use crate::model::{Evaluator, Value};

use super::curve3::add_curve3;
use super::scene::Scene;
use super::style;
use super::types::Prim;

pub fn misc_xsec(scene: &mut Scene, data: &HashMap<String, String>, mods: &[String]) -> Result<(), KFigError> {
    let fname = data.get("f").ok_or_else(|| KFigError::new(0, "crosssection: missing f"))?;
    let a: f64 = data.get("a").and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let b: f64 = data.get("b").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let shape = data.get("shape").map(String::as_str).unwrap_or("square");
    let lines = data.get("lines").map(|s| s != "false").unwrap_or(true);
    let at: Vec<f64> = data
        .get("at")
        .map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect())
        .unwrap_or_default();
    let xs: Vec<f64> = linspace(a, b, 56);
    let mut top = Vec::new();
    for x in &xs {
        let y = eval_fn_y(scene, fname, *x)?;
        top.push(v3(*x, y, 0.0));
    }
    add_curve3(scene, &top, mods, false, None, false, None)?;
    if lines {
        let ymax = xs
            .iter()
            .filter_map(|x| eval_fn_y(scene, fname, *x).ok())
            .fold(0.0_f64, f64::max);
        for x0 in [a, b] {
            let p0 = v3(x0, -0.45 * ymax, 0.0);
            let p1 = v3(x0, 2.0 * ymax, 0.0);
            add_curve3(scene, &[p0, p1], mods, false, None, false, Some(style::W))?;
        }
    }
    let fill = "#e6e6e6";
    for x0 in std::iter::once(a).chain(std::iter::once(b)).chain(at.iter().copied()) {
        let sec = section_poly(scene, fname, x0, shape, data)?;
        if sec.len() >= 3 {
            let p2: Vec<Point> = sec.iter().map(|p| scene.p2(p)).collect();
            let mut pr = Prim::path(p2);
            pr.closed = true;
            pr.fill = Some(fill.into());
            pr.stroke = fill.into();
            pr.width = 0.35;
            scene.prims.push(pr);
            add_curve3(scene, &sec, mods, true, None, false, Some(style::W))?;
        }
    }
    Ok(())
}

fn eval_fn_y(scene: &Scene, fname: &str, x: f64) -> Result<f64, KFigError> {
    let ev = Evaluator::new(scene.panel);
    let y = match scene.env.get(fname) {
        Some(Value::Graph(g)) => g.f.eval(x),
        Some(Value::UserFn(uf)) => ev.user_scalar(uf, x),
        _ => return Err(KFigError::new(0, format!("crosssection: unknown `{fname}`"))),
    };
    if y.is_finite() {
        Ok(y)
    } else {
        Err(KFigError::new(0, "crosssection: f(x) undefined"))
    }
}

fn section_poly(
    scene: &Scene,
    fname: &str,
    x: f64,
    shape: &str,
    data: &HashMap<String, String>,
) -> Result<Vec<Point>, KFigError> {
    let y = eval_fn_y(scene, fname, x)?;
    if y < 0.0 {
        return Ok(vec![]);
    }
    match shape {
        "square" => Ok(vec![v3(x, 0.0, 0.0), v3(x, y, 0.0), v3(x, y, y), v3(x, 0.0, y)]),
        "righttriangle" => Ok(vec![v3(x, 0.0, 0.0), v3(x, y, 0.0), v3(x, 0.0, y)]),
        "triangle" => Ok(vec![
            v3(x, 0.0, 0.0),
            v3(x, y, 0.0),
            v3(x, y / 2.0, y * 3.0_f64.sqrt() / 2.0),
        ]),
        "rectangle" => {
            let hh = data
                .get("height")
                .and_then(|s| s.parse().ok())
                .unwrap_or(y / 2.0);
            Ok(vec![v3(x, 0.0, 0.0), v3(x, y, 0.0), v3(x, y, hh), v3(x, 0.0, hh)])
        }
        "semicircle" => Ok(linspace(0.0, std::f64::consts::PI, 24)
            .into_iter()
            .map(|t| {
                v3(
                    x,
                    y / 2.0 + y / 2.0 * t.cos(),
                    y / 2.0 * t.sin(),
                )
            })
            .collect()),
        _ => Err(KFigError::new(0, format!("crosssection shape={shape}"))),
    }
}