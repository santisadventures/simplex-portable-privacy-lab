# Threat Model (Research Draft)

## Assets
- Message confidentiality
- Identity material and local state databases
- Contact mappings and communication metadata
- USB-resident configuration and backup artifacts

## Trust Boundaries
1. Host operating system (untrusted by default in high-risk model)
2. USB storage medium (physically exposable)
3. Public network transport
4. Third-party infrastructure dependencies

## Adversaries
- Passive network observer
- Active network manipulator
- Malicious host with malware/keylogger
- Physical attacker with temporary USB access
- Insider with endpoint access

## Threats
### Metadata Leakage
Even with encrypted content, message timing, frequency, and endpoint behavior may leak patterns.

### Traffic Analysis
A persistent adversary may correlate activity windows between peers.

### Endpoint Compromise
Compromised host can capture plaintext at input/output boundaries.

### Key Management Failures
Weak operational handling can undermine cryptographic protections.

### Physical USB Compromise
Stolen or cloned USB media may expose state if protections fail.

### Replay Attacks
Old packets/messages may be replayed to cause confusion unless constrained by protocol semantics.

### Downgrade Attacks
Adversary may force weaker operational mode if negotiation is not authenticated.

## Current Mitigation Posture
- Password-gated local unlock flow
- Transport-level encrypted messaging path via SimpleX substrate
- Operationally portable runtime reducing persistent host installation footprint

## Known Gaps
- No formal anti-replay proof at app layer
- Limited endpoint hardening against host compromise
- Best-effort disappearing-message semantics
- Limited peer verification UX

## Future Mitigation Priorities
- Stronger identity verification primitives
- Persisted deletion task model
- Protocol-level event integrity checks
- Improved endpoint hygiene guidance and telemetry minimization
