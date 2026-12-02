use std::collections::{HashMap, HashSet};

use strsim::jaro_winkler;

use crate::ast::*;
use crate::constants::{ANNOTS, BUILTIN_FACTS};
use crate::error::KFigError;
use crate::geom::{add as vadd, norm, sub as vsub};

use super::builtins::{builtin_names, call_builtin, lazy_names, call_lazy, SIGS};
use super::consts::{is_const_bool, CONSTS, SIGNS};
use super::util::{is_point_name, split_seq};
use super::value::{is_num, Env, KwArg, UserFn, Value};
use super::Panel;

pub struct Evaluator<'a> {
    pub panel: &'a Panel,
    pub warn: Option<&'a mut HashSet<String>>,
    pub scalar_ctx: bool,
}

impl<'a> Evaluator<'a> {
    pub fn new(panel: &'a Panel) -> Self {
        Self {
            panel,
            warn: None,
            scalar_ctx: false,
        }
    }

    pub fn ev(&self, n: &Expr, env: &Env) -> Result<Value, KFigError> {
        match n {
            Expr::Num(x) => Ok(Value::Num(x.v)),
            Expr::Str(s) => Ok(Value::Str(s.v.clone())),
            Expr::Name(nm) => {
                if let Some(v) = env.get(&nm.id) {
                    return Ok(v.clone());
                }
                if let Some(&c) = CONSTS.get(nm.id.as_str()) {
                    return Ok(Value::Num(c));
                }
                if let Some(b) = is_const_bool(&nm.id) {
                    return Ok(Value::Bool(b));
                }
                if let Some(seq) = split_seq(&nm.id) {
                    if seq.iter().all(|s| env.contains_key(s)) {
                        let pts: Vec<_> = seq.iter().map(|s| env[s].as_point().unwrap().clone()).collect();
                        return Ok(Value::PointSeq(pts));
                    }
                }
                Err(KFigError::new(0, format!("unknown name {:?}", nm.id)))
            }
            Expr::BinOp(b) => {
                let a = self.ev(&b.a, env)?;
                let bv = self.ev(&b.b, env)?;
                if a.is_point() && bv.is_point() && (b.op == "*" || b.op == "/") {
                    return Err(KFigError::new(
                        0,
                        "cannot multiply two points; for a length write |AB| or dist(A, B)",
                    ));
                }
                if matches!(a, Value::PointSeq(_)) || matches!(bv, Value::PointSeq(_)) {
                    return Err(KFigError::new(
                        0,
                        "cannot do arithmetic on point list; write |AB| for a length",
                    ));
                }
                if matches!(b.op.as_str(), "+" | "-") {
                    if let (Some(pa), Some(pb)) = (as_vec(&a), as_vec(&bv)) {
                        if pa.len() == pb.len() {
                            let out = if b.op == "+" {
                                vadd(&pa, &pb)
                            } else {
                                vsub(&pa, &pb)
                            };
                            return Ok(Value::Point(out));
                        }
                    }
                }
                if b.op == "*" {
                    if let (Ok(s), Some(pb)) = (num_val(&a), as_vec(&bv)) {
                        return Ok(Value::Point(scale_vec(&pb, s)));
                    }
                    if let (Some(pa), Ok(s)) = (as_vec(&a), num_val(&bv)) {
                        return Ok(Value::Point(scale_vec(&pa, s)));
                    }
                }
                if b.op == "/" {
                    if let (Some(pa), Ok(s)) = (as_vec(&a), num_val(&bv)) {
                        if s.abs() < 1e-18 {
                            return Err(KFigError::new(0, "division by zero"));
                        }
                        return Ok(Value::Point(scale_vec(&pa, 1.0 / s)));
                    }
                }
                let (af, bf) = (num_val(&a)?, num_val(&bv)?);
                let out = match b.op.as_str() {
                    "+" => af + bf,
                    "-" => af - bf,
                    "*" => af * bf,
                    "/" => af / bf,
                    "^" => af.powf(bf),
                    _ => return Err(KFigError::new(0, format!("unknown op {}", b.op))),
                };
                Ok(Value::Num(out))
            }
            Expr::Neg(x) => Ok(Value::Num(-num_val(&self.ev(&x.a, env)?)?)),
            Expr::Tuple(t) => {
                let items: Result<Vec<_>, _> = t.items.iter().map(|i| self.ev(i, env)).collect();
                let items = items?;
                if (items.len() == 2 || items.len() == 3)
                    && items.iter().all(|v| matches!(v, Value::Num(_)))
                {
                    return Ok(Value::Point(
                        items.iter().map(|v| v.as_f64().unwrap()).collect(),
                    ));
                }
                if items.iter().all(|v| matches!(v, Value::Num(_))) {
                    Ok(Value::Array(
                        items.iter().map(|v| v.as_f64().unwrap()).collect(),
                    ))
                } else {
                    Ok(Value::Tuple(items))
                }
            }
            Expr::List(l) => {
                let items: Result<Vec<_>, _> = l.items.iter().map(|i| self.ev(i, env)).collect();
                Ok(Value::List(items?))
            }
            Expr::Abs(x) => {
                if let Expr::BinOp(b) = x.a.as_ref() {
                    if b.op == "*" {
                        if let (Expr::Name(na), Expr::Name(nb)) = (b.a.as_ref(), b.b.as_ref()) {
                            if let (Some(pa), Some(pb)) = (env.get(&na.id), env.get(&nb.id)) {
                                if pa.is_point() && pb.is_point() {
                                    let d = crate::geom::sub(
                                        pa.as_point().unwrap(),
                                        pb.as_point().unwrap(),
                                    );
                                    return Ok(Value::Num(norm(&d)));
                                }
                            }
                        }
                    }
                }
                let v = self.ev(&x.a, env)?;
                match &v {
                    Value::PointSeq(ps) => {
                        if ps.len() != 2 {
                            return Err(KFigError::new(
                                0,
                                "|..| of points needs exactly two points, e.g. |AB|",
                            ));
                        }
                        let d = crate::geom::sub(&ps[0], &ps[1]);
                        Ok(Value::Num(norm(&d)))
                    }
                    Value::Line(l) => Ok(Value::Num(norm(&l.d()))),
                    Value::Array(a) if (a.len() == 2 || a.len() == 3) && !self.scalar_ctx => {
                        Ok(Value::Num(norm(a)))
                    }
                    _ => Ok(Value::Num(num_val(&v)?.abs())),
                }
            }
            Expr::Cmp(c) => {
                let a = self.ev(&c.a, env)?;
                let b = self.ev(&c.b, env)?;
                let (af, bf) = (num_val(&a)?, num_val(&b)?);
                let ok = match c.op.as_str() {
                    "<" => af < bf,
                    ">" => af > bf,
                    "<=" => af <= bf,
                    ">=" => af >= bf,
                    "==" => (af - bf).abs() < 1e-9 * (af.abs() + bf.abs() + 1e-12),
                    "!=" => (af - bf).abs() >= 1e-9,
                    _ => false,
                };
                Ok(Value::Bool(ok))
            }
            Expr::Call(call) => self.call(call, env),
        }
    }

    pub fn call(&self, call: &Call, env: &Env) -> Result<Value, KFigError> {
        let fn_name = &call.fn_name;
        if let Some(v) = env.get(fn_name) {
            if let Value::UserFn(f) = v {
                if call.args.len() != 1 {
                    return Err(KFigError::new(0, format!("{fn_name}(x) takes one argument")));
                }
                let x = num_val(&self.ev(&call.args[0], env)?)?;
                return self.call_user_fn(f, x);
            }
        }
        if lazy_names().any(|n| n == fn_name) {
            return call_lazy(fn_name, self, call, env);
        }
        if let Some(v) = env.get(fn_name) {
            if call.args.len() == 1 && call.kw.is_empty() {
                if let Value::Num(n) = v {
                    let a = self.ev(&call.args[0], env)?;
                    return Ok(Value::Num(*n * num_val(&a)?));
                }
            }
        }
        if !builtin_names().any(|n| n == fn_name) {
            let mut close: Vec<_> = builtin_names()
                .chain(lazy_names())
                .chain(BUILTIN_FACTS.iter().copied())
                .chain(ANNOTS.iter().copied())
                .filter(|n| jaro_winkler(n, fn_name) > 0.85)
                .take(3)
                .collect();
            close.sort();
            let hint = if close.is_empty() {
                "see the reference for the list of functions".to_string()
            } else {
                format!("did you mean {}?", close.join(", "))
            };
            return Err(KFigError::with_hint(
                0,
                format!("unknown function {fn_name}()"),
                hint,
            ));
        }
        let args: Result<Vec<_>, _> = call.args.iter().map(|a| self.ev(a, env)).collect();
        let mut kw = HashMap::new();
        for (k, v) in &call.kw {
            if let Expr::Name(n) = v {
                if !env.contains_key(&n.id) && SIGNS.contains(n.id.as_str()) {
                    kw.insert(k.clone(), KwArg::Sign(n.id.clone()));
                    continue;
                }
            }
            kw.insert(k.clone(), KwArg::Val(self.ev(v, env)?));
        }
        call_builtin(fn_name, self, env, &args?, &kw).map_err(|e| {
            if e.is_geo() {
                return e;
            }
            let hint = SIGS.get(fn_name.as_str()).map(|s| s.to_string());
            if let Some(h) = hint {
                KFigError::with_hint(0, e.msg, h)
            } else {
                KFigError::new(0, e.msg)
            }
        })
    }

    pub fn call_user_fn(&self, f: &UserFn, x: f64) -> Result<Value, KFigError> {
        let mut e2 = f.env.clone();
        e2.insert(f.var.clone(), Value::Num(x));
        self.ev(&f.body, &e2)
    }

    pub fn user_scalar(&self, f: &UserFn, x: f64) -> f64 {
        self.call_user_fn(f, x).ok().and_then(|v| v.as_f64()).unwrap_or(f64::NAN)
    }
}

fn scale_vec(p: &[f64], s: f64) -> Vec<f64> {
    p.iter().map(|x| x * s).collect()
}

fn as_vec(v: &Value) -> Option<Vec<f64>> {
    match v {
        Value::Point(p) => Some(p.clone()),
        Value::Array(a) => Some(a.clone()),
        _ => None,
    }
}

fn num_val(v: &Value) -> Result<f64, KFigError> {
    match v {
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        _ => v
            .as_f64()
            .ok_or_else(|| KFigError::new(0, "expected number".to_string())),
    }
}
