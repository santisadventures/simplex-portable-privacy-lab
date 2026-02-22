# Technical Roadmap

## v1.1 - Stability and Documentation Hardening
Deliverables:
- Clear architecture and communication-model documentation.
- Expanded threat model and legal/ethical boundaries.
- Improved runtime message/UX consistency.

Acceptance criteria:
- Reproducible build and run path documented.
- Security limitations explicitly mapped.

## v1.2 - Modular Runtime Abstractions
Deliverables:
- `core` orchestration boundaries codified.
- `transport` adapter boundary defined.
- `storage` adapter boundary defined.

Acceptance criteria:
- Runtime can swap transport implementation behind adapter interface.
- State handling logic isolated from transport execution logic.

## v1.3 - Cross-Platform Packaging Foundation
Deliverables:
- macOS packaging hardening.
- Windows portable packaging path and host-compatibility notes.
- Linux portable packaging path and host-compatibility notes.

Acceptance criteria:
- Documented bootstrap workflow for each OS family.
- Cross-platform execution assumptions explicitly listed.

## v1.4 - Cryptographic Lifecycle Ownership
Deliverables:
- Formal app-layer E2EE lifecycle design draft.
- Secure key exchange workflow design.
- Peer identity verification procedure.
- Replay/downgrade mitigation model.

Acceptance criteria:
- Threat model mapped to explicit cryptographic controls.
- Failure modes and residual risk documented per control.

## v1.5 - Research Protocol Track
Deliverables:
- Protocol envelope/versioning draft.
- ADR updates for transport and key management decisions.
- Optional alternative runtime/protocol experiments.

Acceptance criteria:
- Versioned protocol assumptions.
- Repeatable experiment definitions for reviewers.

## Long-term direction
A transparent, technically credible privacy communications research lab with auditable security assumptions, reproducible experiments, and cross-platform systems engineering maturity.
