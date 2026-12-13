#!/usr/bin/env bash
set -euo pipefail
revision=$(git rev-parse --verify "${REV:-HEAD}^{commit}")
echo "Extracting kit/ui from $revision"
work=$(mktemp -d "${TMPDIR:-$HOME}/.ronda.XXXXXXXXXX")
trap 'rm -rf "$work"' EXIT
git archive "$revision:kit/ui" | tar -x -C "$work"
(
  cd "$work"
  npm ci --no-audit --no-fund
  cargo test --workspace --locked
  npm run build
  npm test
)
if [[ -n ${STORYBOOK_OUTPUT:-} ]]; then
  mkdir -p "$STORYBOOK_OUTPUT"
  cp -R "$work/storybook-static/." "$STORYBOOK_OUTPUT/"
fi
