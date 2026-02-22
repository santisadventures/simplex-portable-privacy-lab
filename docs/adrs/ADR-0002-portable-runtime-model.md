# ADR-0002: USB-Anchored Portable Runtime State

## Status
Accepted

## Context
A central research hypothesis is that privacy tooling should reduce dependency on host installation and preserve identity continuity across devices.

## Decision
Keep logical identity/state backups on USB and run temporary runtime state on host temp directories, syncing back on clean exit.

## Consequences
Pros:
- Portable operation across machines.
- Reduced permanent host installation footprint.

Cons:
- Host compromise still breaks confidentiality.
- Abrupt termination can impact state consistency.
