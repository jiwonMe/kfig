//! Scene graph: math primitives and labels before px transform.

mod annot;
mod assets;
mod curve3;
mod draw;
mod draw_curves;
mod draw_geom;
mod draw_misc;
mod draw_xsec;
mod occluder;
mod occluder_hull;
mod proj;
mod scene;
mod style;
mod tex;
mod types;

pub use scene::Scene;
pub use style::*;
pub use types::{Label, LabelData, LabelDir, MathItem, Prim};
pub use tex::{is_plain, point_tex, tex_size};

pub(crate) use assets::pack_asset;
pub(crate) use draw::AxesState;