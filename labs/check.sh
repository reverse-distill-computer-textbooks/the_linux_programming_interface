#!/bin/sh
# Run all companion checks on Linux with Python, Rust, Cargo, diff, and a C compiler.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d "${TMPDIR:-/tmp}/tlpi-labs.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR="$tmp/cargo-target"
sh labs/a/check.sh

python3 labs/b/signal_model.py >"$tmp/b-python"
rustc --edition=2021 -D warnings labs/b/signal_model.rs -o "$tmp/b-rust"
"$tmp/b-rust" >"$tmp/b-rust-output"
diff -u "$tmp/b-python" "$tmp/b-rust-output"
cat "$tmp/b-python"

python3 labs/c/ipc.py --test
cargo test --offline --locked --manifest-path labs/c/Cargo.toml
python3 labs/c/ipc.py >"$tmp/c-python"
cargo run --quiet --offline --locked --manifest-path labs/c/Cargo.toml >"$tmp/c-rust"
diff -u "$tmp/c-python" "$tmp/c-rust"

python3 -m unittest discover -s labs/d -p 'test_frame.py' -v
rustc --edition=2021 -D warnings --test labs/d/frame.rs -o "$tmp/d-rust"
"$tmp/d-rust"

cc -std=c17 -O2 -Wall -Wextra -Werror -pedantic labs/native/pipe_readiness.c -o "$tmp/native"
"$tmp/native"
printf '%s\n' 'All companion lab checks passed.'
