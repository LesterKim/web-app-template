# Part A. Engineering requirements (domain-neutral)

These requirements apply to a new software product built mostly by autonomous coding agents under one person's review. They say how to build. What to build comes from the product's own plan.

## A1. Priorities

1. **The code must be easy to change.** The product is new and its requirements will move. Prefer the design that is cheapest to change next month over the one that is most complete today. Do not build for needs nobody has stated.
2. **Tests are product code.** Their readability and design matter as much as the implementation's.
3. **Behaviour is specified before it is built**, and every specification names where it came from.
4. **The system explains itself through its telemetry.**
5. **Any session can be taken over by another** at any moment, by any agent tool.
6. **Deliver every change tracer-bullet style.** Split work into thin, end-to-end slices. Each slice delivers one observable outcome through the real entry point, the use case, and the adapters it needs. Plan the next slice by the next outcome a user or operator can verify. Building all the storage, business logic, or screens as separate phases leaves integration until the end.

## A2. Stack

- **Server:** Rust (stable, pinned), Axum, Tokio, sqlx on PostgreSQL. One Cargo workspace, built as a modular monolith.
- **Interface:** rendered on the server with Askama templates. htmx for partial page updates. Tailwind CSS for styling. Alpine.js for local interaction, with component logic written in strict TypeScript. No single-page application framework (no React, Vue, Angular or Svelte). Node is a build-time tool only; the server serves the built assets.
- **Authentication:** WorkOS (hosted sign-in, single sign-on, multi-factor) through its official Rust crate, behind our own port. Authorization (roles and duties) is domain logic and stays in our code. Tests use a fake identity provider; the server refuses to start with the fake in the production profile.
- **Hosting:** Google Cloud (Cloud Run, Cloud SQL for PostgreSQL, Cloud Storage, Secret Manager), described in Terraform.
- **Telemetry:** OpenTelemetry. Mandatory.
- Resolve every crate and tool version from current documentation at bootstrap. Never from memory.

## A3. Clean Architecture

Give the product's capabilities prominent names. Within each capability, keep the entities, use cases and interface adapters independently testable. The outer frameworks and drivers contain the executable and wire the concrete dependencies. For example, the greeting template uses this layout.

```text
greetings/
  entities/                       Greeting and its identifier
  use_cases/
    boundaries/                   input/output boundaries, output data, gateway interfaces
    list_greetings/               ListGreetingsInteractor
  interface_adapters/
    gateways/                     PostgreSQL and in-memory implementations
    presentation/                 greeting presenter and view model
frameworks_and_drivers/
  web/                            startup, Axum HTTP delivery and Askama views
```

- Entities hold enterprise business rules. Use cases hold application-specific business rules and depend on their entities and inward-owned interfaces. Keep one capability independent of another. Introduce shared contracts only for a specific interaction.
- Controllers call an input boundary. Interactors send plain output data through an output boundary. Presenters turn that data into a view model. A database or telemetry gateway implements the interface its use case needs. Keep framework types, SQL rows and presentation data out of the entities and use cases.
- Source dependencies point inward. The commit stage checks the allowed packages and their locations in `architecture.toml` against Cargo metadata. Time, identifiers and randomness enter through interfaces when a use case needs them.
- **Prefer dynamic polymorphism.** A port, a policy or any behaviour that varies is a trait object chosen at the composition root. Do not use generics to inject dependencies. Do not branch on a kind value to select behaviour; give each behaviour its own implementation of a trait. Use generics only for small value types or where a trait cannot be made object-safe, and write down why.
- Errors are typed. No `unwrap`, `expect` or panic outside tests and start-up code. `unsafe` is forbidden.
- The journal of record, if the product has one, is append-only. Corrections are new entries.
- Decisions are recorded as short files in `documentation/decisions/`. A decision is superseded by a new record, never edited.

## A4. Naming

- Choose names that reveal intent. Use the same word for the same concept from specification to code. Name a use case for its action, such as `ListGreetings`, and qualify boundaries, gateways, presenters and view models by the behaviour they serve. Use words from the problem domain for business concepts and conventional technical terms for implementation details.
- Spell words out in every identifier, file, folder, command, tag and document: `context`, `parameters`, `arguments`, `specifications`, `configuration`, `repository`, `application`, `documentation`, `environment`. Never `ctx`, `params`, `args`, `spec`, `config`, `repo`, `app`, `docs`, `env`.
- Allowed: well-known acronyms (LLM, JSON, DSL, HTTP, HTML, CSS, URL, SQL, API, `id`), the domain's own standard acronyms once they are in the glossary, and names fixed by a tool or a standard (`src`, `Cargo.toml`, OpenTelemetry attribute names).
- A naming lint in the commit stage checks identifiers, paths and tags against a deny list.
- One glossary, `documentation/glossary.md`. Words in specifications, the DSL, code and screens match it.

## A5. Limits enforced in the commit stage

| Limit | How |
|---|---|
| Cognitive complexity of every function below 13 | Clippy's `cognitive_complexity` lint, set so that 13 fails (confirm the comparison at bootstrap). Applies to production code, tests and automation. The TypeScript linter enforces the same limit |
| Duplication as close to zero as possible | A copy-paste detector over production code, tests, step definitions and templates. The count of duplicated blocks may only fall. Exceptions are listed by path with a reason |
| Test coverage only rises | Line and branch coverage measured on every trunk build. The baseline is stored in the repository and written only by the pipeline. A change that lowers it fails |
| Tests would notice a fault | Mutation testing on domain crates each night; the score is also a ratchet |
| No warnings | Formatter and Clippy warnings are errors |

## A6. Executable specifications and acceptance-test-driven development

The harness follows Dave Farley's four layers.

| Layer | Where | Rule |
|---|---|---|
| Executable specification | `specifications/features/<context>/*.feature` (Gherkin, run by cucumber-rs) | Says what, never how. No screens, clicks, endpoints or JSON. One behaviour per scenario |
| Domain-specific language | `acceptance/dsl/` | The only thing a step may call. Supplies defaults and gives every name a per-scenario alias |
| Protocol drivers | `acceptance/drivers/` (`in_process`, `http`, `browser`, `agent_tool`) | One trait, several implementations |
| System under test | the deployed binary | External systems replaced at the port; time through a controllable clock |

**The double loop.**
1. Choose the smallest observable outcome for the next tracer bullet. Take one scenario for it, run it, and see it fail for the right reason.
2. Inside it, work by test-driven development: a failing unit test, the simplest code that passes, refactor. Grow the system from the domain outward until the scenario passes.
3. Make it pass in process and over HTTP against the deployed binary.
4. Refactor code and tests together. Commit.

No production code exists without a failing scenario or property that demanded it.

**Sources.** Every feature and every scenario names where its behaviour came from.
- `specifications/sources.toml` is the register. Each entry gives the document, edition, chapter, section and page; or the statute or standard and its section; or a signed ruling; or a decision record.
- A feature lists its sources in its description. Each scenario carries `@source:<entry>` tags. A lint rejects a scenario without one.
- Expected values come from the source or from an independent calculation. The implementation's own output is never the expected value.
- Where sources disagree, the scenario is tagged `@source-disputed` and a question is filed. A source can later be replaced by a better one (current law, a ruling) without touching the scenario text.

```gherkin
@context:<context> @rule:<RULE-ID> @source:<register entry> @milestone:<n>
Feature: <the behaviour, in the user's words>
  Sources: <document, chapter, section, page>

  Scenario: <one behaviour and its condition>
    Given <state, in domain words>
    When <one action by a named role>
    Then <the outcome the user can observe>
```

**Other rules.**
- The author of a specification is not its implementer. Keep changes to `specifications/` and production implementation in separate commits. A checker from a different model family reviews each feature file against its sources before implementation starts.
- Each scenario creates its own tenant, so scenarios run in parallel and exercise isolation all the time. Setup goes through the same commands a user would use.
- Every scenario runs in process in the commit stage and over HTTP in the acceptance stage. A small subset runs in a browser.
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

- **Where.** Logic fixed by law, regulation or accepted financial practice, where a wrong answer is costly and the logic is small and pure. Also a protocol whose safety depends on every ordering of events.
- **How.** (1) Bounded proofs of pure functions with Kani, as proof harnesses beside the code. (2) One small design-level model for each critical protocol, in TLA+ checked with TLC, or an equivalent tool named in a decision record. (3) Property tests tie the implementation to the model.
- **Limits.** Every proof names its property in plain words and cites its source. Proofs run nightly with a time budget, not in the commit stage. Do not try to verify adapters, the interface or anything a property test already settles.

## A9. Observability-driven development

- One wide span per use case, with business context as attributes. Prefer adding an attribute to adding a log line.
- A use case is not done until its span and events are emitted and asserted. Telemetry is part of the specification.
- After every scenario the harness checks the captured trace: every change of record has a root span with an outcome; every posting links to a human decision; no unexpected error spans. In tests, spans are captured in memory.
- No names, addresses, account numbers or document text in attributes. Use opaque identifiers and content hashes. Content is stored once, in our own storage, and referenced.
- Never sample decision, AI or error spans.
- All telemetry leaves through one OpenTelemetry Collector, so a store can be added or removed by configuration.

| Store | Job | Retention |
|---|---|---|
| PostgreSQL evidence tables | The record of each decision, written in the same transaction as the business change | Permanent |
| Google Cloud Observability plus BigQuery | Complete traces inside our own project, with content by reference | About 30 days in the trace store; copied nightly to BigQuery for years |
| Honeycomb | Fast exploration by engineers and coding agents; content and personal data removed | 60 days |

- A typed `Evidence` value is the single source for both the evidence tables and the telemetry, so they cannot drift.
- After a change deploys to the development environment, the agent queries the telemetry for the new spans and confirms the behaviour it intended before closing the task.

## A10. AI features (where the product has them)

- A deterministic core holds the rules. The model never computes money and never decides what a rule allows.
- The model proposes typed commands with evidence. The core previews each command. A named person approves anything that changes the record.
- "Nothing changes the record without a person's approval" is enforced four ways: the write path accepts only an approved command type; the approval is bound to the command's hash, so an edit needs a fresh approval; the crate that exposes tools to the model cannot depend on any crate that writes; and the AI worker's database role can insert only proposals and evidence.
- **Confidence is binary.** A proposal is `Confident` only when every required check for its command type passes. Otherwise it is `NotConfident` and lists the checks that failed. No scores and no bands.
- Model access goes through our own `LlmClient` port with three implementations: scripted (acceptance tests), replay from recorded cassettes, and live. No live model call runs in the commit or acceptance stage.
- The live adapter calls Claude through Google Cloud over HTTP. Default model `claude-opus-5-5`. Before writing the adapter, load the `claude-api` skill and read the live documentation. Never guess request shapes.
- **Privacy of model calls.**
  - The provider's terms must rule out training on our data and keep retention minimal. Pin inference to the United States. A decision record names the offering and the terms it relied on.
  - Each skill declares the fields it may send. A filter at the port removes or replaces every field classed as restricted. The scripted and replay clients record outbound requests, and an acceptance test asserts that restricted fields never appear in one.
  - Real customer data is never used in development and never shown to a coding agent. Fixtures are synthetic or public.
  - Prompts and outputs are stored only in our own storage and referenced by hash.
- **Injection defence.** Ingested content is untrusted. A first call with no tools extracts typed fields; the planning call sees fields, not raw text. Values that came from a document are marked tainted in the type system.

## A11. Evaluations come from error analysis on traces

Follow Hamel Husain's method. Do not write evaluators or evaluation datasets before looking at real behaviour.

1. Capture complete traces from the first AI feature onward (A9).
2. Build a plain review screen: one trace per page, with the input, what the model produced and what the person decided, a free-text note and a pass or fail.
3. Review about a hundred varied traces. Write one note on the first thing that went wrong in each (open coding).
4. Group the notes into failure modes and count them (axial coding). A model may suggest groups; a person decides. One domain expert is the final judge.
5. Fix the cheap causes first: unclear prompts, missing context, bugs.
6. For failure modes that persist, write an evaluator for each. Use code when the failure can be checked by code. Use a model as judge only for a subjective failure, with a binary verdict, checked against held-out human labels by its true positive and true negative rates.
7. Run the evaluators nightly and on samples from production. Repeat when new failure modes appear.

What is in place from the start: trace capture, the review screen, and deterministic safety scenarios run with the scripted model. Evaluators become pipeline gates only after they exist and have been checked.

## A12. Delivery pipeline

| Stage | Budget | Contents |
|---|---|---|
| Commit | 10 minutes | format, Clippy, unit and property tests, architecture check, naming and specification lints, the limits in A5, private-data guard, in-process acceptance suite, trace checks; builds one container image |
| Acceptance | 45 minutes | deploys that image with PostgreSQL and the Collector; full suite over HTTP; browser subset |
| Nightly | — | mutation testing, long property runs, proofs and model checks, evaluators once they exist |
| Release candidate | on demand | deploy to the development environment; smoke test; observe |

Work is trunk-based: short-lived branches of less than a day, merged through a queue that reruns the commit stage on the merged result. A red trunk stops all other work.

## A13. Repository, tracking and parallel agents

- The project folder is a git repository from the first step, with a private remote.
- `AGENTS.md` is the only instruction file. There is no `CLAUDE.md`. It is short and points to the documents an agent must read.
- **Any sandbox can build.** `scripts/prepare-agent-environment.sh` installs the pinned toolchain, PostgreSQL and the front-end build tools, and ends by running the commit stage. The commit and acceptance stages need no secrets and no network beyond package registries: the model is scripted, the identity provider is faked and telemetry is captured in memory.
- **One task is one tracer bullet, one issue, one branch and one pull request.** State the observable outcome and how to demonstrate it. A task lists the paths it may touch across every layer needed for that outcome. `OWNERS.toml` maps paths to contexts, and the pipeline rejects a pull request that strays. Shared crates, the database schema and the pipeline change through steward tasks, one at a time.
- Files that many branches would edit are generated by the pipeline on trunk, never by hand: coverage baselines, the living documentation, status reports. Migrations live in one folder per context with time-stamped names.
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
3. Keep changes to `specifications/` and production implementation in separate commits.
4. Never weaken, skip or delete a test to get green.
5. Specifications say what, not how.
6. Unknown rule or intent: file a question in `documentation/questions/`, build the candidate behaviours as selectable policy, continue. Never guess silently.
7. Externally imposed rules (law, regulation, contract) live as dated data with citations. No literal thresholds, dates or rates in code.
8. Respect the dependency rule and prefer dynamic polymorphism (A3).
9. Spell names out (A4).
10. Keep every function below cognitive complexity 13 and remove duplication when you see it (A5).
11. Every use case emits its span and events. Done means the trace checks pass and no ratchet moved backward.
12. Stay inside the task's paths. Protected paths (`architecture.toml`, pipeline, lint configuration, baselines) need a steward task and a decision record.
13. No live model calls in the commit or acceptance stage.
14. Never commit secrets, private data or third-party copyrighted text.
15. Never create accounts, accept terms, push, merge or spend money without the owner's standing approval for that action.
16. Save state after every green step (A13). Assume your context will be lost.
