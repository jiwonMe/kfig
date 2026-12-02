use crate::geom::{add, v2, Point};

use super::geom;
use super::util::nm_tex;
use crate::scene::style;
use crate::scene::types::{Label, LabelData, Prim};

pub struct Art {
    pub prims: Vec<Prim>,
    pub labels: Vec<Label>,
}

impl Art {
    pub fn new() -> Self {
        Self {
            prims: Vec::new(),
            labels: Vec::new(),
        }
    }

    pub fn path(
        &mut self,
        pts: Vec<Point>,
        closed: bool,
        width: Option<f64>,
        fill: Option<&str>,
        stroke: &str,
        dash: Option<String>,
        layer: i32,
    ) {
        let mut pr = Prim::path(pts);
        pr.closed = closed;
        pr.width = width.unwrap_or(style::W);
        pr.fill = fill.map(String::from);
        pr.stroke = stroke.to_string();
        pr.dash = dash;
        pr.layer = layer;
        self.prims.push(pr);
    }

    pub fn text(&mut self, s: impl AsRef<str>, p: &[f64], scale: f64, color: &str) {
        let tex = nm_tex(s.as_ref());
        let mut data = LabelData::default();
        data.p = Some(p.to_vec());
        let mut lb = Label::new(tex, "fixed", data);
        lb.fs = style::FONT * scale;
        lb.color = color.to_string();
        self.labels.push(lb);
    }

    pub fn bbox(&self) -> (Point, Point) {
        let (mut lo, mut hi) = if let Some(p) = self.prims.first() {
            let (mut l0, mut h0) = (p.pts[0].clone(), p.pts[0].clone());
            for pt in &p.pts {
                l0[0] = l0[0].min(pt[0]);
                l0[1] = l0[1].min(pt[1]);
                h0[0] = h0[0].max(pt[0]);
                h0[1] = h0[1].max(pt[1]);
            }
            (l0, h0)
        } else {
            (v2(0.0, 0.0), v2(0.0, 0.0))
        };
        for pr in self.prims.iter().skip(1) {
            for pt in &pr.pts {
                lo[0] = lo[0].min(pt[0]);
                lo[1] = lo[1].min(pt[1]);
                hi[0] = hi[0].max(pt[0]);
                hi[1] = hi[1].max(pt[1]);
            }
        }
        for lb in &self.labels {
            if let Some(ref p) = lb.data.p {
                lo[0] = lo[0].min(p[0] - 0.3);
                lo[1] = lo[1].min(p[1] - 0.3);
                hi[0] = hi[0].max(p[0] + 0.3);
                hi[1] = hi[1].max(p[1] + 0.3);
            }
        }
        (lo, hi)
    }
}

impl Default for Art {
    fn default() -> Self {
        Self::new()
    }
}

/// Scale and merge a sub-artifact into `a` (chairs, boxes).
pub fn merge_scaled(a: &mut Art, sub: &mut Art, scale: f64, labels_scale_fs: bool) {
    for mut p in sub.prims.drain(..) {
        p.pts = geom::scale_pts(&p.pts, scale);
        a.prims.push(p);
    }
    for mut lb in sub.labels.drain(..) {
        if let Some(ref p) = lb.data.p {
            let mut d = lb.data.clone();
            d.p = Some(crate::geom::scale(p, scale));
            lb.data = d;
        }
        if labels_scale_fs {
            lb.fs *= scale;
        }
        a.labels.push(lb);
    }
}

pub fn offset_art(a: &Art, sh: &[f64]) -> (Vec<Prim>, Vec<Label>) {
    let prims = a
        .prims
        .iter()
        .map(|p| {
            let mut q = p.clone();
            q.pts = p.pts.iter().map(|pt| add(pt, sh)).collect();
            q
        })
        .collect();
    let labels = a
        .labels
        .iter()
        .map(|l| {
            let mut q = l.clone();
            if let Some(ref p) = l.data.p {
                let mut d = q.data.clone();
                d.p = Some(add(p, sh));
                q.data = d;
            }
            q
        })
        .collect();
    (prims, labels)
}