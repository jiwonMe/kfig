/** Token classes aligned with kfig-core lex.rs + constants.rs + program.rs (# comments). */

const KEYWORDS = new Set([
  "figure",
  "param",
  "prefer",
  "for",
  "in",
  "plane",
  "space",
  "mirror",
]);

const MODIFIERS = new Set([
  "dashed",
  "dotted",
  "bold",
  "thick",
  "thin",
  "arrow",
  "fill",
  "dark",
  "hidden",
  "nolabel",
  "gray",
  "white",
  "solid",
  "double",
  "triple",
  "leader",
  "sheet",
]);

const FACTS = new Set([
  "on",
  "perpendicular",
  "parallel",
  "horizontal",
  "vertical",
  "collinear",
  "between",
  "touches",
  "above",
  "below",
  "leftof",
  "rightof",
  "ccw",
  "cw",
  "opposite",
  "sameside",
  "inside",
  "outside",
  "ground",
  "equal",
  "concyclic",
  "distinct",
]);

const ANNOTS = new Set([
  "label",
  "nolabel",
  "hide",
  "dot",
  "hollow",
  "anglemark",
  "rightmark",
  "ticks",
  "guide",
  "xtick",
  "ytick",
  "text",
  "show",
  "pose",
  "dimension",
]);

const MEASURES = new Set([
  "angle",
  "x",
  "y",
  "z",
  "dist",
  "area",
  "slope",
  "radius",
  "length",
]);

const BUILTINS = new Set([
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
  "piece",
  "regular",
  "square",
  "rectangle",
  "sqrt",
  "sin",
  "cos",
  "tan",
  "sec",
  "exp",
  "ln",
  "abs",
  "asin",
  "acos",
  "atan",
  "log",
  "min",
  "max",
  "piecewise",
  "case",
  "and",
  "bag",
  "balls",
  "cards",
  "dice",
  "coins",
  "chairs",
  "boxes",
  "flipcard",
]);

const BOOLS = new Set(["true", "false"]);

export function classifyIdent(word) {
  const base = word.replace(/'+$/, "");
  if (KEYWORDS.has(base)) return "keyword";
  if (FACTS.has(base)) return "fact";
  if (ANNOTS.has(base)) return "annot";
  if (MEASURES.has(base)) return "measure";
  if (MODIFIERS.has(base)) return "modifier";
  if (BUILTINS.has(base)) return "builtin";
  if (BOOLS.has(base)) return "bool";
  if (/^(deg|rad|cm|mm|px)$/i.test(base)) return "unit";
  return "identifier";
}

export function stringFlavor(text) {
  if (/\\[a-zA-Z{|]/.test(text) || text.includes("$")) return "tex";
  return "string";
}