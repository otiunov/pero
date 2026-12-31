# 005-check-no-fail-fast

A setup task of the main session: one change to the check command.

## What changed

`scripts/check.sh` runs the tests with `cargo test --workspace --locked --no-fail-fast`.
Before, `cargo test` stopped at the first test target that failed, and the targets
after it did not run.

## Why

- The nightly macOS check of 2026-12-31 on main 40cd2fb failed in the acceptance
  target `config_links` and stopped there. The 39 acceptance targets after it and the
  packages tested after `pero-acceptance` never ran on that runner, so the run could
  not say what else is red there.
- A task is pushed once, and every further push needs a person's approval. A red run
  that names every failing target costs one round; a run that stops at the first
  failure may cost one round per target.
- Asked for by the design of `139-config-links-macos-26` and recommended by its
  design review 1 for both systems, to be merged before 139 is published.

## What does not change

- A green run runs the same targets as before.
- A red run still ends with a non-zero exit code: `cargo test` returns 101 when any
  target failed, and the script runs under `set -e`.
- A red run takes longer, because the remaining targets still run.

## Checked

Recorded by the publish session below.
