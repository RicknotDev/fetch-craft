#!/usr/bin/env bash
set -euo pipefail

BINARY="fetch-craft"
INSTALL_DIR="${HOME}/.local/bin"
CONFIG_DIR="${XDG_CONFIG_HOME:-${HOME}/.config}/fetch-craft"

echo "==> Removing ${BINARY} from ${INSTALL_DIR}..."
rm -f "${INSTALL_DIR}/${BINARY}"
echo "==> Removed ${INSTALL_DIR}/${BINARY}"

if [ -d "${CONFIG_DIR}" ]; then
    echo ""
    echo "==> Preset data found at ${CONFIG_DIR}"
    read -r -p "    Remove preset data? [y/N] " response
    case "${response}" in
        [yY]*)
            rm -rf "${CONFIG_DIR}"
            echo "==> Removed ${CONFIG_DIR}"
            ;;
        *)
            echo "==> Preserved ${CONFIG_DIR}"
            ;;
    esac
fi

echo ""
echo "==> Done. ${BINARY} has been uninstalled."
