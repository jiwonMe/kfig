use super::error::{GeoFail, GeoResult};

pub type Point = Vec<f64>;

pub fn v(args: &[f64]) -> Point {
    args.to_vec()
}

pub fn v2(x: f64, y: f64) -> Point {
    vec![x, y]
}

pub fn v3(x: f64, y: f64, z: f64) -> Point {
    vec![x, y, z]
}

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn norm(v: &[f64]) -> f64 {
    dot(v, v).sqrt()
}

pub fn unit(v: &[f64]) -> GeoResult<Point> {
    let n = norm(v);
    if n < 1e-12 {
        return Err(GeoFail::msg("zero-length direction"));
    }
    Ok(v.iter().map(|x| x / n).collect())
}

pub fn perp2(v: &[f64]) -> Point {
    vec![-v[1], v[0]]
}

pub fn cross2(a: &[f64], b: &[f64]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn cross3(a: &[f64], b: &[f64]) -> Point {
    vec![
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn sub(a: &[f64], b: &[f64]) -> Point {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

pub fn add(a: &[f64], b: &[f64]) -> Point {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

pub fn scale(v: &[f64], s: f64) -> Point {
    v.iter().map(|x| x * s).collect()
}

pub fn mid(a: &[f64], b: &[f64]) -> Point {
    scale(&add(a, b), 0.5)
}

pub fn close(a: &[f64], b: &[f64], tol: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

pub fn linspace(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    if n <= 1 {
        return vec![lo];
    }
    let step = (hi - lo) / (n - 1) as f64;
    (0..n).map(|i| lo + step * i as f64).collect()
}