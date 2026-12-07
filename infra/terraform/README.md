# Greeting deployment

The existing project, region and bucket inputs still configure the storage bucket. A deployment owner can enable the greeting database and service in two releases.

1. Enable the Cloud SQL Admin, Cloud Run, Secret Manager and IAM APIs in the target project. Supply `greeting_database` with the desired instance name, database name and instance tier. Review the plan before provisioning the database.
2. Create a database role that can connect and apply the embedded greeting migration to the selected database. Store its SQLx PostgreSQL connection URL in Secret Manager. To use the mounted Cloud SQL socket, supply the socket directory as the URL's `host` query parameter under `/cloudsql/PROJECT:REGION:INSTANCE`. Percent-encode credentials and path components as required for a URL.
3. Set `greeting_service` with the accepted container image digest, a new runtime service-account ID, the secret name and its numeric version, and a Collector HTTP endpoint reachable from Cloud Run. The runtime identity receives access to that secret and Cloud SQL. Grant Cloud Run invocation to the intended callers for the environment.
4. Review the plan and release the revision. An authorized caller can read the URL in `greeting_service_url`, request the greeting list and look up the `list_greetings` span at the configured Collector destination.

The mocked plans exercise both configurations without cloud credentials.

```sh
terraform -chdir=infra/terraform init -backend=false
terraform -chdir=infra/terraform validate
terraform -chdir=infra/terraform test
```

[Cloud Run connections to Cloud SQL](https://cloud.google.com/sql/docs/postgres/connect-run) · [Cloud Run secret versions](https://cloud.google.com/run/docs/configuring/services/secrets)
