mod geom;
mod lazy;
mod math;
mod misc;

use std::collections::HashMap;

use crate::error::KFigError;

use super::eval::Evaluator;
use super::value::{KwArg, Value, Env};

pub use lazy::{call_lazy, lazy_names};

use once_cell::sync::Lazy;

pub static SIGS: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert(
        "meet",
        "meet(obj1, obj2[, which=left|right|top|bottom | other=P | near=P | index=k])",
    );
    m.insert("circle", "circle(O, r) | circle(O, A) | circle(A, B, C)");
    m.insert("divide", "divide(A, B, m, n)  # point P on AB with AP:PB = m:n");
    m.insert(
        "arc",
        "arc(O, A, B)  # counter-clockwise arc of the circle centred O from A to B",
    );
    m.insert("graph", "graph(f[, a, b])");
    m.insert(
        "between",
        "between(f, g, a, b)  # region between two graphs (g may be a number)",
    );
    m.insert("angle", "angle(B, A, C)  # angle at A");
    m.insert("along", "along(A, B, d)  # point at distance d from A toward B");
    m
});

pub fn builtin_names() -> impl Iterator<Item = &'static str> {
    const NAMES: &[&str] = &[
        "segment", "line", "ray", "vector", "polygon", "mid", "divide", "along", "polar", "rotate",
        "reflect", "foot", "center", "circumcenter", "incenter", "centroid", "circle", "incircle",
        "arc", "semicircle", "sector", "perpline", "parline", "bisector", "tangentline", "tangentpoint",
        "plane", "meet", "_regvert", "_rectvert", "_onpar", "graph", "axes", "grid", "node", "roundtable",
        "solid", "cube", "cuboid", "sphere", "crosssection", "section", "cylinder", "bottom", "top",
        "region", "between", "piece", "regular", "square", "rectangle", "sqrt", "sin", "cos", "tan",
        "sec", "exp", "ln", "abs", "asin", "acos", "atan", "log", "min", "max", "piecewise", "case",
        "and", "angle", "x", "y", "z", "dist", "length", "radius", "area", "slope", "bag", "balls",
        "cards", "dice", "coins", "chairs", "boxes", "flipcard",
    ];
    NAMES.iter().copied()
}

pub fn call_builtin(
    name: &str,
    ev: &Evaluator,
    env: &Env,
    args: &[Value],
    kw: &HashMap<String, KwArg>,
) -> Result<Value, KFigError> {
    match name {
        n if geom::NAMES.contains(&n) => geom::dispatch(n, ev, env, args, kw),
        n if math::NAMES.contains(&n) => math::dispatch(n, ev, env, args, kw),
        n if misc::NAMES.contains(&n) => misc::dispatch(n, ev, env, args, kw),
        _ => Err(KFigError::new(0, format!("internal: missing builtin {name}"))),
    }
}