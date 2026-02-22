# Technical Roadmap

## v1.1 (Stability + Safety)
- Improve message synchronization consistency.
- Strengthen state backup/restore semantics.
- Reduce noisy transport artifacts in UI logs.
- Harden graceful shutdown and crash-recovery behavior.

## v1.2 (Architecture Separation)
- Split runtime into explicit modules:
  - transport orchestration
  - message domain logic
  - local secure-state manager
- Introduce structured logging controls with privacy-safe defaults.
- Define clean interfaces for transport adapters.

## v1.3 (Cross-Platform Packaging)
- macOS: notarization/signing-friendly packaging pipeline.
- Windows: portable executable flow with Winsock-compatible transport wrapper and host-device handling strategy.
- Linux: POSIX-native portability path and optional host device integration patterns.

## v1.4 (Cryptographic Layer Evolution)
- Formalize app-layer key lifecycle model.
- Add verifiable peer identity confirmation workflow.
- Improve replay/downgrade defenses at protocol boundary.
- Define stronger disappearing-message semantics with persisted deletion queues.

## v1.5 (Protocol Research Track)
- Evaluate migration path to a Rust-first modular protocol core.
- Consider Go prototype for interoperability experiments.
- Publish ADRs and threat-model deltas per release.

## Long-Term Vision
A rigorous, open privacy communications lab with reproducible experiments, auditable architecture, and security-first engineering documentation useful for both practitioners and recruiters.
