use std::collections::HashMap;

use crate::Stmt;

#[derive(Clone)]
pub struct EvalEngine {
    pub dim: usize,
    pub free_points: Vec<String>,
    pub params: HashMap<String, Stmt>,
    pub defs: HashMap<String, Stmt>,
    pub order: Vec<String>,
    pub stmts: Vec<Stmt>,
}

impl EvalEngine {
    pub fn empty(dim: usize) -> Self {
        Self {
            dim,
            free_points: vec![],
            params: HashMap::new(),
            defs: HashMap::new(),
            order: vec![],
            stmts: vec![],
        }
    }

    pub fn from_fields(
        dim: usize,
        free_points: Vec<String>,
        params: HashMap<String, Stmt>,
        defs: HashMap<String, Stmt>,
        order: Vec<String>,
        stmts: Vec<Stmt>,
    ) -> Self {
        Self {
            dim,
            free_points,
            params,
            defs,
            order,
            stmts,
        }
    }
}