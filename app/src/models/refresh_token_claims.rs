use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenClaims {
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "userType")]
    pub user_type: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
    #[serde(rename = "tokenType")]
    pub token_type: String,
    #[serde(rename = "actualSeasonId", skip_serializing_if = "Option::is_none")]
    pub actual_season_id: Option<String>,
    pub iat: u64,
    pub exp: u64,
}
