# Communication Model and Protocol Assumptions

## Message Flow (Current MVP)
```
Sender USB      Local Runtime      SimpleX Infra      Receiver Runtime      Receiver USB
   |                 |                  |                    |                  |
   | unlock          |                  |                    |                  |
   |---------------->|                  |                    |                  |
   | send message    |----------------->| queued/delivered   |                  |
   |                 |                  |------------------->| display message  |
   |                 |                  |                    | sync state       |
   |                 |                  |                    |----------------->|
```

## Assumptions
- Both peers have valid paired identities.
- Underlying infrastructure availability is outside local control.
- Host OS may retain unavoidable artifacts outside app control.

## Limitations
- Polling-based receive path (not event-stream API yet).
- Best-effort deletion semantics.
- No formal application-layer anti-replay contract in current MVP.

## Planned Evolution
- Event-driven transport adapter.
- Clear protocol envelope format and versioning.
- Stronger identity verification and key lifecycle ownership.
