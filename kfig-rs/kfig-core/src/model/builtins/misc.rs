use std::collections::HashMap;

use crate::error::KFigError;
use crate::geom::Misc;

use super::super::eval::Evaluator;
use super::super::value::{Env, KwArg, Value};

pub const NAMES: &[&str] = &[
    "bag", "balls", "cards", "dice", "coins", "chairs", "boxes", "flipcard",
];

pub fn dispatch(
    name: &str,
    _ev: &Evaluator,
    _env: &Env,
    _args: &[Value],
    _kw: &HashMap<String, KwArg>,
) -> Result<Value, KFigError> {
    Ok(Value::Misc(Misc {
        kind: "asset".into(),
        data: HashMap::from([(String::from("fn"), name.to_string())]),
    }))
}