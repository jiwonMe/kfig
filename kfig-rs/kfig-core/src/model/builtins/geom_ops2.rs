use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::{
    self, add, circle_circle, generic_meet, graph_graph_min_gap, line_circle, line_line, line_plane,
    meet_graph_graph,
    mid, norm, on_object_residual, perp2, rotate2, scale, select_candidates, sub, unit, v2, Arc,
    Circle, GeoObject, Graph, Line, LineKind, Plane, Point, MeetSelect, Which,
};

use crate::model::eval::Evaluator;
use crate::model::util::sigmoid;
use crate::model::value::{collect_pts, value_point, Env, KwArg, Value};

fn gerr(m: impl Into<String>) -> KFigError {
    KFigError::geo(0, m)
}

fn pt(v: &Value) -> Result<&Point, KFigError> {
    v.as_point().ok_or_else(|| KFigError::new(0, "expected point"))
}

fn num(v: &Value) -> Result<f64, KFigError> {
    v.as_f64().ok_or_else(|| KFigError::new(0, "expected number"))
}

pub fn arc(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let o = &args[0];
    let a = pt(&args[1])?;
    let b = pt(&args[2])?;
    let c = match o {
        Value::Circle(c) => c.clone(),
        _ => Circle::new(pt(o)?.clone(), norm(&sub(a, pt(o)?)), None),
    };
    let mut t0 = c.angle_of(a).map_err(|e| gerr(e.to_string()))?;
    let mut t1 = c.angle_of(b).map_err(|e| gerr(e.to_string()))?;
    while t1 <= t0 + 1e-12 {
        t1 += 2.0 * std::f64::consts::PI;
    }
    Ok(Value::Arc(Arc {
        circ: c,
        t0,
        t1,
    }))
}

pub fn semicircle(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    let o = mid(&p[0], &p[1]);
    let c = Circle::new(o.clone(), norm(&sub(&p[1], &o)), None);
    let t0 = c.angle_of(&p[1]).map_err(|e| gerr(e.to_string()))?;
    Ok(Value::Arc(Arc {
        circ: c,
        t0,
        t1: t0 + std::f64::consts::PI,
    }))
}

pub fn meet(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let a = &args[0];
    let b = &args[1];
    let view = ev.panel.view_for(env);
    let (mut ca, mut cb) = (a, b);
    if matches!(a, Value::Circle(_)) && matches!(b, Value::Line(_)) {
        std::mem::swap(&mut ca, &mut cb);
    }
    if matches!(a, Value::Arc(_)) && matches!(b, Value::Line(_)) {
        std::mem::swap(&mut ca, &mut cb);
    }
    let mut cands = match (ca, cb) {
        (Value::Line(l1), Value::Line(l2)) => line_line(l1, l2).map_err(|e| gerr(e.to_string()))?,
        (Value::Line(l), Value::Circle(c)) if l.p.len() == 2 => {
            line_circle(l, c).map_err(|e| gerr(e.to_string()))?
        }
        (Value::Line(l), Value::Arc(a)) => line_circle(l, &a.circ).map_err(|e| gerr(e.to_string()))?,
        (Value::Circle(c1), Value::Circle(c2)) if c1.c.len() == 2 => {
            circle_circle(c1, c2).map_err(|e| gerr(e.to_string()))?
        }
        (Value::Line(l), Value::Plane(p)) => {
            line_plane(l, &p.p, &p.n).map_err(|e| gerr(e.to_string()))?
        }
        (Value::Graph(g1), Value::Graph(g2)) => {
            let mut v = meet_graph_graph(g1, g2, view).unwrap_or_default();
            let gap = graph_graph_min_gap(g1, g2, view);
            let near = gap < 0.05 * (1.0 + g1.f.eval(0.0).abs() + g2.f.eval(0.0).abs()).max(1.0);
            if v.is_empty() && near {
                let ga = GeoObject::Graph(g1.clone());
                let gb = GeoObject::Graph(g2.clone());
                v = generic_meet(&ga, &gb, view).map_err(|e| gerr(e.to_string()))?;
            }
            v
        }
        _ => {
            let (mut ca, mut cb) = (a, b);
            if matches!(ca, Value::Line(_)) && !matches!(cb, Value::Line(_)) {
                std::mem::swap(&mut ca, &mut cb);
            }
            let ga = ca.as_object().ok_or_else(|| gerr("meet needs objects"))?;
            let gb = cb.as_object().ok_or_else(|| gerr("meet needs objects"))?;
            generic_meet(&ga, &gb, view).map_err(|e| gerr(e.to_string()))?
        }
    };
    cands.retain(|p| keep(p, a) && keep(p, b));
    if cands.is_empty()
        && matches!((a, b), (Value::Line(l1), Value::Line(l2)) if l1.kind != LineKind::Line && l2.kind != LineKind::Line)
    {
        if let (Value::Line(l1), Value::Line(l2)) = (a, b) {
            if let Ok(mut pts) = line_line(l1, l2) {
                if let Some(p) = pts.pop() {
                    cands.push(p);
                }
            }
        }
    }
    if cands.is_empty() {
        return Err(gerr("the two objects do not meet"));
    }
    let sel = parse_sel(kw, env)?;
    let _ = cands.len();
    let p = select_candidates(cands, sel).map_err(|e| gerr(e.to_string()))?;
    Ok(value_point(p))
}

fn keep(p: &Point, o: &Value) -> bool {
    match o {
        Value::Line(l) if l.kind != LineKind::Line => {
            let t = l.param(p);
            t >= -1e-5 && (l.kind == LineKind::Ray || t <= 1.0 + 1e-5)
        }
        Value::Arc(a) => on_arc(p, a),
        Value::Graph(g) => {
            (g.lo.is_none() || p[0] >= g.lo.unwrap() - 1e-9)
                && (g.hi.is_none() || p[0] <= g.hi.unwrap() + 1e-9)
        }
        _ => true,
    }
}

fn on_arc(p: &Point, a: &Arc) -> bool {
    on_object_residual(p, &GeoObject::Arc(a.clone()))
        .map(|r| r[1] < 1e-7)
        .unwrap_or(false)
}

fn parse_sel<'a>(
    kw: &'a HashMap<String, KwArg>,
    env: &'a Env,
) -> Result<MeetSelect<'a>, KFigError> {
    let mut sel = MeetSelect::default();
    for (k, v) in kw {
        match k.as_str() {
            "which" => {
                let s = match v {
                    KwArg::Sign(s) => s.as_str(),
                    KwArg::Val(Value::Str(s)) => s.as_str(),
                    _ => "",
                };
                sel.which = Some(match s {
                    "left" => Which::Left,
                    "right" => Which::Right,
                    "bottom" | "lower" => Which::Bottom,
                    "top" | "upper" => Which::Top,
                    "first" => Which::First,
                    "second" => Which::Second,
                    _ => Which::Left,
                });
            }
            "other" | "near" => {
                let p = match v {
                    KwArg::Val(x) => x.as_point().map(|p| p as &'a [f64]),
                    _ => None,
                };
                if k == "other" {
                    sel.other = p;
                } else {
                    sel.near = p;
                }
            }
            "index" => {
                if let KwArg::Val(Value::Num(n)) = v {
                    sel.index = Some(*n as usize);
                }
            }
            _ => {}
        }
    }
    let _ = env;
    Ok(sel)
}

pub fn _onpar(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let x = &args[0];
    let u = num(&args[1])?;
    match x {
        Value::Circle(c) => c.at(u).map(value_point).map_err(|e| gerr(e.to_string())),
        Value::Arc(a) => {
            let t = a.t0 + (a.t1 - a.t0) * sigmoid(u);
            a.circ.at(t).map(value_point).map_err(|e| gerr(e.to_string()))
        }
        Value::Line(l) => {
            let d = l.d();
            let p = match l.kind {
                LineKind::Segment | LineKind::Vector => add(&l.p, &scale(&d, sigmoid(u))),
                LineKind::Ray => {
                    add(&l.p, &scale(&d, (1.0 + u.min(60.0).exp()).ln_1p()))
                }
                LineKind::Line => add(&l.p, &scale(&d, u)),
            };
            Ok(value_point(p))
        }
        Value::Graph(g) => {
            let lo = g.lo.unwrap_or(-1e3);
            let hi = g.hi.unwrap_or(1e3);
            let x = if g.lo.is_some() && g.hi.is_some() {
                lo + (hi - lo) * sigmoid(u)
            } else {
                u
            };
            Ok(value_point(v2(x, g.f.eval(x))))
        }
        _ => Err(gerr("internal: _onpar on unsupported object")),
    }
}

pub fn _regvert(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let a = pt(&args[0])?;
    let b = pt(&args[1])?;
    let k = num(&args[2])? as usize;
    let n = num(&args[3])?;
    let mut p = vec![a.clone(), b.clone()];
    let ext = 2.0 * std::f64::consts::PI / n;
    for i in 2..=k {
        let d = sub(&p[i - 1], &p[i - 2]);
        p.push(add(&p[i - 1], &rotate2(&d, &v2(0.0, 0.0), ext)));
    }
    Ok(value_point(p[k].clone()))
}

pub fn _rectvert(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let a = pt(&args[0])?;
    let b = pt(&args[1])?;
    let h = num(&args[2])?;
    let which = num(&args[3])? as i32;
    let d = scale(&perp2(&unit(&sub(b, a)).unwrap_or(v2(0.0, 1.0))), h);
    if which == 2 {
        Ok(value_point(add(b, &d)))
    } else {
        Ok(value_point(add(a, &d)))
    }
}