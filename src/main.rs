mod db;
mod error;
mod models;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::time::Duration;

use crate::db::DbPool;
use crate::error::AppError;
use crate::models::{NewShipment, Shipment, StatusUpdate, VALID_STATUSES};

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
        .route("/", get(|| async { Html(include_str!("index.html")) }))
        .route("/health", get(health))
        .route("/shipments", get(list_shipments).post(create_shipment))
        .route("/shipments/{id}", get(get_shipment))
        .route("/shipments/{id}/status", patch(update_status))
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

async fn list_shipments(State(pool): State<DbPool>) -> Result<Json<Vec<Shipment>>, AppError> {
    Ok(Json(db::list_shipments(&pool).await?))
}

async fn get_shipment(
    State(pool): State<DbPool>,
    Path(id): Path<i32>,
) -> Result<Json<Shipment>, AppError> {
    Ok(Json(db::get_shipment(&pool, id).await?))
}

async fn create_shipment(
    State(pool): State<DbPool>,
    Json(new): Json<NewShipment>,
) -> Result<(StatusCode, Json<Shipment>), AppError> {
    let shipment = db::create_shipment(&pool, &new).await?;
    Ok((StatusCode::CREATED, Json(shipment)))
}

async fn update_status(
    State(pool): State<DbPool>,
    Path(id): Path<i32>,
    Json(update): Json<StatusUpdate>,
) -> Result<Json<Shipment>, AppError> {
    if !VALID_STATUSES.contains(&update.status.as_str()) {
        return Err(AppError::InvalidStatus(update.status));
    }
    Ok(Json(db::update_status(&pool, id, &update.status).await?))
}
