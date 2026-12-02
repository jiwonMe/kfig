use std::collections::HashMap;

use crate::ast::Expr;
use crate::geom::{
    self, Arc, Circle, Fn as GraphFn, GeoObject, Graph, Implicit, Line, Misc, PCurve, Plane, Point,
    Polygon, Region, Solid, Sphere,
};

pub type Env = HashMap<String, Value>;

#[derive(Clone)]
pub enum KwArg {
    Sign(String),
    Val(Value),
}

#[derive(Clone)]
pub struct UserFn {
    pub var: String,
    pub body: Expr,
    pub env: Env,
    pub name: String,
}

#[derive(Clone)]
pub enum Value {
    Num(f64),
    Str(String),
    Bool(bool),
    Point(Point),
    PointSeq(Vec<Point>),
    Array(Vec<f64>),
    Line(Line),
    Circle(Circle),
    Arc(Arc),
    Polygon(Polygon),
    Graph(Graph),
    Implicit(Implicit),
    PCurve(PCurve),
    Region(Region),
    Solid(Solid),
    Misc(Misc),
    Plane(Plane),
    Sphere(Sphere),
    Geo(GeoObject),
    UserFn(UserFn),
    Tuple(Vec<Value>),
    List(Vec<Value>),
}

impl Value {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Num(v) => Some(*v),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    pub fn is_point(&self) -> bool {
        matches!(self, Value::Point(p) if p.len() == 2 || p.len() == 3)
    }

    pub fn as_point(&self) -> Option<&Point> {
        match self {
            Value::Point(p) => Some(p),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<GeoObject> {
        match self {
            Value::Geo(g) => Some(g.clone()),
            Value::Line(l) => Some(GeoObject::Line(l.clone())),
            Value::Circle(c) => Some(GeoObject::Circle(c.clone())),
            Value::Arc(a) => Some(GeoObject::Arc(a.clone())),
            Value::Graph(g) => Some(GeoObject::Graph(g.clone())),
            Value::Implicit(i) => Some(GeoObject::Implicit(i.clone())),
            Value::PCurve(p) => Some(GeoObject::PCurve(p.clone())),
            Value::Polygon(p) => Some(GeoObject::Polygon(p.clone())),
            Value::Plane(p) => Some(GeoObject::Plane(p.clone())),
            Value::Sphere(s) => Some(GeoObject::Sphere(s.clone())),
            Value::Region(r) => Some(GeoObject::Region(r.clone())),
            Value::Solid(s) => Some(GeoObject::Solid(s.clone())),
            Value::Misc(m) => Some(GeoObject::Misc(m.clone())),
            _ => None,
        }
    }

}

pub fn is_num(v: &Value) -> bool {
    matches!(v, Value::Num(_) | Value::Bool(_))
}

pub fn pts(args: &[Value]) -> Vec<Point> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Value::PointSeq(ps) => out.extend(ps.clone()),
            Value::Point(p) => out.push(p.clone()),
            _ => {}
        }
    }
    out
}

pub fn extend_pts(mut out: Vec<Point>, a: &Value) -> Vec<Point> {
    match a {
        Value::PointSeq(ps) => {
            out.extend(ps.clone());
            out
        }
        Value::Point(p) => {
            out.push(p.clone());
            out
        }
        _ => out,
    }
}

pub fn collect_pts(args: &[Value]) -> Vec<Point> {
    args.iter().fold(Vec::new(), extend_pts)
}

pub fn value_point(p: Point) -> Value {
    Value::Point(p)
}

pub fn line_kind(s: &str) -> geom::LineKind {
    match s {
        "segment" => geom::LineKind::Segment,
        "ray" => geom::LineKind::Ray,
        "vector" => geom::LineKind::Vector,
        _ => geom::LineKind::Line,
    }
}