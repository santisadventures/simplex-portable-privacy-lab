# Test Plan (MVP)

## Functional
- Pairing between SESSION_A and SESSION_B.
- Send/receive while both online.
- Offline send then delayed receive after reconnect.

## Reliability
- Repeated startup/shutdown cycles with state persistence.
- Recovery after interrupted session.

## Security-Oriented Checks
- Password failure handling.
- Backup DB integrity checks.
- Message lifecycle behavior against TTL expectations.
