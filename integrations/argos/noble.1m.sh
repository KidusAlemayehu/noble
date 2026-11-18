#!/usr/bin/env bash
set -euo pipefail

if command -v noble >/dev/null 2>&1; then
    exec noble --argos
elif [[ -x "${HOME}/.local/bin/noble" ]]; then
    exec "${HOME}/.local/bin/noble" --argos
else
    echo "Noble (!)"
    echo "---"
    echo "noble binary not found in PATH or ~/.local/bin"
fi
