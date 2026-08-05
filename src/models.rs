use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct Shipment {
    pub id: i32,
    pub reference: String,
    pub origin: String,
    pub destination: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct NewShipment {
    pub reference: String,
    pub origin: String,
    pub destination: String,
}

#[derive(Debug, Deserialize)]
pub struct StatusUpdate {
    pub status: String,
}

pub const VALID_STATUSES: &[&str] = &["created", "in_transit", "delivered", "delayed"];
