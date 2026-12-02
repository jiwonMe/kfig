use std::cell::RefCell;
use std::rc::Rc;

use crate::error::KFigError;
use crate::model::build;
use crate::model::Panel;

use super::panels_layout::layout_panels;
use super::svg::render_svg;

pub fn render_source(text: &str, seed: u32) -> Result<String, KFigError> {
    let panels = build(text)?;
    for p in &panels {
        p.borrow_mut().solve(30, seed as u64)?;
    }
    render_from_panels(&panels)
}

pub fn render_from_panels(panels: &[Rc<RefCell<Panel>>]) -> Result<String, KFigError> {
    render_panels(panels)
}

pub fn render_panels(panels: &[Rc<RefCell<Panel>>]) -> Result<String, KFigError> {
    let px_panels = layout_panels(panels)?;
    Ok(render_svg(&px_panels))
}