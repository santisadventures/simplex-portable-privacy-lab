# ADR-0001: Use SimpleX as Initial Transport Substrate

## Status
Accepted

## Context
The project needs a public, privacy-oriented message transport to validate portable identity/runtime architecture without operating custom relay infrastructure.

## Decision
Use SimpleX CLI as transport substrate for milestone v1.x.

## Consequences
Pros:
- Fast validation of online/offline messaging behavior.
- Lower infrastructure burden for research iterations.

Cons:
- Runtime coupling to CLI output behavior.
- Security properties partially delegated to external transport implementation.
