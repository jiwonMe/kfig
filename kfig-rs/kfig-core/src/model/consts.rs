use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};

pub static CONSTS: Lazy<HashMap<&'static str, f64>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert("pi", std::f64::consts::PI);
    m.insert("e", std::f64::consts::E);
    m.insert("deg", std::f64::consts::PI / 180.0);
    m.insert("inf", f64::INFINITY);
    m.insert("True", 1.0);
    m.insert("true", 1.0);
    m.insert("false", 0.0);
    m.insert("False", 0.0);
    m.insert("else", 1.0);
    m
});

pub static SIGNS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "white", "gray", "black", "left", "right", "top", "bottom", "up", "down", "in", "inside",
        "out", "topleft", "topright", "bottomleft", "bottomright", "above", "below", "first",
        "second", "x", "y", "both", "upper", "lower", "semicircle", "triangle", "righttriangle",
        "orth",
    ]
    .into_iter()
    .collect()
});

pub fn is_const_bool(id: &str) -> Option<bool> {
    match id {
        "True" | "true" | "else" => Some(true),
        "false" | "False" => Some(false),
        _ => None,
    }
}