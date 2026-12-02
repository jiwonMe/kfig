use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::Expr;
use crate::error::KFigError;
use crate::geom::{norm, sub, v2, Point};
use crate::model::Panel;
use crate::scene::Scene;
use crate::scene::TARGET;

use super::build_px::build_px;
use super::layout::layout;
use super::svg::PanelPx;

struct SpanSnap {
    args: HashMap<String, Expr>,
    points: HashMap<String, Point>,
    span: f64,
    unit: bool,
}

pub fn layout_panels(panels: &[Rc<RefCell<Panel>>]) -> Result<Vec<PanelPx>, KFigError> {
    let mut meta: Vec<SpanSnap> = Vec::new();
    for p in panels {
        let panel = p.borrow();
        let scene = Scene::build(&panel, panel.env.clone())?;
        meta.push(SpanSnap {
            args: panel.args.clone(),
            points: scene.points.clone(),
            span: geom_span(&scene),
            unit: scene.unit_scale.is_some(),
        });
    }
    let ppus = shared_ppu(&meta);
    let mut out = Vec::new();
    let mut xoff = 0.0;
    let mut ybase = 0.0;
    let mut prev: Option<[f64; 4]> = None;
    for (panel, ppu) in panels.iter().zip(ppus.iter()) {
        let panel = panel.borrow();
        let mut scene = Scene::build(&panel, panel.env.clone())?;
        if let Some(v) = ppu {
            scene.ppu = Some(*v);
        }
        let mut px = build_px(&scene);
        layout(
            &px.prims,
            &px.points,
            &mut px.labels,
            &px.dots,
            &px.hollows,
        );
        let (w0, w1, h0, h1) = bounds_px(&px);
        let off = if next_is_down(&panel.args) {
            let pr = prev.expect("next=down needs a previous panel");
            v2(pr[2] - w0, pr[3] - h1 - 46.0)
        } else {
            v2(xoff - w0, ybase - (h0 + h1) / 2.0)
        };
        if !next_is_down(&panel.args) {
            xoff = off[0] + w1 + 40.0;
        }
        prev = Some([off[0] + w1, 0.0, off[0] + w0, off[1] + h0]);
        out.push(PanelPx {
            prims: px.prims,
            labels: px.labels,
            dots: px.dots,
            hollows: px.hollows,
            offset: off,
        });
    }
    Ok(out)
}

fn bounds_px(px: &super::build_px::PxScene) -> (f64, f64, f64, f64) {
    let mut minx = f64::INFINITY;
    let mut maxx = f64::NEG_INFINITY;
    let mut miny = f64::INFINITY;
    let mut maxy = f64::NEG_INFINITY;
    for pr in &px.prims {
        for q in &pr.pts {
            minx = minx.min(q[0]);
            maxx = maxx.max(q[0]);
            miny = miny.min(q[1]);
            maxy = maxy.max(q[1]);
        }
    }
    for l in &px.labels {
        if let Some(ref c) = l.center {
            minx = minx.min(c[0] - l.w / 2.0);
            maxx = maxx.max(c[0] + l.w / 2.0);
            miny = miny.min(c[1] - l.h / 2.0);
            maxy = maxy.max(c[1] + l.h / 2.0);
        }
    }
    if !minx.is_finite() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    (minx, maxx, miny, maxy)
}

fn next_is_down(args: &HashMap<String, Expr>) -> bool {
    matches!(args.get("next"), Some(Expr::Name(n)) if n.id == "down")
}

fn pair_ratios(a: &HashMap<String, Point>, b: &HashMap<String, Point>) -> Vec<f64> {
    let common: Vec<_> = a.keys().filter(|k| b.contains_key(*k)).cloned().collect();
    let mut out = Vec::new();
    for i in 0..common.len() {
        for j in (i + 1)..common.len() {
            let d0 = norm(&sub(&a[&common[i]], &a[&common[j]]));
            let d1 = norm(&sub(&b[&common[i]], &b[&common[j]]));
            if d0 > 1e-9 && d1 > 1e-9 {
                out.push(d0 / d1);
            }
        }
    }
    out
}

fn median(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 1.0;
    }
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn geom_span(scene: &Scene<'_>) -> f64 {
    let mut pts: Vec<Point> = scene
        .prims
        .iter()
        .flat_map(|p| p.pts.clone())
        .collect();
    pts.extend(scene.points.values().cloned());
    if pts.is_empty() {
        return 1.0;
    }
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for p in &pts {
        lo[0] = lo[0].min(p[0]);
        hi[0] = hi[0].max(p[0]);
        lo[1] = lo[1].min(p[1]);
        hi[1] = hi[1].max(p[1]);
    }
    let ratio = scene.axes.as_ref().map(|a| a.ratio).unwrap_or(1.0);
    (hi[0] - lo[0]).max((hi[1] - lo[1]) * ratio).max(1e-9)
}

fn shared_ppu(meta: &[SpanSnap]) -> Vec<Option<f64>> {
    if meta.len() <= 1 || meta.iter().any(|m| m.unit) {
        return vec![None; meta.len()];
    }
    let mut fac = vec![1.0];
    for m in meta.iter().skip(1) {
        fac.push(median(&pair_ratios(&meta[0].points, &m.points)));
    }
    let mut spans = Vec::new();
    for (m, f) in meta.iter().zip(&fac) {
        spans.push(m.span * f);
    }
    let ppu = TARGET / spans.iter().cloned().fold(0.0, f64::max);
    fac.into_iter().map(|f| Some(ppu * f)).collect()
}