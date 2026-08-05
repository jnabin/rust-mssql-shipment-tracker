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
        };
        tracing::warn!("request failed: {status} {msg}");
        (status, Json(json!({ "error": msg }))).into_response()
    }
}
