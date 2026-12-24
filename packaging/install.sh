#!/usr/bin/env bash
set -euo pipefail

REPO_SLUG="KidusAlemayehu/noble"
DEFAULT_REF="main"
NOBLE_REF="${NOBLE_REF:-${DEFAULT_REF}}"
REPO_HTTPS_URL="https://github.com/${REPO_SLUG}.git"
DEFAULT_MACOS_VERSION="v0.2.0"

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

OS_NAME="$(uname -s)"
ARCH_NAME="$(uname -m)"

BIN_SOURCE=""
BIN_DIR="${HOME}/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
GNOME_EXT_DIR="${DATA_HOME}/gnome-shell/extensions/noble@iamkidus.et"

if [[ -w "/Applications" ]]; then
    DEFAULT_APP_DIR="/Applications"
else
    DEFAULT_APP_DIR="${HOME}/Applications"
fi
APP_DIR="${DEFAULT_APP_DIR}"

INSTALL_CLI=1
INSTALL_GNOME=1
INSTALL_ARGOS=0
INSTALL_UI=0
FROM_SOURCE=0

if [[ "${OS_NAME}" == "Darwin" ]]; then
    INSTALL_GNOME=0
    INSTALL_CLI=0
fi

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
        --app-dir)
            APP_DIR="$2"
            shift 2
            ;;
        --ref)
            NOBLE_REF="$2"
            shift 2
            ;;
        --from-source)
            FROM_SOURCE=1
            shift
            ;;
        --with-cli)
            INSTALL_CLI=1
            shift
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
            cat <<'HELP'
Usage: install.sh [OPTIONS]

Can be run locally inside a cloned noble repository or remotely on Linux and macOS via:
  curl -fsSL https://raw.githubusercontent.com/KidusAlemayehu/noble/main/packaging/install.sh | bash

Options:
  --binary PATH    Path to compiled noble binary (default: target/release/noble)
  --bin-dir DIR    Destination directory for CLI binaries (default: ~/.local/bin)
  --app-dir DIR    Destination directory for Noble.app on macOS (default: /Applications or ~/Applications)
  --ref REF        Git branch or tag to fetch in remote mode (default: main)
  --from-source    Build Noble.app from source on macOS instead of downloading release zip
  --with-cli       Also build and install the `noble` CLI binary on macOS
  --with-gnome     Install first-party GNOME Shell extension (Linux default)
  --gnome-only     Install only the GNOME Shell extension files
  --no-gnome       Skip installing the GNOME Shell extension
  --with-ui        Also build and install noble-ui on Linux (requires gtk4 & libadwaita dev packages)
  --with-argos     Also install legacy Argos script on Linux
HELP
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

fetch_sources_to_tmp() {
    if ! command -v cargo >/dev/null 2>&1; then
        echo "error: Rust 'cargo' is required to build Noble from source (install from https://rustup.rs)" >&2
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
}

if [[ "${OS_NAME}" == "Darwin" ]]; then
    if [[ "${ARCH_NAME}" == "arm64" ]]; then
        DARWIN_TARGET="aarch64-apple-darwin"
    else
        DARWIN_TARGET="x86_64-apple-darwin"
    fi

    mkdir -p "${APP_DIR}"
    DEST_APP="${APP_DIR}/Noble.app"

    if [[ "${LOCAL_MODE}" -eq 1 || "${FROM_SOURCE}" -eq 1 || "${DARWIN_TARGET}" != "aarch64-apple-darwin" ]]; then
        if [[ "${LOCAL_MODE}" -eq 0 ]]; then
            fetch_sources_to_tmp
        fi
        if ! command -v cargo >/dev/null 2>&1 || ! command -v swift >/dev/null 2>&1; then
            echo "error: building Noble.app from source requires Rust (cargo) and Xcode/Swift" >&2
            exit 1
        fi
        echo "Building Noble.app for ${DARWIN_TARGET}..."
        "${REPO_ROOT}/apps/noble-macos/scripts/build_app.sh" "${DARWIN_TARGET}"
        rm -rf "${DEST_APP}"
        cp -R "${REPO_ROOT}/apps/noble-macos/dist/Noble.app" "${DEST_APP}"
        echo "Installed macOS app: ${DEST_APP}"
    else
        if ! command -v curl >/dev/null 2>&1 || ! command -v ditto >/dev/null 2>&1; then
            echo "error: 'curl' and 'ditto' are required to install Noble.app on macOS" >&2
            exit 1
        fi
        TMP_DIR="$(mktemp -d)"
        ZIP_PATH="${TMP_DIR}/Noble-macos.zip"
        EXTRACT_DIR="${TMP_DIR}/extracted"
        mkdir -p "${EXTRACT_DIR}"

        ASSET_URL="$(curl -fsSL "https://api.github.com/repos/${REPO_SLUG}/releases/latest" \
            | grep -o 'https://[^"]*macos-arm64-adhoc\.zip' | head -n1 || true)"
        if [[ -z "${ASSET_URL}" ]]; then
            ASSET_URL="https://github.com/${REPO_SLUG}/releases/download/${DEFAULT_MACOS_VERSION}/Noble-${DEFAULT_MACOS_VERSION}-macos-arm64-adhoc.zip"
        fi

        echo "Downloading ${ASSET_URL}..."
        curl -fsSL "${ASSET_URL}" -o "${ZIP_PATH}"
        ditto -x -k "${ZIP_PATH}" "${EXTRACT_DIR}"

        rm -rf "${DEST_APP}"
        cp -R "${EXTRACT_DIR}/Noble.app" "${DEST_APP}"
        xattr -dr com.apple.quarantine "${DEST_APP}" 2>/dev/null || true
        echo "Installed macOS app: ${DEST_APP}"
    fi

    if [[ "${INSTALL_CLI}" -eq 1 ]]; then
        if [[ "${LOCAL_MODE}" -eq 0 && -z "${REPO_ROOT}" ]]; then
            fetch_sources_to_tmp
        fi
        cargo build --release -p noble-cli --manifest-path "${REPO_ROOT}/Cargo.toml"
        mkdir -p "${BIN_DIR}"
        install -m 0755 "${REPO_ROOT}/target/release/noble" "${BIN_DIR}/noble"
        echo "Installed CLI binary: ${BIN_DIR}/noble"
    fi

    echo ""
    echo "Launch Noble:"
    echo "  open \"${DEST_APP}\""
    exit 0
fi

if [[ "${LOCAL_MODE}" -eq 0 ]]; then
    fetch_sources_to_tmp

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
    if [[ -d "${SCRIPT_DIR}/systemd" ]]; then
        SYSTEMD_USER_DIR="${CONFIG_HOME}/systemd/user"
        mkdir -p "${SYSTEMD_USER_DIR}"
        install -m 0644 "${SCRIPT_DIR}/systemd/noble-reminders.service" "${SYSTEMD_USER_DIR}/noble-reminders.service"
        install -m 0644 "${SCRIPT_DIR}/systemd/noble-reminders.timer" "${SYSTEMD_USER_DIR}/noble-reminders.timer"
        if command -v systemctl >/dev/null 2>&1 && systemctl --user status >/dev/null 2>&1; then
            systemctl --user daemon-reload >/dev/null 2>&1 || true
            systemctl --user enable --now noble-reminders.timer >/dev/null 2>&1 || true
        fi
        echo "Installed user reminder timer: ${SYSTEMD_USER_DIR}/noble-reminders.timer"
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
    for f in metadata.json extension.js prefs.js panel.js calendarView.js runner.js env.js schema.js updateChecker.js stylesheet.css; do
        install -m 0644 "${GNOME_SRC}/${f}" "${GNOME_EXT_DIR}/${f}"
    done
    if [[ -d "${GNOME_SRC}/schemas" ]]; then
        mkdir -p "${GNOME_EXT_DIR}/schemas"
        install -m 0644 "${GNOME_SRC}/schemas/org.gnome.shell.extensions.noble.gschema.xml"             "${GNOME_EXT_DIR}/schemas/org.gnome.shell.extensions.noble.gschema.xml"
        if command -v glib-compile-schemas >/dev/null 2>&1; then
            glib-compile-schemas "${GNOME_EXT_DIR}/schemas"
        fi
    fi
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
