use std::collections::HashMap;

use crate::Stmt;

#[derive(Clone)]
pub struct EvalEngine {
    pub dim: usize,
    pub free_points: Vec<String>,
    pub params: HashMap<String, Stmt>,
    pub param_names: Vec<String>,
    pub defs: HashMap<String, Stmt>,
    pub def_names: Vec<String>,
    pub order: Vec<String>,
    pub stmts: Vec<Stmt>,
}

impl EvalEngine {
    pub fn empty(dim: usize) -> Self {
        Self {
            dim,
            free_points: vec![],
            params: HashMap::new(),
            param_names: vec![],
            defs: HashMap::new(),
            def_names: vec![],
            order: vec![],
            stmts: vec![],
        }
    }

    pub fn from_fields(
        dim: usize,
        free_points: Vec<String>,
        params: HashMap<String, Stmt>,
        param_names: Vec<String>,
        defs: HashMap<String, Stmt>,
        def_names: Vec<String>,
        order: Vec<String>,
        stmts: Vec<Stmt>,
    ) -> Self {
        Self {
            dim,
            free_points,
            params,
            param_names,
            defs,
            def_names,
            order,
            stmts,
        }
    }
}