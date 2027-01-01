# 142-config-system-space: notes

## Design, iteration 1

### What was written

- `tasks/142-config-system-space/spec.md`: the specification. The interface is in section 4, the numbered statements in section 5, what the daemon does with it (300) in section 6, the board matters in section 11.
- `tasks/142-config-system-space/test-cases.md`: 51 cases: 37 acceptance cases for one new target, `config_system_space`, 3 unit cases, 6 reading cases and 5 command cases.
- `docs/open-questions.md`, the section `## 142-config-system-space`. It stands directly behind the section `## 231-ops-system-space`, whose design it continues, and in front of `## 027-harness-exe-callers`. That is not the end of the file, where main and the other branches append, and the file has the attribute `merge=union`, so a merge keeps both sides in any case.

### The decisions, in short

- One method, `Spaces::add_system(&mut self, name, config, values)`, which changes the loaded value in place and leaves it as it was on an error. `Spaces::load` does not change.
- The caller passes the name, and every name but `system` is refused. The three values of the daemon (the variables as pairs, the two lists of default notification commands) travel in `SystemValues`. The apps root, the zone and the pools come from the `Config` that is passed. `Spaces` keeps nothing new.
- The values are those of 231, R2 to R8, each with one origin (specification, 5.2).
- The name stays reserved in `Spaces::load` as today. No existing error type changes.
- Access needs nothing new: the space has an empty `access()`, and the merged rule of 133 and 140 gives it to administrators and owners alone. No change of `pero-access`, and no task for it.
- No configuration is read again while the daemon runs (131, D21). A later task that builds a `Spaces` anew calls `add_system` on it.
- No new dependency, no split, no new row, no frozen test that changes.

### What was read

- `CLAUDE.md`; in `docs/concept.md` the parts on spaces, settings, access, notifications and “Cleanup and retention”.
- `tasks/231-ops-system-space/` in full; the specifications of 131, 132, 133, 140, 016, 027, 220 and 221 as far as the decisions touch them; the specification of 202 in its own worktree, read only.
- `crates/pero-config/src/`; how `pero-engine`, `pero-preflight`, `pero-access` and `pero-ops` use a `Space`.
- The frozen targets `config_spaces`, `config_access`, `config_secrets` and `ops_system_space` of `tests/acceptance/`.
- The rows of 138, 202, 206, 232, 235 and 300. The board is on the branch `board`; the rows were read through git from this worktree, and no folder of another worktree was opened for them.

### What ran

Everything ran on macOS, in a scratch copy of the tracked tree under `target/design1-142/copy/`, with the build folder `target/design1-142/build/`. The copy holds a prototype of the interface of section 4: `src/system.rs` (170 lines), `add_system` in `src/spaces.rs` (about 60 lines) and the two lines of `src/lib.rs`. Nothing of it is in the tracked tree.

- `df -h /System/Volumes/Data` in front of the first build: 56 GB free.
- `cargo test -p pero-config --test proto_system`: 7 tests passed. What they held is listed in section 13 of the specification.
- `cargo clippy -p pero-config --lib -- -D warnings`: passed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and in front of every other run of the acceptance crate: 1 passed.
- `cargo test -p pero-acceptance --test proto_system_space`: 3 tests passed, in three runs. They held X2, X3, X4 and X5 of the specification; the last one started a real `pero wrapper` through the launcher of the harness, with a script of the test as the program of the step.
- The eight frozen targets of `pero-config`, unchanged, against the prototype: `config_access` 42 passed, `config_main` 62, `config_secrets` 64, `config_spaces` 72, `config_link_premise` 3, `config_links` 20, `config_open` 31, `config_sources` 60; none failed.
- `ls -d ~/.pero` at the start and at the end: no such folder.

### Not verified

- Nothing ran on Linux. No Linux fact decides anything here: the new code asks nothing of the operating system, and its one question to `jiff` is the one that `Spaces::load` asks on both systems.
- No daemon was started, and no `pero` binary by hand. What 300 builds from section 6 was not prototyped.
- `scripts/check.sh` as a whole did not run, and the unit tests inside `pero-config` ran only as far as the targets above build the crate.
- The acceptance cases 1 and 2 of `test-cases.md` (the surface and the texts of values built by hand) have no twin in the prototype; the texts of five refusals were printed by it and are quoted in section 4.

### Slips of the rules

- One search early in the session had a pattern with backticks inside double quotes, so the shell tried to run the word between them as a command (`command not found`, twice) and the search failed. Nothing was started and nothing was changed. The rule asks for single quotes or a pattern file; it was kept from then on.
- No command was refused. No `rm`, no push, no branch switch, no process stopped.

### Left under `target/`

`cargo clean` removed the build folder `target/design1-142/build/` (2.4 GiB). What is left can only be removed with `rm`, so it stays, for the person:

- `target/design1-142/copy/`: the scratch copy of the tracked tree with the prototype (sources only).
- `target/design1-142/`: nine log files, `case67.log`, `frozen-a.log`, `frozen-b.log`, `proto-clippy.log`, `proto-config.log`, `proto-config-2.log`, `proto-cross.log`, `proto-cross-2.log` and `proto-cross-3.log`.

Both lie below `target/`, which git ignores.
