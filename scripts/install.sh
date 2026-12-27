#!/usr/bin/env sh
set -eu

REPO="vanshgotit/FerrumLB"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "$ARCH" in
  x86_64|amd64) ARCH="x86_64" ;;
  arm64|aarch64) ARCH="aarch64" ;;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

echo "Installing FerrumLB for ${OS}/${ARCH} into ${INSTALL_DIR}..."
cargo install --git "https://github.com/${REPO}.git" --locked --root "${INSTALL_DIR%/bin}"
echo "FerrumLB installed successfully."
