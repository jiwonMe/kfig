use std::sync::atomic::{AtomicUsize, Ordering};

use nalgebra::{Matrix2, Vector2};

static MEET_POLY_SAMPLES: AtomicUsize = AtomicUsize::new(280);

pub fn set_meet_poly_samples(n: usize) {
    MEET_POLY_SAMPLES.store(n.max(48), Ordering::Relaxed);
}

use super::construct::{dedup_points, sorted_candidates};
use super::error::{GeoFail, GeoResult};
use super::implicit::{implicit_of, implicit_vec, ImplicitScalar};
use super::sample::{polyline_curve, View};
use super::types::{GeoObject, Graph, Line, LineKind};
use super::vec::{add, linspace, norm, scale, sub, unit, v2, Point};

#[derive(Clone, Copy, Debug, Default)]
pub enum Which {
    Left,
    Right,
    Bottom,
  #[default]
    Top,
    Upper,
    Lower,
    First,
    Second,
}

#[derive(Clone, Debug, Default)]
pub struct MeetSelect<'a> {
    pub which: Option<Which>,
    pub other: Option<&'a [f64]>,
    pub near: Option<&'a [f64]>,
    pub index: Option<usize>,
}

pub fn select_candidates(cands: Vec<Point>, sel: MeetSelect<'_>) -> GeoResult<Point> {
    let mut cands = sorted_candidates(cands);
    if let Some(other) = sel.other {
        let c2: Vec<_> = cands
            .iter()
            .filter(|p| norm(&sub(p, other)) > 1e-6 * (1.0 + norm(other)))
            .cloned()
            .collect();
        if c2.is_empty() {
            return Err(GeoFail::msg("no intersection other than the given point"));
        }
        cands = if c2.len() > 1 {
            let mut sorted = c2.clone();
            sorted.sort_by(|a, b| norm(&sub(b, other)).partial_cmp(&norm(&sub(a, other))).unwrap());
            vec![sorted[0].clone()]
        } else {
            c2
        };
    }
    if let Some(near) = sel.near {
        return Ok(cands
            .into_iter()
            .min_by(|a, b| {
                norm(&sub(a, near))
                    .partial_cmp(&norm(&sub(b, near)))
                    .unwrap()
            })
            .unwrap());
    }
    if let Some(index) = sel.index {
        let i = index.saturating_sub(1);
        if i >= cands.len() {
            return Err(GeoFail::msg(format!(
                "index={index} but only {} intersections",
                cands.len()
            )));
        }
        return Ok(cands[i].clone());
    }
    if let Some(which) = sel.which {
        return Ok(match which {
            Which::Left => cands
                .into_iter()
                .min_by(|a, b| a[0].partial_cmp(&b[0]).unwrap())
                .unwrap(),
            Which::Right => cands
                .into_iter()
                .min_by(|a, b| (-a[0]).partial_cmp(&-b[0]).unwrap())
                .unwrap(),
            Which::Bottom | Which::Lower => cands
                .into_iter()
                .min_by(|a, b| a[1].partial_cmp(&b[1]).unwrap())
                .unwrap(),
            Which::Top | Which::Upper => cands
                .into_iter()
                .min_by(|a, b| (-a[1]).partial_cmp(&-b[1]).unwrap())
                .unwrap(),
            Which::Second => cands.get(1).or(cands.last()).unwrap().clone(),
            Which::First => cands[0].clone(),
        });
    }
    cands
        .into_iter()
        .next()
        .ok_or_else(|| GeoFail::msg("no candidates"))
}

fn meet_along_polyline(
    pls: &[Vec<Point>],
    fa: Option<ImplicitScalar>,
    fb: &ImplicitScalar,
    fv: Option<&dyn Fn(&[Point]) -> Vec<f64>>,
) -> Vec<Point> {
    let mut out = Vec::new();
    for pl in pls {
        let vals: Vec<f64> = if let Some(fvb) = fv {
            fvb(pl)
        } else {
            pl.iter().map(|p| fb(p)).collect()
        };
        for i in 0..pl.len().saturating_sub(1) {
            let v0 = vals[i];
            let v1 = vals[i + 1];
            if !(v0.is_finite() && v1.is_finite()) {
                continue;
            }
            if v0 == 0.0 || v0 * v1 < 0.0 {
                let mut p0 = pl[i].clone();
                let mut p1 = pl[i + 1].clone();
                let mut f0 = v0;
                for _ in 0..60 {
                    let pm = scale(&add(&p0, &p1), 0.5);
                    let fm = fb(&pm);
                    if f0 * fm <= 0.0 {
                        p1 = pm;
                    } else {
                        p0 = pm;
                        f0 = fm;
                    }
                }
                let mut p = scale(&add(&p0, &p1), 0.5);
                if let Some(ref fa) = fa {
                    for _ in 0..8 {
                        let e = 1e-6;
                        let j11 = (fa(&add(&p, &v2(e, 0.0))) - fa(&sub(&p, &v2(e, 0.0)))) / (2.0 * e);
                        let j12 = (fa(&add(&p, &v2(0.0, e))) - fa(&sub(&p, &v2(0.0, e)))) / (2.0 * e);
                        let j21 = (fb(&add(&p, &v2(e, 0.0))) - fb(&sub(&p, &v2(e, 0.0)))) / (2.0 * e);
                        let j22 = (fb(&add(&p, &v2(0.0, e))) - fb(&sub(&p, &v2(0.0, e)))) / (2.0 * e);
                        let j = Matrix2::new(j11, j12, j21, j22);
                        let r = Vector2::new(fa(&p), fb(&p));
                        if j.singular_values()[0] / j.singular_values()[1] > 1e9 {
                            break;
                        }
                        if let Some(delta) = j.lu().solve(&r) {
                            p[0] -= delta[0];
                            p[1] -= delta[1];
                        } else {
                            break;
                        }
                    }
                }
                if !dedup_points(&out, &p, 1e-7) {
                    out.push(p);
                }
            }
        }
        let av: Vec<f64> = vals
            .iter()
            .map(|v| if v.is_finite() { v.abs() } else { f64::INFINITY })
            .collect();
        for i in 1..pl.len().saturating_sub(1) {
            if av[i] <= av[i - 1] && av[i] <= av[i + 1] && av[i] < 1e-2 * (1.0 + norm(&pl[i])) {
                let p = pl[i].clone();
                let ok = av[i] < 1e-4;
                if ok && !dedup_points(&out, &p, 1e-5 * (1.0 + norm(&p))) {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn line_polylines(l: &Line, view: View, n: usize) -> GeoResult<Vec<Vec<Point>>> {
    let ((x0, x1), (y0, y1)) = view;
    let big = 4.0 * (x1 - x0).max(y1 - y0) + norm(&l.p);
    let d = unit(&l.d())?;
    let (a, b) = if matches!(l.kind, LineKind::Segment | LineKind::Vector) {
        (l.p.clone(), l.q.clone())
    } else if matches!(l.kind, LineKind::Ray) {
        (l.p.clone(), add(&l.p, &scale(&d, big)))
    } else {
        (
            sub(&l.p, &scale(&d, big)),
            add(&l.p, &scale(&d, big)),
        )
    };
    let ts = linspace(0.0, 1.0, n.max(2));
    let pts: Vec<Point> = ts
        .iter()
        .map(|t| add(&a, &scale(&sub(&b, &a), *t)))
        .collect();
    Ok(vec![pts])
}

pub fn graph_graph_min_gap(g1: &Graph, g2: &Graph, view: View) -> f64 {
    let ((x0, x1), _) = view;
    let lo = g1.lo.unwrap_or(x0).max(g2.lo.unwrap_or(x0));
    let hi = g1.hi.unwrap_or(x1).min(g2.hi.unwrap_or(x1));
    if hi <= lo + 1e-12 {
        return f64::INFINITY;
    }
    let xs = linspace(lo, hi, 48);
    xs.iter()
        .map(|x| (g1.f.eval(*x) - g2.f.eval(*x)).abs())
        .fold(f64::INFINITY, f64::min)
}

/// Fast intersection of two `graph(f)` objects: sample `f1(x)-f2(x)` without dual polylines.
pub fn meet_graph_graph(g1: &Graph, g2: &Graph, view: View) -> GeoResult<Vec<Point>> {
    let ((x0, x1), _) = view;
    let lo = g1.lo.unwrap_or(x0).max(g2.lo.unwrap_or(x0));
    let hi = g1.hi.unwrap_or(x1).min(g2.hi.unwrap_or(x1));
    if hi <= lo + 1e-12 {
        return Err(GeoFail::msg("graphs do not overlap in x"));
    }
    let n = 192usize;
    let xs = linspace(lo, hi, n);
    let hs: Vec<f64> = xs
        .iter()
        .map(|x| g1.f.eval(*x) - g2.f.eval(*x))
        .collect();
    let mid = g1.f.eval(0.5 * (lo + hi));
    let scale = (mid.abs() + 1.0).max(1.0);
    let mut out = Vec::new();
    for i in 0..hs.len().saturating_sub(1) {
        let v0 = hs[i];
        let v1 = hs[i + 1];
        if !(v0.is_finite() && v1.is_finite()) {
            continue;
        }
        if v0 == 0.0 || v0 * v1 < 0.0 {
            let mut a = xs[i];
            let mut b = xs[i + 1];
            let mut fa = v0;
            for _ in 0..55 {
                let m = 0.5 * (a + b);
                let fm = g1.f.eval(m) - g2.f.eval(m);
                if fa * fm <= 0.0 {
                    b = m;
                } else {
                    a = m;
                    fa = fm;
                }
            }
            let x = 0.5 * (a + b);
            let y = g1.f.eval(x);
            let p = v2(x, y);
            if !dedup_points(&out, &p, 1e-6 * (1.0 + norm(&p))) {
                out.push(p);
            }
        } else if v0.abs() < 1e-9 {
            let x = xs[i];
            let p = v2(x, g1.f.eval(x));
            if !dedup_points(&out, &p, 1e-6 * (1.0 + norm(&p))) {
                out.push(p);
            }
        }
    }
    for i in 1..hs.len().saturating_sub(1) {
        let v = hs[i];
        if !v.is_finite() {
            continue;
        }
        if v.abs() > 1e-7 * scale {
            continue;
        }
        if v <= hs[i - 1] && v <= hs[i + 1] {
            let mut a = xs[i - 1];
            let mut b = xs[i + 1];
            for _ in 0..40 {
                let m = 0.5 * (a + b);
                let fm = g1.f.eval(m) - g2.f.eval(m);
                let fa = g1.f.eval(a) - g2.f.eval(a);
                if fa * fm <= 0.0 {
                    b = m;
                } else {
                    a = m;
                }
            }
            let x = 0.5 * (a + b);
            let p = v2(x, g1.f.eval(x));
            if !dedup_points(&out, &p, 1e-6 * (1.0 + norm(&p))) {
                out.push(p);
            }
        }
    }
    Ok(out)
}

pub fn generic_meet(a: &GeoObject, b: &GeoObject, view: View) -> GeoResult<Vec<Point>> {
    if let (GeoObject::Implicit(_), GeoObject::Line(l)) = (a, b) {
        let fb = implicit_of(a)?;
        let fa = implicit_of(b).ok();
        let fv = implicit_vec(a);
        let pls = line_polylines(l, view, 128)?;
        return Ok(meet_along_polyline(&pls, fa, &fb, fv.as_ref().map(|x| x.as_ref())));
    }
    let fb = implicit_of(b)?;
    let fv = implicit_vec(b);
    let mut out = Vec::new();
    let ns = MEET_POLY_SAMPLES.load(Ordering::Relaxed);
    for pl in polyline_curve(a, view, ns)? {
        let vals: Vec<f64> = if let Some(ref fvb) = fv {
            fvb(&pl)
        } else {
            pl.iter().map(|p| fb(p)).collect()
        };
        for i in 0..pl.len().saturating_sub(1) {
            let v0 = vals[i];
            let v1 = vals[i + 1];
            if !(v0.is_finite() && v1.is_finite()) {
                continue;
            }
            if v0 == 0.0 || v0 * v1 < 0.0 {
                let mut p0 = pl[i].clone();
                let mut p1 = pl[i + 1].clone();
                let mut f0 = v0;
                for _ in 0..60 {
                    let pm = scale(&add(&p0, &p1), 0.5);
                    let fm = fb(&pm);
                    if f0 * fm <= 0.0 {
                        p1 = pm;
                    } else {
                        p0 = pm;
                        f0 = fm;
                    }
                }
                let mut p = scale(&add(&p0, &p1), 0.5);
                if let Ok(fa) = implicit_of(a) {
                    for _ in 0..8 {
                        let e = 1e-6;
                        let j11 = (fa(&add(&p, &v2(e, 0.0))) - fa(&sub(&p, &v2(e, 0.0)))) / (2.0 * e);
                        let j12 = (fa(&add(&p, &v2(0.0, e))) - fa(&sub(&p, &v2(0.0, e)))) / (2.0 * e);
                        let j21 = (fb(&add(&p, &v2(e, 0.0))) - fb(&sub(&p, &v2(e, 0.0)))) / (2.0 * e);
                        let j22 = (fb(&add(&p, &v2(0.0, e))) - fb(&sub(&p, &v2(0.0, e)))) / (2.0 * e);
                        let j = Matrix2::new(j11, j12, j21, j22);
                        let r = Vector2::new(fa(&p), fb(&p));
                        if j.singular_values()[0] / j.singular_values()[1] > 1e9 {
                            break;
                        }
                        if let Some(delta) = j.lu().solve(&r) {
                            p[0] -= delta[0];
                            p[1] -= delta[1];
                        } else {
                            break;
                        }
                    }
                }
                if !dedup_points(&out, &p, 1e-7) {
                    out.push(p);
                }
            }
        }
        let av: Vec<f64> = vals
            .iter()
            .map(|v| if v.is_finite() { v.abs() } else { f64::INFINITY })
            .collect();
        for i in 1..pl.len().saturating_sub(1) {
            if av[i] <= av[i - 1] && av[i] <= av[i + 1] && av[i] < 1e-2 * (1.0 + norm(&pl[i])) {
                let p = pl[i].clone();
                let ok = av[i] < 1e-4;
                if ok && !dedup_points(&out, &p, 1e-5 * (1.0 + norm(&p))) {
                    out.push(p);
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::construct::line_circle;
    use crate::geom::types::{Circle, Line, ScalarFunction, ScalarFn};
    use std::sync::Arc;

    #[test]
    fn meet_selectors_circle_line() {
        let c = Circle::new(v2(0.0, 0.0), 1.0, None);
        let l = Line::line(v2(-2.0, 0.0), v2(2.0, 0.0));
        let cands = line_circle(&l, &c).unwrap();
        let left = select_candidates(cands.clone(), MeetSelect {
            which: Some(Which::Left),
            ..Default::default()
        })
        .unwrap();
        let right = select_candidates(cands.clone(), MeetSelect {
            which: Some(Which::Right),
            ..Default::default()
        })
        .unwrap();
        let other = select_candidates(cands, MeetSelect {
            other: Some(&left),
            ..Default::default()
        })
        .unwrap();
        assert!((left[0] + 1.0).abs() < 1e-9 && left[1].abs() < 1e-9);
        assert!((right[0] - 1.0).abs() < 1e-9 && right[1].abs() < 1e-9);
        assert!((other[0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn generic_meet_line_ellipse() {
        let a = std::f64::consts::SQRT_2;
        let im = super::super::types::Implicit {
            f: std::rc::Rc::new(move |x, y| x * x / (a * a) + y * y - 1.0),
            name: "curve".into(),
        };
        let l = Line::line(v2(1.0, 0.0), v2(0.0, 1.87082867));
        let view = ((-2.6, 2.6), (-2.9, 2.8));
        let pts = generic_meet(
            &GeoObject::Implicit(im),
            &GeoObject::Line(l),
            view,
        )
        .unwrap();
        assert!(!pts.is_empty());
        assert!(pts.iter().any(|p| (p[0] - 0.5).abs() < 0.08));
    }

    #[test]
    fn generic_meet_graph_implicit() {
        let f = ScalarFunction {
            var: "x".into(),
            name: "f".into(),
            call: std::rc::Rc::new(|x| x * x),
        };
        let g = super::super::types::Graph {
            f,
            lo: None,
            hi: None,
            lo_open: false,
            hi_open: false,
        };
        let im = super::super::types::Implicit {
            f: std::rc::Rc::new(|x, y| x * x + y * y - 2.0),
            name: "curve".into(),
        };
        let view = ((-3.0, 3.0), (-3.0, 3.0));
        let pts = generic_meet(
            &GeoObject::Graph(g),
            &GeoObject::Implicit(im),
            view,
        )
        .unwrap();
        assert!(!pts.is_empty());
        let p = select_candidates(pts, MeetSelect {
            which: Some(Which::Right),
            ..Default::default()
        })
        .unwrap();
        assert!((p[0] - 1.0).abs() < 1e-2 && (p[1] - 1.0).abs() < 1e-2);
    }
}