use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessiblePage {
    pub title: String,
    pub url: String,
    pub icon: String,
    pub order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "userType")]
    pub user_type: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
    #[serde(rename = "roleId")]
    pub role_id: String,
    #[serde(rename = "planId", skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    #[serde(rename = "actualSeasonId", skip_serializing_if = "Option::is_none")]
    pub actual_season_id: Option<String>,
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(rename = "photoUrl", skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    #[serde(rename = "apartmentId", skip_serializing_if = "Option::is_none")]
    pub apartment_id: Option<String>,
    #[serde(rename = "apartmentNumber", skip_serializing_if = "Option::is_none")]
    pub apartment_number: Option<String>,
    #[serde(rename = "blockName", skip_serializing_if = "Option::is_none")]
    pub block_name: Option<String>,
    #[serde(rename = "buildingName", skip_serializing_if = "Option::is_none")]
    pub building_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<String>,
    #[serde(rename = "accessiblePages", skip_serializing_if = "Option::is_none")]
    pub accessible_pages: Option<Vec<AccessiblePage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<serde_json::Value>,
    pub iat: u64,
    pub exp: u64,
}
