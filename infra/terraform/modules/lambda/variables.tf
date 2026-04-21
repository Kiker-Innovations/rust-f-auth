################################################################################
# Required Variables
################################################################################

variable "function_name" {
  description = "Nome da funcao Lambda"
  type        = string
}

variable "assume_role_policy" {
  description = "Politica de assume role para a Lambda (JSON)"
  type        = string
}

variable "lambda_policy" {
  description = "Politica IAM para a Lambda (JSON)"
  type        = string
}

################################################################################
# Package Type Variables
################################################################################

variable "package_type" {
  description = "Tipo de pacote da Lambda (Zip ou Image)"
  type        = string
  default     = "Zip"

  validation {
    condition     = contains(["Zip", "Image"], var.package_type)
    error_message = "package_type deve ser 'Zip' ou 'Image'"
  }
}

variable "image_uri" {
  description = "URI da imagem ECR (obrigatorio se package_type = Image)"
  type        = string
  default     = null
}

################################################################################
# ZIP Package Variables
################################################################################

variable "filename" {
  description = "Caminho local do arquivo ZIP para upload direto"
  type        = string
  default     = null
}

variable "source_code_hash" {
  description = "Hash base64 SHA256 do arquivo ZIP (para detectar mudancas)"
  type        = string
  default     = null
}

variable "handler" {
  description = "Handler da funcao Lambda (obrigatorio se package_type = Zip)"
  type        = string
  default     = null
}

variable "runtime" {
  description = "Runtime da funcao Lambda (obrigatorio se package_type = Zip)"
  type        = string
  default     = null
}

variable "s3_bucket" {
  description = "Nome do bucket S3 onde o codigo esta armazenado"
  type        = string
  default     = null
}

variable "s3_key" {
  description = "Chave (path) do arquivo zip no S3"
  type        = string
  default     = null
}

################################################################################
# Optional Variables
################################################################################

variable "description" {
  description = "Descricao da funcao Lambda"
  type        = string
  default     = ""
}

variable "architecture" {
  description = "Arquitetura da funcao Lambda (x86_64 ou arm64)"
  type        = string
  default     = "arm64"
}

variable "memory_size" {
  description = "Quantidade de memoria em MB"
  type        = number
  default     = 256
}

variable "timeout" {
  description = "Timeout em segundos"
  type        = number
  default     = 30
}

variable "environment_variables" {
  description = "Variaveis de ambiente da Lambda"
  type        = map(string)
  default     = {}
}

variable "log_retention_days" {
  description = "Dias de retencao dos logs no CloudWatch"
  type        = number
  default     = 14
}

variable "tags" {
  description = "Tags a serem aplicadas aos recursos"
  type        = map(string)
  default     = {}
}
