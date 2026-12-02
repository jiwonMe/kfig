use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use md5::{Digest, Md5};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::ast::*;
use crate::constants::BUILTIN_FACTS;
use crate::error::KFigError;
use crate::geom::{norm, Point, View};
use crate::Stmt;

use super::builtins::builtin_names;
use super::consts::CONSTS;
use super::eval::Evaluator;
use super::facts::fact_res;
use super::solver::{lm_solve, SolveOpts};
use super::util::{is_point_name, names_in_expr, pad, split_seq, BIG, K};
use super::eval_engine::EvalEngine;
use super::value::{Env, UserFn, Value};

pub struct Panel {
    pub mode: String,
    pub args: HashMap<String, Expr>,
    pub stmts: Vec<Stmt>,
    pub index: usize,
    pub dim: usize,
    pub defs: HashMap<String, Stmt>,
    pub def_names: Vec<String>,
    pub params: HashMap<String, Stmt>,
    pub param_names: Vec<String>,
    pub facts: Vec<Stmt>,
    pub draws: Vec<Stmt>,
    pub annots: Vec<Stmt>,
    pub free_points: Vec<String>,
    pub order: Vec<String>,
    pub axes: Option<Stmt>,
    pub hard_w: f64,
    pub warnings: Vec<String>,
    pub x: Vec<f64>,
    pub env: Env,
    pub violations: Vec<(Stmt, f64, Option<String>)>,
    pub dof: Vec<Vec<String>>,
    pub polys: Vec<Vec<String>>,
    pub base: Option<(String, String)>,
    nprior: usize,
    nres: usize,
    rc: Option<Rc<RefCell<Panel>>>,
    pub(crate) engine: Arc<EvalEngine>,
}

impl Panel {
    pub fn new(mode: String, args: HashMap<String, Expr>, stmts: Vec<Stmt>, index: usize) -> Result<Rc<RefCell<Panel>>, KFigError> {
        let dim = if mode == "space" { 3 } else { 2 };
        let mut p = Self {
            mode,
            args,
            stmts,
            index,
            dim,
            defs: HashMap::new(),
            def_names: Vec::new(),
            params: HashMap::new(),
            param_names: Vec::new(),
            facts: Vec::new(),
            draws: Vec::new(),
            annots: Vec::new(),
            free_points: Vec::new(),
            order: Vec::new(),
            axes: None,
            hard_w: 10.0,
            warnings: Vec::new(),
            x: vec![],
            env: HashMap::new(),
            violations: vec![],
            dof: vec![],
            polys: vec![],
            base: None,
            nprior: 0,
            nres: 0,
            rc: None,
            engine: Arc::new(EvalEngine::empty(dim)),
        };
        p.compile()?;
        p.engine = Arc::new(EvalEngine::from_fields(
            p.dim,
            p.free_points.clone(),
            p.params.clone(),
            p.param_names.clone(),
            p.defs.clone(),
            p.def_names.clone(),
            p.order.clone(),
            p.stmts.clone(),
        ));
        let rc = Rc::new(RefCell::new(p));
        rc.borrow_mut().rc = Some(rc.clone());
        Ok(rc)
    }

    pub fn self_rc(&self) -> Rc<RefCell<Panel>> {
        self.rc.clone().expect("rc")
    }

    pub fn wrap_scalar(&self, uf: &UserFn) -> crate::geom::ScalarFn {
        let uf = uf.clone();
        let eng = self.engine.clone();
        Rc::new(move |x| user_scalar_with_engine(&eng, &uf, x))
    }

    pub fn compile(&mut self) -> Result<(), KFigError> {
        compile::run(self)
    }

    pub fn nvars(&self) -> usize {
        self.dim * self.free_points.len() + self.param_names.len()
    }

    pub fn env_from(&self, x: &[f64], _final: bool) -> Result<Env, KFigError> {
        env::build(self, x)
    }

    pub fn view_for(&self, env: &Env) -> View {
        if let Some(v) = self.axes_view(env) {
            return v;
        }
        let pts: Vec<_> = env
            .values()
            .filter_map(|v| v.as_point())
            .filter(|p| p.len() == 2)
            .cloned()
            .collect();
        if pts.is_empty() {
            return ((-12.0, 12.0), (-12.0, 12.0));
        }
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for p in &pts {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let s = ((hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.5).max(10.0);
        ((lo[0] - s, hi[0] + s), (lo[1] - s, hi[1] + s))
    }

    fn axes_view(&self, env: &Env) -> Option<View> {
        let st = self.axes.as_ref()?;
        let misc = if let Some(name) = st.name.as_ref() {
            env.get(name).and_then(|v| {
                if let Value::Misc(m) = v {
                    Some(m.clone())
                } else {
                    None
                }
            })
        } else {
            let expr = st.expr.as_ref()?;
            let ev = Evaluator::new(self);
            ev.ev(expr, env).ok().and_then(|v| {
                if let Value::Misc(m) = v {
                    Some(m)
                } else {
                    None
                }
            })
        }?;
        let xr = misc.data.get("x")?;
        let yr = misc.data.get("y")?;
        let x: Vec<f64> = xr.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        let y: Vec<f64> = yr.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        if x.len() >= 2 && y.len() >= 2 {
            Some(((x[0], x[1]), (y[0], y[1])))
        } else {
            None
        }
    }

    pub fn residuals(&self, x: &[f64]) -> Vec<f64> {
        let env = match self.env_from(x, false) {
            Ok(e) => e,
            Err(_) => return vec![BIG; self.nres.max(1)],
        };
        let mut out = Vec::new();
        for st in &self.facts {
            let rr = fact_res(self, st, &env).unwrap_or_else(|_| vec![BIG; K]);
            let w = if st.soft { 0.3 } else { self.hard_w };
            out.extend(rr.iter().map(|v| w * v));
        }
        let mut pr = self.priors(&env).unwrap_or_else(|_| vec![BIG; self.nprior]);
        pr.resize(self.nprior, 0.0);
        out.extend(pr);
        out.iter_mut().for_each(|v| {
            if !v.is_finite() {
                *v = BIG;
            }
        });
        out
    }

    pub fn priors(&self, env: &Env) -> Result<Vec<f64>, KFigError> {
        priors::compute(self, env)
    }

    pub fn solve(&mut self, starts: usize, seed: u64) -> Result<(), KFigError> {
        solve::run(self, starts, seed)
    }

    pub fn finish(&mut self) -> Result<Env, KFigError> {
        finish::run(self)
    }

    pub fn fact_res(&self, st: &Stmt, env: &Env) -> Result<Vec<f64>, KFigError> {
        fact_res(self, st, env)
    }
}

#[path = "panel/compile.rs"]
pub mod compile;
#[path = "panel/env.rs"]
pub mod env;
#[path = "panel/finish.rs"]
pub mod finish;
#[path = "panel/priors.rs"]
pub mod priors;
#[path = "panel/solve_score.rs"]
pub mod solve_score;
#[path = "panel/solve.rs"]
pub mod solve;

pub fn shim_from_engine(eng: &EvalEngine) -> Panel {
    Panel {
        mode: "plane".into(),
        args: HashMap::new(),
        stmts: eng.stmts.clone(),
        index: 0,
        dim: eng.dim,
        defs: eng.defs.clone(),
        def_names: eng.def_names.clone(),
        params: eng.params.clone(),
        param_names: eng.param_names.clone(),
        facts: vec![],
        draws: vec![],
        annots: vec![],
        free_points: eng.free_points.clone(),
        order: eng.order.clone(),
        axes: None,
        hard_w: 10.0,
        warnings: vec![],
        x: vec![],
        env: HashMap::new(),
        violations: vec![],
        dof: vec![],
        polys: vec![],
        base: None,
        nprior: 0,
        nres: 0,
        rc: None,
        engine: Arc::new(eng.clone()),
    }
}

pub fn user_scalar_with_engine(eng: &EvalEngine, uf: &UserFn, x: f64) -> f64 {
    let shim = shim_from_engine(eng);
    let ev = Evaluator::new(&shim);
    let mut e2 = uf.env.clone();
    e2.insert(uf.var.clone(), Value::Num(x));
    ev.ev(&uf.body, &e2).ok().and_then(|v| v.as_f64()).unwrap_or(f64::NAN)
}