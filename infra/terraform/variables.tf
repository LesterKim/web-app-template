variable "project_id" {
  type        = string
  description = "GCP project ID"
}

variable "region" {
  type        = string
  description = "GCP region"
  default     = "us-central1"
}

variable "bucket_name" {
  type        = string
  description = "Storage bucket name"
}

variable "greeting_database" {
  description = "Optional managed PostgreSQL instance and database for the greeting service."
  type = object({
    instance_name = string
    database_name = string
    tier          = string
  })
  default = null
}

variable "greeting_service" {
  description = "Release an immutable web image after the database user and connection secret exist."
  type = object({
    name               = string
    service_account_id = string
    image              = string
    connection_secret  = string
    connection_version = string
    collector_endpoint = string
  })
  default = null

  validation {
    condition = var.greeting_service == null ? true : (
      can(regex("@sha256:[0-9a-f]{64}$", var.greeting_service.image)) &&
      can(regex("^[1-9][0-9]*$", var.greeting_service.connection_version)) &&
      can(regex("^https?://", var.greeting_service.collector_endpoint))
    )
    error_message = "Supply an image digest, a numeric secret version and an HTTP(S) Collector endpoint."
  }
}
