use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BuildingPageDocument {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
    #[serde(rename = "pageId")]
    pub page_id: String,
}
