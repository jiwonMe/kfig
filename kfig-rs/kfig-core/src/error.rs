use std::fmt;

#[derive(Debug, Clone)]
pub struct KFigError {
    pub line: u32,
    pub msg: String,
    pub hint: Option<String>,
    /// Geometric construction failure (Python `GeoFail`): skip probe starts, BIG residuals.
    pub geo: bool,
}

impl KFigError {
    pub fn new(line: u32, msg: impl Into<String>) -> Self {
        Self {
            line,
            msg: msg.into(),
            hint: None,
            geo: false,
        }
    }

    pub fn with_hint(line: u32, msg: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            line,
            msg: msg.into(),
            hint: Some(hint.into()),
            geo: false,
        }
    }

    pub fn geo(line: u32, msg: impl Into<String>) -> Self {
        Self {
            line,
            msg: msg.into(),
            hint: None,
            geo: true,
        }
    }

    pub fn is_geo(&self) -> bool {
        self.geo
    }

    pub fn format(&self) -> String {
        let mut s = if self.line > 0 {
            format!("line {}: {}", self.line, self.msg)
        } else {
            self.msg.clone()
        };
        if let Some(h) = &self.hint {
            s.push_str(&format!("\n  hint: {}", h));
        }
        s
    }
}

impl fmt::Display for KFigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format())
    }
}

impl std::error::Error for KFigError {}