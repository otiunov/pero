# 132-config-secrets: code review 1, work in progress

This file has no verdict. The review was paused at the request of the person before it was finished; `code-review-1.md` is not written. What stands here is the state at the pause, so that the review can go on from it.

Reviewed commit: 5e7db5c (`task/132-config-secrets`), the development diff `git diff 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD`. Machine: macOS, an ordinary user.

## State in one paragraph

Everything was read: `spec.md`, `test-cases.md`, `design-review-1.md`, `notes.md`, the concept sections on secrets, the whole development diff, and the frozen `reading.rs`, `support.rs` and `leaks.rs`. `scripts/check.sh` ran once and is green. No P0, P1 or P2 finding so far, but that is the result of reading and of one run of the check only: the fuzz pass, the mutation pass, the separate test runs and the Linux lint with a real compile have not started. Nothing may be read as approved.

## What ran

| Command | Result |
| --- | --- |
| `scripts/check.sh`, under an alarm of 3 000 s, log `target/cr1-132/check.log` | exit 0, `all checks passed`; 1 570 passed, 0 failed, 0 ignored in 45 result lines. Inside it: `pero-config` unit tests 48, `config_secrets` 64, `config_main` 62, `config_spaces` 72. No `SKIPPED` line of case 29, so case 29 ran with its check |
| `git diff --stat 6f42783c… HEAD` | only `crates/pero-config/src/{error,lib,secret_text,secrets,spaces}.rs`, `docs/open-questions.md`, `tasks/132-config-secrets/notes.md` |
| `git diff --stat origin/main...HEAD` | under `tests/acceptance/` only `Cargo.toml` (1 line) and the eight files of `config_secrets`; `Cargo.lock` 1 line |
| A search of `secrets.rs` and `secret_text.rs` for `expose`, `log::`, `println!`, `eprintln!`, `dbg!`, `unsafe`, `target_os`, `unwrap()`, `expect(`, `panic!`, `todo!`, `unreachable!`, `unimplemented!` | every hit is below `#[cfg(test)]` (`secrets.rs` from line 270, `secret_text.rs` from line 190), except the definition and the documentation of `expose` |

Two things about that run of the check that the final review must not overlook:

- The linter step and the build step of `scripts/check.sh` were answered from the cache (`Finished … in 0.21s`, no `Checking pero-config`): the developer had built this commit before. So no lint of this session has compiled `pero-config` yet.
- With the pinned toolchain the test binaries lie under `target/debug/build/<package>/<hash>/out/`, for example `target/debug/build/pero-acceptance/51de6215f87208fb/out/config_secrets-51de6215f87208fb`, and not under `target/debug/deps/`. The pattern `deps/config_secrets-|deps/pero_config-` therefore matches no such process. Use `pgrep -fl "config_secrets-|pero_config-"`.

## The ten points

1. **Leaks: read to the end, no finding so far; no probe of my own has run.**
   - `SecretValue { value: String }`: hand-written `Debug`, `f.write_str("SecretValue(..)")`, no other trait.
   - `EnvFileSecrets` and `Known` (derived `Debug`, `secrets.rs` 101 and 107): a map from the space name to the path of the secrets file and the parent. Nothing of a file.
   - `Definitions` (`secret_text.rs` 17): holds the values; derives `Default` only, no `Debug`. `ValueFault`: no field, no `Debug`.
   - `LineFault` (derived `Debug`, `secret_text.rs` 41): a line number and a `SecretLineError`.
   - `SecretLineError`: `NoEquals` and `NotAName` have no field; the other eight hold a `SecretName` that `SecretName::new` accepted, `Duplicate` also a line number. `EnvNameError`, which repeats what it refuses, is dropped at `secret_text.rs` 103 (`let Ok(name) = … else`).
   - `SecretsError`: the space, the path as the space file has it, a line, a mode, names that the caller asked for, and as `#[source]` a `SecretLineError` or a `std::io::Error` of `fs::metadata`, `File::open` or `read_to_end`, which holds the error number of the system and no path and no bytes.
   - Bytes that are not UTF-8: `std::str::from_utf8` (`secrets.rs` 251), whose `Utf8Error` holds no bytes; only `valid_up_to()` is taken and the error is not kept. `String::from_utf8`, whose error holds the buffer, is not used.
   - Panic paths outside tests: none found. No slicing by index (`bytes.get(..n).unwrap_or_default()`), no `unwrap`, no arithmetic that can overflow.
   - `expose()` at `secrets.rs` 384 is test code, as the developer says; so are 400, 403, 525 and 526.
   - A line `made-up-value-without-equals` gives `NoEquals`, which has no field. A line whose text in front of `=` has the form of a name puts that text into the error and into `names` (design review 1, finding 3); the documentation of `SecretLineError` and of the crate says so and is honest about it.
2. **The read against F2: read to the end, no difference found.** One `fs::metadata` with links followed, then the kind, then the mode `& 0o7777` from that same answer with the test `& 0o077`, then one `File::open` and one `take(MAX_FILE_BYTES + 1).read_to_end`, then the size, the encoding, the lines. That is F2 step by step. F2.1, F5 and case 72 demand one question about the path, and F3 says that what a path gives that is changed between step 1 and step 4 is not fixed; the code asks once and does not ask the opened handle. So the window that design review 1 named in finding 4 exists (a path swapped for a named pipe holds the daemon in `open`, one swapped for a file with a wider mode is read), and it is what the specification fixes, not a departure of the code. The size bound is applied before the bytes are held. Still to do: the bounds by a run of my own, and the rating of the candidate P3 below.
3. **The reader against the format: read to the end against E1 to E13, no difference found; the fuzz pass has not started.**
4. **The provider: read to the end against P1 to P9 and V5, no difference found.** Only the own file and that of the direct parent are ever read; nothing is kept between two calls; `fetch` with no names returns before the space is looked at; `NotDefined` lists the names from a `BTreeSet`. Not yet checked: that the order of `SecretName` is the byte order (the derive in `pero-contracts`).
5. **`secrets_file`: read, no difference found.** Checked at the end of `own_values`, after X3, in the order of K2; `overlap` is the comparison of 130 O1; no key of the main file. The frozen tests of 130 and 131 passed inside the check (62 and 72).
6. **Rules: read, no finding so far.** Not yet done: the search of the whole of `crates/pero-config/src` for the texts of W5 (case 71), and `cargo tree -p pero-config -e normal`.
7. **Tests: not started.** The unit tests were read; the kind C cases 72 to 77 were checked by reading and agree with the table in the notes, but I have not written them up one by one. No mutant was applied.
8. **Linux: thought through from the frozen tests, nothing run.** So far I see no frozen test that should fail on `ubuntu-latest` as the user `runner`: the kinds compared are `NotFound` and `PermissionDenied`, case 26 compares no kind, `/dev/null` and `mkfifo` exist, the temporary folder is on a volume that keeps modes, and the path of the socket of case 23 (b) is short. Case 29 skips itself only as the user id 0. This is a judgement, not a run.
9. **The freeze: seen from the two `--stat` runs above; the two exact commands of the task have not run.**
10. **Runs: only `scripts/check.sh`.** Not run on their own: `cargo test -p pero-config`, `--test config_secrets`, `--test config_main --test config_spaces`, and the lint for `x86_64-unknown-linux-gnu`.

## Findings so far

None at P0, P1 or P2. This is not a result: points 3, 7 and 10 are where such a finding would come from.

Candidates, not yet rated finally:

- **P3 candidate.** `crates/pero-config/src/secrets.rs` 205 to 211 and the documentation of `EnvFileSecrets` (81 to 100). Specification F3; design review 1, finding 4. The documentation says that a file that the group or others may reach is refused, and does not say that the kind and the mode are those of the path at the moment of the one question, so that a path that is changed before the open is read without a second look. The notes say it; the code documentation does not.

## The fuzz pass

Not started; no input ran. The plan: a test module appended to `secret_text.rs` for the run only and taken back with `git checkout --`, which calls the private `read(&str)` and compares it with a second reader written from E1 to E13 in another way; every text up to a small length over an alphabet of the characters that matter, and random texts from a fixed seed; then a smaller pass over bytes through the private `read(space, file)` of `secrets.rs` for the encoding, the mark and the order of the checks.

## The mutation pass

Not started; no mutant was written or applied. The plan: mutants in `secret_text.rs` and `secrets.rs` only, each applied, built with `--no-run`, its two test binaries started directly under an alarm, and the file put back with `git checkout --`.

## Still open

- Points 3, 7, 9 and 10 as said above, and the open parts of 2, 4, 6 and 8.
- A lint for Linux that really compiles `pero-config`: `cargo clean -p pero-config --target x86_64-unknown-linux-gnu` first, then look for `Checking pero-config` in the output.
- The bounds 1 048 576 and 32 768 by a run of my own.
- The verdict.

## State of the tree and what is left behind

- `git status --porcelain` showed nothing before this file was written; no source file and no test differs from 5e7db5c. No mutant was ever applied.
- No process is left: `pgrep -fl "deps/config_secrets-|deps/pero_config-"` and the wider `pgrep -fl "config_secrets-|pero_config-"` both found none. The one run of this session, `scripts/check.sh`, ended by itself with exit 0.
- Scratch: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/cr1-132/check.log`, and the build output under `target/`, which stays for the resume. Nothing was removed, and nothing was written outside `target/` except this file.
