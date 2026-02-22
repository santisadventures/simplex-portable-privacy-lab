#!/usr/bin/env bash
set -euo pipefail

USB_A="${USB_A_MOUNT:-/Volumes/SESSION_A}"
USB_B="${USB_B_MOUNT:-/Volumes/SESSION_B}"
SIMPLEX_BIN="${SIMPLEX_BIN:-$HOME/.local/bin/simplex-chat}"

if [[ ! -d "$USB_A" || ! -d "$USB_B" ]]; then
  echo "Both USB mounts are required:"
  echo "  $USB_A"
  echo "  $USB_B"
  exit 1
fi

if [[ ! -x "$SIMPLEX_BIN" ]]; then
  echo "SimpleX binary not found: $SIMPLEX_BIN"
  exit 1
fi

BACKUP_A="$USB_A/.securechat/simplex_backup"
BACKUP_B="$USB_B/.securechat/simplex_backup"
mkdir -p "$BACKUP_A" "$BACKUP_B"

RUNTIME_ROOT="$(mktemp -d /tmp/securechat-pair.XXXXXX)"
RUNTIME_A="$RUNTIME_ROOT/A"
RUNTIME_B="$RUNTIME_ROOT/B"
mkdir -p "$RUNTIME_A" "$RUNTIME_B"
trap 'rm -rf "$RUNTIME_ROOT"' EXIT

copy_set() {
  local src_dir="$1"
  local dst_dir="$2"
  for f in simplex_v1_chat.db simplex_v1_agent.db simplex_v1_chat.db-wal simplex_v1_chat.db-shm simplex_v1_agent.db-wal simplex_v1_agent.db-shm simplex_v1_chat.db-journal simplex_v1_agent.db-journal; do
    if [[ -f "$src_dir/$f" ]]; then
      # -X: do not copy extended attributes (fixes exFAT/xattr issues on macOS)
      cp -X -f "$src_dir/$f" "$dst_dir/$f"
    fi
  done
}

run_sx() {
  local db_prefix="$1"
  local display="$2"
  local cmd="$3"
  local wait="${4:-8}"
  "$SIMPLEX_BIN" -d "$db_prefix" -y --create-bot-display-name "$display" -e "$cmd" -t "$wait"
}

DB_A="$RUNTIME_A/simplex_v1"
DB_B="$RUNTIME_B/simplex_v1"

echo "Creating invitation from SESSION_A..."
OUT_A="$(run_sx "$DB_A" "SESSION_A" "/connect" 10)"
INVITE="$(printf '%s\n' "$OUT_A" | rg -o 'https://simplex\.chat/invitation#\S+' | head -n 1 || true)"
if [[ -z "$INVITE" ]]; then
  echo "Could not extract invitation link from SESSION_A output."
  echo "$OUT_A"
  exit 1
fi

echo "Accepting invitation in SESSION_B..."
run_sx "$DB_B" "SESSION_B" "/connect $INVITE" 12 >/dev/null

echo "Finalizing handshake..."
for _ in 1 2 3 4 5 6 7 8 9 10; do
  run_sx "$DB_A" "SESSION_A" "/tail" 6 >/dev/null || true
  run_sx "$DB_B" "SESSION_B" "/tail" 6 >/dev/null || true
  sleep 1
done

echo "Verifying contacts..."
if ! command -v sqlite3 >/dev/null 2>&1; then
  echo "sqlite3 is required for verification"
  exit 1
fi
SQL_A="$(sqlite3 "$RUNTIME_A/simplex_v1_chat.db" "select local_display_name from contacts order by contact_id;")"
SQL_B="$(sqlite3 "$RUNTIME_B/simplex_v1_chat.db" "select local_display_name from contacts order by contact_id;")"
if [[ "$SQL_A" != *"SESSION_B"* || "$SQL_B" != *"SESSION_A"* ]]; then
  echo "Pairing verification failed (sqlite)."
  echo "--- SESSION_A contacts (sqlite) ---"
  echo "$SQL_A"
  echo "--- SESSION_B contacts (sqlite) ---"
  echo "$SQL_B"
  exit 1
fi

# Replace backups atomically-ish: wipe dir contents then copy fresh DB files.
rm -f "$BACKUP_A"/* "$BACKUP_B"/* 2>/dev/null || true
copy_set "$RUNTIME_A" "$BACKUP_A"
copy_set "$RUNTIME_B" "$BACKUP_B"

echo "Pairing completed:"
echo "- SESSION_A can message SESSION_B"
echo "- SESSION_B can message SESSION_A"
