use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::{
    self, add, along as geo_along, circle_three_points, circumcenter as geo_circumcenter,
    divide as geo_divide, foot_plane, incenter as geo_incenter, inradius, norm, reflect_point_line,
    reflect_point_point, rotate2, scale, sub, unit, v2, Arc, Circle, Line, LineKind, Point, Polygon,
};

use crate::model::eval::Evaluator;
use crate::model::value::{collect_pts, is_num, value_point, Env, KwArg, Value};

fn gerr(m: impl Into<String>) -> KFigError {
    KFigError::geo(0, m)
}

fn pt(v: &Value) -> Result<&Point, KFigError> {
    v.as_point()
        .ok_or_else(|| KFigError::new(0, "expected point"))
}

fn num(v: &Value) -> Result<f64, KFigError> {
    v.as_f64().ok_or_else(|| KFigError::new(0, "expected number"))
}


fn two_pts(args: &[Value]) -> Result<(Point, Point), KFigError> {
    let p = collect_pts(args);
    if p.len() < 2 {
        return Err(KFigError::new(0, "needs two points"));
    }
    Ok((p[0].clone(), p[1].clone()))
}

pub fn segment(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let (a, b) = two_pts(args)?;
    Ok(Value::Line(Line::new(a, b, LineKind::Segment)))
}

pub fn line(ev: &Evaluator, env: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    if p.len() == 1 {
        if let Value::Line(l) = &args[0] {
            return Ok(Value::Line(Line::new(l.p.clone(), l.q.clone(), LineKind::Line)));
        }
    }
    let _ = (ev, env);
    let (a, b) = two_pts(args)?;
    Ok(Value::Line(Line::new(a, b, LineKind::Line)))
}

pub fn ray(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let (a, b) = two_pts(args)?;
    Ok(Value::Line(Line::new(a, b, LineKind::Ray)))
}

pub fn vector(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let (a, b) = two_pts(args)?;
    Ok(Value::Line(Line::new(a, b, LineKind::Vector)))
}

pub fn polygon(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    Ok(Value::Polygon(Polygon {
        pts: collect_pts(args),
        names: vec![],
    }))
}

pub fn mid(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    if args.len() == 1 {
        if let Value::Line(l) = &args[0] {
            return Ok(value_point(geom::mid(&l.p, &l.q)));
        }
    }
    let p = collect_pts(args);
    Ok(value_point(geom::mid(&p[0], &p[1])))
}

pub fn divide(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let a = pt(&args[0])?;
    let b = pt(&args[1])?;
    let m = num(&args[2])?;
    let n = num(&args[3])?;
    Ok(value_point(geo_divide(a, b, m, n)))
}

pub fn along(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let a = pt(&args[0])?;
    let b = pt(&args[1])?;
    let d = num(&args[2])?;
    geo_along(a, b, d).map(value_point).map_err(|e| gerr(e.to_string()))
}

pub fn polar(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let c = pt(&args[0])?;
    let r = num(&args[1])?;
    let t = num(&args[2])?;
    Ok(value_point(add(c, &v2(r * t.cos(), r * t.sin()))))
}

pub fn rotate(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = pt(&args[0])?;
    let c = pt(&args[1])?;
    let t = num(&args[2])?;
    Ok(value_point(rotate2(p, c, t)))
}

pub fn reflect(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = pt(&args[0])?;
    match &args[1] {
        Value::Point(x) => Ok(value_point(reflect_point_point(p, x))),
        Value::Line(l) => reflect_point_line(p, l)
            .map(value_point)
            .map_err(|e| gerr(e.to_string())),
        _ => Err(gerr("reflect(P, point|line)")),
    }
}

pub fn foot(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = pt(&args[0])?;
    match &args[1] {
        Value::Line(l) => l.foot(p).map(value_point).map_err(|e| gerr(e.to_string())),
        Value::Plane(pl) => foot_plane(p, &pl.p, &pl.n)
            .map(value_point)
            .map_err(|e| gerr(e.to_string())),
        _ => Err(gerr("foot(P, line|plane)")),
    }
}

pub fn center(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    match &args[0] {
        Value::Circle(c) => Ok(value_point(c.c.clone())),
        Value::Arc(a) => Ok(value_point(a.circ.c.clone())),
        _ => Err(gerr("center(circle)")),
    }
}

pub fn circumcenter(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    geo_circumcenter(&p[0], &p[1], &p[2])
        .map(value_point)
        .map_err(|e| gerr(e.to_string()))
}

pub fn incenter(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    geo_incenter(&p[0], &p[1], &p[2])
        .map(value_point)
        .map_err(|e| gerr(e.to_string()))
}

pub fn centroid(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    Ok(value_point(geom::centroid(&collect_pts(args))))
}

pub fn circle(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let _ = (ev, env);
    let mut a: Vec<Value> = args.to_vec();
    if a.len() == 1 {
        if let Value::PointSeq(ps) = &a[0] {
            a = ps.iter().cloned().map(value_point).collect();
        }
    }
    let normal = kw.get("normal").and_then(|k| match k {
        KwArg::Val(Value::Array(v)) => Some(v.clone()),
        KwArg::Val(Value::Point(p)) => Some(p.clone()),
        _ => None,
    });
    if a.len() == 2 && a[0].is_point() && is_num(&a[1]) {
        return Ok(Value::Circle(Circle::new(
            pt(&a[0])?.clone(),
            num(&a[1])?,
            normal,
        )));
    }
    if a.len() == 2 && a[0].is_point() && a[1].is_point() {
        let p0 = pt(&a[0])?;
        let p1 = pt(&a[1])?;
        return Ok(Value::Circle(Circle::new(
            p0.clone(),
            norm(&sub(p1, p0)),
            normal,
        )));
    }
    if a.len() == 3 && a.iter().all(|x| x.is_point()) {
        let c = circle_three_points(
            pt(&a[0])?.clone(),
            pt(&a[1])?.clone(),
            pt(&a[2])?.clone(),
        )
        .map_err(|e| gerr(e.to_string()))?;
        return Ok(Value::Circle(c));
    }
    Err(gerr("circle(O, r) | circle(O, A) | circle(A, B, C)"))
}

pub fn incircle(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    let c = geo_incenter(&p[0], &p[1], &p[2]).map_err(|e| gerr(e.to_string()))?;
    let n = if p[0].len() == 3 {
        Some(geom::cross3(&sub(&p[1], &p[0]), &sub(&p[2], &p[0])))
    } else {
        None
    };
    Ok(Value::Circle(Circle::new(c, inradius(&p[0], &p[1], &p[2]), n)))
}