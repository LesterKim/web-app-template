# Make List Greetings a working tracer bullet

## Outcome

A visitor can request the greeting list. A maintainer can locate its use case from the root, read the source-backed scenarios, run them in memory and verify the deployed response and trace.

## Decisions and progress

The source is [decision 0001](../documentation/decisions/0001-greeting-list.md). [Decision 0002](../documentation/decisions/0002-engineering-requirements.md) adopts the engineering controls, and [decision 0003](../documentation/decisions/0003-greeting-architecture.md) gives the capability and boundary names their final locations. The source and implementation are in separate commits on `codex/tracer-bullet-template`.

The first trace assertions failed because each request produced zero spans. All three scenarios now pass with one span per request. Native HTTP and PostgreSQL checks exercised empty, populated and unavailable storage. The receiver observed the expected success and failure events without greeting text. The architecture checker verified ten Cargo package locations and their dependency directions. Both Terraform mocked plans passed. The built container passed all five deployment checks, including Chrome, the published assets and the Collector. Local mutation testing caught two of the three viable mutations. The surviving mutation affected diagnostic display text.

## Reproduce

Run `cargo test --locked -p acceptance --test greetings` for the scenarios and `cargo test --locked -p list_greetings` for the interactor. Use `scripts/commit-stage.sh` followed by `scripts/acceptance-stage.sh` for the built image, PostgreSQL, browser, static assets and Collector.

## Environment-dependent verification

A live Cloud Run release needs a project, an image digest, a versioned connection secret and a reachable Collector. Verify deployment and retention using the adopting project's own configuration. The next product slice needs its own observable requirement and source.
