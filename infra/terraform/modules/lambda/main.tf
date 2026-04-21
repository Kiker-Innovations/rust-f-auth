################################################################################
# Lambda Function
################################################################################

resource "aws_lambda_function" "this" {
  function_name = var.function_name
  description   = var.description
  role          = aws_iam_role.lambda.arn
  architectures = [var.architecture]
  memory_size   = var.memory_size
  timeout       = var.timeout

  package_type = var.package_type
  image_uri    = var.package_type == "Image" ? var.image_uri : null

  filename         = var.package_type == "Zip" && var.filename != null ? var.filename : null
  source_code_hash = var.package_type == "Zip" && var.filename != null ? var.source_code_hash : null

  s3_bucket = var.package_type == "Zip" && var.s3_bucket != null ? var.s3_bucket : null
  s3_key    = var.package_type == "Zip" && var.s3_key != null ? var.s3_key : null

  handler = var.package_type == "Zip" ? var.handler : null
  runtime = var.package_type == "Zip" ? var.runtime : null

  environment {
    variables = var.environment_variables
  }

  depends_on = [
    aws_iam_role_policy_attachment.lambda_policy,
    aws_cloudwatch_log_group.this
  ]

  tags = merge(
    var.tags,
    {
      Name = var.function_name
    }
  )

  lifecycle {
    ignore_changes = [
      image_uri,
      filename,
      source_code_hash,
    ]
  }
}

################################################################################
# CloudWatch Log Group
################################################################################

resource "aws_cloudwatch_log_group" "this" {
  name              = "/aws/lambda/${var.function_name}"
  retention_in_days = var.log_retention_days

  tags = var.tags
}

################################################################################
# IAM Role for Lambda
################################################################################

resource "aws_iam_role" "lambda" {
  name               = "${var.function_name}-role"
  assume_role_policy = var.assume_role_policy

  tags = var.tags
}

################################################################################
# IAM Policy for Lambda
################################################################################

resource "aws_iam_policy" "lambda" {
  name        = "${var.function_name}-policy"
  description = "Policy for Lambda function ${var.function_name}"
  policy      = var.lambda_policy

  tags = var.tags
}

################################################################################
# IAM Policy Attachment
################################################################################

resource "aws_iam_role_policy_attachment" "lambda_policy" {
  role       = aws_iam_role.lambda.name
  policy_arn = aws_iam_policy.lambda.arn
}
