use crate::error::KFigError;
use crate::geom::{
    linspace, norm, polyline_curve, sub, v2, Arc as GeoArc, GeoObject, Graph, Point,
};

use crate::model::eval::Evaluator;
use crate::model::value::{value_point, Env, Value};

fn gerr(m: impl Into<String>) -> KFigError {
    KFigError::geo(0, m)
}

fn pt(v: &Value) -> Result<&Point, KFigError> {
    v.as_point().ok_or_else(|| KFigError::new(0, "expected point"))
}

fn arc_param(a: &GeoArc, p: &Point) -> f64 {
    let mut t = a.circ.angle_of(p).unwrap_or(0.0);
    while t < a.t0 - 1e-9 {
        t += 2.0 * std::f64::consts::PI;
    }
    while t > a.t0 + 2.0 * std::f64::consts::PI {
        t -= 2.0 * std::f64::consts::PI;
    }
    let wrap = 2.0 * std::f64::consts::PI - (a.t1 - a.t0);
    if t <= a.t1 + wrap / 2.0 {
        t.min(a.t1)
    } else {
        a.t0
    }
}

fn piece_arc(a: &GeoArc, p: &Point, q: &Point) -> Result<Vec<Point>, KFigError> {
    let tp = arc_param(a, p);
    let tq = arc_param(a, q);
    let ts = linspace(tp, tq, 96);
    ts.into_iter()
        .map(|t| a.circ.at(t))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| gerr(e.to_string()))
}

fn piece_graph(g: &Graph, p: &Point, q: &Point) -> Vec<Point> {
    let xs = linspace(p[0], q[0], 160);
    xs.into_iter()
        .map(|x| v2(x, g.f.eval(x)))
        .collect()
}

fn piece_polyline(ev: &Evaluator, env: &Env, obj: &GeoObject, p: &Point, q: &Point) -> Result<Vec<Point>, KFigError> {
    let view = ev.panel.view_for(env);
    let pls = polyline_curve(obj, view, 600).map_err(|e| gerr(e.to_string()))?;
    let mut best: Option<(f64, usize, usize, Vec<Point>)> = None;
    for pl in pls {
        let i = pl
            .iter()
            .enumerate()
            .min_by(|a, b| {
                norm(&sub(&a.1, p))
                    .partial_cmp(&norm(&sub(&b.1, p)))
                    .unwrap()
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        let j = pl
            .iter()
            .enumerate()
            .min_by(|a, b| {
                norm(&sub(&a.1, q))
                    .partial_cmp(&norm(&sub(&b.1, q)))
                    .unwrap()
            })
            .map(|(j, _)| j)
            .unwrap_or(0);
        let err = norm(&sub(&pl[i], p)) + norm(&sub(&pl[j], q));
        if best.as_ref().map(|b| err < b.0).unwrap_or(true) {
            best = Some((err, i, j, pl));
        }
    }
    let (_, i, j, pl) = best.ok_or_else(|| gerr("piece: no polyline"))?;
    let mut seg: Vec<Point> = if i <= j {
        pl[i..=j].to_vec()
    } else {
        pl[j..=i].iter().rev().cloned().collect()
    };
    let mut out = vec![p.clone()];
    out.append(&mut seg);
    out.push(q.clone());
    Ok(out)
}

pub fn piece(ev: &Evaluator, env: &Env, args: &[Value]) -> Result<Value, KFigError> {
    if args.len() < 3 {
        return Err(gerr("piece(curve, P, Q)"));
    }
    let p = pt(&args[1])?;
    let q = pt(&args[2])?;
    let pts = match &args[0] {
        Value::Graph(g) => piece_graph(g, p, q),
        Value::Circle(c) => {
            let arc = GeoArc {
                circ: c.clone(),
                t0: 0.0,
                t1: 2.0 * std::f64::consts::PI,
            };
            piece_arc(&arc, p, q)?
        }
        Value::Arc(a) => piece_arc(a, p, q)?,
        Value::Line(l) => vec![l.p.clone(), l.q.clone()],
        other => {
            let obj = other.as_object().ok_or_else(|| gerr("piece: bad curve"))?;
            piece_polyline(ev, env, &obj, p, q)?
        }
    };
    Ok(Value::List(pts.iter().map(|x| value_point(x.clone())).collect()))
}