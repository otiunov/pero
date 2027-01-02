# 303-daemon-run-queries: notes

## Design, iteration 1

Written on main at 57ee0d5, on macOS. The result is `spec.md` and `test-cases.md` of this folder and the section `303-daemon-run-queries` of `docs/open-questions.md`.

### The design in short

- The code is one new module of the crate `pero-api`, `pero_api::queries`, with one public type, `RunQueries<S, N, Z>`, which implements `pero_contracts::api::Handle` for `RunListRequest`, `RunShowRequest` and `RunLogRequest` over a state store, an authenticator and an authorizer (specification, D1, D2 and section 4). `pero-api` gets the dependency `pero-state`; nothing else in the workspace changes.
- 303 owns the three queries, their access check and everything that table 12.1 of 151 sends to “300” about them. The four changing commands are 304's, the wiring is 300's, a run through a socket with a real wrapper is 301's. The texts for those three rows are in section 13 of the specification, for the design reviewer to confirm.
- No split, no contracts task, no change of a frozen acceptance file, no new package.
- Eight assumptions, A1 to A8; A1 (the crate) and A6 (the records of the daemon's log) are for the person.
- 66 cases: 57 acceptance, 3 unit, 5 code review, 1 integration.

### What was read

The task line and the notes that the main session left in `target/main-session/`; `docs/concept.md` (the build plan and the investigation commands); the specifications of 151 (D17, A12, table 12.1), 158 (with its code review 1), 021 (section 12), 110, 112, 113 (section 12), 114, 123 (CV8), 013 (B1 to B20), 140 (section 14), 150 and 152 as far as they name 300 or 303; the code of the seam in `pero-contracts`, of the stub and the server in `pero-api`, of the interfaces and errors in `pero-state`, and of `pero-access`; the support files of the acceptance targets `state_logs`, `state_history`, `api_stub_log` and `apply_versions`.

### What was run

Everything below ran in a scratch copy of the tree under `target/design1-303/tree/`, made with `git checkout-index`, with its own build folder, offline, on macOS. No tracked file was edited for it, and the build folder was cleared with `cargo clean` after each use.

- The prototype module compiled; `cargo clippy -p pero-api --lib --offline -- -D warnings` passed.
- `Cargo.lock` of the copy differs from the tracked one by one added line, `"pero-state",` in the dependency list of `pero-api`.
- Probe 1 (`cargo test -p pero-api --test proto --offline`): the stub and the value compared over 29 715 requests outside a runtime and 1 122 on a local runtime; three logs followed to their ends on both sides. All passed.
- Probe 2 (`cargo test -p pero-api --test proto2 --offline`): the scripted store, the scripted authenticator, the recording authorizer and the listener; the file-store states and the scripted samples that section 16 of the specification lists. All passed, and the values that `test-cases.md` states were read from its output. The first build of this probe failed to compile by two mistakes of the probe itself (a missing import and a move out of a reference), which were corrected in the scratch file.

Not run: `scripts/check.sh`, the acceptance crate, anything on Linux, the `pero` binary, Docker.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- Free disk before each build: above 130 GB.
- No command was refused by the permission check.

## Leftovers

What only `rm` could remove, all below `target/`, which git ignores:

- `target/design1-303/tree/`: the exported copy of the tree with the prototype files (`crates/pero-api/src/queries.rs`, `crates/pero-api/tests/proto.rs`, `crates/pero-api/tests/proto2.rs`, and the three changed lines in `crates/pero-api/Cargo.toml`, `crates/pero-api/src/lib.rs` and `Cargo.lock`).
- `target/design1-303/proto-1.log`, `target/design1-303/proto-2.log`, `target/design1-303/proto-3.log`, `target/design1-303/proto-clippy.log`: the output of the prototype runs.

The build folder of the prototype, `target/design1-303/build/`, is gone: `cargo clean` removed it.
