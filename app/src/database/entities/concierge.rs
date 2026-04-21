use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConciergeDocument {
    #[serde(rename = "_id")]
    pub id: String,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(rename = "passwordHash")]
    pub password_hash: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
    #[serde(rename = "roleId")]
    pub role_id: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<String>,
}
