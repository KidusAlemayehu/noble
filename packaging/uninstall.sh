#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="${HOME}/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
GNOME_EXT_DIR="${DATA_HOME}/gnome-shell/extensions/noble@iamkidus.et"
PURGE_CONFIG=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --bin-dir)
            BIN_DIR="$2"
            shift 2
            ;;
        --purge-config)
            PURGE_CONFIG=1
            shift
            ;;
        -h|--help)
            cat <<'EOF'
Usage: uninstall.sh [OPTIONS]

Options:
  --bin-dir DIR     Directory containing installed noble binary (default: ~/.local/bin)
  --purge-config    Remove 60-noble.conf after verifying it belongs to Noble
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

BIN_PATH="${BIN_DIR}/noble"
ARGOS_PATH="${CONFIG_HOME}/argos/noble.1m.sh"
ENV_PATH="${CONFIG_HOME}/environment.d/60-noble.conf"
SYSTEMD_USER_DIR="${CONFIG_HOME}/systemd/user"
EVENTS_DB_PATH="${DATA_HOME}/noble/events.json"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user disable --now noble-reminders.timer >/dev/null 2>&1 || true
    systemctl --user stop noble-reminders.service >/dev/null 2>&1 || true
fi

if [[ -e "${SYSTEMD_USER_DIR}/noble-reminders.timer" || -e "${SYSTEMD_USER_DIR}/noble-reminders.service" ]]; then
    rm -f "${SYSTEMD_USER_DIR}/noble-reminders.timer" "${SYSTEMD_USER_DIR}/noble-reminders.service"
    systemctl --user daemon-reload >/dev/null 2>&1 || true
    echo "Removed systemd user reminder units from: ${SYSTEMD_USER_DIR}"
fi

if command -v gnome-extensions >/dev/null 2>&1; then
    gnome-extensions disable noble@iamkidus.et >/dev/null 2>&1 || true
fi

if [[ -d "${GNOME_EXT_DIR}" ]]; then
    rm -rf "${GNOME_EXT_DIR}"
    echo "Removed GNOME extension: ${GNOME_EXT_DIR}"
fi

if [[ -e "${BIN_PATH}" ]]; then
    rm -f "${BIN_PATH}"
    echo "Removed binary: ${BIN_PATH}"
fi

if [[ -e "${ARGOS_PATH}" ]]; then
    rm -f "${ARGOS_PATH}"
    echo "Removed Argos script: ${ARGOS_PATH}"
fi

if [[ -e "${ENV_PATH}" ]]; then
    if [[ "${PURGE_CONFIG}" -eq 1 ]]; then
        if grep -qE '^(# Noble desktop calendar configuration|NOBLE_[A-Z_]+=)' "${ENV_PATH}"; then
            rm -f "${ENV_PATH}"
            echo "Removed Noble configuration: ${ENV_PATH}"
        else
            echo "Refusing to remove '${ENV_PATH}': file does not appear to be a Noble configuration" >&2
            exit 1
        fi
    else
        echo "Preserved user configuration: ${ENV_PATH} (pass --purge-config to remove)"
    fi
fi
