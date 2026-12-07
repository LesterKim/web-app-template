resource "google_sql_database_instance" "greetings" {
  for_each            = var.greeting_database == null ? {} : { service = var.greeting_database }
  name                = each.value.instance_name
  region              = var.region
  database_version    = "POSTGRES_16"
  deletion_protection = true

  settings {
    tier = each.value.tier
    backup_configuration {
      enabled                        = true
      point_in_time_recovery_enabled = true
    }
  }
}

resource "google_sql_database" "greetings" {
  for_each = google_sql_database_instance.greetings
  instance = each.value.name
  name     = var.greeting_database.database_name
}

locals {
  greeting_services = var.greeting_service == null ? {} : { service = var.greeting_service }
}

resource "google_service_account" "greetings" {
  for_each     = local.greeting_services
  account_id   = each.value.service_account_id
  display_name = "Greeting web service"
}

resource "google_project_iam_member" "database_connection" {
  for_each = google_service_account.greetings
  project  = var.project_id
  role     = "roles/cloudsql.client"
  member   = "serviceAccount:${each.value.email}"
}

resource "google_secret_manager_secret_iam_member" "database_connection" {
  for_each  = local.greeting_services
  secret_id = each.value.connection_secret
  role      = "roles/secretmanager.secretAccessor"
  member    = "serviceAccount:${google_service_account.greetings[each.key].email}"
}

resource "google_cloud_run_v2_service" "greetings" {
  for_each = local.greeting_services
  name     = each.value.name
  location = var.region

  lifecycle {
    precondition {
      condition     = var.greeting_database != null
      error_message = "Configure greeting_database before releasing the web service."
    }
  }

  template {
    service_account = google_service_account.greetings[each.key].email
    volumes {
      name = "cloudsql"
      cloud_sql_instance {
        instances = [try(google_sql_database_instance.greetings[each.key].connection_name, "")]
      }
    }
    containers {
      image = each.value.image
      ports {
        container_port = 3000
      }
      volume_mounts {
        name       = "cloudsql"
        mount_path = "/cloudsql"
      }
      env {
        name  = "WEB_ADDR"
        value = "0.0.0.0:3000"
      }
      env {
        name  = "OTEL_EXPORTER_OTLP_ENDPOINT"
        value = each.value.collector_endpoint
      }
      env {
        name = "DATABASE_URL"
        value_source {
          secret_key_ref {
            secret  = each.value.connection_secret
            version = each.value.connection_version
          }
        }
      }
    }
  }
  depends_on = [
    google_sql_database.greetings,
    google_project_iam_member.database_connection,
    google_secret_manager_secret_iam_member.database_connection,
  ]
}

output "greeting_service_url" {
  description = "URL of the deployed greeting service, when configured."
  value       = try(google_cloud_run_v2_service.greetings["service"].uri, null)
}
