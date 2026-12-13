#!/usr/bin/env bash
set -euo pipefail
source scripts/env.sh
cargo build --locked
for attempt in {1..90}; do
 if curl -fs "$ISSUER/.well-known/openid-configuration" >/dev/null; then break; fi
 sleep 2
done
pids=()
trap 'kill "${pids[@]}" 2>/dev/null || true' EXIT
env -i PATH="$PATH" BUS_URL="$BUS_URL" INTERNAL="$INTERNAL" SCHEDULING_DATABASE="$SCHEDULING_DATABASE" target/debug/services scheduling &
pids+=($!)
env -i PATH="$PATH" BUS_URL="$BUS_URL" INTERNAL="$INTERNAL" ENROLLMENT_DATABASE="$ENROLLMENT_DATABASE" target/debug/services enrollment &
pids+=($!)
env -i PATH="$PATH" INTERNAL="$INTERNAL" ISSUER="$ISSUER" GATEWAY="$GATEWAY" RATE_URL="$RATE_URL" SCHEDULING_URL="${SCHEDULING_URL:-http://127.0.0.1:18083}" ENROLLMENT_URL="${ENROLLMENT_URL:-http://127.0.0.1:18084}" QUOTA="${QUOTA:-120}" target/debug/gateway &
pids+=($!)
env -i PATH="$PATH" SESSION_URL="$SESSION_URL" ISSUER="$ISSUER" GATEWAY="$GATEWAY" ORIGIN="$ORIGIN" TIME_ZONE="${TIME_ZONE:-America/Argentina/Buenos_Aires}" target/debug/bff &
pids+=($!)
wait -n
