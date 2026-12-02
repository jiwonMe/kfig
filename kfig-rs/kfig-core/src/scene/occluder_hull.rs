use std::collections::HashMap;

use crate::geom::{cross3, dot, norm, sub, Point};

pub struct Hull3d {
    pub verts: Vec<Point>,
    faces: Vec<[usize; 3]>,
}

impl Hull3d {
    pub fn build(verts: &[Point]) -> Option<Self> {
        if verts.len() < 4 {
            return None;
        }
        let c = centroid(verts);
        let mut faces = Vec::new();
        let n = verts.len();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let a = &verts[i];
                    let b = &verts[j];
                    let d = &verts[k];
                    let mut nn = cross3(&sub(b, a), &sub(d, a));
                    let nl = norm(&nn);
                    if nl < 1e-12 {
                        continue;
                    }
                    nn = crate::geom::scale(&nn, 1.0 / nl);
                    let mut has_pos = false;
                    let mut has_neg = false;
                    for (t, p) in verts.iter().enumerate() {
                        if t == i || t == j || t == k {
                            continue;
                        }
                        let s = dot(&nn, &sub(p, a));
                        if s > 1e-9 {
                            has_pos = true;
                        } else if s < -1e-9 {
                            has_neg = true;
                        }
                    }
                    if has_pos && has_neg {
                        continue;
                    }
                    if dot(&nn, &sub(a, &c)) < 0.0 {
                        nn = crate::geom::scale(&nn, -1.0);
                    }
                    faces.push([i, j, k]);
                }
            }
        }
        let mut uniq: HashMap<String, [usize; 3]> = HashMap::new();
        for f in faces {
            let mut idx = f;
            let mut ns = cross3(&sub(&verts[idx[1]], &verts[idx[0]]), &sub(&verts[idx[2]], &verts[idx[0]]));
            if norm(&ns) < 1e-12 {
                continue;
            }
            if dot(&ns, &sub(&verts[idx[0]], &c)) < 0.0 {
                idx = [idx[0], idx[2], idx[1]];
            }
            let mut sorted = idx;
            sorted.sort_unstable();
            let key = format!("{}:{}:{}", sorted[0], sorted[1], sorted[2]);
            uniq.insert(key, idx);
        }
        let faces: Vec<[usize; 3]> = uniq.into_values().collect();
        if faces.is_empty() {
            return None;
        }
        Some(Self {
            verts: verts.to_vec(),
            faces,
        })
    }

    pub fn hull_edges(&self) -> Vec<(Point, Point)> {
        let mut em: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (fi, f) in self.faces.iter().enumerate() {
            for e in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                em.entry(key).or_default().push(fi);
            }
        }
        let plane = |f: &[usize; 3]| -> (f64, f64, f64, f64) {
            let a = &self.verts[f[0]];
            let b = &self.verts[f[1]];
            let d = &self.verts[f[2]];
            let mut n = cross3(&sub(b, a), &sub(d, a));
            let nl = norm(&n) + 1e-15;
            n = crate::geom::scale(&n, 1.0 / nl);
            let w = dot(&n, a);
            (n[0], n[1], n[2], w)
        };
        let mut out = Vec::new();
        for (e, fs) in em {
            if fs.len() == 2 {
                let p0 = plane(&self.faces[fs[0]]);
                let p1 = plane(&self.faces[fs[1]]);
                if [(p0.0 - p1.0).abs(), (p0.1 - p1.1).abs(), (p0.2 - p1.2).abs(), (p0.3 - p1.3).abs()]
                    .iter()
                    .all(|d| *d < 1e-6)
                {
                    continue;
                }
            }
            out.push((self.verts[e.0].clone(), self.verts[e.1].clone()));
        }
        out
    }

    pub fn hull_tris(&self) -> Vec<(Point, Point, Point, Point)> {
        self.faces
            .iter()
            .map(|f| {
                let a = self.verts[f[0]].clone();
                let b = self.verts[f[1]].clone();
                let d = self.verts[f[2]].clone();
                let mut n = cross3(&sub(&b, &a), &sub(&d, &a));
                let nl = norm(&n) + 1e-15;
                n = crate::geom::scale(&n, 1.0 / nl);
                (a, b, d, n)
            })
            .collect()
    }
}

fn centroid(verts: &[Point]) -> Point {
    let mut c = vec![0.0; verts[0].len().max(3)];
    for p in verts {
        for i in 0..c.len().min(p.len()) {
            c[i] += p[i];
        }
    }
    for x in &mut c {
        *x /= verts.len() as f64;
    }
    c
}