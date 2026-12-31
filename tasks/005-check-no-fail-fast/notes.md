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

### Publish

Run on macOS, on the task branch at f22ce79, one commit on main 40cd2fb. `origin/main`
was still 40cd2fb after the fetch, so there was nothing to merge.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`: 1 passed, 46 filtered out.
- `scripts/check.sh`, once and whole: exit code 0. The steps dashboard, formatting,
  linter, build and tests ran, and the step "all checks passed" was reached. 93 result
  lines, 3 929 tests passed, 0 failed, 0 ignored: the same count as main.
- `git diff --name-status origin/main...HEAD` names `scripts/check.sh` and
  `tasks/005-check-no-fail-fast/notes.md` only. No file under `tests/acceptance/` changed.
- The Linux check of main was green for 40cd2fb before the push.

A red run, shown in a scratch copy of the tree (`git archive` of the head, unpacked under
`target/publish-005/ws`), with no tracked file touched. One assertion of the unit test
`tests::the_top_level_command_has_its_commands_and_refuses_a_wrong_usage` of the crate
`pero`, in the first test target of the workspace, was negated there. Then only the
last command of the script ran, `cargo test --workspace --locked --no-fail-fast`:

- Exit code 101.
- The first target, the unit tests of `pero`, ended with
  `test result: FAILED. 32 passed; 1 failed`, and Cargo printed
  `error: test failed, to rerun pass -p pero --bin pero` and went on.
- Every later target ran: the 50 targets of `pero-acceptance`, `config_links` among
  them, the unit tests of the thirteen other crates and the documentation tests. 93 result
  lines again, 3 928 tests passed and 1 failed.
- The last lines of the output name the failed target:

  ```
  error: 1 target failed:
      `-p pero --bin pero`
  ```

The scratch copy has no dashboard build; the Rust build embeds the tracked page then, and
no test failed for that reason.

Leftovers, all under `target/publish-005/`, which git ignores: the logs `case67.log`,
`check.log` and `red.log`, the archive `ws.tar`, the text of the pull request, and the
scratch copy `ws` of the sources. The build output of the scratch copy was cleared with
`cargo clean` (4.9 GiB). The rest can only be deleted with `rm` and stays in place.
