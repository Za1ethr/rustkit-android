#!/bin/sh
# Install rustkit and its example scripts.
set -e

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PREFIX=${PREFIX:-/usr/local}
BIN_DIR=${BIN_DIR:-$PREFIX/bin}
RUSTKIT_HOME=${RUSTKIT_HOME:-$HOME/.rustkit}
if [ -z "${CARGO:-}" ]; then
    if [ -x "$HOME/.cargo/bin/cargo" ]; then CARGO="$HOME/.cargo/bin/cargo"; else CARGO=cargo; fi
fi

cd "$ROOT"
"$CARGO" build --release

mkdir -p "$BIN_DIR" "$RUSTKIT_HOME/scripts" "$RUSTKIT_HOME/cache"
install -m 755 target/release/rustkit "$BIN_DIR/rustkit"

for f in examples/scripts/*.rs; do
    name=$(basename "$f")
    if [ ! -f "$RUSTKIT_HOME/scripts/$name" ]; then
        cp "$f" "$RUSTKIT_HOME/scripts/$name"
    fi
done

"$BIN_DIR/rustkit" init >/dev/null
echo "installed rustkit -> $BIN_DIR/rustkit"
echo "scripts -> $RUSTKIT_HOME/scripts"
"$BIN_DIR/rustkit" doctor
