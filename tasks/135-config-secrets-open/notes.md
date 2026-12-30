# 135-config-secrets-open: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 135-config-secrets-open` of `docs/open-questions.md`. Nothing else was changed, and no production code and no test was written.

### The split

The task is split in two (specification, section 2). This folder specifies part 1 in full, and part 2 as section 10 of the specification with the cases 101 to 116.

| Part | Id | Crate | Depends on |
| --- | --- | --- | --- |
| 1 | `135-config-secrets-open`, this task, with its id, folder and branch | `pero-platform` | Nothing that is not merged |
| 2 | `136-config-open`, proposed | `pero-config` | 135 |

`300-assembly` then depends on 136. `115-state-log-open` depends on 135 alone. `018-platform-mode-nofollow` shares no code with 135 and runs after it.

### What was read

`docs/concept.md` (“Layout on disk and configuration”, “Spaces and sources”, “Platforms”, “Access to spaces”, “Secrets”), `CLAUDE.md`, the task folders of 132, 134, 014 and 017 in full, code review 1 of 133, section 12 of 112, the board as `git show board:tasks/board.md`, the code of `crates/pero-platform` and of `crates/pero-config` (`secrets.rs`, `sources.rs`, `file.rs`, `error.rs`), and the frozen targets `config_secrets`, `config_sources` and `platform`.

Three things that the reading settled and that are easy to get wrong:

- `libc` is already a dependency of `pero-platform`, and the frozen case 76 of 014 fixes the manifest of the crate. Part 1 adds nothing to it.
- No frozen test holds the manifest or the dependency tree of `pero-config`. The cases that do are commands of the integration tester (132 case 69, 133 case 50, 134 case 65). So the new dependency of part 2 breaks no frozen file.
- Eleven frozen cases of 134 call `WorkflowFile::read`, not the seven that the notes of 134 name: 24, 28, 33, 34, 35, 37, 39, 40, 41, 42 and 60. None changes what it expects (specification, 10.4).

### The prototype

A scratch package under `target/design1-135/proto/`, not a member of the workspace and not committed. It holds the function of the specification, `open_regular`, as section 8 binds its shape, and a wrong variant that looks at the path and then opens it, as 132 and 134 do today. It worked only in temporary folders that it made and removed itself; outside them it opened `/dev/null` and `/bin/sh` for reading and read no byte of them. Every run was started under `perl -e 'alarm shift; exec @ARGV'`. It ran on macOS only (Darwin 27.3, arm64, an ordinary user, the machine under load) and was compiled, not run, for `x86_64-unknown-linux-gnu` with `cargo check --target`.

What it showed, all on macOS:

| Question | Answer |
| --- | --- |
| The numbers of the flags | `O_NONBLOCK` `0x4`, `O_NOCTTY` `0x20000`, `O_NOFOLLOW` `0x100`. In `libc` for Linux: `0x800`, `0x100`, and `0x20000` on x86-64 or `0x8000` on ARM |
| A named pipe without a writer | The open returns at once (65 µs); the handle is a named pipe |
| A named pipe and a folder with the mode `0o000` | The open fails with `PermissionDenied`; the question about the path names the kind |
| A folder, `/dev/null`, a link to `/dev/null` | They can be opened for reading; the handle says folder and device |
| A Unix socket | The open fails with the error number 102, which `std` calls `Unsupported`; the question about the path names the socket |
| A link at the last component with `O_NOFOLLOW` | The open fails with the error number 62, also for a link that leads nowhere and for a circle; the question that follows no link names the link |
| A link in a folder above, with `O_NOFOLLOW` | Followed; the file is opened |
| A link in a circle, links followed | The error number 62 |
| A path through a regular file | `NotADirectory` |
| A file with the mode `0o000`, `0o200` or `0o044` | `PermissionDenied` |
| The modes `0o4600` and `0o1600` | Kept by the volume and reported with all twelve bits |
| The path given to another file, or removed, after the open | The values and the bytes stay those of the opened file |
| The file grown, cut or given another mode after the open | `size()` and `mode()` stay; a read gets what the file holds then |
| `/bin/sh` | A regular file of the user 0 with the mode `0755` |
| The cost of one read of 100 bytes | 14.9 µs with the new open, 15.7 µs with the look and the open |
| Two files swapped under one name, by a symbolic link and a rename, 50 000 calls | The new open: 0 mixed answers, against 6 252 swaps. The look and the open: 901 mixed answers, the first at call 51, against 7 110 swaps |
| A file and a named pipe swapped under one name, 50 000 calls | The new open: every call returned, against 6 172 swaps. The look and the open: the reader hung in `open` after 1 476 calls |
| The same two swaps by a hard link and a rename | 0 mixed against 196 mixed (the first at call 704); every call returned against a reader that hung after 1 066 calls |

One thing that the prototype taught for the tests: a rename between two names that are hard links of one file does nothing and leaves the first name in place. The swap of the test cases uses a new symbolic link for every step, where this cannot happen.

What it did not show: anything on Linux, and anything as the user 0.

### For the roles that follow

- **Design review.** The four entries “For the person” of `docs/open-questions.md` are the decisions that a person may want to take differently; each is built so that striking it touches little: the owner check (CD3), the open of an entry that is no regular file (A1), `LastLink::Refuse` (D8), the split.
- **Acceptance test author of 135.** The target is `tests/acceptance/tests/platform_open/`; nothing changes in `tests/acceptance/Cargo.toml`. The helpers of the frozen targets `config_secrets` (`named_pipe`, the thread of case 24) and `config_sources` (`on_a_thread`, `mode_until_dropped`) show the forms that the conventions of `test-cases.md` ask for; they cannot be shared, so the new target writes its own.
- **Developer of 135.** Section 8 of the specification binds the private shape. The word `unsafe` may not stand in `src/open.rs`, in a comment either (R2, case 26).

### Left under `target/`

All of it is ignored by git. Nothing of it can be removed with the commands that `CLAUDE.md` lists without removing the build output of the whole worktree, so it stays for the person:

- `target/design1-135/board.md`: a copy of the board, read with `git show`.
- `target/design1-135/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/bin/more.rs`. Its build output was removed with `cargo clean` in that folder.
- `target/design1-135/proto-out.txt`, `proto-out-symlink.txt`, `proto-out-more.txt`: the answers of the three runs.
- `target/design1-135/proto-build.txt`, `proto-build-more.txt`, `proto-check-linux.txt`, `proto-run.txt`, `proto-run-symlink.txt`, `proto-run-more.txt`: the output of the builds and of the runs.

No temporary folder of the prototype is left in the system temp directory: each run removed its own, and a search for them found none.
