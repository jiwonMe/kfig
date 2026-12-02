use crate::geom::{v2, v3, Point};

use super::curve3::add_curve3;
use super::draw::AxesState;
use super::scene::Scene;
use super::style;
use super::types::{Label, LabelData, LabelDir, MathItem, Prim};
use crate::geom::Misc;

pub fn misc_axes(scene: &mut Scene, _mods: &[String]) -> Result<(), crate::error::KFigError> {
    let ax = scene.axes.clone();
    let Some(ax) = ax else {
        return Ok(());
    };
    if scene.panel.dim == 3 {
        draw_axes_3d(scene, &ax)?;
        return Ok(());
    }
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
    lx.dir = Some(LabelDir::Named("x".into()));
    scene.labels.push(Label::new("x".into(), "axis", lx));
    let mut ly = LabelData::default();
    ly.p = Some(v2(0.0, y1));
    ly.dir = Some(LabelDir::Named("y".into()));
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

fn draw_axes_3d(scene: &mut Scene, ax: &AxesState) -> Result<(), crate::error::KFigError> {
    let keys: [(&str, usize); 3] = [("x", 0), ("y", 1), ("z", 2)];
    let ranges = [
        ax.x_range,
        ax.y_range,
        ax.z_range,
    ];
    for (key, i) in keys {
        let Some((lo, hi)) = ranges[i] else { continue };
        let mut a = v3(0.0, 0.0, 0.0);
        let mut b = v3(0.0, 0.0, 0.0);
        a[i] = lo;
        b[i] = hi;
        let tip = scene.p2(&b);
        add_curve3(scene, &[a.clone(), b.clone()], &[], false, None, true, Some(style::AXIS))?;
        scene.math_items.push(MathItem::Arrow {
            a: scene.p2(&a),
            b: tip.clone(),
            w: style::AXIS,
        });
        let mut ld = LabelData::default();
        ld.p = Some(tip);
        ld.dir = Some(LabelDir::Named(key.into()));
        scene.labels.push(Label::new(key.into(), "axis", ld));
    }
    if !scene.points.contains_key("O") {
        let mut lo = LabelData::default();
        lo.p = Some(scene.p2(&v3(0.0, 0.0, 0.0)));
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