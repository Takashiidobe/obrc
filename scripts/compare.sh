#!/usr/bin/env bash
set -euo pipefail

input="${1:-measurements.txt}"
solver="${2:-hashmap}"
expected="$(mktemp)"
actual="$(mktemp)"
trap 'rm -f "$expected" "$actual"' EXIT

cargo run --release --quiet --bin verify -- "$input" > "$expected"
cargo run --release --quiet --bin obrc -- "$solver" "$input" > "$actual"

if diff -u "$expected" "$actual"; then
  echo "PASS"
else
  echo "FAIL"
  exit 1
fi
