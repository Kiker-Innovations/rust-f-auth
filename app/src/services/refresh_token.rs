use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use mongodb::Client;
use serde_json::{json, Value};

use crate::config::env::AppConfig;
use crate::config::error::{http_exception, AppError};
use crate::database::repositories::{
    admin::AdminRepository, apartment::ApartmentRepository, building::BuildingRepository,
    building_page::BuildingPageRepository, concierge::ConciergeRepository,
    module::ModuleRepository, page::PageRepository, resident::ResidentRepository,
    role_plan_module::RolePlanModuleRepository, season::SeasonRepository,
};
use crate::dto::refresh_token;
use crate::enums::{admin_status, concierge_status, resident_status, user_type};
use crate::models::jwt_claims::{AccessiblePage, JwtClaims};
use crate::models::refresh_token_claims::RefreshTokenClaims;
use crate::strategy::action_strategy::ActionStrategy;

pub struct RefreshTokenService {
    resident_repo: ResidentRepository,
    concierge_repo: ConciergeRepository,
    admin_repo: AdminRepository,
    building_repo: BuildingRepository,
    apartment_repo: ApartmentRepository,
    season_repo: SeasonRepository,
    building_page_repo: BuildingPageRepository,
    page_repo: PageRepository,
    module_repo: ModuleRepository,
    role_plan_module_repo: RolePlanModuleRepository,
    jwt_secret: String,
}

impl RefreshTokenService {
    pub fn new(client: Arc<Client>, secrets: &HashMap<String, String>) -> Self {
        let config = AppConfig::load();
        let db = Arc::new(client.database(&config.mongodb.database));
        Self {
            resident_repo: ResidentRepository::new(
                db.clone(),
                &config.mongodb.collections.residents,
            ),
            concierge_repo: ConciergeRepository::new(
                db.clone(),
                &config.mongodb.collections.concierges,
            ),
            admin_repo: AdminRepository::new(db.clone(), &config.mongodb.collections.admins),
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
impl ActionStrategy for RefreshTokenService {
    async fn execute(&self, event: &Value) -> Result<Value, AppError> {
        let body = event.get("body").and_then(|b| b.as_str()).unwrap_or("{}");
        let dto = refresh_token::parse(body)?;

        let decoding_key = DecodingKey::from_secret(self.jwt_secret.as_bytes());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;

        let refresh_claims: RefreshTokenClaims =
            jsonwebtoken::decode(&dto.refresh_token, &decoding_key, &validation)
                .map_err(|_| http_exception("Refresh token inválido ou expirado", 401))?
                .claims;

        if refresh_claims.token_type != "refresh" {
            return Err(http_exception("Token inválido", 401));
        }

        let encoding_key = EncodingKey::from_secret(self.jwt_secret.as_bytes());
        let now = Utc::now().timestamp() as u64;

        let new_claims = match refresh_claims.user_type.as_str() {
            t if t == user_type::RESIDENT => {
                let resident = self
                    .resident_repo
                    .find_by_id(&refresh_claims.user_id)
                    .await?
                    .filter(|r| r.status == resident_status::ATIVO)
                    .ok_or_else(|| http_exception("Usuário não encontrado ou inativo", 401))?;

                let building = self
                    .building_repo
                    .find_by_id(&resident.building_id)
                    .await?
                    .ok_or_else(|| http_exception("Edifício não encontrado", 404))?;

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

                JwtClaims {
                    user_id: resident.id.clone(),
                    user_type: user_type::RESIDENT.to_string(),
                    building_id: resident.building_id.clone(),
                    role_id: resident.role_id.clone(),
                    plan_id: building.plan_id.clone(),
                    actual_season_id,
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
                }
            }
            t if t == user_type::CONCIERGE => {
                let concierge = self
                    .concierge_repo
                    .find_by_id(&refresh_claims.user_id)
                    .await?
                    .filter(|c| c.status == concierge_status::ATIVO)
                    .ok_or_else(|| http_exception("Usuário não encontrado ou inativo", 401))?;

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

                JwtClaims {
                    user_id: concierge.id.clone(),
                    user_type: user_type::CONCIERGE.to_string(),
                    building_id: concierge.building_id.clone(),
                    role_id: concierge.role_id.clone(),
                    plan_id: building.plan_id.clone(),
                    actual_season_id: None,
                    email: concierge.email.clone(),
                    name: Some(concierge.name.clone()),
                    phone: concierge.phone.clone(),
                    photo_url: None,
                    apartment_id: None,
                    apartment_number: None,
                    block_name: None,
                    building_name: Some(building.name.clone()),
                    shift: concierge.shift.clone(),
                    accessible_pages: Some(accessible_pages),
                    permissions,
                    iat: now,
                    exp: now + 7 * 24 * 3600,
                }
            }
            t if t == user_type::ADMIN => {
                let admin = self
                    .admin_repo
                    .find_by_id(&refresh_claims.user_id)
                    .await?
                    .filter(|a| a.status == admin_status::ATIVO)
                    .ok_or_else(|| http_exception("Usuário não encontrado ou inativo", 401))?;

                let building = self
                    .building_repo
                    .find_by_id(&admin.building_id)
                    .await?
                    .ok_or_else(|| http_exception("Edifício não encontrado", 404))?;

                let seasons = self
                    .season_repo
                    .find_many_by_building_id(&admin.building_id)
                    .await?;
                let actual_season_id = seasons.first().map(|s| s.id.clone());

                let accessible_pages = self
                    .get_accessible_pages(&admin.building_id, &admin.role_id)
                    .await?;

                let permissions = if let Some(plan_id) = &building.plan_id {
                    Some(self.get_permissions(&admin.role_id, plan_id).await?)
                } else {
                    None
                };

                JwtClaims {
                    user_id: admin.id.clone(),
                    user_type: user_type::ADMIN.to_string(),
                    building_id: admin.building_id.clone(),
                    role_id: admin.role_id.clone(),
                    plan_id: building.plan_id.clone(),
                    actual_season_id,
                    email: admin.email.clone(),
                    name: Some(admin.name.clone()),
                    phone: None,
                    photo_url: None,
                    apartment_id: None,
                    apartment_number: None,
                    block_name: None,
                    building_name: Some(building.name.clone()),
                    shift: None,
                    accessible_pages: Some(accessible_pages),
                    permissions,
                    iat: now,
                    exp: now + 7 * 24 * 3600,
                }
            }
            _ => return Err(http_exception("Tipo de usuário inválido", 401)),
        };

        let new_token =
            jsonwebtoken::encode(&Header::new(Algorithm::HS256), &new_claims, &encoding_key)
                .map_err(|e| AppError::Other(anyhow::anyhow!(e)))?;

        let new_refresh_claims = RefreshTokenClaims {
            user_id: refresh_claims.user_id.clone(),
            user_type: refresh_claims.user_type.clone(),
            building_id: refresh_claims.building_id.clone(),
            token_type: "refresh".to_string(),
            actual_season_id: refresh_claims.actual_season_id.clone(),
            iat: now,
            exp: now + 30 * 24 * 3600,
        };

        let new_refresh_token = jsonwebtoken::encode(
            &Header::new(Algorithm::HS256),
            &new_refresh_claims,
            &encoding_key,
        )
        .map_err(|e| AppError::Other(anyhow::anyhow!(e)))?;

        Ok(json!({
            "statusCode": 200,
            "body": serde_json::to_string(&json!({
                "success": true,
                "message": "Token renovado com sucesso",
                "data": { "token": new_token, "refreshToken": new_refresh_token }
            }))?
        }))
    }
}
