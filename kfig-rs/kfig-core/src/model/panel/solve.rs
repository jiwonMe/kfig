use md5::{Digest, Md5};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;

use crate::ast::{Call, Expr};
use crate::error::KFigError;

use super::super::solver::{gn_polish, lm_solve, past_solve_deadline, SolveOpts};
use super::solve_score::{degenerate, hard_cost, rank_key, rank_lt, soft_scores};
use super::super::util::{split_seq, BIG, K};
use super::Panel;

fn poly_names(p: &Panel, c: &Call) -> Vec<String> {
    c.args.iter().filter_map(|a| {
        let Expr::Name(n) = a else { return None };
        if let Some(seq) = split_seq(&n.id) {
            if !p.defs.contains_key(&n.id) {
                return Some(seq);
            }
        }
        Some(vec![n.id.clone()])
    }).flatten().collect()
}

fn md5_seed(p: &Panel, seed: u64) -> u64 {
    let mut s = String::new();
    for (i, st) in p.stmts.iter().enumerate() {
        if i > 0 { s.push('|'); }
        s.push_str(&st.src);
    }
    s.push_str(&seed.to_string());
    u64::from_str_radix(&format!("{:x}", Md5::digest(s.as_bytes()))[..8], 16).unwrap()
}

fn sample_x(rng: &mut Pcg64, nv: usize, sig: f64) -> Vec<f64> {
    (0..nv)
        .map(|_| {
            let u1: f64 = rng.gen();
            let u2: f64 = rng.gen();
            sig * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
        })
        .collect()
}

fn prep_panel(p: &mut Panel) {
    p.polys.clear();
    p.base = None;
    for st in &p.draws {
        let Some(Expr::Call(c)) = &st.expr else { continue };
        if matches!(c.fn_name.as_str(), "polygon" | "regular" | "square" | "rectangle") {
            p.polys.push(poly_names(p, c));
        }
    }
    let has_pose = p.facts.iter().any(|st| st.expr.as_ref().is_some_and(|e| matches!(e,
        Expr::Call(c) if matches!(c.fn_name.as_str(), "horizontal" | "vertical" | "ground"))));
    if has_pose { return; }
    if let Some(poly) = p.polys.first().filter(|x| x.len() >= 3) {
        p.base = Some((poly[1].clone(), poly[2].clone()));
    }
    if p.base.is_none() {
        for st in &p.draws {
            let Some(Expr::Call(c)) = &st.expr else { continue };
            if c.fn_name == "segment" && matches!((&c.args[0], &c.args[1]), (Expr::Name(_), Expr::Name(_))) {
                let (Expr::Name(a), Expr::Name(b)) = (&c.args[0], &c.args[1]) else { continue };
                p.base = Some((a.id.clone(), b.id.clone()));
                break;
            }
        }
    }
}

pub fn run(p: &mut Panel, starts: usize, seed: u64) -> Result<(), KFigError> {
    prep_panel(p);
    let nv = p.nvars();
    let mut rng = Pcg64::seed_from_u64(md5_seed(p, seed));
    let mut probe = None;
    for trial in 0..200 {
        let sig = if trial % 5 == 0 {
            1.0
        } else if trial % 3 == 2 {
            6.0
        } else {
            2.5
        };
        let x0 = sample_x(&mut rng, nv, sig);
        match p.env_from(&x0, false) {
            Ok(env) => { p.nprior = p.priors(&env).unwrap_or_default().len(); probe = Some(x0); break; }
            Err(e) if e.is_geo() => {}
            Err(e) => return Err(e),
        }
    }
    if probe.is_none() {
        if nv == 0 { let _ = p.env_from(&[], false); }
        return Err(KFigError::with_hint(0,
            "could not construct the figure for any starting configuration (a construction always fails)",
            "check meet(...) of objects that never intersect, or arguments in the wrong order"));
    }
    let probe = probe.unwrap();
    p.nres = K * p.facts.len() + p.nprior;
    let env = p.env_from(&probe, false)?;
    for st in &p.facts {
        if let Err(e) = p.fact_res(st, &env) {
            if !e.is_geo() {
                return Err(KFigError { line: e.line.max(st.line), msg: e.msg, hint: e.hint, geo: false });
            }
        }
    }
    if nv == 0 { p.x = vec![]; return p.finish().map(|_| ()); }
    let mut best: Option<((f64, usize, f64, f64), Vec<f64>)> = None;
    let mut good = 0usize;
    let lim = |n: usize, t: f64| SolveOpts {
        max_iter: n * (nv + 1),
        ftol: t,
        xtol: t,
        gtol: t,
    };
    for k in 0..starts {
        if past_solve_deadline() {
            break;
        }
        let x0k = if k == 0 { probe.clone() } else if k % 3 == 2 { sample_x(&mut rng, nv, 6.0) } else { sample_x(&mut rng, nv, 2.5) };
        let r0 = if k > 0 { p.residuals(&x0k) } else { vec![] };
        if k > 0 && r0.iter().any(|r| r.abs() >= BIG) {
            continue;
        }
        p.hard_w = 1.0;
        let Ok(s0) = lm_solve(|x| p.residuals(x), &x0k, lim(15, 1e-6)) else { p.hard_w = 10.0; continue };
        p.hard_w = 10.0;
        let Ok(sol) = lm_solve(|x| p.residuals(x), &s0, lim(30, 1e-9)) else { continue };
        let hard = hard_cost(p, &sol);
        let (pref, soft) = soft_scores(p, &sol);
        let key = rank_key(hard, degenerate(p, &sol), pref, soft);
        if key.0 == 0.0 && key.1 == 0 && pref < 1e-6 { good += 1; }
        if best.as_ref().map(|(bk, _)| rank_lt(key, *bk)).unwrap_or(true) { best = Some((key, sol.clone())); }
        if hard <= 1e-12 && k >= 2 { break; }
        if good >= 3 && k >= 5 { break; }
    }
    let (_, best_x) = best.ok_or_else(|| KFigError::new(0, "solver failed: every start hit an impossible construction"))?;
    p.hard_w = 1e4;
    let mut x_pol = if past_solve_deadline() {
        best_x
    } else {
        match lm_solve(|x| p.residuals(x), &best_x, lim(40, 1e-13)) {
            Ok(pol) if hard_cost(p, &pol) <= hard_cost(p, &best_x) + 1e-12 => pol,
            _ => best_x,
        }
    };
    let hc0 = hard_cost(p, &x_pol);
    if hc0 < 0.05 && !past_solve_deadline() {
        let gn_opts = SolveOpts {
            max_iter: 15 * (nv + 1),
            ftol: 1e-14,
            xtol: 1e-14,
            gtol: 1e-14,
        };
        if let Ok(gn) = gn_polish(|x| p.residuals(x), &x_pol, gn_opts) {
            if hard_cost(p, &gn) <= hc0 + 1e-12 {
                x_pol = gn;
            }
        }
    }
    p.x = x_pol;
    p.hard_w = 10.0;
    p.finish().map(|_| ())
}