#!/usr/bin/env bash
set -euo pipefail

input="${1:-measurements.txt}"
solver="${2:-hashmap}"
runs="${RUNS:-10}"
warmup="${WARMUP:-3}"

if ! command -v hyperfine >/dev/null 2>&1; then
  echo "hyperfine is required. Install it with your package manager and try again." >&2
  exit 1
fi

cargo build --release --quiet --bin obrc

mkdir -p target/bench
stamp="$(date +%Y%m%d-%H%M%S)"
report="target/bench/obrc-${solver}-${stamp}.md"

printf -v quoted_input "%q" "$input"
printf -v quoted_solver "%q" "$solver"
command="target/release/obrc ${quoted_solver} ${quoted_input}"

hyperfine \
  --warmup "$warmup" \
  --runs "$runs" \
  --export-markdown "$report" \
  "$command"

echo "Wrote benchmark report to $report"
