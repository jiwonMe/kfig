use crate::ast::Expr;
use crate::error::KFigError;

use super::super::eval::Evaluator;
use super::super::value::{UserFn, Value};
use super::Panel;

pub fn build(p: &Panel, x: &[f64]) -> Result<super::super::value::Env, KFigError> {
    let mut env = super::super::value::Env::new();
    let mut i = 0;
    for fp in &p.free_points {
        let mut pt = vec![0.0; p.dim];
        for d in 0..p.dim {
            pt[d] = x[i];
            i += 1;
        }
        env.insert(fp.clone(), Value::Point(pt));
    }
    for nm in &p.param_names {
        let st = &p.params[nm];
        let u = x[i];
        i += 1;
        if st.args.contains_key("raw") {
            env.insert(nm.clone(), Value::Num(u));
            continue;
        }
        let ev = Evaluator::new(p);
        let lo = ev
            .ev(st.args.get("lo").unwrap(), &env)?
            .as_f64()
            .unwrap();
        let hi = ev
            .ev(st.args.get("hi").unwrap(), &env)?
            .as_f64()
            .unwrap();
        let val = if hi < 1e5 {
            lo + (hi - lo) / (1.0 + (-u).exp())
        } else {
            lo + (1.0 + u.min(60.0).exp()).ln_1p()
        };
        env.insert(nm.clone(), Value::Num(val));
    }
    let ev = Evaluator::new(p);
    for nm in &p.order {
        let st = &p.defs[nm];
        if st.kind == "fundef" {
            let var = st
                .args
                .get("var")
                .and_then(|e| {
                    if let Expr::Name(n) = e {
                        Some(n.id.clone())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| "x".into());
            let body = st.expr.clone().ok_or_else(|| KFigError::new(st.line, "fundef body"))?;
            env.insert(
                nm.clone(),
                Value::UserFn(UserFn {
                    var,
                    body,
                    env: env.clone(),
                    name: nm.clone(),
                }),
            );
            continue;
        }
        let expr = st.expr.as_ref().ok_or_else(|| KFigError::new(st.line, "assign expr"))?;
        let v = ev.ev(expr, &env).map_err(|mut e| {
            if e.line == 0 {
                e.line = st.line;
            }
            let _ = (nm, &e);
            e
        })?;
        env.insert(nm.clone(), v);
    }
    Ok(env)
}