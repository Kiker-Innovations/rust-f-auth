use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResidentDocument {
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
    #[serde(rename = "apartmentId", skip_serializing_if = "Option::is_none")]
    pub apartment_id: Option<String>,
    #[serde(rename = "roleId")]
    pub role_id: String,
    pub status: String,
    #[serde(rename = "photoUrl", skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
}
