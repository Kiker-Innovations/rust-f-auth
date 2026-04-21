use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RolePlanModuleDocument {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "roleId")]
    pub role_id: String,
    #[serde(rename = "planId")]
    pub plan_id: String,
    #[serde(rename = "moduleId")]
    pub module_id: String,
    pub read: bool,
    pub create: bool,
    pub update: bool,
    pub delete: bool,
}
