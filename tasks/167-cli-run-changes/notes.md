# 167-cli-run-changes: notes

## Design 1

Written: `spec.md`, `test-cases.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`, which stands behind the section of 166.

### The design in short

- Four commands as arguments types and functions of `pero_api::cli`, in one new file, `crates/pero-api/src/cli/run_changes.rs`: `StartArgs` and `start` for `pero run` with `--param`, `RerunArgs` and `rerun`, `ResumeArgs` and `resume`, `CancelArgs` and `cancel`. `cli/mod.rs` gets a `mod` line and one `pub use` statement and nothing else.
- `RunArgs` and `run` of 152 stay as they are, because case 5 of 152 builds `RunArgs` as a literal. 172 changes the variant `Run` of the binary to `StartArgs` and `start`.
- A run is named by `SPACE WORKFLOW RUN_ID`; `pero rerun` needs `--from STEP`.
- `--param NAME=VALUE`, once for each parameter. The CLI refuses an argument without `=`, a name that is no parameter name and a name that is given twice, each as a wrong usage. Everything else is judged by the daemon.
- With a parameter `pero run` asks `workflow_show` first and sends each value in the type that the definition names; a text that is no value of that type is sent as a text, and the daemon answers `invalid`.
- No new variant of `CliError`, no new exit code, no new dependency, no split.

### What was run

A prototype in a scratch copy of the tree under `target/design1-167/`, with a build folder of its own, `--locked --offline`, on macOS, never committed: the product file, the two additions to `cli/mod.rs`, and a target of the acceptance crate that takes `tests/acceptance/tests/cli/support.rs` in with `#[path]`.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first: passed.
2. The prototype target, 29 tests, all passed. They cover: every accepted and every refused command line of the cases 1 to 9 with its kind and its text; the help of the four types, and of a command with the four as subcommands, with the usages of section 5.6 of the specification; the error of a repeated parameter with the usage that `parse` of the binary adds; an error built with `clap::Error::raw`, which is shown with the usage of the top-level command; the conversion for 42 texts and the four types; every case against the stub engine (the cases 11 to 27), with the seeds of `test-cases.md` as they are written there; the requests and the output through canned answers (the cases 28 to 33), with the four literal bodies of `test-cases.md`; the nine error codes, the two codes of another version and an answer that does not read, each for the six situations (the cases 34 to 37); and a socket that nobody serves (case 38).
3. The frozen target `cli` of 152 with the prototype in place: 54 tests passed.
4. `cargo clippy -p pero-api --all-targets -- -D warnings` with the prototype in place: clean.
5. `cargo fmt -p pero-api -- --check`: a difference inside the scratch product file only; none in `cli/mod.rs`, so the formatter leaves the two additions where WRK2 puts them.

### What nobody has verified

- Nothing ran on Linux.
- The prototype checked every acceptance case in substance, in tests of its own shape; no case was run as the acceptance test author will write it.
- The unit cases 39 to 43 and the seeded faults 54 to 60 were not run.
- Nothing ran through the binary or against a `pero daemon` process.
- `scripts/check.sh` was not run on the prototype as a whole.

### Left on disk

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree:

- `target/design1-167/head.tar`
- `target/design1-167/copy/`
- `target/design1-167/out/`
- `target/design1-167/build/`, emptied with `cargo clean`

### Slips and refused commands

None. No command was refused.
