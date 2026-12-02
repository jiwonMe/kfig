use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashMap;

use crate::error::KFigError;
use crate::parse_line::parse_line;
use crate::ast::Stmt;

static BRACE_INTERP: Lazy<Regex> = Lazy::new(|| Regex::new(r"\{([^{}]+)\}").expect("brace interp"));
static FOR_LOOP: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"for\s+([a-z]\w*)\s+in\s+(.+?)\.\.(.+?)\s*:\s*$").expect("for loop"));
static STR_SPLIT: Lazy<Regex> = Lazy::new(|| Regex::new(r#""(?:[^"\\]|\\.)*""#).expect("str split"));

fn eval_simple(expr: &str, env: &HashMap<String, i64>) -> Result<f64, ()> {
  let expr = expr.trim();
    if expr.is_empty() {
        return Err(());
    }
    fn eval_tokens(s: &str, env: &HashMap<String, i64>) -> Result<f64, ()> {
        let i = 0;
        let bytes = s.as_bytes();
        fn skip_ws(s: &[u8], mut i: usize) -> usize {
            while i < s.len() && (s[i] as char).is_whitespace() {
                i += 1;
            }
            i
        }
        fn parse_expr(s: &[u8], env: &HashMap<String, i64>, mut i: usize) -> Result<(f64, usize), ()> {
            i = skip_ws(s, i);
            let (mut acc, ni) = parse_term(s, env, i)?;
            i = ni;
            loop {
                i = skip_ws(s, i);
                if i >= s.len() {
                    break;
                }
                match s[i] as char {
                    '+' => {
                        i += 1;
                        let (b, ni) = parse_term(s, env, i)?;
                        acc += b;
                        i = ni;
                    }
                    '-' => {
                        i += 1;
                        let (b, ni) = parse_term(s, env, i)?;
                        acc -= b;
                        i = ni;
                    }
                    _ => break,
                }
            }
            Ok((acc, i))
        }
        fn parse_term(s: &[u8], env: &HashMap<String, i64>, mut i: usize) -> Result<(f64, usize), ()> {
            i = skip_ws(s, i);
            let (mut acc, ni) = parse_factor(s, env, i)?;
            i = ni;
            loop {
                i = skip_ws(s, i);
                if i >= s.len() {
                    break;
                }
                match s[i] as char {
                    '*' => {
                        i += 1;
                        let (b, ni) = parse_factor(s, env, i)?;
                        acc *= b;
                        i = ni;
                    }
                    '/' => {
                        i += 1;
                        let (b, ni) = parse_factor(s, env, i)?;
                        acc /= b;
                        i = ni;
                    }
                    _ => break,
                }
            }
            Ok((acc, i))
        }
        fn parse_factor(s: &[u8], env: &HashMap<String, i64>, mut i: usize) -> Result<(f64, usize), ()> {
            i = skip_ws(s, i);
            if i < s.len() && s[i] == b'(' {
                i += 1;
                let (v, ni) = parse_expr(s, env, i)?;
                i = skip_ws(s, ni);
                if i >= s.len() || s[i] != b')' {
                    return Err(());
                }
                return Ok((v, i + 1));
            }
            if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
                let neg = s[i] == b'-';
                i += 1;
                let (v, ni) = parse_factor(s, env, i)?;
                return Ok((if neg { -v } else { v }, ni));
            }
            let start = i;
            if i < s.len() && (s[i] as char).is_ascii_alphabetic() || s.get(i) == Some(&b'_') {
                i += 1;
                while i < s.len() && ((s[i] as char).is_ascii_alphanumeric() || s[i] == b'_') {
                    i += 1;
                }
                let name = std::str::from_utf8(&s[start..i]).map_err(|_| ())?;
                let v = *env.get(name).ok_or(())? as f64;
                return Ok((v, i));
            }
            if i < s.len() && (s[i] as char).is_ascii_digit() {
                while i < s.len() && ((s[i] as char).is_ascii_digit() || s[i] == b'.') {
                    i += 1;
                }
                let n: f64 = std::str::from_utf8(&s[start..i]).map_err(|_| ())?.parse().map_err(|_| ())?;
                return Ok((n, i));
            }
            Err(())
        }
        let (v, ni) = parse_expr(bytes, env, i)?;
        if skip_ws(bytes, ni) != bytes.len() {
            return Err(());
        }
        Ok(v)
    }
    eval_tokens(expr, env)
}

fn interp(text: &str, env: &HashMap<String, i64>) -> String {
    if env.is_empty() {
        return text.to_string();
    }
    BRACE_INTERP
        .replace_all(text, |caps: &regex::Captures| {
            let expr = caps.get(1).unwrap().as_str();
            let name_re = Regex::new(r"[A-Za-z_]\w*").unwrap();
            let names: Vec<&str> = name_re.find_iter(expr).map(|m| m.as_str()).collect();
            if names.is_empty() || names.iter().any(|n| !env.contains_key(*n)) {
                return caps.get(0).unwrap().as_str().to_string();
            }
            let ok_re = Regex::new(r"^[\w\s+\-*/()]+$").unwrap();
            if !ok_re.is_match(expr) {
                return caps.get(0).unwrap().as_str().to_string();
            }
            match eval_simple(expr, env) {
                Ok(val) if (val.fract().abs() < 1e-12) => format!("{}", val as i64),
                Ok(val) => format!("{}", val),
                Err(()) => caps.get(0).unwrap().as_str().to_string(),
            }
        })
        .into_owned()
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '\''
}

fn replace_var(s: &str, var: &str, val: &str) -> String {
    let mut out = String::new();
    let var_chars: Vec<char> = var.chars().collect();
    let src: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < src.len() {
        if i + var_chars.len() <= src.len() && src[i..i + var_chars.len()] == var_chars[..] {
            let before = i.checked_sub(1).map(|j| src[j]);
            let after = src.get(i + var_chars.len()).copied();
            let ok_before = before.map(|c| !is_ident_char(c)).unwrap_or(true);
            let ok_after = after.map(|c| !is_ident_char(c)).unwrap_or(true);
            if ok_before && ok_after {
                out.push_str(val);
                i += var_chars.len();
                continue;
            }
        }
        out.push(src[i]);
        i += 1;
    }
    out
}

fn substitute_vars(text: &str, env: &HashMap<String, i64>) -> String {
    if env.is_empty() {
        return text.to_string();
    }
    let mut parts: Vec<String> = STR_SPLIT.split(text).map(|s| s.to_string()).collect();
    for (var, val) in env {
        let val_s = val.to_string();
        parts = parts
            .into_iter()
            .map(|p| {
                if p.starts_with('"') {
                    p
                } else {
                    replace_var(&p, var, &val_s)
                }
            })
            .collect();
    }
    parts.concat()
}

type RawLine = (u32, String);
type FlatLine = (u32, String, HashMap<String, i64>);

fn expand(lines: &[RawLine], env: &HashMap<String, i64>, out: &mut Vec<FlatLine>) -> Result<(), KFigError> {
    let mut i = 0;
    while i < lines.len() {
        let (no, ref raw) = lines[i];
        let s = raw.split('#').next().unwrap_or(raw).trim_end();
        if s.trim().is_empty() {
            i += 1;
            continue;
        }
        let ind = s.len() - s.trim_start().len();
        let st = s.trim();
        if let Some(caps) = FOR_LOOP.captures(st) {
            let var = caps.get(1).unwrap().as_str().to_string();
            let lo_s = interp(caps.get(2).unwrap().as_str(), env);
            let hi_s = interp(caps.get(3).unwrap().as_str(), env);
            let lo = eval_simple(&lo_s, env)
                .map(|v| v as i64)
                .map_err(|_| KFigError::new(no, "for-loop bounds must be integers, e.g. for k in 1..3:"))?;
            let hi = eval_simple(&hi_s, env)
                .map(|v| v as i64)
                .map_err(|_| KFigError::new(no, "for-loop bounds must be integers, e.g. for k in 1..3:"))?;
            let mut body = Vec::new();
            let mut j = i + 1;
            while j < lines.len() {
                let s2 = lines[j].1.split('#').next().unwrap_or(&lines[j].1).trim_end();
                if !s2.trim().is_empty() && s2.len() - s2.trim_start().len() <= ind {
                    break;
                }
                body.push(lines[j].clone());
                j += 1;
            }
            if body.is_empty() {
                return Err(KFigError::new(no, "empty for-loop body (indent the body lines)"));
            }
            for kv in lo..=hi {
                let mut new_env = env.clone();
                new_env.insert(var.clone(), kv);
                expand(&body, &new_env, out)?;
            }
            i = j;
            continue;
        }
        let text = interp(st, env);
        let text = if env.is_empty() {
            text
        } else {
            substitute_vars(&text, env)
        };
        for part in text.split(';') {
            let p = part.trim();
            if !p.is_empty() {
                out.push((no, p.to_string(), env.clone()));
            }
        }
        i += 1;
    }
    Ok(())
}

pub fn parse_program(text: &str) -> Result<Vec<Stmt>, KFigError> {
    let lines: Vec<RawLine> = text
        .lines()
        .enumerate()
        .map(|(i, s)| ((i as u32) + 1, s.to_string()))
        .collect();
    let mut flat = Vec::new();
    expand(&lines, &HashMap::new(), &mut flat)?;
    let mut stmts = Vec::new();
    for (no, s, _env) in flat {
        if let Some(st) = parse_line(&s, no)? {
            stmts.push(st);
        }
    }
    Ok(stmts)
}