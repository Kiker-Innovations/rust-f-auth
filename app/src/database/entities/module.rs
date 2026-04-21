use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModuleDocument {
    #[serde(rename = "_id")]
    pub id: String,
    pub tag: String,
}
