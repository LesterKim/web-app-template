# 0001. Reading greetings

## Context

The template's existing landing page, presenter, use-case test and error response establish the behaviour of its sample. This record gives those behaviours a stable source for executable specifications.

## Decision

A visitor can read the stored greetings. Each greeting in the list retains its identifier and message. When there are no greetings, the visitor sees an empty list with the message “No greetings yet.” When storage is unavailable, the request fails and the visitor receives a generic error.

Each request records the outcome of listing greetings. A successful request records the number returned, including zero. An unsuccessful request records failure. Greeting text, connection strings and storage diagnostics stay out of the trace and error response.
