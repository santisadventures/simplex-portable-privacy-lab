# Simplex Privacy Protocol: Portable Peer-to-Peer Communication Without Intermediaries

**Privacy-First Peer-to-Peer Communication Protocol Research Lab**

An open-source experimental lab for security engineers and distributed-systems practitioners researching portable, privacy-oriented communication architectures.

## Executive Summary
Most messaging ecosystems optimize usability and scale, but they often centralize metadata visibility and operational trust. This project explores a different engineering hypothesis: **portable communication identities and runtime state anchored to removable storage**, with transport handled by public privacy-oriented infrastructure.

This repository packages a validated MVP and presents it as a professional research lab for cybersecurity, networking, and distributed systems interviews.

## Vision and Motivation
We are building a practical research environment to study:
- metadata exposure minimization,
- host-independence through portable execution,
- communication continuity across heterogeneous machines and networks,
- operational privacy trade-offs under real threat models.

## Problem It Addresses
- Dependency on fixed host installations and centralized service operators.
- Persistent endpoint traces when moving across devices.
- Weakly documented threat assumptions in many practical prototypes.

## Scope and Positioning
This project is a **research and architecture lab**, not a production messenger and not an evasion toolkit.

It is intentionally transparent, testable, and iterative.

## Current State (Milestone 1.0)
What works today:
- USB-portable macOS launcher (`Chat macOS`).
- Password-gated unlock path (Argon2-based verification in local state).
- Fixed peer mapping (`SESSION_A` <-> `SESSION_B`).
- Messaging over public SimpleX infrastructure.
- Offline queue behavior provided by SimpleX network.
- Runtime state synchronization from temp runtime back to USB backup.

What is not complete:
- Formal cryptographic proof and formal protocol spec.
- Full multi-platform native packaging parity.
- Advanced anti-traffic-analysis defenses.

## Architectural Overview
```
+----------------------------+        +----------------------------+
| USB Node A (SESSION_A)     |        | USB Node B (SESSION_B)     |
|----------------------------|        |----------------------------|
| Chat launcher              |        | Chat launcher              |
| Rust runtime orchestration |        | Rust runtime orchestration |
| Local identity/state cache |        | Local identity/state cache |
| SimpleX CLI transport      |<-----> | SimpleX CLI transport      |
+----------------------------+        +----------------------------+
               Public privacy-oriented communication infrastructure
```

## Communication Model
1. User unlocks USB runtime.
2. Runtime initializes communication process and state.
3. Messages are delivered through SimpleX network.
4. If recipient is offline, messages are queued by infrastructure and delivered on reconnect.
5. Runtime persists synchronized state back to USB on clean exit.

## Cryptographic Considerations
Current:
- USB password verification with Argon2 hash check.
- Encrypted message transport and queueing semantics delegated to SimpleX.

Research direction:
- Explicit E2EE lifecycle ownership at app layer.
- Forward secrecy and secure key exchange workflow documentation.
- Peer identity verification UX to reduce MITM risk.
- Replay and downgrade-resistance controls.

## Threat Model
Detailed file: [`threat_model/THREAT_MODEL.md`](/Users/santiago/Library/Mobile%20Documents/com~apple~CloudDocs/santisjoystickcoding/simplex-portable-privacy-lab/threat_model/THREAT_MODEL.md)

Primary risks analyzed:
- Metadata leakage and timing correlation.
- Traffic analysis.
- Endpoint compromise (keylogger/malware on host).
- USB physical compromise.
- Key management and identity continuity failures.
- Replay attacks and downgrade attacks.

## Security Limitations (Current)
- Experimental lab status; not production hardening level.
- Host trust is the largest practical risk.
- Message deletion semantics are best-effort in current generation.
- Full forensic trace elimination cannot be guaranteed.

## Comparison Context (Conceptual)
This project is not a replacement claim for mature ecosystems; it is a research lens.

- **Signal**: mature security-focused consumer messaging.
- **Briar**: resilient communication model for constrained/adversarial contexts.
- **Session**: privacy-first design focused on metadata minimization.
- **Tor ecosystem**: anonymity routing and censorship resistance primitives.

This lab focuses on **portable identity/runtime architecture + threat-model transparency**.

## Ethical and Legal Disclaimer
This repository does **not** promote illegal activity, harassment, or abuse.

It is intended for lawful research, education, and defensive privacy engineering.

See:
- [`DISCLAIMER.md`](/Users/santiago/Library/Mobile%20Documents/com~apple~CloudDocs/santisjoystickcoding/simplex-portable-privacy-lab/DISCLAIMER.md)
- [`SECURITY.md`](/Users/santiago/Library/Mobile%20Documents/com~apple~CloudDocs/santisjoystickcoding/simplex-portable-privacy-lab/SECURITY.md)

## Repository Layout
```
.
├── core/          # runtime architecture boundaries
├── network/       # transport/network model docs
├── crypto/        # crypto strategy and key-management notes
├── docs/          # architecture and milestone notes
├── threat_model/  # adversary model and risk analysis
├── tests/         # test strategy
├── scripts/       # future automation scripts
├── src/           # current Rust implementation
├── tools/         # deploy/pair scripts
└── README.md
```

## Build and Run
```bash
cargo build --release

./tools/deploy_stage1_macos.sh
./tools/pair_usbs_simplex.sh

/Volumes/SESSION_A/Chat\ macOS
/Volumes/SESSION_B/Chat\ macOS
```

## Roadmap
See [`ROADMAP.md`](/Users/santiago/Library/Mobile%20Documents/com~apple~CloudDocs/santisjoystickcoding/simplex-portable-privacy-lab/ROADMAP.md).

## Recruiting Relevance
This lab demonstrates practical engineering value for:
- Security Analyst
- Network Engineer
- SOC / Detection workflows
- Threat Research
- Distributed Systems and Platform Security roles

## Milestone Documentation
This repository documents milestone `v1.0` as the baseline and is designed for iterative architecture upgrades with auditable changes.

## License
MIT (see [`LICENSE`](/Users/santiago/Library/Mobile%20Documents/com~apple~CloudDocs/santisjoystickcoding/simplex-portable-privacy-lab/LICENSE)).
