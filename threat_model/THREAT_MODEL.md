# Threat Model (Detailed Research Draft)

## Security objective
Provide an honest model of what this architecture can and cannot protect in its current milestone state.

## Assets
- Message confidentiality and integrity.
- Local identity state and paired-contact metadata.
- USB-stored backup artifacts (DB, config, auth state).
- Communication timing and behavior patterns.

## Trust boundaries
1. Host operating system and user session.
2. USB storage medium (physical access boundary).
3. Public network path and transport substrate.
4. External infrastructure dependencies and availability.

## Adversaries
- Passive network observer.
- Active network manipulator.
- Malicious endpoint malware (keylogger/memory scraper).
- Opportunistic physical attacker with USB access.
- Targeted attacker attempting correlation and behavioral profiling.

## Attack classes and analysis
### 1) Metadata leakage
Risk: timing, frequency, peer activity windows, and usage habits can be inferred despite encrypted content.
Current posture: limited; architecture does not claim metadata invisibility.

### 2) Traffic analysis
Risk: long-term observer correlates online windows and message bursts between peers.
Current posture: no formal anti-correlation layer at app boundary.

### 3) Endpoint compromise
Risk: compromised host captures plaintext before encryption/after decryption.
Current posture: high residual risk; cryptography cannot compensate for hostile endpoint.

### 4) Key management risk
Risk: weak identity lifecycle, accidental reuse, poor revocation, or operator mistakes reduce trust guarantees.
Current posture: app-layer key lifecycle strategy still evolving.

### 5) Replay attacks
Risk: old messages/events reintroduced to cause confusion or logic abuse.
Current posture: no explicit formal replay contract owned by app layer.

### 6) Downgrade attacks
Risk: attacker influences peers into weaker mode/capabilities if negotiation lacks strong binding.
Current posture: no dedicated downgrade-resistance design in MVP.

### 7) Physical storage compromise
Risk: stolen/cloned USB exposes local state or artifacts.
Current posture: password gate exists, but not equivalent to hardware-backed tamper resistance.

### 8) State consistency failure
Risk: abrupt process termination causes runtime/backup divergence and undefined behavior.
Current posture: best-effort sync on clean exit; crash consistency requires hardening.

## Existing controls (MVP)
- Argon2 password verification for unlock gate.
- Runtime staging strategy that avoids writing active DB directly on exFAT.
- Public privacy-oriented transport substrate for message delivery.
- Explicit project documentation of limitations and non-goals.

## Residual risk summary
High residual risk remains for endpoint compromise and metadata correlation; medium risk remains for state consistency and key lifecycle immaturity.

## Non-goals (important)
- This project does not claim strong anonymity guarantees.
- This project does not claim nation-state traffic-analysis resistance.
- This project is not a production-certified secure messenger.

## Mitigation roadmap priorities
1. App-layer cryptographic lifecycle specification.
2. Peer identity verification workflow.
3. Replay/downgrade countermeasures with explicit protocol semantics.
4. Crash-safe state persistence and recovery guarantees.
5. Event-driven transport layer and auditable message lifecycle tracking.
