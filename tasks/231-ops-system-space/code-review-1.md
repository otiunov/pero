Verdict: changes requested

# Code review 1 of 231-ops-system-space

Reviewed: the local diff `origin/main...HEAD` of the branch `task/231-ops-system-space` at `41bbef3` (main is `e354354`), and in it the product code since the freeze, `git diff 71f92c8 41bbef3 -- crates/pero-ops`, against `spec.md` (design 3), `test-cases.md`, `prune.yaml`, the three design reviews, `notes.md`, the section `## 231-ops-system-space` of `docs/open-questions.md`, the concept sections on the layout and the configuration, spaces, cleanup and retention, the workflow version, the preflight check, pausing, notifications, access and secrets, and `CLAUDE.md`. I changed no code, no test and no specification.

The product code has no finding above P3: every statement of the sections 5 and 6 of the specification (W1, V1 to V7, N1, N2, E1 to E13, C1 to C4) is met by `crates/pero-ops/src/system.rs` and `crates/pero-ops/src/lib.rs`, nothing is built beyond them, no design rule and no code rule is broken, and `scripts/check.sh` is green.

The verdict is for the tests. Of 18 faults that I seeded into a scratch copy of the product code, 4 break a statement of the specification and pass both the 9 unit tests of the task and the 41 frozen tests. The main session set the level for this review: a survivor that breaks a statement is at least a P2 on the tests. All four can be closed in `crates/pero-ops/src/system/tests.rs`, which is the developer’s file. The frozen tests need no change, and nothing goes back to specification review.

## Findings

### P0, P1

None.

### P2

- **F1, P2, tests.** `crates/pero-ops/src/system/tests.rs:34-43` and `:747-770` (unit case 62, the part of case 52); the line that it should hold is `crates/pero-ops/src/system.rs:93`. V7: “An entry of `config.vars()` is left out when its key is `PERO_EXE_VAR` or begins with the six characters `PRUNE_` … Every other entry is taken”. No test has a key of the main file that begins with `PERO_EXE` and goes on: with the comparison for equality replaced by `starts_with(PERO_EXE_VAR)` (fault 6), all 9 unit tests and all 41 frozen tests pass, while a variable of the main file such as `PERO_EXE_DIR` is kept from the system space and reported as a name of the daemon. The tests hold the edge of the prefix `PRUNE_` from both sides (`PRUNES`, `MY_PRUNE_X`) and the edge of the name `PERO_EXE` from one side only.
- **F2, P2, tests.** `crates/pero-ops/src/system/tests.rs:787-800` (unit case 62, the part of case 53 (b)); the line that it should hold is `crates/pero-ops/src/system.rs:122`. N1: “Nothing else of an entry is looked at: not its `run`, its `workdir` or its `timeout`”; A3 and section 3: a command whose `workdir` starts with `./` is taken. The only working directory of a command in any test is `tools`: with a command that names no secret and whose `workdir` starts with `./` left out and counted in `with_secrets` (fault 7), all tests pass. A3 decides exactly this command the other way, on purpose, and the fault would make the log line of section 7, step 3, say that a command names a secret when it names none.
- **F3, P2, tests.** `crates/pero-ops/src/system/tests.rs:664-694` (unit case 61); the lines that it should hold are `crates/pero-ops/src/system.rs:285-289`. E11: “A report passes when its `findings` are empty”; `CLAUDE.md`, design rules: “A workflow version that fails the preflight check is never accepted”. The reports of case 61 have a finding of the layer `environment` and one of the layer `probe`, and none of the layer `file` in a report that names both layers: with `passes` taking the findings of the layer `file` as none (fault 8), all tests pass. The real check returns no such report today, because a finding of layer 1 ends it with the layer `file` alone (frozen case 59 (a)), so this is the class of the probe fault of step 2a, which case 61 now holds. `ensure_built_in` takes any function as its check (D19), so `passes` is the whole gate, and it is held for two of the three layers.
- **F4, P2, tests.** `crates/pero-ops/src/system/tests.rs:352-360` and `:380-386` (unit case 33, the parts of the cases 10 and 11); the line that it should hold is `crates/pero-ops/src/system.rs:75`. V3: the text is refused when “`char::is_control` is true for a character”, and “Nothing else is looked at”; V2: “the text unchanged”; `CLAUDE.md`, “Paths”: Pero works with UTF-8 paths. Every path that a test expects to be taken is ASCII: with the refusal widened to every character outside ASCII (fault 18), all tests pass, and a daemon installed below a folder with such a name would get no variables for its system space (section 7, step 2) and so never a cleanup workflow. Case 33 holds the control characters above U+007F as refused (U+0085, U+009F) and no other character above U+007F as taken.

Each of the four is closed when a unit test of `pero-ops` fails for the fault: a key of the main file such as `PERO_EXE_DIR` that is a pair and is not in `reserved`; a command without a secret whose `workdir` starts with `./` among `commands`; a report with both layers and one finding of the layer `file` that is `Refused`; a path with a letter outside ASCII that is taken unchanged.

### P3

- **F5, P3, code.** `crates/pero-ops/src/system.rs:32` and `crates/pero-ops/src/prune/settings.rs:24`; D12, V5, V7. Two constants of the crate are named `RESERVED_PREFIX`, with the values `PRUNE_` and `PERO_VAR_PRUNE_`, and neither is built from the other or from `STEP_VAR_PREFIX`, though V5 holds only while the second is `STEP_VAR_PREFIX` followed by the first. The frozen cases 12, 13 and 52 hold the consequence, so a change of one alone is caught; one name for two values in one crate is a trap for a reader.
- **F6, P3, tests.** `crates/pero-ops/src/system/tests.rs:503` and `:550` (unit cases 36 and 37); E5, E6. The two tests compare the text of the cause with the wording of errors of `pero-state` (`the accepted copy d/v1.yaml is not UTF-8 text`, `there is no next one`). E5 and E6 ask that the error of the store is the source, which the `matches!` on the field in the same tests already holds; a change of wording in `pero-state` would break a test of `pero-ops`.
- **F7, P3, tests.** `crates/pero-ops/src/system/tests.rs:84-92`; T1 (“No test names a real data root”). The three roots of `config()` are the fixed texts `/srv/pero/spaces`, `/srv/pero/apps` and `/srv/pero/data`. Nothing opens them: `system_vars` and `step_vars` read them as texts, and the store of case 38 lies in a `TempDir`. Roots below a `TempDir` of the test would keep the letter of T1 and would stay harmless if such a configuration were ever handed to a store or to a cleanup.

The P3 points of design review 3 stay where that review put them; I reopen none.

## What the main session asked in particular

### 1. The gate

Sound, by reading and by the seeded faults 2, 8, 9, 10, 11 and 17.

- `ensure_built_in` is the only place of the crate, outside tests, that calls `accept_workflow` (`crates/pero-ops/src/system.rs:270`); the crate writes a workflow nowhere else and names `std::fs` nowhere in the module.
- The order is fixed by the code, with one way to the write: the read, once and first (lines 229 to 236); an error of the read returns `Unreadable` (E5); a version that is there returns `Kept` (lines 237 to 249, E4); only for `Ok(None)` the check is called, once, with `yaml.as_bytes()` (line 250, E11, E13); a report that does not pass returns `Refused` (lines 251 to 257, E12); then the one `accept_workflow`, without a base version (lines 268 to 276, E2). `passes` (lines 285 to 289) asks for no finding and for both layers `file` and `environment`.
- The check is called only when the workflow is missing: the unit cases 35 and 36 pass a check that fails the test when it is called, and the list of calls of the fake store holds the read alone.
- A refusal leaves nothing: after the read, no method of the store is called, and the read of `FileStore` creates nothing. The frozen case 56 compares the tree of an empty data root, which holds no entry afterwards, not even a folder. The next call finds `Ok(None)` again and checks again (D8; frozen case 58 writes the version 1 at the second call).
- The store already holds the workflow with another hash: `Kept`, with `EarlierBuiltIn` when the record came through `built_in` and `Changed` otherwise; nothing is written (frozen cases 16, 17, 18, 24; unit case 35).
- A version written by a reload: `Changed`, or `Current` when its hash is the hash of the text; nothing is written (unit case 35; fault 3).
- Half written. A copy `v<n>.yaml` without a record, which is what an interrupted accept leaves before its last write: the store answers `Ok(None)`, the check is called again, and the accept writes the copy anew and the record. A record without its copy: `CopyMissing`, so `Unreadable`, and nothing is written (frozen case 19; fault 17). A record that is cut short or no JSON: `Document`, so `Unreadable`.
- What the function cannot hold: that the function it is given is the real check (D19), and that nobody writes between its read and its write (E10). Both are the daemon’s, see point 7.

### 2. Secrets and variables

Sound.

- No secret value can reach a pair, a command, an error or a `Debug` form. `system_vars` reads `config.vars()` and `step_vars(config)` and nothing else of the configuration; its error holds the text of the executable alone, written with `{value:?}`, so a control character stays escaped on one line. `system_notify` copies the commands whose `secrets` are empty, and `with_secrets` holds places, neither a name nor a value. `EnsureError` holds the two names, the error of the store (paths and names) and, in `Refused`, the report of the check, whose messages can name a secret, as `the secret CHAT_TOKEN is not defined in the space system` does, and never hold a value.
- The filter is exactly V7 (`crates/pero-ops/src/system.rs:93`): the key `PERO_EXE`, and every key that begins with `PRUNE_`. `PRUNES` and `MY_PRUNE_X` are taken. A `VarName` is upper case only, so there is no second spelling. A key `PRUNE_KEEP_RUNS` of the main file can not become a pair: the pair of that name comes from `step_vars` alone, so from the rule of the daemon (frozen cases 12, 13 and 52, unit case 62).
- Every key comes once: `PERO_EXE`, then the keys of `step_vars`, which all begin with `PRUNE_`, then keys of a map that are neither.
- `reserved` is right: `config.vars()` is a `BTreeMap`, so the keys come in their order, and `PERO_EXE` of the main file is in the list (fault 13).
- Control characters: `char::is_control`, after the empty text and before the missing `/` (V3; faults 1 and 14). The values of the pairs hold none (V4): the configuration refuses one in a path and in a text.

### 3. The five surviving faults of step 2a

Seeded and run, each alone. Each fails its unit test; none is held by the frozen target, as step 2a found.

| Fault | Unit tests of the task | Frozen target |
| --- | --- | --- |
| U+0085 not refused (`char::is_ascii_control`) | case 33 fails | 41 passed |
| A finding of the layer `probe` does not refuse | case 61 fails | 41 passed |
| `through` `Reload` reported as `EarlierBuiltIn` | case 35 fails | 41 passed |
| Another message of `EnsureError::Unreadable` | case 36 fails | 41 passed |
| Another message of `EnsureError::NotAccepted` | case 37 fails | 41 passed |

### 4. The tests that go beyond their cases

Each rests on a statement of the specification. None pins something that the specification leaves open, so there is no finding for specification review.

- Unit case 33, U+0085 and U+009F: V3 names `char::is_control`.
- Unit case 61, the finding of the layer `probe`, the layer `environment` alone and no layer: E11, “its `findings` are empty and its `layers` hold both”.
- Unit case 35, five copies: E4, the hash first, then `through`.
- Unit cases 36 and 37, the exact messages of `EnsureError`: the texts of section 5.4 and of E5, E6 and E12. The texts of the causes are another matter, F6.
- Unit case 62, every key once with the rules set: V2.
- Frozen cases 17, 18 and 24: the user, the way `apply`, the source root and the times are values of the setup of the test, and what is asserted is E4 and E8. Case 24 also reads the two other workflows back: E8.
- Frozen case 28: “name” read as exactly one finding with `PERO_EXE` and exactly one with `PRUNE_DATA_ROOT` in its message is W4; the exit code “not 0” is W8.
- Frozen case 60: the first line holds the text of the data root: V6.

### 5. Seeded faults

18 faults, one at a time, in a scratch copy of the tree with a build folder of its own. One build held all of them as branches, and a variable of the test process turned one on. Each ran against the unit tests of the task (9) and the frozen target `ops_system_space` (41). With none turned on: 9 passed and 41 passed. **14 were caught, 4 survived both.**

| No | Fault | Statement | Unit tests of the task | Frozen target | Result |
| --- | --- | --- | --- | --- | --- |
| 1 | U+0085 and the other control characters above U+007F are not refused | V3 | 33 fails | passes | caught |
| 2 | A finding of the layer `probe` does not refuse | E11 | 61 fails | passes | caught |
| 3 | `through` `Reload` reported as `EarlierBuiltIn` | E4 | 35 fails | passes | caught |
| 4 | Another message of `Unreadable` | E5, section 5.4 | 36 fails | passes | caught |
| 5 | Another message of `NotAccepted` | E6, section 5.4 | 37 fails | passes | caught |
| 6 | A key of the main file that begins with `PERO_EXE` is reserved, not only the key `PERO_EXE` | V7 | passes | passes | **survived**, F1 |
| 7 | A command without a secret whose `workdir` starts with `./` is not taken | N1, A3 | passes | passes | **survived**, F2 |
| 8 | A finding of the layer `file` does not refuse when both layers are named | E11 | passes | passes | **survived**, F3 |
| 9 | A report of the layer `environment` alone passes | E11 | 61 fails | 57 fails | caught |
| 10 | Another message of `Refused` | E12 | 61 fails | 56 fails | caught |
| 11 | The accept is called with the base version 0 | E2 | 34, 37, 38 fail | 17 tests fail, case 14 first | caught |
| 12 | `Current` decided by the text of the copy and not by the hashes | E4 | 35 fails | passes | caught |
| 13 | `PERO_EXE` of the main file left out without a word in `reserved` | V7 | 62 fails | 52 fails | caught |
| 14 | Another message of `NotAbsolute` | V3, section 5.2 | 33 fails | 10 fails | caught |
| 15 | The places of `with_secrets` counted from 1 | N1 | 62 fails | 53 fails | caught |
| 16 | The variables of the main file before the pairs of `step_vars` | V2 | 62 fails | 51, 52 fail | caught |
| 17 | A missing copy taken as a missing workflow, so the definition is written over the record | E5 | passes | 19 fails | caught |
| 18 | A path with a character outside ASCII is refused | V3, V2 | passes | passes | **survived**, F4 |

Fault 12 is the same answer under `FileStore`, which compares the hash of the copy itself, so only the fake store of the unit tests can tell it.

Not seeded, as the main session ruled: anything that hands `pero prune` a root outside a sandbox, and a command that names the program `pero` itself. None of the 18 touches the text of the definition, and in each of them the keys `PRUNE_` of the main file stay out of the pairs. By reading, the fault that passes those keys on fails in the test process in the frozen cases 12 (a key comes twice), 13 (c) and (d) (`from_step` no longer answers as `from_config`) and 52 (the exact pairs and `reserved`), and in unit case 62; in case 60 `PruneSandbox` refuses the value `/` before it starts anything.

### 6. The rules of `CLAUDE.md`

They hold.

- Errors: `SystemVarsError` and `EnsureError` are `thiserror` enums of the crate, not `#[non_exhaustive]`, with the failing values in their fields. No `anyhow`, no `Box<dyn Error>` and no `String` as an error in a signature. The messages start in lower case, end without a full stop, name the value (the text of the executable; the workflow and the space) and hold no secret value.
- The two boxed sources are sound. E5 and E6 ask for the error of the store “in a box, as its source”. A `Box<E>` of an error is an error that shows the text of `E` and passes on the source of `E`, so `source()` and the chain of texts are what they would be without the box (the unit cases 36 and 37 read the cause through `source()`). One thing to know for 300: the value behind `source()` is the box, so typed access goes through the field, as the tests do, and not through a `downcast_ref` to the error of the store.
- No `unwrap`, `expect` or panic outside tests; no `unsafe`; no `cfg(target_os)`; nothing printed and nothing logged; no clock, `now` is an argument; no randomness; no process.
- Nothing of the file layout: the module names no path below the data root and calls two methods of `WorkflowStore`, through generics. The text reaches the store as it is embedded, byte for byte. `include_str!` is a read at build time.
- Hooks and notifications: the definition has no hook and no `notify` block, so it extends the default of its space; `system_notify` only chooses among the default commands of the daemon. Nothing gives a hook a space default.
- The manifest of the crate and the lock file are unchanged; `pero-ops` names `pero-preflight` and `pero-workflow` nowhere.
- The change stays in `pero-ops`, the task folder and the section of the task in `docs/open-questions.md`. `git diff --exit-code 71f92c8 HEAD -- tests/acceptance` finds no difference.

### 7. What only 300 and 142 can show

No case of this task holds any of the following; each is a requirement of section 7 or 8, for the designs of 300 and of `142-config-system-space` and for the integration tester.

- That the daemon passes the real check. `ensure_built_in` writes behind whatever function it is given: a daemon that passes a check that always passes breaks the rule “A workflow version that fails the preflight check is never accepted” and no test of this task fails. The case of section 7 with an apps root that does not exist, and no `system/prune` after the start, is the one that holds the wiring.
- That the check sees the system space as it is: its variables, no secret, its two lists, the main apps root (section 7, steps 4 and 6).
- The order of the start: the reads before the bind, the write after the bind and before the first connection, so that E10 holds and a second daemon never reaches the call.
- That the path given to `system_vars` is the one of `std::env::current_exe()`, as UTF-8 text and absolute.
- The log lines: for every key of `reserved`, for every place of `with_secrets`, and for `Created`, `Kept`, `Refused`, `Unreadable` and `NotAccepted`; and that none of these refuses the start (D15).
- The system space as a `Space`, R1 to R8: the pairs and the two lists taken exactly, `schedules_on` true whatever the daemon sets, no secrets, managed by the API, its own place in `all`.
- Access: an administrator sees the space, and nobody else does.
- That the scheduler starts `system/prune` at 04:30, and not a second run beside one that works.
- The real `pero prune --step` as the step, under a daemon of a `Sandbox`: the run ends `success`, its log is the report, and the run itself is still there afterwards.
- That a failed and a recovered cleanup run start the default command that names no secret, once the engine runs notifications.

## The check and the commands of the test cases

- `scripts/check.sh`: green, 90 test programs, 4360 tests passed, 0 failed, 0 ignored.
- `cmp crates/pero-ops/src/system/prune.yaml tasks/231-ops-system-space/prune.yaml`: no difference. `shasum -a 256`: `70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba`, the hash of section 4.
- `git diff --exit-code 71f92c8 HEAD -- tests/acceptance`: no difference. Outside `tasks/`, the branch changes `crates/pero-ops/src/lib.rs`, adds `crates/pero-ops/src/system.rs`, `crates/pero-ops/src/system/prune.yaml` and `crates/pero-ops/src/system/tests.rs`, changes `docs/open-questions.md` and adds the nine files of `tests/acceptance/tests/ops_system_space/`. No manifest and no lock file.
- The searches of the reading cases: `crates/pero-ops/src/system.rs` holds none of `std::fs`, `std::process`, `std::env`, `target_os`, `unsafe`, `log::`, `println`, `eprintln`, `dbg!`, `pero_preflight`, `pero_workflow`, `Clock`, `SystemTime`, `Instant`, `unwrap`, `expect(`, `panic`, `getrandom`. The frozen target holds none of `pero_exe`, `get_program`, `get_envs`, `current_exe`, `Command::`, `process::`.

## What ran

**macOS**, the committed code at `41bbef3`:

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first on the worktree, and again alone and first on the scratch copy: 1 passed each time.
- `scripts/check.sh`, once: green.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no finding.
- In the scratch copy: the unit tests of the task and the frozen target, once with no fault and once for each of the 18 faults. 38 runs.
- The `pero` binary was started only by the tests: as `pero wrapper` through the launcher of the harness and as `pero prune --step` through `PruneSandbox`. Never by hand.

**Linux**, a container of `ubuntu:26.04` under Docker (kernel 7.0.12-linuxkit, aarch64, `rustc` 1.101.0, as an ordinary user with the id 1001, the worktree mounted read-only, the temporary folders on tmpfs), the committed code, once:

- `cargo test --locked --offline -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test --locked --offline -p pero-ops`: 67 passed, the 9 of the task among them.
- `cargo test --locked --offline -p pero-acceptance --test ops_system_space`: 41 passed.
- No `.pero` folder in the home folder of the user before or after, and no process of the user left.

Free disk on the Mac: 58 GiB at the start, 54 GiB before the scratch build folder was cleared.

## What did not run

- No daemon. The sections 7 and 8 of the specification are by reading; see point 7.
- `scripts/check.sh` as a whole on Linux, and any seeded fault on Linux. The container is aarch64; the required check of the pull request runs on x86-64, for which only the lint ran here.
- The fault that passes the `PRUNE_` keys of the main file on, and a command that names `pero`: not seeded, judged by reading.
- Section 10, lightness: by reading. The tree has no lightness test yet.
- Nothing was refused by the permission check in this session.

## Leftovers

Recorded in `notes.md`, section “Code review 1”: the scratch folder `target/cr1-231/` of the worktree, which is ignored by git, with its build folder cleared by `cargo clean`; and the empty folder `u231` in the Docker volume `pero-linux-target-137`, cleared by `cargo clean` inside the container. Nothing was removed with `rm`, no container is left, and nothing that I started still runs.
