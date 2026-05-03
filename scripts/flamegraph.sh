#!/usr/bin/env bash
set -euo pipefail

input="${1:-measurements.txt}"
bin="${2:-hashmap}"
svg="${3:-flamegraphs/${bin}.svg}"
freq="${FREQ:-999}"
tmp_output="$(mktemp)"
trap 'rm -f "$tmp_output"' EXIT

mkdir -p "$(dirname "$svg")"

export RUSTFLAGS="${RUSTFLAGS:-} -C force-frame-pointers=yes"

if [[ "$bin" == "fast-par" ]]; then
  threads="${THREADS:-4}"
  cargo flamegraph \
    --profile profiling \
    --freq "$freq" \
    --output "$svg" \
    --bin fast-par \
    -- "$input" "$threads" "$tmp_output"
else
  cargo flamegraph \
    --profile profiling \
    --freq "$freq" \
    --output "$svg" \
    --bin "$bin" \
    -- "$input" "$tmp_output"
fi

echo "Wrote $svg"
