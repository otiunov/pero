# 133-config-access: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 133-config-access` at the end of `docs/open-questions.md`. No product code and no test code is committed.

### The design in short

- Two keys. `administrators` in the main file: a table with the lists `users` and `groups`. `access` in a space file: a table with the tables `users` and `groups`, each from a name to `reader` or `member`. Neither key exists anywhere else, and no environment variable sets either.
- A name is taken as it is written and is never looked up; only the empty text and a control character are refused. The level `administrator` in a space file is refused with a message that points to the main file. A name twice in one list of the administrators is refused.
- The crate returns plain data: `Config::administrators() -> &BTreeSet<AccessSubject>` and `Space::access() -> &BTreeMap<AccessSubject, AccessLevel>`, with `AccessSubject { User(String), Group(String) }`. `pero-config` gets no dependency; 300 turns the data into the `AccessMap` of 140 with six lines, which stand in section 10 of the specification.
- Access is the own value of a space and is never inherited. A space that names nobody, a folder-only space among them, is reached by the administrators and the owners of the daemon only.
- Both loads of 130 check `administrators`, because 130 froze that they return the same error for a fault of the main file.
- Every change takes a restart of the daemon.

### What this task decides about the socket, and what it leaves

Section 10 of the specification has the table. In short: the configuration gets no setting for the socket (decided here); a daemon whose mapping names somebody else and whose socket folder is unsafe does not start (this task’s half of a decision that 140 gave to 300 and 133; 300 builds it); F20 of 140, the mapping that names only `root`, cannot be decided in the configuration and is recommended to 300 as accepted; F21 and F19 stay with 300 and 232; the change of the mode without following a link stays with 018 and the line in `pero-api`.

### Split and proposed tasks

- No split: about 200 lines of code and 41 acceptance cases.
- One proposed task, for the main session: `157-api-connection-share` in `pero-api`, depends on 150, and 300 would wait for it. A bound on the connections that one user id may hold, or a reserve for the user of the daemon, as a constant (150, design review 1, finding 7). The id is a suggestion; 150 to 156 are taken.
- Nothing is needed in `pero-contracts`, `pero-access` or `pero-platform`.

### The backlog

- Taken: 130, code review 1, finding 5 (nothing ties a row of `SETTINGS` to the code that reads its variable). This task adds no row, and case 41 with statement T1 freezes that every existing row is read. The merged code passes it; the developer changes nothing for it.
- Not taken: 134, code review 1, findings 1 to 6 and 8. They are tests and comments of `sources.rs`, which this design does not touch. They stay for 135 or a later task of the crate.

### What was checked by a run, and what by reading

By a run, on macOS, with a throwaway implementation under `target/design1-133/proto/`: a copy of `crates/pero-config/src` with one new file `src/access.rs` (117 lines) and the key, the value and the method added in `file.rs`, `load.rs`, `spaces.rs`, `error.rs` and `lib.rs`. It is a package of its own with its own `[workspace]`, never a member of the workspace, and nothing of it is committed.

- Every expected value of the cases 1 to 42 in `test-cases.md`: the cases are written out as 42 tests in `proto/tests/cases.rs`, against the public items only, and all pass. Where the document fixes less than the test checked, the test held with more: for the three rows of case 11 that are marked with the line only it also asserted the columns 19, 10 and 10, and for the rows of the cases 11 and 27 that are marked with the variant only it asserted the line, 1 or 2. The document follows 130 F3, which fixes less for an element of an array and for a value that is written with a table header.
- The places and messages of about 70 texts, printed by `proto/tests/probe.rs` before the cases were written.
- That the frozen tests of 130, 131, 132 and 134 pass with the two keys: their four folders were copied into `proto/tests/` and run against the implementation.
- That the cases notice wrong implementations: fifteen variants of the implementation, each wrong in one point, were run against the 42 tests. Every one fails at least one case.
- Case 42 ran with `pero_platform::user_by_uid` and printed its line. It read 13 group names of the user of this session and compared them at run time; no name of this machine is in a committed file.
- `cargo tree -p pero-config --edges normal --depth 1` on the task branch: the five lines that case 50 expects.
- The search of case 52 on the task branch: no line.

By reading only:

- That case 55 of 130 (the text rules of 130 W4) holds for the new file. The test could not find the sources from the place of the copy; a search of `proto/src` for its six texts finds one comment line of `environment.rs`, which is on main already.
- Everything about Linux. Nothing ran on Linux, and the prototype was not linted for the Linux target. No expected value depends on the system.
- The estimate of the size, and that no crate outside `pero-config` matches `ValueError` (a search of the other crates for `pero_config` finds no use yet).
- What 140, 150, 130 and 131 say; the references were looked up in their specifications and reviews.

### The runs

Each binary was started under `perl -e 'alarm shift; exec @ARGV' <seconds>`, and every output went to a file under `target/design1-133/`.

| Command | Result | Output |
| --- | --- | --- |
| `cargo test --offline --test probe --no-run`, then the binary | Built; 1 passed, the texts printed | `probe-build-1.log`, `probe-run-1.log` |
| `cargo test --offline --test cases --no-run`, then the binary, first state of the cases | Built; 42 passed, 0 failed | `cases-build-1.log`, `cases-run-1.log` |
| The same after the parts were added to the cases 10, 21 and 30 and case 42 was moved to `pero_platform` | 42 passed | `cases-build-2.log`, `cases-run-2.log` |
| The same after three rows were added to case 27 | 42 passed | `cases-build-3.log`, `cases-run-3.log` |
| The same after the name `e` with U+0301 was added to the cases 7 and 23 | 42 passed | `cases-build-4.log`, `cases-run-4.log` |
| `cargo test --offline --tests --no-run` with the four frozen folders | Built, exit 0 | `frozen-build-1.log` |
| The unit tests of the copy and the four frozen targets, first run | `pero_config` 72 passed; `config_main` 61 passed, 1 failed (case 55, see above); `config_spaces` 72 passed; `config_secrets` 64 passed; `config_sources` 60 passed | `frozen-run-*.log` |
| Ten variants of `access.rs`, each built and run against the cases (`mutants.py`) | Each fails 1 to 10 cases; the unchanged file passes 42 | `mutants-1.log` |
| Three variants of `tables.rs` and `spaces.rs` (`mutants2.py`, `mutants3.py`); the first try of two of them did not build because of a mistake in the variant | Each fails 1 or 2 cases; the unchanged files pass 42 | `mutants-2.log`, `mutants-3.log` |
| Everything once more in the final state: `cargo test --offline --tests --no-run`, then the six binaries | `cases` 42 passed; `pero_config` 72; `config_main` 61 and case 55 failed as before; `config_spaces` 72; `config_secrets` 64; `config_sources` 60 | `final-build.log`, `final-run-*.log` |
| `cargo tree --offline -p pero-config --edges normal --depth 1` in the worktree | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` | `tree-1.log` |
| `cargo clean --offline` in `proto/` | Removed 13 358 files, 1.2 GiB | `clean.log` |
| After part i was added to case 34 (a spaces root that is a regular file): `cargo test --offline --test cases --no-run`, then the binary | Built; 42 passed | `cases-build-5.log`, `cases-run-5.log` |
| Two variants of `load.rs` (`mutants4.py`) | Each fails 1 or 4 cases; the unchanged file passes 42 | `mutants-4.log` |
| `cargo clean --offline` in `proto/`, the second time | Removed 4 773 files, 643.2 MiB | `clean-2.log` |

The wrong variants and the cases that failed:

| Variant | Cases that fail |
| --- | --- |
| Accepts the level `administrator` in a space file | 31, 35 |
| Trims a name | 7, 16, 23, 38 |
| Checks groups before users | 17, 34 |
| Accepts a name twice in one list | 16, 17, 19 |
| Reads a level without regard to case | 32 |
| Lowers the case of a name | 5, 7, 9, 16, 20, 23, 38 |
| Reads an unknown level as `reader` | 32, 34, 35, 36 |
| Accepts a control character in a name | 15, 19, 33 |
| Trims a level | 32 |
| Takes a user of the administrators for a group | 5, 6, 7, 8, 9, 16, 37, 38, 39, 40 |
| Reads a table of the two keys from an array too | 11, 27 |
| Gives a space without the key the access of its parent | 24 |
| Adds the access of the parent to that of the space | 24, 37 |
| Checks the administrators before the other values of the main file | 17 |
| Drops the administrators when one of them is refused | 15, 16, 17, 19 |

Not tried as variants: a client load that skips the key, and a check of `access` in another place of 131 S7 or 131 Z1; in the prototype both loads share one function, and the check of a space file would have to be moved between functions. The cases 15 to 17 state the expected errors of the client, and case 34 those of the order in a space file.

### For the acceptance test author

- The target is new: `tests/acceptance/tests/config_access/`, with a `main.rs`. `tests/acceptance/Cargo.toml` has everything the cases need (`pero-config`, `pero-access`, `pero-contracts`, `pero-platform`, `tempfile`), so no manifest and no lock file changes.
- A suggestion for the modules: `support.rs`; `surface.rs` (cases 1 to 3); `administrators.rs` (4 to 19); `access.rs` (20 to 36); `map.rs` (37 to 39); `general.rs` (40, 41); `system.rs` (42).
- Case 42 writes its line with `writeln!(std::io::stderr(), …)`, not with `eprintln!`, which a passing test hides.
- The tests that go through `check` of the map need `pero_access::Authorizer` in scope.

### For the developer

- The two tables are read through `TableOnly`, as the tables of 131 are; without it a reader accepts `administrators = [["carol"], ["ops"]]` by position. The cases 11 and 27 hold a row for it.
- A map from `Spanned<String>` to `Spanned<String>` gives the entries of `access.users` in the byte order of their keys with the place of each, which is what S6 asks.
- The check of `administrators` belongs into the code that both loads share, so that 130 C1 holds without a second call.

### Left under `target/`

`target/design1-133/`, 1.5 MB, ignored by git: the copy of the board that was read (`board.md`), the scratch package `proto/` without its build output, the logs named above, the four scripts of the variants (`mutants.py`, `mutants2.py`, `mutants3.py`, `mutants4.py`) and the four saved originals (`access.rs.orig`, `tables.rs.orig`, `spaces.rs.orig`, `load.rs.orig`). Nothing was deleted with `rm`; the build output of the scratch package was removed with `cargo clean`. The folder goes with the next `cargo clean` of the worktree, or with the worktree. To run the prototype again: `cargo test --offline --tests` in `target/design1-133/proto/`.

Nothing that this session did not create was changed, except `docs/open-questions.md`, which got its new section at the end.
