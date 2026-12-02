use std::f64::consts::TAU;

use crate::geom::{add, linspace, scale, v2, Point};

use super::draw::AxesState;
use super::scene::Scene;
use super::style;
use super::tex;
use super::types::{Label, LabelData, MathItem, Prim};
use crate::geom::Misc;

pub fn misc_axes(scene: &mut Scene, _mods: &[String]) -> Result<(), crate::error::KFigError> {
    if scene.panel.dim == 3 {
        return Ok(());
    }
    let Some(ax) = scene.axes.as_ref() else {
        return Ok(());
    };
    let (x0, x1, y0, y1) = ax.ranges_2d(scene.view_box());
    scene.prims.push(
        Prim::path(vec![v2(x0, 0.0), v2(x1, 0.0)]).with_style(style::AXIS, None, None),
    );
    scene.prims.push(
        Prim::path(vec![v2(0.0, y0), v2(0.0, y1)]).with_style(style::AXIS, None, None),
    );
    scene.math_items.push(MathItem::Arrow {
        a: v2(x0, 0.0),
        b: v2(x1, 0.0),
        w: style::AXIS,
    });
    scene.math_items.push(MathItem::Arrow {
        a: v2(0.0, y0),
        b: v2(0.0, y1),
        w: style::AXIS,
    });
    let mut lx = LabelData::default();
    lx.p = Some(v2(x1, 0.0));
    lx.dir = Some(super::types::LabelDir::Named("x".into()));
    scene.labels.push(Label::new("x".into(), "axis", lx));
    let mut ly = LabelData::default();
    ly.p = Some(v2(0.0, y1));
    ly.dir = Some(super::types::LabelDir::Named("y".into()));
    scene.labels.push(Label::new("y".into(), "axis", ly));
    if !scene.points.contains_key("O") {
        let mut lo = LabelData::default();
        lo.p = Some(v2(0.0, 0.0));
        scene
            .labels
            .push(Label::new(r"\mathrm{O}".into(), "origin", lo));
    }
    Ok(())
}

pub fn misc_grid(scene: &mut Scene, m: &Misc) -> Result<(), crate::error::KFigError> {
    let step = m.data.get("step").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let nx: usize = m.data.get("nx").and_then(|s| s.parse().ok()).unwrap_or(10);
    let ny: usize = m.data.get("ny").and_then(|s| s.parse().ok()).unwrap_or(10);
    for i in 0..=nx {
        let x = i as f64 * step;
        scene
            .prims
            .push(Prim::path(vec![v2(x, 0.0), v2(x, ny as f64 * step)]));
    }
    for j in 0..=ny {
        let y = j as f64 * step;
        scene
            .prims
            .push(Prim::path(vec![v2(0.0, y), v2(nx as f64 * step, y)]));
    }
    Ok(())
}

pub fn misc_roundtable(scene: &mut Scene, m: &Misc) -> Result<(), crate::error::KFigError> {
    let n: usize = m.data.get("n").and_then(|s| s.parse().ok()).unwrap_or(6);
    let r: f64 = m.data.get("r").and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let pts: Vec<Point> = linspace(0.0, TAU, 241)
        .into_iter()
        .map(|t| v2(r * t.cos(), r * t.sin()))
        .collect();
    let mut pr = Prim::path(pts);
    pr.closed = true;
    scene.prims.push(pr);
    let off = if n % 2 == 1 {
        std::f64::consts::FRAC_PI_2
    } else {
        std::f64::consts::FRAC_PI_2 - std::f64::consts::PI / n as f64
    };
    for k in 0..n {
        let t = off + TAU * k as f64 / n as f64;
        let c = scale(&v2(t.cos(), t.sin()), 1.42 * r);
        let rr = 0.26 * r;
        let seat: Vec<Point> = linspace(0.0, TAU, 97)
            .into_iter()
            .map(|s| add(&c, &scale(&v2(s.cos(), s.sin()), rr)))
            .collect();
        let mut pr = Prim::path(seat);
        pr.closed = true;
        pr.fill = Some("#d4d4d4".into());
        scene.prims.push(pr);
    }
    Ok(())
}