#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 EXTENSION_ID" >&2
  exit 2
fi

EXT_ID="$1"

if [[ ! "$EXT_ID" =~ ^[a-p]{32}$ ]]; then
  echo "Erreur : l'ID doit contenir 32 lettres de a à p." >&2
  exit 2
fi

LAUNCHER="$HOME/.var/app/org.ecosia.Browser/config/context-speak/launch-host"
NATIVE_DIR="$HOME/.var/app/org.ecosia.Browser/config/EcosiaBrowser/NativeMessagingHosts"
MANIFEST="$NATIVE_DIR/org.context_speak.host.json"

if [[ ! -x "$LAUNCHER" ]]; then
  echo "Erreur : lanceur absent ou non exécutable : $LAUNCHER" >&2
  echo "Crée d'abord le lanceur Native Messaging." >&2
  exit 1
fi

mkdir -p "$NATIVE_DIR"

cat > "$MANIFEST" <<MANIFEST_EOF
{
  "name": "org.context_speak.host",
  "description": "Local speech host for Context Speak",
  "path": "$LAUNCHER",
  "type": "stdio",
  "allowed_origins": [
    "chrome-extension://$EXT_ID/"
  ]
}
MANIFEST_EOF

echo "Manifeste créé : $MANIFEST"
