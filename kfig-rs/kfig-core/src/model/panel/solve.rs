use md5::{Digest, Md5};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::ast::{Call, Expr};
use crate::error::KFigError;

use super::super::solver::{lm_solve, SolveOpts};
use super::super::util::{split_seq, BIG};
use super::Panel;

fn poly_names(p: &Panel, c: &Call) -> Vec<String> {
    let mut names = Vec::new();
    for a in &c.args {
        let Expr::Name(n) = a else { continue };
        if let Some(seq) = split_seq(&n.id) {
            if !p.defs.contains_key(&n.id) {
                names.extend(seq);
                continue;
            }
        }
        names.push(n.id.clone());
    }
    names
}

pub fn run(p: &mut Panel, starts: usize, seed: u64) -> Result<(), KFigError> {
    p.polys.clear();
    p.base = None;
    for st in &p.draws {
        let Some(Expr::Call(c)) = &st.expr else { continue };
        if matches!(
            c.fn_name.as_str(),
            "polygon" | "regular" | "square" | "rectangle"
        ) {
            p.polys.push(poly_names(p, c));
        }
    }
    let has_pose = p.facts.iter().any(|st| {
        st.expr.as_ref().is_some_and(|e| {
            matches!(
                e,
                Expr::Call(c) if matches!(c.fn_name.as_str(), "horizontal" | "vertical" | "ground")
            )
        })
    });
    if !has_pose {
        if let Some(poly) = p.polys.first() {
            if poly.len() >= 3 {
                p.base = Some((poly[1].clone(), poly[2].clone()));
            }
        }
        if p.base.is_none() {
            for st in &p.draws {
                let Some(Expr::Call(c)) = &st.expr else { continue };
                if c.fn_name == "segment"
                    && c.args.len() == 2
                    && matches!(&c.args[0], Expr::Name(_))
                    && matches!(&c.args[1], Expr::Name(_))
                {
                    let Expr::Name(a) = &c.args[0] else { continue };
                    let Expr::Name(b) = &c.args[1] else { continue };
                    p.base = Some((a.id.clone(), b.id.clone()));
                    break;
                }
            }
        }
    }
    let nv = p.nvars();
    let mut h = Md5::new();
    for s in &p.stmts {
        h.update(s.src.as_bytes());
    }
    h.update(seed.to_string().as_bytes());
    let seed_u64 = u64::from_le_bytes(h.finalize()[..8].try_into().unwrap());
    let mut rng = ChaCha8Rng::seed_from_u64(seed_u64);
    let mut probe = None;
    for _ in 0..200 {
        let x0: Vec<f64> = (0..nv)
            .map(|_| {
                let z: f64 = (0..12).map(|_| rng.gen::<f64>()).sum::<f64>() - 6.0;
                z * 2.5
            })
            .collect();
        match p.env_from(&x0, false) {
            Ok(env) => {
                p.nprior = p.priors(&env).unwrap_or_default().len();
                probe = Some(x0);
                break;
            }
            Err(e) if e.is_geo() => continue,
            Err(e) => return Err(e),
        }
    }
    let x0 = probe.ok_or_else(|| {
        KFigError::with_hint(
            0,
            "could not construct the figure for any starting configuration",
            "check meet(...) of objects that never intersect",
        )
    })?;
    p.nres = 4 * p.facts.len() + p.nprior;
    if nv == 0 {
        p.x = vec![];
        p.cost_finish()?;
        return Ok(());
    }
    let mut best: Option<(Vec<f64>, f64)> = None;
    for k in 0..starts {
        let mut x0k = if k == 0 {
            x0.clone()
        } else if k % 3 == 2 {
            (0..nv)
                .map(|_| (rng.gen::<f64>() + rng.gen::<f64>() - 1.0) * 6.0)
                .collect()
        } else {
            (0..nv)
                .map(|_| {
                    let z: f64 = (0..12).map(|_| rng.gen::<f64>()).sum::<f64>() - 6.0;
                    z * 2.5
                })
                .collect()
        };
        if p.residuals(&x0k).iter().any(|r| r.abs() >= BIG) && k > 0 {
            continue;
        }
        p.hard_w = 1.0;
        if let Ok(s0) = lm_solve(
            |x| p.residuals(x),
            &x0k,
            SolveOpts {
                max_iter: 15 * (nv + 1),
                ..Default::default()
            },
        ) {
            x0k = s0;
        }
        p.hard_w = 10.0;
        let Ok(sol) = lm_solve(
            |x| p.residuals(x),
            &x0k,
            SolveOpts {
                max_iter: 30 * (nv + 1),
                ..Default::default()
            },
        ) else {
            continue;
        };
        let cost = hard_cost(p, &sol);
        if best.as_ref().map(|(_, c)| cost < *c).unwrap_or(true) {
            best = Some((sol, cost));
        }
    }
    let best_x = best
        .ok_or_else(|| KFigError::new(0, "solver failed: every start hit an impossible construction"))?
        .0;
    p.hard_w = 1e4;
    if let Ok(pol) = lm_solve(
        |x| p.residuals(x),
        &best_x,
        SolveOpts {
            max_iter: 40 * (nv + 1),
            ftol: 1e-13,
            ..Default::default()
        },
    ) {
        if hard_cost(p, &pol) <= hard_cost(p, &best_x) + 1e-12 {
            p.x = pol;
        } else {
            p.x = best_x;
        }
    } else {
        p.x = best_x;
    }
    p.hard_w = 10.0;
    p.finish()?;
    Ok(())
}

fn hard_cost(p: &Panel, x: &[f64]) -> f64 {
    let r = p.residuals(x);
    let mut s = 0.0;
    for (i, st) in p.facts.iter().enumerate() {
        if !st.soft {
            let chunk = &r[i * 4..(i + 1) * 4];
            s += chunk.iter().map(|v| (v / p.hard_w).powi(2)).sum::<f64>();
        }
    }
    s
}

impl Panel {
    fn cost_finish(&mut self) -> Result<(), KFigError> {
        self.finish()?;
        Ok(())
    }
}