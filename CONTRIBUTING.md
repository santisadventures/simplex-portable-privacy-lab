# Contributing Guidelines

Thank you for contributing to Simplex Privacy Protocol Research Lab.

## Project Nature
This repository is an experimental privacy/security research project. Contributions should prioritize technical clarity, threat-model honesty, and reproducibility over feature volume.

## How to Contribute
1. Open an issue describing the problem, threat impact, and expected outcome.
2. Propose a minimal, testable change.
3. Include documentation updates in the same PR.
4. Reference threat-model implications for any protocol/runtime change.

## Development Setup
```bash
cargo build --release
```

Optional local workflow:
```bash
./tools/deploy_stage1_macos.sh
./tools/pair_usbs_simplex.sh
```

## Pull Request Checklist
- [ ] Scope is clear and minimal.
- [ ] README/docs updated if behavior changes.
- [ ] Threat model impact documented.
- [ ] No overclaimed security guarantees.
- [ ] Commit messages follow `feat:`, `docs:`, `refactor:`, `chore:`.

## Security-Sensitive Changes
For crypto/identity/transport changes:
- Include assumptions and failure modes.
- Include downgrade/replay considerations.
- Add migration/backward-compatibility notes.

## Reporting Security Issues
Do not disclose exploitable details publicly before maintainers can triage. See `SECURITY.md`.
