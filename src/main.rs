mod db;
mod error;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use std::time::Duration;

use crate::db::DbPool;
use crate::error::AppError;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let pool = db::build_pool().await?;

    // If SQL Server is not up yet, keep retrying instead of exiting.
    let mut delay = 1;
    loop {
        match db::ensure_schema(&pool).await {
            Ok(()) => {
                tracing::info!("connected to SQL Server, schema ready");
                break;
            }
            Err(e) => {
                tracing::warn!("database not ready ({e}), retrying in {delay}s");
                tokio::time::sleep(Duration::from_secs(delay)).await;
                delay = (delay * 2).min(10);
            }
        }
    }

    let app = Router::new()
        .route("/health", get(health))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("listening on http://localhost:8080");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health(State(pool): State<DbPool>) -> Result<Json<Value>, AppError> {
    db::health(&pool).await?;
    Ok(Json(json!({ "status": "ok", "database": "connected" })))
}
