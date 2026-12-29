Verdict: approved

# Code review 2 of 132-config-secrets

Reviewed: the development commit 46ff6df on top of code review 1 (2a4c2fd), as `git diff 2a4c2fd HEAD`, and the whole branch as `git diff origin/main...HEAD`; main is 3423232 and the branch holds it. Machine: macOS, an ordinary user, a volume that keeps modes. Nothing was run on Linux. This is iteration 2 of at most 5.

In short: the two P2 findings of review 1 are closed. Each of the three mutants that passed every test in review 1 now fails a unit test, the expectations of the new rows and of the new test agree with the specification, and no product behaviour changed. The check is green and the freeze holds. Two new P3 findings concern the one new test that goes beyond what was asked, the test of the mode bits above the nine: one way of writing the fault it is there for still passes all 50 unit tests, and a row that it leaves out is left out without a word. Neither blocks.

## The findings of review 1

| Finding | Level | State | How it was checked |
| --- | --- | --- | --- |
| 1. No test holds the rule of single quotes for a backslash | P2 | **Closed** | The four rows are in `crates/pero-config/src/secret_text.rs:346-350` and `:460-461`. Read as Rust literals they are the lines `A='\'`, `A='made-up\'`, `A='a\\b'` with the values `\`, `made-up\`, `a\\b` (two backslashes), and the line `A='made\'up'` in the list of `AfterQuote`; all four are what E8 says. Mutant T81: 2 tests fail. Mutant T82: 1 test fails |
| 2. No test asks `names` of a child whose parent's file is not there | P2 | **Closed** | `names_of_a_child_fail_when_the_file_of_the_parent_is_not_there`, `crates/pero-config/src/secrets.rs:496-519`: `Read` with the space `prod`, the path of the file of `prod` as the space file has it, and the kind `NotFound` (D6, P3, F2 step 1, section 5.4). Mutant S64: that test fails |
| 3. The window between the look and the open | P3 | Closed as far as it was the developer's | The documentation of `EnvFileSecrets` (`secrets.rs:90-94`) and of `read` (`:219-221`) now says that the refusal holds only while the path does not change, and whose the folder must be. The window itself is task 135 and is not raised again. One remark for 135 and 302, no finding: the sentence names “the folder of a secrets file”; every folder on the path counts, and for a link the folders of what it leads to |
| 4. P8 against F3, and E8 against the reason of D10 | P3 | Open, for the designer | Untouched, as it should be |
| 5. The lists of the frozen cases have holes | P3 | Closed for the unit rows; the frozen lists are unchanged | The row `export<TAB>A=made-up-1` (`secret_text.rs:362`): mutant T21 fails 1 test. The new test of the mode bits: S29 in the form of review 1 and S66 each fail it. See findings 8 and 9 for what that test still lets through |
| 6. The unit tests of `secrets.rs` alone miss faults that the frozen tests catch | P3 | Open, backlog | Untouched |
| 7. The unit tests set a mode without reading it back | P3 | **Closed** | `Family::mode` (`secrets.rs:366-375`) reads the mode back and fails with a message that names the volume |

## Findings

No P0, no P1 and no P2 finding.

### P3

8. **P3. The new test of the mode bits reads the mode back through the constant that it tests, so the nine-bit constant passes every test.** `crates/pero-config/src/secrets.rs:379-383` (`keeps_mode` compares with `& PERMISSION_BITS`, the constant of the product code at `:20`) and `:526`, `:533` (the two `if`); specification 5.4 (“`mode` holds the twelve permission bits of the file, the mode `& 0o7777`”), F2 step 3; review 1, finding 5, mutant S29. With `const PERMISSION_BITS: u32 = 0o777;` (mutant S29c below) no mode above the nine reads back as kept, all four rows are left out, and the test is green without one assertion about the provider: 50 passed, 0 failed. The same fault written where the mode is taken (S29, the form of review 1 and of the developer) and written only into the error (S29e) is caught. What the surviving form changes is the number in `OpenToOthers` and in its message for a file with one of the three upper bits; no file is refused or accepted wrongly, which is why this stays P3. What closes it: the helper compares with the literal `0o7777`.
9. **P3. A row of that test that is left out is left out without a word.** `crates/pero-config/src/secrets.rs:521-542`; role rule “Unit tests cover the logic”; design review 1, finding 9 (a), which asked the same of the frozen case 29 and got the line `SKIPPED WITHOUT A CHECK`. This is the point the main session asked about; the section below has the reasoning. In short: on the two systems of the project no row is left out for the user that runs the check, so nothing is lost today, and the rows are extras for a P3 finding, so a skip does not block. It is still not good as it stands, because nobody can tell a run that tested four rows from one that tested none, and finding 8 is a case where that already happens. Either of two things closes it: the test fails with a message when a mode is not kept, through `Family::mode`, as every other mode in the file is set; or a skipped row writes one line to the handle of the standard error, as the frozen case 29 does.

## The skipped rows: what happens on Linux, and whether the skip is acceptable

**What the test does.** For each of `0o4640`, `0o4600`, `0o2600` and `0o1600` it sets the mode, reads it back, and runs the row only when all twelve bits read back as set. So a bit that the system drops cannot make a row assert against another mode than the one it names: the row is left out. “Passes without testing” can only mean a skip, never a check of the wrong mode.

**On this Mac.** All four rows run. Shown by a probe build in which the two `if` were assertions and the end of the test a panic: the panic at the end was reached (`target/cr2-132/mut/PROBE.unit.log`). The temporary folder has the group `staff`, of which the user is a member.

**On `ubuntu-latest`, as the user `runner`: I expect all four rows to run, and no bit to be dropped. This is reasoning, not a run.** `.github/workflows/check.yml` runs `scripts/check.sh` outside a container and sets no `TMPDIR`, so the folder is `/tmp/.tmpXXXXXX`, made by the test process.

- `set_permissions` is `chmod`. On Linux the owner of a regular file may set the set-user-id bit and the sticky bit; nothing drops them. So `0o4640`, `0o4600` and `0o1600` are kept.
- The set-group-id bit is the one that Linux drops without an error: `chmod` succeeds and clears it when the caller is not a member of the group of the file and has no `CAP_FSETID`. A file made in a folder without the set-group-id bit gets the group of the process that made it, so `runner` is a member and `0o2600` is kept.
- A mount with `nosuid` changes nothing: it stops the bits from working, not from being stored.

**Where a row would be left out.** A `TMPDIR` inside a folder with the set-group-id bit of a group that the user is not in (Linux drops the bit; macOS refuses the call, as far as I know its rule, which I did not run; only the row `0o2600`), and a volume that does not store these bits. Neither is the CI of this project or this Mac.

**The judgement.** A silent skip is acceptable here in the one sense that it does not block the task: the rows are extras, F2 step 3 is held for the nine bits by the frozen cases 27 and 28 on every system, and for the user of the check all four rows run on both systems. It is finding 9, P3, because the skip costs something that was not weighed: the test can be green for a reason that has nothing to do with the system, as finding 8 shows.

**The temporary folder.** The test ends with `family.mode("prod", 0o600)`. Removing a file needs the permission to write its folder and no mode of the file, and the test changes the mode of no folder, so the folder can be removed whatever mode the file is left in, also when an assertion fails halfway. Seen in the run of S66: the test failed with the file at `0o4600`, and its folder `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/.tmpPI98kY` was gone afterwards; so was the folder of the probe.

## What the developer reported, checked

- **No product behaviour changed: confirmed.** For both files, the text above `#[cfg(test)]` with the comment lines taken out is byte for byte the same at 2a4c2fd and at 46ff6df (`cmp`, 203 and 158 lines). Outside the test modules the commit adds two documentation passages in `secrets.rs` and nothing in `secret_text.rs`. The manifest, `Cargo.lock` and `tests/acceptance/` are unchanged. So the ten points of review 1 stand; the searches of the cases 71, 74 and 75 were repeated and give the same: no `unsafe_code` or `target_os`, no `log::`, `println!`, `eprintln!` or `dbg!`, and `expose` only at its definition, in documentation and below `#[cfg(test)]` (line 280).
- **The mutants.** Each was written by hand from the definitions of review 1 (`target/cr2-132/mutate.py`), applied alone to a clean tree, built with `cargo test -p pero-config --locked --lib --no-run`, and the built test binary was started itself under `perl -e 'alarm shift; exec @ARGV' 300`. The file was taken back with `git checkout --` after each build. No run reached its alarm.

  | Mutant | What it does | Result of the 50 unit tests |
  | --- | --- | --- |
  | none | The committed code, before and after the pass | 50 passed, twice |
  | T81 | In single quotes `\'` stands for a quote | 2 failed: `case_65_the_three_forms_of_a_value_and_the_names` (line 3 is `Unclosed`) and `case_65_every_fault_of_a_value_has_its_variant` (“a text that should be refused is read”) |
  | T82 | In single quotes `\\` stands for one backslash | 1 failed: `…three_forms…`, the value is `a\b` |
  | S64 | `names` passes over a file of the parent that is not there | 1 failed: `names_of_a_child_fail_when_the_file_of_the_parent_is_not_there`, the answer is `Ok(["OWN", "TOKEN"])` |
  | T21 | `export` is passed over only before a space | 1 failed: `…three_forms…`, line 3 is `NotAName` |
  | S29 | The mode is cut to nine bits where it is taken (review 1) | 1 failed: `the_three_bits_above_the_nine_are_reported_and_refuse_nothing` |
  | S29e | Only the mode in the error is cut to nine bits | 1 failed: the same test |
  | S29c | The constant `PERMISSION_BITS` is `0o777` | **0 failed**: finding 8 |
  | S66 | A bit above the nine refuses the file | 1 failed: the same test, `OpenToOthers` for the mode `0o4600` |

  The numbers of the developer are confirmed: T81 two tests, T82 one, S64, T21, S29 and S66 one each.
- **The new tests themselves.** None holds a real secret: the new values are `\`, `made-up\`, `a\\b`, `made-up-1` and those of `Family`, all plainly made up. None reads the time, the environment or the network, starts a thread or a process, or touches a path outside its `tempfile` folder; the one rename goes from `<t>/secrets/prod.env` to `<t>/secrets/away.env`. What a failing test prints is a `LineFault` (a line number and a `SecretLineError`), the result of `names` (names, or the error with the space, the path and the mode), and, in the helper `line_gives` that review 1 already read, the made-up pairs of the test itself. No error says anything new: the product code is unchanged.
- **`notes.md`, “Development, iteration 2”: accurate.** It says itself that a row is left out without a word. Its line for S29 holds for the form it ran.

## Runs

All on the committed code 46ff6df unless a mutant is named, each with a time limit and its output in a file under `target/cr2-132/`.

| Run | Result |
| --- | --- |
| `scripts/check.sh`, whole, on the unchanged tree, before any mutant | Exit 0, “all checks passed”; 1 572 tests passed, 0 failed, 0 ignored, in 45 result lines. In it: the unit tests of `pero-config` 50, `config_secrets` 64, `config_main` 62, `config_spaces` 72. Case 29 printed no line about skipping itself |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning. The first run finished from the cache, so I ran `cargo clean -p pero-config -p pero-acceptance --target x86_64-unknown-linux-gnu` and ran it again: it printed `Checking pero-acceptance` and `Checking pero-config`, exit 0 |
| The unit test binary of `pero-config`, started directly, without a mutant | 50 passed, before the first mutant and after the last |
| The nine builds with a mutant or the probe | The table above |
| `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock crates/pero-config/Cargo.toml` | Nothing, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | `M tests/acceptance/Cargo.toml` and the eight added files of `tests/acceptance/tests/config_secrets/`, nothing else |
| `git diff --exit-code origin/main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/src crates/pero-config/Cargo.toml` | Nothing, exit 0 |
| `cargo tree -p pero-config -e normal --locked` | None of `log`, `tokio`, `pero-platform`, `clap` |

The developer's numbers (50, 64, 62, 72 and 1 572) are confirmed.

## Not run

- Nothing on Linux. What the new test does there is reasoned above; the first real run is the check on GitHub.
- No new fuzz pass and no full mutation pass: the product code is the one that review 1 fuzzed and mutated, byte for byte outside comments.
- The frozen tests were not run against the mutants; they ran once, inside `scripts/check.sh`, against the committed code.
- The user id 0 and a volume that ignores modes, as before.

## Left behind

- No source file is changed: `git status --porcelain` and `git diff --stat` were empty after every mutant and before this file was written. The last build of the unit tests is one of the committed code.
- No process: `pgrep -fl 'pero_config-|config_secrets-'` showed nothing of this worktree after the passes. I sent no signal.
- I ran no `rm` and wrote no deletion. `cargo clean -p pero-config -p pero-acceptance --target x86_64-unknown-linux-gnu` removed build output of the Linux target only (11 491 files). The temporary folders of the test runs removed themselves.
- Scratch, ignored by git and removed by `cargo clean`, all below `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/cr2-132/`: `check.log`, `check.exit`, `clippy-linux.log`, `clippy-linux-clean.log`, `tree.log`, `dev2.diff`, `mutate.py`, `run_mutant.sh`, the four files `secrets.before.code`, `secrets.after.code`, `secret_text.before.code`, `secret_text.after.code`, and the folder `mut/` with, for each of `BASE`, `T81`, `T82`, `T21`, `S64`, `S29`, `S29e`, `S29c`, `S66` and `PROBE`, the files `<id>.build.json`, `<id>.build.log`, `<id>.binary`, `<id>.unit.log` and, for all but `BASE`, `<id>.diff` and `<id>.diffstat`, and `BASE-before.unit.log`.
