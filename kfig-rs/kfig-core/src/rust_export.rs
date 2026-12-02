use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

use crate::build;
use crate::model::panel::solve_score::hard_cost;
use crate::model::Panel;
use crate::render::render_from_panels;
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct FigureStatus {
    pub fid: String,
    pub solve_ok: bool,
    pub solve_ms: u64,
    pub render_ok: bool,
    pub render_ms: u64,
    pub residual: Option<f64>,
    pub iou_diag: Option<f64>,
    pub chamfer_diag: Option<f64>,
    pub error: Option<String>,
}

pub fn solve_render_export(
    fid: &str,
    spec_text: &str,
    out_svg: &Path,
    out_png: &Path,
    png_size: (u32, u32),
    diag_py_png: Option<&Path>,
) -> FigureStatus {
    let mut st = FigureStatus {
        fid: fid.into(),
        solve_ok: false,
        solve_ms: 0,
        render_ok: false,
        render_ms: 0,
        residual: None,
        iou_diag: None,
        chamfer_diag: None,
        error: None,
    };
    let panels = match build(spec_text) {
        Ok(p) => p,
        Err(e) => {
            st.error = Some(e.format());
            return st;
        }
    };
    let t0 = Instant::now();
    for p in &panels {
        let mut panel = p.borrow_mut();
        let mut solved = false;
        let mut last_err = String::new();
        for seed in [0u64, 1, 2, 3, 7, 11, 17] {
            match panel.solve(20, seed) {
                Ok(()) => {
                    solved = true;
                    break;
                }
                Err(e) => last_err = e.format(),
            }
        }
        if !solved {
            st.solve_ms = t0.elapsed().as_millis() as u64;
            st.error = Some(last_err);
            return st;
        }
    }
    let mut res = residual_of(&panels);
    if res > 1e-4 {
        use crate::model::set_solve_deadline;
        use std::time::{Duration, Instant};
        let extra = if res > 0.05 { 40 } else { 28 };
        set_solve_deadline(Some(Instant::now() + Duration::from_secs(extra)));
        for p in &panels {
            let mut panel = p.borrow_mut();
            let _ = panel.solve(15, 7);
        }
        set_solve_deadline(None);
        res = residual_of(&panels);
    }
    st.solve_ms = t0.elapsed().as_millis() as u64;
    st.residual = Some(res);
    st.solve_ok = res.is_finite() && res <= 1e-2;
    let t1 = Instant::now();
    let svg = match render_from_panels(&panels) {
        Ok(s) => s,
        Err(e) => {
            st.error = Some(e.format());
            return st;
        }
    };
    st.render_ok = false;
    st.render_ms = t1.elapsed().as_millis() as u64;
    if let Some(parent) = out_svg.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(out_svg, &svg) {
        st.error = Some(e.to_string());
        return st;
    }
    match crate::coverage_metric::rasterize_png_white(&svg, png_size.0, png_size.1) {
        Ok(raw) => {
            let img = crate::coverage_metric::rgba_from_raw(&raw, png_size.0, png_size.1);
            match img.save(out_png) {
                Ok(()) => {
                    st.render_ok = true;
                }
                Err(e) => st.error = Some(e.to_string()),
            }
        }
        Err(e) => st.error = Some(e),
    }
    if let Some(py) = diag_py_png.filter(|p| p.exists()) {
        if let (Ok(ref_gray), Ok(rust)) = (
            crate::coverage_metric::load_gray_png(py),
            image::open(out_png).map(|i| i.to_luma8()),
        ) {
            let iou = crate::coverage_metric::stroke_iou(&ref_gray, &rust);
            let ch = crate::coverage_metric::chamfer_stroke(&ref_gray, &rust);
            st.iou_diag = Some(iou);
            st.chamfer_diag = Some(ch);
        }
    }
    st
}

fn residual_of(panels: &[Rc<RefCell<Panel>>]) -> f64 {
    panels
        .iter()
        .map(|p| {
            let panel = p.borrow();
            hard_cost(&panel, &panel.x).sqrt()
        })
        .fold(0.0, f64::max)
}