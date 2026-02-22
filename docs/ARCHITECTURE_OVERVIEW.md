# Architecture and Communication Overview

## System view
```
[USB Storage] --(launch + local state)--> [Portable Runtime] --(transport adapter)--> [SimpleX Infrastructure]
       ^                                                                               |
       |-------------------------(sync-back on clean exit)-----------------------------|
```

## Primary flow examples
### Online flow
1. Unlock USB runtime.
2. Runtime boots transport process.
3. Message sent and received in near-real-time.
4. Runtime syncs state to USB on exit.

### Offline flow
1. Sender transmits while receiver is offline.
2. Infrastructure queues delivery.
3. Receiver reconnects and pulls pending messages.
4. Receiver state persisted back to USB.

## Protocol assumptions (current)
- Pairing already established.
- Infrastructure availability not controlled by operator.
- Host endpoint is not trusted by default.

## Architectural limitations
- CLI-coupled transport behavior.
- No formal application message schema/versioning yet.
- Best-effort deletion semantics.
