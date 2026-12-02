use once_cell::sync::Lazy;
use regex::Regex;

use crate::ast::Expr;
use crate::Stmt;

pub static POINT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Z](?:[0-9]+|_[A-Za-z0-9]+)?'*$").unwrap());
pub static SEQ_TOK: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[A-Z](?:[0-9]+|_[a-z0-9]+)?'*").unwrap());

pub fn is_point_name(s: &str) -> bool {
    POINT_RE.is_match(s)
}

pub fn split_seq(s: &str) -> Option<Vec<String>> {
    if s.is_empty() || !s.starts_with(|c: char| c.is_uppercase()) {
        return None;
    }
    let toks: Vec<String> = SEQ_TOK
        .find_iter(s)
        .map(|m| m.as_str().to_string())
        .collect();
    if toks.len() >= 2 && toks.concat() == s {
        Some(toks)
    } else {
        None
    }
}

pub fn names_in_expr(n: &Expr, bound: &mut std::collections::HashSet<String>, st: &Stmt) -> Vec<String> {
    let mut out = Vec::new();
    match n {
        Expr::Name(nm) => {
            if !bound.contains(&nm.id) && !super::consts::CONSTS.contains_key(nm.id.as_str()) {
                out.push(nm.id.clone());
            }
        }
        Expr::Call(c) => {
            let mut b = bound.clone();
            if st.kind == "fundef" {
                if let Some(v) = st.args.get("var") {
                    if let Expr::Name(n) = v {
                        b.insert(n.id.clone());
                    }
                }
            }
            if c.fn_name == "curve" {
                b.insert("x".into());
                b.insert("y".into());
            }
            if c.fn_name == "pcurve" {
                if let Some(Expr::Name(n)) = c.args.first() {
                    b.insert(n.id.clone());
                }
            }
            if c.fn_name == "guide" {
                for a in c.args.iter().skip(1) {
                    if let Expr::Name(n) = a {
                        if matches!(n.id.as_str(), "x" | "y" | "both") {
                            continue;
                        }
                    }
                    out.extend(names_in_expr(a, &mut b, st));
                }
                if let Some(a0) = c.args.first() {
                    out.extend(names_in_expr(a0, &mut b, st));
                }
                return out;
            }
            if c.fn_name == "graph"
                && c
                    .args
                    .first()
                    .map(|a| !matches!(a, Expr::Name(_)))
                    .unwrap_or(false)
            {
                b.insert("x".into());
            }
            for a in &c.args {
                out.extend(names_in_expr(a, &mut b, st));
            }
            for (k, v) in &c.kw {
                if matches!(v, Expr::Name(n) if super::consts::SIGNS.contains(n.id.as_str())) {
                    let _ = k;
                    continue;
                }
                out.extend(names_in_expr(v, &mut b, st));
            }
        }
        Expr::BinOp(b) => {
            out.extend(names_in_expr(&b.a, bound, st));
            out.extend(names_in_expr(&b.b, bound, st));
        }
        Expr::Cmp(c) => {
            out.extend(names_in_expr(&c.a, bound, st));
            out.extend(names_in_expr(&c.b, bound, st));
        }
        Expr::Neg(x) => out.extend(names_in_expr(&x.a, bound, st)),
        Expr::Abs(x) => out.extend(names_in_expr(&x.a, bound, st)),
        Expr::Tuple(t) => {
            for i in &t.items {
                out.extend(names_in_expr(i, bound, st));
            }
        }
        Expr::List(t) => {
            for i in &t.items {
                out.extend(names_in_expr(i, bound, st));
            }
        }
        _ => {}
    }
    if st.kind == "fundef" && std::ptr::eq(n, st.expr.as_ref().unwrap_or(&Expr::Num(crate::ast::Num { v: 0.0 }))) {
        if let Some(vname) = st.args.get("var").and_then(|e| {
            if let Expr::Name(n) = e {
                Some(n.id.clone())
            } else {
                None
            }
        }) {
            out.retain(|o| o != &vname && o != "x");
        }
    }
    out
}

pub fn hinge(v: f64) -> f64 {
    0.0_f64.max(v)
}

pub const K: usize = 4;
pub const BIG: f64 = 1e3;

pub fn pad(r: &[f64]) -> Vec<f64> {
    let mut out: Vec<f64> = r.iter().copied().take(K).collect();
    while out.len() < K {
        out.push(0.0);
    }
    out
}

pub fn sigmoid(u: f64) -> f64 {
    1.0 / (1.0 + (-u.clamp(-60.0, 60.0)).exp())
}