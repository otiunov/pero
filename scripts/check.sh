#!/usr/bin/env bash
# Build, formatting, linter and tests in one command.
# It must pass before every code review and before merge; CI runs the same script.
set -euo pipefail

cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

ui=crates/pero-dashboard/ui

if ! command -v bun >/dev/null 2>&1; then
  echo "scripts/check.sh needs bun for the dashboard checks: https://bun.sh" >&2
  exit 1
fi

# The dashboard goes first: the Rust build embeds its static files.
step "dashboard: install"
(cd "$ui" && bun install --frozen-lockfile)

step "dashboard: linter, types, tests and build"
(cd "$ui" && bun run check)
test -f crates/pero-dashboard/pages/dist/index.html || { echo "scripts/check.sh: the dashboard build wrote no crates/pero-dashboard/pages/dist/index.html for the Rust build to embed" >&2; exit 1; }

step "rust: formatting"
cargo fmt --all -- --check

step "rust: linter"
cargo clippy --workspace --all-targets --locked -- -D warnings

step "rust: build"
cargo build --workspace --locked

step "rust: tests"
# Every test target runs, also after one has failed, so that one red run names
# everything that is red. The exit code of a red run stays non-zero.
cargo test --workspace --locked --no-fail-fast

step "all checks passed"
