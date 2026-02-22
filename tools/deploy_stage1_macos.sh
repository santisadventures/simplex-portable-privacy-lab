#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BIN="$ROOT_DIR/target/release/simplex_usb_portable"

USB_A="${USB_A_MOUNT:-/Volumes/SESSION_A}"
USB_B="${USB_B_MOUNT:-/Volumes/SESSION_B}"
PASS_A="${USB_A_PASSWORD:-PasswordA}"
PASS_B="${USB_B_PASSWORD:-PasswordB}"

if [[ ! -x "$BIN" ]]; then
  echo "Build release binary first:"
  echo "  cargo build --release"
  exit 1
fi

if [[ ! -d "$USB_A" || ! -d "$USB_B" ]]; then
  echo "Missing mounted USBs."
  echo "Expected:"
  echo "  $USB_A"
  echo "  $USB_B"
  exit 1
fi

cp -f "$BIN" "$USB_A/Chat macOS"
cp -f "$BIN" "$USB_B/Chat macOS"
mkdir -p "$USB_A/.securechat/bin" "$USB_B/.securechat/bin"
cp -f "$BIN" "$USB_A/.securechat/bin/chat_macos.bin"
cp -f "$BIN" "$USB_B/.securechat/bin/chat_macos.bin"
chmod +x "$USB_A/.securechat/bin/chat_macos.bin" "$USB_B/.securechat/bin/chat_macos.bin"

# Bundle simplex-chat for "no install" on macOS (same-arch).
SIMPLEX_SRC="${SIMPLEX_BIN:-$HOME/.local/bin/simplex-chat}"
if [[ -x "$SIMPLEX_SRC" ]]; then
  mkdir -p "$USB_A/.securechat/runtime" "$USB_B/.securechat/runtime"
  cp -f "$SIMPLEX_SRC" "$USB_A/.securechat/runtime/simplex-chat"
  cp -f "$SIMPLEX_SRC" "$USB_B/.securechat/runtime/simplex-chat"
  chmod +x "$USB_A/.securechat/runtime/simplex-chat" "$USB_B/.securechat/runtime/simplex-chat"
else
  echo "WARN: simplex-chat not found at $SIMPLEX_SRC (macOS stage will require simplex-chat installed)."
fi

cat > "$USB_A/Chat macOS" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
SRC="$ROOT/.securechat/bin/chat_macos.bin"
if [[ ! -x "$SRC" ]]; then
  echo "Missing binary: $SRC"
  exit 1
fi
RUN_DIR="$(mktemp -d /tmp/securechat-macos.XXXXXX)"
trap 'rm -rf "$RUN_DIR"' EXIT
cp "$SRC" "$RUN_DIR/chat_macos.bin"
chmod +x "$RUN_DIR/chat_macos.bin"
export SECURECHAT_USB_ROOT="$ROOT"
exec "$RUN_DIR/chat_macos.bin"
SH

cat > "$USB_B/Chat macOS" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
SRC="$ROOT/.securechat/bin/chat_macos.bin"
if [[ ! -x "$SRC" ]]; then
  echo "Missing binary: $SRC"
  exit 1
fi
RUN_DIR="$(mktemp -d /tmp/securechat-macos.XXXXXX)"
trap 'rm -rf "$RUN_DIR"' EXIT
cp "$SRC" "$RUN_DIR/chat_macos.bin"
chmod +x "$RUN_DIR/chat_macos.bin"
export SECURECHAT_USB_ROOT="$ROOT"
exec "$RUN_DIR/chat_macos.bin"
SH

chmod +x "$USB_A/Chat macOS" "$USB_B/Chat macOS"

"$BIN" init "$USB_A" "SESSION_A" "$PASS_A"
"$BIN" init "$USB_B" "SESSION_B" "$PASS_B"

cat > "$USB_A/MANUAL_STAGE1.txt" <<'TXT'
ETAPA 1 (MAC)

1) Abrir: Chat macOS
2) Ingresar password del USB
3) Esperar sincronizacion automatica (cada 3 segundos)
4) Escribir tu mensaje y Enter (el destino es fijo)

Passwords actuales:
- SESSION_A: PasswordA
- SESSION_B: PasswordB

Uso:
- SESSION_A habla con SESSION_B
- SESSION_B habla con SESSION_A
- Comandos: /sync, /help, /quit
- Salir: /quit (recomendado) o Ctrl+C
- Borrado: los mensajes que se muestran (leidos) se intentan borrar luego de 15 minutos.
TXT

cat > "$USB_B/MANUAL_STAGE1.txt" <<'TXT'
ETAPA 1 (MAC)

1) Abrir: Chat macOS
2) Ingresar password del USB
3) Esperar sincronizacion automatica (cada 3 segundos)
4) Escribir tu mensaje y Enter (el destino es fijo)

Passwords actuales:
- SESSION_A: PasswordA
- SESSION_B: PasswordB

Uso:
- SESSION_A habla con SESSION_B
- SESSION_B habla con SESSION_A
- Comandos: /sync, /help, /quit
- Salir: /quit (recomendado) o Ctrl+C
- Borrado: los mensajes que se muestran (leidos) se intentan borrar luego de 15 minutos.
TXT

echo "Stage 1 deployed:"
echo "- $USB_A/Chat macOS"
echo "- $USB_B/Chat macOS"
