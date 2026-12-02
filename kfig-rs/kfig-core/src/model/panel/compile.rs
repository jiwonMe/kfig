use std::collections::{HashMap, HashSet};

use strsim::jaro_winkler;

use crate::ast::*;
use crate::constants::BUILTIN_FACTS;
use crate::error::KFigError;
use crate::Stmt;

use super::super::builtins::builtin_names;
use super::super::consts::CONSTS;
use super::super::util::{is_point_name, names_in_expr, split_seq};
use super::Panel;

fn track_def(p: &mut Panel, nm: String, st: Stmt) {
    if !p.defs.contains_key(&nm) {
        p.def_names.push(nm.clone());
    }
    p.defs.insert(nm, st);
}

fn track_param(p: &mut Panel, nm: String, st: Stmt) {
    if !p.params.contains_key(&nm) {
        p.param_names.push(nm.clone());
    }
    p.params.insert(nm, st);
}

pub fn run(p: &mut Panel) -> Result<(), KFigError> {
    p.defs.clear();
    p.def_names.clear();
    p.params.clear();
    p.param_names.clear();
    p.facts.clear();
    p.draws.clear();
    p.annots.clear();
    for st in p.stmts.clone() {
        match st.kind.as_str() {
            "param" => {
                if let Some(n) = &st.name {
                    track_param(p, n.clone(), st.clone());
                }
            }
            "assign" | "fundef" => {
                let name = st.name.clone().ok_or_else(|| KFigError::new(st.line, "missing name"))?;
                if p.defs.contains_key(&name) || p.params.contains_key(&name) {
                    return Err(KFigError::with_hint(
                        st.line,
                        format!("{name:?} is defined twice"),
                        "each name gets exactly one definition",
                    ));
                }
                if CONSTS.contains_key(name.as_str()) || builtin_names().any(|b| b == name) {
                    return Err(KFigError::new(st.line, format!("{name:?} is a reserved name")));
                }
                track_def(p, name, st.clone());
                if st.kind == "assign" {
                    if let Some(Expr::Call(c)) = &st.expr {
                        if c.fn_name == "axes" {
                            p.axes = Some(st.clone());
                        }
                    }
                    shape_defs(p, &st)?;
                    p.draws.push(st.clone());
                }
            }
            "fact" => p.facts.push(st.clone()),
            "annot" => p.annots.push(st.clone()),
            "draw" => {
                if let Some(Expr::Call(c)) = &st.expr {
                    if c.fn_name == "axes" {
                        p.axes = Some(st.clone());
                    }
                    shape_defs(p, &st)?;
                }
                p.draws.push(st.clone());
            }
            _ => {}
        }
    }
    eliminate(p)?;
    collect_free(p)?;
    p.order = toposort(p)?;
    Ok(())
}

fn on_elim_skip(p: &Panel, x: &Expr) -> bool {
    match x {
        Expr::Call(c) => matches!(c.fn_name.as_str(), "curve" | "polygon" | "plane"),
        Expr::Name(n) => match p.defs.get(&n.id) {
            None => true,
            Some(d) => d.expr.as_ref().is_some_and(|e| {
                matches!(
                    e,
                    Expr::Call(cc) if matches!(
                        cc.fn_name.as_str(),
                        "curve" | "polygon" | "plane" | "regular" | "square" | "rectangle"
                    )
                )
            }),
        },
        _ => false,
    }
}

fn deps_closure(p: &Panel, seeds: &[String]) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut stack: Vec<String> = seeds.to_vec();
    while let Some(n) = stack.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        if let Some(seq) = split_seq(&n) {
            if !p.defs.contains_key(&n) {
                stack.extend(seq);
                continue;
            }
        }
        let Some(st) = p.defs.get(&n) else { continue };
        let mut bound = HashSet::new();
        if st.kind == "fundef" {
            if let Some(Expr::Name(v)) = st.args.get("var") {
                bound.insert(v.id.clone());
            }
        }
        if let Some(e) = &st.expr {
            for d in names_in_expr(e, &mut bound, st) {
                stack.push(d);
            }
        }
    }
    seen
}

fn eliminate(p: &mut Panel) -> Result<(), KFigError> {
    if p.dim != 2 {
        return Ok(());
    }
    let snapshot = p.facts.clone();
    for (fi, st) in snapshot.iter().enumerate() {
        let Some(Expr::Call(c)) = &st.expr else { continue };
        if st.soft || st.eliminated || c.fn_name != "on" || c.args.len() != 2 {
            continue;
        }
        let Expr::Name(pn) = &c.args[0] else { continue };
        if !is_point_name(&pn.id) || p.defs.contains_key(&pn.id) {
            continue;
        }
        if on_elim_skip(p, &c.args[1]) {
            continue;
        }
        let xdeps = names_in_expr(&c.args[1], &mut HashSet::new(), st);
        if deps_closure(p, &xdeps).contains(&pn.id) {
            continue;
        }
        let u = format!("_u_{}", pn.id);
        track_param(
            p,
            u.clone(),
            Stmt {
                kind: "param".into(),
                line: st.line,
                src: st.src.clone(),
                name: Some(u.clone()),
                expr: None,
                args: {
                    let mut m = HashMap::new();
                    m.insert("raw".into(), Expr::Num(Num { v: 1.0 }));
                    m
                },
                mods: vec![],
                soft: false,
                eliminated: false,
            },
        );
        track_def(
            p,
            pn.id.clone(),
            Stmt {
                kind: "assign".into(),
                line: st.line,
                src: st.src.clone(),
                name: Some(pn.id.clone()),
                expr: Some(Expr::Call(Call {
                    fn_name: "_onpar".into(),
                    args: vec![c.args[1].clone(), Expr::Name(Name { id: u })],
                    kw: HashMap::new(),
                })),
                args: HashMap::new(),
                mods: vec![],
                soft: false,
                eliminated: false,
            },
        );
        p.facts[fi].eliminated = true;
    }
    Ok(())
}

fn collect_free(p: &mut Panel) -> Result<(), KFigError> {
    let mut used = Vec::new();
    let bound = HashSet::new();
    for st in p.stmts.clone() {
        if let Some(e) = &st.expr {
            for nm in names_in_expr(e, &mut bound.clone(), &st) {
                used.push((nm, st.line));
            }
        }
    }
    let mut seen = HashSet::new();
    p.free_points.clear();
    for (nm, line) in used {
        if p.defs.contains_key(&nm) || p.params.contains_key(&nm) || seen.contains(&nm) {
            continue;
        }
        if is_point_name(&nm) {
            seen.insert(nm.clone());
            p.free_points.push(nm);
        } else if let Some(seq) = split_seq(&nm) {
            for s in seq {
                if !p.defs.contains_key(&s) && !seen.contains(&s) {
                    seen.insert(s.clone());
                    p.free_points.push(s);
                }
            }
        } else if !CONSTS.contains_key(nm.as_str()) {
            let close: Vec<_> = p
                .defs
                .keys()
                .chain(p.free_points.iter())
                .filter(|n| jaro_winkler(n, &nm) > 0.85)
                .take(3)
                .cloned()
                .collect();
            let hint = if close.is_empty() {
                "points are Capitalised (A, P1, O_1, B'); helpers must be defined before use with name = ..."
                    .into()
            } else {
                format!("did you mean {}? points are Capitalised...", close.join(", "))
            };
            return Err(KFigError::with_hint(line, format!("unknown name {nm:?}"), hint));
        }
    }
    Ok(())
}

fn toposort(p: &Panel) -> Result<Vec<String>, KFigError> {
    let mut deps: HashMap<String, HashSet<String>> = HashMap::new();
    for (nm, st) in &p.defs {
        let mut ns = HashSet::new();
        if let Some(e) = &st.expr {
            for d in names_in_expr(e, &mut HashSet::new(), st) {
                if p.defs.contains_key(&d) {
                    ns.insert(d);
                }
            }
            if let Expr::Call(c) = e {
                if p.defs.contains_key(&c.fn_name) {
                    ns.insert(c.fn_name.clone());
                }
            }
        }
        deps.insert(nm.clone(), ns);
    }
    let mut order = Vec::new();
    let mut state: HashMap<String, u8> = HashMap::new();
    fn visit(
        n: &str,
        deps: &HashMap<String, HashSet<String>>,
        state: &mut HashMap<String, u8>,
        order: &mut Vec<String>,
        stack: &mut Vec<String>,
        defs: &HashMap<String, Stmt>,
    ) -> Result<(), KFigError> {
        match state.get(n).copied().unwrap_or(0) {
            2 => return Ok(()),
            1 => {
                let line = defs.get(n).map(|s| s.line).unwrap_or(0);
                return Err(KFigError::new(
                    line,
                    format!("circular definition: {} -> {}", stack.join(" -> "), n),
                ));
            }
            _ => {}
        }
        state.insert(n.to_string(), 1);
        stack.push(n.to_string());
        if let Some(d) = deps.get(n) {
            let mut ds: Vec<_> = d.iter().cloned().collect();
            ds.sort();
            for x in ds {
                visit(&x, deps, state, order, stack, defs)?;
            }
        }
        stack.pop();
        state.insert(n.to_string(), 2);
        order.push(n.to_string());
        Ok(())
    }
    let mut stack = Vec::new();
    for n in &p.def_names {
        visit(n, &deps, &mut state, &mut order, &mut stack, &p.defs)?;
    }
    Ok(order)
}

fn shape_defs(p: &mut Panel, st: &Stmt) -> Result<(), KFigError> {
    let Some(Expr::Call(c)) = st.expr.as_ref() else {
        return Ok(());
    };
    let names: Vec<_> = c
        .args
        .iter()
        .filter_map(|a| {
            if let Expr::Name(n) = a {
                Some(n.id.clone())
            } else {
                None
            }
        })
        .collect();
    match c.fn_name.as_str() {
        "regular" | "square" => {
            let n = names.len();
            if n < 3 || names.len() != c.args.len() {
                return Err(KFigError::new(
                    st.line,
                    format!("{}() takes vertex names in counter-clockwise order", c.fn_name),
                ));
            }
            for k in 2..n {
                add_def(
                    p,
                    &names[k],
                    Expr::Call(Call {
                        fn_name: "_regvert".into(),
                        args: vec![
                            Expr::Name(Name { id: names[0].clone() }),
                            Expr::Name(Name { id: names[1].clone() }),
                            Expr::Num(Num { v: k as f64 }),
                            Expr::Num(Num { v: n as f64 }),
                        ],
                        kw: HashMap::new(),
                    }),
                    st,
                )?;
            }
        }
        "rectangle" => {
            if names.len() != 4 {
                return Err(KFigError::new(st.line, "rectangle(A, B, C, D) takes 4 vertices"));
            }
            let h = if let Some(he) = c.kw.get("height") {
                he.clone()
            } else {
                let pn = format!("_h{}", st.line);
                track_param(
                    p,
                    pn.clone(),
                    Stmt {
                        kind: "param".into(),
                        line: st.line,
                        src: st.src.clone(),
                        name: Some(pn.clone()),
                        expr: None,
                        args: {
                            let mut m = HashMap::new();
                            m.insert("lo".into(), Expr::Num(Num { v: 0.0 }));
                            m.insert("hi".into(), Expr::Num(Num { v: 1e6 }));
                            m
                        },
                        mods: vec![],
                        soft: false,
                        eliminated: false,
                    },
                );
                Expr::Name(Name { id: pn })
            };
            add_def(
                p,
                &names[2],
                Expr::Call(Call {
                    fn_name: "_rectvert".into(),
                    args: vec![
                        Expr::Name(Name { id: names[0].clone() }),
                        Expr::Name(Name { id: names[1].clone() }),
                        h.clone(),
                        Expr::Num(Num { v: 2.0 }),
                    ],
                    kw: HashMap::new(),
                }),
                st,
            )?;
            add_def(
                p,
                &names[3],
                Expr::Call(Call {
                    fn_name: "_rectvert".into(),
                    args: vec![
                        Expr::Name(Name { id: names[0].clone() }),
                        Expr::Name(Name { id: names[1].clone() }),
                        h,
                        Expr::Num(Num { v: 3.0 }),
                    ],
                    kw: HashMap::new(),
                }),
                st,
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn add_def(p: &mut Panel, nm: &str, expr: Expr, st: &Stmt) -> Result<(), KFigError> {
    if p.defs.contains_key(nm) {
        return Err(KFigError::new(
            st.line,
            format!("{nm:?} is already defined; a shape constructor defines it here"),
        ));
    }
    track_def(
        p,
        nm.to_string(),
        Stmt {
            kind: "assign".into(),
            line: st.line,
            src: st.src.clone(),
            name: Some(nm.to_string()),
            expr: Some(expr),
            args: HashMap::new(),
            mods: vec![],
            soft: false,
            eliminated: false,
        },
    );
    Ok(())
}