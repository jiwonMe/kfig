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
    if let Some((num, den, rest)) = split_frac(tex) {
        let hf = fs * 0.55;
        let ynum = y - fs * 0.18;
        let yden = y + fs * 0.22;
        let lw = fs * 0.7;
        let ff = r#"'Noto Sans CJK KR','DejaVu Serif',serif"#;
        out.push_str("<g>\n");
        out.push_str(&format!(
            r#"<text x="{x:.3}" y="{ynum:.3}" font-family="{ff}" font-size="{hf:.1}" fill="{color}" text-anchor="middle" dominant-baseline="middle">"#
        ));
        write_fragments(out, &num, hf);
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
        write_fragments(out, &den, hf);
        out.push_str("</text>\n");
        out.push_str("</g>\n");
        if !rest.is_empty() {
            write_tex_text(out, &rest, x + lw * 0.55, y, fs, color);
        }
        return;
    }
    out.push_str(&format!(
        r#"<text x="{x:.3}" y="{y:.3}" font-family="'Noto Sans CJK KR','DejaVu Serif',serif" font-size="{fs:.1}" fill="{color}" text-anchor="middle" dominant-baseline="middle">"#
    ));
    write_fragments(out, tex, fs);
    out.push_str("</text>\n");
}

fn split_frac(tex: &str) -> Option<(String, String, String)> {
    let t = tex.trim();
    let i = t.find(r"\frac")?;
    let mut cur = &t[i + 5..];
    let (num, n1) = brace_after(cur)?;
    cur = &cur[n1..];
    let (den, n2) = brace_after(cur)?;
    let rest = format!("{}{}", &t[..i], cur[n2..].trim());
    Some((num, den, rest))
}

fn write_fragments(out: &mut String, tex: &str, fs: f64) {
    let mut s = tex.to_string();
    for (k, v) in GREEK {
        s = s.replace(k, v);
    }
    s = strip_macros(&s);
    s = s.replace('\\', "");
    let sub = fs * 0.62;
    let mut i = 0;
    let bs = s.as_bytes();
    while i < bs.len() {
        if bs[i] == b'_' {
            i += 1;
            let (grp, ni) = read_group(&s[i..]);
            i += ni;
            let _ = write!(
                out,
                r#"<tspan font-size="{sub:.1}" baseline-shift="-20%">{}</tspan>"#,
                xml_esc(grp.trim())
            );
            continue;
        }
        if bs[i] == b'^' {
            i += 1;
            let (grp, ni) = read_group(&s[i..]);
            i += ni;
            let _ = write!(
                out,
                r#"<tspan font-size="{sub:.1}" baseline-shift="25%">{}</tspan>"#,
                xml_esc(grp.trim())
            );
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        let esc = xml_esc(&ch.to_string());
        if ch.is_ascii_alphabetic() {
            let _ = write!(out, r#"<tspan font-style="italic">{esc}</tspan>"#);
        } else {
            out.push_str(&esc);
        }
        i += ch.len_utf8();
    }
}

fn read_group(rest: &str) -> (String, usize) {
    if rest.starts_with('{') {
        let mut d = 0usize;
        for (j, ch) in rest.char_indices() {
            if ch == '{' {
                d += 1;
            } else if ch == '}' {
                d -= 1;
                if d == 0 {
                    return (rest[1..j].to_string(), j + 1);
                }
            }
        }
        return (rest.to_string(), rest.len());
    }
    if let Some(ch) = rest.chars().next() {
        return (ch.to_string(), ch.len_utf8());
    }
    (String::new(), 0)
}

fn strip_macros(tex: &str) -> String {
    let mut s = tex.to_string();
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
    s.replace("\\left", "").replace("\\right", "")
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