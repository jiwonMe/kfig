use crate::geom::{add, linspace, norm, scale, Point};

use super::occluder::Occ;
use super::scene::Scene;
use super::style;
use super::types::Prim;
pub fn add_curve3(
    scene: &mut Scene<'_>,
    pts3: &[Point],
    mods: &[String],
    closed: bool,
    owner: Option<usize>,
    full: bool,
    width: Option<f64>,
) -> Result<(), crate::error::KFigError> {
    let (mut w, dash) = super::draw::style_from_mods(mods, None);
    if let Some(ww) = width {
        w = ww;
    }
    let mut pts3: Vec<Point> = pts3.to_vec();
    if closed && !pts3.is_empty() {
        pts3.push(pts3[0].clone());
    }
    let mut dense = Vec::new();
    for i in 0..pts3.len().saturating_sub(1) {
        let a = &pts3[i];
        let b = &pts3[i + 1];
        let n = if pts3.len() < 40 {
            ((norm(&sub(b, a)) / (scene.ref3 * 0.03)) as usize + 1).max(2)
        } else {
            2
        };
        for (j, t) in linspace(0.0, 1.0, n).into_iter().enumerate() {
            if j == n - 1 && i != pts3.len() - 2 {
                continue;
            }
            dense.push(add(a, &scale(&sub(b, a), t)));
        }
    }
    let occ: Vec<&(Occ, Option<usize>)> = scene
        .occ
        .iter()
        .filter(|(_, own)| match (own, owner) {
            (None, _) => true,
            (Some(o), Some(oid)) => *o == oid,
            (Some(_), None) => false,
        })
        .collect();
    let force_dash = mods
        .iter()
        .any(|m| m == "dashed" || m == "solid" || m == "dotted" || m == "bold");
    if occ.is_empty() || force_dash {
        scene.prims.push(Prim::path(dense.iter().map(|p| scene.p2(p)).collect()).with_style(w, dash.clone(), None));
        return Ok(());
    }
    let eps = 1e-3 * scene.ref3;
    let mut flags: Vec<bool> = dense
        .iter()
        .map(|p| occ.iter().any(|(o, _)| o.hidden(p, eps, full)))
        .collect();
    for i in 1..flags.len().saturating_sub(1) {
        if flags[i - 1] == flags[i + 1] && flags[i] != flags[i - 1] {
            flags[i] = flags[i - 1];
        }
    }
    let mut run = vec![dense[0].clone()];
    let mut cur = flags[0];
    for (p, &f) in dense.iter().skip(1).zip(flags.iter().skip(1)) {
        if f != cur {
            let mid = scale(&add(run.last().unwrap(), p), 0.5);
            run.push(mid.clone());
            push_run(scene, &run, cur, w, dash.as_deref());
            run = vec![mid, p.clone()];
            cur = f;
        } else {
            run.push(p.clone());
        }
    }
    push_run(scene, &run, cur, w, dash.as_deref());
    Ok(())
}

fn sub(b: &Point, a: &Point) -> Point {
    crate::geom::sub(b, a)
}

fn push_run(scene: &mut Scene, run: &[Point], hidden: bool, w: f64, dash: Option<&str>) {
    let ww = if hidden {
        w.min(style::W * 0.9)
    } else {
        w
    };
    let dd = if hidden {
        Some(style::DASH.to_string())
    } else {
        dash.map(|s| s.to_string())
    };
    scene.prims.push(
        Prim::path(run.iter().map(|p| scene.p2(p)).collect()).with_style(ww, dd, None),
    );
}