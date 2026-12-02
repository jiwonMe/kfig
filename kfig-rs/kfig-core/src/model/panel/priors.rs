use crate::error::KFigError;
use crate::geom::{angle_at, cross2, norm};

use super::super::eval::Evaluator;
use super::super::util::hinge;
use super::super::value::{Env, Value};
use super::Panel;

pub fn compute(p: &Panel, env: &Env) -> Result<Vec<f64>, KFigError> {
    let mut r = Vec::new();
    let pts: Vec<_> = env
        .iter()
        .filter(|(k, _)| k.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false))
        .filter_map(|(k, v)| v.as_point().map(|pt| (k.clone(), pt.clone())))
        .collect();
    let refv = p.ref_len(env);
    if p.axes.is_none() && !pts.is_empty() {
        let dim = pts[0].1.len();
        let mut c = vec![0.0; dim];
        for (_, pt) in &pts {
            for i in 0..dim {
                c[i] += pt[i];
            }
        }
        for x in &mut c {
            *x /= pts.len() as f64;
        }
        r.extend(c.iter().map(|x| 0.01 * x));
        r.push(0.08 * (refv.max(1e-12) / 3.0).ln());
        if p.dim == 2 {
            if let Some((b, cname)) = &p.base {
                if let (Some(Value::Point(bpt)), Some(Value::Point(cpt))) =
                    (env.get(b), env.get(cname))
                {
                    r.push(0.3 * (cpt[1] - bpt[1]) / refv);
                    r.push(0.3 * hinge(0.2 * refv - (cpt[0] - bpt[0])) / refv);
                }
            }
        }
    }
    for poly in &p.polys {
        let mut q = Vec::new();
        for n in poly {
            let Some(Value::Point(pt)) = env.get(n) else {
                q.clear();
                break;
            };
            q.push(pt.clone());
        }
        if q.len() < 3 || p.dim != 2 {
            continue;
        }
        let s: f64 = (0..q.len())
            .map(|i| cross2(&q[i], &q[(i + 1) % q.len()]))
            .sum::<f64>()
            / 2.0;
        r.push(0.15 * hinge(0.05 * refv * refv - s) / refv);
        let sg = if s >= 0.0 { 1.0 } else { -1.0 };
        for i in 0..q.len() {
            let im1 = if i == 0 { q.len() - 1 } else { i - 1 };
            let ip1 = (i + 1) % q.len();
            let turn = cross2(
                &crate::geom::sub(&q[i], &q[im1]),
                &crate::geom::sub(&q[ip1], &q[i]),
            ) / (refv * refv);
            r.push(1.0 * hinge(0.02 - sg * turn));
            let a = angle_at(&q[im1], &q[i], &q[ip1]).unwrap_or(0.0);
            r.push(0.3 * hinge(0.6 - a));
        }
    }
    let n = pts.len();
    for i in 0..n {
        for j in i + 1..n {
            let d = norm(&crate::geom::sub(&pts[i].1, &pts[j].1));
            r.push(0.3 * hinge(0.45 * refv - d) / refv);
        }
    }
    for nm in &p.param_names {
        let st = &p.params[nm];
        if let Some(ap) = st.args.get("approx") {
            if let Some(v) = env.get(nm).and_then(|x| x.as_f64()) {
                let ev = Evaluator::new(p);
                let target = ev.ev(ap, env).ok().and_then(|x| x.as_f64()).unwrap_or(v);
                let lo = ev
                    .ev(st.args.get("lo").unwrap(), env)
                    .ok()
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0);
                let hi = ev
                    .ev(st.args.get("hi").unwrap(), env)
                    .ok()
                    .and_then(|x| x.as_f64())
                    .unwrap_or(1.0);
                let sc = (target.abs() * 0.15)
                    .max(if hi < 1e5 { (hi - lo) * 0.05 } else { target.abs() * 0.15 })
                    .max(1e-6);
                r.push(0.6 * (v - target) / sc);
            }
        }
    }
    Ok(r)
}