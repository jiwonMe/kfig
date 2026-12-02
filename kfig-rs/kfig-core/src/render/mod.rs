//! Direct SVG rendering (replaces Penrose pipeline from `kfig/render.py`).

mod api;
mod build_px;
mod layout;
#[path = "panels_layout.rs"]
mod panels_layout;
mod svg;

pub use api::{render_from_panels, render_panels, render_source};
pub use build_px::build_px;
pub use svg::render_svg;