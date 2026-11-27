use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum ServiceError {
    MissingEnv(&'static str),
    Transport(reqwest::Error),
    HttpStatus(reqwest::StatusCode),
    Api(InfraiApiError),
    Serde(serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct InfraiApiError {
    pub code: String,
    pub message: String,
    pub status: u16,
}

impl Display for ServiceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::MissingEnv(name) => write!(f, "missing environment variable: {name}"),
            ServiceError::Transport(err) => write!(f, "transport error: {err}"),
            ServiceError::HttpStatus(status) => write!(f, "unexpected http status: {status}"),
            ServiceError::Api(err) => write!(f, "api error {}: {}", err.code, err.message),
            ServiceError::Serde(err) => write!(f, "json error: {err}"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<reqwest::Error> for ServiceError {
    fn from(value: reqwest::Error) -> Self {
        ServiceError::Transport(value)
    }
}

impl From<serde_json::Error> for ServiceError {
    fn from(value: serde_json::Error) -> Self {
        ServiceError::Serde(value)
    }
}
