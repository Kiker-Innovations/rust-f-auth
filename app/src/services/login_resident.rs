use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use mongodb::Client;
use serde_json::{json, Value};

use crate::config::env::AppConfig;
use crate::config::error::{http_exception, AppError};
use crate::database::repositories::{
    apartment::ApartmentRepository, building::BuildingRepository,
    building_page::BuildingPageRepository, module::ModuleRepository, page::PageRepository,
    resident::ResidentRepository, role_plan_module::RolePlanModuleRepository,
    season::SeasonRepository,
};
use crate::dto::login_resident;
use crate::enums::{resident_status, user_type};
use crate::models::jwt_claims::{AccessiblePage, JwtClaims};
use crate::models::refresh_token_claims::RefreshTokenClaims;
use crate::strategy::action_strategy::ActionStrategy;

pub struct LoginResidentService {
    resident_repo: ResidentRepository,
    building_repo: BuildingRepository,
    apartment_repo: ApartmentRepository,
    season_repo: SeasonRepository,
    building_page_repo: BuildingPageRepository,
    page_repo: PageRepository,
    module_repo: ModuleRepository,
    role_plan_module_repo: RolePlanModuleRepository,
    jwt_secret: String,
}

impl LoginResidentService {
    pub fn new(client: Arc<Client>, secrets: &HashMap<String, String>) -> Self {
        let config = AppConfig::load();
        let db = Arc::new(client.database(&config.mongodb.database));
        Self {
            resident_repo: ResidentRepository::new(
                db.clone(),
                &config.mongodb.collections.residents,
            ),
            building_repo: BuildingRepository::new(
                db.clone(),
                &config.mongodb.collections.buildings,
            ),
            apartment_repo: ApartmentRepository::new(
                db.clone(),
                &config.mongodb.collections.apartments,
            ),
            season_repo: SeasonRepository::new(db.clone(), &config.mongodb.collections.seasons),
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
impl ActionStrategy for LoginResidentService {
    async fn execute(&self, event: &Value) -> Result<Value, AppError> {
        let body = event.get("body").and_then(|b| b.as_str()).unwrap_or("{}");
        let dto = login_resident::parse(body)?;

        let building = self
            .building_repo
            .find_by_id(&dto.building_id)
            .await?
            .ok_or_else(|| http_exception("Edifício não encontrado", 404))?;

        let resident = self
            .resident_repo
            .find_by_email(&dto.email)
            .await?
            .ok_or_else(|| http_exception("Credenciais inválidas", 401))?;

        if resident.building_id != dto.building_id {
            return Err(http_exception("Credenciais inválidas", 401));
        }

        match resident.status.as_str() {
            resident_status::A_CONFIRMACAO_EMAIL => {
                return Err(http_exception(
                    "Cadastro não confirmado. Verifique seu email.",
                    403,
                ));
            }
            resident_status::A_VALIDACAO => {
                return Err(http_exception(
                    "Cadastro aguardando aprovação do administrador.",
                    403,
                ));
            }
            resident_status::REJEITADO => {
                return Err(http_exception(
                    "Cadastro rejeitado. Verifique os motivos e atualize seus dados.",
                    403,
                ));
            }
            _ => {}
        }

        let valid = bcrypt::verify(&dto.password, &resident.password_hash)
            .map_err(|e| AppError::Other(anyhow::anyhow!(e)))?;
        if !valid {
            return Err(http_exception("Credenciais inválidas", 401));
        }

        let apartment = if let Some(apt_id) = &resident.apartment_id {
            self.apartment_repo.find_by_id(apt_id).await?
        } else {
            None
        };

        let seasons = self
            .season_repo
            .find_many_by_building_id(&resident.building_id)
            .await?;
        let actual_season_id = seasons.first().map(|s| s.id.clone());

        let accessible_pages = self
            .get_accessible_pages(&resident.building_id, &resident.role_id)
            .await?;

        let permissions = if let Some(plan_id) = &building.plan_id {
            Some(self.get_permissions(&resident.role_id, plan_id).await?)
        } else {
            None
        };

        let now = Utc::now().timestamp() as u64;
        let claims = JwtClaims {
            user_id: resident.id.clone(),
            user_type: user_type::RESIDENT.to_string(),
            building_id: resident.building_id.clone(),
            role_id: resident.role_id.clone(),
            plan_id: building.plan_id.clone(),
            actual_season_id: actual_season_id.clone(),
            email: resident.email.clone(),
            name: Some(resident.name.clone()),
            phone: resident.phone.clone(),
            photo_url: resident.photo_url.clone(),
            apartment_id: resident.apartment_id.clone(),
            apartment_number: apartment.as_ref().map(|a| a.number.clone()),
            block_name: apartment.as_ref().and_then(|a| a.block.clone()),
            building_name: Some(building.name.clone()),
            shift: None,
            accessible_pages: Some(accessible_pages),
            permissions,
            iat: now,
            exp: now + 7 * 24 * 3600,
        };

        let token = jsonwebtoken::encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Other(anyhow::anyhow!(e)))?;

        let refresh_claims = RefreshTokenClaims {
            user_id: resident.id.clone(),
            user_type: user_type::RESIDENT.to_string(),
            building_id: resident.building_id.clone(),
            token_type: "refresh".to_string(),
            actual_season_id,
            iat: now,
            exp: now + 30 * 24 * 3600,
        };

        let refresh_token = jsonwebtoken::encode(
            &Header::new(Algorithm::HS256),
            &refresh_claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Other(anyhow::anyhow!(e)))?;

        Ok(json!({
            "statusCode": 200,
            "body": serde_json::to_string(&json!({
                "success": true,
                "message": "Login realizado com sucesso",
                "data": { "token": token, "refreshToken": refresh_token }
            }))?
        }))
    }
}
