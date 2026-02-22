# Architecture Overview

## Runtime Architecture
```
+----------------------+       +------------------------+
| USB Mount            |       | Host Runtime (Temp)    |
|----------------------|       |------------------------|
| config/state         |<----->| runtime DB/cache       |
| backup DB artifacts  |       | simplex process        |
| launcher + binary    |       | polling + formatting   |
+----------------------+       +------------------------+
```

## Lifecycle
1. Launch from USB.
2. Password unlock and state load.
3. Runtime bootstrap in temp directory.
4. Message send/receive over transport substrate.
5. Sync runtime state back to USB on clean exit.

## Clear Boundaries
- `core`: orchestration and lifecycle controls.
- `network`: transport assumptions and failure handling.
- `crypto`: security strategy and key lifecycle direction.
