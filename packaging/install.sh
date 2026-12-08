#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

BIN_SOURCE="${REPO_ROOT}/target/release/noble"
BIN_DIR="${HOME}/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
GNOME_EXT_DIR="${DATA_HOME}/gnome-shell/extensions/noble@iamkidus.et"

INSTALL_CLI=1
INSTALL_GNOME=1
INSTALL_ARGOS=0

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
        -h|--help)
            cat <<'EOF'
Usage: install.sh [OPTIONS]

Options:
  --binary PATH    Path to compiled noble binary (default: target/release/noble)
  --bin-dir DIR    Destination directory for binary (default: ~/.local/bin)
  --with-gnome     Install first-party GNOME Shell extension (default)
  --gnome-only     Install only the GNOME Shell extension files
  --no-gnome       Skip installing the GNOME Shell extension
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
