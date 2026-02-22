# Cryptographic Strategy (Research Direction)

## Scope
This document describes target cryptographic posture, current delegation boundaries, and future milestones.

## Current State
- Local USB unlock gate uses Argon2 password verification.
- End-to-end message protection is currently delegated to SimpleX transport stack.
- This repository does not yet implement an independent, formally specified E2EE protocol layer.

## Target State
1. Defined E2EE lifecycle owned at application layer.
2. Forward secrecy and post-compromise recovery goals documented per session model.
3. Secure key exchange with authenticated peer verification workflow.
4. Replay resistance with message counters/nonces and strict acceptance windows.
5. Downgrade resistance through signed/hashed capability negotiation.

## Key Management Model (Planned)
- Identity keys: long-lived, hardware/secure storage preferred when available.
- Session keys: ephemeral, rotated on bounded intervals and/or event triggers.
- Revocation: peer-visible invalidation and re-establishment workflow.

## Peer Identity Verification (Planned)
- Out-of-band verification (QR/fingerprint phrase) for first trust binding.
- Trust-on-first-use only as optional bootstrap mode.
- Explicit mismatch handling with hard-fail option.

## Security Boundaries
- Host endpoint compromise remains critical-risk regardless of transport privacy.
- Cryptography does not solve unsafe endpoint operation.
