# 110-state-runs: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 110-state-runs` of `docs/open-questions.md` with the assumptions A1 to A13, one question for the main session (who puts the removal of run folders behind the state store interface) and one note for the person (what the missing flush to disk means for runs).

No split. Nothing is needed from a contracts task.

### Probes

A throwaway crate under `target/proto-110/` of the task worktree, with a workspace of its own: the whole interface of section 5 of the specification and a `FileStore` of 718 lines, built against `pero-contracts`, `pero-platform` and the harness `pero-acceptance` of this worktree. Run with the pinned toolchain on macOS on Apple silicon, with `cargo test --offline`; the library was also linted with the lints of the workspace (`cargo clippy --offline --lib -- -D warnings`). Nothing ran on Linux.

Twelve probe tests, all passing at the end:

| Probe | What it settled |
| --- | --- |
| `layout_and_bytes_of_a_new_run` | The exact tree and bytes after `create_run`; the frozen readers `StateDocs` and `tree` of 020 find the documents of this layout by content; the path methods; reads on a data root that does not exist create nothing |
| `id_taken_and_value_checks` | `IdTaken` changes nothing; the same id is free in another workflow; `steps` exists with no step; the message of every value check; nothing is written after a value or an encoding error |
| `ownership_and_the_marker` | A second store value gets `NotOwned`; `Taken` then `Owned`; `needs_attention` keeps the marker; a finished state removes the marker and the ownership; an unknown run is `NotActive` |
| `crash_windows` | A marker without `run.json` is a `Leftover` and is removed, and the id stays taken; a finished state with a marker is `Taken` and writing the state again removes the marker; an empty marker file is still a marker |
| `active_runs_order_and_foreign_entries` | The list order; temporary files, foreign names, folders and links in `active` are ignored |
| `reads_of_damaged_and_misplaced_documents` | Empty, cut and newer files give `Document`; a document of another run, step or attempt gives `Misplaced`; a folder in place of a file gives `Storage(Read)`; the copy check; what `step_states` ignores |
| `storage_failures` | The variants and paths when `runs` or `active` is a file, when the marker cannot be removed, and when the run folder is gone |
| `data_root_forms` | A relative root is refused; slashes at the end are dropped; the root `/` |
| `generic_use_on_the_local_runtime` | A function generic over `S: RunStore` with an `Rc<FileStore>` under `spawn_local` on `#[tokio::test(flavor = "local")]` |
| `more_probes` | Two store values and one id; a file in place of the run folder; the order “`active` before the run folder”, so that a failure there does not take the id; a marker that cannot be written leaves an empty run folder; `steps` is made again by `write_step_state`; a `run.json` that is a folder is still `Taken` |
| `last_probes` | `NotOwned` for a run that was never created creates nothing; a marker written by hand without a run folder; workflow bytes that are empty or no text; the order of step keys; stale temporary files; a marker whose content names another run; a damaged run state is repaired by a write; a step folder that is a file; the errors below a `runs` that is a file |
| `case_checks` | The expectations of test cases 3, 22, 23, 26, 49, 60 and 70 that the other probes had not run |

One finding of the probes changed the design: with the run folder created before the folder `active`, a failure to create `active` left an empty run folder that took the id. The order of N5 is the corrected one.

Two more tests of the prototype are not probes: `timing`, which gave the table of section 2 of the specification (release build, three runs), and `example_files`, which printed the files of section 8.

Not run: the unit cases of kind U (32, 33, 50, 84, 85, 86). The prototype has no failure switch; these cases follow from the order of the storage steps in its code.

### Leftover

- `target/proto-110/` in the task worktree: `Cargo.toml`, `Cargo.lock` (a copy of the root one), `src/lib.rs` and `tests/proto.rs`, 88 KB, under the ignored `target/` folder. Its own build output, 531 MiB, was removed with `cargo clean`. The four files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.

No process was left running: the probes started only `cargo` and their own test executables, which ended by themselves. No probe touched process liveness or sent a signal.
