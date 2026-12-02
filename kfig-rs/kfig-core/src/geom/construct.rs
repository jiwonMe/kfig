use super::error::{GeoFail, GeoResult};
use super::types::Line;
use super::vec::{
    add, cross2, cross3, dot, norm, perp2, scale, sub, unit, v2, Point,
};

pub fn divide(a: &[f64], b: &[f64], m: f64, n: f64) -> Point {
    scale(&add(&scale(a, n), &scale(b, m)), 1.0 / (m + n))
}

pub fn along(a: &[f64], b: &[f64], d: f64) -> GeoResult<Point> {
    Ok(add(a, &scale(&unit(&sub(b, a))?, d)))
}

pub fn centroid(pts: &[Point]) -> Point {
    let n = pts.len() as f64;
    let mut out = vec![0.0; pts[0].len()];
    for p in pts {
        for (i, x) in p.iter().enumerate() {
            out[i] += x;
        }
    }
    scale(&out, 1.0 / n)
}

pub fn rotate2(p: &[f64], c: &[f64], t: f64) -> Point {
    let w = sub(p, c);
    let (cs, sn) = (t.cos(), t.sin());
    add(c, &v2(cs * w[0] - sn * w[1], sn * w[0] + cs * w[1]))
}

pub fn reflect_point_line(p: &[f64], line: &Line) -> GeoResult<Point> {
    let f = line.foot(p)?;
    Ok(sub(&scale(&f, 2.0), p))
}

pub fn reflect_point_point(p: &[f64], center: &[f64]) -> Point {
    sub(&scale(center, 2.0), p)
}

pub fn foot_plane(p: &[f64], plane_p: &[f64], plane_n: &[f64]) -> GeoResult<Point> {
    let n = unit(plane_n)?;
    let t = dot(&sub(p, plane_p), &n);
    Ok(sub(p, &scale(&n, t)))
}

pub fn line_line(l1: &Line, l2: &Line) -> GeoResult<Vec<Point>> {
    if l1.p.len() == 3 {
        let d1 = l1.d();
        let d2 = l2.d();
        let w = sub(&l1.p, &l2.p);
        let a = dot(&d1, &d1);
        let b = dot(&d1, &d2);
        let c = dot(&d2, &d2);
        let dd = dot(&d1, &w);
        let e = dot(&d2, &w);
        let den = a * c - b * b;
        if den.abs() < 1e-12 {
            return Err(GeoFail::msg("lines are parallel"));
        }
        let s = (b * e - c * dd) / den;
        return Ok(vec![add(&l1.p, &scale(&d1, s))]);
    }
    let den = cross2(&l1.d(), &l2.d());
    let scale_ref = 1.0_f64.max(norm(&l1.d()) * norm(&l2.d()));
    if den.abs() < 1e-12 * scale_ref {
        return Err(GeoFail::msg("lines are parallel"));
    }
    let s = cross2(&sub(&l2.p, &l1.p), &l2.d()) / den;
    Ok(vec![add(&l1.p, &scale(&l1.d(), s))])
}

pub fn line_circle(l: &Line, c: &super::types::Circle) -> GeoResult<Vec<Point>> {
    let d = unit(&l.d())?;
    let f = sub(&l.p, &c.c);
    let b = dot(&f, &d);
    let cc = dot(&f, &f) - c.r * c.r;
    let disc = b * b - cc;
    if disc < -1e-9 * 1.0_f64.max(c.r * c.r) {
        return Err(GeoFail::msg("line misses circle"));
    }
    let s = disc.max(0.0).sqrt();
    Ok(vec![
        add(&l.p, &scale(&d, -b - s)),
        add(&l.p, &scale(&d, -b + s)),
    ])
}

pub fn circle_circle(a: &super::types::Circle, b: &super::types::Circle) -> GeoResult<Vec<Point>> {
    let d = norm(&sub(&b.c, &a.c));
    if d < 1e-12 {
        return Err(GeoFail::msg("concentric circles"));
    }
    let x = (d * d + a.r * a.r - b.r * b.r) / (2.0 * d);
    let h2 = a.r * a.r - x * x;
    if h2 < -1e-9 * 1.0_f64.max(a.r * a.r) {
        return Err(GeoFail::msg("circles do not meet"));
    }
    let h = h2.max(0.0).sqrt();
    let u = scale(&sub(&b.c, &a.c), 1.0 / d);
    let m = add(&a.c, &scale(&u, x));
    let pu = perp2(&u);
    Ok(vec![add(&m, &scale(&pu, h)), sub(&m, &scale(&pu, h))])
}

pub fn circumcenter(a: &[f64], b: &[f64], c: &[f64]) -> GeoResult<Point> {
    if a.len() == 3 {
        let ab = sub(b, a);
        let ac = sub(c, a);
        let n = cross3(&ab, &ac);
        let nn = dot(&n, &n);
        if nn < 1e-14 {
            return Err(GeoFail::msg("collinear points have no circumcircle"));
        }
        let term = add(
            &scale(&cross3(&n, &ab), dot(&ac, &ac)),
            &scale(&cross3(&ac, &n), dot(&ab, &ab)),
        );
        return Ok(add(a, &scale(&term, 1.0 / (2.0 * nn))));
    }
    let d = 2.0
        * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-12 {
        return Err(GeoFail::msg("collinear points have no circumcircle"));
    }
    let dot_a = dot(a, a);
    let dot_b = dot(b, b);
    let dot_c = dot(c, c);
    let ux = (dot_a * (b[1] - c[1]) + dot_b * (c[1] - a[1]) + dot_c * (a[1] - b[1])) / d;
    let uy = (dot_a * (c[0] - b[0]) + dot_b * (a[0] - c[0]) + dot_c * (b[0] - a[0])) / d;
    Ok(v2(ux, uy))
}

pub fn incenter(a: &[f64], b: &[f64], c: &[f64]) -> GeoResult<Point> {
    let la = norm(&sub(b, c));
    let lb = norm(&sub(c, a));
    let lc = norm(&sub(a, b));
    let s = la + lb + lc;
    if s < 1e-12 {
        return Err(GeoFail::msg("degenerate triangle"));
    }
    Ok(scale(
        &add(&add(&scale(a, la), &scale(b, lb)), &scale(c, lc)),
        1.0 / s,
    ))
}

pub fn inradius(a: &[f64], b: &[f64], c: &[f64]) -> f64 {
    let la = norm(&sub(b, c));
    let lb = norm(&sub(c, a));
    let lc = norm(&sub(a, b));
    let s = (la + lb + lc) / 2.0;
    let area = (s * (s - la) * (s - lb) * (s - lc)).max(0.0).sqrt();
    area / s
}

pub fn angle_at(b: &[f64], a: &[f64], c: &[f64]) -> GeoResult<f64> {
    let u = sub(b, a);
    let w = sub(c, a);
    let nu = norm(&u);
    let nw = norm(&w);
    if nu < 1e-12 || nw < 1e-12 {
        return Err(GeoFail::msg("angle with coincident points"));
    }
    let cs = (dot(&u, &w) / (nu * nw)).clamp(-1.0, 1.0);
    Ok(cs.acos())
}

pub fn line_plane(l: &Line, plane_p: &[f64], plane_n: &[f64]) -> GeoResult<Vec<Point>> {
    let den = dot(&l.d(), plane_n);
    if den.abs() < 1e-12 {
        return Err(GeoFail::msg("line parallel to plane"));
    }
  let t = dot(&sub(plane_p, &l.p), plane_n) / den;
    Ok(vec![add(&l.p, &scale(&l.d(), t))])
}

pub fn circle_three_points(a: Point, b: Point, c: Point) -> GeoResult<super::types::Circle> {
    let center = circumcenter(&a, &b, &c)?;
    let n = if a.len() == 3 {
        Some(cross3(&sub(&b, &a), &sub(&c, &a)))
    } else {
        None
    };
    let r = norm(&sub(&a, &center));
    Ok(super::types::Circle::new(center, r, n))
}

pub fn dedup_points(out: &[Point], p: &Point, tol: f64) -> bool {
    out.iter().any(|q| norm(&sub(p, q)) < tol)
}

pub fn sorted_candidates(mut cands: Vec<Point>) -> Vec<Point> {
    cands.sort_by(|a, b| {
        let ax = (a[0] * 1e9).round() as i64;
        let bx = (b[0] * 1e9).round() as i64;
        ax.cmp(&bx).then_with(|| a[1].partial_cmp(&b[1]).unwrap())
    });
    cands
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{close, mid};

    #[test]
    fn construction_foot_basics() {
        let a = v2(0.0, 0.0);
        let b = v2(4.0, 0.0);
        let c = v2(0.0, 3.0);
        let line = Line::line(a.clone(), b.clone());
        let h = line.foot(&c).unwrap();
        assert!(close(&h, &v2(0.0, 0.0), 1e-9));
        let m = mid(&a, &b);
        assert!(close(&m, &v2(2.0, 0.0), 1e-9));
        let p = divide(&a, &b, 3.0, 1.0);
        assert!(close(&p, &v2(3.0, 0.0), 1e-9));
        let g = centroid(&[a.clone(), b.clone(), c.clone()]);
        assert!(close(&g, &v2(4.0 / 3.0, 1.0), 1e-9));
        let i = incenter(&a, &b, &c).unwrap();
        assert!(close(&i, &v2(1.0, 1.0), 1e-9));
        let o = circumcenter(&a, &b, &c).unwrap();
        assert!(close(&o, &v2(2.0, 1.5), 1e-9));
        let r = reflect_point_line(&c, &line).unwrap();
        assert!(close(&r, &v2(0.0, -3.0), 1e-9));
        let q = along(&a, &b, 1.0).unwrap();
        assert!(close(&q, &v2(1.0, 0.0), 1e-9));
    }
}