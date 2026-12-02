use regex::Regex;

pub fn is_plain(tex: &str) -> bool {
    tex.chars()
        .any(|ch| ('\u{ac00}'..='\u{d7a3}').contains(&ch))
}

pub fn tex_size(tex: &str, fs: f64) -> (f64, f64) {
    if is_plain(tex) {
        let w: f64 = tex
            .chars()
            .map(|ch| {
                if ('\u{ac00}'..='\u{d7a3}').contains(&ch) {
                    1.0
                } else {
                    0.55
                }
            })
            .sum();
        return (w * fs, fs * 1.25);
    }
    static MAC_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"\\(mathrm|text|mathit|mathbf|operatorname)\{([^{}]*)\}").unwrap()
    });
    let t = MAC_RE.replace_all(tex, "$2").to_string();
    let frac = t.contains("\\frac") || t.contains("\\dfrac");
    let (t_len, h_mul) = if frac {
        static FRAC_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
            Regex::new(r"\\d?frac\{((?:[^{}]|\{[^{}]*\})*)\}\{((?:[^{}]|\{[^{}]*\})*)\}").unwrap()
        });
        let ms: Vec<_> = FRAC_RE
            .captures_iter(&t)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect();
        let inner: usize = if ms.is_empty() {
            2
        } else {
            ms.iter()
                .map(|(a, b)| {
                    let strip = |z: &str| -> String {
                        Regex::new(r"[_^{}\\]").unwrap().replace_all(z, "").to_string()
                    };
                    strip(a).len().max(strip(b).len())
                })
                .sum()
        };
        static REST_FRAC: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
            Regex::new(r"\\d?frac\{(?:[^{}]|\{[^{}]*\})*\}\{(?:[^{}]|\{[^{}]*\})*\}").unwrap()
        });
        let mut rest_t = REST_FRAC.replace_all(&t, "").to_string();
        rest_t = Regex::new(r"\\(pi|theta|alpha|beta|gamma|omega|log|sin|cos|tan|sqrt|left|right|cdot|times|le|ge)")
            .unwrap()
            .replace_all(&rest_t, "x")
            .to_string();
        rest_t = Regex::new(r"[\\{} ]").unwrap().replace_all(&rest_t, "").to_string();
        (inner as f64 * 0.8 + rest_t.len() as f64, 1.9)
    } else {
        static SUB_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
            Regex::new(r"[_^]\{([^{}]*)\}|[_^](\w)").unwrap()
        });
        let sub: Vec<_> = SUB_RE
            .captures_iter(&t)
            .map(|c| {
                (
                    c.get(1).map(|m| m.as_str().to_string()),
                    c.get(2).map(|m| m.as_str().to_string()),
                )
            })
            .collect();
        let mut t2 = SUB_RE.replace_all(&t, "").to_string();
        t2 = Regex::new(r"\\(pi|theta|alpha|beta|gamma|omega|log|sin|cos|tan|sqrt|left|right|cdot|times|le|ge)")
            .unwrap()
            .replace_all(&t2, "x")
            .to_string();
        t2 = Regex::new(r"[\\{} ]").unwrap().replace_all(&t2, "").to_string();
        let sub_len: usize = sub
            .iter()
            .map(|(a, b)| a.as_ref().map(|x| x.len()).unwrap_or(0).max(b.as_ref().map(|x| x.len()).unwrap_or(0)))
            .sum();
        (t2.len() as f64 + 0.65 * sub_len as f64, 1.05)
    };
    let w = (0.62 * fs * t_len).max(0.5 * fs) + 2.0;
    let h = h_mul * fs;
    (w, h)
}

pub fn point_tex(name: &str) -> String {
    static RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
        Regex::new(r"^([A-Z])(?:_?([0-9]+)|_([A-Za-z0-9]+))?('*)$").unwrap()
    });
    let Some(caps) = RE.captures(name) else {
        return name.to_string();
    };
    let mut s = format!(r"\mathrm{{{}}}", &caps[1]);
    let sub = caps.get(2).or_else(|| caps.get(3)).map(|m| m.as_str());
    if let Some(sub) = sub {
        s.push_str(&format!("_{{{sub}}}"));
    }
    if let Some(prime) = caps.get(4) {
        s.push_str(prime.as_str());
    }
    s
}

pub fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.2}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}