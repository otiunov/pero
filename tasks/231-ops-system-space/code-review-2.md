Verdict: approved

# Code review 2 of 231-ops-system-space

Reviewed: what development 2 changed, `git diff fd1b0d7 559eb8e`, on the branch `task/231-ops-system-space` at `559eb8e` (main is `e354354`): `crates/pero-ops/src/system/tests.rs`, seven lines of `crates/pero-ops/src/system.rs` and the section “Development 2” of `notes.md`; against `code-review-1.md`, `spec.md` (design 3) and `CLAUDE.md`. I changed no code, no test and no specification.

No P0, no P1 and no P2 finding is open. The four P2 findings of review 1 are closed: each of my four faults, seeded again in the form of review 1, now fails one unit test. F5 and F6 are closed. F7 stays a P3 for the backlog. The changed lines hold no new finding above P3.

## The findings of review 1

| Finding | Level | State | The fault of review 1, seeded again | What fails now |
| --- | --- | --- | --- | --- |
| F1 | P2 | closed | Fault 6: a key of the main file that begins with `PERO_EXE` is reserved | Unit case 62, at the comparison of the pairs, `crates/pero-ops/src/system/tests.rs:808` |
| F2 | P2 | closed | Fault 7: a command without a secret whose `workdir` starts with `./` is not taken | Unit case 62, at the comparison of the commands, `crates/pero-ops/src/system/tests.rs:856` |
| F3 | P2 | closed | Fault 8: a finding of the layer `file` does not refuse when both layers are named | Unit case 61: the fake store fails the test, `accept_workflow was called without an answer`, `crates/pero-ops/src/system/tests.rs:193` |
| F4 | P2 | closed | Fault 18: a path with a character outside ASCII is refused | Unit case 33, at the answer for the first of the two new paths, `crates/pero-ops/src/system/tests.rs:394` |
| F5 | P3 | closed | none | The constant is `DAEMON_KEY_PREFIX` now |
| F6 | P3 | closed | none | The cases 36 and 37 compare with an error that the test builds |
| F7 | P3 | open, backlog | none | Left as it was, and one new line joins it |

With each of the four faults on, 8 of the 9 unit tests of the task pass and 1 fails, the one of the table. With none on, 9 pass. This is what the developer reports, seen here in runs of my own.

### The new assertions and their statements

Each rests on the statement that review 1 named, and none pins something that the specification leaves open.

- **F1** (`crates/pero-ops/src/system/tests.rs:801-819`). A main file with the keys `PERO_EX`, `PERO_EXE`, `PERO_EXE_DIR` and `PERO_EXECUTABLE`: the three other keys are pairs and `reserved` is `PERO_EXE` alone. V7: a key is left out when it “is `PERO_EXE_VAR`”, and “Every other entry is taken”. `PERO_EX` holds the other direction of the comparison, a key that is a part of the name. The order of the three pairs, `PERO_EX`, `PERO_EXECUTABLE`, `PERO_EXE_DIR`, is the order of the keys of V2: a `VarName` is ordered as its text, and `C` comes before `_`.
- **F2** (`crates/pero-ops/src/system/tests.rs:851-857`). Of a command with a secret and a command without one, both with the `workdir` `./tools`, the second alone is taken and `with_secrets` is `[0]`. N1: the entries whose `secrets` are empty are taken, the places of all others are counted, and the `workdir` is not looked at; A3 and section 3 name this very command as taken.
- **F3** (`crates/pero-ops/src/system/tests.rs:705-711`). One more report in case 61: the layers `file` and `environment` and one finding of the layer `file`, with the answer `Refused` and the list of calls `read`, `check`. E11: “A report passes when its `findings` are empty”, whatever the layer of a finding.
- **F4** (`crates/pero-ops/src/system/tests.rs:388-404`). Two paths with characters outside ASCII, one with a Latin letter above U+009F, one with Chinese and Cyrillic letters, a space and a character outside the basic plane: each is taken, the pairs are the two of the daemon with the text unchanged, and `reserved` is empty. V3 refuses a text for a character for which `char::is_control` is true and says “Nothing else is looked at”; V2 says “the text unchanged”. None of these characters is a control character.

### F3: the failure by a panic of the fake store

Sound, and no change is asked. The fake store of the unit tests fails the test at the moment `accept_workflow` is called without an answer prepared for it, so a write that is attempted is the failure itself, and nothing after it can hide it. The case holds the same statement a second and a third time with assertions: the answer is taken with `unwrap_err`, and the list of calls is compared with exactly the read and the check (`crates/pero-ops/src/system/tests.rs:752-755`), so a fake store that answered the write would fail the test there. A panic is the way a test fails under `CLAUDE.md` (“a test uses `panic!`”), and the message names the cause. It does not say which of the six reports of the loop it was; a reader finds that with one look, and I record no finding for it.

### F5, F6, F7

- **F5, closed.** The private constant of `crates/pero-ops/src/system.rs:33` is named `DAEMON_KEY_PREFIX`; its value `PRUNE_` and its one use (line 94) are as before, and its comment now says how it stands to the prefix of the settings of the cleanup, which is true: `STEP_VAR_PREFIX` is `PERO_VAR_`, and the constant of `crates/pero-ops/src/prune/settings.rs:24` is `PERO_VAR_PRUNE_`. The behaviour is unchanged, by reading and by the frozen target, 41 passed on both systems. The two values are still two literals; the frozen cases 12, 13 and 52 hold what follows from them, as review 1 said, and nothing more is asked.
- **F6, closed.** The unit cases 36 and 37 compare the text of the cause with the text of an error of the store that the test builds itself (`crates/pero-ops/src/system/tests.rs:521-524` and `:566-573`). No wording of `pero-state` is left in the tests of `pero-ops`. The messages of `EnsureError` are still compared word for word: the faults 4 and 5 of review 1 fail the cases 36 and 37 as before.
- **F7, P3, open for the backlog.** `crates/pero-ops/src/system/tests.rs:84-92`; T1. The three roots of `config()` are still the fixed texts `/srv/pero/…`, which nothing opens. One new line is of the same kind: the second path of F4 (line 392) begins with `/Users/` and so has the shape of a home folder of macOS, of a user that does not exist. It is test data, a text that `system_vars` is given and that nothing opens; it is not a path of any machine of the loop and holds no name of a person. By the letter of T1 (“No test names … a home folder”) a path below `/opt` would serve the same. It does not block.

## What else changed

Nothing. `crates/pero-ops/src/system.rs` differs from review 1 in the name of the constant, its use and one sentence of its comment; no seeded fault of development 2 is left in it, and the worktree is clean. `crates/pero-ops/src/system/prune.yaml` is unchanged and equal to `tasks/231-ops-system-space/prune.yaml`. `git diff --exit-code 71f92c8 559eb8e -- tests/acceptance` finds no difference. No manifest and no lock file changed. The new test lines use no network, wait for no time, start no process and write only into temporary folders.

## Seeded faults

In the scratch copy of review 1, brought to the new head, with the product file of the new head carrying the same 18 switches as in review 1; one build, one fault turned on per run. The forbidden fault, and a command that names `pero`, were not seeded in any form: none of the 18 lets a key `PRUNE_` of the main file into the pairs, and none touches the text of the definition.

- The four survivors of review 1 (faults 6, 7, 8 and 18): each fails one unit test now, as the table above says.
- The other 14, to see that the changed tests still hold what they held: 13 fail the same unit tests as in review 1 (faults 1, 2, 3, 4, 5, 9, 10, 11, 12, 13, 14, 15, 16). Fault 17, a missing copy taken as a missing workflow, passes the unit tests as before and fails the frozen case 19, which I ran again with it.

So of the 18 faults, 17 are held by the unit tests of the task and 1 by the frozen target. None survives.

## What ran

**macOS**:

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- The scratch copy `target/cr1-231/copy` was brought to the new head by copying the two changed source files from the worktree; a comparison of `crates` and of `tests` with the worktree finds only the built pages of the dashboard, which are no sources. This saved a second copy. The build folder was a new one, `target/cr2-231/build`.
- At the new head, with no fault and the files as they are committed: `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first, 1 passed; `cargo test -p pero-ops`, 67 passed, the 9 of the task among them; `cargo test -p pero-acceptance --test ops_system_space`, 41 passed.
- With the switches: the unit tests of the task once with no fault and once for each of the 18 faults, and the frozen target once with fault 17. 20 runs.
- In the worktree, with the scratch build folder: `cargo fmt --all -- --check`, no difference; `cargo clippy -p pero-ops --all-targets --locked -- -D warnings`, for this Mac and for the target `x86_64-unknown-linux-gnu`, no finding.
- The `pero` binary was started only by the tests. Never by hand.

**Linux**, a container of `ubuntu:26.04` under Docker (kernel 7.0.12-linuxkit, aarch64, `rustc` 1.101.0, as an ordinary user with the id 1001, the worktree at the new head mounted read-only, the temporary folders on tmpfs), once:

- `case_67` of `ops_wire_prune`, alone and first: 1 passed.
- `cargo test --locked --offline -p pero-ops`: 67 passed.
- `cargo test --locked --offline -p pero-acceptance --test ops_system_space`: 41 passed.
- No `.pero` folder in the home folder of the user before or after, and no process of the user left.

Free disk on the Mac: 73 GiB at the start, 82 GiB before the builds and the container, 84 GiB at the end.

## What did not run

- `scripts/check.sh` as a whole: the main session asked for it only with a reason, and I found none. What it would add for a renamed private constant and test lines is the format check and the lint, which ran for `pero-ops`; the developer reports the whole check green at this head, and the integration tester runs it next.
- The frozen target with the 17 other faults: its files are unchanged, and review 1 has those runs.
- No seeded fault on Linux, and not the whole workspace on Linux. The container is aarch64; for x86-64 only the lint ran.
- No daemon: the sections 7 and 8 of the specification are as point 7 of review 1 left them, for 300, for `142-config-system-space` and for the integration tester.
- Nothing was refused by the permission check in this session.

## Leftovers

Recorded in `notes.md`, section “Code review 2”: the scratch folders `target/cr1-231/` and `target/cr2-231/` of the worktree, ignored by git, with the build folder cleared by `cargo clean`; and the empty folder `u231` in the Docker volume `pero-linux-target-137`. Nothing was removed with `rm`, no container is left, and nothing that I started still runs.
