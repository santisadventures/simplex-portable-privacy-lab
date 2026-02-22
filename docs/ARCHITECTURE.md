# Architecture Notes

## Runtime Pattern
- Portable launcher boots from USB mount.
- Binary can be copied to temporary host directory for execution reliability.
- Local runtime DB staged in temp path, then synchronized back to USB backup.

## Design Rationale
- Reduce dependence on fixed host setup.
- Preserve user identity continuity between machines.
- Keep operator-controlled infrastructure requirements minimal.
