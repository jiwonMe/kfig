use crate::geom::{cross3, dot, norm, sub, unit, Point};

use super::occluder_hull::Hull3d;
use super::proj::Proj;

pub trait OccluderTrait {
    fn hidden(&self, q: &[f64], eps: f64, full: bool) -> bool;
}

pub struct SphereOcc {
    c: Point,
    r: f64,
    proj: Proj,
}

impl SphereOcc {
    pub fn new(c: Point, r: f64, proj: Proj) -> Self {
        Self { c, r, proj }
    }
}

impl OccluderTrait for SphereOcc {
    fn hidden(&self, q: &[f64], eps: f64, full: bool) -> bool {
        let w = self.proj.w_dir();
        let d = sub(q, &self.c);
        if !full {
            if (norm(&d) - self.r).abs() > 2e-3 * self.r {
                return false;
            }
            return dot(&d, w) > 1e-3 * self.r;
        }
        if norm(&d) < self.r * (1.0 - 1e-6) {
            return true;
        }
        let b = dot(&d, w);
        let cc = dot(&d, &d) - self.r * self.r;
        let disc = b * b - cc;
        if disc <= 0.0 {
            return false;
        }
        let t = b + disc.sqrt();
        t > eps.max(1e-6 * self.r) * 3.0
    }
}

pub struct SheetOcc {
    n: Point,
    c: Point,
    e1: Point,
    e2: Point,
    poly2: Vec<(f64, f64)>,
    size: f64,
    proj: Proj,
}

impl SheetOcc {
    pub fn new(pts3: &[Point], proj: Proj) -> Self {
        let n_pts = pts3.len();
        let mut c = vec![0.0; 3];
        for p in pts3 {
            for i in 0..3.min(p.len()) {
                c[i] += p[i];
            }
        }
        for x in &mut c {
            *x /= n_pts as f64;
        }
        let mut n = vec![0.0, 0.0, 0.0];
        for i in 0..n_pts {
            let a = sub(&pts3[i], &c);
            let b = sub(&pts3[(i + 1) % n_pts], &c);
            let cr = cross3(&a, &b);
            for j in 0..3 {
                n[j] += cr[j];
            }
        }
        let nn = norm(&n) + 1e-15;
        for x in &mut n {
            *x /= nn;
        }
        let e1 = unit(&sub(&pts3[1.min(n_pts - 1)], &pts3[0])).unwrap_or(vec![1.0, 0.0, 0.0]);
        let e2 = cross3(&n, &e1);
        let poly2: Vec<(f64, f64)> = pts3
            .iter()
            .map(|p| {
                let v = sub(p, &c);
                (dot(&v, &e1), dot(&v, &e2))
            })
            .collect();
        let size = pts3
            .iter()
            .map(|p| norm(&sub(p, &c)))
            .fold(0.0_f64, f64::max);
        Self {
            n,
            c,
            e1,
            e2,
            poly2,
            size,
            proj,
        }
    }

    fn inside(&self, x: &[f64]) -> bool {
        let v = sub(x, &self.c);
        let u = (dot(&v, &self.e1), dot(&v, &self.e2));
        let mut ins = false;
        let poly = &self.poly2;
        for i in 0..poly.len() {
            let (x1, y1) = poly[i];
            let (x2, y2) = poly[(i + 1) % poly.len()];
            if (y1 > u.1) != (y2 > u.1)
                && u.0 < x1 + (u.1 - y1) * (x2 - x1) / (y2 - y1 + 1e-300)
            {
                ins = !ins;
            }
        }
        ins
    }
}

impl OccluderTrait for SheetOcc {
    fn hidden(&self, q: &[f64], eps: f64, _full: bool) -> bool {
        let w = self.proj.w_dir();
        let dq = dot(&self.n, &sub(q, &self.c));
        if dq.abs() < 2e-3 * self.size {
            return false;
        }
        let den = dot(&self.n, w);
        if den.abs() < 1e-12 {
            return false;
        }
        let t = dq / den;
        if t <= eps.max(1e-6 * self.size) * 3.0 {
            return false;
        }
        let p_on = sub(q, &crate::geom::scale(w, t));
        self.inside(&p_on)
    }
}

/// Convex hull occluder (simplified: hidden if ray toward viewer hits a back-facing hull facet projection).
pub struct HullOcc {
    tris: Vec<(Point, Point, Point, Point)>,
    proj: Proj,
}

pub fn in_tri_2d(p: &[f64], a: &[f64], b: &[f64], c: &[f64]) -> bool {
    let s = |p1: &[f64], p2: &[f64], p3: &[f64]| {
        (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1])
    };
    let d1 = s(p, a, b);
    let d2 = s(p, b, c);
    let d3 = s(p, c, a);
    let neg = d1 < -1e-9 || d2 < -1e-9 || d3 < -1e-9;
    let pos = d1 > 1e-9 || d2 > 1e-9 || d3 > 1e-9;
    !(neg && pos)
}

impl HullOcc {
    pub fn new(verts: &[Point], proj: Proj) -> Self {
        let tris = Hull3d::build(verts)
            .map(|h| h.hull_tris())
            .unwrap_or_default();
        Self { tris, proj }
    }

    pub fn edges(&self, verts: &[Point]) -> Vec<(Point, Point)> {
        Hull3d::build(verts)
            .map(|h| h.hull_edges())
            .unwrap_or_default()
    }
}

impl OccluderTrait for HullOcc {
    fn hidden(&self, q: &[f64], eps: f64, _full: bool) -> bool {
        let w = self.proj.w_dir();
        let q2 = self.proj.project(q);
        for (a, b, d, n) in &self.tris {
            if dot(n, w) >= -1e-9 {
                continue;
            }
            let den = dot(w, n);
            if den.abs() < 1e-12 {
                continue;
            }
            let t = dot(&sub(q, a), n) / den;
            if t <= eps {
                continue;
            }
            let qa = self.proj.project(a);
            let qb = self.proj.project(b);
            let qd = self.proj.project(d);
            if in_tri_2d(&q2, &qa, &qb, &qd) {
                return true;
            }
        }
        false
    }
}

pub enum Occ {
    Sphere(SphereOcc),
    Sheet(SheetOcc),
    Hull(HullOcc),
    Owner(usize),
}

impl Occ {
    pub fn hidden(&self, q: &[f64], eps: f64, full: bool) -> bool {
        match self {
            Occ::Sphere(o) => o.hidden(q, eps, full),
            Occ::Sheet(o) => o.hidden(q, eps, full),
            Occ::Hull(o) => o.hidden(q, eps, full),
            Occ::Owner(_) => false,
        }
    }

    pub fn owner_id(&self) -> Option<usize> {
        match self {
            Occ::Owner(id) => Some(*id),
            _ => None,
        }
    }
}