use crate::ast::Expr;
use crate::error::KFigError;
use crate::geom::{GeoObject, LineKind, Point};
use crate::geom::{polyline_curve, Line};
use crate::model::{split_seq, Evaluator, Value};
use crate::Stmt;

use super::draw::{line_extent, pts_args};
use super::scene::Scene;
use super::style;
use super::tex::{fmt_num, point_tex};
use super::types::{Label, LabelData, MathItem, LabelDir};

pub fn annot(scene: &mut Scene, st: &Stmt, ev: &Evaluator) -> Result<(), KFigError> {
    let Some(Expr::Call(c)) = &st.expr else {
        return Ok(());
    };
    let env = &scene.env;
    match c.fn_name.as_str() {
        "hide" => Ok(()),
        "dot" | "hollow" => {
            for a in &c.args {
                let v = ev.ev(a, env)?;
                let ps: Vec<Point> = match &v {
                    Value::PointSeq(ps) => ps.clone(),
                    Value::Point(p) => vec![p.clone()],
                    _ => continue,
                };
                for p in ps {
                    let q = scene.p2(&p);
                    if c.fn_name == "dot" {
                        scene.dots.push(q);
                    } else {
                        scene.hollows.push(q);
                    }
                }
            }
            Ok(())
        }
        "label" => label_annot(scene, st, c, ev),
        "text" => {
            let p = ev.ev(&c.args[0], env)?.as_point().cloned().ok_or_else(|| KFigError::new(st.line, "point"))?;
            let tex = ev.ev(&c.args[1], env)?;
            let s = tex_to_string(tex);
            let mut d = LabelData::default();
            d.p = Some(scene.p2(&p));
            scene.labels.push(Label::new(s, "fixed", d));
            Ok(())
        }
        "ticks" => {
            let n = c.kw.get("n").and_then(|e| ev.ev(e, env).ok()).and_then(|v| v.as_f64()).unwrap_or(1.0) as i32;
            for a in &c.args {
                let v = ev.ev(a, env)?;
                let line = line_from_value(&v);
                if let Some(l) = line {
                    scene.math_items.push(MathItem::Ticks {
                        a: scene.p2(&l.p),
                        b: scene.p2(&l.q),
                        n,
                    });
                }
            }
            Ok(())
        }
        "xtick" | "ytick" => {
            let v = ev.ev(&c.args[0], env)?.as_f64().unwrap_or(0.0);
            let tex = if c.args.len() > 1 {
                tex_to_string(ev.ev(&c.args[1], env)?)
            } else {
                fmt_num(v)
            };
            let p = if c.fn_name == "xtick" {
                vec![v, 0.0]
            } else {
                vec![0.0, v]
            };
            let mut d = LabelData::default();
            d.p = Some(p);
            scene.labels.push(Label::new(tex, c.fn_name.clone(), d));
            Ok(())
        }
        "show" | "pose" | "guide" | "dimension" => Ok(()),
        _ => Err(KFigError::new(st.line, format!("unknown annotation {}()", c.fn_name))),
    }
}

fn label_annot(scene: &mut Scene, st: &Stmt, c: &crate::ast::Call, ev: &Evaluator) -> Result<(), KFigError> {
    let env = &scene.env;
    let tgt = &c.args[0];
    let tex = if c.args.len() > 1 {
        ev.ev(&c.args[1], env)?
    } else {
        Value::Str(String::new())
    };
    let mut tex_s = match &tex {
        Value::Str(s) => s.clone(),
        Value::Num(n) => fmt_num(*n),
        _ => return Err(KFigError::new(st.line, "label tex")),
    };
    if let Expr::Name(n) = tgt {
        if scene.points.contains_key(&n.id) && split_seq(&n.id).is_none() {
            scene.label_override.insert(n.id.clone(), point_tex(&tex_s));
            return Ok(());
        }
    }
    if let Expr::Call(cc) = tgt {
        if cc.fn_name == "angle" {
            let pts = pts_args(scene, ev, &cc.args)?;
            scene.add_angle_mark(&pts, &st.mods, Some(tex_s));
            return Ok(());
        }
    }
    let v = ev.ev(tgt, env)?;
    if let Value::PointSeq(ps) = &v {
        if ps.len() == 2 {
            let l = Line::segment(ps[0].clone(), ps[1].clone());
            return label_line(scene, st, &l, tex_s);
        }
    }
    if let Some(l) = line_from_value(&v) {
        return label_line(scene, st, &l, tex_s);
    }
    if let Some(go) = v.as_object() {
        return label_curve(scene, st, go, tex_s);
    }
    if let Some(p) = v.as_point() {
        let mut d = LabelData::default();
        d.p = Some(scene.p2(p));
        scene.labels.push(Label::new(tex_s, "free", d));
        return Ok(());
    }
    Err(KFigError::new(st.line, "label: unsupported target"))
}

fn label_line(scene: &mut Scene, st: &Stmt, l: &Line, tex: String) -> Result<(), KFigError> {
    let mut d = LabelData::default();
    d.a = Some(scene.p2(&l.p));
    d.b = Some(scene.p2(&l.q));
    scene.labels.push(Label::new(tex, "segment", d));
    Ok(())
}

fn label_curve(scene: &mut Scene, _st: &Stmt, go: GeoObject, tex: String) -> Result<(), KFigError> {
    let view = scene.view_box();
    let pls: Vec<Vec<Point>> = match &go {
        GeoObject::Circle(c) => {
            let pts: Vec<Point> = (0..241)
                .map(|i| {
                    let t = i as f64 / 240.0 * std::f64::consts::TAU;
                    c.at(t).unwrap_or(vec![0.0, 0.0])
                })
                .map(|p| scene.p2(&p))
                .collect();
            vec![pts]
        }
        GeoObject::Arc(a) => {
            let pts = a
                .sample(120)
                .unwrap_or_default()
                .into_iter()
                .map(|p| scene.p2(&p))
                .collect();
            vec![pts]
        }
        _ => polyline_curve(&go, view, 400)
            .unwrap_or_default()
            .into_iter()
            .map(|pl| pl.into_iter().map(|p| scene.p2(&p)).collect())
            .collect(),
    };
    let mut d = LabelData::default();
    d.pls = Some(pls);
    scene.labels.push(Label::new(tex, "curve", d));
    Ok(())
}

fn line_from_value(v: &Value) -> Option<Line> {
    match v {
        Value::Line(l) => Some(l.clone()),
        Value::PointSeq(ps) if ps.len() == 2 => Some(Line::segment(ps[0].clone(), ps[1].clone())),
        _ => None,
    }
}

fn tex_to_string(v: Value) -> String {
    match v {
        Value::Str(s) => s,
        Value::Num(n) => fmt_num(n),
        _ => String::new(),
    }
}