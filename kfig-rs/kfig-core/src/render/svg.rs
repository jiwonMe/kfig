use crate::geom::{v2, Point};
use crate::scene::{is_plain, Label, Prim, BLACK, DOTR, FILL, W};

pub struct PanelPx {
    pub prims: Vec<Prim>,
    pub labels: Vec<Label>,
    pub dots: Vec<Point>,
    pub hollows: Vec<Point>,
    pub offset: Point,
}

pub fn canvas_bounds(panels: &[PanelPx]) -> (f64, f64, f64, f64) {
    let mut lo = [f64::INFINITY, f64::INFINITY];
    let mut hi = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for pan in panels {
        let sh = &pan.offset;
        for p in &pan.prims {
            for q in &p.pts {
                let x = q[0] + sh[0];
                let y = q[1] + sh[1];
                lo[0] = lo[0].min(x);
                hi[0] = hi[0].max(x);
                lo[1] = lo[1].min(y);
                hi[1] = hi[1].max(y);
            }
        }
        for l in &pan.labels {
            if let Some(ref c) = l.center {
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        let x = c[0] + sh[0] + sx * l.w / 2.0;
                        let y = c[1] + sh[1] + sy * l.h / 2.0;
                        lo[0] = lo[0].min(x);
                        hi[0] = hi[0].max(x);
                        lo[1] = lo[1].min(y);
                        hi[1] = hi[1].max(y);
                    }
                }
            }
        }
        for q in pan.dots.iter().chain(pan.hollows.iter()) {
            let x = q[0] + sh[0];
            let y = q[1] + sh[1];
            lo[0] = lo[0].min(x - DOTR);
            hi[0] = hi[0].max(x + DOTR);
            lo[1] = lo[1].min(y - DOTR);
            hi[1] = hi[1].max(y + DOTR);
        }
    }
    if !lo[0].is_finite() {
        return (-40.0, 40.0, -40.0, 40.0);
    }
    (lo[0] - 40.0, hi[0] + 40.0, lo[1] - 40.0, hi[1] + 40.0)
}

pub fn render_svg(panels: &[PanelPx]) -> String {
    let (x0, x1, y0, y1) = canvas_bounds(panels);
    let w = (x1 - x0).ceil();
    let h = (y1 - y0).ceil();
    let cx = (x0 + x1) / 2.0;
    let cy = (y0 + y1) / 2.0;
    let mut out = String::new();
    out.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}">"#
    ));
    out.push('\n');
    out.push_str(&format!(
        r#"<g transform="translate({:.3},{:.3}) scale(1,-1)">"#,
        w / 2.0 - cx,
        h / 2.0 + cy
    ));
    out.push('\n');
    let mut sorted: Vec<_> = panels.iter().collect();
    for pan in sorted {
        let sh = &pan.offset;
        let mut prims: Vec<_> = pan.prims.iter().collect();
        prims.sort_by_key(|p| p.layer);
        for p in prims {
            emit_prim(&mut out, p, sh);
        }
        for q in &pan.dots {
            let x = q[0] + sh[0];
            let y = q[1] + sh[1];
            out.push_str(&format!(
                r#"<circle cx="{x:.3}" cy="{y:.3}" r="{:.2}" fill="{}" stroke="none"/>"#,
                DOTR,
                BLACK
            ));
            out.push('\n');
        }
        for q in &pan.hollows {
            let x = q[0] + sh[0];
            let y = q[1] + sh[1];
            out.push_str(&format!(
                "<circle cx=\"{x:.3}\" cy=\"{y:.3}\" r=\"{:.2}\" fill=\"#ffffff\" stroke=\"{BLACK}\" stroke-width=\"{:.2}\"/>",
                DOTR + 0.3,
                W
            ));
            out.push('\n');
        }
    }
    out.push_str("</g>\n");
    let ox = w / 2.0 - cx;
    let oy = h / 2.0 + cy;
    for pan in panels {
        let sh = &pan.offset;
        for l in &pan.labels {
            if let Some(ref c) = l.center {
                let px = c[0] + sh[0];
                let py = c[1] + sh[1];
                emit_label(
                    &mut out,
                    l,
                    v2(ox + px, oy - py),
                );
            }
        }
    }
    out.push_str("</svg>\n");
    out
}

fn emit_prim(out: &mut String, p: &Prim, sh: &Point) {
    if p.fill.is_some() && p.pts.len() >= 3 {
        let d: String = p
            .pts
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let x = q[0] + sh[0];
                let y = q[1] + sh[1];
                if i == 0 {
                    format!("M {x:.3} {y:.3}")
                } else {
                    format!(" L {x:.3} {y:.3}")
                }
            })
            .collect::<Vec<_>>()
            .join("");
        let fill = p.fill.as_deref().unwrap_or(FILL);
        let stroke = if p.width > 0.02 { &p.stroke } else { "none" };
        let sw = if p.width > 0.02 { p.width } else { 0.0 };
        out.push_str(&format!(
            r#"<path d="{d} Z" fill="{fill}" stroke="{stroke}" stroke-width="{sw:.3}"/>"#,
        ));
        out.push('\n');
        return;
    }
    if p.pts.len() < 2 {
        return;
    }
    let d: String = p
        .pts
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let x = q[0] + sh[0];
            let y = q[1] + sh[1];
            if i == 0 {
                format!("M {x:.3} {y:.3}")
            } else {
                format!(" L {x:.3} {y:.3}")
            }
        })
        .collect::<Vec<_>>()
        .join("");
    let close = if p.closed && p.pts.len() >= 3 { " Z" } else { "" };
    let dash = p
        .dash
        .as_ref()
        .map(|d| format!(r#" stroke-dasharray="{d}""#))
        .unwrap_or_default();
    out.push_str(&format!(
        r#"<path d="{d}{close}" fill="none" stroke="{}" stroke-width="{:.3}" stroke-linecap="round"{dash}/>"#,
        p.stroke, p.width
    ));
    out.push('\n');
}

fn emit_label(out: &mut String, l: &Label, c: Point) {
    let w = l.w.max(l.fs);
    let h = l.h.max(l.fs * 1.2);
    if is_plain(&l.tex) {
        let esc = xml_escape(&l.tex);
        out.push_str(&format!(
            r#"<text x="{:.3}" y="{:.3}" font-family="'Noto Serif KR',serif" font-size="{:.1}" fill="{}" text-anchor="middle" dominant-baseline="middle">{esc}</text>"#,
            c[0], c[1], l.fs, l.color
        ));
    } else {
        let tex = escape_attr(&l.tex);
        let x = c[0] - w / 2.0;
        let y = c[1] - h / 2.0;
        out.push_str(&format!(
            r#"<foreignObject x="{x:.3}" y="{y:.3}" width="{w:.1}" height="{h:.1}" overflow="visible">"#,
        ));
        out.push_str(&format!(
            r#"<div xmlns="http://www.w3.org/1999/xhtml" class="kfig-katex" data-katex="{tex}" style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:{:.1}px;color:{}"></div></foreignObject>"#,
            l.fs,
            l.color
        ));
    }
    out.push('\n');
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_attr(s: &str) -> String {
    xml_escape(&s.replace('"', "&quot;"))
}