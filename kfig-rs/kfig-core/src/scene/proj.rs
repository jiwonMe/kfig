use std::collections::HashMap;

use crate::ast::Expr;
use crate::geom::{cross3, dot, norm, scale, unit, v3, Point};
use crate::model::{Evaluator, Env, Panel};

#[derive(Clone)]
pub struct Proj {
    pub dim: usize,
    /// rows of 2×3 matrix
    pub m: [[f64; 3]; 2],
    w: Point,
}

fn arg_f64(panel: &Panel, ev: &Evaluator, env: &Env, key: &str, default: f64) -> f64 {
    panel
        .args
        .get(key)
        .and_then(|e| ev.ev(e, env).ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(default)
}

fn view_id(panel: &Panel) -> Option<String> {
    let e = panel.args.get("view")?;
    match e {
        Expr::Name(n) => Some(n.id.clone()),
        _ => None,
    }
}

impl Proj {
    pub fn new(panel: &Panel, env: &Env) -> Self {
        let ev = Evaluator::new(panel);
        let dim = panel.dim;
        let view_name = view_id(panel);
        let view = view_name.as_deref();
        let (m, mut w) = if view == Some("orth") {
            let az = arg_f64(panel, &ev, env, "azim", -25.0).to_radians();
            let el = arg_f64(panel, &ev, env, "elev", 20.0).to_radians();
            let f = v3(
                az.sin() * el.cos(),
                az.cos() * el.cos(),
                -el.sin(),
            );
            let mut r = v3(az.cos(), -az.sin(), 0.0);
            let mut u = cross3(&r, &f);
            if u[2] < 0.0 {
                u = scale(&u, -1.0);
            }
            ([[r[0], r[1], r[2]], [u[0], u[1], u[2]]], unit(&f).unwrap_or(v3(0.0, 1.0, 0.0)))
        } else if view == Some("coord") {
            let ang = arg_f64(panel, &ev, env, "angle", 35.0).to_radians();
            let k = arg_f64(panel, &ev, env, "depth", 0.6);
            let m = [[-k * ang.cos(), 1.0, 0.0], [-k * ang.sin(), 0.0, 1.0]];
            let mut w = unit(&cross3(&v3(m[0][0], m[0][1], m[0][2]), &v3(m[1][0], m[1][1], m[1][2])))
                .unwrap_or(v3(0.0, -1.0, 0.0));
            if w[0] > 0.0 {
                w = scale(&w, -1.0);
            }
            (m, w)
        } else {
            let ang = arg_f64(panel, &ev, env, "angle", 40.0).to_radians();
            let k = arg_f64(panel, &ev, env, "depth", 0.5);
            let tx = arg_f64(panel, &ev, env, "xangle", 0.0).to_radians();
            let m = [
                [tx.cos(), k * ang.cos(), 0.0],
                [tx.sin(), k * ang.sin(), 1.0],
            ];
            let mut w = unit(&cross3(
                &v3(m[0][0], m[0][1], m[0][2]),
                &v3(m[1][0], m[1][1], m[1][2]),
            ))
            .unwrap_or(v3(0.0, 1.0, 0.0));
            if w[1] < 0.0 {
                w = scale(&w, -1.0);
            }
            (m, w)
        };
        let mut m = m;
        let d = [
            arg_f64(panel, &ev, env, "xscale", 1.0),
            arg_f64(panel, &ev, env, "yscale", 1.0),
            arg_f64(panel, &ev, env, "zscale", 1.0),
        ];
        if d.iter().any(|x| (*x - 1.0).abs() >= 1e-9) {
            for row in &mut m {
                row[0] *= d[0];
                row[1] *= d[1];
                row[2] *= d[2];
            }
            let w2 = unit(&v3(w[0] / d[0], w[1] / d[1], w[2] / d[2])).unwrap_or(w.clone());
            w = w2;
        }
        Self { dim, m, w }
    }

    pub fn project(&self, p: &[f64]) -> Point {
        if p.len() == 2 {
            return p.to_vec();
        }
        vec![
            dot(&self.m[0], p),
            dot(&self.m[1], p),
        ]
    }

    pub fn w_dir(&self) -> &Point {
        &self.w
    }
}

#[allow(dead_code)]
pub fn eval_args_f64(args: &HashMap<String, Expr>, ev: &Evaluator, env: &Env, key: &str, d: f64) -> f64 {
    args.get(key)
        .and_then(|e| ev.ev(e, env).ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(d)
}