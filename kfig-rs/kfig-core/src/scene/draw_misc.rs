use crate::geom::{v2, Point};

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
    super::assets::misc_roundtable(scene, m)
}