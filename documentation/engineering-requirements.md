# Part A. Engineering requirements (domain-neutral)

These requirements apply to a new AI-enabled software product built mostly by autonomous coding agents under one person's review, serving multiple delivery mechanisms (Model Context Protocol, web, desktop and mobile) from one shared core. They say how to build. What to build comes from the product's own plan.

## A1. Priorities

1. **The code must be easy to change.** The product is new and its requirements will move. Prefer the design that is cheapest to change next month over the one that is most complete today. Do not build for needs nobody has stated. Distinguish durable critical-path code (especially anything close to persisting data) from disposable scaffolding, and apply rigour where blast radius and permanence demand it.
2. **Tests are product code.** Their readability and design matter as much as the implementation's.
3. **Behaviour is specified before it is built**, and every specification names where it came from.
4. **The system explains itself through its telemetry, and development is not done until developer intent is validated in production.** Preproduction tests prevent known regressions; production telemetry validates reality.
5. **Any session can be taken over by another** at any moment, by any agent tool.

## A2. Stack

- **Core and server:** Rust (stable, pinned), Axum, Tokio, sqlx on PostgreSQL. One Cargo workspace whose core crates (`core/entities`, `core/ports`, `core/use_cases`) compile without server, network or framework dependencies.
- **Delivery mechanisms sharing the same core:**
  - **Web (`applications/web`):** rendered on the server with Askama templates. htmx for partial page updates and Server-Sent Events for streaming. Tailwind CSS for styling. Alpine.js for local interaction, with component logic written in strict TypeScript. No single-page application framework (no React, Vue, Angular or Svelte). Node is a build-time tool only; the server serves the built assets.
  - **Model Context Protocol (`applications/mcp`):** inbound MCP server (standard input/output for local hosts and Streamable HTTP for remote hosts) exposing use cases as tools, resources and prompts.
  - **Desktop (`applications/desktop`) and mobile (`applications/mobile`):** thin presentation clients communicating with a shared server delivery mechanism (`applications/api` over HTTP with Server-Sent Events or gRPC) by default, keeping secrets, model inference, billing and business rules on the server. When offline or local-first execution is explicitly required by a decision record, compile `core/entities`, `core/ports` and `core/use_cases` directly into the desktop host or mobile foreign-function bridge and swap only outer persistence and AI adapters.
- **Authentication:** WorkOS (hosted sign-in, single sign-on, multi-factor) through its official Rust crate, behind an authentication port in `core/ports`. Authorization (roles and duties) lives in `core/entities` and `core/use_cases`. Tests use a fake identity provider; production binaries refuse to start with the fake.
- **Feature flags:** mandatory from early delivery to decouple deployments from releases, gate incomplete work, target progressive rollouts and enable instant kill switches without redeployment. Active flag states are attached to every wide event.
- **Hosting:** Google Cloud (Cloud Run, Cloud SQL for PostgreSQL, Cloud Storage, Secret Manager), described in Terraform under `infrastructure/`.
- **Telemetry:** OpenTelemetry, built on the unified storage model of trace-first, arbitrarily wide structured events backed by a high-cardinality columnar store, governed by a versioned telemetry schema (OpenTelemetry Weaver) and routed through an OpenTelemetry Collector pipeline. Mandatory.
- Resolve every crate and tool version from current documentation at bootstrap. Never from memory.

## A3. Clean Architecture

Dependencies point strictly inward. Inner layers define interfaces; outer layers implement them and wire them together at each delivery composition root.

```text
core/
  entities/                 enterprise business rules, domain entities and invariants (zero external dependencies)
  ports/                    deep trait boundaries: repositories, AI gateways, output boundaries, clock,
                            identifiers, feature flags, typed Evidence and observation payloads
  use_cases/                application business rules: interactors (one file per use case),
                            unit tests and in-process acceptance tests
adapters/                   driven (secondary) plugins implementing core/ports
  ai/                       LLM provider gateways, embedding gateways, wire serialization, retries, rate limits
  mcp_client/               outbound MCP client implementing tool-execution ports
  datastore/                PostgreSQL (with pgvector), SQLite (with sqlite-vec), in-memory
  telemetry/                OpenTelemetry instrumentation, span decorators and observation adapters
  authentication/           WorkOS adapter behind the authentication port
  feature_flags/            feature-flag evaluation adapter
applications/               driving (primary) delivery mechanisms and composition roots
  web/                      Axum controllers, web presenters, view models, Askama templates, htmx and Tailwind CSS
  mcp/                      inbound MCP server (tool, resource and prompt controllers; MCP presenters)
  api/                      thin HTTP/SSE or gRPC delivery mechanism for thin desktop and mobile clients
  desktop/                  desktop host (thin client or embedded core with local adapters)
  mobile/                   mobile clients (thin client or foreign-function core bridge)
ai/
  evaluations/              outer-ring harness wiring real core/use_cases and adapters/ai against fixtures
pipelines/                  batch ingestion and re-indexing binaries
telemetry/
  schema/                   versioned OpenTelemetry Weaver schema
infrastructure/             Docker and Terraform definitions
```

- **`core/entities`** has zero external dependencies: no runtime, database driver, web framework, MCP transport, HTTP client, model SDK or telemetry library.
- **`core/ports`** depends only on `core/entities`. It defines deep, capability-oriented ports (repositories, `LanguageModelGateway`, `EmbeddingGateway`, `VectorRetriever`, `ToolExecutor`, `Clock`, `IdGenerator`, feature-flag and observation ports), request/response data structures, streaming output boundaries and typed `Evidence` records.
- **`core/use_cases`** depends only on `core/entities` and `core/ports`. Each use case lives in its own file as an interactor (unless there is deliberate coupling between use cases), taking driven ports and passing output data to an output boundary trait.
- **`adapters/*`** depend on `core/ports` and `core/entities`, never on `core/use_cases` or `applications/*`.
- **`applications/*`** (along with `pipelines/` and `ai/evaluations/`) are the composition roots. Each instantiates concrete `adapters/*`, injects them as trait objects into `core/use_cases` interactors and attaches its own controllers and presenters.
- **Streaming crosses the output boundary cleanly.** Incremental AI outputs (text deltas, tool-approval requests, citations, completion summaries) flow through an event-oriented output boundary trait in `core/ports`. Each delivery mechanism's presenter translates those domain events into its view or wire format (Askama + htmx Server-Sent Events fragments in `applications/web`, MCP progress notifications and tool results in `applications/mcp`, typed view-model updates in `applications/desktop` and `applications/mobile`).
- **Keep inbound and outbound MCP strictly separate.** Inbound MCP (`applications/mcp`) is a delivery mechanism whose tool, resource and prompt handlers act as controllers and presenters. Outbound MCP (`adapters/mcp_client`) is a driven gateway implementing `ToolExecutor` in `core/ports`.
- **Observability respects the dependency rule.** Delivery mechanisms (`applications/*`) own native OpenTelemetry root spans, W3C TraceContext extraction and propagation, and driven adapters (`adapters/datastore`, `adapters/ai`, `adapters/mcp_client`) own child spans at I/O boundaries—extending and decorating OpenTelemetry rather than wrapping its API. Pure `core/entities` and `core/use_cases` emit typed `Evidence` and observation records defined in `core/ports`; `adapters/telemetry` stamps those attributes onto the active root span using schema-generated constants.
- The dependency rule is checked on every commit by an automation task that reads `architecture.toml` and Cargo metadata. It is not left to review.
- **Prefer dynamic polymorphism.** Every port, policy or varying behaviour is a trait object (`&dyn Trait` or `Arc<dyn Trait>`) chosen at the composition root. Do not use generics to inject dependencies. Do not branch on a kind value to select behaviour; give each behaviour its own trait implementation. Use generics only for small value types or where a trait cannot be made object-safe, and write down why.
- Errors are typed. No `unwrap`, `expect` or panic outside tests and start-up code. `unsafe` is forbidden.
- The journal of record, if the product has one, is append-only. Corrections are new entries.
- Decisions are recorded as short files in `documentation/decisions/`. A decision is superseded by a new record, never edited.

## A4. Naming and domain ontology

- Spell words out in every identifier, file, folder, command, tag and document: `context`, `parameters`, `arguments`, `specifications`, `configuration`, `repository`, `application`, `documentation`, `environment`, `evaluations`, `infrastructure`. Never `ctx`, `params`, `args`, `spec`, `config`, `repo`, `app`, `docs`, `env`, `evals`, `infra`.
- Allowed: well-known acronyms (LLM, MCP, JSON, DSL, HTTP, HTML, CSS, URL, SQL, API, SSE, gRPC, SLI, SLO, DAG, PII, CI, CD, UI, UX, TTFT, W3C, mTLS, `id`), the domain's own standard acronyms once they are in the glossary, and names fixed by a tool or a standard (`src`, `Cargo.toml`, OpenTelemetry semantic convention attribute names).
- A naming lint in the commit stage checks identifiers, paths and tags against a deny list.
- **One shared ontology across code, specifications and telemetry.** `documentation/glossary.md` defines the core domain entities (nouns), relationships and invariants; `telemetry/schema/` codifies them as versioned OpenTelemetry semantic conventions. Words in specifications, the DSL, `core/entities`, `core/use_cases`, views and telemetry attributes match one canonical dictionary so humans, services and AI agents share the same truth and avoid semantic failures.

## A5. Limits enforced in the commit stage

| Limit | How |
|---|---|
| Cognitive complexity of every function below 13 | Clippy's `cognitive_complexity` lint, set so that 13 fails (confirm the comparison at bootstrap). Applies to production code, tests and automation. The TypeScript linter enforces the same limit |
| Duplication as close to zero as possible | A copy-paste detector over production code, tests, step definitions and templates. The count of duplicated blocks may only fall. Exceptions are listed by path with a reason |
| Test coverage only rises | Line and branch coverage measured on every trunk build. The baseline is stored in the repository and written only by the pipeline. A change that lowers it fails |
| Tests would notice a fault | Mutation testing on `core/entities` and `core/use_cases` each night; the score is also a ratchet |
| Telemetry matches the schema | OpenTelemetry Weaver validates every emitted span name and attribute key from the in-process acceptance suite against `telemetry/schema/`. Unregistered or restricted attributes fail the build |
| No warnings | Formatter and Clippy warnings are errors |

## A6. Executable specifications and acceptance-test-driven development

The harness follows Dave Farley's four layers.

| Layer | Where | Rule |
|---|---|---|
| Executable specification | `specifications/features/<area>/*.feature` (Gherkin, run by cucumber-rs) | Says what, never how. No screens, clicks, endpoints, MCP payloads or JSON. One behaviour per scenario |
| Domain-specific language | `acceptance/dsl/` | The only thing a step may call. Supplies defaults and gives every name a per-scenario alias |
| Protocol drivers | `acceptance/drivers/` (`in_process`, `http`, `mcp`, `browser`, `client_api`) | One trait, several implementations covering `core/use_cases` directly and every delivery mechanism |
| System under test | `core/use_cases` (in process) and deployed `applications/*` binaries | External systems replaced at `core/ports`; time through a controllable `Clock` port |

**The double loop.**
1. Take one scenario. Run it. See it fail for the right reason.
2. Inside it, work by test-driven development: a failing unit test, the simplest code that passes, refactor. Grow the system outward from `core/entities` and `core/use_cases` until the scenario passes.
3. Make it pass in process and through the real delivery drivers (HTTP, MCP and client API) against the deployed delivery applications.
4. Refactor code and tests together. Commit.

No production code exists without a failing scenario or property that demanded it.

**Sources.** Every feature and every scenario names where its behaviour came from.
- `specifications/sources.toml` is the register. Each entry gives the document, edition, chapter, section and page; or the statute or standard and its section; or a signed ruling; or a decision record.
- A feature lists its sources in its description. Each scenario carries `@source:<entry>` tags. A lint rejects a scenario without one.
- Expected values come from the source or from an independent calculation. The implementation's own output is never the expected value.
- Where sources disagree, the scenario is tagged `@source-disputed` and a question is filed. A source can later be replaced by a better one (current law, a ruling) without touching the scenario text.

```gherkin
@area:<feature_area> @rule:<RULE-ID> @source:<register entry> @milestone:<n>
Feature: <the behaviour, in the user's words>
  Sources: <document, chapter, section, page>

  Scenario: <one behaviour and its condition>
    Given <state, in domain words>
    When <one action by a named role>
    Then <the outcome the user can observe>
```

**Other rules.**
- The author of a specification is not its implementer. A commit that changes `specifications/` does not change `core/`, `adapters/` or `applications/`. A checker from a different model family reviews each feature file against its sources before implementation starts.
- Each scenario creates its own tenant, so scenarios run in parallel and exercise isolation all the time. Setup goes through the same commands a user would use.
- Every scenario runs in process against `core/use_cases` in the commit stage and over HTTP, MCP and client API in the acceptance stage. A small subset runs in a browser.
- **Close the loop from production back into tests.** Every novel production failure, invariant rejection or unexpected user cohort regression is scrubbed of restricted data and promoted into a permanent regression scenario, property test or evaluation fixture so the system only makes new mistakes.
- Living documentation is generated from each run. It is the progress report.

## A7. Test quality

- A test states intent. Its name gives the behaviour and the condition. Its body is arrange, act, assert, with no loops and no conditionals.
- Test data comes from builders with sensible domain defaults. A test mentions only the values that matter to it.
- Assertions use domain words, through small custom matchers, and fail with a message that says what was expected and why.
- A step definition is one line that calls the DSL. Only the DSL knows about drivers.
- Tests are tied to behaviour, not structure. A refactoring that keeps behaviour must not break them.
- Tests are refactored in the same cycle as the code. The complexity and duplication limits apply to them.
- Invariants get property tests as well as examples.
- Never weaken, skip or delete a test to get a green run. A changed expected value needs a source.
- A test that fails now and then is a defect. Stop and fix it. Do not retry.

## A8. Formal verification, used judiciously

- **Where.** Logic fixed by law, regulation or accepted financial practice, where a wrong answer is costly and the logic is small and pure in `core/entities` or `core/use_cases`. Also a protocol whose safety depends on every ordering of events.
- **How.** (1) Bounded proofs of pure functions with Kani, as proof harnesses beside the code. (2) One small design-level model for each critical protocol, in TLA+ checked with TLC, or an equivalent tool named in a decision record. (3) Property tests tie the implementation to the model.
- **Limits.** Every proof names its property in plain words and cites its source. Proofs run nightly with a time budget, not in the commit stage. Do not try to verify adapters, views or anything a property test already settles.

## A9. Observability-driven development

Follow the unified, trace-first observability model from Charity Majors, Liz Fong-Jones, George Miranda and Austin Parker (*Observability Engineering*, 2nd edition). Treat instrumentation as a product decision, not an infrastructure afterthought.

### Wide structured events and signal parity
- **One arbitrarily wide root span per use case or unit of work.** Prefer adding rich, high-cardinality, high-dimensionality attributes to the root span over emitting scattered log lines or pre-aggregated metrics. Pre-aggregation destroys investigative optionality; preserve raw structured events and aggregate at query time.
- **Every wide root event carries four categories of context:**
  1. *Service, build and deployment context:* `service.name`, `service.version`, `service.build.git_hash`, `service.build.deployment.at`, `service.build.deployment.age_minutes` and major runtime/datastore versions.
  2. *Delivery and execution context:* delivery mechanism (`web`, `mcp`, `desktop`, `mobile`), normalized route or MCP tool name (never embed raw identifiers in span names), W3C TraceContext, active `feature_flag.*` evaluations, timings, retries, cache hits and structured error types.
  3. *Domain ontology and provenance:* opaque or consistently one-way-hashed tenant and actor identifiers, entity identifiers, `ruleset_version`, `prompt_version`, determinism hashes, invariant check outcomes and proposal/approval statuses.
  4. *User-focused workflow context:* workflow correlation identifier, user intent versus completion outcome and explicit user feedback signals (approvals, rejections, edits, retries, abandonments).
- **Span discipline and layered telemetry.** Create child spans only for operations that are both *interesting* (I/O boundaries, variable latency, failure-prone dependencies, meaningful state transitions) and *aggregable* (database queries, LLM calls, external API or MCP calls). Never create spans for trivial pure CPU helpers or tight loops; roll fine-grained details into attributes on the parent span. For streaming, asynchronous queues and long-running pipelines, connect stages with OpenTelemetry span links and a shared correlation identifier rather than creating unbounded child-span trees. Derive low-cardinality rate/error/duration histograms at the Collector from spans when needed, without duplicating manual instrumentation.
- **Signal parity across CI and production.** A single typed `Evidence` and observation record in `core/ports` populates both the transactional PostgreSQL evidence tables (in `adapters/datastore`) and the OpenTelemetry wide event (in `adapters/telemetry`), so the exact same invariant payload asserted in acceptance tests drives production queries, SLOs and incident diagnosis.

### Schema governance, privacy and telemetry pipelines
- **Telemetry schema as contract.** All custom attribute namespaces, types, units, descriptions and sensitivity tiers live in `telemetry/schema/` and are checked by OpenTelemetry Weaver. Generate centralized attribute constants and helper builders from the schema for `adapters/telemetry` so autonomous agents never invent ad-hoc attribute keys or duplicate signals.
- **Privacy and compliance tiers.** No names, addresses, account numbers, raw prompts or document text appear in telemetry attributes. Use opaque identifiers, consistent one-way hashes or tokenized references that allow correlation without exposing regulated data; store content once in our own storage and reference it by hash. Apply graduated compliance tiers: lightweight in-memory or local-Collector capture during local development, progressing to full mTLS, Collector allowlist filtering and audited routing in production.
- **Five-stage OpenTelemetry Collector pipeline.** All telemetry leaves through one managed Collector pipeline implementing `collect -> normalize and secure -> enrich -> reduce -> route`, with disk-backed buffering and backpressure for resilience so storage destinations and policies can change by configuration without touching application code.
- **Sampling policy.** Never sample decision, AI, error or SLO-critical spans. When traffic scale requires volume reduction on high-throughput healthy requests, apply dynamic head-and-tail per-key target-rate sampling at the Collector, always record the effective `sample_rate` on retained events, and dual-send unsampled archives to cheap object storage or BigQuery as a lossless fallback.

| Store | Job | Retention |
|---|---|---|
| PostgreSQL evidence tables | The transactional record of each decision, written in the same transaction as the business change | Permanent |
| Google Cloud Observability plus BigQuery (and Cloud Storage archive) | Complete, unsampled traces inside our own project, with content by reference | About 30 days in the trace store; copied nightly to BigQuery and archive storage for years |
| Honeycomb (or equivalent high-cardinality columnar store) | Fast interactive exploration, cohort comparison and SLO debugging by engineers and coding agents; content and personal data removed | 60 days |

### Multi-delivery observability (web, MCP, desktop and mobile)
- **End-to-end context propagation.** Propagate W3C `traceparent` and `baggage` across HTTP, Server-Sent Events, gRPC and MCP request metadata (`_meta`), linking client workflows directly to backend use-case traces.
- **User-focused observability for web, desktop and mobile.** Client telemetry models user workflows (intent started -> completed, failed or abandoned) alongside runtime context (client platform, application version, OS, device class, network quality, feature flags) in the same queryable dataset as backend telemetry. Detect drops in user-outcome completion first, then isolate the offending client cohort or backend hop.
- **Resilient mobile and desktop telemetry.** Treat sporadic connectivity, metered networks, unplanned process termination and slow client release cycles as normal. Never block the UI main thread or stream every verbose client event over the network continuously. Persist structured client events into a bounded, disk-backed circular buffer and govern upload through a remote control plane ("fidelity dial") that exports compact workflow summaries by default and flushes full session traces on targeted cohorts, errors or support rules. Measure and report client telemetry drop rates so missing data is never mistaken for health.
- **Inbound MCP observability.** Because `applications/mcp` cannot observe the external host model's private reasoning, record normalized tool/resource/prompt names, caller client identity and version, parameter-validation failure classes, latency and outcome SLOs on every invocation to surface model-usability defects (hallucinated parameters, ambiguous tool descriptions, malformed ranges).

### Event-based SLOs and production intent validation
- **Event-based SLIs and predictive burn alerts.** Replace noisy infrastructure threshold alerts with event-based Service Level Indicators evaluated directly on wide structured events (`NULL` ineligible, `TRUE` good experience, `FALSE` bad experience) and predictive error-budget burn alerts. Every alert must correspond to degraded user experience and require action; delete alerts that do not. Maintain SLOs per critical user journey across every delivery mechanism (including web/client workflow completion, MCP tool call success and AI latency/resolution quality).
- **A use case is not done until its telemetry is verified in tests and in production.** In tests, spans are captured in memory and asserted for root-span outcome, human-decision linkage, schema compliance and absence of unexpected error spans. After deploying to development or production, the engineer or coding agent queries live telemetry (including via MCP observability tools) to compare the new `service.version` and `feature_flag.*` cohort against the baseline and confirm intended behaviour before closing the task.

## A10. AI features (where the product has them)

- **AI Sandwich Architecture.** Sandwich nondeterministic model calls between two deterministic layers: trusted domain entities and rules in, untrusted model proposal (`ActionPlan` / typed command) in the middle, deterministic simulation and invariant validation in `core/entities` and `core/use_cases` out. The deterministic core holds the rules. The model never computes money and never decides what a rule allows.
- **Human-in-the-loop approval.** The model proposes typed commands with evidence. The deterministic core simulates and previews each command against domain invariants; any proposal violating an invariant is rejected before reaching the user, and its `proposal_status` and `rejection_reason` are recorded as primary AI reliability signals. A named person approves anything that changes the record.
- "Nothing changes the record without a person's approval" is enforced four ways: the write path accepts only an approved command type; the approval is bound to the command's hash, so an edit needs a fresh approval; the crate exposing read/proposal tools to the model cannot depend on any write-repository implementation; and the AI worker's database role can insert only proposals and evidence.
- **Confidence is binary.** A proposal is `Confident` only when every required deterministic check for its command type passes. Otherwise it is `NotConfident` and lists the checks that failed. No scores and no bands.
- **Model gateway port.** Model access goes through a deep, capability-oriented `LanguageModelGateway` port in `core/ports` with three implementations in `adapters/ai`: scripted (acceptance tests), replay from recorded cassettes and live. No live model call runs in the commit or acceptance stage.
- The live adapter calls Claude through Google Cloud over HTTP. Default model `claude-opus-5-5`. Before writing the adapter, load the `claude-api` skill and read the live documentation. Never guess request shapes.
- **LLM telemetry and cost discipline.** Instrument `adapters/ai` using OpenTelemetry Generative AI semantic conventions: model identifier, `prompt_version`, input/output/cached token counts (tracking prompt-cache hit rates and unintended cache invalidations), time to first token (TTFT), tool-call counts, retries, upstream provider rate limits and explicit user-feedback attributes (approval, rejection, edit, retry). Derive monetary cost at query time from model and token attributes rather than hardcoding pricing into instrumentation. Track upstream model provider availability with SLOs rather than unactionable threshold alerts on transient timeouts.
- **Fix the deterministic harness first.** When production traces show recurring parsing, schema or tool-call failures, remediate them in deterministic harness validation, structured schemas and tool descriptions before relying solely on prompt tweaks.
- **Privacy of model calls.**
  - The provider's terms must rule out training on our data and keep retention minimal. Pin inference to the United States. A decision record names the offering and the terms it relied on.
  - Each skill declares the fields it may send. A filter at the `LanguageModelGateway` boundary removes or replaces every field classed as restricted. The scripted and replay adapters record outbound requests, and an acceptance test asserts that restricted fields never appear in one.
  - Real customer data is never used in development and never shown to a coding agent. Fixtures are synthetic or public.
  - Prompts and outputs are stored only in our own storage and referenced by hash.
- **Injection defence.** Ingested content is untrusted. A first call with no tools extracts typed fields; the planning call sees fields, not raw text. Values that came from a document are marked tainted in the type system.

## A11. Evaluations come from error analysis on traces

Follow Hamel Husain's method paired with the closed-loop telemetry flywheel, executed through `ai/evaluations/` wiring the real `core/use_cases` to `adapters/ai`. Do not write evaluators or evaluation datasets before looking at real behaviour, and never rely on generic public benchmarks as a proxy for user value.

1. Capture complete traces from the first AI feature onward (A9, A10), linking model inputs/outputs by reference, tool executions, invariant rejections and human decisions.
2. Build a plain review screen: one trace per page, with the input, what the model produced, what the deterministic simulator checked and what the person decided, a free-text note and a pass or fail.
3. Review about a hundred varied traces. Write one note on the first thing that went wrong in each (open coding).
4. Group the notes into failure modes and count them (axial coding). A model may suggest groups; a person decides. One domain expert is the final judge.
5. Fix the cheap causes first: bugs, deterministic harness defects, ambiguous tool descriptions, missing context and unclear prompts.
6. For failure modes that persist, promote scrubbed production traces into golden datasets in `ai/evaluations/fixtures/` and write targeted evaluators across three categories:
   - *Deterministic and factual evaluations:* code-graded checks of invariant conformance, structured outputs and known facts.
   - *Simulation evaluations:* running proposed `ActionPlan` commands through `core/use_cases` and `core/entities` to verify predicted effects against domain physics.
   - *Task and semantic evaluations:* grading multi-step agent traces (tool trajectory, token efficiency and outcome quality). Use a model as judge only for subjective failures, with a binary verdict calibrated against held-out human labels by true positive and true negative rates, and audit a sample by hand on a regular cadence.
7. Emit OpenTelemetry traces from evaluation runs themselves so prompt, harness and model changes compare apples-to-apples against production traces. Track evaluation pass rate as an SLI; run evaluators nightly and on samples from production, repeating error analysis whenever new failure modes or models appear.

What is in place from the start: trace capture, the review screen, and deterministic safety scenarios run with the scripted `LanguageModelGateway`. Evaluators become pipeline gates only after they exist and have been calibrated.

## A12. Delivery pipeline

**Treat CI/CD as a production system.** Export every workflow run as a distributed trace (workflow as root trace, jobs and steps as spans in a DAG, tagged with repository, branch, commit hash and trigger) and track build duration (P50 and P90), critical-path bottlenecks, cache hit rates and test flake rate with explicit SLIs and SLOs.

Organize automated quality gates into three defensive layers: (1) the **deterministic gate** (compilation, unit/property tests, architecture/naming/Weaver telemetry-schema checks), (2) the **simulation gate** (scripted AI proposals validated against deterministic core invariants across all delivery drivers), and (3) the **semantic gate** (calibrated evaluations once established).

| Stage | Budget | Contents |
|---|---|---|
| Commit | 10 minutes | format, Clippy, unit and property tests, architecture check, naming, specification and Weaver telemetry-schema lints, the limits in A5, private-data guard, in-process acceptance suite, trace checks; builds immutable release artifacts |
| Acceptance | 45 minutes | deploys delivery artifacts with PostgreSQL and the OpenTelemetry Collector; full suite over HTTP, MCP and client API; browser subset; Collector schema and redaction verification |
| Nightly | — | mutation testing on `core/entities` and `core/use_cases`, long property runs, proofs and model checks, calibrated evaluations in `ai/evaluations/` once they exist |
| Progressive release | continuous / on demand | deploy behind feature flags to development, canary or internal cohort; validate developer intent by comparing new `service.version` and flag telemetry against baseline; automated rollback on SLO or invariant regression |

Work is trunk-based: short-lived branches of less than a day, merged through a queue that reruns the commit stage on the merged result. Ship small, unbatched changes continuously behind feature flags so every deployment maps cleanly to one coherent change. A red trunk stops all other work.

## A13. Repository, tracking, operational context and parallel agents

- The project folder is a git repository from the first step, with a private remote.
- `AGENTS.md` is the only instruction file. There is no `CLAUDE.md`. It is short, groups observability and instrumentation standards under one explicit heading so agents do not collate scattered rules, and points to the documents an agent must read.
- **Maintain a machine-readable operational context layer.** Coding and observability agents cannot reason accurately over production telemetry without the institutional mental model senior engineers carry. Keep `documentation/operational-context.md` (plus `telemetry/schema/` and SLO definitions in version control) current with: delivery application and adapter topology, critical paths, canonical names and owners, active feature flags, known quirks and recent incident summaries. Updating an architectural boundary or convention updates this document in the same change.
- **Any sandbox can build.** `scripts/prepare-agent-environment.sh` installs the pinned toolchain, PostgreSQL, OpenTelemetry Weaver and front-end build tools, and ends by running the commit stage. The commit and acceptance stages need no secrets and no network beyond package registries: the model is scripted, the identity provider is faked and telemetry is captured in memory or a local Collector.
- **One task is one issue, one branch and one pull request.** A task lists the paths it may touch. `OWNERS.toml` maps paths to modules (use cases, adapters and delivery applications), and the pipeline rejects a pull request that strays. Shared boundaries (`core/entities`, `core/ports`, `telemetry/schema/`), the database schema and the pipeline change through steward tasks, one at a time.
- Files that many branches would edit are generated by the pipeline on trunk, never by hand: coverage baselines, the living documentation, status reports. Migrations live in `adapters/datastore/migrations/` with time-stamped names.
- **Tracking: use Linear, as the queue and the dispatcher. The repository stays the record.**
  - Why: an issue can be delegated to a cloud coding agent from Linear itself (Linear's own coding sessions run Claude Code or Codex; Cursor and Codex have their own integrations). Assigning the issue is also the claim, which removes the race that task files in the repository have when agents run in parallel. Blocking relations show what can start now. The GitHub integration moves an issue when its pull request opens and merges, so status rests on facts, not on an agent's report.
  - Limits: progress is measured by passing scenarios, not closed issues. Specification text lives in feature files; an issue links to them and never restates them. No private data in issues.
  - If a second vendor is not wanted, GitHub Issues with the same rules is the fallback. Markdown-only tracking is not recommended for parallel agents.
- **Handing over.** A limit can arrive without warning, so state is saved all the time, in plain Markdown and git, never in a tool's private memory.
  - After every green step, commit on the task branch and push it. The owner grants pushing task branches once, as a standing approval.
  - Keep `tasks/<issue>.md` on the branch current: goal; what is done; what is in flight; the failing test and the exact command that reproduces it; the next step; decisions made and questions open.
  - Where the tool reports usage, check it before starting a long step. Near the limit, stop at the next green state, update the task file, push, and leave a comment on the issue.
  - A session that takes over reads `AGENTS.md`, then the task file, then the branch.

## A14. Rules for agents (the core of `AGENTS.md`)

1. No production code without a failing scenario or property that demands it.
2. Every scenario cites its source. Never use the implementation's output as the expected value.
3. A commit that changes `specifications/` does not change `core/`, `adapters/` or `applications/`.
4. Never weaken, skip or delete a test to get green.
5. Specifications say what, not how.
6. Unknown rule or intent: file a question in `documentation/questions/`, build the candidate behaviours as selectable policy, continue. Never guess silently.
7. Externally imposed rules (law, regulation, contract) live as dated data with citations. No literal thresholds, dates or rates in code.
8. Respect the dependency rule, keep inbound and outbound MCP separate, and prefer dynamic polymorphism (A3).
9. Spell names out and use the canonical glossary and telemetry ontology (A4).
10. Keep every function below cognitive complexity 13 and remove duplication when you see it (A5).
11. Every use case emits its wide span and structured attributes using schema-generated helpers from `telemetry/schema/`. Never invent unregistered attributes, duplicate signals or skip span context propagation. Done means the trace and Weaver schema checks pass, no ratchet moved backward, and deployed behaviour is validated against live telemetry (A9, A12).
12. Gate incomplete or risky behaviour behind feature flags and update `documentation/operational-context.md` when boundaries, critical paths or conventions change (A2, A13).
13. Stay inside the task's paths. Protected paths (`architecture.toml`, `telemetry/schema/`, pipeline, lint configuration, baselines) need a steward task and a decision record.
14. No live model calls in the commit or acceptance stage.
15. Never commit secrets, private data or third-party copyrighted text.
16. Never create accounts, accept terms, push, merge or spend money without the owner's standing approval for that action.
17. Save state after every green step (A13). Assume your context will be lost.
