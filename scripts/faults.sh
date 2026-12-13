#!/usr/bin/env bash
# Use only with the dedicated local stack. Never run alongside other live tests.
set -euo pipefail
source scripts/env.sh
trap 'docker compose -f compose.yaml --project-name ronda-workshops start nats redis >/dev/null' EXIT
RONDA_FAULT_TESTS=1 cargo test --locked -p gateway --test faults -- --ignored --test-threads=1
