#!/usr/bin/env bash
set -euo pipefail

REPO_SLUG="KidusAlemayehu/noble"
DEFAULT_REF="main"
NOBLE_REF="${NOBLE_REF:-${DEFAULT_REF}}"
REPO_HTTPS_URL="https://github.com/${REPO_SLUG}.git"

SOURCE_PATH="${BASH_SOURCE[0]:-}"
if [[ -n "${SOURCE_PATH}" && -f "${SOURCE_PATH}" ]]; then
    SCRIPT_DIR="$(cd "$(dirname "${SOURCE_PATH}")" && pwd)"
    REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
else
    SCRIPT_DIR=""
    REPO_ROOT=""
fi

LOCAL_MODE=0
if [[ -n "${REPO_ROOT}" && -f "${REPO_ROOT}/Cargo.toml" && -f "${REPO_ROOT}/packaging/environment.d/60-noble.conf" ]]; then
    LOCAL_MODE=1
fi

BIN_SOURCE=""
BIN_DIR="${HOME}/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
GNOME_EXT_DIR="${DATA_HOME}/gnome-shell/extensions/noble@iamkidus.et"

INSTALL_CLI=1
INSTALL_GNOME=1
INSTALL_ARGOS=0
INSTALL_UI=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --binary)
            BIN_SOURCE="$2"
            shift 2
            ;;
        --bin-dir)
            BIN_DIR="$2"
            shift 2
            ;;
        --ref)
            NOBLE_REF="$2"
            shift 2
            ;;
        --gnome-only)
            INSTALL_CLI=0
            INSTALL_GNOME=1
            shift
            ;;
        --no-gnome)
            INSTALL_GNOME=0
            shift
            ;;
        --with-gnome)
            INSTALL_GNOME=1
            shift
            ;;
        --with-argos)
            INSTALL_ARGOS=1
            shift
            ;;
        --with-ui)
            INSTALL_UI=1
            shift
            ;;
        -h|--help)
            cat <<'EOF'
Usage: install.sh [OPTIONS]

Can be run locally inside a cloned noble repository or remotely via:
  curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash

Options:
  --binary PATH    Path to compiled noble binary (default: target/release/noble)
  --bin-dir DIR    Destination directory for binaries (default: ~/.local/bin)
  --ref REF        Git branch or tag to fetch in remote mode (default: main)
  --with-gnome     Install first-party GNOME Shell extension (default)
  --gnome-only     Install only the GNOME Shell extension files
  --no-gnome       Skip installing the GNOME Shell extension
  --with-ui        Also build and install noble-ui (requires gtk4 & libadwaita dev packages)
  --with-argos     Also install legacy Argos script
EOF
            exit 0
            ;;
        *)
            echo "error: unknown option '$1'" >&2
            exit 2
            ;;
    esac
done

TMP_DIR=""
cleanup() {
    if [[ -n "${TMP_DIR}" && -d "${TMP_DIR}" ]]; then
        rm -rf "${TMP_DIR}"
    fi
}
trap cleanup EXIT

if [[ "${LOCAL_MODE}" -eq 0 ]]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo "error: Rust 'cargo' is required to build Noble (install from https://rustup.rs)" >&2
        exit 1
    fi

    TMP_DIR="$(mktemp -d)"
    SRC_DIR="${TMP_DIR}/noble"

    if command -v git >/dev/null 2>&1; then
        echo "Fetching Noble (${NOBLE_REF}) from ${REPO_HTTPS_URL}..."
        git clone --depth 1 --branch "${NOBLE_REF}" "${REPO_HTTPS_URL}" "${SRC_DIR}"
    elif command -v curl >/dev/null 2>&1; then
        echo "Fetching Noble (${NOBLE_REF}) archive from GitHub..."
        mkdir -p "${SRC_DIR}"
        curl -fsSL "https://github.com/${REPO_SLUG}/archive/${NOBLE_REF}.tar.gz" \
            | tar -xz -C "${SRC_DIR}" --strip-components=1
    else
        echo "error: either 'git' or 'curl' is required to fetch Noble sources" >&2
        exit 1
    fi

    REPO_ROOT="${SRC_DIR}"
    SCRIPT_DIR="${REPO_ROOT}/packaging"

    if [[ "${INSTALL_CLI}" -eq 1 && -z "${BIN_SOURCE}" ]]; then
        echo "Building noble release binary..."
        cargo build --release --workspace --manifest-path "${REPO_ROOT}/Cargo.toml"
    fi
fi

if [[ -z "${BIN_SOURCE}" ]]; then
    BIN_SOURCE="${REPO_ROOT}/target/release/noble"
fi

if [[ -n "${XDG_CONFIG_HOME:-}" && "${XDG_CONFIG_HOME}" == /* ]]; then
    CONFIG_HOME="${XDG_CONFIG_HOME}"
else
    CONFIG_HOME="${HOME}/.config"
fi

if [[ "${INSTALL_CLI}" -eq 1 ]]; then
    if [[ ! -f "${BIN_SOURCE}" ]]; then
        echo "error: binary not found at '${BIN_SOURCE}' (run 'make release' first)" >&2
        exit 1
    fi

    ENV_DIR="${CONFIG_HOME}/environment.d"
    ENV_DEST="${ENV_DIR}/60-noble.conf"
    ENV_SRC="${SCRIPT_DIR}/environment.d/60-noble.conf"

    mkdir -p "${BIN_DIR}"
    install -m 0755 "${BIN_SOURCE}" "${BIN_DIR}/noble"
    echo "Installed binary: ${BIN_DIR}/noble"

    mkdir -p "${ENV_DIR}"
    if [[ -e "${ENV_DEST}" ]]; then
        echo "Preserved existing configuration: ${ENV_DEST}"
    else
        install -m 0644 "${ENV_SRC}" "${ENV_DEST}"
        echo "Installed default configuration: ${ENV_DEST}"
    fi
fi

if [[ "${INSTALL_UI}" -eq 1 ]]; then
    if ! command -v pkg-config >/dev/null 2>&1 || ! pkg-config --exists gtk4 libadwaita-1; then
        echo "error: --with-ui requires pkg-config, gtk4, and libadwaita-1 development packages" >&2
        exit 1
    fi
    cargo build --release --manifest-path "${REPO_ROOT}/apps/noble-ui/Cargo.toml"
    mkdir -p "${BIN_DIR}"
    install -m 0755 "${REPO_ROOT}/apps/noble-ui/target/release/noble-ui" "${BIN_DIR}/noble-ui"
    echo "Installed GUI binary: ${BIN_DIR}/noble-ui"
fi

if [[ "${INSTALL_GNOME}" -eq 1 ]]; then
    GNOME_SRC="${REPO_ROOT}/integrations/gnome"
    NEW_INSTALL=0
    if [[ ! -d "${GNOME_EXT_DIR}" ]]; then
        NEW_INSTALL=1
    fi
    mkdir -p "${GNOME_EXT_DIR}"
    for f in metadata.json extension.js panel.js calendarView.js runner.js env.js schema.js stylesheet.css; do
        install -m 0644 "${GNOME_SRC}/${f}" "${GNOME_EXT_DIR}/${f}"
    done
    echo "Installed GNOME extension: ${GNOME_EXT_DIR}"
    if [[ "${NEW_INSTALL}" -eq 1 ]]; then
        echo "Note: On Wayland, GNOME Shell discovers newly installed extensions only on a new session."
        echo "      Log out and log back in, then run 'make enable-gnome' (or 'gnome-extensions enable noble@iamkidus.et')."
    fi
fi

if [[ "${INSTALL_ARGOS}" -eq 1 ]]; then
    ARGOS_DIR="${CONFIG_HOME}/argos"
    ARGOS_SRC="${REPO_ROOT}/integrations/argos/noble.1m.sh"
    ARGOS_DEST="${ARGOS_DIR}/noble.1m.sh"
    mkdir -p "${ARGOS_DIR}"
    install -m 0755 "${ARGOS_SRC}" "${ARGOS_DEST}"
    echo "Installed Argos script: ${ARGOS_DEST}"
fi

echo ""
echo "Systemd user environment commands:"
echo "  systemctl --user daemon-reload"
echo "  systemctl --user show-environment | grep '^NOBLE_'"
