# SimpleX USB Portable (WIP)

Estado actual (probado en esta Mac):

1. Toolchain Rust instalado y funcionando.
2. Proyecto base creado en Rust.
3. Auth local por password con Argon2id:
- `init <usb_root> <usb_label> <password>`
- `unlock <usb_root> <password>`
- contador de intentos fallidos persistente.
- wipe al 5to intento (bloqueado por seguridad salvo `SECURECHAT_ALLOW_WIPE=1`).
4. Integracion minima con SimpleX CLI:
- comando `simplex-check <simplex_bin>`.
- validado con `simplex-chat v6.4.8.0`.
5. Validacion de SimpleX por Tor SOCKS en runtime temporal.

## Comandos de prueba

```bash
cd "/Users/santiago/Library/Mobile Documents/com~apple~CloudDocs/santisjoystickcoding/simplex_usb_portable"
export PATH="/opt/homebrew/opt/rustup/bin:$PATH:$HOME/.cargo/bin"

# Build
cargo build

# Probar auth en carpeta temporal (seguro)
TMP_USB="$(mktemp -d /tmp/usb_a_test.XXXXXX)"
cargo run -- init "$TMP_USB" SESSION_A PasswordA
cargo run -- unlock "$TMP_USB" PasswordA

# Verificar SimpleX CLI
cargo run -- simplex-check ~/.local/bin/simplex-chat
```

## Siguiente bloque

- Integrar wrapper de comandos SimpleX en Rust (connect/accept/send/pull).
- Guardar DB de SimpleX en carpeta cifrada del USB.
- Preparar launcher portable para macOS/Windows/Linux.
