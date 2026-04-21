use std::collections::HashMap;

use anyhow::Result;
use aws_config::BehaviorVersion;
use aws_sdk_secretsmanager::Client;
use once_cell::sync::OnceCell;

static SECRETS_CACHE: OnceCell<HashMap<String, String>> = OnceCell::new();

pub struct SecretsManager;

impl SecretsManager {
    pub async fn get_secret(secret_name: &str) -> Result<HashMap<String, String>> {
        if let Some(cached) = SECRETS_CACHE.get() {
            return Ok(cached.clone());
        }
        let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
        let client = Client::new(&config);
        let response = client
            .get_secret_value()
            .secret_id(secret_name)
            .send()
            .await?;
        let secret_string = response
            .secret_string()
            .ok_or_else(|| anyhow::anyhow!("Secret string vazio"))?;
        let secrets: HashMap<String, String> = serde_json::from_str(secret_string)?;
        Ok(SECRETS_CACHE.get_or_init(|| secrets).clone())
    }
}
