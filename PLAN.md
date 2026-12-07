# Deliver the template in tracer bullets

## Current slice

A visitor requests the greetings and sees the stored identifiers and messages, an empty state, or a generic error. Each request emits a span recording its outcome. The [specification](specifications/features/greetings/list.feature) and its [source decision](documentation/decisions/0001-greeting-list.md) define the example.

Start each new task with a similarly small user or operator outcome. Describe how to demonstrate it, name the paths it needs, then drive that behaviour through its entry point, business rules, adapters and trace assertions. A directory is a place for code. The unit of delivery is the behaviour.

## How the requirements apply

| Requirements | Evidence or adoption condition |
| --- | --- |
| A1, A6, A7 · Delivery and testing | Source-backed Gherkin scenarios invoke the real List Greetings interactor through an in-process driver. Its tests cover output data and unavailable storage. Deployment checks exercise the page separately. |
| A2 · Stack | The Rust workspace builds an Axum/Askama application. PostgreSQL, bundled frontend assets and the Collector run together in Compose. Optional Terraform inputs describe the Cloud Run release. The visitor use case needs no identity. Introduce WorkOS through an inward-owned identity interface when a product specifies an authenticated action. |
| A3, A4 · Architecture and names | The top-level greeting capability exposes its entities, List Greetings interactor, boundaries, gateways and presenter. The architecture check reads Cargo metadata. The glossary, naming check and decision records keep terminology consistent. |
| A5 · Quality | Clippy and frontend linting check complexity. The duplicate-code check, workspace coverage comparison and nightly mutation comparison have runnable delivery stages. |
| A8 · Formal verification | The sample reads a list. Choose a proof or protocol model when a product adds a critical invariant or ordering rule, and cite that rule in the proof. |
| A9 · Observability | Each in-process scenario checks its span, status, permitted attributes and completion event. Deployment acceptance also checks Collector output. There is no record-changing decision in this sample. Evidence tables, retention and external trace destinations need the adopting product's decision and environment. |
| A10, A11 · AI | There is no model-backed product behaviour. The manual evaluation fixture example stays outside the delivery gates. Add a scripted model, trace review and the proposal/approval boundary with the first AI use case. Establish evaluation criteria from reviewed failures. |
| A12 · Delivery | GitHub Actions checks workspace and image builds, container acceptance, Terraform and quality measurements. An explicitly dispatched development release promotes the accepted image by digest and smoke-tests its tagged Cloud Run revision. Merge-queue enforcement and live release verification depend on repository and environment settings. |
| A13, A14 · Concurrent work | Use AGENTS.md, the pull request's allowed paths, OWNERS.toml, a steward decision for shared changes and a handover under tasks/. Adopted products select their issue tracker and configure private remotes and merge rules with their owner. |

## Next product slice

The next product requirement supplies the next use case. Record its source and independent expected result. Extend the example's quality and deployment checks only where that use case demands it.
