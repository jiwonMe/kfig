use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::Expr;
use crate::error::KFigError;
use crate::program::parse_program;
use crate::Stmt;

use super::panel::Panel;

pub fn build(text: &str) -> Result<Vec<Rc<RefCell<Panel>>>, KFigError> {
    let stmts = parse_program(text)?;
    let mut panels = Vec::new();
    let mut cur: Vec<Stmt> = Vec::new();
    let mut mode = "plane".to_string();
    let mut args = HashMap::new();
    for st in stmts {
        if st.kind == "figure" {
            if !cur.is_empty() || !panels.is_empty() {
                panels.push(Panel::new(mode.clone(), args.clone(), cur, panels.len())?);
            }
            mode = st.name.clone().unwrap_or_else(|| "plane".into());
            args = st.args.clone();
            cur = Vec::new();
            continue;
        }
        cur.push(st);
    }
    if !cur.is_empty() || panels.is_empty() {
        panels.push(Panel::new(mode, args, cur, panels.len())?);
    }
    Ok(panels)
}