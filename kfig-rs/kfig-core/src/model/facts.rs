use crate::ast::{Call, Cmp, Expr};
use crate::error::KFigError;
use crate::geom::{cross2, cross3, dot, norm, on_object_residual, unit, Line, LineKind, Point};
use crate::Stmt;

use super::eval::Evaluator;
use super::panel::Panel;
use super::util::{hinge, pad, BIG};
use super::value::collect_pts;
use super::value::{Value, is_num};

pub fn fact_res(p: &Panel, st: &Stmt, env: &super::value::Env) -> Result<Vec<f64>, KFigError> {
    let e = st.expr.as_ref().ok_or_else(|| KFigError::new(st.line, "fact"))?;
    let ev = Evaluator::new(p);
    if let Expr::Cmp(cmp) = e {
        let a = ev.ev(&cmp.a, env)?;
        let b = ev.ev(&cmp.b, env)?;
        if a.is_point() && b.is_point() && cmp.op == "==" {
            let pa = a.as_point().unwrap();
            let pb = b.as_point().unwrap();
            let d: Vec<f64> = pa.iter().zip(pb).map(|(x, y)| x - y).collect();
            return Ok(pad(&d));
        }
        let (af, bf) = (
            a.as_f64().ok_or_else(|| KFigError::new(st.line, "fact compares numbers"))?,
            b.as_f64().ok_or_else(|| KFigError::new(st.line, "fact compares numbers"))?,
        );
        let d = af - bf;
        let refv = p.ref_len(env);
        if is_len(&cmp.a) && is_len(&cmp.b) && cmp.op == "==" {
            let rel = d / (af.abs() + bf.abs() + 1e-9 * refv) * 2.0 * refv / 3.0;
            return Ok(pad(&[rel]));
        }
        if cmp.op == "==" {
            return Ok(pad(&[d]));
        }
        let mg = if has_angle(&cmp.a) { 0.03 } else { 0.05 * refv };
        let r = match cmp.op.as_str() {
            "<" | "<=" => hinge(d + mg),
            ">" | ">=" => hinge(-d + mg),
            "!=" => hinge(1e-2 - d.abs()),
            _ => d,
        };
        return Ok(pad(&[r]));
    }
    let Expr::Call(c) = e else {
        return Err(KFigError::new(st.line, "fact"));
    };
    let args: Result<Vec<_>, _> = c.args.iter().map(|a| ev.ev(a, env)).collect();
    let args = args?;
    let refv = p.ref_len(env);
    let m = 0.06 * refv;
    match c.fn_name.as_str() {
        "on" => on_fact(st, &args, env, p),
        "perpendicular" | "parallel" => align_fact(&c.fn_name, &args, refv),
        "horizontal" | "vertical" => pose_fact(p, &c.fn_name, &args, m),
        "collinear" => collinear_fact(p, &args),
        "between" => between_fact(&args, refv),
        "touches" => touches_fact(p, st, env, &args),
        "above" | "below" => halfplane_fact(&c.fn_name, &args, m),
        "leftof" | "rightof" => lr_fact(&c.fn_name, &args, m),
        "ccw" | "cw" => winding_fact(&c.fn_name, &args, refv),
        "opposite" | "sameside" => side_fact(&c.fn_name, &args, m, refv),
        "inside" | "outside" => disk_fact(&c.fn_name, &args, m),
        "ground" => {
            let pts = super::value::collect_pts(&args);
            Ok(pad(&pts.iter().map(|q| q[2]).collect::<Vec<_>>()))
        }
        "equal" => {
            let vals: Vec<f64> = args
                .iter()
                .map(|a| match a {
                    Value::Line(l) => norm(&l.d()),
                    _ => a.as_f64().unwrap_or(0.0),
                })
                .collect();
            Ok(pad(&vals[1..].iter().map(|v| v - vals[0]).collect::<Vec<_>>()))
        }
        "distinct" => {
            let pts = super::value::collect_pts(&args);
            let mut r = Vec::new();
            for i in 0..pts.len() {
                for j in i + 1..pts.len() {
                    r.push(hinge(m - norm(&crate::geom::sub(&pts[i], &pts[j]))));
                }
            }
            Ok(pad(&r))
        }
        "concyclic" => concyclic_fact(&args),
        _ => Err(KFigError::new(st.line, format!("unknown fact {}", c.fn_name))),
    }
}

fn on_fact(st: &Stmt, args: &[Value], env: &super::value::Env, p: &Panel) -> Result<Vec<f64>, KFigError> {
    let pnt = args[0].as_point().ok_or_else(|| KFigError::new(st.line, "on"))?;
    match &args[1] {
        Value::Polygon(pg) => {
            let ds: Vec<f64> = (0..pg.pts.len())
                .map(|i| {
                    let l = Line::segment(pg.pts[i].clone(), pg.pts[(i + 1) % pg.pts.len()].clone());
                    l.dist(pnt).unwrap_or(f64::INFINITY).abs()
                })
                .collect();
            Ok(pad(&[ds.into_iter().fold(f64::INFINITY, f64::min)]))
        }
        other => {
            let obj = other.as_object().ok_or_else(|| KFigError::new(st.line, "on object"))?;
            on_object_residual(pnt, &obj).map(|r| pad(&r)).map_err(|e| KFigError::new(st.line, e.to_string()))
        }
    }
}

fn align_fact(name: &str, args: &[Value], refv: f64) -> Result<Vec<f64>, KFigError> {
    let a = dir(args.first().unwrap())?;
    let b = dir(args.get(1).unwrap())?;
    let a = unit(&a).unwrap_or(a);
    let b = unit(&b).unwrap_or(b);
    if name == "perpendicular" {
        Ok(pad(&[dot(&a, &b) * refv]))
    } else if a.len() == 2 {
        Ok(pad(&[cross2(&a, &b) * refv]))
    } else {
        Ok(pad(&cross3(&a, &b)))
    }
}

fn dir(v: &Value) -> Result<Point, KFigError> {
    match v {
        Value::Line(l) => Ok(l.d()),
        Value::PointSeq(ps) if ps.len() >= 2 => Ok(crate::geom::sub(&ps[1], &ps[0])),
        Value::Plane(pl) => Ok(pl.n.clone()),
        _ => Err(KFigError::new(0, "expected line or points")),
    }
}

fn pose_fact(p: &Panel, name: &str, args: &[Value], m: f64) -> Result<Vec<f64>, KFigError> {
    let mut pts = super::value::collect_pts(args);
    if pts.len() == 1 {
        if let Value::Line(l) = &args[0] {
            pts = vec![l.p.clone(), l.q.clone()];
        }
    }
    let (a, b) = (&pts[0], &pts[1]);
    if p.dim == 2 {
        if name == "horizontal" {
            return Ok(pad(&[b[1] - a[1], hinge(m - (b[0] - a[0]))]));
        }
        return Ok(pad(&[b[0] - a[0], hinge(m - (b[1] - a[1]))]));
    }
    Ok(pad(&[0.0]))
}

fn collinear_fact(p: &Panel, args: &[Value]) -> Result<Vec<f64>, KFigError> {
    let pts = super::value::collect_pts(args);
    if p.dim == 2 {
        let u = unit(&crate::geom::sub(&pts[1], &pts[0])).unwrap_or(vec![1.0, 0.0]);
        let r: Vec<f64> = (2..pts.len())
            .map(|i| cross2(&u, &crate::geom::sub(&pts[i], &pts[0])))
            .collect();
        Ok(pad(&r))
    } else {
        Ok(pad(&cross3(
            &unit(&crate::geom::sub(&pts[1], &pts[0])).unwrap(),
            &crate::geom::sub(&pts[2], &pts[0]),
        )))
    }
}

fn between_fact(args: &[Value], refv: f64) -> Result<Vec<f64>, KFigError> {
    let pts = super::value::collect_pts(args);
    let l = Line::segment(pts[1].clone(), pts[2].clone());
    let t = l.param(&pts[0]);
    Ok(pad(&[
        l.dist(&pts[0]).unwrap_or(0.0),
        hinge(0.02 - t) * refv,
        hinge(t - 0.98) * refv,
    ]))
}

fn touches_fact(p: &Panel, st: &Stmt, env: &super::value::Env, args: &[Value]) -> Result<Vec<f64>, KFigError> {
    let mut a = &args[0];
    let mut b = &args[1];
    if let (Value::Circle(c1), Value::Circle(c2)) = (a, b) {
        let d = norm(&crate::geom::sub(&c1.c, &c2.c));
        return Ok(pad(&[
            (d - c1.r - c2.r).abs().min((d - (c1.r - c2.r).abs()).abs()),
        ]));
    }
    if matches!(a, Value::Circle(_)) {
        std::mem::swap(&mut a, &mut b);
    }
    if let (Value::Line(l), Value::Circle(c)) = (a, b) {
        let d = l.dist(&c.c).unwrap_or(0.0).abs();
        return Ok(pad(&[(d - c.r).abs()]));
    }
    if let Value::Line(l) = a {
        if let Some(obj) = b.as_object() {
            let view = p.view_for(env);
            let mut best = None;
            for pl in crate::geom::polyline_curve(&obj, view, 200).unwrap_or_default() {
                for pt in pl {
                    let d = norm(&crate::geom::sub(&pt, &l.p));
                    best = Some(best.map(|x: f64| x.min(d)).unwrap_or(d));
                }
            }
            if matches!(obj, crate::geom::GeoObject::Implicit(_) | crate::geom::GeoObject::Graph(_)) {
                return Ok(pad(&[best.unwrap_or(BIG)]));
            }
        }
    }
    let _ = st;
    Err(KFigError::new(
        st.line,
        "touches(a, b): line, circle, or curve",
    ))
}

fn halfplane_fact(name: &str, args: &[Value], m: f64) -> Result<Vec<f64>, KFigError> {
    let p = args[0].as_point().unwrap();
    let y = match &args[1] {
        Value::Line(l) => l.dist(p).unwrap_or(0.0) * if l.d()[0] >= 0.0 { 1.0 } else { -1.0 },
        Value::Point(q) => p[1] - q[1],
        Value::Num(n) => p[1] - n,
        _ => p[1],
    };
    if name == "above" {
        Ok(pad(&[hinge(m - y)]))
    } else {
        Ok(pad(&[hinge(m + y)]))
    }
}

fn lr_fact(name: &str, args: &[Value], m: f64) -> Result<Vec<f64>, KFigError> {
    let p = args[0].as_point().unwrap();
    let q = args[1].as_point().unwrap();
    let dx = q[0] - p[0];
    if name == "leftof" {
        Ok(pad(&[hinge(m - dx)]))
    } else {
        Ok(pad(&[hinge(m + dx)]))
    }
}

fn winding_fact(name: &str, args: &[Value], refv: f64) -> Result<Vec<f64>, KFigError> {
    let mut pts = super::value::collect_pts(args);
    if let Value::Polygon(pg) = &args[0] {
        pts = pg.pts.clone();
    }
    let s: f64 = (0..pts.len())
        .map(|i| cross2(&pts[i], &pts[(i + 1) % pts.len()]))
        .sum::<f64>()
        / 2.0;
    if name == "ccw" {
        Ok(pad(&[hinge(0.05 * refv * refv - s) / refv]))
    } else {
        Ok(pad(&[hinge(0.05 * refv * refv + s) / refv]))
    }
}

fn side_fact(name: &str, args: &[Value], m: f64, refv: f64) -> Result<Vec<f64>, KFigError> {
    let p = args[0].as_point().unwrap();
    let q = args[1].as_point().unwrap();
    let l = match &args[2] {
        Value::Line(x) => x,
        _ => return Err(KFigError::new(0, "line")),
    };
    let sp = l.dist(p).unwrap_or(0.0);
    let sq = l.dist(q).unwrap_or(0.0);
    if name == "opposite" {
        Ok(pad(&[hinge(m - sp * sp.signum()), hinge(sp * sq + m * m) / refv]))
    } else {
        Ok(pad(&[hinge(m * m - sp * sq) / refv]))
    }
}

fn disk_fact(name: &str, args: &[Value], m: f64) -> Result<Vec<f64>, KFigError> {
    let p = args[0].as_point().unwrap();
    let d = match &args[1] {
        Value::Circle(c) => norm(&crate::geom::sub(p, &c.c)) - c.r,
        _ => 0.0,
    };
    if name == "inside" {
        Ok(pad(&[hinge(d + m)]))
    } else {
        Ok(pad(&[hinge(m - d)]))
    }
}

fn concyclic_fact(args: &[Value]) -> Result<Vec<f64>, KFigError> {
    let pts = super::value::collect_pts(args);
    let c = crate::geom::circumcenter(&pts[0], &pts[1], &pts[2]).map_err(|e| KFigError::new(0, e.to_string()))?;
    let r = norm(&crate::geom::sub(&pts[0], &c));
    let r2: Vec<f64> = pts[3..].iter().map(|q| norm(&crate::geom::sub(q, &c)) - r).collect();
    Ok(pad(&r2))
}

fn has_angle(n: &Expr) -> bool {
    match n {
        Expr::Call(c) => c.fn_name == "angle" || c.args.iter().any(has_angle),
        Expr::BinOp(b) => has_angle(&b.a) || has_angle(&b.b),
        Expr::Cmp(c) => has_angle(&c.a) || has_angle(&c.b),
        Expr::Neg(x) => has_angle(&x.a),
        Expr::Abs(x) => has_angle(&x.a),
        _ => false,
    }
}

fn is_len(n: &Expr) -> bool {
    match n {
        Expr::Call(c) => matches!(c.fn_name.as_str(), "dist" | "length" | "radius" | "area"),
        Expr::BinOp(b) if b.op == "*" || b.op == "/" => is_len(&b.a) || is_len(&b.b),
        Expr::BinOp(b) => is_len(&b.a) && is_len(&b.b),
        Expr::Neg(x) => is_len(&x.a),
        Expr::Abs(x) => is_len(&x.a),
        _ => false,
    }
}

impl Panel {
    pub fn ref_len(&self, env: &super::value::Env) -> f64 {
        let pts: Vec<_> = env
            .iter()
            .filter(|(k, v)| k.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
            .filter_map(|(_, v)| v.as_point())
            .collect();
        if pts.len() < 2 {
            return 1.0;
        }
        let dim = pts[0].len();
        let mut c = vec![0.0; dim];
        for p in &pts {
            for i in 0..dim {
                c[i] += p[i];
            }
        }
        for i in 0..dim {
            c[i] /= pts.len() as f64;
        }
        let mean: f64 = pts
            .iter()
            .map(|p| norm(&crate::geom::sub(p, &c)))
            .sum::<f64>()
            / pts.len() as f64;
        mean.max(1e-3)
    }
}