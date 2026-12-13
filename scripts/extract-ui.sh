#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git archive "$(git write-tree):kit/ui" | tar -x -C "$tmp"
cd "$tmp"
npm ci --no-audit --no-fund
cargo test --workspace --locked
npm run build
npm test
