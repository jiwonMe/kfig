use std::collections::HashMap;

use crate::ast::*;
use crate::constants::is_modifier;
use crate::error::KFigError;
use crate::lex::LexKind;
use crate::parse::Parser;

impl<'a> Parser<'a> {
    pub(crate) fn sum(&mut self, in_abs: bool) -> Result<Expr, KFigError> {
        let mut a = self.prod(in_abs)?;
        while matches!(self.peek(0).0, LexKind::Op)
            && matches!(self.peek(0).1.as_deref(), Some("+") | Some("-"))
        {
            let op = self.nxt().1.clone().unwrap();
            let b = self.prod(in_abs)?;
            a = Expr::BinOp(BinOp {
                op,
                a: Box::new(a),
                b: Box::new(b),
            });
        }
        Ok(a)
    }

    fn prod(&mut self, in_abs: bool) -> Result<Expr, KFigError> {
        let mut a = self.unary(in_abs)?;
        loop {
            let (k, v_owned) = {
                let (k, v) = self.peek(0);
                (k.clone(), v.clone())
            };
            let v = match &v_owned {
                Some(s) => s.as_str(),
                None => break,
            };
            if matches!(k, LexKind::Op) && (v == "*" || v == "/") {
                self.nxt();
                a = Expr::BinOp(BinOp {
                    op: v.to_string(),
                    a: Box::new(a),
                    b: Box::new(self.unary(in_abs)?),
                });
            } else if matches!(k, LexKind::Id | LexKind::Num)
                || (matches!(k, LexKind::Op) && v == "(")
                || (matches!(k, LexKind::Op) && v == "|" && !in_abs)
            {
                if matches!(k, LexKind::Id) && is_modifier(v) {
                    break;
                }
                if matches!(k, LexKind::Id) && matches!(v, "in" | "if" | "else") {
                    break;
                }
                a = Expr::BinOp(BinOp {
                    op: "*".into(),
                    a: Box::new(a),
                    b: Box::new(self.unary(in_abs)?),
                });
            } else {
                break;
            }
        }
        Ok(a)
    }

    pub fn unary(&mut self, in_abs: bool) -> Result<Expr, KFigError> {
        if self.at("-") {
            self.nxt();
            return Ok(Expr::Neg(Neg {
                a: Box::new(self.unary(in_abs)?),
            }));
        }
        if self.at("+") {
            self.nxt();
            return self.unary(in_abs);
        }
        self.power(in_abs)
    }

    fn power(&mut self, in_abs: bool) -> Result<Expr, KFigError> {
        let mut a = self.postfix(in_abs)?;
        if self.at("^") {
            self.nxt();
            a = Expr::BinOp(BinOp {
                op: "^".into(),
                a: Box::new(a),
                b: Box::new(self.unary(in_abs)?),
            });
        }
        Ok(a)
    }

    fn postfix(&mut self, in_abs: bool) -> Result<Expr, KFigError> {
        let mut a = self.atom(in_abs)?;
        loop {
            let (k, v) = self.peek(0);
            let v = match v {
                Some(s) => s.as_str(),
                None => break,
            };
            if matches!(k, LexKind::Id) && v == "deg" || matches!(k, LexKind::Op) && v == "°" {
                self.nxt();
                a = Expr::BinOp(BinOp {
                    op: "*".into(),
                    a: Box::new(a),
                    b: Box::new(Expr::Name(Name { id: "deg".into() })),
                });
            } else {
                break;
            }
        }
        Ok(a)
    }

    fn atom(&mut self, _in_abs: bool) -> Result<Expr, KFigError> {
        let (k, v) = self.nxt();
        let v = v.clone().unwrap_or_default();
        match k {
            LexKind::Num => Ok(Expr::Num(Num {
                v: v.parse().unwrap_or(0.0),
            })),
            LexKind::Str => Ok(Expr::Str(Str { v })),
            LexKind::Op if v == "∠" => {
                let (_, v2) = self.nxt();
                let id = v2.clone().unwrap_or_default();
                Ok(Expr::Call(Call {
                    fn_name: "angle".into(),
                    args: vec![Expr::Name(Name { id })],
                    kw: HashMap::new(),
                }))
            }
            LexKind::Id => {
                if self.at("(") {
                    self.nxt();
                    let (args, kw) = self.arglist(")", true)?;
                    return Ok(Expr::Call(Call {
                        fn_name: v,
                        args,
                        kw,
                    }));
                }
                Ok(Expr::Name(Name { id: v }))
            }
            LexKind::Op if v == "(" => {
                let (items, _) = self.arglist(")", false)?;
                if items.len() == 1 {
                    Ok(items.into_iter().next().unwrap())
                } else {
                    Ok(Expr::Tuple(Tuple { items }))
                }
            }
            LexKind::Op if v == "[" => {
                let (items, _) = self.arglist("]", false)?;
                Ok(Expr::List(List { items }))
            }
            LexKind::Op if v == "|" => {
                let e = self.expr(true)?;
                self.eat("|")?;
                Ok(Expr::Abs(Abs { a: Box::new(e) }))
            }
            _ => Err(KFigError::new(
                self.line,
                format!("unexpected {:?} in expression", v),
            )),
        }
    }

    fn arglist(&mut self, close: &str, allow_kw: bool) -> Result<(Vec<Expr>, HashMap<String, Expr>), KFigError> {
        let mut args = Vec::new();
        let mut kw = HashMap::new();
        if self.at(close) {
            self.nxt();
            return Ok((args, kw));
        }
        loop {
            if allow_kw
                && matches!(self.peek(0).0, LexKind::Id)
                && self.peek(1).1.as_deref() == Some("=")
                && matches!(self.peek(1).0, LexKind::Op)
            {
                let key = self.nxt().1.clone().unwrap();
                self.nxt();
                kw.insert(key, self.cmpexpr()?);
            } else {
                if !kw.is_empty() {
                    return Err(KFigError::new(
                        self.line,
                        "positional argument after keyword argument",
                    ));
                }
                args.push(self.cmpexpr()?);
            }
            if self.at(",") {
                self.nxt();
                continue;
            }
            self.eat(close)?;
            return Ok((args, kw));
        }
    }

    pub fn cmpexpr(&mut self) -> Result<Expr, KFigError> {
        let a = self.expr(false)?;
        let (k, v) = self.peek(0);
        if matches!(k, LexKind::Op)
            && matches!(
                v.as_deref(),
                Some("<") | Some(">") | Some("<=") | Some(">=") | Some("==") | Some("!=") | Some("=")
            )
        {
            let v = self.nxt().1.clone().unwrap();
            let b = self.expr(false)?;
            let op = if v == "=" { "==" } else { v.as_str() };
            let mut c = Expr::Cmp(Cmp {
                op: op.to_string(),
                a: Box::new(a),
                b: Box::new(b),
            });
            let (k2, v2) = self.peek(0);
            if matches!(k2, LexKind::Op) && matches!(v2.as_deref(), Some("<") | Some(">") | Some("<=") | Some(">=")) {
                let v2 = self.nxt().1.clone().unwrap();
                let b_ref = match &c {
                    Expr::Cmp(cmp) => cmp.b.clone(),
                    _ => unreachable!(),
                };
                let d = self.expr(false)?;
                c = Expr::Call(Call {
                    fn_name: "and".into(),
                    args: vec![
                        c,
                        Expr::Cmp(Cmp {
                            op: v2,
                            a: b_ref,
                            b: Box::new(d),
                        }),
                    ],
                    kw: HashMap::new(),
                });
            }
            if self.at(":") {
                self.nxt();
                let val = self.expr(false)?;
                return Ok(Expr::Call(Call {
                    fn_name: "case".into(),
                    args: vec![c, val],
                    kw: HashMap::new(),
                }));
            }
            return Ok(c);
        }
        if self.at(":") {
            self.nxt();
            let val = self.expr(false)?;
            return Ok(Expr::Call(Call {
                fn_name: "case".into(),
                args: vec![a, val],
                kw: HashMap::new(),
            }));
        }
        Ok(a)
    }
}