#!/usr/bin/env bash

set -euo pipefail

API_URL="${API_URL:-http://127.0.0.1:8080/api/status}"
HC_ID="${HC_ID:-1}"
DEVICE_ID="${DEVICE_ID:-1}"
DEVICE_STATUS="${DEVICE_STATUS:-true}"
TIMESTAMP_MS="${TIMESTAMP_MS:-$(python3 -c 'import time; print(time.time_ns() // 1_000_000)')}"

case "$DEVICE_STATUS" in
  true | false) ;;
  *)
    echo "DEVICE_STATUS must be true or false" >&2
    exit 1
    ;;
esac

PAYLOAD=$(printf \
  '[{"hc_id":%s,"device_id":%s,"timestamp_ms":%s,"device_status":%s}]' \
  "$HC_ID" \
  "$DEVICE_ID" \
  "$TIMESTAMP_MS" \
  "$DEVICE_STATUS")

curl --fail-with-body --silent --show-error \
  --request POST "$API_URL" \
  --header 'Content-Type: application/json' \
  --data-binary "$PAYLOAD" \
  --output /dev/null \
  --write-out 'HTTP %{http_code}\n'
