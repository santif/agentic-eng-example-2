#!/usr/bin/env bash
set -euo pipefail
source scripts/env.sh
work=$(mktemp -d "${TMPDIR:-$HOME}/.ronda.XXXXXXXXXX")
trap 'rm -rf "$work"' EXIT
for name in redis jetstream; do
  mkdir "$work/$name"
  cp -R "kit/$name"/{Cargo.toml,Cargo.lock,src} "$work/$name/"
  (
    cd "$work/$name"
    unset CARGO_TARGET_DIR
    toolchain=()
    if [[ -n ${RUSTUP_TOOLCHAIN:-} ]]; then toolchain+=("RUSTUP_TOOLCHAIN=$RUSTUP_TOOLCHAIN"); fi
    if [[ $name == redis ]]; then
      env -i "${toolchain[@]}" CARGO_PROFILE_DEV_DEBUG=0 PATH="$PATH" HOME="$HOME" SESSION_URL="$SESSION_URL" RATE_URL="$RATE_URL" cargo test --locked -- --include-ignored
    else
      env -i "${toolchain[@]}" CARGO_PROFILE_DEV_DEBUG=0 PATH="$PATH" HOME="$HOME" BUS_URL="$BUS_URL" cargo test --locked -- --include-ignored
    fi
  )
done
