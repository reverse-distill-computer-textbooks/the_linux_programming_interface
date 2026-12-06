#!/bin/sh
set -eu
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
mkdir "$out/py" "$out/rs"
python3 model.py "$out/py"
rustc --edition=2021 -D warnings model.rs -o "$out/demo"
"$out/demo" "$out/rs"
