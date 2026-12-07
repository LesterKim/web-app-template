# Clean Architecture web application template

A visitor can list greetings. The same Rust use case serves an in-memory example and a PostgreSQL-backed, server-rendered page.

## Find the behaviour

| Location | Responsibility |
| --- | --- |
| `greetings/entities/` | The greeting and its identifier |
| `greetings/use_cases/list_greetings/` | The interactor that reads greetings and produces output data |
| `greetings/use_cases/boundaries/` | The input and output boundaries, gateway interface and telemetry interface |
| `greetings/interface_adapters/gateways/` | PostgreSQL and in-memory greeting gateways |
| `greetings/interface_adapters/presentation/` | The controller, presenter and view model |
| `frameworks_and_drivers/web/` | The HTTP entry point, executable wiring, templates and frontend assets |
| `specifications/` and `acceptance/` | Source-backed Gherkin scenarios, domain-specific language and protocol driver |
| `infra/` and `scripts/` | Container, Collector, Terraform and delivery checks |

The HTTP handler calls the **List Greetings** controller, which invokes the input boundary. The interactor reads from a greeting gateway, then sends plain output data to the presenter through the output boundary. The Askama view renders the resulting view model. Cargo and the architecture check enforce the dependency direction. [Architecture decision](documentation/decisions/0003-greeting-architecture.md)

## Run the example

From the repository root, use the Rust toolchain in `rust-toolchain.toml` and Node version in `.nvmrc`.

```sh
npm --prefix frameworks_and_drivers/web ci
npm --prefix frameworks_and_drivers/web run build
cargo run --locked -p web
```

Open `http://127.0.0.1:3000/` to see the seeded greeting. Set `WEB_ADDR` to change the listening address. Set `DATABASE_URL` to use PostgreSQL. The service applies the greeting migration during startup. To inspect the use-case span, set `OTEL_EXPORTER_OTLP_ENDPOINT` to your Collector's HTTP endpoint or run the Compose stack.

```sh
docker compose -f infra/docker-compose.yml up --build -d
docker compose -f infra/docker-compose.yml logs collector
```

## Demonstrate a tracer bullet

1. Start with a visitor or operator outcome and its source. The [greeting scenarios](specifications/features/greetings/list.feature) show the level of detail.
2. Run `cargo test --locked -p acceptance --test greetings` for the in-process scenarios and trace assertions. Run `cargo test --locked -p list_greetings` for the focused interactor test.
3. Run `scripts/commit-stage.sh` for the workspace checks and container build. Run `scripts/acceptance-stage.sh` to exercise the built image with PostgreSQL, Chrome and the Collector. Its temporary database is isolated from the local development stack.

Compose uses a separate PostgreSQL 16 volume named `greeting-data`. To carry over records from the previous PostgreSQL 15 development stack, dump the old database and restore it into the new one.

For a fresh development environment, run `scripts/prepare-agent-environment.sh`. It expects Bash, Git, curl, Docker with Compose, Python 3.11+ and a native C build toolchain for Rust dependencies. The browser check uses Chrome (`CHROME_BIN` overrides its location).

See the [repository plan](PLAN.md) for applied requirements and the conditions for introducing additional product capabilities.
