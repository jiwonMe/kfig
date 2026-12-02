use crate::geom::{norm, sub};

use super::super::util::K;
use super::Panel;

pub fn rank_lt(a: (f64, usize, f64, f64), b: (f64, usize, f64, f64)) -> bool {
    match a.0.total_cmp(&b.0) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => a.1 < b.1
            || (a.1 == b.1
                && (a.2.total_cmp(&b.2).is_lt() || (a.2 == b.2 && a.3.total_cmp(&b.3).is_lt()))),
    }
}

pub fn rank_key(hard: f64, degen: usize, pref: f64, soft: f64) -> (f64, usize, f64, f64) {
    (
        if hard > 1e-4 { (hard * 1e6).round() / 1e6 } else { 0.0 },
        degen,
        if pref > 1e-6 { (pref * 1e6).round() / 1e6 } else { 0.0 },
        (soft * 1e5).round() / 1e5,
    )
}

pub fn hard_cost(p: &Panel, x: &[f64]) -> f64 {
    let r = p.residuals(x);
    p.facts.iter().enumerate().filter(|(_, st)| !st.soft)
        .map(|(i, _)| r[i * K..(i + 1) * K].iter().map(|v| (v / p.hard_w).powi(2)).sum::<f64>())
        .sum()
}

pub fn soft_scores(p: &Panel, x: &[f64]) -> (f64, f64) {
    let r = p.residuals(x);
    let nf = p.facts.len();
    let pref: f64 = p.facts.iter().enumerate().filter(|(_, st)| st.soft)
        .map(|(i, _)| r[i * K..(i + 1) * K].iter().map(|v| (v / 0.3).powi(2)).sum::<f64>()).sum();
    (pref, r[K * nf..].iter().map(|v| v * v).sum())
}

pub fn degenerate(p: &Panel, x: &[f64]) -> usize {
    let Ok(env) = p.env_from(x, false) else { return 99 };
    let pts: Vec<_> = env.iter()
        .filter(|(k, _)| k.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false))
        .filter_map(|(_, v)| v.as_point().cloned()).collect();
    let refv = p.ref_len(&env);
    (0..pts.len()).flat_map(|i| (i + 1..pts.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| norm(&sub(&pts[i], &pts[j])) < 0.06 * refv).count()
}