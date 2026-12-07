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

## Release a development candidate

After creating the private development service above, create a Docker-format Artifact Registry repository in the same project and region. Enable the Artifact Registry, Security Token Service and IAM Service Account Credentials APIs. In the repository's GitHub environment named `development`, define these variables.

| Variable | Value |
| --- | --- |
| `DEVELOPMENT_PROJECT` | Google Cloud project ID for development |
| `DEVELOPMENT_REGION` | Region of the existing service and Artifact Registry repository |
| `DEVELOPMENT_SERVICE` | Existing Cloud Run service name, also used as the image name |
| `DEVELOPMENT_REPOSITORY` | Artifact Registry repository name |
| `WORKLOAD_IDENTITY_PROVIDER` | Full provider resource name, such as `projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/POOL/providers/PROVIDER` |
| `DEVELOPMENT_DEPLOYER` | Email of the service account used by the GitHub release job |

Grant the deployer Artifact Registry Writer on the development repository, Cloud Run Developer and Cloud Run Invoker on the development service, and Service Account User on that service's runtime identity. Grant the GitHub federated principal Workload Identity User on the deployer. Configure the provider and binding for this repository, its default branch and its `development` environment. The job requests GitHub `contents: read` and `id-token: write`. The Cloud Run service agent must be able to pull the image. [Deployment permissions](https://cloud.google.com/run/docs/deploying) · [Federation setup](https://github.com/google-github-actions/auth)

From the default branch, manually run **Delivery** and enable **Promote the accepted image to the development service**. The job downloads the image archive exercised by deployment acceptance, verifies its SHA-256 checksum and pushes it to the configured registry. It deploys the resulting immutable digest to a uniquely tagged revision with zero default traffic. It reads back the resolved revision digest and tag routing before requesting the greeting page and stylesheet at the tagged URL. The ID token uses the service URL for its audience. The job log reports the revision, digest and candidate URL. [Testing tagged revisions](https://cloud.google.com/run/docs/rollouts-rollbacks-traffic-migration) · [Authenticated requests to a traffic tag](https://cloud.google.com/run/docs/authenticating/service-to-service)

The release operator manages traffic allocation and retirement of candidate tags. When retaining a candidate as the desired service revision, update the Terraform image input to the accepted digest before applying future infrastructure changes.
