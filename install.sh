#!/usr/bin/env bash
set -euo pipefail

BINARY="fetch-craft"
INSTALL_DIR="${HOME}/.local/bin"
PROFILE="release"

echo "==> Building ${BINARY} (${PROFILE})..."
cargo build --release

mkdir -p "${INSTALL_DIR}"

cp "target/release/${BINARY}" "${INSTALL_DIR}/${BINARY}"
echo "==> Installed ${BINARY} to ${INSTALL_DIR}/${BINARY}"

# Check if INSTALL_DIR is in PATH
case ":${PATH}:" in
    *:"${INSTALL_DIR}":*)
        ;;
    *)
        echo ""
        echo "==> Warning: ${INSTALL_DIR} is not in your PATH."
        echo "    Add the following line to ~/.bashrc, ~/.zshrc, or equivalent:"
        echo ""
        echo "    export PATH=\"${INSTALL_DIR}:\$PATH\""
        echo ""
        ;;
esac

echo "==> Done. Run '${BINARY}' to start."
