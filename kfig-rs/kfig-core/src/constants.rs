use once_cell::sync::Lazy;
use std::collections::HashSet;

pub static MODIFIERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "dashed", "dotted", "bold", "thick", "thin", "arrow", "fill", "dark", "hidden", "nolabel",
        "gray", "white", "solid", "double", "triple", "leader", "sheet",
    ]
    .into_iter()
    .collect()
});

pub fn is_modifier(s: &str) -> bool {
    MODIFIERS.contains(s)
}

pub static BUILTIN_FACTS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "on", "perpendicular", "parallel", "horizontal", "vertical", "collinear", "between",
        "touches", "above", "below", "leftof", "rightof", "ccw", "cw", "opposite", "sameside",
        "inside", "outside", "ground", "equal", "concyclic", "distinct",
    ]
    .into_iter()
    .collect()
});

pub static ANNOTS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "label", "nolabel", "hide", "dot", "hollow", "anglemark", "rightmark", "ticks", "guide",
        "xtick", "ytick", "text", "show", "pose", "dimension",
    ]
    .into_iter()
    .collect()
});

pub static MEASURES: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    ["angle", "x", "y", "z", "dist", "area", "slope", "radius", "length"]
        .into_iter()
        .collect()
});