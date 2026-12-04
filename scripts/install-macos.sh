#!/usr/bin/env bash
set -euo pipefail

REPO="amirhosein2004/proxy-pilot"
VERSION="${PROXY_PILOT_VERSION:-latest}"
BIN_DIR="${PROXY_PILOT_BIN_DIR:-/usr/local/bin}"
CONFIG_DIR="${HOME}/.config/proxy-pilot"
CONFIG_PATH="${CONFIG_DIR}/config.yaml"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Error: this installer is for macOS only. On Linux, use scripts/install.sh." >&2
  exit 1
fi

ARCH="$(uname -m)"
case "${ARCH}" in
  x86_64|amd64)   ASSET_ARCH="amd64" ;;
  arm64|aarch64)  ASSET_ARCH="arm64" ;;
  *)
    echo "Error: unsupported architecture '${ARCH}' (supported: amd64, arm64)." >&2
    exit 1
    ;;
esac

ASSET_NAME="proxy-pilot-macos-${ASSET_ARCH}"
if [[ "${VERSION}" == "latest" ]]; then
  BASE_URL="https://github.com/${REPO}/releases/latest/download"
else
  BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

echo "==> Downloading ${ASSET_NAME} (${VERSION})..."
curl -fsSL -o "${TMP_DIR}/${ASSET_NAME}" "${BASE_URL}/${ASSET_NAME}"
curl -fsSL -o "${TMP_DIR}/${ASSET_NAME}.sha256" "${BASE_URL}/${ASSET_NAME}.sha256"

echo "==> Verifying SHA-256 checksum..."
(cd "${TMP_DIR}" && shasum -a 256 -c "${ASSET_NAME}.sha256")

if [[ ! -w "${BIN_DIR}" ]]; then
  BIN_DIR="${HOME}/.local/bin"
  mkdir -p "${BIN_DIR}"
fi
BIN_PATH="${BIN_DIR}/proxy-pilot"
install -m 0755 "${TMP_DIR}/${ASSET_NAME}" "${BIN_PATH}"

mkdir -p "${CONFIG_DIR}"
if [[ ! -f "${CONFIG_PATH}" ]]; then
  echo "==> Creating default config at ${CONFIG_PATH}..."
  curl -fsSL -o "${CONFIG_PATH}" "https://raw.githubusercontent.com/${REPO}/main/config.example.yaml"
  chmod 600 "${CONFIG_PATH}"
else
  echo "==> Existing ${CONFIG_PATH} preserved."
fi

echo ""
echo "proxy-pilot installed successfully ($("${BIN_PATH}" --version)) at ${BIN_PATH}!"
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
  echo "Note: add ${BIN_DIR} to your PATH (e.g. export PATH=\"${BIN_DIR}:\$PATH\")."
fi
echo "Next steps:"
echo "  1. Install Xray-core if needed:  brew install xray"
echo "  2. Import your vless:// links:   proxy-pilot import --config ${CONFIG_PATH}"
echo "  3. Run the daemon:               proxy-pilot run --config ${CONFIG_PATH}"
