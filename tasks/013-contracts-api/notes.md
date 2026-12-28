# Notes: 013-contracts-api

## Design, iteration 1

- The task is split: see “Split” in section 11 of `spec.md`. This task keeps the frame of the API and the run group. The workflow and the daemon groups are proposed as `016-contracts-api-workflows-daemon`, and that section lists the changes the board needs.
- The developer of this task changes two files outside the crate, exactly as section 3 of `spec.md` says: the root `Cargo.toml` (the feature `float_roundtrip` of `serde_json`) and two sentences in “Technical decisions” of `CLAUDE.md`. The designer changed neither file.
- Every value that `spec.md` and `test-cases.md` state was checked against a throwaway implementation of the whole interface, built against the contracts crate of this branch, on the pinned toolchain and without the network.
- The branch starts from main at b67fbc8. Main is now at d9aaac2, with 014 merged. That merge changes no line this design reads or changes: in the root `Cargo.toml` it adds the lines of `libc` and `pero-platform`, in `CLAUDE.md` one row of the crate table, in `tests/acceptance/Cargo.toml` three dependencies, and in `docs/open-questions.md` a section between those of 002 and 015. The section this task adds to `docs/open-questions.md` is at the end of the file; checked on scratch copies with `git merge-file`, the two changes merge without a conflict.
- The work was paused once on request of the person and then resumed; commit f6f03f4 is the state at the pause.

## Leftovers

- `target/design-013/` in this worktree: the sources of the prototype, 120 KB (`Cargo.toml`, `Cargo.lock`, `src/`, `tests/`). Its build output was cleared with `cargo clean`. The folder lies inside the ignored `target/` folder and is kept for a possible second design iteration; `cargo clean` at the root of the worktree removes it.
- `/private/tmp/claude-502/s/192299795534/scratchpad/`: scratch files of the design session in the system temp directory (`spec-part1.md`, `spec-part2.md`, `proto-out.txt`, `proto-out2.txt`, `dump/`, `merge-check/`). Only `rm` can delete them, so they stay in place.
