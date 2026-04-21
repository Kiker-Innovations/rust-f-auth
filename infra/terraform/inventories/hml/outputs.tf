output "function_name" {
  description = "Nome da funcao Lambda"
  value       = module.lambda.function_name
}

output "function_arn" {
  description = "ARN da funcao Lambda"
  value       = module.lambda.function_arn
}

output "role_arn" {
  description = "ARN da IAM Role da Lambda"
  value       = module.lambda.role_arn
}
