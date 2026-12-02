use std::collections::HashSet;

use crate::ast::Expr;
use crate::error::KFigError;
use crate::geom::GeoObject;
use crate::geom::{norm, Point, View};
use crate::model::{split_seq, Evaluator, Env, Panel, Value};
use crate::model::is_point_name;
use crate::Stmt;

use super::draw::{self, AxesState};
use super::occluder::{Occ, SheetOcc, SphereOcc, HullOcc};
use super::proj::Proj;
use super::tex::point_tex;
use super::types::{Label, LabelData, MathItem, Prim};
use super::LabelDir;

pub struct Scene<'a> {
    pub panel: &'a Panel,
    pub env: Env,
    pub proj: Proj,
    pub prims: Vec<Prim>,
    pub labels: Vec<Label>,
    pub points: std::collections::HashMap<String, Point>,
    pub hidden_names: HashSet<String>,
    pub dots: Vec<Point>,
    pub hollows: Vec<Point>,
    pub label_override: std::collections::HashMap<String, String>,
    pub label_dir: std::collections::HashMap<String, String>,
    pub occ: Vec<(Occ, Option<usize>)>,
    pub math_items: Vec<MathItem>,
    pub assets: Vec<(Stmt, crate::geom::Misc)>,
    pub ref3: f64,
    pub axes: Option<AxesState>,
    pub(crate) draw_vals: Vec<(Stmt, Option<Value>)>,
    pub span: Option<f64>,
    pub unit_scale: Option<f64>,
    pub ppu: Option<f64>,
}

impl<'a> Scene<'a> {
    pub fn build(panel: &'a Panel, env: Env) -> Result<Self, KFigError> {
        let proj = Proj::new(&panel, &env);
        let ref3 = panel.ref_len(&env);
        let ev = Evaluator::new(&panel);
        let mut s = Self {
            panel,
            env: env.clone(),
            proj: proj.clone(),
            prims: vec![],
            labels: vec![],
            points: std::collections::HashMap::new(),
            hidden_names: HashSet::new(),
            dots: vec![],
            hollows: vec![],
            label_override: std::collections::HashMap::new(),
            label_dir: std::collections::HashMap::new(),
            occ: vec![],
            math_items: vec![],
            assets: vec![],
            ref3,
            axes: None,
            draw_vals: vec![],
            span: None,
            unit_scale: None,
            ppu: None,
        };
        s.run_build(&ev)?;
        Ok(s)
    }

    pub fn p2(&self, p: &[f64]) -> Point {
        self.proj.project(p)
    }

    fn run_build(&mut self, ev: &Evaluator) -> Result<(), KFigError> {
        for st in &self.panel.annots.clone() {
            if let Some(Expr::Call(c)) = &st.expr {
                if c.fn_name == "hide" {
                    for a in &c.args {
                        if let Expr::Name(n) = a {
                            let ids = split_seq(&n.id).unwrap_or_else(|| vec![n.id.clone()]);
                            self.hidden_names.extend(ids);
                        }
                    }
                }
            }
        }
        for (k, v) in &self.env {
            if v.is_point() && k.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && is_point_name(k) {
                if let Some(p) = v.as_point() {
                    self.points.insert(k.clone(), self.p2(p));
                }
            }
        }
        let draws: Vec<Stmt> = self.panel.draws.clone();
        for st in &draws {
            let val = self.value(st, ev)?;
            if let Some(v) = val.clone() {
                self.register_occluder(st, &v);
            }
            self.draw_vals.push((st.clone(), val));
        }
        for (_, v) in &self.draw_vals {
            if let Some(Value::Misc(m)) = v {
                if m.kind == "axes" {
                    self.axes = Some(AxesState::from_misc(m));
                }
            }
        }
        if self.axes.is_some() && self.panel.dim == 2 {
            draw::auto_axes(self);
        }
        let dv = self.draw_vals.clone();
        for (st, val) in dv {
            if let Some(v) = val {
                draw::draw_value(self, &st, &v, ev)?;
            }
        }
        if !self.assets.is_empty() {
            super::assets::layout_assets(self)?;
        }
        let annots = self.panel.annots.clone();
        for st in annots {
            super::annot::annot(self, &st, ev)?;
        }
        for (name, p) in self.points.clone() {
            if self.hidden_names.contains(&name) {
                continue;
            }
            let tex = self
                .label_override
                .get(&name)
                .cloned()
                .unwrap_or_else(|| point_tex(&name));
            let mut data = LabelData::default();
            data.p = Some(p.clone());
            data.name = Some(name.clone());
            if let Some(d) = self.label_dir.get(&name) {
                data.dir = Some(LabelDir::Named(d.clone()));
            }
            if let Some(ax) = &self.axes {
                if self.panel.dim == 2 {
                    let (x0, x1, y0, y1) = ax.ranges_2d(self.view_box());
                    let eps = 1e-3 * (x1 - x0).max(y1 - y0);
                    if p[1].abs() < eps && p[0].abs() > eps {
                        data.onaxis = Some("x".into());
                    } else if p[0].abs() < eps && p[1].abs() > eps {
                        data.onaxis = Some("y".into());
                    } else if p[0].abs() < eps && p[1].abs() < eps {
                        data.onaxis = Some("O".into());
                    }
                }
            }
            self.labels.push(Label::new(tex, "point", data));
        }
        Ok(())
    }

    fn register_occluder(&mut self, st: &Stmt, val: &Value) {
        let Some(obj) = val.as_object() else { return };
        match obj {
            GeoObject::Sphere(s) if !st.mods.iter().any(|m| m == "hidden") => {
                self.occ.push((Occ::Sphere(SphereOcc::new(s.c.clone(), s.r, self.proj.clone())), None));
            }
            GeoObject::Polygon(p) if st.mods.iter().any(|m| m == "sheet") && self.panel.dim == 3 => {
                self.occ
                    .push((Occ::Sheet(SheetOcc::new(&p.pts, self.proj.clone())), None));
            }
            GeoObject::Solid(sol) if !st.mods.iter().any(|m| m == "hidden") && sol.kind == "hull" => {
                self.occ
                    .push((Occ::Hull(HullOcc::new(&sol.verts, self.proj.clone())), None));
            }
            _ => {}
        }
    }

    pub fn view_box(&self) -> View {
        if let Some(ax) = &self.axes {
            if let Some(x) = ax.x_range {
                let y = ax.y_range.unwrap_or((-10.0, 10.0));
                return (x, y);
            }
        }
        self.panel.view_for(&self.env)
    }

    fn value(&self, st: &Stmt, ev: &Evaluator) -> Result<Option<Value>, KFigError> {
        if st.kind == "assign" {
            return Ok(st.name.as_ref().and_then(|n| self.env.get(n).cloned()));
        }
        let Some(e) = &st.expr else {
            return Ok(None);
        };
        if let Expr::Call(c) = e {
            if c.fn_name == "angle" {
                let pts = draw::pts_args(self, ev, &c.args)?;
                return Ok(Some(Value::Tuple(vec![
                    Value::Str("anglemark".into()),
                    Value::PointSeq(pts),
                ])));
            }
            if c.fn_name == "rightangle" {
                let pts = draw::pts_args(self, ev, &c.args)?;
                return Ok(Some(Value::Tuple(vec![
                    Value::Str("rightmark".into()),
                    Value::PointSeq(pts),
                ])));
            }
        }
        ev.ev(e, &self.env).map(Some).map_err(|mut ex| {
            ex.line = ex.line.max(st.line);
            ex
        })
    }
}