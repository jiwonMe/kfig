use std::collections::HashMap;

use crate::geom::Misc;
use crate::model::{KwArg, Value};

pub fn pack_asset(
    name: &str,
    args: &[Value],
    kw: &HashMap<String, KwArg>,
) -> HashMap<String, String> {
    let mut data = HashMap::new();
    data.insert("fn".into(), name.into());
    data.insert("n_args".into(), args.len().to_string());
    for (i, a) in args.iter().enumerate() {
        data.insert(format!("arg:{i}"), pack_value(a));
    }
    for (k, v) in kw {
        data.insert(format!("kw:{k}"), pack_kw(v));
    }
    data
}

fn pack_kw(v: &KwArg) -> String {
    match v {
        KwArg::Sign(s) => format!("sign:{s}"),
        KwArg::Val(val) => pack_value(val),
    }
}

fn pack_value(v: &Value) -> String {
    match v {
        Value::Num(n) => format!("n:{n}"),
        Value::Bool(b) => format!("b:{}", if *b { 1 } else { 0 }),
        Value::Str(s) => format!("s:{}", escape(s)),
        Value::List(xs) => {
            let inner: Vec<String> = xs.iter().map(pack_value).collect();
            format!("l:{}", inner.join("\x1f"))
        }
        _ => "null".into(),
    }
}

fn escape(s: &str) -> String {
    s.replace('\x1f', "\\x1f")
}

pub struct AssetPayload<'a> {
    pub name: &'a str,
    pub args: Vec<Value>,
    pub kw: HashMap<String, Value>,
    pub caption: Option<String>,
}

pub fn unpack_misc(m: &Misc) -> Option<AssetPayload<'_>> {
    if m.data.get("fn").is_none() {
        return None;
    }
    let name = m.data.get("fn")?.as_str();
    let n_args: usize = m
        .data
        .get("n_args")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut args = Vec::new();
    for i in 0..n_args {
        let key = format!("arg:{i}");
        args.push(decode_value(m.data.get(&key)?));
    }
    let mut kw = HashMap::new();
    let mut caption = None;
    for (k, v) in &m.data {
        if let Some(rest) = k.strip_prefix("kw:") {
            if rest == "caption" {
                if let Value::Str(s) = decode_value(v) {
                    caption = Some(s);
                }
            } else {
                kw.insert(rest.to_string(), decode_value(v));
            }
        }
    }
    Some(AssetPayload {
        name,
        args,
        kw,
        caption,
    })
}

pub fn decode_value(s: &str) -> Value {
    if let Some(rest) = s.strip_prefix('n') {
        if let Some(x) = rest.strip_prefix(':') {
            if let Ok(v) = x.parse() {
                return Value::Num(v);
            }
        }
    }
    if let Some(rest) = s.strip_prefix('b') {
        if let Some(x) = rest.strip_prefix(':') {
            return Value::Bool(x != "0");
        }
    }
    if let Some(rest) = s.strip_prefix('s') {
        if let Some(x) = rest.strip_prefix(':') {
            return Value::Str(x.replace("\\x1f", "\x1f"));
        }
    }
    if let Some(rest) = s.strip_prefix("sign:") {
        return Value::Str(rest.to_string());
    }
    if let Some(rest) = s.strip_prefix('l') {
        if let Some(x) = rest.strip_prefix(':') {
            if x.is_empty() {
                return Value::List(vec![]);
            }
            return Value::List(x.split('\x1f').map(decode_value).collect());
        }
    }
    Value::Str(String::new())
}

pub fn misc_get(m: &Misc, key: &str) -> Option<Value> {
    m.data.get(key).map(|s| decode_value(s))
}