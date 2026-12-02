mod expr;

use crate::constants::MODIFIERS;
use crate::error::KFigError;
use crate::lex::{LexKind, Token};

pub struct Parser<'a> {
    pub t: &'a [Token],
    pub i: usize,
    pub line: u32,
}

impl<'a> Parser<'a> {
    pub fn new(toks: &'a [Token], line: u32) -> Self {
        Self { t: toks, i: 0, line }
    }

    pub fn peek(&self, k: usize) -> &(LexKind, Option<String>) {
        &self.t[self.i + k]
    }

    pub fn nxt(&mut self) -> &(LexKind, Option<String>) {
        let t = &self.t[self.i];
        self.i += 1;
        t
    }

    pub fn at(&self, v: &str) -> bool {
        let (k, val) = self.peek(0);
        val.as_deref() == Some(v) && matches!(k, LexKind::Op | LexKind::Id)
    }

    pub fn eat(&mut self, v: &str) -> Result<(), KFigError> {
        if !self.at(v) {
            let got = self.peek(0).1.clone().unwrap_or_default();
            return Err(KFigError::new(self.line, format!("expected {:?} but found {:?}", v, got)));
        }
        self.nxt();
        Ok(())
    }

    pub fn expr(&mut self, in_abs: bool) -> Result<crate::ast::Expr, KFigError> {
        self.sum(in_abs)
    }

    pub fn parse_mods(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        while matches!(self.peek(0).0, LexKind::Id) {
            let v = self.peek(0).1.as_deref().unwrap_or("");
            if !MODIFIERS.contains(v) {
                break;
            }
            out.push(self.nxt().1.clone().unwrap());
        }
        out
    }
}