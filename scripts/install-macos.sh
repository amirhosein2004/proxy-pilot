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

if ! command -v xray >/dev/null 2>&1; then
  if command -v brew >/dev/null 2>&1; then
    echo "==> Xray not found; installing via Homebrew..."
    brew install xray
  else
    echo "==> Note: Xray not found and Homebrew is not installed. Install Xray-core manually."
  fi
fi

XRAY_BIN="$(command -v xray 2>/dev/null || echo "/usr/local/bin/xray")"
XRAY_CONFIG="${CONFIG_DIR}/xray-config.json"

mkdir -p "${CONFIG_DIR}"
if [[ ! -s "${XRAY_CONFIG}" ]] || ! grep -q '"outbounds"' "${XRAY_CONFIG}"; then
  echo "==> Initializing minimal Xray config at ${XRAY_CONFIG}..."
  cat > "${XRAY_CONFIG}" <<'EOF'
{
  "inbounds": [
    {
      "port": 10808,
      "listen": "127.0.0.1",
      "protocol": "socks",
      "settings": { "udp": true }
    }
  ],
  "outbounds": [
    { "tag": "direct", "protocol": "freedom" }
  ]
}
EOF
fi

if [[ ! -f "${CONFIG_PATH}" ]]; then
  echo "==> Creating default config at ${CONFIG_PATH}..."
  curl -fsSL -o "${CONFIG_PATH}" "https://raw.githubusercontent.com/${REPO}/main/config.example.yaml"
  sed -i '' "s|binary_path:.*|binary_path: \"${XRAY_BIN}\"|" "${CONFIG_PATH}"
  sed -i '' "s|config_path:.*|config_path: \"${XRAY_CONFIG}\"|" "${CONFIG_PATH}"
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
echo "  1. Import your vless:// links:   proxy-pilot import --config ${CONFIG_PATH}"
echo "  2. Run the daemon:               proxy-pilot run --config ${CONFIG_PATH}"
