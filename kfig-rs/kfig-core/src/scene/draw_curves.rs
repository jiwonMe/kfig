use crate::error::KFigError;
use crate::geom::{
    linspace, polyline_curve, GeoObject, Graph, Implicit, Misc, PCurve, Point,
};
use crate::geom::{dot, norm, Sphere, Solid};
use crate::model::Evaluator;
use crate::Stmt;

use super::curve3::add_curve3;
use super::draw::style_from_mods;
use super::occluder::HullOcc;
use super::occluder_hull::Hull3d;
use super::scene::Scene;
use super::types::Prim;

pub fn draw_graph(
    scene: &mut Scene,
    g: &Graph,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let view = scene.view_box();
    for pl in polyline_curve(&GeoObject::Graph(g.clone()), view, 500).unwrap_or_default() {
        push_polyline(scene, &pl, mods, w, dash.clone(), is3)?;
    }
    Ok(())
}

pub fn draw_implicit(
    scene: &mut Scene,
    im: &Implicit,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let view = scene.view_box();
    for pl in polyline_curve(&GeoObject::Implicit(im.clone()), view, 500).unwrap_or_default() {
        push_polyline(scene, &pl, mods, w, dash.clone(), is3)?;
    }
    Ok(())
}

pub fn draw_pcurve(
    scene: &mut Scene,
    pc: &PCurve,
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    let view = scene.view_box();
    for pl in polyline_curve(&GeoObject::PCurve(pc.clone()), view, 500).unwrap_or_default() {
        push_polyline(scene, &pl, mods, w, dash.clone(), is3)?;
    }
    Ok(())
}

fn push_polyline(
    scene: &mut Scene,
    pl: &[Point],
    mods: &[String],
    w: f64,
    dash: Option<String>,
    is3: bool,
) -> Result<(), KFigError> {
    if is3 {
        let pts3: Vec<Point> = pl
            .iter()
            .map(|p| if p.len() == 2 { vec![p[0], p[1], 0.0] } else { p.clone() })
            .collect();
        add_curve3(scene, &pts3, mods, false, None, false, None)?;
    } else if !pl.is_empty() {
        let mut pr = Prim::path(pl.to_vec());
        pr.width = w;
        pr.dash = dash;
        scene.prims.push(pr);
    }
    Ok(())
}

pub fn draw_sphere(scene: &mut Scene, s: &Sphere, mods: &[String]) -> Result<(), KFigError> {
    let (w, dash) = style_from_mods(mods, None);
    let c2 = scene.p2(&s.c);
    let rr = s.r * norm(&[scene.proj.m[0][0], scene.proj.m[0][1], scene.proj.m[0][2]]);
    let pts: Vec<Point> = linspace(0.0, std::f64::consts::TAU, 181)
        .into_iter()
        .map(|t| vec![c2[0] + rr * t.cos(), c2[1] + rr * t.sin()])
        .collect();
    let mut pr = Prim::path(pts);
    pr.closed = true;
    pr.width = w;
    pr.dash = dash;
    scene.prims.push(pr);
    Ok(())
}

pub fn draw_solid(scene: &mut Scene, sol: &Solid, mods: &[String], is3: bool) -> Result<(), KFigError> {
    if !is3 || sol.kind != "hull" {
        return Ok(());
    }
    if let Some(h3) = Hull3d::build(&sol.verts) {
        let w = scene.proj.w_dir();
        let fill = "#e0e0e0";
        for (a, b, d, n) in h3.hull_tris() {
            if dot(&n, &w) > -0.08 {
                let pts: Vec<Point> = [a, b, d].into_iter().map(|p| scene.p2(&p)).collect();
                let mut pr = Prim::path(pts);
                pr.closed = true;
                pr.fill = Some(fill.into());
                pr.stroke = "#c8c8c8".into();
                pr.width = 0.35;
                scene.prims.push(pr);
            }
        }
    }
    let hull = HullOcc::new(&sol.verts, scene.proj.clone());
    for (a, b) in hull.edges(&sol.verts) {
        add_curve3(scene, &[a, b], mods, false, None, false, None)?;
    }
    Ok(())
}

pub fn draw_misc(
    scene: &mut Scene,
    st: &Stmt,
    m: &Misc,
    mods: &[String],
    _ev: &Evaluator,
) -> Result<(), KFigError> {
    match m.kind.as_str() {
        "xsec" => super::draw_xsec::misc_xsec(scene, &m.data, mods),
        "asset" => {
            scene.assets.push((st.clone(), m.clone()));
            Ok(())
        }
        "axes" => super::draw_misc::misc_axes(scene, mods),
        "grid" => super::draw_misc::misc_grid(scene, m),
        "bag" => super::assets::misc_bag(scene, m),
        "roundtable" => super::assets::misc_roundtable(scene, m),
        _ => Ok(()),
    }
}