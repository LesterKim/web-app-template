# 0003. Make greetings and their boundaries visible

## Context

Robert C. Martin's *Clean Code*, second edition, discusses vocabulary in chapter 4, pp. 72–84, visible use cases in chapter 24, p. 450, and the dependency rule and data flow in chapter 27, pp. 476–480. The former top-level names `core`, `datastore` and `apps` identified technologies and layers. Finding the example behaviour required opening their contents.

## Decision

Supersede the path-retention part of decision 0002. Place the greeting entity, List Greetings use case and interface adapters under `greetings/`. Keep the HTTP framework, templates and executable wiring under `frameworks_and_drivers/web/`. Cargo packages make the dependency direction checkable. This directory layout is the template's interpretation of Martin's principles.

Use the names input boundary, interactor, gateway, output data, output boundary, presenter and view model for their respective roles. The gateway converts a stored greeting into an identifier and message. The interactor passes these plain values through the output boundary, and the presenter prepares them for the view. Keep the existing web executable name, HTTP route, asset URLs and configuration variables.

## Verification

Run the repository dependency check, source-backed greeting scenarios and HTTP delivery checks after any move. A programmer starting from the workspace root should be able to locate the list-greetings behaviour without knowing which web framework or database runs it.
