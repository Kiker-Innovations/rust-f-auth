use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PageDocument {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    pub url: String,
    pub icon: String,
    pub order: i32,
    #[serde(rename = "isActive")]
    pub is_active: bool,
    #[serde(rename = "roleId")]
    pub role_id: String,
}
