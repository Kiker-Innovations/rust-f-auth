use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use lambda_runtime::Error;
use mongodb::Client;
use once_cell::sync::OnceCell;
use serde_json::{json, Value};
use tracing::{error, info};

use crate::config::env::AppConfig;
use crate::config::error::AppError;
use crate::database::connection::get_mongo_client;
use crate::providers::aws::secrets_manager::SecretsManager;
use crate::strategy::action_strategy::build_strategy_map;

static APP_STATE: OnceCell<AppState> = OnceCell::new();

struct AppState {
    jwt_secret: String,
    mongo_client: Client,
    secrets: HashMap<String, String>,
}

async fn initialize() -> Result<&'static AppState> {
    if let Some(state) = APP_STATE.get() {
        return Ok(state);
    }

    let config = AppConfig::load();
    let secrets = SecretsManager::get_secret(&config.aws.secrets_name).await?;

    let jwt_secret = secrets
        .get("JWT_SECRET")
        .ok_or_else(|| anyhow::anyhow!("JWT_SECRET not found in secrets"))?
        .clone();

    let mongodb_url = secrets
        .get("MONGODB_URL")
        .ok_or_else(|| anyhow::anyhow!("MONGODB_URL not found in secrets"))?
        .clone();

    let mongo_client = get_mongo_client(&mongodb_url).await?;

    let state = AppState {
        jwt_secret,
        mongo_client,
        secrets,
    };

    Ok(APP_STATE.get_or_init(|| state))
}

fn is_authorizer_event(event: &Value) -> bool {
    event.get("authorizationToken").is_some() && event.get("methodArn").is_some()
}

fn generate_policy(principal_id: &str, effect: &str, resource: &str, context: Option<Value>) -> Value {
    let mut policy = json!({
        "principalId": principal_id,
        "policyDocument": {
            "Version": "2012-10-17",
            "Statement": [{
                "Action": "execute-api:Invoke",
                "Effect": effect,
                "Resource": resource
            }]
        }
    });

    if let Some(ctx) = context {
        policy["context"] = ctx;
    }

    policy
}

fn wildcard_arn(method_arn: &str) -> String {
    let parts: Vec<&str> = method_arn.split(':').collect();
    if parts.len() < 6 {
        return method_arn.to_string();
    }
    let region = parts[3];
    let account = parts[4];
    let api_parts: Vec<&str> = parts[5].split('/').collect();
    if api_parts.len() < 2 {
        return method_arn.to_string();
    }
    let rest_api_id = api_parts[0];
    let stage = api_parts[1];
    format!("arn:aws:execute-api:{region}:{account}:{rest_api_id}/{stage}/*")
}

async fn handle_authorizer(event: &Value, jwt_secret: &str) -> Value {
    let method_arn = event
        .get("methodArn")
        .and_then(|v| v.as_str())
        .unwrap_or("*");

    let resource = wildcard_arn(method_arn);
    let deny = generate_policy("anonymous", "Deny", &resource, None);

    let token = match event.get("authorizationToken").and_then(|v| v.as_str()) {
        Some(t) => t,
        None => {
            info!("[Auth] Token não fornecido");
            return deny;
        }
    };

    let parts: Vec<&str> = token.splitn(2, ' ').collect();
    if parts.len() != 2 || parts[0] != "Bearer" {
        info!("[Auth] Formato de token inválido");
        return deny;
    }

    let token_value = parts[1];

    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    let decoding_key = jsonwebtoken::DecodingKey::from_secret(jwt_secret.as_bytes());

    match jsonwebtoken::decode::<Value>(token_value, &decoding_key, &validation) {
        Ok(token_data) => {
            let claims = &token_data.claims;

            let user_id = claims
                .get("userId")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let mut ctx = serde_json::Map::new();

            if let Some(v) = claims.get("userId").and_then(|v| v.as_str()) {
                ctx.insert("userId".to_string(), json!(v));
            }
            if let Some(v) = claims.get("userType").and_then(|v| v.as_str()) {
                ctx.insert("userType".to_string(), json!(v));
            }
            if let Some(v) = claims.get("buildingId").and_then(|v| v.as_str()) {
                ctx.insert("buildingId".to_string(), json!(v));
            }
            if let Some(v) = claims.get("roleId").and_then(|v| v.as_str()) {
                ctx.insert("roleId".to_string(), json!(v));
            }
            if let Some(v) = claims.get("email").and_then(|v| v.as_str()) {
                ctx.insert("email".to_string(), json!(v));
            }
            if let Some(v) = claims.get("name").and_then(|v| v.as_str()) {
                ctx.insert("name".to_string(), json!(v));
            }
            if let Some(v) = claims.get("apartmentId").and_then(|v| v.as_str()) {
                ctx.insert("apartmentId".to_string(), json!(v));
            }
            if let Some(v) = claims.get("buildingName").and_then(|v| v.as_str()) {
                ctx.insert("buildingName".to_string(), json!(v));
            }
            if let Some(v) = claims.get("planId").and_then(|v| v.as_str()) {
                ctx.insert("planId".to_string(), json!(v));
            }
            if let Some(v) = claims.get("actualSeasonId").and_then(|v| v.as_str()) {
                ctx.insert("actualSeasonId".to_string(), json!(v));
            }
            if let Some(permissions) = claims.get("permissions") {
                if !permissions.is_null() {
                    ctx.insert(
                        "permissions".to_string(),
                        json!(serde_json::to_string(permissions).unwrap_or_default()),
                    );
                }
            }

            info!("[Auth] Token validado para userId: {user_id}");
            generate_policy(&user_id, "Allow", &resource, Some(Value::Object(ctx)))
        }
        Err(e) => {
            info!("[Auth] Token inválido: {e}");
            deny
        }
    }
}

fn normalize_path(path: &str) -> String {
    let normalized = path
        .replacen("/v1/api/coliseu/v1", "", 1)
        .replacen("/api/coliseu/v1", "", 1);
    let normalized = if normalized.starts_with("/v1") {
        normalized[3..].to_string()
    } else {
        normalized
    };
    normalized.trim_end_matches('/').to_string()
}

static CORS_HEADERS: &[(&str, &str)] = &[
    ("Access-Control-Allow-Origin", "*"),
    (
        "Access-Control-Allow-Methods",
        "GET,POST,PUT,DELETE,PATCH,OPTIONS",
    ),
    (
        "Access-Control-Allow-Headers",
        "Content-Type,Authorization,X-Amz-Date,X-Api-Key,X-Amz-Security-Token",
    ),
];

fn cors_headers() -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in CORS_HEADERS {
        map.insert(k.to_string(), json!(v));
    }
    Value::Object(map)
}

async fn handle_api_proxy(event: &Value, state: &AppState) -> Value {
    let method = event
        .get("httpMethod")
        .and_then(|v| v.as_str())
        .unwrap_or("GET");

    if method == "OPTIONS" {
        return json!({
            "statusCode": 200,
            "headers": cors_headers(),
            "body": ""
        });
    }

    let resource = event
        .get("resource")
        .or_else(|| event.get("path"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let normalized = normalize_path(resource);
    let route_key = format!("{method} {normalized}");
    info!("[Lambda] Route: {route_key}");

    let strategies = build_strategy_map(
        Arc::new(state.mongo_client.clone()),
        state.secrets.clone(),
    );

    match strategies.get(route_key.as_str()) {
        Some(strategy) => {
            match strategy.execute(event).await {
                Ok(mut result) => {
                    if let Some(headers) = result.get_mut("headers") {
                        if let Some(map) = headers.as_object_mut() {
                            for (k, v) in CORS_HEADERS {
                                map.entry(k.to_string()).or_insert_with(|| json!(v));
                            }
                        }
                    } else {
                        result["headers"] = cors_headers();
                    }
                    result
                }
                Err(AppError::Http { status_code, message }) => {
                    json!({
                        "statusCode": status_code,
                        "headers": cors_headers(),
                        "body": serde_json::to_string(&json!({"success": false, "message": message})).unwrap_or_default()
                    })
                }
                Err(e) => {
                    error!("[Lambda] Erro: {e}");
                    json!({
                        "statusCode": 500,
                        "headers": cors_headers(),
                        "body": serde_json::to_string(&json!({"success": false, "message": "Erro interno do servidor"})).unwrap_or_default()
                    })
                }
            }
        }
        None => {
            json!({
                "statusCode": 404,
                "headers": cors_headers(),
                "body": serde_json::to_string(&json!({"statusCode": 404, "message": format!("Rota não encontrada: {route_key}")})).unwrap_or_default()
            })
        }
    }
}

pub async fn handler(event: Value) -> Result<Value, Error> {
    let state = match initialize().await {
        Ok(s) => s,
        Err(e) => {
            error!("[Lambda] Falha na inicialização: {e}");
            if is_authorizer_event(&event) {
                let method_arn = event
                    .get("methodArn")
                    .and_then(|v| v.as_str())
                    .unwrap_or("*");
                return Ok(generate_policy("anonymous", "Deny", method_arn, None));
            }
            return Ok(json!({
                "statusCode": 500,
                "headers": cors_headers(),
                "body": serde_json::to_string(&json!({"success": false, "message": "Erro interno do servidor"})).unwrap_or_default()
            }));
        }
    };

    if is_authorizer_event(&event) {
        return Ok(handle_authorizer(&event, &state.jwt_secret).await);
    }

    Ok(handle_api_proxy(&event, state).await)
}
