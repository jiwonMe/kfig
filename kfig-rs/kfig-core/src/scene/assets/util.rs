use crate::model::Value;
use crate::scene::tex::is_plain;

pub fn nm_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

pub fn nm_tex(s: &str) -> String {
    let s = if let Ok(f) = s.parse::<f64>() {
        nm_num(f)
    } else {
        s.to_string()
    };
    if s.starts_with('\\') || s.contains('$') || is_plain(&s) {
        s
    } else {
        format!(r"\mathrm{{{}}}", s)
    }
}

/// One entry in a ball/card list: optional label text + kind tag.
pub type Item = (Option<String>, String);

pub fn items_from_value(spec: Option<&Value>, kind: &str) -> Vec<Item> {
    let Some(v) = spec else {
        return vec![];
    };
    match v {
        Value::Num(n) => vec![(None, kind.to_string()); *n as usize],
        Value::List(xs) => xs
            .iter()
            .map(|x| {
                let t = match x {
                    Value::Num(n) => nm_num(*n),
                    Value::Str(s) => s.clone(),
                    _ => String::new(),
                };
                (Some(t), kind.to_string())
            })
            .collect(),
        Value::Str(s) => vec![(Some(s.clone()), kind.to_string())],
        _ => vec![],
    }
}

pub fn rows_for(n: usize, maxw: usize) -> Vec<usize> {
    let table: [(usize, &[usize]); 12] = [
        (1, &[1]),
        (2, &[2]),
        (3, &[2, 1]),
        (4, &[2, 2]),
        (5, &[2, 3]),
        (6, &[3, 3]),
        (7, &[2, 3, 2]),
        (8, &[3, 2, 3]),
        (9, &[3, 3, 3]),
        (10, &[3, 4, 3]),
        (11, &[4, 3, 4]),
        (12, &[4, 4, 4]),
    ];
  for (k, rows) in table {
        if k == n {
            return rows.to_vec();
        }
    }
    let full = n / maxw;
    let rem = n % maxw;
    let mut out = vec![maxw; full];
    if rem != 0 {
        out.push(rem);
    }
    out
}

pub fn interleave_items(mut by: std::collections::HashMap<String, Vec<Item>>) -> Vec<Item> {
    let mut order = Vec::new();
    while by.values().any(|v| !v.is_empty()) {
        let keys: Vec<String> = by.keys().cloned().collect();
        for k in keys {
            if let Some(v) = by.get_mut(&k) {
                if !v.is_empty() {
                    order.push(v.remove(0));
                }
            }
        }
    }
    order
}

pub fn value_list(v: Option<&Value>) -> Vec<String> {
    let Some(v) = v else {
        return vec![];
    };
    match v {
        Value::List(xs) => xs
            .iter()
            .map(|x| match x {
                Value::Num(n) => nm_num(*n),
                Value::Str(s) => s.clone(),
                _ => String::new(),
            })
            .collect(),
        Value::Str(s) => vec![s.clone()],
        _ => vec![],
    }
}

pub fn value_bool(v: Option<&Value>, default: bool) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Num(n)) => *n != 0.0,
        _ => default,
    }
}

pub fn value_truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Num(n) => *n != 0.0,
        _ => false,
    }
}

pub fn value_f64(v: Option<&Value>, default: f64) -> f64 {
    v.and_then(|x| x.as_f64()).unwrap_or(default)
}

pub fn value_str(v: Option<&Value>, default: &str) -> String {
    match v {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Num(n)) => nm_num(*n),
        _ => default.to_string(),
    }
}