#!/usr/bin/env bash
set -euo pipefail

input="${1:-measurements.txt}"
outdir="${2:-flamegraphs}"
freq="${FREQ:-999}"
threads="${THREADS:-4}"

bins=(
  btreemap
  hashmap
  hashmap-mmap
  fnv-hashmap
  fnv-hashmap-mmap
  fnv-bytes
  fnv-bytes-mmap
  fnv-intern
  fnv-intern-mmap
  fast
  fast-par
)

mkdir -p "$outdir"
export RUSTFLAGS="${RUSTFLAGS:-} -C force-frame-pointers=yes"

# Build everything once up front
cargo build --profile profiling --quiet \
  $(printf -- '--bin %s ' "${bins[@]}")

for bin in "${bins[@]}"; do
  svg="$outdir/${bin}.svg"
  tmp_output="$(mktemp)"
  echo "==> $bin → $svg"

  if [[ "$bin" == "fast-par" ]]; then
    cargo flamegraph \
      --profile profiling \
      --freq "$freq" \
      --output "$svg" \
      --bin fast-par \
      -- "$input" "$threads" "$tmp_output" 2>/dev/null
  else
    cargo flamegraph \
      --profile profiling \
      --freq "$freq" \
      --output "$svg" \
      --bin "$bin" \
      -- "$input" "$tmp_output" 2>/dev/null
  fi

  rm -f "$tmp_output"
  echo "    wrote $svg"
done

echo
echo "All flamegraphs written to $outdir/"
echo "Open with: firefox $outdir/btreemap.svg  (or any browser)"
