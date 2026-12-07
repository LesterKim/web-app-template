# Working on this template

Read [the engineering requirements](documentation/engineering-requirements.md), [the repository plan](PLAN.md) and the task's handover under `tasks/` when one exists. [The README](README.md) gives the commands and [the glossary](documentation/glossary.md) defines the example's vocabulary.

- Deliver one tracer bullet per task. Describe the observable outcome and a way to demonstrate it. Include the entry point, use case, adapters and telemetry that outcome needs. Keep the slice small enough to integrate today.
- Start a feature with one failing, source-backed happy-path acceptance scenario. Follow Farley's four layers. The steps call a domain-specific language, the language uses a protocol driver and the in-process driver invokes the real use case with controlled ports. Use-case tests run in memory. Check deployed delivery separately.
- Implement business rules by red, green, refactor. For a bug, first reproduce the specified behaviour with a failing test. Cover only stated behaviours. Document questions and potential additional cases for the specification owner. Preserve existing behaviour with characterization tests when refactoring.
- Keep entities and use cases separate. Give each independent use case its own file. The inner layers define ports and return or present output data. Wire trait objects at the composition root. Presenters build view models for server-rendered Askama templates. Keep filtering, sorting, searching and validation on the server.
- Test code deserves the same care as production code. Give each test a behavioural name and diagnostic assertions. Keep the scenario's source and the implementation in separate commits. Never weaken an assertion to get a passing build.
- Follow the ownership and review rules in the engineering requirements. Record architectural decisions under `documentation/decisions/`. Include the passing checks, a demonstration and any outstanding verification in the handover.
