use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Num {
    pub v: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Str {
    pub v: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Name {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub fn_name: String,
    pub args: Vec<Expr>,
    pub kw: HashMap<String, Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinOp {
    pub op: String,
    pub a: Box<Expr>,
    pub b: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Neg {
    pub a: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tuple {
    pub items: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub items: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Abs {
    pub a: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cmp {
    pub op: String,
    pub a: Box<Expr>,
    pub b: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(Num),
    Str(Str),
    Name(Name),
    Call(Call),
    BinOp(BinOp),
    Neg(Neg),
    Tuple(Tuple),
    List(List),
    Abs(Abs),
    Cmp(Cmp),
}

impl Expr {
    pub fn as_cmp(&self) -> Option<&Cmp> {
        match self {
            Expr::Cmp(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_call(&self) -> Option<&Call> {
        match self {
            Expr::Call(c) => Some(c),
            _ => None,
        }
    }

    pub fn cmp_op_a(&self) -> Option<(&str, &Expr)> {
        self.as_cmp().map(|c| (c.op.as_str(), c.a.as_ref()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: String,
    pub line: u32,
    pub src: String,
    pub name: Option<String>,
    pub expr: Option<Expr>,
    pub args: HashMap<String, Expr>,
    pub mods: Vec<String>,
    pub soft: bool,
    pub eliminated: bool,
}

impl Stmt {
    pub fn new(kind: impl Into<String>, line: u32, src: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            line,
            src: src.into(),
            name: None,
            expr: None,
            args: HashMap::new(),
            mods: Vec::new(),
            soft: false,
            eliminated: false,
        }
    }
}