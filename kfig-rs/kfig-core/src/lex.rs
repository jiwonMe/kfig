use once_cell::sync::Lazy;
use regex::Regex;

use crate::error::KFigError;

static TOK: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        "(?x)
 (?P<ws>[ \\t]+)
|(?P<num>\\d+\\.\\d*|\\.\\d+|\\d+)
|(?P<str>\"(?:[^\"\\\\]|\\\\.)*\")
|(?P<id>[A-Za-z_\u{0370}-\u{03ff}][A-Za-z0-9_\u{0370}-\u{03ff}]*'*)
|(?P<op><=|>=|!=|==|\\.\\.|[\\-+*/^(),=<>\\[\\]|:;\u{00b0}\u{2220}\u{27c2}\u{2225}~])",
    )
    .expect("TOK regex")
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexKind {
    Num,
    Str,
    Id,
    Op,
    End,
}

pub type Token = (LexKind, Option<String>);

pub fn lex(s: &str, line: u32) -> Result<Vec<Token>, KFigError> {
    const HINT: &str = "allowed: names, numbers, \"strings\", ( ) [ ] , = < > + - * / ^ | :";
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let m = TOK.captures(rest).ok_or_else(|| {
            let ch = rest.chars().next().unwrap_or('?');
            KFigError::with_hint(line, format!("unexpected character {:?}", ch), HINT)
        })?;
        let full = m.get(0).unwrap();
        i += full.end();

        let (k, v) = if m.name("ws").is_some() {
            continue;
        } else if let Some(g) = m.name("num") {
            (LexKind::Num, Some(g.as_str().to_string()))
        } else if let Some(g) = m.name("str") {
            let raw = g.as_str();
            let inner = &raw[1..raw.len() - 1];
            let unescaped = inner.replace("\\\"", "\"");
            (LexKind::Str, Some(unescaped))
        } else if let Some(g) = m.name("id") {
            (LexKind::Id, Some(g.as_str().to_string()))
        } else if let Some(g) = m.name("op") {
            (LexKind::Op, Some(g.as_str().to_string()))
        } else {
            continue;
        };
        out.push((k, v));
    }
    out.push((LexKind::End, None));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_basic() {
        let t = lex("A = 1", 1).unwrap();
        assert_eq!(t[0], (LexKind::Id, Some("A".into())));
        assert_eq!(t[1], (LexKind::Op, Some("=".into())));
    }
}