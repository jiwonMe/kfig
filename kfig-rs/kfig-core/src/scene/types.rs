use crate::geom::Point;

use super::style;

#[derive(Clone, Debug)]
pub struct Prim {
    pub pts: Vec<Point>,
    pub closed: bool,
    pub width: f64,
    pub dash: Option<String>,
    pub fill: Option<String>,
    pub stroke: String,
    pub layer: i32,
    pub kind: String,
    pub obstacle: bool,
}

impl Prim {
    pub fn path(pts: Vec<Point>) -> Self {
        Self {
            pts,
            closed: false,
            width: style::W,
            dash: None,
            fill: None,
            stroke: style::BLACK.to_string(),
            layer: 1,
            kind: "path".to_string(),
            obstacle: true,
        }
    }

    pub fn with_style(mut self, width: f64, dash: Option<String>, fill: Option<String>) -> Self {
        self.width = width;
        self.dash = dash;
        self.fill = fill;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct LabelData {
    pub p: Option<Point>,
    pub a: Option<Point>,
    pub b: Option<Point>,
    pub pls: Option<Vec<Vec<Point>>>,
    pub foot: Option<Point>,
    pub poly: Option<Vec<Point>>,
    pub dir: Option<LabelDir>,
    pub onaxis: Option<String>,
    pub rays: Option<Vec<Point>>,
    pub r: Option<f64>,
    pub span: Option<f64>,
    pub line: bool,
    pub name: Option<String>,
}

#[derive(Clone, Debug)]
pub enum LabelDir {
    Named(String),
    Vec(Point),
}

#[derive(Clone, Debug)]
pub struct Label {
    pub tex: String,
    pub kind: String,
    pub data: LabelData,
    pub fs: f64,
    pub color: String,
    pub w: f64,
    pub h: f64,
    pub center: Option<Point>,
}

impl Label {
    pub fn new(tex: String, kind: impl Into<String>, data: LabelData) -> Self {
        let kind = kind.into();
        let (w, h) = super::tex::tex_size(&tex, style::FONT);
        Self {
            tex,
            kind,
            data,
            fs: style::FONT,
            color: style::BLACK.to_string(),
            w,
            h,
            center: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum MathItem {
    Arrow { a: Point, b: Point, w: f64 },
    AngleMark { pts: [Point; 3], mods: Vec<String>, tex: Option<String> },
    RightMark { pts: [Point; 3], mods: Vec<String> },
    Ticks { a: Point, b: Point, n: i32 },
    Leader {
        pls: Vec<Vec<Point>>,
        dir: LabelDir,
        tex: String,
    },
}