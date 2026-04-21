use serde::Deserialize;

use crate::config::error::{http_exception, AppError};

#[derive(Debug, Deserialize)]
pub struct LoginConciergeDto {
    pub email: String,
    pub password: String,
    #[serde(rename = "buildingId")]
    pub building_id: String,
}

pub fn parse(body: &str) -> Result<LoginConciergeDto, AppError> {
    let dto: LoginConciergeDto =
        serde_json::from_str(body).map_err(|_| http_exception("Dados inválidos", 400))?;
    if dto.email.is_empty() || dto.password.is_empty() || dto.building_id.is_empty() {
        return Err(http_exception(
            "email, password e buildingId são obrigatórios",
            400,
        ));
    }
    Ok(dto)
}
