#[path = "geom_ops.rs"]
mod geom_ops;
#[path = "geom_ops2.rs"]
mod geom_ops2;
#[path = "geom_ops3.rs"]
mod geom_ops3;
#[path = "geom_piece.rs"]
mod geom_piece;

use geom_ops::*;
use geom_ops2::*;
use geom_ops3::*;
pub const NAMES: &[&str] = &[
    "segment",
    "line",
    "ray",
    "vector",
    "polygon",
    "mid",
    "divide",
    "along",
    "polar",
    "rotate",
    "reflect",
    "foot",
    "center",
    "circumcenter",
    "incenter",
    "centroid",
    "circle",
    "incircle",
    "arc",
    "semicircle",
    "sector",
    "perpline",
    "parline",
    "bisector",
    "tangentline",
    "tangentpoint",
    "plane",
    "meet",
    "_regvert",
    "_rectvert",
    "_onpar",
    "graph",
    "axes",
    "grid",
    "node",
    "roundtable",
    "solid",
    "cube",
    "cuboid",
    "sphere",
    "crosssection",
    "section",
    "cylinder",
    "bottom",
    "top",
    "region",
    "between",
    "piece",
    "regular",
    "square",
    "rectangle",
];

use std::collections::HashMap;
use crate::error::KFigError;
use super::super::eval::Evaluator;
use super::super::value::{Env, KwArg, Value};

pub fn dispatch(name: &str, ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    match name {

        "segment" => segment(ev, env, args, kw),
        "line" => line(ev, env, args, kw),
        "ray" => ray(ev, env, args, kw),
        "vector" => vector(ev, env, args, kw),
        "polygon" => polygon(ev, env, args, kw),
        "mid" => mid(ev, env, args, kw),
        "divide" => divide(ev, env, args, kw),
        "along" => along(ev, env, args, kw),
        "polar" => polar(ev, env, args, kw),
        "rotate" => rotate(ev, env, args, kw),
        "reflect" => reflect(ev, env, args, kw),
        "foot" => foot(ev, env, args, kw),
        "center" => center(ev, env, args, kw),
        "circumcenter" => circumcenter(ev, env, args, kw),
        "incenter" => incenter(ev, env, args, kw),
        "centroid" => centroid(ev, env, args, kw),
        "circle" => circle(ev, env, args, kw),
        "incircle" => incircle(ev, env, args, kw),
        "arc" => arc(ev, env, args, kw),
        "semicircle" => semicircle(ev, env, args, kw),
        "sector" => sector(ev, env, args, kw),
        "perpline" => perpline(ev, env, args, kw),
        "parline" => parline(ev, env, args, kw),
        "bisector" => bisector(ev, env, args, kw),
        "tangentline" => tangentline(ev, env, args, kw),
        "tangentpoint" => tangentpoint(ev, env, args, kw),
        "plane" => plane(ev, env, args, kw),
        "meet" => meet(ev, env, args, kw),
        "_regvert" => _regvert(ev, env, args, kw),
        "_rectvert" => _rectvert(ev, env, args, kw),
        "_onpar" => _onpar(ev, env, args, kw),
        "graph" => graph(ev, env, args, kw),
        "axes" => axes(ev, env, args, kw),
        "grid" => grid(ev, env, args, kw),
        "node" => node(ev, env, args, kw),
        "roundtable" => roundtable(ev, env, args, kw),
        "solid" => solid(ev, env, args, kw),
        "cube" => cube(ev, env, args, kw),
        "cuboid" => cuboid(ev, env, args, kw),
        "sphere" => sphere(ev, env, args, kw),
        "crosssection" => crosssection(ev, env, args, kw),
        "section" => section(ev, env, args, kw),
        "cylinder" => cylinder(ev, env, args, kw),
        "bottom" => bottom(ev, env, args, kw),
        "top" => top(ev, env, args, kw),
        "region" => region(ev, env, args, kw),
        "between" => between(ev, env, args, kw),
        "piece" => geom_piece::piece(ev, env, args),
        "regular" => regular(ev, env, args, kw),
        "square" => square(ev, env, args, kw),
        "rectangle" => rectangle(ev, env, args, kw),
        _ => Err(KFigError::new(0, format!("geom builtin {name}"))),
    }
}
