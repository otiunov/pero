Verdict: approved

# Integration tests 1 of 133-config-access

Tested: the task branch `task/133-config-access` at head 7e4a7f1 (code review 1 approved), in the task worktree, on the committed tree; `git status --porcelain` was empty before this file. The branch holds main 9e0a27d; main is now d602b7c (112-state-logs). `git merge-tree --write-tree origin/main HEAD` exits 0, so the update with main merges cleanly; the update itself and the check after it belong to the publishing step. Machine: macOS on arm64, the toolchain of `rust-toolchain.toml`. Nothing ran on Linux.

In short: everything passed. `scripts/check.sh` is green with 2 291 tests. The new target `config_access` passed 42 of 42 in each of twelve runs. The frozen targets of the neighbours and the end-to-end skeleton pass. A probe of my own built the `AccessMap` of 140 from what `pero-config` loads, with the six lines of section 10, and every answer of the authorizer is the one that 133 and 140 promise together. The real binary does not read the main file yet (spec section 1: nothing of this task is wired into the binary, that is 300), so a main file with a valid or a faulty `[administrators]` changes nothing for the daemon or for `pero run`. That is what the specification says, not a finding.

## Findings

No P0, P1, P2 or P3 finding. No test failed, so nothing is flaky and no failure comes from merged code.

One observation for the person and for 300, which is no finding of this task: today `pero` reads no configuration file at all (`crates/pero/src/settings.rs` is the stub of 020, and the crate `pero` does not depend on `pero-config`). So `PERO_CONFIG` has no effect yet, and a faulty `[administrators]` in a main file does not stop any command. D13 and A7 (a client stops on a fault of the key) take effect only once 300 and the clients 152 and 153 load the main file through `pero-config`. Section 6 below shows it.

## 1. `scripts/check.sh` (case 48)

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `perl -e 'alarm shift; exec @ARGV' 3000 scripts/check.sh` | 0 | “all checks passed”. Every step ran: the dashboard install, its linter, types, tests and build, `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked`. 57 `test result` lines: 2 291 passed, 0 failed, 0 ignored, the same count as the developer and the reviewer. The line of case 42 is printed | `target/it1-133/check-1.log` |

## 2. The target `config_access` (cases 54 and 55)

Built with `cargo test -p pero-acceptance --locked --test config_access --no-run` (exit 0), then the binary `target/debug/build/pero-acceptance/70ff5b554fef19b0/out/config_access-70ff5b554fef19b0` started ten times in a row from `tests/acceptance`, each time under `perl -e 'alarm shift; exec @ARGV' 300`.

| Run | Exit | Result |
| --- | --- | --- |
| 1 to 10, the binary | 0 each | 42 passed, 0 failed, each in 0.09 to 0.10 s |
| `cargo test -p pero-acceptance --locked --test config_access -- --nocapture` (case 54) | 0 | 42 passed; the line of case 42 is in the output |
| In `scripts/check.sh` above | 0 | 42 passed |

So twelve runs, every one 42 of 42: no test passes only sometimes. Logs: `target/it1-133/ca-run-1.log` to `ca-run-10.log`, `ca-nocapture.log`, `ca-build.log`.

Case 42 read the real user database of this machine in every run and wrote the same line each time: the user name and **13 group names, 0 group names left out**. (No name is given here.)

## 3. Unit tests, the neighbours and the skeleton (case 49)

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `cargo test -p pero-config --locked` | 0 | 79 passed; 0 documentation tests | `target/it1-133/unit.log` |
| `cargo test -p pero-acceptance --locked --test config_main --test config_spaces --test config_secrets --test config_sources --test access --test skeleton` | 0 | `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `access` 56, `skeleton` 43: all passed, 0 failed | `target/it1-133/frozen.log` |
| `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets tests/acceptance/tests/config_sources` and the same with `origin/main...HEAD` | 0 | No difference | |

The end-to-end skeleton builds and passes.

## 4. Linter for Linux and the builds (case 53)

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 0 | No warning, no error; this covers both commands of case 53 (`-p pero-config --all-targets` and the target `config_access`) | `target/it1-133/clippy-linux.log` |
| `cargo build --workspace --locked` | 0 | No warning | `target/it1-133/build.log` |
| `cargo build --workspace --locked --release` | 0 | No warning | `target/it1-133/build-release.log` |

## 5. The configuration and the access crate together: the probe

A scratch package under `target/it1-133/probe/` (its own `[workspace]`, a copy of the workspace lock file, built `--offline`; never committed) that depends by path on `pero-config`, `pero-access`, `pero-contracts` and `pero-platform`. It writes its files into a `tempfile::tempdir()` that removes itself, loads them with `Config::load`, `ClientConfig::load` and `Spaces::load`, builds the map with the function `subject` and the six lines of section 10 of the specification word for word (with `system` added with no grant), and asks `AccessMap` through `Authorizer::check`. The daemon's own user and the user id 0 are made by `LocalUsers::with_lookup` of 140, with daemon uid 501 and a made-up user database (uid 501 `svc`, uid 0 `root`, uid 1002 `zed`), so the owner mark comes from the rule of 140 and not from my hand. Run under `perl -e 'alarm shift; exec @ARGV' 120`: exit 0, “PROBE FAILURES: 0”. Output: `target/it1-133/probe-run.log`.

The files:

- Main file: the four roots, and `[administrators]` with `users = ["carol"]`, `groups = ["ops"]`.
- `team.toml`, a shared space: `[access.users]` `alice = "member"`, `dave = "reader"`; `[access.groups]` `eng = "reader"`, `leads = "member"`.
- `team-dev.toml`, a child: `parent = "team"`, `[access.users]` `frank = "reader"`.
- `alice-dev.toml`, a personal space as A6 says: `managed_by = "api"`, `parent = "team"`, `schedules_on = false`, `[access.users]` `alice = "member"`.
- `quiet.toml`: a space file that names nobody (`timezone = "UTC"`).
- `demo`: a folder in the spaces root with no space file.
- `system`: the reserved space, in the map with no grant, as section 10 asks.

What `pero-config` returned: `administrators()` = `{User("carol"), Group("ops")}`; `access()` of `team` = `{User("alice"): Member, User("dave"): Reader, Group("eng"): Reader, Group("leads"): Member}`, of `team-dev` = `{User("frank"): Reader}`, of `alice-dev` = `{User("alice"): Member}`, of `quiet` and of `demo` empty. `AccessMap::new` returned `Ok`; `names_other_than("")` is true. `LocalUsers` made uid 501 and uid 0 owners and uid 1002 not.

The answers of `check(identity, None, Reader)`, cross-checked cell by cell with `check(identity, Some(space), Reader)`:

| Identity | alice-dev | demo | quiet | system | team | team-dev | As promised |
| --- | --- | --- | --- | --- | --- | --- | --- |
| carol: administrator by user | admin | admin | admin | admin | admin | admin | yes |
| olga in group ops: administrator by group | admin | admin | admin | admin | admin | admin | yes |
| svc, uid 501, the daemon's own user (owner by 140 D6) | admin | admin | admin | admin | admin | admin | yes |
| root, uid 0 (owner by 140 D6) | admin | admin | admin | admin | admin | admin | yes |
| alice in group eng: user member in team, group reader in team | member | - | - | - | member | - | yes |
| dave, user reader in team | - | - | - | - | reader | - | yes |
| dave in group leads: user reader, group member | - | - | - | - | member | - | yes |
| bob in group eng | - | - | - | - | reader | - | yes |
| frank, named in the child team-dev only | - | - | - | - | - | reader | yes |
| zed, uid 1002, named nowhere | - | - | - | - | - | - | yes |
| a user named eng, no groups | - | - | - | - | - | - | yes |
| a user named ops, no groups | - | - | - | - | - | - | yes |
| Carol, another case | - | - | - | - | - | - | yes |

Why each is what the two specifications promise:

- Administrators by user and by group, and the two owners, reach every space, also `demo`, `quiet` and `system`, which name nobody (133 D9, 140 D6).
- The highest level wins between a user and a group: alice (member and reader in `team`) is a member, dave with the group `leads` is a member (133 D7, 140 D14).
- Nothing flows between a parent and a child, in either direction: bob and dave, who have a level in `team`, see neither child; frank, named in the child `team-dev`, sees nothing in `team`; alice is a member of `alice-dev` only because its own file names her (133 D8, S8, 140 D16). Each `access()` holds only the entries of its own file.
- A space that names nobody (`quiet`, the folder-only `demo`, `system`) is open to the administrators and the owners only (133 D9, A2).
- A user is not a group of the same name and a name is compared byte for byte: a user named `eng` or `ops` gets nothing, `Carol` is not `carol` (133 N3, N5; 140 compares byte for byte).
- Further: bob asking for `member` in `team` gets `Forbidden { level: Reader, needed: Member }`; bob in `alice-dev` gets `NotVisible`; carol in a space that does not exist gets `NotVisible` (140, the contract of `Authorizer`).

The fault side, each in a new temporary folder (the chains with the folder written `<t>`):

| Fault | Result | As promised |
| --- | --- | --- |
| `[administrators]` `users = ["carol", "carol"]` | Both loads fail with the same error (`Debug` text and chain equal): `the setting administrators is not valid in the configuration file <t>/pero.toml, line 7, column 19: "carol" is named twice` | yes, M5, M9, A7 |
| `groups = [""]` | Both loads, same error: `… line 7, column 11: the value is empty` | yes, M4, M9 |
| `users = ["a\tb"]` | Both loads, same error: `… line 7, column 10: "a\tb" holds a control character` | yes, M4, M9 |
| `users = "carol"` | Both loads, same error: `the configuration file <t>/pero.toml is not valid at line 7, column 9: invalid type: string "carol", expected a sequence` | yes, M3, M9 |
| `[administrators]` `tokens = ["t"]` | Both loads, same error: ``… at line 7, column 1: unknown field `tokens`, expected `users` or `groups` `` | yes, M3, D20 |
| `[access.users]` in the main file | Both loads, same error: ``… at line 6, column 2: unknown field `access`, expected one of … `administrators` `` | yes, S1 |
| `carol = "administrator"` in a space file | Both main loads succeed; `Spaces::load` fails: `the setting access is not valid in the configuration file <t>/spaces.d/team.toml, line 2, column 9: a space does not give the level administrator: the administrators are named in the main file, under the key administrators` | yes, S5, D6, S12 |
| `eng = "admin"` in a space file | `… line 2, column 7: "admin" is not an access level of a space: expected reader or member` | yes, S5 |
| `[administrators]` in a space file | ``the configuration file <t>/spaces.d/team.toml is not valid at line 1, column 2: unknown field `administrators`, expected one of … `access` `` | yes, M1 |
| `system.toml` with `[access.users]` | `the space file <t>/spaces.d/system.toml is for the space system, which is built in and has no space file` | yes, S11 |
| A child with `frank = "owner"` | `… <t>/spaces.d/team-dev.toml, line 3, column 9: "owner" is not an access level of a space: expected reader or member` | yes, S5 |

The build output of the probe was removed afterwards with `cargo clean` in its folder (2 120 files, 361.5 MiB).

## 6. The real binary

Built by step 4 (`target/debug/pero`). What the binary offers today: the commands `daemon`, `run` and the hidden `wrapper`. It has no `--config` option and does not read `PERO_CONFIG`: `crates/pero/src/settings.rs` reads five environment variables, and the crate `pero` does not depend on `pero-config`. So the two main files below can only show that they are not read. Files in `target/it1-133/bin/`: `valid.toml` (the four roots and `[administrators]` with `users = ["carol"]`, `groups = ["ops", "Domain Admins"]`) and `faulty.toml` (the four roots and `users = ["carol", "carol"]`, which `pero-config` refuses at line 7, column 19). The test clock file `clock` holds `2026-12-25T03:00:00.000Z`; the space `demo` holds the workflow `hello` of the skeleton. Every command ran with `env -i PATH=/usr/bin:/bin` and the variables named, under `perl -e 'alarm shift; exec @ARGV' <seconds>`.

| Command | Exit | Output |
| --- | --- | --- |
| `pero --config valid.toml run demo hello` | 2 | `error: unexpected argument '--config' found`, with the usage |
| `pero run --config faulty.toml demo hello` | 2 | The same, with the usage of `pero run` |
| `PERO_CONFIG=faulty.toml PERO_TEST_CLOCK=clock pero daemon`, no roots in the environment | 1 | `pero: the setting spaces_root is not set: set the environment variable PERO_DAEMON_SPACES_ROOT`: the main file, which names every root, is not read |
| `PERO_CONFIG=faulty.toml PERO_DAEMON_SOCKET=none.sock pero run demo hello` | 1 | `pero: cannot connect to the daemon on the socket …/none.sock: No such file or directory (os error 2)` |
| `PERO_CONFIG=faulty.toml pero run demo hello`, no socket variable | 1 | `pero: the setting socket is not set: set the environment variable PERO_DAEMON_SOCKET` |
| Two daemons, as the skeleton starts them (own roots under `target/it1-133/bin/`, `PERO_TEST_CLOCK`, the five `PERO_DAEMON_*` variables), one with `PERO_CONFIG=valid.toml` and one with `PERO_CONFIG=faulty.toml` | — | Both logged `listening on the socket …/d1.sock` and `…/d2.sock`; the sockets appeared (polled, not waited for by time) with mode `srw-------` |
| `PERO_CONFIG=valid.toml PERO_DAEMON_SOCKET=d1.sock pero run demo hello` | 0 | `2026-12-25T03-00-00Z_kugl`; the run and its step ended `success` |
| `PERO_CONFIG=faulty.toml PERO_DAEMON_SOCKET=d2.sock pero run demo hello` | 0 | `2026-12-25T03-00-00Z_0ytf`; the run and its step ended `success` |

So a valid `[administrators]` does not disturb the start, and neither does a faulty one, because no command loads the main file before 300 (spec section 1, “Nothing of this task is wired into the binary”; section 10, the notes for 300, 152 and 153). The stop with the error of `pero-config` and exit code 1 that the brief asked to see cannot be shown with this binary; the probe above shows the error itself, the same from both loads.

How the daemons ended: `pero daemon` stops only on SIGTERM or SIGINT and has no stop command and no end on its standard input, and I sent no signal from a shell. Each daemon was started under the same alarm as every other binary, `perl -e 'alarm shift; exec @ARGV' 90`, so it ended when its own alarm went off. Both ended that way: process ids 91363 (valid) and 91366 (faulty), exit status 142 each (128 + SIGALRM), noticed as the end of their background commands. Afterwards no `pero daemon` of this worktree was running.

## 7. Freeze and changed files (cases 50, 51, 52)

| Command | Exit | Result |
| --- | --- | --- |
| `git diff --exit-code de722217468e28dd39aadca93bfe94d541c075c0 HEAD -- tests/acceptance/tests/config_access` | 0 | Empty |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | 0 | The 8 files of `tests/acceptance/tests/config_access/`, all `A`: `access.rs`, `administrators.rs`, `general.rs`, `main.rs`, `mapping.rs`, `support.rs`, `surface.rs`, `system.rs`, which are the files that `notes.md` lists. No other file under `tests/acceptance/` |
| `git diff --exit-code origin/main...HEAD -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml` (case 50) | 0 | Empty |
| `cargo tree --offline --locked -p pero-config --edges normal --depth 1` (case 50) | 0 | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`: the five lines |
| `git diff --stat origin/main...HEAD` (case 51) | 0 | 20 files: six of `crates/pero-config/src/`, `docs/open-questions.md`, five of `tasks/133-config-access/`, the eight frozen files. All are paths of section 9 |
| The search of case 52 over `crates/pero-config/src` | 1 | No line |
| The texts of W5 (`env::var`, `env::home_dir`, `env::current_dir`, `env::set_var`, `env::remove_var`) over `crates/pero-config/src` | 1 | No line |
| `git merge-tree --write-tree origin/main HEAD` | 0 | Merges cleanly with main d602b7c |

## The cases of kind C

| Case | How it ran | Result |
| --- | --- | --- |
| 48 | `scripts/check.sh`, section 1 | Exit 0 |
| 49 | Both diffs and the four targets, section 3 | No difference; 62, 72, 64, 60 passed |
| 50 | The diff of the four manifests and the lock file, and `cargo tree`, section 7. The branch is not yet updated with main d602b7c (that is the publishing step), so the diff ran against the merge base `origin/main...HEAD` | Empty; five lines |
| 51 | `git diff --stat origin/main...HEAD`, section 7, against the merge base for the same reason | Only paths of section 9 |
| 52 | The search, section 7 | No line |
| 53 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, section 4, which includes both commands of the case | Exit 0 |
| 54 | `cargo test -p pero-acceptance --locked --test config_access -- --nocapture`, section 2 | 42 passed; the line of case 42 is there |
| 55 | The built binary ten times in a row, section 2 | 42 passed each time |

## What did not run

- Anything on Linux. The linter ran for `x86_64-unknown-linux-gnu`; no test ran there. The first Linux run, case 42 among it, is the check of the pull request.
- Cases 50 and 51 on the branch updated with main: the update is the publishing step's.
- A stop of the real binary on a faulty `[administrators]`: no command of today's binary loads the main file (section 6).

## Processes and leftovers

After every run that started a process I looked with `pgrep -fl 'config_access|/out/pero_config-|it1-133|pero daemon'` and kept the lines with this worktree's path. After the test runs and the probe: nothing. While the two daemons ran: the two daemons (91363, 91366) and nothing else of mine; after their alarms, and at the end: nothing of this worktree. No process was signalled by me.

Left under `target/it1-133/` (ignored by git): the logs named above, the probe package `probe/` without its build output, `probe-build.log`, `probe-run.log`, `probe-clean.log`, `step4.txt`, and `bin/` with the two main files, the clock file, the workflow, the apps root with the `hello.txt` of the two steps, the two data roots with one run each, the daemon logs, and the two socket files `d1.sock` and `d2.sock`, which the daemons did not remove because the alarm ended them. Nothing was deleted with `rm` and nothing needs it: a `cargo clean` of the worktree takes the folder with the rest of `target/`. The temporary folders of the tests and of the probe removed themselves; nothing of mine is left in the system temp directory.
