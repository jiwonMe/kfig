use crate::ast::Expr;
use crate::error::KFigError;
use crate::geom::{
    linspace, polyline_curve, GeoArc, GeoObject, Graph, Implicit, LineKind, Misc, PCurve, Point, Region, View,
};
use crate::geom::{add, norm, scale, sub, v2, Line};
use crate::model::{extend_pts, Evaluator, Value};
use crate::Stmt;

use super::scene::Scene;
use super::style;
use super::types::{MathItem, Prim};

use super::draw_curves::{draw_graph, draw_implicit, draw_misc, draw_pcurve, draw_sphere, draw_solid};
use super::draw_geom::{draw_arc, draw_circle, draw_line, draw_polygon, draw_region};

#[derive(Clone, Debug)]
pub struct AxesState {
    pub x_range: Option<(f64, f64)>,
    pub y_range: Option<(f64, f64)>,
    pub z_range: Option<(f64, f64)>,
    pub ratio: f64,
}

impl AxesState {
    pub fn from_misc(m: &Misc) -> Self {
        let parse_range = |key: &str| {
            m.data.get(key).and_then(|s| {
                let p: Vec<f64> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (p.len() >= 2).then_some((p[0], p[1]))
            })
        };
        let ratio = m
            .data
            .get("ratio")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0);
        Self {
            x_range: parse_range("x"),
            y_range: parse_range("y"),
            z_range: parse_range("z"),
            ratio,
        }
    }

    pub fn ranges_2d(&self, fallback: View) -> (f64, f64, f64, f64) {
        let (x0, x1) = self.x_range.unwrap_or(fallback.0);
        let (y0, y1) = self.y_range.unwrap_or(fallback.1);
        (x0, x1, y0, y1)
    }
}

pub fn style_from_mods(mods: &[String], default_dash: Option<&str>) -> (f64, Option<String>) {
    let mut w = style::W;
    if mods.iter().any(|m| m == "bold") {
        w = style::BOLD;
    }
    if mods.iter().any(|m| m == "thick") {
        w = style::THICK;
    }
    if mods.iter().any(|m| m == "thin") {
        w = style::THIN;
    }
    let mut dash = default_dash.map(|s| s.to_string());
    if mods.iter().any(|m| m == "dashed") {
        dash = Some(style::DASH.to_string());
    }
    if mods.iter().any(|m| m == "dotted") {
        dash = Some(style::DOT.to_string());
    }
    if mods.iter().any(|m| m == "solid") {
        dash = None;
    }
    (w, dash)
}

pub fn pts_args(scene: &Scene, ev: &Evaluator, args: &[Expr]) -> Result<Vec<Point>, KFigError> {
    let mut out = Vec::new();
    for a in args {
        let v = ev.ev(a, &scene.env)?;
        out = extend_pts(out, &v);
    }
    Ok(out)
}

pub fn auto_axes(scene: &mut Scene) {
    let Some(ax) = scene.axes.as_mut() else { return };
    if ax.x_range.is_some() && ax.y_range.is_some() {
        return;
    }
    let mut pts = vec![v2(0.0, 0.0)];
    pts.extend(scene.points.values().cloned());
    let view0 = scene.panel.view_for(&scene.env);
    for (_, v) in &scene.draw_vals {
        let Some(val) = v else { continue };
        accumulate_axis_pts(&mut pts, val, &view0);
    }
    if pts.is_empty() {
        return;
    }
    let mut lo = [f64::INFINITY, f64::INFINITY];
    let mut hi = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for p in &pts {
        if p.len() >= 2 {
            lo[0] = lo[0].min(p[0]);
            hi[0] = hi[0].max(p[0]);
            lo[1] = lo[1].min(p[1]);
            hi[1] = hi[1].max(p[1]);
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-6);
    let m = 0.14 * span;
    if ax.x_range.is_none() {
        ax.x_range = Some((lo[0] - m, hi[0] + m));
    }
    if ax.y_range.is_none() {
        ax.y_range = Some((lo[1] - m, hi[1] + m));
    }
}

fn accumulate_axis_pts(pts: &mut Vec<Point>, val: &Value, view0: &View) {
    let Some(go) = val.as_object() else { return };
    match go {
        GeoObject::Circle(c) => {
            for (ca, sa) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                pts.push(add(&c.c, &scale(&v2(ca, sa), c.r)));
            }
        }
        GeoObject::Arc(a) => {
            if let Ok(s) = a.sample(40) {
                pts.extend(s);
            }
        }
        GeoObject::Polygon(p) => pts.extend(p.pts.clone()),
        GeoObject::Line(l) if matches!(l.kind, LineKind::Segment | LineKind::Vector) => {
            pts.push(l.p.clone());
            pts.push(l.q.clone());
        }
        GeoObject::Region(r) => {
            for piece in &r.pieces {
                pts.extend(piece.clone());
            }
        }
        GeoObject::Graph(g) => {
            if let (Some(lo), Some(hi)) = (g.lo, g.hi) {
                for x in linspace(lo, hi, 200) {
                    let y = g.f.eval(x);
                    if y.is_finite() {
                        pts.push(v2(x, y));
                    }
                }
            }
        }
        GeoObject::Implicit(im) => {
            let ((x0, x1), (y0, y1)) = *view0;
            let big = ((x0 * 4.0, x1 * 4.0), (y0 * 4.0, y1 * 4.0));
            for pl in polyline_curve(&GeoObject::Implicit(im.clone()), big, 200).unwrap_or_default() {
                if pl.len() > 3 {
                    let d = norm(&sub(&pl[0], pl.last().unwrap()));
                    if d < 1e-3 * (1.0 + norm(&pl[0])) * 1e3 {
                        pts.extend(pl);
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn draw_value(scene: &mut Scene, st: &Stmt, val: &Value, ev: &Evaluator) -> Result<(), KFigError> {
    let mods = &st.mods;
    if mods.iter().any(|m| m == "hidden") {
        return Ok(());
    }
    if let Value::Tuple(t) = val {
        if let Some(Value::Str(s)) = t.first() {
            if s == "anglemark" {
                if let Some(Value::PointSeq(ps)) = t.get(1) {
                    if ps.len() >= 3 {
                        scene.add_angle_mark(&ps[0..3], mods, None);
                    }
                }
                return Ok(());
            }
            if s == "rightmark" {
                if let Some(Value::PointSeq(ps)) = t.get(1) {
                    if ps.len() >= 3 {
                        scene.math_items.push(MathItem::RightMark {
                            pts: [ps[0].clone(), ps[1].clone(), ps[2].clone()],
                            mods: mods.clone(),
                        });
                    }
                }
                return Ok(());
            }
        }
    }
    let is3 = scene.panel.dim == 3;
    let (w, dash) = style_from_mods(mods, None);
    let fill = if mods.iter().any(|m| m == "dark") {
        Some(style::DARK.to_string())
    } else if mods.iter().any(|m| m == "fill") {
        Some(style::FILL.to_string())
    } else {
        None
    };
    let Some(go) = val.as_object() else {
        return Ok(());
    };
    match go {
        GeoObject::Line(ref l) => draw_line(scene, l, mods, w, dash, is3),
        GeoObject::Circle(ref c) => draw_circle(scene, c, mods, w, dash, fill, is3),
        GeoObject::Arc(ref a) => draw_arc(scene, a, mods, w, dash, is3),
        GeoObject::Polygon(ref p) => draw_polygon(scene, p, mods, w, dash, fill, is3),
        GeoObject::Region(ref r) => draw_region(scene, r, mods, w, dash, fill, is3),
        GeoObject::Graph(ref g) => draw_graph(scene, g, mods, w, dash, is3),
        GeoObject::Implicit(ref im) => draw_implicit(scene, im, mods, w, dash, is3),
        GeoObject::PCurve(ref pc) => draw_pcurve(scene, pc, mods, w, dash, is3),
        GeoObject::Sphere(ref s) => draw_sphere(scene, s, mods),
        GeoObject::Solid(ref sol) => draw_solid(scene, sol, mods, is3),
        GeoObject::Misc(ref m) => draw_misc(scene, st, m, mods, ev),
        _ => Ok(()),
    }
}

pub fn line_extent(scene: &Scene, l: &Line) -> (Point, Point) {
    let mut ts: Vec<f64> = scene
        .env
        .values()
        .filter_map(|v| v.as_point())
        .filter(|p| p.len() == l.p.len())
        .filter(|p| l.dist(p).unwrap_or(1e9).abs() < 1e-6 * (1.0 + scene.ref3))
        .map(|p| l.param(p))
        .collect();
    let ll = norm(&l.d());
    if matches!(l.kind, LineKind::Ray) {
        ts.push(0.0);
    }
    if ts.len() < 2 {
        ts.extend([0.0, 1.0]);
    }
    let lo = ts.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = ts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let pad = 0.18 * (hi - lo).max(scene.ref3 / ll.max(1e-9));
    if matches!(l.kind, LineKind::Ray) {
        (
            l.p.clone(),
            add(&l.p, &scale(&l.d(), hi + pad)),
        )
    } else {
        (
            add(&l.p, &scale(&l.d(), lo - pad)),
            add(&l.p, &scale(&l.d(), hi + pad)),
        )
    }
}

pub fn clip_to_view(scene: &Scene, seg: &[Point]) -> Vec<Point> {
    let (x0, x1, y0, y1) = scene.axes.as_ref().map(|a| a.ranges_2d(scene.view_box())).unwrap_or_else(|| {
        let ((a, b), (c, d)) = scene.view_box();
        (a, b, c, d)
    });
    let a = &seg[0];
    let b = &seg[1];
    let d = sub(b, a);
    let mut t0 = -1e9_f64;
    let mut t1 = 1e9_f64;
    for (i, (lo, hi)) in [(x0, x1), (y0, y1)].iter().enumerate() {
        if d[i].abs() < 1e-12 {
            continue;
        }
        let ta = (lo - a[i]) / d[i];
        let tb = (hi - a[i]) / d[i];
        t0 = t0.max(ta.min(tb));
        t1 = t1.min(ta.max(tb));
    }
    if t0 > t1 {
        return seg.to_vec();
    }
    vec![add(a, &scale(&d, t0)), add(a, &scale(&d, t1))]
}

impl Scene<'_> {
    pub fn add_angle_mark(&mut self, ps: &[Point], mods: &[String], tex: Option<String>) {
        if ps.len() < 3 {
            return;
        }
        let same = |q: &[Point; 3]| -> bool {
            const EPS: f64 = 1e-9;
            let near = |a: &Point, b: &Point| (a[0] - b[0]).abs() < EPS && (a[1] - b[1]).abs() < EPS;
            near(&q[1], &ps[1])
                && ((near(&q[0], &ps[0]) && near(&q[2], &ps[2])) || (near(&q[0], &ps[2]) && near(&q[2], &ps[0])))
        };
        for it in &mut self.math_items {
            if let MathItem::AngleMark { pts: q, mods: m, tex: t } = it {
                if same(q) && (t.is_none() || tex.is_none()) {
                    for md in mods {
                        if !m.contains(md) {
                            m.push(md.clone());
                        }
                    }
                    if t.is_none() {
                        *t = tex;
                    }
                    return;
                }
            }
        }
        self.math_items.push(MathItem::AngleMark {
            pts: [ps[0].clone(), ps[1].clone(), ps[2].clone()],
            mods: mods.to_vec(),
            tex,
        });
    }
}