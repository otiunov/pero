# 130-config-main: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 130-config-main` of `docs/open-questions.md`, with the assumptions A1 to A13, two questions that are passed on (the access keys, and how `pero prune` finds its settings as a step) and three notes for the person (no usual place for the main file, no retention by default, the default place of the socket).

No split. Nothing is needed from a contracts task.

### What was checked, and where

Everything below ran on 2026-12-28 on macOS 27.3 on Apple silicon, with the pinned toolchain 1.101.0, in a throwaway crate: a prototype of the interface of section 5 of the specification, and the test cases of kind A written out as tests. The prototype depends on `pero-contracts`, `serde`, `thiserror` and `toml` with the features of the workspace list, and on `tempfile` for its tests.

- 22 tests, all passed on the last run: 14 that hold the cases 5 to 54, 2 for the bounds and the exact texts of every error (cases 2 and 3), and 6 added while the test cases were written (the one-line chains of case 52, the name that is not UTF-8 of case 33, the lines of case 54, the link of case 42, both loads with the same arguments for case 46, and a print of what the TOML reader says about a byte order mark, a key in quotes and a setting written as a table).
- The scan of case 55 was run with `grep` over the source of the prototype and found nothing.
- Every expected value of kind A in `test-cases.md` comes from these runs. The cases of kind U, C and R were not run: they are about private functions, the manifest and the diff of the developer.

What the prototype taught, which is now in the specification:

- `toml::de::Error` prints a drawing of several lines; its `message()` is one line, and `span()` gives the place. So `ConfigError::File` keeps a line, a column and the message, and has no `#[source]` (decision D15).
- `toml::Spanned<T>` works together with `#[serde(deny_unknown_fields)]`, so a value that this crate refuses can be reported with its place, by the same `ValueError` as a value of a variable.
- An unknown key, a value of the wrong type and a key that comes twice all carry a place. A setting that is written as a table is reported at line 1, column 1, so statement F3 fixes no place for it.
- A byte order mark is accepted by the reader, and the column of a later fault then counts it; statement F1 fixes nothing for such a file.
- An integer beyond 64 bits is refused by the reader, as a wrong type. Statement F4 leaves the variant open.
- The first default of the socket, `pero.sock` in `<home>/.pero`, would have asked the daemon to create a folder outside the data root. The default is now in the data root; what that asks of the start of the daemon is in section 3 of the specification and is reported to the main session as a finding against statement D2 of 020.

### What was not checked

- Nothing ran on Linux. The design has no code that differs by system, and the acceptance tests compare no text that the system writes.
- `scripts/check.sh` was not run: this step changes no code.
- The specification of 016, which is not on main yet, was read in its worktree. `StepLoad::limit` is a `u32` there; if that changes in its code review, decision D12 is to be looked at again.

### Scratch files

- `target/design-probe-130/` in the task worktree: the throwaway crate, 108 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftover that only `rm` can remove

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/probe130/`, in the system temp directory, with the two files `pero.toml` (55 bytes) and `bad.toml` (3 bytes). The first run of the prototype wrote them there by a fixed name and not through `tempfile`. They hold test settings only. The system clears that directory by itself in time; until then the folder stays.
