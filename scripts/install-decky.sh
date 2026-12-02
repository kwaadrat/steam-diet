#!/usr/bin/env bash
set -euo pipefail

PLUGIN_DIR="${HOME}/homebrew/plugins/steam-diet"
REPO="kwaadrat/steam-diet"
TMP_ZIP="$(mktemp /tmp/steam-diet-decky.XXXXXX.zip)"
trap 'rm -f "$TMP_ZIP"' EXIT

echo "[steam-diet] Fetching latest Decky plugin release..."
TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
if [ -z "$TAG" ]; then
  echo "[steam-diet] Failed to resolve latest release tag (is the repo public?)." >&2
  exit 1
fi

URL="https://github.com/${REPO}/releases/download/${TAG}/steam-diet-${TAG}-decky.zip"
echo "[steam-diet] Downloading ${URL}..."
curl -fsSL "$URL" -o "$TMP_ZIP"

sudo mkdir -p "$PLUGIN_DIR"
sudo unzip -oq "$TMP_ZIP" -d "$PLUGIN_DIR"
sudo chmod +x "${PLUGIN_DIR}/bin/steam-diet"

echo "[steam-diet] Installed to ${PLUGIN_DIR}."
if systemctl is-active --quiet plugin_loader 2>/dev/null; then
  echo "[steam-diet] Restarting plugin_loader..."
  sudo systemctl restart plugin_loader
fi
echo "[steam-diet] Done! Open the (...) Quick Access Menu -> Decky -> Steam Diet."
