use serde::Deserialize;

use crate::config::error::{http_exception, AppError};

#[derive(Debug, Deserialize)]
pub struct RefreshTokenDto {
    #[serde(rename = "refreshToken")]
    pub refresh_token: String,
}

pub fn parse(body: &str) -> Result<RefreshTokenDto, AppError> {
    let dto: RefreshTokenDto =
        serde_json::from_str(body).map_err(|_| http_exception("Dados inválidos", 400))?;
    if dto.refresh_token.is_empty() {
        return Err(http_exception("refreshToken é obrigatório", 400));
    }
    Ok(dto)
}
