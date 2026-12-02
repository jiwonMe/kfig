use crate::geom::{add, norm, scale, sub, unit, v2, Point};
use crate::scene::{Label, LabelData, MathItem, Prim, Scene, ARC_R, TARGET, W};

pub struct PxScene {
    pub prims: Vec<Prim>,
    pub points: std::collections::HashMap<String, Point>,
    pub labels: Vec<Label>,
    pub dots: Vec<Point>,
    pub hollows: Vec<Point>,
    pub span: f64,
}

pub fn to_px(scene: &Scene) -> (impl Fn(&Point) -> Point, f64) {
    let mut pts: Vec<Point> = scene
        .prims
        .iter()
        .filter(|p| !p.pts.is_empty())
        .flat_map(|p| p.pts.clone())
        .collect();
    pts.extend(scene.points.values().cloned());
    for it in &scene.math_items {
        if let MathItem::Arrow { a, b, .. } = it {
            pts.push(a.clone());
            pts.push(b.clone());
        }
    }
    let mut lo = [f64::INFINITY, f64::INFINITY];
    let mut hi = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    if pts.is_empty() {
        pts.push(v2(0.0, 0.0));
    }
    for p in &pts {
        lo[0] = lo[0].min(p[0]);
        hi[0] = hi[0].max(p[0]);
        lo[1] = lo[1].min(p[1]);
        hi[1] = hi[1].max(p[1]);
    }
    let ratio = scene
        .axes
        .as_ref()
        .map(|a| a.ratio)
        .unwrap_or(1.0);
    let span = (hi[0] - lo[0]).max((hi[1] - lo[1]) * ratio).max(1e-9);
    let mut s = TARGET / span;
    if let Some(ppu) = scene.ppu {
        s = ppu;
    }
    if let Some(us) = scene.unit_scale {
        s = us;
    }
    let c = v2((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let mx = if scene.panel.args.get("mirror").is_some() {
        -1.0
    } else {
        1.0
    };
    let transform = move |p: &Point| v2(mx * (p[0] - c[0]) * s, (p[1] - c[1]) * s * ratio);
    (transform, s)
}

pub fn build_px(scene: &Scene) -> PxScene {
    let (t, _s) = to_px(scene);
    let mut prims = Vec::new();
    for p in &scene.prims {
        let mut q = Prim::path(p.pts.iter().map(|x| t(x)).collect());
        q.closed = p.closed;
        q.width = p.width;
        q.dash = p.dash.clone();
        q.fill = p.fill.clone();
        q.stroke = p.stroke.clone();
        q.layer = p.layer;
        q.kind = p.kind.clone();
        prims.push(q);
    }
    let points: std::collections::HashMap<_, _> = scene.points.iter().map(|(k, v)| (k.clone(), t(v))).collect();
    let mut labels = Vec::new();
    for l in &scene.labels {
        labels.push(transform_label(l, &t));
    }
    let mut extra = Vec::new();
    for it in &scene.math_items {
        match it {
            MathItem::Arrow { a, b, w } => {
                extra.push(arrowhead(&t(a), &t(b), *w));
            }
            MathItem::RightMark { pts, .. } => {
                let b = t(&scene.proj.project(&pts[0]));
                let a = t(&scene.proj.project(&pts[1]));
                let c = t(&scene.proj.project(&pts[2]));
                let u = scale(&unit(&sub(&b, &a)).unwrap_or(v2(1.0, 0.0)), crate::scene::RIGHT);
                let w = scale(&unit(&sub(&c, &a)).unwrap_or(v2(0.0, 1.0)), crate::scene::RIGHT);
                extra.push(Prim::path(vec![add(&a, &u), add(&add(&a, &u), &w), add(&a, &w)]).with_style(W * 0.9, None, None));
            }
            MathItem::Ticks { a, b, n } => {
                let a = t(a);
                let b = t(b);
                let m = scale(&add(&a, &b), 0.5);
                let d = unit(&sub(&b, &a)).unwrap_or(v2(1.0, 0.0));
                let nn = v2(-d[1], d[0]);
                for j in 0..*n {
                    let o = add(&m, &scale(&d, (j as f64 - (*n as f64 - 1.0) / 2.0) * 3.2));
                    extra.push(Prim::path(vec![sub(&o, &scale(&nn, 4.5)), add(&o, &scale(&nn, 4.5))]));
                }
            }
            MathItem::AngleMark { pts, mods, tex } => {
                expand_angle_mark(scene, &t, &mut extra, &mut labels, pts, mods, tex);
            }
            MathItem::Leader { pls, dir: _, tex } => {
                let mut d = LabelData::default();
                if let Some(pl) = pls.first() {
                    if let Some(last) = pl.last() {
                        d.p = Some(t(last));
                    }
                }
                labels.push(Label::new(tex.clone(), "fixed", d));
            }
        }
    }
    prims.extend(extra);
    let dots: Vec<Point> = scene.dots.iter().map(|p| t(p)).collect();
    let hollows: Vec<Point> = scene.hollows.iter().map(|p| t(p)).collect();
    let (_, s) = to_px(scene);
    PxScene {
        prims,
        points,
        labels,
        dots,
        hollows,
        span: s,
    }
}

fn transform_label(l: &Label, t: &dyn Fn(&Point) -> Point) -> Label {
    let mut d = l.data.clone();
    if let Some(ref p) = d.p {
        d.p = Some(t(p));
    }
    if let Some(ref a) = d.a {
        d.a = Some(t(a));
    }
    if let Some(ref b) = d.b {
        d.b = Some(t(b));
    }
    if let Some(ref pls) = d.pls {
        d.pls = Some(pls.iter().map(|pl| pl.iter().map(|x| t(x)).collect()).collect());
    }
    if let Some(ref f) = d.foot {
        d.foot = Some(t(f));
    }
    if let Some(ref poly) = d.poly {
        d.poly = Some(poly.iter().map(|x| t(x)).collect());
    }
    Label {
        tex: l.tex.clone(),
        kind: l.kind.clone(),
        data: d,
        fs: l.fs,
        color: l.color.clone(),
        w: l.w,
        h: l.h,
        center: None,
    }
}

fn arrowhead(a: &Point, b: &Point, w: f64) -> Prim {
    let d = unit(&sub(b, a)).unwrap_or(v2(1.0, 0.0));
    let n = v2(-d[1], d[0]);
    let l = 7.5 + w;
    let ww = 3.0 + 0.6 * w;
    let tip = b.clone();
    let mut pr = Prim::path(vec![
        tip.clone(),
        sub(&sub(&tip, &scale(&d, l)), &scale(&n, -ww)),
        sub(&tip, &scale(&d, l * 0.72)),
        sub(&add(&sub(&tip, &scale(&d, l)), &scale(&n, ww)), &v2(0.0, 0.0)),
    ]);
    pr = Prim::path(vec![
        tip.clone(),
        add(&sub(&tip, &scale(&d, l)), &scale(&n, ww)),
        sub(&tip, &scale(&d, l * 0.72)),
        sub(&sub(&tip, &scale(&d, l)), &scale(&n, ww)),
    ]);
    pr.closed = true;
    pr.fill = Some("#000000".into());
    pr.width = 0.01;
    pr.layer = 3;
    pr.kind = "head".into();
    pr
}

fn expand_angle_mark(
    scene: &Scene,
    t: &dyn Fn(&Point) -> Point,
    extra: &mut Vec<Prim>,
    labels: &mut Vec<Label>,
    pts: &[Point; 3],
    mods: &[String],
    tex: &Option<String>,
) {
    let b = t(&scene.p2(&pts[0]));
    let a = t(&scene.p2(&pts[1]));
    let c = t(&scene.p2(&pts[2]));
    let mut r = ARC_R;
    let a0 = (b[1] - a[1]).atan2(b[0] - a[0]);
    let a1 = (c[1] - a[1]).atan2(c[0] - a[0]);
    let mut da = ((a1 - a0 + std::f64::consts::PI) % std::f64::consts::TAU) - std::f64::consts::PI;
    if da.abs() > std::f64::consts::FRAC_PI_2 * 3.0 {
        da = da - da.signum() * std::f64::consts::TAU;
    }
    if da.abs() < 1e-3 {
        return;
    }
    let narc = if mods.iter().any(|m| m == "triple") {
        3
    } else if mods.iter().any(|m| m == "double") {
        2
    } else {
        1
    };
    for j in 0..narc {
        let rr = r + j as f64 * 3.2;
        let arc: Vec<Point> = (0..30)
            .map(|k| {
                let u = k as f64 / 29.0;
                let ang = a0 + da * u;
                v2(a[0] + rr * ang.cos(), a[1] + rr * ang.sin())
            })
            .collect();
        let mut pr = Prim::path(arc);
        pr.width = W * 0.9;
        pr.kind = "arc".into();
        extra.push(pr);
    }
    if let Some(tex) = tex {
        let mid = a0 + da / 2.0;
        let mut d = LabelData::default();
        d.p = Some(a.clone());
        d.dir = Some(crate::scene::LabelDir::Vec(v2(mid.cos(), mid.sin())));
        d.r = Some(r);
        d.span = Some(da.abs());
        labels.push(Label::new(tex.clone(), "angle", d));
    }
}