use super::error::{GeoFail, GeoResult};
use super::types::GeoObject;
use super::vec::{dot, norm, sub, unit, Point};

pub type ImplicitScalar = Box<dyn Fn(&[f64]) -> f64>;

pub fn implicit_of(obj: &GeoObject) -> GeoResult<ImplicitScalar> {
    match obj {
        GeoObject::Line(l) => {
            let l = l.clone();
            Ok(Box::new(move |p| l.dist(p).unwrap_or(f64::NAN)))
        }
        GeoObject::Circle(c) => {
            let c = c.clone();
            Ok(Box::new(move |p| norm(&sub(p, &c.c)) - c.r))
        }
        GeoObject::Arc(a) => {
            let cc = a.circ.c.clone();
            let r = a.circ.r;
            Ok(Box::new(move |p| norm(&sub(p, &cc)) - r))
        }
        GeoObject::Graph(g) => {
            let g = g.clone();
            Ok(Box::new(move |p| {
                if p.len() < 2 {
                    return f64::NAN;
                }
                p[1] - g.f.eval(p[0])
            }))
        }
        GeoObject::Implicit(im) => {
            let im = im.clone();
            Ok(Box::new(move |p| {
                let eps = 1e-5;
                let v = (im.f)(p[0], p[1]);
                let gx = ((im.f)(p[0] + eps, p[1]) - (im.f)(p[0] - eps, p[1])) / (2.0 * eps);
                let gy = ((im.f)(p[0], p[1] + eps) - (im.f)(p[0], p[1] - eps)) / (2.0 * eps);
                let g = (gx * gx + gy * gy).sqrt();
                if g > 1e-9 { v / g } else { v }
            }))
        }
        _ => Err(GeoFail::msg("object has no implicit form")),
    }
}

pub fn implicit_vec(obj: &GeoObject) -> Option<Box<dyn Fn(&[Point]) -> Vec<f64>>> {
    match obj {
        GeoObject::Line(l) if l.p.len() == 2 => {
            let p0 = l.p.clone();
            let d = unit(&l.d()).ok()?;
            Some(Box::new(move |pts: &[Point]| {
                pts.iter()
                    .map(|p| d[0] * (p[1] - p0[1]) - d[1] * (p[0] - p0[0]))
                    .collect()
            }))
        }
        GeoObject::Circle(c) if c.n.is_none() => {
            let cc = c.c.clone();
            let r = c.r;
            Some(Box::new(move |pts: &[Point]| {
                pts.iter()
                    .map(|p| {
                        let dx = p[0] - cc[0];
                        let dy = p[1] - cc[1];
                        (dx * dx + dy * dy).sqrt() - r
                    })
                    .collect()
            }))
        }
        GeoObject::Arc(a) => {
            let cc = a.circ.c.clone();
            let r = a.circ.r;
            Some(Box::new(move |pts: &[Point]| {
                pts.iter()
                    .map(|p| {
                        let dx = p[0] - cc[0];
                        let dy = p[1] - cc[1];
                        (dx * dx + dy * dy).sqrt() - r
                    })
                    .collect()
            }))
        }
        GeoObject::Graph(g) => {
            let g = g.clone();
            Some(Box::new(move |pts: &[Point]| {
                pts.iter().map(|p| p[1] - g.f.eval(p[0])).collect()
            }))
        }
        _ => None,
    }
}

pub fn on_object_residual(p: &[f64], obj: &GeoObject) -> GeoResult<Vec<f64>> {
    match obj {
        GeoObject::Line(l) => {
            let mut r = vec![l.dist(p)?];
            if matches!(
                l.kind,
                super::types::LineKind::Segment
                    | super::types::LineKind::Vector
                    | super::types::LineKind::Ray
            ) {
                let t = l.param(p);
                let len = norm(&l.d());
                let bound = if matches!(l.kind, super::types::LineKind::Ray) {
                    0.0
                } else {
                    (t - 1.0).max(0.0) * len
                };
                r.push((-t).max(0.0) * len + bound);
            } else {
                r.push(0.0);
            }
            Ok(r)
        }
        GeoObject::Circle(c) => {
            let mut r = vec![norm(&sub(p, &c.c)) - c.r];
            r.push(if c.n.is_some() {
                dot(&sub(p, &c.c), &unit(c.n.as_ref().unwrap())?)
            } else {
                0.0
            });
            Ok(r)
        }
        GeoObject::Arc(a) => {
            let c = &a.circ;
            let mut t = c.angle_of(p)?;
            while t < a.t0 {
                t += 2.0 * std::f64::consts::PI;
            }
            while t > a.t0 + 2.0 * std::f64::consts::PI {
                t -= 2.0 * std::f64::consts::PI;
            }
            let out = if t <= a.t1 {
                0.0
            } else {
                (t - a.t1).min(a.t0 + 2.0 * std::f64::consts::PI - t) * c.r
            };
            Ok(vec![norm(&sub(p, &c.c)) - c.r, out])
        }
        GeoObject::Graph(g) => Ok(vec![p[1] - g.f.eval(p[0]), 0.0]),
        GeoObject::Implicit(im) => {
            let v = (im.f)(p[0], p[1]);
            let eps = 1e-5;
            let gx = ((im.f)(p[0] + eps, p[1]) - (im.f)(p[0] - eps, p[1])) / (2.0 * eps);
            let gy = ((im.f)(p[0], p[1] + eps) - (im.f)(p[0], p[1] - eps)) / (2.0 * eps);
            let g = (gx * gx + gy * gy).sqrt();
            Ok(vec![if g > 1e-9 { v / g } else { v }, 0.0])
        }
        GeoObject::Plane(pl) => Ok(vec![dot(&sub(p, &pl.p), &unit(&pl.n)?), 0.0]),
        GeoObject::Sphere(s) => Ok(vec![norm(&sub(p, &s.c)) - s.r, 0.0]),
        _ => Err(GeoFail::msg("on(point, object) is not supported")),
    }
}