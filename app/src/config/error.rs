use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{message}")]
    Http { status_code: u16, message: String },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub fn http_exception(message: impl Into<String>, status_code: u16) -> AppError {
    AppError::Http {
        status_code,
        message: message.into(),
    }
}
