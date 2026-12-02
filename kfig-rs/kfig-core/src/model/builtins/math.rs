use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::{angle_at, cross2, dot, norm, sub, unit, Line, Point};

use super::super::eval::Evaluator;
use super::super::value::{collect_pts, is_num, value_point, Env, KwArg, Value};

pub const NAMES: &[&str] = &[
    "sqrt", "sin", "cos", "tan", "sec", "exp", "ln", "abs", "asin", "acos", "atan", "log", "min",
    "max", "piecewise", "case", "and", "angle", "x", "y", "z", "dist", "length", "radius", "area",
    "slope",
];

pub fn dispatch(
    name: &str,
    ev: &Evaluator,
    env: &Env,
    args: &[Value],
    kw: &HashMap<String, KwArg>,
) -> Result<Value, KFigError> {
    let _ = (env, kw);
    match name {
        "sqrt" => unary(args, f64::sqrt),
        "sin" => unary(args, f64::sin),
        "cos" => unary(args, f64::cos),
        "tan" => unary(args, f64::tan),
        "sec" => unary(args, |x| 1.0 / x.cos()),
        "exp" => unary(args, f64::exp),
        "ln" => unary(args, f64::ln),
        "abs" => unary(args, f64::abs),
        "asin" => unary(args, f64::asin),
        "acos" => unary(args, f64::acos),
        "atan" => unary(args, f64::atan),
        "log" => log_b(args),
        "min" => nary(args, |v| v.iter().copied().fold(f64::INFINITY, f64::min)),
        "max" => nary(args, |v| v.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        "case" => {
            if args.len() == 2 {
                Ok(Value::Tuple(vec![args[0].clone(), args[1].clone()]))
            } else {
                Err(KFigError::new(0, "case"))
            }
        }
        "and" => {
            let a = bool_val(&args[0])?;
            let b = bool_val(&args[1])?;
            Ok(Value::Bool(a && b))
        }
        "piecewise" => piecewise(ev, env, args),
        "angle" => angle(ev, env, args),
        "x" => coord(args, 0),
        "y" => coord(args, 1),
        "z" => coord(args, 2),
        "dist" => dist(args),
        "length" => length(args),
        "radius" => radius(args),
        "area" => area(args),
        "slope" => slope(args),
        _ => Err(KFigError::new(0, format!("math {name}"))),
    }
}

fn num(v: &Value) -> Result<f64, KFigError> {
    v.as_f64().ok_or_else(|| KFigError::new(0, "expected number"))
}

fn unary(args: &[Value], f: fn(f64) -> f64) -> Result<Value, KFigError> {
    Ok(Value::Num(f(num(&args[0])?)))
}

fn nary(args: &[Value], f: fn(&[f64]) -> f64) -> Result<Value, KFigError> {
    let v: Result<Vec<_>, _> = args.iter().map(num).collect();
    Ok(Value::Num(f(&v?)))
}

fn log_b(args: &[Value]) -> Result<Value, KFigError> {
    let a = num(&args[0])?;
    if args.len() == 1 {
        return Ok(Value::Num(a.log10()));
    }
    let b = num(&args[1])?;
    Ok(Value::Num(b.ln() / a.ln()))
}

fn bool_val(v: &Value) -> Result<bool, KFigError> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::Num(n) => Ok(*n != 0.0),
        _ => Err(KFigError::new(0, "expected bool")),
    }
}

fn piecewise(ev: &Evaluator, env: &Env, args: &[Value]) -> Result<Value, KFigError> {
    for pair in args {
        if let Value::Tuple(items) = pair {
            if items.len() == 2 {
                let cond = match &items[0] {
                    Value::Bool(true) => true,
                    Value::Str(s) if s == "else" => true,
                    c => bool_val(c).unwrap_or(false),
                };
                if cond {
                    return ev.ev(
                        match &items[1] {
                            Value::Num(n) => return Ok(Value::Num(*n)),
                            _ => {
                                if let Value::Tuple(_) = items[1] {
                                    return Ok(items[1].clone());
                                }
                                return Ok(items[1].clone());
                            }
                        },
                        env,
                    );
                }
            }
        }
    }
    Ok(Value::Num(f64::NAN))
}

fn angle(_: &Evaluator, _: &Env, args: &[Value]) -> Result<Value, KFigError> {
    let p = collect_pts(args);
    if p.len() == 2 {
        if let (Value::Line(l1), Value::Line(l2)) = (&args[0], &args[1]) {
            let d1 = unit(&l1.d()).map_err(|e| KFigError::new(0, e.to_string()))?;
            let d2 = unit(&l2.d()).map_err(|e| KFigError::new(0, e.to_string()))?;
            let cs = (d1[0] * d2[0] + d1[1] * d2[1]).abs().clamp(0.0, 1.0);
            return Ok(Value::Num(cs.acos()));
        }
    }
    if p.len() != 3 {
        return Err(KFigError::new(
            0,
            "angle needs three points: angle(B, A, C) is the angle at A",
        ));
    }
    angle_at(&p[0], &p[1], &p[2])
        .map(Value::Num)
        .map_err(|e| KFigError::new(0, e.to_string()))
}

fn coord(args: &[Value], i: usize) -> Result<Value, KFigError> {
    let p = args[0].as_point().ok_or_else(|| KFigError::new(0, "point"))?;
    Ok(Value::Num(p.get(i).copied().unwrap_or(f64::NAN)))
}

fn dist(args: &[Value]) -> Result<Value, KFigError> {
    let p = args[0].as_point().ok_or_else(|| KFigError::new(0, "point"))?;
    match &args[1] {
        Value::Point(q) => Ok(Value::Num(norm(&sub(p, q)))),
        Value::Line(l) => Ok(Value::Num(l.dist(p).unwrap_or(f64::NAN).abs())),
        Value::Plane(pl) => Ok(Value::Num(
            dot(&sub(p, &pl.p), &unit(&pl.n).unwrap_or_default()).abs(),
        )),
        Value::Circle(c) => Ok(Value::Num((norm(&sub(p, &c.c)) - c.r).abs())),
        Value::Sphere(s) => Ok(Value::Num((norm(&sub(p, &s.c)) - s.r).abs())),
        _ => Err(KFigError::new(0, "dist(P, point|line|plane|circle|sphere)")),
    }
}

fn length(args: &[Value]) -> Result<Value, KFigError> {
    if args.len() == 1 {
        if let Value::Line(l) = &args[0] {
            return Ok(Value::Num(norm(&l.d())));
        }
    }
    let p = collect_pts(args);
    Ok(Value::Num(norm(&sub(&p[0], &p[1]))))
}

fn radius(args: &[Value]) -> Result<Value, KFigError> {
    match &args[0] {
        Value::Circle(c) => Ok(Value::Num(c.r)),
        Value::Sphere(s) => Ok(Value::Num(s.r)),
        Value::Arc(a) => Ok(Value::Num(a.circ.r)),
        _ => Err(KFigError::new(0, "radius(circle)")),
    }
}

fn area(args: &[Value]) -> Result<Value, KFigError> {
    let mut p = collect_pts(args);
    if args.len() == 1 {
        match &args[0] {
            Value::Polygon(pg) => p = pg.pts.clone(),
            Value::Region(r) => p = r.pieces.iter().flatten().cloned().collect(),
            Value::Circle(c) => return Ok(Value::Num(std::f64::consts::PI * c.r * c.r)),
            _ => {}
        }
    }
    if p[0].len() == 3 {
        let mut s = v2(0.0, 0.0);
        let s3 = (1..p.len() - 1)
            .map(|i| geom::cross3(&sub(&p[i], &p[0]), &sub(&p[i + 1], &p[0])))
            .fold(v2(0.0, 0.0), |a, b| geom::add(&a, &b));
        return Ok(Value::Num(norm(&s3) / 2.0));
    }
    let mut s = 0.0;
    for i in 0..p.len() {
        s += cross2(&p[i], &p[(i + 1) % p.len()]);
    }
    Ok(Value::Num(s.abs() / 2.0))
}

fn slope(args: &[Value]) -> Result<Value, KFigError> {
    let d = match &args[0] {
        Value::PointSeq(ps) if ps.len() >= 2 => sub(&ps[1], &ps[0]),
        Value::Line(l) => l.d(),
        _ => return Err(KFigError::new(0, "slope(line)")),
    };
    if d[0].abs() > 1e-12 {
        Ok(Value::Num(d[1] / d[0]))
    } else {
        Ok(Value::Num(f64::INFINITY))
    }
}

use crate::geom::v2;
use crate::geom::{self, add};