################################################################################
# Terraform Configuration
################################################################################

terraform {
  required_version = ">= 1.6.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

################################################################################
# AWS Provider
################################################################################

provider "aws" {
  region = var.aws_region

  default_tags {
    tags = {
      Environment = var.environment
      Project     = var.project_name
      ManagedBy   = "Terraform"
    }
  }
}

################################################################################
# Local Variables
################################################################################

locals {
  function_name = var.lambda_function_name
  secret_name   = "coliseu/${var.environment}/app"

  lambda_policy = templatefile("${path.module}/../../iam/policy/policy.json.tpl", {
    aws_account_id = var.aws_account_id
    secret_name    = local.secret_name
  })

  assume_role_policy = file("${path.module}/../../iam/role/role.json")

  environment_variables = {
    APP_ENVIRONMENT                        = var.environment
    AWS_SECRETS_NAME                       = local.secret_name
    MONGODB_DATABASE                       = var.mongodb_database
    MONGODB_COLLECTION_RESIDENTS           = var.mongodb_collection_residents
    MONGODB_COLLECTION_CONCIERGES          = var.mongodb_collection_concierges
    MONGODB_COLLECTION_ADMINS              = var.mongodb_collection_admins
    MONGODB_COLLECTION_APARTMENTS          = var.mongodb_collection_apartments
    MONGODB_COLLECTION_BUILDINGS           = var.mongodb_collection_buildings
    MONGODB_COLLECTION_SEASONS             = var.mongodb_collection_seasons
    MONGODB_COLLECTION_BUILDING_PAGES      = var.mongodb_collection_building_pages
    MONGODB_COLLECTION_PAGES               = var.mongodb_collection_pages
    MONGODB_COLLECTION_MODULES             = var.mongodb_collection_modules
    MONGODB_COLLECTION_ROLE_PLAN_MODULES   = var.mongodb_collection_role_plan_modules
  }

  common_tags = {
    Environment = var.environment
    Project     = var.project_name
    ManagedBy   = "Terraform"
  }
}

################################################################################
# Placeholder - primeiro terraform apply (antes do primeiro build Rust)
################################################################################

data "archive_file" "placeholder" {
  type        = "zip"
  output_path = "${path.module}/placeholder.zip"

  source {
    content  = "#!/bin/sh\nexit 0\n"
    filename = "bootstrap"
  }
}

################################################################################
# Lambda Module
################################################################################

module "lambda" {
  source = "../../modules/lambda"

  function_name = local.function_name
  description   = var.lambda_description
  architecture  = var.lambda_architecture
  memory_size   = var.lambda_memory_size
  timeout       = var.lambda_timeout

  package_type     = "Zip"
  handler          = "bootstrap"
  runtime          = "provided.al2023"
  filename         = data.archive_file.placeholder.output_path
  source_code_hash = data.archive_file.placeholder.output_base64sha256

  assume_role_policy = local.assume_role_policy
  lambda_policy      = local.lambda_policy

  environment_variables = local.environment_variables

  log_retention_days = var.lambda_log_retention_days

  tags = local.common_tags
}
