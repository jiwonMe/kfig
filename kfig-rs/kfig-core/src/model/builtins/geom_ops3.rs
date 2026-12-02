use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::{
    add, cross3, generic_meet, implicit_of, linspace, norm, perp2, polyline_curve, scale, sub, unit,
    v2, Arc, Circle, GeoObject, Graph, Line, LineKind, Plane, Region, Solid, Sphere, View,
};

use crate::model::eval::Evaluator;
use crate::model::value::{collect_pts, value_point, Env, KwArg, Value};

fn gerr(s: impl Into<String>) -> KFigError {
    KFigError::geo(0, s)
}

pub fn sector(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let arc = super::geom_ops2::arc(ev, env, args, kw)?;
    if let Value::Arc(a) = arc {
        let o = a.circ.c.clone();
        let pts: Vec<_> = a.sample(96).unwrap_or_default();
        let mut pieces = vec![vec![o.clone()]];
        pieces.push(pts);
        pieces.push(vec![o]);
        return Ok(Value::Region(Region { pieces }));
    }
    Err(gerr("sector"))
}

pub fn perpline(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let l = match &args[0] {
        Value::Line(x) => x,
        _ => return Err(gerr("line")),
    };
    let p = args[1].as_point().ok_or_else(|| gerr("point"))?;
    if l.p.len() == 2 {
        let d = perp2(&l.d());
        return Ok(Value::Line(Line::new(p.clone(), add(p, &d), LineKind::Line)));
    }
    Err(gerr("perpline in 3D is ambiguous; use foot()"))
}

pub fn parline(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let l = match &args[0] {
        Value::Line(x) => x,
        _ => return Err(gerr("line")),
    };
    let p = args[1].as_point().ok_or_else(|| gerr("point"))?;
    Ok(Value::Line(Line::new(p.clone(), add(p, &l.d()), LineKind::Line)))
}

#[cfg(test)]
mod axes_tests {
    use super::*;
    use crate::model::value::KwArg;

    #[test]
    fn axis_pair_from_list() {
        let mut kw = HashMap::new();
        kw.insert(
            "x".into(),
            KwArg::Val(Value::List(vec![Value::Num(-2.6), Value::Num(2.6)])),
        );
        assert_eq!(axis_pair(&kw, "x").as_deref(), Some("-2.6,2.6"));
    }
}

#[cfg(test)]
mod bisector_tests {
    use super::*;
    use crate::geom::{line_line, LineKind};
    use crate::model::value::value_point;

    #[test]
    fn june_bisector_meet() {
        let o = vec![4.71963394, 0.99848202];
        let q = vec![7.90254796, 1.00863479];
        let b = vec![6.013851649079692, -0.5599024958177846];
        // bisector(O,Q,B): vertex Q; d = unit(O-Q) + unit(B-Q)
        let d = add(
            &unit(&sub(&o, &q)).unwrap(),
            &unit(&sub(&b, &q)).unwrap(),
        );
        let bis = Line::new(q.clone(), add(&q, &d), LineKind::Ray);
        let a = vec![3.4254162251930618, 2.556866526746799];
        let p = vec![6.74534863, 1.00494359];
        let lap = Line::new(a, p, LineKind::Line);
        let pts = line_line(&bis, &lap).unwrap();
        assert!((pts[0][0] - 7.24664941).abs() < 1e-3);
    }
}

pub fn bisector(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    // Python: B,A,C = pts; d = unit(B-A) + unit(C-A); ray from A (not re-normalized)
    let a = &p[1];
    let d = add(
        &unit(&sub(&p[0], a)).unwrap_or(v2(1.0, 0.0)),
        &unit(&sub(&p[2], a)).unwrap_or(v2(1.0, 0.0)),
    );
    Ok(Value::Line(Line::new(a.clone(), add(a, &d), LineKind::Ray)))
}

pub fn tangentline(_: &Evaluator, env: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let c = &args[0];
    let p = args[1].as_point().ok_or_else(|| gerr("point"))?;
    if let Value::Circle(c) = c {
        let d = perp2(&sub(p, &c.c));
        return Ok(Value::Line(Line::new(p.clone(), add(p, &d), LineKind::Line)));
    }
    let obj = c.as_object().ok_or_else(|| gerr("circle"))?;
    let f = implicit_of(&obj).map_err(|e| gerr(e.to_string()))?;
    let e = 1e-6;
    let gx = (f(&add(p, &v2(e, 0.0))) - f(&sub(p, &v2(e, 0.0)))) / (2.0 * e);
    let gy = (f(&add(p, &v2(0.0, e))) - f(&sub(p, &v2(0.0, e)))) / (2.0 * e);
    let d = perp2(&v2(gx, gy));
    let _ = env;
    Ok(Value::Line(Line::new(p.clone(), add(p, &d), LineKind::Line)))
}

pub fn tangentpoint(_: &Evaluator, _: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let p = args[0].as_point().ok_or_else(|| gerr("point"))?;
    let c = match &args[1] {
        Value::Circle(x) => x,
        _ => return Err(gerr("circle")),
    };
    let d = norm(&sub(p, &c.c));
    if d <= c.r {
        return Err(gerr("point inside circle has no tangent"));
    }
    let t = (c.r / d).acos();
    let base = sub(p, &c.c)[1].atan2(sub(p, &c.c)[0]);
    let cands = [1.0_f64, -1.0]
        .map(|s| add(&c.c, &scale(&v2((base + s * t).cos(), (base + s * t).sin()), c.r)));
    Ok(value_point(cands[0].clone()))
}

pub fn plane(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    if let Value::Circle(c) = &args[0] {
        if let Some(n) = &c.n {
            return Ok(Value::Plane(Plane { p: c.c.clone(), n: n.clone() }));
        }
    }
    let p = collect_pts(args);
    Ok(Value::Plane(Plane {
        p: p[0].clone(),
        n: cross3(&sub(&p[1], &p[0]), &sub(&p[2], &p[0])),
    }))
}

pub fn graph(_: &Evaluator, _: &Env, _: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    Err(gerr("graph: use lazy parser path"))
}

fn axis_pair(kw: &HashMap<String, KwArg>, key: &str) -> Option<String> {
    let KwArg::Val(v) = kw.get(key)? else {
        return None;
    };
    let nums: Vec<f64> = match v {
        Value::Array(a) => a.clone(),
        Value::List(items) => items.iter().filter_map(|x| x.as_f64()).collect(),
        Value::Point(p) => p.clone(),
        _ => return None,
    };
    (nums.len() >= 2).then(|| format!("{},{}", nums[0], nums[1]))
}

pub fn axes(_: &Evaluator, _: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let _ = args;
    let mut data = HashMap::new();
    for key in ["x", "y", "z"] {
        if let Some(s) = axis_pair(kw, key) {
            data.insert(key.into(), s);
        }
    }
    if let Some(KwArg::Val(Value::Num(r))) = kw.get("ratio") {
        data.insert("ratio".into(), r.to_string());
    }
    Ok(Value::Misc(crate::geom::Misc {
        kind: "axes".into(),
        data,
    }))
}

pub fn grid(_: &Evaluator, _: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let nx = args.first().and_then(|v| v.as_f64()).unwrap_or(1.0) as i32;
    let ny = args.get(1).and_then(|v| v.as_f64()).unwrap_or(1.0) as i32;
    let step = kw
        .get("step")
        .and_then(|k| match k {
            KwArg::Val(v) => v.as_f64(),
            _ => None,
        })
        .or_else(|| args.get(2).and_then(|v| v.as_f64()))
        .unwrap_or(1.0);
    let mut data = HashMap::new();
    data.insert("nx".into(), nx.to_string());
    data.insert("ny".into(), ny.to_string());
    data.insert("step".into(), step.to_string());
    Ok(Value::Misc(crate::geom::Misc {
        kind: "grid".into(),
        data,
    }))
}

pub fn node(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let g = args.first().ok_or_else(|| KFigError::new(0, "node needs grid"))?;
    let step = match g {
        Value::Misc(m) => m
            .data
            .get("step")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0),
        _ => 1.0,
    };
    let i = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let j = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0);
    Ok(value_point(v2(i * step, j * step)))
}

pub fn roundtable(_: &Evaluator, _: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let n = args
        .first()
        .and_then(|v| v.as_f64())
        .unwrap_or(6.0) as i32;
    let r = kw
        .get("r")
        .and_then(|k| match k {
            KwArg::Val(v) => v.as_f64(),
            _ => None,
        })
        .or_else(|| args.get(1).and_then(|v| v.as_f64()))
        .unwrap_or(2.0);
    let seats = kw
        .get("seats")
        .and_then(|k| match k {
            KwArg::Sign(s) => Some(s.clone()),
            KwArg::Val(Value::Str(s)) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "gray".into());
    Ok(Value::Misc(crate::geom::Misc {
        kind: "roundtable".into(),
        data: HashMap::from([
            ("n".into(), n.to_string()),
            ("r".into(), r.to_string()),
            ("seats".into(), seats),
        ]),
    }))
}

pub fn solid(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    Ok(Value::Solid(Solid {
        verts: collect_pts(args),
        kind: "hull".into(),
        extra: HashMap::new(),
    }))
}

pub fn cube(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    solid(ev, env, args, kw)
}
pub fn cuboid(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    cube(ev, env, args, kw)
}

pub fn sphere(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let o = args[0].as_point().ok_or_else(|| gerr("point"))?;
    let r = if args[1].is_point() {
        norm(&sub(args[1].as_point().unwrap(), o))
    } else {
        args[1].as_f64().unwrap_or(1.0)
    };
    Ok(Value::Sphere(Sphere { c: o.clone(), r }))
}

fn kw_str(kw: &HashMap<String, KwArg>, key: &str) -> Option<String> {
    match kw.get(key)? {
        KwArg::Val(Value::Str(s)) => Some(s.clone()),
        KwArg::Sign(s) => Some(s.clone()),
        _ => None,
    }
}

fn kw_list_nums(kw: &HashMap<String, KwArg>, key: &str) -> Vec<f64> {
    let Some(k) = kw.get(key) else {
        return vec![];
    };
    match k {
        KwArg::Val(Value::List(items)) => items.iter().filter_map(|v| v.as_f64()).collect(),
        KwArg::Val(Value::Array(a)) => a.clone(),
        _ => vec![],
    }
}

pub fn crosssection(
    _: &Evaluator,
    env: &Env,
    args: &[Value],
    kw: &HashMap<String, KwArg>,
) -> Result<Value, KFigError> {
    let fname = match &args[0] {
        Value::Graph(g) => {
            let n = g.f.name.clone();
            if n.is_empty() {
                "f".into()
            } else {
                n
            }
        }
        Value::UserFn(uf) => uf.name.clone(),
        Value::Str(s) => s.clone(),
        _ => return Err(gerr("crosssection(f, a, b): f must be a defined function")),
    };
    match env.get(&fname) {
        Some(Value::Graph(_)) | Some(Value::UserFn(_)) => {}
        _ => return Err(gerr("crosssection(f, a, b): f must be a defined function")),
    }
    let a = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let b = args.get(2).and_then(|v| v.as_f64()).unwrap_or(1.0);
    let shape = kw_str(kw, "shape").unwrap_or_else(|| "square".into());
    let at: String = kw_list_nums(kw, "at")
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let height = kw
        .get("height")
        .and_then(|k| match k {
            KwArg::Val(v) => v.as_f64().map(|x| x.to_string()),
            _ => None,
        });
    let lines = kw
        .get("lines")
        .map(|k| match k {
            KwArg::Val(Value::Bool(b)) => *b,
            _ => true,
        })
        .unwrap_or(true);
    let mut data = HashMap::new();
    data.insert("f".into(), fname);
    data.insert("a".into(), a.to_string());
    data.insert("b".into(), b.to_string());
    data.insert("shape".into(), shape.to_string());
    if !at.is_empty() {
        data.insert("at".into(), at);
    }
    if let Some(h) = height {
        data.insert("height".into(), h);
    }
    data.insert("lines".into(), if lines { "true" } else { "false" }.into());
    Ok(Value::Misc(crate::geom::Misc {
        kind: "xsec".into(),
        data,
    }))
}

pub fn section(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let (pl, sp) = match (&args[0], &args[1]) {
        (Value::Plane(p), Value::Sphere(s)) => (p, s),
        (Value::Sphere(s), Value::Plane(p)) => (p, s),
        _ => return Err(gerr("section(plane, sphere)")),
    };
    let n = unit(&pl.n).map_err(|e| gerr(e.to_string()))?;
    let d = crate::geom::dot(&sub(&sp.c, &pl.p), &n);
    let c = sub(&sp.c, &scale(&n, d));
    if d.abs() >= sp.r {
        return Err(gerr("the plane does not cut the sphere"));
    }
    let r = (sp.r * sp.r - d * d).sqrt();
    Ok(Value::Circle(Circle::new(c, r, Some(n))))
}

pub fn cylinder(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let o1 = args[0].as_point().ok_or_else(|| gerr("point"))?;
    let o2 = args[1].as_point().ok_or_else(|| gerr("point"))?;
    let r = args[2].as_f64().unwrap_or(1.0);
    let axis = sub(o2, o1);
    let c1 = Circle::new(o1.clone(), r, Some(axis.clone()));
    let c2 = Circle::new(o2.clone(), r, Some(axis));
    let mut extra = HashMap::new();
    extra.insert("c1".into(), c1);
    extra.insert("c2".into(), c2);
    Ok(Value::Solid(Solid {
        verts: vec![],
        kind: "cylinder".into(),
        extra,
    }))
}

pub fn bottom(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let Value::Solid(s) = &args[0] else {
        return Err(gerr("bottom(cylinder)"));
    };
    s.extra
        .get("c1")
        .cloned()
        .map(Value::Circle)
        .ok_or_else(|| gerr("bottom"))
}
pub fn top(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let Value::Solid(s) = &args[0] else {
        return Err(gerr("top(cylinder)"));
    };
    s.extra
        .get("c2")
        .cloned()
        .map(Value::Circle)
        .ok_or_else(|| gerr("top"))
}

pub fn region(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    let mut out = Vec::new();
    for p in args {
        match p {
            Value::Point(pt) => out.push(vec![pt.clone()]),
            Value::Arc(a) => out.push(a.sample(96).unwrap_or_default()),
            Value::List(items) => {
                let pts: Vec<_> = items.iter().filter_map(|v| v.as_point().cloned()).collect();
                out.push(pts);
            }
            Value::Polygon(pg) => out.push(pg.pts.clone()),
            Value::Line(l) => out.push(vec![l.p.clone(), l.q.clone()]),
            _ => return Err(gerr("region(...) pieces must be points, arcs or along(curve, P, Q)")),
        }
    }
    Ok(Value::Region(Region { pieces: out }))
}

fn between_val(ev: &Evaluator, h: &Value, x: f64) -> Result<f64, KFigError> {
    match h {
        Value::Graph(Graph { f, .. }) => Ok(f.eval(x)),
        Value::UserFn(uf) => Ok(ev.user_scalar(uf, x)),
        Value::Num(n) => Ok(*n),
        _ => Err(gerr("between(f, g, a, b): f and g must be functions or numbers")),
    }
}

pub fn between(ev: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    if args.len() < 4 {
        return Err(gerr("between(f, g, a, b)"));
    }
    let a = args[2].as_f64().ok_or_else(|| gerr("between: expected number"))?;
    let b = args[3].as_f64().ok_or_else(|| gerr("between: expected number"))?;
    let xs = linspace(a, b, 160);
    let mut top = Vec::with_capacity(xs.len());
    let mut bot = Vec::with_capacity(xs.len());
    for x in &xs {
        let y = between_val(ev, &args[0], *x)?;
        top.push(vec![*x, y]);
    }
    for x in xs.iter().rev() {
        let y = between_val(ev, &args[1], *x)?;
        bot.push(vec![*x, y]);
    }
    Ok(Value::Region(Region {
        pieces: vec![top, bot],
    }))
}


pub fn regular(_: &Evaluator, _: &Env, args: &[Value], _: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    Ok(Value::Polygon(Polygon {
        pts: collect_pts(args),
        names: vec![],
    }))
}

pub fn square(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    regular(ev, env, args, kw)
}

pub fn rectangle(ev: &Evaluator, env: &Env, args: &[Value], kw: &HashMap<String, KwArg>) -> Result<Value, KFigError> {
    regular(ev, env, args, kw)
}

use crate::geom::Polygon;