use bb8::Pool;
use bb8_tiberius::ConnectionManager;
use std::time::Duration;
use tiberius::{AuthMethod, Config};

use crate::error::AppError;

pub type DbPool = Pool<ConnectionManager>;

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
