#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

BIN_SOURCE="${REPO_ROOT}/target/release/noble"
BIN_DIR="${HOME}/.local/bin"
WITH_ARGOS=0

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
        --with-argos)
            WITH_ARGOS=1
            shift
            ;;
        -h|--help)
            cat <<'EOF'
Usage: install.sh [OPTIONS]

Options:
  --binary PATH    Path to compiled noble binary (default: target/release/noble)
  --bin-dir DIR    Destination directory for binary (default: ~/.local/bin)
  --with-argos     Install Argos GNOME panel script into environment config dir
EOF
            exit 0
            ;;
        *)
            echo "error: unknown option '$1'" >&2
            exit 2
            ;;
    esac
done

if [[ ! -f "${BIN_SOURCE}" ]]; then
    echo "error: binary not found at '${BIN_SOURCE}' (run 'make release' first)" >&2
    exit 1
fi

# Resolve XDG_CONFIG_HOME safely: require non-empty absolute path
if [[ -n "${XDG_CONFIG_HOME:-}" && "${XDG_CONFIG_HOME}" == /* ]]; then
    CONFIG_HOME="${XDG_CONFIG_HOME}"
else
    CONFIG_HOME="${HOME}/.config"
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

if [[ "${WITH_ARGOS}" -eq 1 ]]; then
    ARGOS_DIR="${CONFIG_HOME}/argos"
    ARGOS_SRC="${REPO_ROOT}/integrations/argos/noble.1m.sh"
    ARGOS_DEST="${ARGOS_DIR}/noble.1m.sh"
    mkdir -p "${ARGOS_DIR}"
    install -m 0755 "${ARGOS_SRC}" "${ARGOS_DEST}"
    echo "Installed Argos script: ${ARGOS_DEST}"
fi

echo ""
echo "Next steps for systemd environment activation:"
echo "  1. Reload systemd user environment: systemctl --user daemon-reload"
echo "  2. Inspect user environment: systemctl --user show-environment | grep '^NOBLE_'"
echo "  3. Log out and back in if GNOME Shell has not yet inherited NOBLE_* variables."
