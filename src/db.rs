use bb8::Pool;
use bb8_tiberius::ConnectionManager;
use std::time::Duration;
use tiberius::{AuthMethod, Config, Row};

use crate::error::AppError;
use crate::models::{NewShipment, Shipment};

pub type DbPool = Pool<ConnectionManager>;

const SELECT_COLS: &str = "SELECT id, reference, origin, destination, status, \
     CONVERT(NVARCHAR(19), created_at, 120) AS created_at \
     FROM freight.dbo.shipments";

pub async fn build_pool() -> anyhow::Result<DbPool> {
    let mut config = Config::new();
    config.host("localhost");
    config.port(14333);
    config.authentication(AuthMethod::sql_server("sa", "DemoPass123!"));
    config.database("master");
    config.trust_cert();

    let manager = ConnectionManager::new(config);
    let pool = Pool::builder()
        .max_size(8)
        .connection_timeout(Duration::from_secs(5))
        .build(manager)
        .await?;
    Ok(pool)
}

pub async fn ensure_schema(pool: &DbPool) -> Result<(), AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    conn.simple_query("IF DB_ID('freight') IS NULL CREATE DATABASE freight")
        .await?
        .into_results()
        .await?;
    conn.simple_query(
        "IF OBJECT_ID('freight.dbo.shipments') IS NULL \
         CREATE TABLE freight.dbo.shipments ( \
             id INT IDENTITY(1,1) PRIMARY KEY, \
             reference NVARCHAR(50) NOT NULL, \
             origin NVARCHAR(100) NOT NULL, \
             destination NVARCHAR(100) NOT NULL, \
             status NVARCHAR(20) NOT NULL DEFAULT 'created', \
             created_at DATETIME2 NOT NULL DEFAULT SYSUTCDATETIME() \
         )",
    )
    .await?
    .into_results()
    .await?;
    Ok(())
}

pub async fn health(pool: &DbPool) -> Result<(), AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    conn.simple_query("SELECT 1").await?.into_results().await?;
    Ok(())
}

pub async fn list_shipments(pool: &DbPool) -> Result<Vec<Shipment>, AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    let rows = conn
        .simple_query(format!("{SELECT_COLS} ORDER BY id DESC"))
        .await?
        .into_first_result()
        .await?;
    Ok(rows.iter().map(row_to_shipment).collect())
}

pub async fn get_shipment(pool: &DbPool, id: i32) -> Result<Shipment, AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    let rows = conn
        .query(format!("{SELECT_COLS} WHERE id = @P1"), &[&id])
        .await?
        .into_first_result()
        .await?;
    rows.first().map(row_to_shipment).ok_or(AppError::NotFound)
}

pub async fn create_shipment(pool: &DbPool, new: &NewShipment) -> Result<Shipment, AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    let rows = conn
        .query(
            "INSERT INTO freight.dbo.shipments (reference, origin, destination) \
             OUTPUT INSERTED.id, INSERTED.reference, INSERTED.origin, INSERTED.destination, \
                    INSERTED.status, CONVERT(NVARCHAR(19), INSERTED.created_at, 120) AS created_at \
             VALUES (@P1, @P2, @P3)",
            &[&new.reference.as_str(), &new.origin.as_str(), &new.destination.as_str()],
        )
        .await?
        .into_first_result()
        .await?;
    rows.first().map(row_to_shipment).ok_or(AppError::NotFound)
}

pub async fn update_status(pool: &DbPool, id: i32, status: &str) -> Result<Shipment, AppError> {
    let mut conn = pool.get().await.map_err(AppError::DbUnavailable)?;
    let rows = conn
        .query(
            "UPDATE freight.dbo.shipments SET status = @P2 \
             OUTPUT INSERTED.id, INSERTED.reference, INSERTED.origin, INSERTED.destination, \
                    INSERTED.status, CONVERT(NVARCHAR(19), INSERTED.created_at, 120) AS created_at \
             WHERE id = @P1",
            &[&id, &status],
        )
        .await?
        .into_first_result()
        .await?;
    rows.first().map(row_to_shipment).ok_or(AppError::NotFound)
}

fn row_to_shipment(row: &Row) -> Shipment {
    Shipment {
        id: row.get("id").unwrap_or_default(),
        reference: row.get::<&str, _>("reference").unwrap_or_default().to_string(),
        origin: row.get::<&str, _>("origin").unwrap_or_default().to_string(),
        destination: row.get::<&str, _>("destination").unwrap_or_default().to_string(),
        status: row.get::<&str, _>("status").unwrap_or_default().to_string(),
        created_at: row.get::<&str, _>("created_at").unwrap_or_default().to_string(),
    }
}
