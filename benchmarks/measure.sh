#!/bin/sh
set -eu
cargo build --release
bin=target/release/inference-micro
wc -c "$bin"
"$bin" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for i in $(seq 1 100); do
  if curl --silent --fail http://127.0.0.1:8787/health >/dev/null; then break; fi
  sleep 0.05
done
curl --silent --fail http://127.0.0.1:8787/health >/dev/null
cat /proc/$pid/smaps_rollup
