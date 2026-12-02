//! Geometric value types and exact constructions (2D and 3D), ported from `kfig/geom.py`.

mod construct;
mod error;
mod implicit;
mod meet;
mod sample;
mod types;
mod vec;

pub use construct::{
    along, angle_at, centroid, circle_circle, circle_three_points, circumcenter, divide,
    foot_plane, inradius, incenter, line_circle, line_line, line_plane, reflect_point_line,
    reflect_point_point, rotate2, sorted_candidates,
};
pub use error::{GeoFail, GeoResult};
pub use implicit::{implicit_of, implicit_vec, on_object_residual, ImplicitScalar};
pub use meet::{
    generic_meet, graph_graph_min_gap, meet_graph_graph, select_candidates, set_meet_poly_samples,
    MeetSelect, Which,
};
pub use sample::{polyline_curve, split_finite, View};
pub use types::*;
/// Python `Arc` (avoid naming clash with `std::sync::Arc`).
pub type Arc = GeoArc;
/// Python `Fn` (avoid naming clash with `std::ops::Fn`).
pub type Fn = ScalarFunction;
pub use vec::{
    add, close, cross2, cross3, dot, linspace, mid, norm, perp2, scale, sub, unit, v, v2, v3,
    Point,
};

/// Build a vector from components (alias matching Python `V(*a)`).
#[allow(non_snake_case)]
pub fn V(args: &[f64]) -> Point {
    v(args)
}