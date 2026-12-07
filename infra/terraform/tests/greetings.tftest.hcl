mock_provider "google" {}

variables {
  project_id  = "template-example"
  bucket_name = "template-example-assets"
}

run "existing_bucket_only_configuration" {
  command = plan
  assert {
    condition     = length(google_cloud_run_v2_service.greetings) == 0 && length(google_sql_database_instance.greetings) == 0
    error_message = "Existing bucket deployments should opt in to the greeting runtime."
  }
}

run "release_greeting_image_with_database_and_collector" {
  command = plan
  variables {
    greeting_database = {
      instance_name = "greetings"
      database_name = "greetings"
      tier          = "db-custom-1-3840"
    }
    greeting_service = {
      name               = "greetings"
      service_account_id = "greetings-runtime"
      image              = "example.invalid/web@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
      connection_secret  = "greeting-connection"
      connection_version = "1"
      collector_endpoint = "https://collector.example.invalid"
    }
  }
  assert {
    condition = (
      google_cloud_run_v2_service.greetings["service"].template[0].containers[0].image == var.greeting_service.image &&
      google_sql_database.greetings["service"].name == var.greeting_database.database_name &&
      one([for setting in google_cloud_run_v2_service.greetings["service"].template[0].containers[0].env : setting.value_source[0].secret_key_ref[0].version if setting.name == "DATABASE_URL"]) == "1" &&
      one([for setting in google_cloud_run_v2_service.greetings["service"].template[0].containers[0].env : setting.value if setting.name == "OTEL_EXPORTER_OTLP_ENDPOINT"]) == var.greeting_service.collector_endpoint
    )
    error_message = "The revision must use the accepted image, database secret version and Collector."
  }
}
