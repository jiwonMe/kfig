use std::cell::RefCell;
use std::rc::Rc;

use crate::error::KFigError;
use crate::geom::v2;
use crate::model::build;
use crate::model::Panel;
use crate::scene::Scene;

use super::build_px::{build_px, PxScene};
use super::layout::layout;
use super::svg::{render_svg, PanelPx};

pub fn render_source(text: &str, seed: u32) -> Result<String, KFigError> {
    let panels = build(text)?;
    for p in &panels {
        p.borrow_mut().solve(20, seed as u64)?;
    }
    render_panels(&panels)
}

pub fn render_panels(panels: &[Rc<RefCell<Panel>>]) -> Result<String, KFigError> {
    let mut px_panels = Vec::new();
    let mut xoff = 0.0;
    for p in panels {
        let mut px = {
            let panel = p.borrow();
            let env = panel.env.clone();
            let scene = Scene::build(&panel, env)?;
            build_px(&scene)
        };
        layout(&px.prims, &px.points, &mut px.labels, &px.dots, &px.hollows);
        let (w0, w1, _h0, _h1) = bounds_px(&px);
        let off = v2(xoff - w0, 0.0);
        xoff = off[0] + w1 + 40.0;
        px_panels.push(PanelPx {
            prims: px.prims,
            labels: px.labels,
            dots: px.dots,
            hollows: px.hollows,
            offset: off,
        });
    }
    Ok(render_svg(&px_panels))
}

fn bounds_px(px: &PxScene) -> (f64, f64, f64, f64) {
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