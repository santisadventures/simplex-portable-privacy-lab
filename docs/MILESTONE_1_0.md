# Milestone v1.0 Baseline

## Purpose
Provide an auditable baseline that demonstrates practical portability and messaging behavior before deeper protocol hardening.

## Measurable deliverables
- USB-launched runtime on macOS.
- Password-gated unlock behavior.
- Fixed-pair messaging between `SESSION_A` and `SESSION_B`.
- Online send/receive behavior.
- Offline queue receive after reconnect.
- Runtime state sync-back to USB backup on clean shutdown.

## Known limitations
- Polling-based receive model.
- Best-effort deletion workflow.
- App-layer cryptographic lifecycle not yet fully owned.
- Endpoint compromise remains high-impact.

## Why this milestone matters
v1.0 proves feasibility of the portable architecture and creates a stable reference point for evaluating future security, crypto, and cross-platform improvements.

## Next research directions
- Formalize cryptographic lifecycle.
- Improve transport abstraction and event handling.
- Expand cross-platform packaging and operational hardening.
