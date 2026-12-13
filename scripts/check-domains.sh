#!/usr/bin/env bash
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for domain in enrollment scheduling; do
  cp -R "crates/$domain" "$work/"
  (
    cd "$work/$domain"
    echo "Checking $domain in isolation"
    cat >clippy.toml <<'RULES'
disallowed-types = ["std::time::Instant", "std::time::SystemTime"]
disallowed-methods = ["std::time::Instant::now", "std::time::SystemTime::now"]
RULES
    cargo generate-lockfile --offline
    tree=$(cargo tree --locked --offline --prefix none --format '{p}')
    if [[ $tree == *$'\n'* ]]; then
      echo "Unexpected dependency in $domain"
      exit 1
    fi
    cargo build --locked --offline
    cargo clippy --locked --offline -- -D clippy::disallowed_types -D clippy::disallowed_methods
  )
done
