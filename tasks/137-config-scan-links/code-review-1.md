Verdict: approved

# Code review 1 of 137-config-scan-links

Reviewed on 2026-12-31: the branch `task/137-config-scan-links` at `baaf23e` (the code and the amended documents in `1b50f82`, the notes in `baaf23e`), as the local diff `git diff origin/main...HEAD`, with `origin/main` at `666bd27`. The branch holds main `040a26c`; a trial merge with `666bd27` (`git merge-tree --write-tree origin/main HEAD`) has no conflict.

No P0, P1 or P2 finding. Seven P3 findings for the backlog; four of them (F1 to F4) are gaps of the unit tests in places where the code is right.

## Findings

- **F1 (P3). `crates/pero-config/src/sources.rs:500-506` (`failed`) and `crates/pero-config/src/workdir.rs:227`; E3, N7, L1; test cases 42, 43, 60, 61.** No unit test holds that an "out of date" which a question of a scan or of a lookup finds on its way ends the attempt and never becomes a fault of an entry or a `Read` error. Case 42 asks `Attempt::path` alone and case 43 drives the decision with built values; with `Halt::OutOfDate` turned into a fault in `failed`, or into `WorkdirError::Read` in the lookup, all 108 unit tests pass, and the frozen target cannot show it either, because its swaps replace a link by a link. The code is right by reading (cases 60 and 61).
- **F2 (P3). `crates/pero-config/src/links.rs:668-673` (`holds`); E2 ("a text that differs, and an error of any kind, make the attempt out of date"); test case 62.** No unit test asks the end check with a link that gives an error; an end check that takes an error as "holds" passes all 108 unit tests. The code is right by reading. Under H1 and H2 the replaced link itself always answers with a text, so only a state outside the promise depends on it.
- **F3 (P3). `crates/pero-config/src/sources.rs:540-544` (`Counter`, `count: 0`); E7; test cases 44, 60.** The table of `test-cases.md` names case 44 for E7, but nothing that case 44 expects depends on the count: a count of listed entries that is carried from the first attempt into the second passes all 108 unit tests. The code starts the count in every attempt; it is held by reading only (case 60).
- **F4 (P3). `crates/pero-config/src/links.rs:422-428` and `:462-468`; P3 ("kept … at the moment it is read and before anything is counted"), 136 X3 as section 7.3 amends it; test cases 62, 66.** The order "keep, then the rule of 136 X13, then count" is as on main, and no unit test holds it: with the bound still checked at the read and the text kept only after the count, all 108 unit tests pass. What differs then is whether the text that ends a walk by its count or by 136 X13 is kept and asked again at the end; no result depends on that text, so this is a count of questions and of E6 only.
- **F5 (P3). `tasks/137-config-scan-links/test-cases.md:150`, case 66, point 4 ("the lines of `src/links.rs` that keep a text and count it are as on main"); E6, case 62 ("the bound of E6 is checked when a text is read and 10 000 are kept").** The sentence cannot hold in its letter together with E6: the line that keeps a text must now check the bound. In the code the two counting lines are byte for byte those of main, the lookup and the keep became `kept.texts.get(&entry)` and `kept.keep(..)`, and their order is unchanged. For the designer, when the document is next opened: say "the order of keeping and counting is as on main".
- **F6 (P3). `crates/pero-config/src/workdir.rs:151-160`, the comment of `resolve_workdir`; section 4.3, fifth row; W5.** The comment names the refusal of E4 and not the error of E6 (`WorkdirError::Read` with the candidate that was asked and the text `more than 10000 symbolic links were read`), which the comment of `scan_space` names for the scan. W5 asks only for E4, so no statement is broken.
- **F7 (P3). `crates/pero-config/src/links.rs:552`; D11, test case 62 ("nothing outside the module can read the walked path of a place").** `Place` derives `Debug` in every build, so its walked path can be formatted from outside the module. Only tests format it today (every `{:?}` of the crate that could reach a place is below a `#[cfg(test)]` line); `cfg_attr(test, derive(Debug))` would close it.

A remark and no new finding: "the end check asks every kept link" (E2) and "all roots in one attempt" (L2) are held by a count of questions only (the faults E and B2 below). The design review has that as its F6 and F7, for the task that next opens the target and for 138.

## The specification against the code

Read statement by statement against `src/links.rs` (above line 721), `src/sources.rs` (above line 810) and `src/workdir.rs` (above line 306). No difference found.

- **The attempt (P1 to P9, section 4.4).** `Attempt::path` walks an absolute text from `/` with the count 0 and looks once at its end; `entry` asks `symlink_metadata` first unless a text is kept for the entry, returns the place with the count of the folder's place for what is no link, and walks only a link, from the place of its folder and with its count, as the last part of its question (so 136 X13 and X14 are asked); `list` is `read_dir` of the walked path; `enter` asks `read_link` for `<walked>/.` and takes only "no link" as "may enter"; `holds` asks `read_link` once for every kept link, compares the bytes and takes every error as a change. `Place` and `Named` give nothing of a walked path to `sources.rs` or `workdir.rs`.
- **`walk_from`.** The walk of 136 with a start and kept texts as arguments. A text is looked up before the system is asked, kept when the system gives it, then 136 X13, then the count; a text that is used again counts. `walk` of 136 calls it from the root with kept texts of its own and a bound of 41, which its count of 40 never lets it reach.
- **E2, E3, E4, E5.** `settle` makes a new `Attempt` for each attempt; `held` gives the result of an attempt only when it was not out of date on its way and holds at its end, and makes no end check for an attempt that was out of date on its way; `two_attempts` is the one decision for the scan and the lookup: the first attempt with a result decides, the second is the last, two without a result are the refusal. An error is a result like a value and passes the end check.
- **E6, E7, N7.** `Kept::keep` refuses a text when as many are kept as the bound says, so exactly 10 000 are no error and the 10 001st read ends the attempt as "full"; the scan and the lookup build the error with `Attempt::too_many_kept` and it passes the end check. `Counter` starts at 0 in `scan_once`. `failed` turns "out of date" and "full" into the end of the attempt, never into a fault.
- **N1 to N6.** `scan_once`, `list_sources` and `list_workflows` keep the steps and the order of main; the stamp comes from the answer of the question about the entry; every path of a result and of an error is built from the stem and names.
- **L1 to L3.** All candidates are built before the attempt; all roots are asked inside one attempt; only `NotFound` moves on; the enter check asks about the place that the walk came to; the answer is the candidate; the refusal names the candidate of the first root.
- **The bounds.** `scan_space` passes `MAX_SCAN_ENTRIES` (10 000) as the limit of listed entries and as the bound of kept texts, `resolve_workdir` passes it as the bound; `MAX_LINKS` is 40.
- **The errors, word for word (section 4.3).** `a symbolic link changed during each of the two attempts to read it` (kind `Other`; `ScanError::Read` with the folder as given, `WorkdirError::Read` with the candidate of the first root); `more than 10000 symbolic links were read`, built from the bound in decimal (kind `Other`; the folder as given, or the candidate that was asked); `more than 40 symbolic links on the path` and the two texts of 136 X13 and X14 unchanged.
- **W5, F10 of the design review.** The comments of `scan_space` and `resolve_workdir` say that the links are read by the crate and never followed by the system, that a call makes at most two attempts, and name the refusal. The comment of `scan_space` says "It blocks the calling thread for as long as the file system takes to answer" and what bounds the questions; nothing in the crate says otherwise. The crate comment no longer says that the scan and the lookup let the system follow links.

## The departures of the developer

Each lies inside the room that section 4.4 gives ("the developer may shape the border otherwise").

1. **`Halt` for `Stop`; `Tried<T>` for the private `Attempt<T>` of 136.** Accepted. The name `Stop` is taken by the private enum of 136 with `NotAFile`, which its tests name. `Halt` has the three values of section 4.4. `From<Halt> for Stop` maps `Full` to the text of 136 X9; it cannot arise there, since a walk of its own ends by its count before a 42nd text (the fault H2 below shows the bound of 41 is the right one).
2. **`Attempt<'a, A>` borrows the `Ask`.** Accepted. The scan and the lookup stay generic over `Ask`, the bound is a value a test sets, and the decision of E4 is one function: the three things section 4.4 asks for.
3. **Kept texts as a `BTreeMap`.** Accepted. The lookup by the bytes of the walked path gives what the list of main gave; "keep, then count" is unchanged (the keep at `links.rs:424`, the rule of 136 X13 at `:446-461`, the count at `:462`); the counting lines are byte for byte those of main. Case 66 is met in what it protects and not in its letter, which E6 makes impossible: finding F5. The 99 unit tests that main has in the crate, the 17 of `src/links.rs` among them, pass with what they expect unchanged (the branch has 108: nine new ones, all in `src/links.rs`), and the frozen target `config_open` passes as it is.
4. **`enter` asks `/.` for the root too.** Accepted: P8 as written.
5. **The unit cases 44 to 48 in `src/links.rs`.** Accepted: the test cases allow `src/links.rs` for 44 and 46 by name, and the hook of all of them lives there. They call `scan_with` and `resolve_with`, the functions that `scan_space` and `resolve_workdir` call.
6. **Existing unit tests changed "in names and one new field only".** Confirmed on every hunk of the diff that touches a test of main. `src/links.rs`: `io_of` and one `matches!` name `Halt`; `driven` names `Tried`; four staged `About` values got `stamp: Stamp::default()`; `Staged` got the listing, a log and helpers, and its `text` records the question after the answer, which changes no expectation; the test of case 49 got one part more and lost none. `src/sources.rs`: imports and the helper `scan_within` over `scan_with`. `src/workdir.rs`, `src/secrets.rs`, `src/error.rs`: no test changed. No existing test was weakened.

## Seeded faults

Each in a scratch copy of the workspace (`target/cr1-137/ws/`), never in the worktree; `cargo test -p pero-config --locked --lib` there, with its own build folder; logs in `target/cr1-137/out/fault-*.log`. Without a fault: 108 of 108. After the last fault the copy of `crates/pero-config/src` was compared with the worktree: no difference.

| Fault | Unit tests that fail, and how |
| --- | --- |
| A. Three attempts (`two_attempts` tries once more) | 43 (`(3, 1, "a third attempt")` where the refusal is expected), 44 (in its second layout the space folder is listed three times, `(2, 1)` and not `(1, 1)`), 46 (`Ok(<c>/k/cur/apps/app)` where the refusal is expected) |
| B1. Link texts kept per root of a lookup (`Attempt::path` forgets them) | 46, at its first part: the lookup returns `<c>/main/app` |
| B2. The same, with the texts given back for the end check, so that only L2 is broken | 46, at its second layout, by count: `read_link` for `<c>/cur` 3 times and not 2 |
| C1. No end check (`settle` takes every attempt as holding) | 44, 45, 46, 48 (45: the two sources of the first tree with no file and no fault; 46: `<c>/main/app`) |
| C2. No end check in the lookup only, the gap of case 29 on macOS | 46: the lookup returns `<c>/main/app` |
| D. One attempt only | 43, 44, 45, 46 |
| F2. The second attempt without its end check | 44, 46, by count (`read_link` for the link 3 times and not 4) |
| E. The end check reads only the first kept link | 48 only, by count (6 questions for links and not 9) |
| G. Kept texts used again across the two attempts | 44, 45, 46 |
| H1. The bound keeps one text more | 48 |
| H2. The bound keeps one text less | 48 and `forty_links_are_walked_and_forty_one_are_not` of 136 |
| I. "Count, then keep", the keep moved behind the count | 48, as a side effect: one question about an entry before "full" |
| **I2. "Count, then keep", the bound still checked at the read** | **None: 108 of 108. Finding F4** |
| M. The end check made also for an attempt that was out of date on its way | 43 (`(2, 2, …)` and not `(2, 1, …)`) |
| K. The walk of `entry` starts its count at 0 | 40 (the count 2 and not 3) |
| J. `entry` asks about an entry whose text is kept | 42 |
| **P. "Out of date" from a question of the scan becomes a fault of an entry** | **None: 108 of 108. Finding F1** |
| **P2. "Out of date" in the lookup becomes `WorkdirError::Read`** | **None: 108 of 108. Finding F1** |
| O. "Full" becomes a fault of an entry | 48 |
| L. The refusal of a lookup names the last candidate | 46 |
| T. "Full" of a lookup names the first candidate | 48 |
| **S. An error at the end check counts as "holds"** | **None: 108 of 108. Finding F2** |
| **E7. The count of listed entries carried into the second attempt** | **None: 108 of 108. Finding F3** |
| Z. `System::about` lets the system follow the last link (`fs::metadata`) | 40, 42, 48 and three tests of 136 |
| X8b. No second attempt of an open after a `NotFound` that follows the walk (case 49; the developer did not seed it) | `a_target_that_is_removed_after_its_link_was_read_is_walked_again`, at `links.rs:1621`, the first line of the new part |

So the three faults that the frozen tests do not catch (three attempts; texts kept per root; no end check in the lookup) each fail the unit case that names them, for the reason it names: 43, 44 and 46. The five survivors are corners of E2, E3, E7 and P3 in which the worktree is right by reading. One fault did not run: a text that is used again and does not count would walk a circle without end; case 40 asserts that count directly (3).

## The amended documents of 134 and 136

- `git apply --check -R --unidiff-zero tasks/137-config-scan-links/amendments.diff`: exit 0, prints nothing (W7).
- The proof the other way: the three documents of `origin/main` with `amendments.diff` applied by `patch -p1`, in `target/cr1-137/am/`, are byte for byte the three documents of the branch.
- `git diff -U0 origin/main...HEAD` for the two folders: 13 hunks in `tasks/134-config-sources/spec.md` (14 marked changes; L10 and L11 share one hunk), 3 in `tasks/134-config-sources/test-cases.md`, 5 in `tasks/136-config-open/spec.md`: the 22 marked changes and nothing else. No other file of the two folders changed.

## The six P3 of 136 that the task takes (section 13)

1. The unit test has its new part (case 49), and the fault X8b above fails exactly there. `twice` is unchanged.
2. Case 30 is in the frozen target and passes on every system; nothing of it is in the developer's diff.
3. and 4. The changes of section 7.3 are in the specification of 136; the code keeps a text before it counts it, as on main (finding F5 for the wording of case 66).
5. The comments of the five fields `source` (`SecretsError::Read`, `WorkflowFileError::Read`, `ScanError::Read`, `ScanEntryError::Read`, `WorkdirError::Read`) say that the error is that of the system or one the crate built, and the comments of the variants name the four built causes; `WorkdirError::CannotEnter` says "The error of the system, always".
6. The empty line in front of "**Added by development 1 of 136:**" is in `docs/open-questions.md`, from the commit of the design.

## Rules of `CLAUDE.md` and the limits of the task

- Every `unwrap()`, `expect(` and `panic!` of `links.rs`, `sources.rs` and `workdir.rs` is below the `#[cfg(test)]` line of its file (721, 810, 306). No print, no clock, no sleep, no thread, no `unsafe`.
- `grep -rn "unsafe_code\|target_os\|libc" crates/pero-config/src`: nothing. No `fs::` in `sources.rs` and `workdir.rs` above their test modules. In `links.rs` above line 721 only `fs::read_link` (152), `fs::symlink_metadata` (156), `fs::read_dir` (187), the type `fs::ReadDir` and the trait `std::os::unix::fs::MetadataExt`; none of `fs::metadata`, `.metadata()`, `File::open`, `OpenOptions`, `canonicalize`, `.exists()`, `try_exists`, `LastLink::Follow` (case 73, P9).
- Errors: the public enums are unchanged, with the failing value in the fields and the cause as `#[source]`; the new texts start in lower case, have no full stop, and hold a path or a number and no secret.
- No public item changed: the `pub use` lines of `lib.rs` are those of main. Outside the crate `scan_space(` and `resolve_workdir(` are called from `crates/pero-preflight/src/environment.rs` and the frozen tests only, on `origin/main` too.
- `git diff origin/main...HEAD --stat` for `Cargo.toml`, `Cargo.lock`, `crates/pero-config/Cargo.toml`, `tests/acceptance/Cargo.toml`, `clippy.toml`, `scripts`, `.github`, `CLAUDE.md`, `docs/concept.md`, `docs/later.md`, `docs/kickoff.md`, `crates/pero-platform`, `crates/pero-preflight`, `tests/acceptance/src`: nothing. No dependency was added.
- `git diff --exit-code 24bdc25 HEAD -- tests/acceptance`: exit 0. Against main the branch adds the 11 files below `tests/acceptance/tests/config_links/` and changes no other file there.
- The developer's commits (`git diff --stat 24bdc25 HEAD`) change only `error.rs`, `lib.rs`, `links.rs`, `sources.rs`, `workdir.rs` of `pero-config`, the three amended documents and `notes.md`: the files of section 9 (W4).
- The unit tests work in temporary folders, ask no network and wait for nothing.

## The Mac (macOS on APFS, the user 502), in the worktree

- `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first: 1 passed.
- `scripts/check.sh`: `==> all checks passed`, exit 0; 74 lines `test result: ok`, none failed. `pero-config` 108 unit tests; `config_links` 20; `config_open` 31; `config_sources` 60; `preflight_layers` 105. The lines with `did not` are the two of 134 that main has (`config_sources` case 26, a name that is not UTF-8; a unit test of the scan with a real name), none of this task.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, clean.
- The swap lines of `config_links` in that run, each with `2 of 2 rounds passed`: the calls; the moves; the first answer; the second answer; the refusal where the case allows it.

| Case | APFS |
| --- | --- |
| 20 | 6000; 6295; 2160; 2113; 1727 |
| 21 | 6000; 6355; 2075; 2114; 1811 |
| 22 | 6000; 6190; 2447; 2461; 1092 |
| 23 | 6000; 5051; 2956; 2950; 94 |
| 24 | 6000; 6330; 2659; 2680; 661 |
| 25 | 6000; 1601; 2982; 3018 |
| 26 | 6000; 1037; 2992; 3008 |
| 27 | 100000; 19917; 59276; 40724; 0 |
| 28 | 100000; 15059; 49031; 50969; 0 |
| 29 | 40000; 1992; 40000 |
| 30 | 40000; 9639; 19015; 20985 |

## Linux

One container, `pero-linux-cr1-137-run1`, started with `docker run --rm` and ended by itself with `runner exit 0`: `ubuntu:26.04`, kernel 7.0.12-linuxkit, aarch64, 12 processors, `fs.protected_symlinks = 1`, rustc 1.101.0, the tests as the user `pero` (id 1001). The worktree was mounted read-only and copied inside before the build. ext4 is `/e/cr1-137` on `/dev/vda1`, tmpfs is `/t`, the overlay is `/tmp`. The script is `target/cr1-137/linux/run1.sh`, the log `target/cr1-137/linux/logs/run1.log`, the table of all swap lines `target/cr1-137/out/linux-swap-table.txt`.

- `case_67` alone, first: 1 passed.
- The unit tests of `pero-config`, three runs on each of the three file systems: 108 passed in each of the nine. One line of a test of 134 in each, as on main: `a unit test of the stamp did not run: setting the access date of a file moves its change date on this system`.
- `config_links`, four runs on each of the three: 20 passed in each of the twelve (ext4 58 to 61 seconds, tmpfs 48 to 50, overlay 52 to 61). 132 swap lines, every one with `20 of 20 rounds passed`, and in every one the counted answers add up to the calls: no answer that is not allowed, no end by the watchdog, no line with `did not`. Together 5 040 000 scans, 28 800 000 lookups and 4 800 000 reads of a secrets file, 12 880 000 calls on each file system.
- The paced cases 25, 26 and 29 gave no refusal in any of their 36 lines (T6).
- Once each, on ext4: `config_open` 31 passed (13 swap lines, each 20 of 20), `config_sources` 60 passed, `preflight_layers` 105 passed.

The swap lines of the first run on each file system, each with 20 of 20 rounds: the calls; the moves; the first answer; the second answer; the refusal where the case allows it. The answers are: 20 and 21, the sources and files of the first tree, of the second tree; 22 to 24, the files of the size 1, of the size 2; 25 and 26, the first tree, the second tree; 27, the candidate of the first root, of the main root; 28, `NotAFolder`, `NotFound`; 29, the candidate of the first root, which both trees have; 30, the value of the own file, `ForeignOwner`.

| Case | ext4 | tmpfs | overlayfs |
| --- | --- | --- | --- |
| 20 | 60000; 377104; 12482; 11780; 35738 | 60000; 762785; 22107; 21479; 16414 | 60000; 233486; 24674; 24846; 10480 |
| 21 | 60000; 370376; 14287; 12124; 33589 | 60000; 759895; 22352; 22812; 14836 | 60000; 243958; 23399; 23404; 13197 |
| 22 | 60000; 381778; 20292; 20296; 19412 | 60000; 833660; 22560; 23207; 14233 | 60000; 240211; 27768; 27385; 4847 |
| 23 | 60000; 412503; 23089; 23031; 13880 | 60000; 1013361; 21338; 20342; 18320 | 60000; 316892; 24834; 24634; 10532 |
| 24 | 60000; 763603; 21134; 21074; 17792 | 60000; 1625965; 23254; 23843; 12903 | 60000; 484204; 27828; 26639; 5533 |
| 25 | 60000; 29918; 30011; 29989 | 60000; 29980; 29992; 30008 | 60000; 29936; 29982; 30018 |
| 26 | 60000; 26000; 29919; 30081 | 60000; 29937; 29995; 30005 | 60000; 19400; 30530; 29470 |
| 27 | 1000000; 2725070; 161188; 466293; 372519 | 1000000; 5579940; 445150; 330994; 223856 | 1000000; 1954096; 263834; 132652; 603514 |
| 28 | 1000000; 2047939; 301797; 297497; 400706 | 1000000; 4031230; 384194; 370651; 245155 | 1000000; 1177305; 407798; 431326; 160876 |
| 29 | 400000; 174206; 400000 | 400000; 192825; 400000 | 400000; 120987; 400000 |
| 30 | 400000; 790973; 151511; 248489 | 400000; 1756455; 276513; 123487 | 400000; 573514; 194480; 205520 |

The share of refusals with a swapper that is not paced lies inside what T6 measured (at most 89 in 100 of the scans and 74 in 100 of the lookups): the highest here are 60 in 100 of the scans on ext4, case 20, and 60 in 100 of the lookups on the overlay, case 27.

**The two known kinds of third answer.** No third answer of any kind was seen, on the Mac or on Linux: every answer was the old state, the new state or the refusal. So what was seen stays inside H1 and H2, and neither kind that the design review recorded showed (H4, point 5: two links that go there and back within one attempt; H4, point 7: one link under two spellings on APFS). The frozen cases do not build those two layouts, so these runs say nothing about them; they remain as recorded, for the tasks 028 and 138.

## What did not run

- Nothing as the user 0, and nothing with a real link of a second user (unit case 47 holds those rules with built values).
- The seeded faults ran on the Mac only and against the unit tests only, not against `config_links`. The fault "a text that is used again does not count" did not run (it does not end).
- The whole `scripts/check.sh` did not run on Linux; there ran the unit tests of `pero-config`, `config_links`, and `config_open`, `config_sources` and `preflight_layers` once on ext4. The pull request check runs the whole.
- On the Mac `config_links` ran once, inside the check. The 20 runs of case 72 and the 10 of case 74 are the integration tester's.
- The branch was built and tested as it is, with main `040a26c` in it; with `666bd27` only the trial merge was made, not a build.

## Leftovers

Nothing in the worktree's own files was changed: `git status --porcelain` printed nothing before this file was added. No container of this review runs or is left (`docker ps --filter name=pero-linux-cr1-137` lists nothing); no image was built or pulled; nothing was deleted with `rm`; no process was signalled. `cargo clean` ran once, for the scratch copy alone (430.6 MiB of its build output).

- `target/cr1-137/` in the task worktree, ignored by git: `ws/` (the scratch copy of `crates`, `tests` and the workspace files, equal to the worktree in `crates/pero-config/src`, without build output), `am/` (the three documents of main with the amendments applied), `out/` (diffs and logs), `linux/` (`run1.sh` and `logs/`), `fault.sh`, `docker-run1.sh`, `swap.awk`. It is the person's to remove.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` in the task worktree grew by the check and the lint of this review.
- The folder `/tgt/cr1` on the Docker volume `pero-linux-target-137`: the Linux build output of this review.
- The folder `/e/cr1-137` on the Docker volume `pero-linux-ext4`: empty, as the listing at the end of the run shows.
- The volume `pero-linux-cargo` was used and holds nothing of this review.

## `ls -d ~/.pero`

At the start: `ls: /Users/otiun/.pero: No such file or directory`. At the end: `ls: /Users/otiun/.pero: No such file or directory`. In the container `/home/pero/.pero` did not exist before the first test and after the last.
