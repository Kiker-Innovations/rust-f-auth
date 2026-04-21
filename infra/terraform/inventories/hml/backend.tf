terraform {
  backend "s3" {
    bucket         = "coliseu-condo-hml-statefiles"
    key            = "hml/us-east-1/lambda/rust-f-auth/terraform.tfstate"
    region         = "us-east-1"
    dynamodb_table = "terraform-locks"
    encrypt        = true
  }
}
