Verdict: approved

# 010-contracts-foundation: integration tests, iteration 2

Run in the task worktree, on the local branch `task/010-contracts-foundation` at 4613a15, without fetching or merging main. Toolchain 1.101.0 from `rust-toolchain.toml`. Nothing failed, so there are no findings.

## What was run

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` (test case 82) | Exit 0, “all checks passed”: dashboard install and check, `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked`. Tests: `contracts_foundation` 92 passed, `pero-contracts` unit tests 48 passed, every other target 0 tests, 0 failed. |
| 2 | `cargo test -p pero-acceptance --test contracts_foundation --locked` | Exit 0, 92 passed, 0 failed, the 92 tests listed in `notes.md`. |
| 3 | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` (case 83) | Prints `0`. |
| 4 | Case 84: `target/probe-clock` with a package `probe` (edition 2024, empty `[workspace]`), a copy of `rust-toolchain.toml` and a `src/lib.rs` that returns `std::time::SystemTime::now()`; `CLIPPY_CONF_DIR=<worktree> cargo clippy -- -D warnings`, then `cargo clean` | Clippy fails as expected with `error: use of a disallowed method `std::time::SystemTime::now`` and `note: take the time from the clock`. `cargo clean` removed the build output; the folder stays in place. |
| 5 | `cargo test -p pero-contracts --lib --locked clock` (cases 70 to 72, kind U) | `every_sleep_that_is_due_is_woken`, `the_waker_of_the_last_poll_is_woken`, `a_sleep_is_not_woken_before_its_deadline` pass; 11 passed. |
| 6 | `git diff --exit-code ac3f6d1 HEAD -- tests/acceptance/` | No output, exit 0: the frozen acceptance tests are unchanged. |
| 7 | `git diff main...HEAD --stat` | Under `tests/acceptance/` exactly the 14 files listed in `notes.md` (`Cargo.toml` and the 13 files of `tests/contracts_foundation/`), nothing else. |

## Outside-user probe

`crates/pero` has no code yet, so there is no binary and no end-to-end skeleton to run. Point 3 of the role was done with a scratch program in `target/integration-2/user/`, its own workspace, with `pero-contracts` as a path dependency and the worktree's `Cargo.lock`, built with `--offline`. It uses the crate only through its public interface. 72 checks, 71 passed. The one “FAIL” was a wrong expectation in the probe itself, not a defect (see below).

What it does:

- Builds a state-file-like struct with `#[serde(deny_unknown_fields)]` from the base types only (`FormatVersion`, `RunId`, `SpaceName`, `WorkflowName`, `ContentHash`, `Interval`, `Timestamp`, `Option<Timestamp>`, `BTreeMap<StepId, _>` holding a `Duration`). It writes the struct to JSON, reads it back and writes it again. The round trip is equal and byte for byte stable, map keys come out in order, `3600s` is written as `1h`, and the absent option is left out. The run id `2026-12-25T03-00-00Z_k7f2` has no colon, and the interval is the day that just ended (spec R1, R2, D5, I3, G2, G3).
- Reads a workflow-like YAML document with `serde-saphyr`: `format: 1`, a name, `every: 1d`, steps keyed by `StepId` with `timeout: 10m`. The values come out right, and `check_supported(V1)` passes (F5, G2, G3).
- Failure cases inside the containing document, each rejected with a message that names the value: format 0 and `"1"`; a run id with colons; `../../../etc/passwd_______` as a run id; `System`, `a/b`, `fe.ch` as names; `SHA256:` hash; `10ms` and `3600` as durations; a timestamp with `+00:00`, one before 1970, 30 February; an interval that ends before it starts; an unknown field. The same in YAML: `Portal`, `1h30m`, `30`, `format: 0`, step `Fetch`, an unknown field `when`. `FormatVersion` 2 checked against V1 gives `format version 2 is newer than this version of Pero reads (up to 1)` (F3, F5, N1, N2, R3, H3, T4 to T6, D3, I4, G2). Every message checked starts in lower case and has no full stop (`CLAUDE.md`, “Errors”).
- `schemars::schema_for!` on the composite struct: the base types appear with their patterns and formats, and `Interval` is a `$ref` to an object with `additionalProperties: false` (G5). The map `BTreeMap<StepId, _>` comes out as `patternProperties` with the name pattern and `additionalProperties: false`. The probe looked for `propertyNames` or an `additionalProperties` schema, so it printed “FAIL”. The output it got is correct and is stricter than what the probe expected.
- Clock: a schedule-like loop through `SharedClock` (`Arc<ManualClock>` as `dyn Clock`) waits three times for one day. Each sleep is pending before its deadline, `pending_sleeps()` is 1 and `next_deadline()` is right. The sleep is not woken one second early, is woken at the deadline, and is then ready. The three run ids are `2026-12-26T03-00-00Z_0000`, `…27…_0001`, `…28…_0002`, and their intervals are contiguous (C1 to C3, M1, M4 to M6).
- The shared clock and a sleep move to another thread (`std::thread::scope`). There the time is the same and the sleep is pending, and after the drop `pending_sleeps()` is 0. `wait_for_pending(1)` is pending, then ready once a sleep is created (M3, M6 to M8).

The first run of the probe hung after the clock loop. The cause was a deadlock in the probe: two `Mutex::lock()` temporaries in one statement. I stopped the probe process, fixed that statement and ran the probe again. It is not a defect of the crate and not a flaky test.

## Failures

None.

## Flaky

None.

## Failure in merged code

None.

## Scratch files

`target/integration-2/` (logs of runs 1 and 2, the probe source and its output, 76 KB after `cargo clean`) and `target/probe-clock/` (case 84, 16 KB after `cargo clean`) in the task worktree. Both are under `target/`, so the next `cargo clean` in the worktree removes them. No leftovers.
