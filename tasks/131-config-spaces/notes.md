# 131-config-spaces: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 131-config-spaces` of `docs/open-questions.md`. No product code and no test in the source tree.

### What was built and run

Everything below lies under `target/design-probe-131/` in the task worktree, which git ignores. All of it ran on macOS; nothing ran on Linux.

1. **A probe program**, `target/design-probe-131/probe/`: a package of its own (an empty `[workspace]` table in its manifest, so that it is no member of the workspace) with `toml`, `serde`, `jiff` and `pero-contracts`. Built with `cargo build --offline --release` and run. It gave:
   - The places that `toml` 1.2 reports, for every text of the test cases that names a line and a column: a key of a table (its first character, the quote for a key in quotes), a value, an element of an array, an unknown key (column 2 for a `[table]` header), a missing key of a command (the line of its `{` or of its `[[…]]` header), a key that comes twice.
   - That a table read into `BTreeMap<Spanned<String>, Spanned<T>>` gives its keys in byte order with the place of each.
   - `jiff::tz::TimeZone::get`: the first call of a process took about 1 ms (7 ms on a cold cache), because the names of the time zone database are listed once, and each later call less than 0.5 ms. The lookup does not look at upper and lower case. `Etc/Unknown` returns a zone without a name. `Mars/Olympus`, `+02:00`, `Europe/Berlin` followed by a space, `localtime` and `posix/Europe/Berlin` are refused.
2. **A throwaway implementation**, `target/design-probe-131/pero-config/`: a copy of `crates/pero-config` brought up to the design (five more settings of the main file, two more rows of `SETTINGS`, the new error variants, `Spaces::load` with its five steps). It added 760 lines to the 1 567 of the crate, without documentation comments. `cargo test --offline` in that folder:
   - Its unit tests pass: the 19 of 130 and one new, for case 26.
   - `tests/config_main/`, a copy of the frozen acceptance tests of 130: 61 of 62 pass. The one that fails is case 55 of 130, which reads `crates/pero-config/src` two folders above the manifest of the acceptance crate; from the place of the copy that folder does not exist. The rule that the case checks was looked at with `grep` on the sources of the copy: no line names one of the six texts.
   - `tests/config_spaces/`: the 72 cases of kind A written out, as 77 test functions (some cases share a function, some have two). All pass. Every expected value of kind A in `test-cases.md` comes from this run, except where the list below says otherwise.
3. **Three facts of the file system**, tried in the session’s scratch folder: a file with a name that is not UTF-8 cannot be created on macOS (error 92); listing a regular file gives `ErrorKind::NotADirectory`; asking about a link that leads nowhere gives `ErrorKind::NotFound`.

### What was only worked out by hand

- Everything about Linux: that listing a regular file gives `ErrorKind::NotADirectory` there too, that the Linux image of the check has the two zones of the tests (the package `tzdata`), and that `mkfifo` is at hand (the frozen case 72 of 130 already needs it).
- Case 73 (a name that is not UTF-8): macOS does not let a test create such a name, so no run covers it. It is of kind U and works on the name as a value.
- The cases of kind C: the workspace was never built with the change. That `Cargo.lock` changes by one line and that no package is new follows from reading it: `jiff` is a package of the lock file already, and `pero-contracts` depends on it.
- The estimate of the size of the task (specification, section 10) beyond the 760 lines that were counted.
- The cost of `Spaces::load` as a whole was not measured; only the calls of `jiff` were.

### Decisions that a reader should know first

- The task is split: 134-config-sources takes the scan of a space folder and the lookup of a working directory (specification, section 10). The board line of 131 loses “sources”.
- The configuration is read once, at the start of the daemon (D21). This is the answer to the question of 016, and `docs/open-questions.md` marks it for the person.
- Whether a time zone exists is asked only by `Spaces::load` (D16). The first plan was to ask in the two loads of 130 as well; that would have widened 130 G2 and E3 (a load opens one file and reads nothing of the process), because `jiff` reads the time zone database and the variable `TZDIR`.
- Nothing that 130 froze is changed. Two things of 130 that this task would have chosen otherwise, and keeps: an unknown zone of the daemon is not reported as `ConfigError::Value` with the place where it was written, because a `Config` holds the values and not their places, and two `Config` values are equal by their values alone (130 R5); so it is `ConfigError::UnknownTimeZone` with the text, and the message names the setting; and the variants of `ConfigError` for a file say “the configuration file” for a space file too, with its path.

### Leftovers

No `rm` was run. What is left:

- `target/design-probe-131/` in the task worktree: the sources of the two scratch packages, 37 files and about 400 kB. Their build output was removed with `cargo clean` in each; to run them again, `cargo test --offline` in `target/design-probe-131/pero-config/` builds it anew. `cargo clean` at the root of the worktree removes the folder with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/p131.6xKUV6/`: an empty file `afile` and a link `dangling` that leads nowhere, from the third point above. It lies in the temporary folder of the system and can only be removed with `rm`.

## Design review, iteration 1

The review is `design-review-1.md`; it says what was run.

### Leftovers

No `rm` was run. The build output of the review was removed with `cargo clean` in `target/review-131/proto`, in `target/review-131/ws/crates/pero-config` and in `target/design-probe-131/pero-config`, where the review ran the designer’s tests. What is left:

- `target/review-131/` in the task worktree: the sources of two scratch packages (`proto/`, and `ws/crates/pero-config/`, a copy of the designer’s probe with one more test file) and `fs-scratch/` with the file `afile`, the folder `CaseProbe` and the link `dangling`, which leads nowhere. `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `target/review-131-board.md` in the task worktree: a copy of the board, made with `git show board:tasks/board.md`. Removed by the same command.
- `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/ba3eg96vm.output`: the output of one test run, 7 kB. It lies in the temporary folder of the system and can only be removed with `rm`.
