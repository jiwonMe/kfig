use thiserror::Error;

#[derive(Debug, Clone, Error)]
#[error("{0}")]
pub struct GeoFail(pub String);

impl GeoFail {
    pub fn msg(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

pub type GeoResult<T> = Result<T, GeoFail>;