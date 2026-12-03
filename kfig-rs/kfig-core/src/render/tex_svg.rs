use std::fmt::Write as FmtWrite;

const GREEK: &[(&str, &str)] = &[
    ("\\pi", "π"),
    ("\\theta", "θ"),
    ("\\alpha", "α"),
    ("\\beta", "β"),
    ("\\gamma", "γ"),
    ("\\omega", "ω"),
    ("\\cdot", "·"),
    ("\\times", "×"),
    ("\\le", "≤"),
    ("\\ge", "≥"),
    ("\\sin", "sin"),
    ("\\cos", "cos"),
    ("\\tan", "tan"),
    ("\\log", "log"),
];

pub fn write_tex_text(out: &mut String, tex: &str, x: f64, y: f64, fs: f64, color: &str) {
  let tex = prepare_tex(tex);
  if let Some((num, den, rest)) = split_frac(&tex) {
    let hf = (fs * 0.58).max(11.0);
    let ynum = y - fs * 0.18;
    let yden = y + fs * 0.22;
    let lw = (num.chars().count().max(den.chars().count()) as f64 + 1.4).min(8.0) * fs * 0.26;
    let ff = r#"'DejaVu Serif','Noto Sans CJK KR',serif"#;
    out.push_str("<g>\n");
    out.push_str(&format!(
      r#"<text x="{x:.3}" y="{ynum:.3}" font-family="{ff}" font-size="{hf:.1}" fill="{color}" text-anchor="middle" dominant-baseline="middle">"#
    ));
    write_fragments(out, &prepare_tex(&num), hf);
    out.push_str("</text>\n");
    out.push_str(&format!(
      r#"<line x1="{:.3}" y1="{:.3}" x2="{:.3}" y2="{:.3}" stroke="{color}" stroke-width="1"/>"#,
      x - lw * 0.5,
      y,
      x + lw * 0.5,
      y,
    ));
    out.push_str(&format!(
      r#"<text x="{x:.3}" y="{yden:.3}" font-family="{ff}" font-size="{hf:.1}" fill="{color}" text-anchor="middle" dominant-baseline="middle">"#
    ));
    write_fragments(out, &prepare_tex(&den), hf);
    out.push_str("</text>\n");
    out.push_str("</g>\n");
    if rest.trim().is_empty() {
      return;
    }
    write_tex_text(out, &rest, x + lw * 0.65, y, fs, color);
    return;
  }
  out.push_str(&format!(
    r#"<text x="{x:.3}" y="{y:.3}" font-family="'DejaVu Serif','Noto Sans CJK KR',serif" font-size="{fs:.1}" fill="{color}" text-anchor="middle" dominant-baseline="middle">"#
  ));
  write_fragments(out, &tex, fs);
  out.push_str("</text>\n");
}

fn prepare_tex(tex: &str) -> String {
    let mut s = tex.to_string();
    s = s.replace("\\left(", "(");
    s = s.replace("\\right)", ")");
    s = s.replace("\\left[", "[");
    s = s.replace("\\right]", "]");
    s = s.replace("\\left\\{", "{");
    s = s.replace("\\right\\}", "}");
    s = s.replace("\\left", "").replace("\\right", "");
    expand_sqrt_cmd(&mut s);
    for (k, v) in GREEK {
        if k.len() <= 2 {
            continue;
        }
        s = s.replace(k, v);
    }
    for (k, v) in GREEK {
        if k.len() > 2 {
            continue;
        }
        s = replace_token(&s, k, v);
    }
    for mac in ["mathrm", "mathbf", "mathit", "text", "boldsymbol", "operatorname"] {
        let needle = format!(r"\{}", mac);
        while let Some(i) = s.find(&needle) {
            if let Some((inner, end)) = brace_after(&s[i + needle.len()..]) {
                s = format!("{}{}{}", &s[..i], inner, &s[i + needle.len() + end..]);
            } else {
                break;
            }
        }
    }
    expand_sqrt(&mut s);
    s
}

fn replace_token(s: &str, token: &str, rep: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while let Some(j) = s[i..].find(token) {
        let at = i + j;
        let prev = s.as_bytes().get(at.wrapping_sub(1)).copied();
        if prev == Some(b'\\') {
            out.push_str(&s[i..at]);
            i = at;
            continue;
        }
        out.push_str(&s[i..at]);
        out.push_str(rep);
        i = at + token.len();
    }
    out.push_str(&s[i..]);
    out
}

fn expand_sqrt_cmd(s: &mut String) {
    while let Some(i) = s.find(r"\sqrt{") {
        if let Some((inner, end)) = brace_after(&s[i + 5..]) {
            let inner = prepare_tex(&inner);
            let rep = format!("√({inner})");
            let cut = i + 5 + end;
            *s = format!("{}{}{}", &s[..i], rep, &s[cut..]);
        } else {
            break;
        }
    }
}

fn expand_sqrt(s: &mut String) {
    while let Some(i) = s.find("sqrt{") {
        if let Some((inner, end)) = brace_after(&s[i + 4..]) {
            let inner = prepare_tex(&inner);
            let rep = format!("√({inner})");
            let cut = i + 4 + end;
            *s = format!("{}{}{}", &s[..i], rep, &s[cut..]);
        } else {
            break;
        }
    }
}

fn write_fragments(out: &mut String, tex: &str, fs: f64) {
    let sub = fs * 0.62;
    let sup = fs * 0.62;
    let mut i = 0;
    let bs = tex.as_bytes();
    while i < bs.len() {
        if bs[i] == b'_' {
            i += 1;
            let (grp, ni) = read_group(&tex[i..]);
            i += ni;
            let _ = write!(
                out,
                r#"<tspan font-family="'DejaVu Serif',serif" font-size="{sub:.1}" baseline-shift="-20%">{}</tspan>"#,
                xml_esc(&prepare_tex(grp.trim()))
            );
            continue;
        }
        if bs[i] == b'^' {
            i += 1;
            let (grp, ni) = read_group(&tex[i..]);
            i += ni;
            let _ = write!(
                out,
                r#"<tspan font-family="'DejaVu Serif',serif" font-size="{sup:.1}" baseline-shift="25%">{}</tspan>"#,
                xml_esc(&prepare_tex(grp.trim()))
            );
            continue;
        }
        if tex[i..].starts_with('√') {
            let ch = '√';
            out.push('√');
            i += ch.len_utf8();
            if let Some(b) = tex.as_bytes().get(i).copied() {
                if b == b'(' {
                    i += 1;
                    let (inner, ni) = read_paren_group(&tex[i..]);
                    i += ni;
                    let _ = write!(
                        out,
                        r#"<tspan font-size="{:.1}">{}</tspan>"#,
                        fs * 0.95,
                        xml_esc(&inner)
                    );
                }
            }
            continue;
        }
        let ch = tex[i..].chars().next().unwrap();
        let esc = xml_esc(&ch.to_string());
        if ch.is_ascii_alphabetic() {
            let _ = write!(out, r#"<tspan font-family="'DejaVu Serif',serif" font-style="italic">{esc}</tspan>"#);
        } else {
            out.push_str(&esc);
        }
        i += ch.len_utf8();
    }
}

fn read_paren_group(rest: &str) -> (String, usize) {
    let mut d = 0usize;
    for (j, ch) in rest.char_indices() {
        if ch == '(' {
            d += 1;
        } else if ch == ')' {
            d -= 1;
            if d == 0 {
                return (rest[1..j].to_string(), j + 1);
            }
        }
    }
    (rest.to_string(), rest.len())
}

fn split_frac(tex: &str) -> Option<(String, String, String)> {
    let t = tex.trim();
    let i = t.find(r"\frac").or_else(|| t.find("frac{"))?;
    let start = if t[i..].starts_with(r"\frac") { i + 5 } else { i + 4 };
    let mut cur = &t[start..];
    let (num, n1) = brace_after(cur)?;
    cur = &cur[n1..];
    let (den, n2) = brace_after(cur)?;
    let rest = format!("{}{}", &t[..i], cur[n2..].trim());
    Some((num, den, rest))
}

fn read_group(rest: &str) -> (String, usize) {
    if rest.starts_with('{') {
        if let Some((inner, end)) = brace_after(rest) {
            return (inner, end);
        }
    }
    if let Some(ch) = rest.chars().next() {
        return (ch.to_string(), ch.len_utf8());
    }
    (String::new(), 0)
}

fn brace_after(rest: &str) -> Option<(String, usize)> {
    if !rest.starts_with('{') {
        return None;
    }
    let mut d = 0usize;
    for (j, ch) in rest.char_indices() {
        if ch == '{' {
            d += 1;
        } else if ch == '}' {
            d -= 1;
            if d == 0 {
                return Some((rest[1..j].to_string(), j + 1));
            }
        }
    }
    None
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}