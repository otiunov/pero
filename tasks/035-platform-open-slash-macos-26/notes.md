# 035-platform-open-slash-macos-26: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 035-platform-open-slash-macos-26` of `docs/open-questions.md`. No frozen line changes, so the task has no diff file. Nothing was written outside the task folder, `docs/open-questions.md` and the scratch folder `target/design1-035/`, which git ignores.

### What was read

- The three logs of the workflow `check-macos` that the main session put under `target/design1-035/logs/`: run 53032967790 (the branch of 028, the failing one), run 53028432763 (the branch of 139) and run 53008539593 (the branch of 034). All three name the image `macos-26-arm64`, version 20261215.0569.1.
- From the failing log: `config_link_premise: system macos, version 26.7.3, build 25G342, 3 processors`. The test program of `platform_open` started at 20:29:57.687 UTC; `links::case_15_a_link_to_a_regular_file_is_followed_or_refused` was reported failed at 20:29:57.720; the target ended with `test result: FAILED. 30 passed; 1 failed`. Case 16 and case 21 of the target passed. Case 43 wrote `183532 calls returned`, with 7 225 times the file itself, 175 992 times `NotRegular(Link)` and 315 times the `Io` of a link in a circle. `links::case_15_a_path_that_ends_in_a_slash_or_a_dot_is_resolved_by_the_system` of the target `platform_mode` passed, in this log and in the two others. The unit tests of `pero-config` ended with `ok. 128 passed`. Cargo ended with `error: 2 targets failed`: `platform_open`, and the unit tests of `pero-platform`, `FAILED. 112 passed; 1 failed`, which is the case of 028.
- The code: `crates/pero-platform/src/open.rs`, `crates/pero-platform/src/mode.rs`, `crates/pero-platform/src/fs.rs`, `crates/pero-platform/src/sys/`, `crates/pero-config/src/links.rs` (`with_name`, `open_step`, and the unit test that is case 41 of 136), `crates/pero-ops/src/prune/root.rs`.
- The frozen targets `tests/acceptance/tests/platform_open/` and `tests/acceptance/tests/platform_mode/`, and `tests/acceptance/tests/config_link_premise/` as the model of a premise target.
- The specifications of 135, 026, 034, 018 (its L2), 139 (section 11) and, from its branch, 028.
- The sources of XNU from the public repository `apple-oss-distributions/xnu`, tag `xnu-12377.121.6`, the newest published tag of the line of macOS 26, and tag `xnu-11417.140.69` of the line before: `bsd/vfs/vfs_cache.c` (`cache_lookup_path`), `bsd/vfs/vfs_lookup.c` (`lookup_handle_found_vnode`, `lookup_handle_symlink`), `bsd/vfs/vfs_subr.c` (`vn_authorize_open_existing`). Section 4.2 of the specification says what was read there. The build 25G342 of the runner was not matched to a tag, and no source of macOS 27 is published.

### The probes

Three Python programs under `target/design1-035/probe/`, run on the Mac of the loop (macOS 27.3.1, arm64, an ordinary user), each in temporary folders of its own. They call `open`, `stat`, `lstat`, `readlink` and `access` directly. `R` is `O_RDONLY | O_NONBLOCK | O_NOCTTY | O_NOFOLLOW` and `F` the same without `O_NOFOLLOW`. `l` is a link to a regular file.

| Staging | Questions | Calls | Answers |
| --- | --- | --- | --- |
| A. Nothing changed between the calls | `open R l/`, `open F l/`, `open R l//`, `open R l/.`, `open F l/.`, `open R l/./`, `open R l/..`, `stat l/`, `lstat l/`, `readlink l/` | 200 each | `ENOTDIR`, every call |
| B. The folder above the target renamed before each first call; the text of the link absolute, then relative | The ten of A, a first and a second call | 200 rounds each | `ENOTDIR`, every call |
| C. The shape of the frozen case 15, a new folder for every round; alone, then beside three threads that make and remove temporary folders | `open R l/`, `open R l/.`, `open F l/` | 2 000 rounds each | `ENOTDIR`, every call |
| D. The mode of a folder on the way to the target set again to the mode it has, before each first call; five layouts, the text absolute and relative | The ten of A and `access l/`, a first and a second call | 200 rounds each | `ENOTDIR`, every call; `access` refused |
| E. No link on the path: a regular file below folders whose mode is set again | `open R f/`, `open R f/.` | 200 each | `ENOTDIR`, every call |
| F. The text of the link spells a folder in another case | `open R l/`, `open F l/`, `open R l/.`, `stat l/`, `lstat l/` | 200 each | `ENOTDIR`, every call |
| G. The mode of a folder on the way changed before each call, `0o700` and `0o755` in turn | The five of F | 200 each | `ENOTDIR`, every call |
| H. The folder above the target renamed to a new name before each call | The five of F | 200 each | `ENOTDIR`, every call |
| I. The link leads to `/dev/null` | The five of F | 200 each | `ENOTDIR`, every call |

The controls answered as expected in every staging: `open R l` was `ELOOP`, and `open F l` gave the file, or the device in I. The probes were run twice, at the start of the design and again at its end, with the same counts. The fault was not reproduced. macOS 27.3.1 is not macOS 26.

### The prototype

A scratch copy of the tree at 723da82, under `target/design1-035/tree/`, with:

- in `crates/pero-platform/src/open.rs`: the three private functions and the constant of section 7.3 of the specification, the comment of section 7.4, three unit tests of the three functions, and, for the stand-in only, two environment variables that the copy read: one made `open_regular` open a path that ends in `/` without its slashes and with links followed, the other made it use the answer of `look` in place of that of `opened_answer`;
- `tests/acceptance/tests/platform_open_slash/main.rs`: one file of 492 lines with three tests: the premise, the fixed rows, and the function under the three stagings.

On the Mac (macOS 27.3.1, arm64, rustc 1.101.0, an ordinary user), in the copy:

| Command | Result |
| --- | --- |
| `cargo test -p pero-platform --lib open::` | 6 passed: the three of main and the three of the prototype |
| `cargo clippy -p pero-platform --all-targets -- -D warnings` | Clean |
| `cargo test -p pero-config -p pero-platform` | 128 passed and 88 passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` | Clean, with the comment of section 7.4 |
| `cargo test -p pero-acceptance --test platform_mode --test platform_open` | 27 passed, with case 25; 31 passed, with the cases 15, 16, 21 and 26 |
| `cargo test -p pero-acceptance --test platform_open_slash`, several times | 3 passed, in 0.78 to 1.24 seconds |
| The same with the first shape of the target, which ran two threads beside the staging `plain` | 3 passed, in 27.21 seconds and in 8.88 seconds on the loaded Mac; the threads were taken out |
| The stand-in, with the answer of `look` used | `platform_open`: `FAILED. 29 passed; 2 failed`: case 15 with `case 15: open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile { … mode: 416, … size: 4 })`, and case 21, because the stand-in also opens `t/f/` as `t/f`. `platform_open_slash`: `FAILED. 1 passed; 2 failed`: the fixed rows at `f/, Follow`, and the function at `staging plain, round 0, Refuse`, both with an `Ok` |
| The stand-in, with the code of the prototype | `platform_open`: `ok. 31 passed`. `platform_open_slash`: `ok. 3 passed`, and for each staging `Refuse with a slash: 0 refused by the system, 200 by the function; Follow with a slash: 0 refused by the system, 200 by the function; Refuse with a slash and a dot: 200 refused by the system, 0 by the function` |

The lines of the last run of the prototype target on the Mac, the same for the stagings `plain`, `mode` and `name`:

```text
platform_open_slash: case 1, staging plain: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 3, staging plain: 200 rounds; Refuse with a slash: 200 refused by the system, 0 by the function; Follow with a slash: 200 refused by the system, 0 by the function; Refuse with a slash and a dot: 200 refused by the system, 0 by the function
```

The prototype wrote the function’s line as “case 3” and in its own words; the specification gives the case the number 6 and the line the form of Q11.

In a Linux container (`ubuntu:26.04` on arm64, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the user id 1001, the copy read-only, the build on the volume for build output), two runs of the whole script:

| Command | Result |
| --- | --- |
| `cargo test --locked --offline -p pero-platform -p pero-config` | 82 passed and 128 passed |
| `cargo test --locked --offline -p pero-acceptance --test platform_open_slash --test platform_open --test platform_mode`, with `TMPDIR` on ext4, twice | `platform_mode` 27 passed; `platform_open` 31 passed, 20 of 20 rounds in its swap cases, the third answer of K5 3 or 4 times in case 25 and 0 or 1 times in case 24; `platform_open_slash` 3 passed, in 1.16 and 1.36 seconds |
| The same with `TMPDIR` on tmpfs, twice | The same three results; the third answer 0 times; `platform_open_slash` in 0.02 seconds |
| `cargo clean` in the container | `Removed 1575 files, 1.2GiB total`, in each run |

On Linux every count of the prototype target was `200 NotADirectory, 0 a regular file, 0 anything else` and `200 refused by the system, 0 by the function`. The first container run had 500 rounds and the two threads; the second had the final rows and 200 rounds. The fifth question of the premise, `symlink_metadata(l/.)`, was added after the second container run and ran on the Mac only. A row of the prototype that expected `Folder` for `shut/.`, a folder without rights asked with a dot, failed on the Mac with `Io` of the kind `PermissionDenied` and was taken out: the specification has `shut/` and `shut//` only.

Not run: anything on macOS 26; the target as six tests; the lint for the target of the other system; the amendments of section 11 as applied texts.

### The old texts of the amendments

Each of the thirteen old texts of section 11.1 of the specification was searched as a fixed text in `tasks/135-config-secrets-open/spec.md` at 723da82 and stands exactly once, on the lines 9, 153, 154, 155, 157, 176, 190, 218, 228, 300, 301, 343 and 371. Each of the three old texts of section 11.2 stands exactly once in `tasks/135-config-secrets-open/test-cases.md`, on the lines 9, 138 and 206.

### Found beside the task

- `set_socket_mode` of 018 gives the system the path as it is and, on macOS, judges it by one `std::fs::symlink_metadata`. By the reading of section 4.3 of the specification that look can name the socket behind a link for a path that ends in `/`. The frozen case 15 of `platform_mode` has that shape and passed in all three logs. No file under `crates/` outside `crates/pero-platform/` names `set_socket_mode`. The specification proposes a task (D16, sections 14 and 15); the board changes on the word of the design reviewer.
- A search of `crates/` for code that builds a path ending in `/` found two places outside tests, `with_name` in `crates/pero-config/src/links.rs` and one loop in `crates/pero-ops/src/prune/root.rs`; both put a name behind the `/`. It was a search by pattern and not an audit.

### Safety checks

- `ls -d ~/.pero` at the start and at the end of the design: the folder does not exist.
- The disk had between 53 and 105 GB free at each check before a build or a container run.
- No container is left: `docker ps -a --filter name=pero-linux-design1-035` printed no row.
- Nothing was pushed, no pull request was opened, and no workflow was started.

### Leftovers

These can be removed only with `rm`, which no session of the loop runs. They are left in place for the person:

- In the worktree, the scratch folder `target/design1-035/`, which git ignores: the three logs; the probes and their outputs; the downloaded source files of XNU; `tree.tar` and the scratch copy `tree/`, whose build output was removed with `cargo clean`; the two container scripts; the outputs of the runs. It lies in the worktree as the build output of the task does.
- On the Docker volume `pero-linux-ext4`: the folder `design1-035` with an empty folder `tmp`.
- On the Docker volume `pero-linux-target-137`: the empty folder `u035`, whose build output was removed with `cargo clean` inside the container.
