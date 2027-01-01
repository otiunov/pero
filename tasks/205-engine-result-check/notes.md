# 205-engine-result-check: notes

## Design, iteration 1

### What was read

`CLAUDE.md`; the role file of the designer; `docs/concept.md`, the sections on the result of a step, reliability, the failure reasons and the build plan; `tasks/201-engine-retries-check/for-205.md`, whole; the specification of 201 with its sections 5.5 to 5.11, 7 and 8, its test cases and its two design reviews; the specifications and test cases of 200 and 202; the merged engine in `crates/pero-engine/src/`; the contract types `ResultCheck`, `Attempt`, `FailureReason`, `Clock` and `ManualClock`; `crates/pero-platform/src/walk.rs`; the frozen support file `tests/acceptance/tests/engine_core/support.rs`; `crates/pero-workflow/src/validate.rs` for what the check of a workflow file does with the two texts of a `check`; the root `Cargo.toml` and `Cargo.lock`. `docs/later.md` was not needed.

The design of 203 is not on this branch and was not read. 204 is not designed.

### The scratch program

Everything that was measured for section 2.1 of the specification was run by a small program outside the tree, `probe205`. It lies under `target/design1-205/` of the task worktree, which git ignores, and is not part of the commit:

- `probe/`: the crate, a workspace of its own, with `jsonschema` 0.67.0 without a feature, `serde_json` 1.0.157 and `libc`. It has a counting allocator (peak of live bytes, and a cap that ends the process), a watchdog thread that ends the process at a time limit, and the generators of the shapes.
- Its modes: `run` makes one check in the process, on a thread with a given stack; `batch` runs every line of a file as `run` in a process of its own and records how that process ended; `spawn` starts a run many times and gives the mean time and the largest resident size of a child; `pairs` judges every line `id @@ schema @@ result` of a file in the order of CR1.
- `batches/`: the inputs (`f1`, `f2`, `shapes`, `wide`, `bounds`, `limit`, `stack`, `debug`, `pairs`).
- `out/`: the outputs, one file per batch and system (`mac-*.txt`, `linux.txt`), and the build logs.
- `linux-root.sh` and `linux-user.sh`: what ran inside the container.
- `vendor/`: the sources of the library and its dependencies, copied there by `cargo vendor` so that they could be read inside the worktree.
- `board-copy.md`: a copy of the board, to read the row of this task.

### What was run

- **On the Mac** (macOS on arm64, an ordinary user): a release build and a debug build of the program, offline and locked. In release the batches `f1`, `f2`, `shapes`, `wide`, `bounds`, `stack` and `limit` (the last with an address-space limit and with a data limit, both refused by the system), and `spawn`. In debug the batches `debug`, `stack` and `pairs`. Every line of a batch ran in a process of its own with a time limit and a cap on its heap; several ended with signal 6 (a stack overflow) or at their time limit, and those are the results that section 2.1 reports. The batch `pairs` ran as one process with a watchdog of 60 s.
- **On Linux**: one run of a container of `ubuntu:26.04` on arm64 (kernel 7.0.12-linuxkit, rustc 1.101.0), named `pero-linux-design1-205`, started with `docker run --rm --init`, with the cargo volume, the build volume, the tmpfs and the read-only scratch folder that the task message names. Inside, as the user `tester` under `timeout`: a release build, the batches `f1`, `shapes`, `f2`, `wide` and `bounds`, the batch `limit` with an address-space limit of 512 MiB, `spawn`, a debug build, the batch `debug`, `spawn`, and `cargo clean` of `/tgt/u205/t`.
- `cargo tree --workspace -e features -i jsonschema --offline --locked` in the worktree, to see the form of its output for command case 62. It builds nothing.
- `ls -d ~/.pero` at the start, in the middle and at the end: it does not exist. `df -h /System/Volumes/Data` before every build and before the container: 71 to 77 GiB free.

### What was not run

- Nothing of the design was built into the engine: the sixth type parameter, the seam and the end sequence were not compiled.
- No case was run as a test. No `pero` binary was started, no acceptance test and no unit test of the workspace, and `scripts/check.sh` was not run: the commit holds documents only.
- Nothing ran on x86-64.
- The batches `stack` and `pairs` ran on the Mac only. What `pairs` shows are answers of the two libraries, which do not depend on the system; the stack sizes of `stack` do.
- The `pero` binary with the schema library in it was never measured. The numbers for a process per check are those of the scratch program.

### No `frozen-change.diff`

No frozen test changes (`spec.md`, section 13): no workflow of the frozen targets of 200, 201 and 202 has a `check`, and the sixth type parameter of `Engine` has a default, so the types that their support files name stay the same. The three cases of 201 and the one of 202 that this task replaces are a unit case and reading cases, which are not frozen.

### Things the main session should know

- **Network at the setup of the container.** The root of the container ran `apt-get update` and `apt-get install` of `build-essential` and `procps`, which open connections; the container was started without `--network none`. The build and every measurement ran offline and locked, as an ordinary user. Earlier tasks set their containers up in the same way; the rule “no network” of the task message names measurements and tests, and this is reported in case it was meant more widely.
- The command line of the `docker run` was typed and is not kept in a file; the two scripts are.
- `target/design1-205/out/vendor.txt` and the build logs hold paths of the machine. They are scratch files and are not committed. No committed file holds a machine path or a user name.
- No command was refused by the permission check.
- **The row of the check process was renamed after the first commit.** The design proposed it with the number 209; on the word of the main session it is `214-engine-check-process`, because the board gave the number 209 to the unit bench row that design review 1 of 203 proposed while this design was written. Only the number changed, in `spec.md` and in the section of this task in `docs/open-questions.md`; no statement and no case changed. The row `213-engine-wire-check` keeps its number.

### Left on disk

Nothing could be removed without `rm`, so these stay until the person removes them:

- `target/design1-205/` in the worktree of this task, about 57 MB: the program, the batches, the outputs, the two scripts, a copy of `rust-toolchain.toml`, `vendor/` (55 MB) and `board-copy.md`. Its build folder `target/design1-205/build/` (640 MiB) is gone: `cargo clean` removed it.
- `target/.rustc_info.json` in the worktree, 2 KB: a cache file that `cargo tree` wrote. Nothing else of the worktree's own `target/` was made or touched, and it was not cleaned.
- In the Docker volume `pero-linux-target-137`: the folder `u205`, empty after `cargo clean`.
