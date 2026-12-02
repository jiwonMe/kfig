use crate::ast::*;
use crate::constants::{ANNOTS, BUILTIN_FACTS, MEASURES};
use crate::error::KFigError;
use crate::lex::{lex, LexKind};
use crate::parse::Parser;

pub fn parse_line(src: &str, line: u32) -> Result<Option<Stmt>, KFigError> {
    let toks = lex(src, line)?;
    if matches!(toks[0].0, LexKind::End) {
        return Ok(None);
    }
    let mut p = Parser::new(&toks, line);
    let (k, v) = p.peek(0);
    let v = v.as_deref().unwrap_or("");

    if matches!(k, LexKind::Id) && v == "figure" {
        p.nxt();
        let mut mode = "plane".to_string();
        let mut args = std::collections::HashMap::new();
        let p0 = p.peek(0);
        let p1 = p.peek(1);
        if matches!(p0.0, LexKind::Id)
            && p1.1.as_deref() != Some("=")
            && matches!(p0.1.as_deref(), Some("plane") | Some("space"))
        {
            mode = p.nxt().1.clone().unwrap();
        } else if matches!(p0.0, LexKind::Id)
            && p1.1.as_deref() != Some("=")
            && p0.1.as_deref() != Some("mirror")
        {
            mode = p.nxt().1.clone().unwrap();
        }
        while !matches!(p.peek(0).0, LexKind::End) {
            let key = p.nxt().1.clone().unwrap();
            if !p.at("=") {
                args.insert(key, Expr::Num(Num { v: 1.0 }));
            } else {
                p.eat("=")?;
                args.insert(key, p.unary(false)?);
            }
            if p.at(",") {
                p.nxt();
            }
        }
        if mode != "plane" && mode != "space" {
            return Err(KFigError::new(
                line,
                format!("figure mode must be plane or space, got {:?}", mode),
            ));
        }
        let mut st = Stmt::new("figure", line, src);
        st.name = Some(mode);
        st.args = args;
        return Ok(Some(st));
    }

    if matches!(k, LexKind::Id) && v == "param" {
        p.nxt();
        let name = p.nxt().1.clone().unwrap();
        p.eat("in")?;
        let opn = p.nxt().1.clone().unwrap();
        let lo = p.expr(false)?;
        p.eat(",")?;
        let hi = p.expr(false)?;
        let cls = p.nxt().1.clone().unwrap();
        if opn != "(" && opn != "[" || cls != ")" && cls != "]" {
            return Err(KFigError::new(line, "param syntax: param t in (lo, hi)"));
        }
        let mut args = std::collections::HashMap::new();
        args.insert("lo".into(), lo);
        args.insert("hi".into(), hi);
        if p.at("~") {
            p.nxt();
            args.insert("approx".into(), p.expr(false)?);
        }
        if !matches!(p.peek(0).0, LexKind::End) {
            let tail = p.peek(0).1.clone().unwrap_or_default();
            return Err(KFigError::with_hint(
                line,
                format!("unexpected {:?} after param range", tail),
                "param t in (lo, hi) [~ drawn_value]",
            ));
        }
        let mut st = Stmt::new("param", line, src);
        st.name = Some(name);
        st.args = args;
        return Ok(Some(st));
    }

    let mut soft = false;
    if matches!(k, LexKind::Id) && v == "prefer" {
        p.nxt();
        soft = true;
    }

    let e = p.cmpexpr()?;
    let mods = p.parse_mods();
    if !matches!(p.peek(0).0, LexKind::End) {
        let tail = p.peek(0).1.clone().unwrap_or_default();
        return Err(KFigError::with_hint(
            line,
            format!("unexpected {:?}", tail),
            "one statement per line; modifiers (dashed, bold, fill, hidden, arrow ...) go at the end",
        ));
    }

    if let Expr::Cmp(ref cmp) = e {
        let a = cmp.a.as_ref();
        if cmp.op == "==" {
            if let Expr::Name(ref n) = a {
                if !soft {
                    let mut st = Stmt::new("assign", line, src);
                    st.name = Some(n.id.clone());
                    st.expr = Some(cmp.b.as_ref().clone());
                    st.mods = mods;
                    return Ok(Some(st));
                }
            }
            if let Expr::Call(ref call) = a {
                if call.args.len() == 1 {
                    if let Expr::Name(ref vn) = call.args[0] {
                        let starts_lower = vn.id.chars().next().map(|c| c.is_lowercase()).unwrap_or(false);
                        if !MEASURES.contains(call.fn_name.as_str())
                            && starts_lower
                            && !soft
                        {
                            let mut st = Stmt::new("fundef", line, src);
                            st.name = Some(call.fn_name.clone());
                            st.expr = Some(cmp.b.as_ref().clone());
                            st.args.insert("var".into(), Expr::Name(Name { id: vn.id.clone() }));
                            st.mods = mods;
                            return Ok(Some(st));
                        }
                    }
                }
            }
        }
        let mut st = Stmt::new("fact", line, src);
        st.expr = Some(e);
        st.soft = soft;
        return Ok(Some(st));
    }

    if let Expr::Call(ref call) = e {
        if BUILTIN_FACTS.contains(call.fn_name.as_str()) {
            let mut st = Stmt::new("fact", line, src);
            st.expr = Some(e);
            st.soft = soft;
            st.mods = mods;
            return Ok(Some(st));
        }
    }

    if soft {
        return Err(KFigError::new(
            line,
            "`prefer` must be followed by a fact, e.g. prefer angle(B, A, C) = 50deg",
        ));
    }

    if let Expr::Call(ref call) = e {
        if ANNOTS.contains(call.fn_name.as_str()) {
            let mut st = Stmt::new("annot", line, src);
            st.name = Some(call.fn_name.clone());
            st.expr = Some(e);
            st.mods = mods;
            return Ok(Some(st));
        }
    }

    let mut st = Stmt::new("draw", line, src);
    st.expr = Some(e);
    st.mods = mods;
    Ok(Some(st))
}