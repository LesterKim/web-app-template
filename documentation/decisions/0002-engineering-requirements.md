# 0002. Apply the engineering requirements to the existing template

## Context

The greeting list is the template's only web use case. It already has separate entities, ports, an interactor, a presenter and an Askama page. The original PostgreSQL adapter always returned an error. The original pipeline tested two crates and loaded sample evaluation fixtures. The repository has existing Cargo package names, asset URLs and Terraform resource addresses that downstream projects may use.

## Decision

Use the greeting list as the first tracer bullet. Verify the visitor's outcomes in process, exercise the deployment over HTTP and inspect the emitted span. Use the same package graph to enforce the dependency rule. Keep the existing crate paths and public entry points for downstream users. Apply the spelling rules to new code and make compatibility exceptions explicit.

Maintain the architecture rules, shared ports, initial greeting migration, quality baselines and delivery pipeline as steward-owned files. This adoption introduces their checks together so that a checkout can exercise the slice. Keep the source decision and feature scenarios in a separate commit from the implementation.

Keep the product-neutral template free of invented financial rules, identities, AI decisions and evaluation scores. Introduce the corresponding controls in the first product slice that needs them. The evaluation fixture loader remains a manual example.

## Verification

The commit stage exercises the crate dependency rules, acceptance scenarios, trace assertions and project quality checks. Deployment acceptance exercises the built image with PostgreSQL and the Collector. The repository plan records the controls that require an owner's service configuration or a future product behaviour.
