use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SeasonDocument {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
}
