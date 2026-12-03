#!/usr/bin/env bash
set -euo pipefail

PLUGIN_DIR="${HOME}/homebrew/plugins/steam-diet"
REPO="kwaadrat/steam-diet"
TAG="${1:-v0.1.6}"
ASSET="steam-diet-${TAG}-decky.zip"
TMP_DIR="$(mktemp -d /tmp/steam-diet-decky.XXXXXX)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "[steam-diet] Downloading ${TAG} and SHA256SUMS.txt..."
curl -fsSL "https://github.com/${REPO}/releases/download/${TAG}/${ASSET}" -o "${TMP_DIR}/${ASSET}"
curl -fsSL "https://github.com/${REPO}/releases/download/${TAG}/SHA256SUMS.txt" -o "${TMP_DIR}/SHA256SUMS.txt"

echo "[steam-diet] Verifying SHA256 checksum..."
(cd "$TMP_DIR" && grep " ${ASSET}$" SHA256SUMS.txt | sha256sum -c -)

sudo mkdir -p "$PLUGIN_DIR"
sudo unzip -oq "${TMP_DIR}/${ASSET}" -d "$PLUGIN_DIR"
sudo chmod +x "${PLUGIN_DIR}/bin/steam-diet"

echo "[steam-diet] Installed ${TAG} to ${PLUGIN_DIR}."
if systemctl is-active --quiet plugin_loader 2>/dev/null; then
  echo "[steam-diet] Restarting plugin_loader..."
  sudo systemctl restart plugin_loader
fi
echo "[steam-diet] Done! Open the (...) Quick Access Menu -> Decky -> Steam Diet."
