use std::collections::HashMap;
use std::rc::Rc;

use super::error::GeoResult;
use super::vec::{cross3, dot, norm, scale, sub, unit, Point};

pub type ScalarFn = Rc<dyn Fn(f64) -> f64>;
pub type PointFn = Rc<dyn Fn(f64) -> Point>;
pub type ImplicitFn = Rc<dyn Fn(f64, f64) -> f64>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    Segment,
    Line,
    Ray,
    Vector,
}

impl LineKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Segment => "segment",
            Self::Line => "line",
            Self::Ray => "ray",
            Self::Vector => "vector",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub p: Point,
    pub q: Point,
    pub kind: LineKind,
}

impl Line {
    pub fn new(p: Point, q: Point, kind: LineKind) -> Self {
        Self { p, q, kind }
    }

    pub fn line(p: Point, q: Point) -> Self {
        Self::new(p, q, LineKind::Line)
    }

    pub fn segment(p: Point, q: Point) -> Self {
        Self::new(p, q, LineKind::Segment)
    }

    pub fn d(&self) -> Point {
        sub(&self.q, &self.p)
    }

    pub fn dist(&self, x: &[f64]) -> GeoResult<f64> {
        if x.len() == 2 {
            let d = unit(&self.d())?;
            Ok(cross2_signed(&d, &sub(x, &self.p)))
        } else {
            let d = unit(&self.d())?;
            let w = sub(x, &self.p);
            let proj = dot(&w, &d);
            Ok(norm(&sub(&w, &scale(&d, proj))))
        }
    }

    pub fn foot(&self, x: &[f64]) -> GeoResult<Point> {
        let d = unit(&self.d())?;
        let t = dot(&sub(x, &self.p), &d);
        Ok(super::vec::add(&self.p, &scale(&d, t)))
    }

    pub fn param(&self, x: &[f64]) -> f64 {
        let d = self.d();
        dot(&sub(x, &self.p), &d) / dot(&d, &d)
    }
}

fn cross2_signed(a: &[f64], b: &[f64]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

#[derive(Clone, Debug)]
pub struct Circle {
    pub c: Point,
    pub r: f64,
    pub n: Option<Point>,
}

impl Circle {
    pub fn new(c: Point, r: f64, n: Option<Point>) -> Self {
        Self { c, r, n }
    }

    pub fn basis(&self) -> GeoResult<(Point, Point)> {
        if self.n.is_none() {
            return Ok((vec![1.0, 0.0], vec![0.0, 1.0]));
        }
        let n = unit(self.n.as_ref().unwrap())?;
        let mut a = if n[2].abs() < 0.9 {
            cross3(&n, &vec![0.0, 0.0, 1.0])
        } else {
            cross3(&n, &vec![0.0, 1.0, 0.0])
        };
        if n[2].abs() >= 0.9 {
            a = vec![1.0, 0.0, 0.0];
        }
        let a = {
            let raw = sub(&a, &scale(&n, dot(&a, &n)));
            unit(&raw)?
        };
        let b = cross3(&n, &a);
        Ok((a, b))
    }

    pub fn at(&self, t: f64) -> GeoResult<Point> {
        let (a, b) = self.basis()?;
        let ct = t.cos();
        let st = t.sin();
        Ok(super::vec::add(
            &self.c,
            &scale(
                &super::vec::add(&scale(&a, ct), &scale(&b, st)),
                self.r,
            ),
        ))
    }

    pub fn angle_of(&self, x: &[f64]) -> GeoResult<f64> {
        let (a, b) = self.basis()?;
        let w = sub(x, &self.c);
        Ok(dot(&w, &b).atan2(dot(&w, &a)))
    }
}

#[derive(Clone, Debug)]
pub struct GeoArc {
    pub circ: Circle,
    pub t0: f64,
    pub t1: f64,
}

impl GeoArc {
    pub fn sample(&self, n: usize) -> GeoResult<Vec<Point>> {
        super::vec::linspace(self.t0, self.t1, n)
            .into_iter()
            .map(|t| self.circ.at(t))
            .collect()
    }
}

#[derive(Clone)]
pub struct ScalarFunction {
    pub var: String,
    pub name: String,
    pub call: ScalarFn,
}

impl ScalarFunction {
    pub fn eval(&self, x: f64) -> f64 {
        (self.call)(x)
    }
}

#[derive(Clone)]
pub struct Graph {
    pub f: ScalarFunction,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    pub lo_open: bool,
    pub hi_open: bool,
}

#[derive(Clone)]
pub struct Implicit {
    pub f: ImplicitFn,
    pub name: String,
}

#[derive(Clone)]
pub struct PCurve {
    pub pts_fn: PointFn,
    pub lo: f64,
    pub hi: f64,
}

#[derive(Clone, Debug)]
pub struct Region {
    pub pieces: Vec<Vec<Point>>,
}

#[derive(Clone, Debug)]
pub struct Solid {
    pub verts: Vec<Point>,
    pub kind: String,
    pub extra: HashMap<String, Circle>,
}

#[derive(Clone, Debug)]
pub struct Misc {
    pub kind: String,
    pub data: HashMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct Polygon {
    pub pts: Vec<Point>,
    pub names: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Plane {
    pub p: Point,
    pub n: Point,
}

#[derive(Clone, Debug)]
pub struct Sphere {
    pub c: Point,
    pub r: f64,
}

#[derive(Clone)]
pub enum GeoObject {
    Line(Line),
    Circle(Circle),
    Arc(GeoArc),
    Graph(Graph),
    Implicit(Implicit),
    PCurve(PCurve),
    Polygon(Polygon),
    Plane(Plane),
    Sphere(Sphere),
    Region(Region),
    Solid(Solid),
    Misc(Misc),
}