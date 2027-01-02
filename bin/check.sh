#!/usr/bin/env sh
set -eu

WASM_TARGET="wasm32-unknown-unknown"
TOTAL=8
STEP=0

if ! rustup target list --installed | grep -qx "$WASM_TARGET"; then
    echo "Installing $WASM_TARGET..."
    rustup target add "$WASM_TARGET"
fi

STEP=$((STEP + 1))
echo "==> ($STEP/$TOTAL) rustfmt (nightly check)"
cargo +nightly fmt --check

run_check() {
    label="$1"
    shift
    STEP=$((STEP + 1))
    echo "==> ($STEP/$TOTAL) $label"
    cargo check --quiet --all-targets "$@"
}

# Native (current host target)
run_check "native | dev | default"
run_check "native | dev | debug" --features debug
run_check "native | release | default" --release

# WebAssembly
run_check "wasm32 | dev | default" --target "$WASM_TARGET"
run_check "wasm32 | dev | debug" --target "$WASM_TARGET" --features debug
run_check "wasm32 | release | default" --target "$WASM_TARGET" --release

# Confirm the release + debug compile_error! guard still triggers
STEP=$((STEP + 1))
echo "==> ($STEP/$TOTAL) native | release | debug (expect failure)"
if cargo check --quiet --release --features debug >/dev/null 2>&1; then
    echo "ERROR: release + debug feature unexpectedly succeeded" >&2
    exit 1
fi

echo "All target and feature checks passed."
