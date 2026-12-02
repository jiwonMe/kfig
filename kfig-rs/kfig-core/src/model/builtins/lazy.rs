use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::{Call, Cmp, Expr, Name, Num};
use crate::error::KFigError;
use crate::geom::{Implicit, ImplicitFn, PCurve, PointFn};

use crate::model::eval::Evaluator;
use crate::model::value::{Env, UserFn, Value};

pub fn lazy_names() -> impl Iterator<Item = &'static str> {
    ["curve", "pcurve", "graph"].into_iter()
}

pub fn call_lazy(
    name: &str,
    ev: &Evaluator,
    call: &Call,
    env: &Env,
) -> Result<Value, KFigError> {
    match name {
        "curve" => l_curve(ev, call, env),
        "pcurve" => l_pcurve(ev, call, env),
        "graph" => l_graph(ev, call, env),
        _ => Err(KFigError::new(0, format!("unknown lazy {name}"))),
    }
}

fn l_curve(ev: &Evaluator, call: &Call, env: &Env) -> Result<Value, KFigError> {
    if call.args.len() != 1 {
        return Err(KFigError::new(
            0,
            "curve(...) needs an equation in x and y, e.g. curve(x^2/9 + y^2/4 = 1)",
        ));
    }
    let Expr::Cmp(cmp) = &call.args[0] else {
        return Err(KFigError::new(
            0,
            "curve(...) needs an equation in x and y, e.g. curve(x^2/9 + y^2/4 = 1)",
        ));
    };
    let a = cmp.a.clone();
    let b = cmp.b.clone();
    let env0 = env.clone();
    let eng = ev.panel.engine.clone();
    let f: ImplicitFn = Rc::new(move |x, y| {
        let shim_env = env0.clone();
        let mut e2 = shim_env;
        e2.insert("x".into(), Value::Num(x));
        e2.insert("y".into(), Value::Num(y));
        let va = eval_cmp_expr(&eng, &a, &e2);
        let vb = eval_cmp_expr(&eng, &b, &e2);
        va - vb
    });
    Ok(Value::Implicit(Implicit {
        f,
        name: "curve".into(),
    }))
}

fn l_pcurve(ev: &Evaluator, call: &Call, env: &Env) -> Result<Value, KFigError> {
    let Expr::Name(var) = &call.args[0] else {
        return Err(KFigError::new(0, "pcurve(t, body, lo, hi)"));
    };
    let body = call.args[1].clone();
    let lo = ev_ev(ev, &call.args[2], env)?;
    let hi = ev_ev(ev, &call.args[3], env)?;
    let varn = var.id.clone();
    let body2 = body.clone();
    let env0 = env.clone();
    let eng = ev.panel.engine.clone();
    let pf: PointFn = Rc::new(move |t| {
        let mut e2 = env0.clone();
        e2.insert(varn.clone(), Value::Num(t));
        eval_point_expr(&eng, &body2, &e2)
    });
    Ok(Value::PCurve(PCurve {
        pts_fn: pf,
        lo,
        hi,
    }))
}

fn l_graph(ev: &Evaluator, call: &Call, env: &Env) -> Result<Value, KFigError> {
    let f = if let Expr::Name(n) = &call.args[0] {
        env.get(&n.id).cloned()
    } else {
        None
    };
    let uf = match f {
        Some(Value::UserFn(u)) => u,
        _ => {
            let body = call.args[0].clone();
            UserFn {
                var: "x".into(),
                body,
                env: env.clone(),
                name: "anon".into(),
            }
        }
    };
    let scalar = ev.panel.wrap_scalar(&uf);
    let gf = crate::geom::Fn {
        var: uf.var.clone(),
        name: uf.name.clone(),
        call: scalar,
    };
    let mut lo = None;
    let mut hi = None;
    if call.args.len() > 1 {
        lo = Some(ev_ev(ev, &call.args[1], env)?);
    }
    if call.args.len() > 2 {
        hi = Some(ev_ev(ev, &call.args[2], env)?);
    }
    Ok(Value::Graph(crate::geom::Graph {
        f: gf,
        lo,
        hi,
        lo_open: false,
        hi_open: false,
    }))
}

fn eval_cmp_expr(eng: &crate::model::eval_engine::EvalEngine, e: &Expr, env: &Env) -> f64 {
    let shim = crate::model::panel::shim_from_engine(eng);
    let ev = Evaluator::new(&shim);
    ev.ev(e, env).ok().and_then(|v| v.as_f64()).unwrap_or(f64::NAN)
}

fn eval_point_expr(eng: &crate::model::eval_engine::EvalEngine, e: &Expr, env: &Env) -> Vec<f64> {
    let shim = crate::model::panel::shim_from_engine(eng);
    let ev = Evaluator::new(&shim);
    match ev.ev(e, env) {
        Ok(Value::Point(p)) => p,
        Ok(Value::Array(a)) => a,
        _ => vec![f64::NAN, f64::NAN],
    }
}

fn ev_ev(ev: &Evaluator, e: &Expr, env: &Env) -> Result<f64, KFigError> {
    ev.ev(e, env).and_then(|v| {
        v.as_f64()
            .ok_or_else(|| KFigError::new(0, "expected number"))
    })
}