use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use mongodb::Client;
use serde_json::{json, Value};

use crate::config::env::AppConfig;
use crate::config::error::{http_exception, AppError};
use crate::database::repositories::{
    building::BuildingRepository, building_page::BuildingPageRepository,
    concierge::ConciergeRepository, module::ModuleRepository, page::PageRepository,
    role_plan_module::RolePlanModuleRepository,
};
use crate::enums::{concierge_status, user_type};
use crate::models::jwt_claims::AccessiblePage;
use crate::strategy::action_strategy::ActionStrategy;

pub struct ValidateConciergeService {
    concierge_repo: ConciergeRepository,
    building_repo: BuildingRepository,
    building_page_repo: BuildingPageRepository,
    page_repo: PageRepository,
    module_repo: ModuleRepository,
    role_plan_module_repo: RolePlanModuleRepository,
    jwt_secret: String,
}

impl ValidateConciergeService {
    pub fn new(client: Arc<Client>, secrets: &HashMap<String, String>) -> Self {
        let config = AppConfig::load();
        let db = Arc::new(client.database(&config.mongodb.database));
        Self {
            concierge_repo: ConciergeRepository::new(
                db.clone(),
                &config.mongodb.collections.concierges,
            ),
            building_repo: BuildingRepository::new(
                db.clone(),
                &config.mongodb.collections.buildings,
            ),
            building_page_repo: BuildingPageRepository::new(
                db.clone(),
                &config.mongodb.collections.building_pages,
            ),
            page_repo: PageRepository::new(db.clone(), &config.mongodb.collections.pages),
            module_repo: ModuleRepository::new(db.clone(), &config.mongodb.collections.modules),
            role_plan_module_repo: RolePlanModuleRepository::new(
                db.clone(),
                &config.mongodb.collections.role_plan_modules,
            ),
            jwt_secret: secrets.get("JWT_SECRET").cloned().unwrap_or_default(),
        }
    }

    async fn get_accessible_pages(
        &self,
        building_id: &str,
        role_id: &str,
    ) -> Result<Vec<AccessiblePage>, AppError> {
        let building_pages = self
            .building_page_repo
            .find_many_by_building_id(building_id)
            .await?;
        let page_ids: Vec<String> = building_pages.into_iter().map(|bp| bp.page_id).collect();
        if page_ids.is_empty() {
            return Ok(vec![]);
        }
        let pages = self.page_repo.find_many_by_ids(&page_ids).await?;
        let mut result: Vec<AccessiblePage> = pages
            .into_iter()
            .filter(|p| p.is_active && p.role_id == role_id)
            .map(|p| AccessiblePage {
                title: p.title,
                url: p.url,
                icon: p.icon,
                order: p.order,
            })
            .collect();
        result.sort_by_key(|p| p.order);
        Ok(result)
    }

    async fn get_permissions(
        &self,
        role_id: &str,
        plan_id: &str,
    ) -> Result<Value, AppError> {
        let rpms = self
            .role_plan_module_repo
            .find_many_by_role_id_and_plan_id(role_id, plan_id)
            .await?;
        let module_ids: Vec<String> = rpms.iter().map(|r| r.module_id.clone()).collect();
        if module_ids.is_empty() {
            return Ok(json!({}));
        }
        let modules = self.module_repo.find_many_by_ids(&module_ids).await?;
        let tag_map: HashMap<String, String> =
            modules.into_iter().map(|m| (m.id, m.tag)).collect();
        let mut perms = serde_json::Map::new();
        for rpm in &rpms {
            if let Some(tag) = tag_map.get(&rpm.module_id) {
                perms.insert(
                    tag.clone(),
                    json!({
                        "read": rpm.read,
                        "create": rpm.create,
                        "update": rpm.update,
                        "delete": rpm.delete,
                    }),
                );
            }
        }
        Ok(Value::Object(perms))
    }
}

#[async_trait]
impl ActionStrategy for ValidateConciergeService {
    async fn execute(&self, event: &Value) -> Result<Value, AppError> {
        let auth_header = event
            .get("headers")
            .and_then(|h| h.get("Authorization").or_else(|| h.get("authorization")))
            .and_then(|v| v.as_str())
            .ok_or_else(|| http_exception("Token não fornecido", 401))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| http_exception("Formato de token inválido", 401))?;

        let decoding_key = DecodingKey::from_secret(self.jwt_secret.as_bytes());
        let claims: Value =
            jsonwebtoken::decode(token, &decoding_key, &Validation::new(Algorithm::HS256))
                .map_err(|_| http_exception("Token inválido ou expirado", 401))?
                .claims;

        let user_type = claims
            .get("userType")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if user_type != user_type::CONCIERGE {
            return Err(http_exception("Token inválido", 401));
        }

        let user_id = claims
            .get("userId")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let concierge = self
            .concierge_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| http_exception("Porteiro não encontrado", 404))?;

        if concierge.status != concierge_status::ATIVO {
            return Err(http_exception(
                "Porteiro inativo ou sem permissão de acesso",
                403,
            ));
        }

        let building = self
            .building_repo
            .find_by_id(&concierge.building_id)
            .await?
            .ok_or_else(|| http_exception("Edifício não encontrado", 404))?;

        let accessible_pages = self
            .get_accessible_pages(&concierge.building_id, &concierge.role_id)
            .await?;

        let permissions = if let Some(plan_id) = &building.plan_id {
            Some(self.get_permissions(&concierge.role_id, plan_id).await?)
        } else {
            None
        };

        Ok(json!({
            "statusCode": 200,
            "body": serde_json::to_string(&json!({
                "success": true,
                "message": "Porteiro validado com sucesso",
                "data": {
                    "userId": concierge.id,
                    "name": concierge.name,
                    "email": concierge.email,
                    "phone": concierge.phone,
                    "shift": concierge.shift,
                    "buildingId": concierge.building_id,
                    "buildingName": building.name,
                    "roleId": concierge.role_id,
                    "planId": building.plan_id,
                    "accessiblePages": accessible_pages,
                    "permissions": permissions
                }
            }))?
        }))
    }
}
