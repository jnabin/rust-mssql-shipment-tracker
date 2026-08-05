use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database unavailable")]
    DbUnavailable(#[source] bb8::RunError<bb8_tiberius::Error>),
    #[error("database error: {0}")]
    Db(#[from] tiberius::error::Error),
    #[error("shipment not found")]
    NotFound,
    #[error("invalid status '{0}', expected one of: created, in_transit, delivered, delayed")]
    InvalidStatus(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self {
            AppError::DbUnavailable(_) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "database unavailable, the pool will reconnect automatically".to_string(),
            ),
            AppError::Db(e) => match e {
                tiberius::error::Error::Io { .. } => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "database connection lost, retrying on next request".to_string(),
                ),
                _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            },
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::InvalidStatus(_) => (StatusCode::BAD_REQUEST, self.to_string()),
        };
        tracing::warn!("request failed: {status} {msg}");
        (status, Json(json!({ "error": msg }))).into_response()
    }
}
