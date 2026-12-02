use std::collections::HashMap;

use crate::error::KFigError;
use crate::model::Value;

use super::art::Art;
use super::bag::{bag, balls};
use super::boxes::boxes;
use super::cards::cards;
use super::chairs::chairs;
use super::coins::coins;
use super::dice::dice;
use super::flipcard::flipcard;
use super::params::AssetPayload;

pub fn draw_asset(a: &mut Art, payload: &AssetPayload) -> Result<(), KFigError> {
    let kw = &payload.kw;
    let args = &payload.args;
    match payload.name {
        "bag" => bag(a, kw, args),
        "balls" => balls(a, kw, args),
        "cards" => cards(a, kw, args),
        "dice" => dice(a, kw, args),
        "coins" => coins(a, kw, args),
        "chairs" => chairs(a, kw, args),
        "boxes" => boxes(a, kw, args),
        "flipcard" => flipcard(a, kw, args),
        _ => {
            return Err(KFigError::with_hint(
                0,
                format!("unknown asset {}", payload.name),
                "see Illustrations in the KFIG reference",
            ));
        }
    }
    Ok(())
}

pub fn draw_by_name(a: &mut Art, name: &str, kw: HashMap<String, Value>, args: Vec<Value>) -> Result<(), KFigError> {
    let payload = AssetPayload {
        name,
        args,
        kw,
        caption: None,
    };
    draw_asset(a, &payload)
}