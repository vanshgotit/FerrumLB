#!/usr/bin/env bash
set -euo pipefail

DURATION="${DURATION:-15s}"
CONCURRENCY="${CONCURRENCY:-100}"
BACKEND_PORT=19001
FERRUM_PORT=18080

if ! command -v oha >/dev/null 2>&1; then
  echo "oha not found. Install with: brew install oha" >&2
  exit 1
fi

echo "Building FerrumLB (release)..."
cargo build --release --locked

# Start a simple upstream HTTP server
python3 -m http.server "$BACKEND_PORT" >/dev/null 2>&1 &
BACKEND_PID=$!

TMP_CFG="$(mktemp)"
cat > "$TMP_CFG" <<EOF
[server]
listen = "127.0.0.1:${FERRUM_PORT}"
mode = "http"
strategy = "round_robin"

[[backends]]
id = "b1"
address = "127.0.0.1:${BACKEND_PORT}"
weight = 1
EOF

./target/release/ferrumlb start --config "$TMP_CFG" >/dev/null 2>&1 &
FERRUM_PID=$!

cleanup() {
  kill "$FERRUM_PID" "$BACKEND_PID" 2>/dev/null || true
  rm -f "$TMP_CFG"
}
trap cleanup EXIT

sleep 1

echo "=== Benchmarking FerrumLB (${DURATION}, ${CONCURRENCY} connections) ==="
oha -z "$DURATION" -c "$CONCURRENCY" "http://127.0.0.1:${FERRUM_PORT}/"
