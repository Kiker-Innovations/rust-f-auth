################################################################################
# General Variables
################################################################################

variable "aws_region" {
  description = "Regiao AWS"
  type        = string
  default     = "us-east-1"
}

variable "aws_account_id" {
  description = "ID da conta AWS"
  type        = string
  default     = "913173953684"
}

variable "environment" {
  description = "Ambiente de deploy (prd, hml)"
  type        = string
  default     = "hml"
}

variable "project_name" {
  description = "Nome do projeto"
  type        = string
  default     = "rust-f-auth"
}

################################################################################
# Lambda Variables
################################################################################

variable "lambda_function_name" {
  description = "Nome da funcao Lambda"
  type        = string
  default     = "rust-f-auth"
}

variable "lambda_description" {
  description = "Descricao da funcao Lambda"
  type        = string
  default     = "rust-f-auth - Lambda Authorizer JWT do Coliseu (Rust) - Homologation"
}

variable "lambda_architecture" {
  description = "Arquitetura da funcao Lambda"
  type        = string
  default     = "arm64"
}

variable "lambda_memory_size" {
  description = "Memoria da funcao Lambda em MB"
  type        = number
  default     = 256
}

variable "lambda_timeout" {
  description = "Timeout da funcao Lambda em segundos"
  type        = number
  default     = 29
}

variable "lambda_log_retention_days" {
  description = "Dias de retencao dos logs no CloudWatch"
  type        = number
  default     = 14
}

################################################################################
# MongoDB Variables
################################################################################

variable "mongodb_database" {
  description = "Nome do banco de dados MongoDB"
  type        = string
  default     = "coliseu-hml"
}

variable "mongodb_collection_residents" {
  description = "Nome da collection de moradores"
  type        = string
  default     = "residents"
}

variable "mongodb_collection_concierges" {
  description = "Nome da collection de porteiros"
  type        = string
  default     = "concierges"
}

variable "mongodb_collection_admins" {
  description = "Nome da collection de admins"
  type        = string
  default     = "admins"
}

variable "mongodb_collection_apartments" {
  description = "Nome da collection de apartamentos"
  type        = string
  default     = "apartments"
}

variable "mongodb_collection_buildings" {
  description = "Nome da collection de edificios"
  type        = string
  default     = "buildings"
}

variable "mongodb_collection_seasons" {
  description = "Nome da collection de temporadas"
  type        = string
  default     = "seasons"
}

variable "mongodb_collection_building_pages" {
  description = "Nome da collection de paginas por edificio"
  type        = string
  default     = "building_pages"
}

variable "mongodb_collection_pages" {
  description = "Nome da collection de paginas"
  type        = string
  default     = "pages"
}

variable "mongodb_collection_modules" {
  description = "Nome da collection de modulos"
  type        = string
  default     = "modules"
}

variable "mongodb_collection_role_plan_modules" {
  description = "Nome da collection de permissoes por role/plano/modulo"
  type        = string
  default     = "role_plan_modules"
}
