use crate::error::KFigError;
use crate::geom::{
    linspace, GeoArc, LineKind, Point, Region,
};
use crate::geom::{add, norm, scale, sub, Circle, Line, Polygon};
use crate::Stmt;

use super::curve3::add_curve3;
use super::draw::style_from_mods;
use super::scene::Scene;
use super::style;
use super::types::{MathItem, Prim};

pub fn draw_line(
    scene: &mut Scene,
    l: &Line,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let (mut a, mut b) = if matches!(l.kind, LineKind::Segment | LineKind::Vector) {
        (l.p.clone(), l.q.clone())
    } else {
        super::draw::line_extent(scene, l)
    };
    if scene.axes.is_some() && matches!(l.kind, LineKind::Line | LineKind::Ray) && !is3 {
        let seg = super::draw::clip_to_view(scene, &[a.clone(), b.clone()]);
        if seg.len() >= 2 {
            a = seg[0].clone();
            b = seg[1].clone();
        }
    }
    if is3 {
        add_curve3(scene, &[a, b], mods, false, None, false, None)?;
    } else {
        let mut pr = Prim::path(vec![a, b]);
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    if matches!(l.kind, LineKind::Vector) || mods.iter().any(|m| m == "arrow") {
        scene.math_items.push(MathItem::Arrow {
            a: scene.p2(&l.p),
            b: scene.p2(&l.q),
            w,
        });
    }
    Ok(())
}

pub fn draw_circle(
    scene: &mut Scene,
    c: &Circle,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    fill: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let pts: Vec<Point> = linspace(0.0, std::f64::consts::TAU, 241)
        .into_iter()
        .filter_map(|t| c.at(t).ok())
        .collect();
    if let Some(ref f) = fill {
        let mut pr = Prim::path(pts.iter().map(|p| scene.p2(p)).collect());
        pr.closed = true;
        pr.width = 0.0;
        pr.fill = Some(f.clone());
        pr.layer = 0;
        scene.prims.push(pr);
    }
    if is3 {
        add_curve3(scene, &pts, mods, false, None, false, None)?;
    } else {
        let mut pr = Prim::path(pts);
        pr.closed = true;
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    Ok(())
}

pub fn draw_arc(
    scene: &mut Scene,
    a: &GeoArc,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let pts = a.sample(120).unwrap_or_default();
    if is3 {
        add_curve3(scene, &pts, mods, false, None, false, None)?;
    } else {
        let mut pr = Prim::path(pts);
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    Ok(())
}

pub fn draw_polygon(
    scene: &mut Scene,
    p: &Polygon,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    fill: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    if let Some(ref f) = fill {
        let mut pr = Prim::path(p.pts.iter().map(|q| scene.p2(q)).collect());
        pr.closed = true;
        pr.width = 0.0;
        pr.fill = Some(f.clone());
        pr.layer = 0;
        scene.prims.push(pr);
    }
    if is3 {
        add_curve3(scene, &p.pts, mods, true, None, false, None)?;
    } else {
        let mut pr = Prim::path(p.pts.iter().map(|q| scene.p2(q)).collect());
        pr.closed = true;
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    Ok(())
}

pub fn draw_region(
    scene: &mut Scene,
    r: &Region,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    fill: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let pts: Vec<Point> = r.pieces.iter().flatten().cloned().collect();
    let f = fill.unwrap_or_else(|| style::FILL.to_string());
    let mut pr = Prim::path(pts.iter().map(|p| scene.p2(p)).collect());
    pr.closed = true;
    pr.width = 0.0;
    pr.fill = Some(f);
    pr.layer = 0;
    scene.prims.push(pr);
    if is3 {
        add_curve3(scene, &pts, mods, true, None, false, None)?;
    } else {
        let mut pr = Prim::path(pts);
        pr.closed = true;
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    Ok(())
}