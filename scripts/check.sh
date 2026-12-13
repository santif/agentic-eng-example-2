#!/usr/bin/env bash
# Run from a clean checkout with the application and infrastructure already running.
set -euo pipefail
source scripts/env.sh
revision=$(git rev-parse HEAD)
git diff --quiet "$revision" --
[[ -z $(git ls-files --others --exclude-standard) ]] || { echo "Untracked source files"; exit 1; }
receipt=.local/verification.txt
{
  echo "revision=$revision"
  echo "inputs=$(git archive "$revision" -- kb contracts tests infra | sha256sum | cut -d' ' -f1)"
  rustc --version
} >"$receipt"
check() {
  printf '%q ' "$@" >>"$receipt"
  if "$@"; then
    echo PASS >>"$receipt"
  else
    echo FAIL >>"$receipt"
    exit 1
  fi
}
check cargo fmt --all --check
check cargo fmt --manifest-path apps/spa/Cargo.toml --check
check cargo fmt --manifest-path kit/ui/Cargo.toml --all --check
check scripts/check-domains.sh
check cargo test --workspace --locked
check cargo run --locked --bin export_contracts
check cargo run --locked -p knowledge
check git diff --exit-code "$revision" -- contracts
check cargo test --locked -p identity -- --ignored
check cargo test --locked -p services --bin services -- --ignored --test-threads=1
check cargo test --locked -p gateway --bin gateway -- --ignored
check cargo test --locked -p gateway --test channels --test browser -- --ignored --test-threads=1
check cargo test --locked -p gateway --test expiration -- --ignored
if [[ ${RONDA_FAULT_TESTS:-0} == 1 ]]; then check scripts/faults.sh; fi
check scripts/extract-kits.sh
check git diff --exit-code "$revision" --
