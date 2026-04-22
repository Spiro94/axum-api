variable "db_password" {
  description = "RDS postgres password"
  type        = string
  sensitive   = true
}

variable "region" {
  description = "AWS region"
  default     = "us-east-1"
}

variable "key_pair_name" {
  description = "EC2 SSH key pair name"
  type        = string
}