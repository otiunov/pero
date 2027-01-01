# 152-cli: notes

## Design 1

Written on main `07828a7`, in the task worktree, branch `task/152-cli`.

### What was decided, and why

The decisions and their references are D1 to D18 of `spec.md`, section 3. The ones that a reader may want the reason of first:

- **The slice.** The whole CLI is nineteen commands with their texts; one pull request cannot hold it. The first slice is the part that every later command needs (the output, the errors, the exit codes, the version of the daemon, the text that is safe for a terminal) and the daemon group, because the board line names `pero reload` and asks for its acceptance case in this task. The other commands are proposed as 167 to 171, and the wiring as 166 and 172 (`spec.md`, section 11).
- **No file of the crate `pero`.** The line was drawn twice already: 160 and 162 for `pero ui`, 230 and 233 for `pero prune`. `pero run --json` still reaches the binary with this task, because `RunArgs` is a variant of the binary today and its two fields and the signature of `run` stay. Checked in the source: `crates/pero/src/main.rs` names `RunArgs` and `CliError` only as types, and no file outside `crates/pero-api/src/tests.rs` builds a `RunArgs` as a literal. The usage line of `pero run` already has `[OPTIONS]`, from the global `--config`, so the unit tests of the binary that compare it stay true.
- **One failure rule.** The binary turns every `Err` into one line and the code 1. So a reload with a rejected entry is an `Err` of its own (`Rejected`), written after the entries. No second way to choose an exit code is needed.
- **The version check.** 013 asked the CLI to say “the daemon may be of another version” for an answer that does not read; 016 added the request that finds it out. The design makes the claim only when `daemon_status` names another version. The check lives in `Client::daemon_version`, so that 153 says the same.
- **`Unreadable`.** 013, N7 puts the text of the `serde_json` error into the `Display` of `ResponseError::Malformed` and into its source. The binary writes a chain, so by the two rules a `pero run` that gets such an answer writes that text twice; this was read in the code and in 013, not run. The new variant carries the error as part of its text and has no source.
- **`(no file)`.** 030 suggested a sentence for the `removed` entry of an applied workflow. The board line asks for “of any outcome”; the type allows an absent file with every outcome, and a client must not guess why it is absent. One neutral form for all three is the smallest rule that never prints an empty path.
- **A reload without entries.** The second request, `daemon_status`, is made only then and only for a person. When it fails the command fails: saying either sentence would be a guess, and a reload can be repeated.
- **Following a log and the root of a clone** are decided as the start of 169 and 171 (`spec.md`, section 11), because the main session asked this design for them; their exact statements belong to those tasks.

### The notes of earlier tasks

`spec.md`, section 12, lists each with what was done. Two were handed over by the main session:

- **159, design review 1, F2.** No acceptance case of this slice rests on a behaviour that only the stub has. The two cases that start a run (47 and 48) compare the space, the workflow and the run id, and nothing of the status, the interval or a second start. The messages of the stub are never literals: `msg` of `test-cases.md` takes them from the answer of the same request.
- **159, design review 1, ruling 4.** The marker “(Text of 159: …)” is placed in this commit at the four sentences that F1 of that review lists: `tasks/151-api-runs/spec.md` (section 7, the row “013, B7”, and section 12), `tasks/154-api-stub/spec.md` (section 7, the same row) and `tasks/158-api-stub-run-log/spec.md` (section 7, the same row). No statement and no test changes.
- **027, section 12.** The cases start the binary only through `Sandbox::pero`, for `pero run`; every other command runs in the test process (`spec.md`, section 7). Nothing of `tests/acceptance/src/` is needed or changed. One line of `tests/acceptance/Cargo.toml` is asked for: `clap` as a development dependency.

### What was run

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `df -h /System/Volumes/Data` before the one build: 83 GB free.
- A scratch crate, `target/design1-152/proto/` (its own manifest with an empty `[workspace]`, a copy of the lock file, and `clap` with the features of the workspace), built and run once with its own build folder `target/design1-152/build`, offline; its output is `target/design1-152/proto-run.txt`. It shows that a generic `clap::Parser` that flattens an argument type compiles and parses; that `--json` twice, `--json=true`, an unknown option and a surplus argument are errors of `clap` with the exit code 2, meant for standard error; that `--help` is an error with the exit code 0 whose text names `--json`; and that the flag is accepted before and after a positional argument. The build folder was cleared with `cargo clean` (259 files, 55.7 MiB).
- One `python3 -c` command that laid out the four tables of `test-cases.md` by the rule of `spec.md`, 5.4, to get their widths, and one that counted the column separators of every table row of the two documents.
- Read-only commands otherwise: `git status`, `git show` of the specification of 027 on its branch, `grep`, `ls`, `wc`, `find`.

Nothing of the product was built, and no test was run. `pero` was never started.

### Not verified

- No line of the expected texts was produced by code of the product: the product code does not exist yet. The tables were laid out by the rule, in the `python3` command above.
- The bodies of `test-cases.md` were written by hand against the contract types. Every case whose body is meant to read asserts that first, so a fault of a body shows as a fault of the document and not of the product.
- That a seed without any user is accepted by `Stub::new` (case 12) was read in the checks of the seed, not run.
- That `run_list` of the stub lists a run that `run_start` created (cases 47 and 48) is taken from 159 and 151 and was not run.

### Open points, for the design review

1. **The split** (`spec.md`, section 11): seven proposed tasks, 166 to 172, and the dependency of 153 on this slice alone.
2. **`clap` in `tests/acceptance/Cargo.toml`** (`spec.md`, section 7), with the fallback if it is refused.
3. **The markers in three merged specifications** (D18): placed by the designer, as ruling 4 of the design review of 159 assigned it.
4. **Exit code 0 for “no space was reloaded”** (A6), and the failure of the command when the second request fails.
5. **`pero unpause`** (A9), which is also an entry for the person.
6. **The doubled text of `ResponseError::Malformed`** (013, N7): kept out of the CLI here; a contracts task is suggested, not asked for.

### Leftovers

Under `target/`, which git ignores; nothing of them is build output, so `cargo clean` of the scratch build did not remove them:

- `target/design1-152/proto/Cargo.toml`
- `target/design1-152/proto/Cargo.lock`
- `target/design1-152/proto/src/main.rs`
- `target/design1-152/proto-run.txt`
