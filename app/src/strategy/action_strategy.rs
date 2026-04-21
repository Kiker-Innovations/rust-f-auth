use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use mongodb::Client;
use serde_json::Value;

use crate::config::error::AppError;
use crate::services::{
    login_admin::LoginAdminService, login_concierge::LoginConciergeService,
    login_resident::LoginResidentService, refresh_token::RefreshTokenService,
    validate_admin::ValidateAdminService, validate_concierge::ValidateConciergeService,
    validate_resident::ValidateResidentService,
};

#[async_trait]
pub trait ActionStrategy: Send + Sync {
    async fn execute(&self, event: &Value) -> Result<Value, AppError>;
}

pub fn build_strategy_map(
    client: Arc<Client>,
    secrets: HashMap<String, String>,
) -> HashMap<&'static str, Box<dyn ActionStrategy>> {
    let mut map: HashMap<&'static str, Box<dyn ActionStrategy>> = HashMap::new();

    map.insert(
        "POST /auth/login/resident",
        Box::new(LoginResidentService::new(client.clone(), &secrets)),
    );
    map.insert(
        "POST /auth/login/concierge",
        Box::new(LoginConciergeService::new(client.clone(), &secrets)),
    );
    map.insert(
        "POST /auth/login/admin",
        Box::new(LoginAdminService::new(client.clone(), &secrets)),
    );
    map.insert(
        "GET /auth/validate/resident",
        Box::new(ValidateResidentService::new(client.clone(), &secrets)),
    );
    map.insert(
        "GET /auth/validate/concierge",
        Box::new(ValidateConciergeService::new(client.clone(), &secrets)),
    );
    map.insert(
        "GET /auth/validate/admin",
        Box::new(ValidateAdminService::new(client.clone(), &secrets)),
    );
    map.insert(
        "POST /auth/refresh",
        Box::new(RefreshTokenService::new(client.clone(), &secrets)),
    );

    map
}
