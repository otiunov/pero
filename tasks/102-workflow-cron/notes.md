# 102-workflow-cron: notes

## Design, iteration 1

### What was written

- `spec.md`: the decisions D1 to D21, the interface, the statements of section 5, the examples of section 6, the tests, the dependencies, the notes for 210, 220 to 222 and others, the files, the backlog of 101, the assumptions A1 to A16.
- `test-cases.md`: 214 cases: 195 of kind A, 5 of kind U, 6 of kind C, 7 of kind R and 1 of kind I.
- `docs/open-questions.md`: the section `## 102-workflow-cron`, with A1 to A16. Six are for the person: A1, A4, A5, A8, A13 and A14.
- No code of the task and no test is in the tree.

The tables of sections 6.1 to 6.5 of the specification, the fault texts of section 6.6 and the table of windows in the test cases were printed by the prototype and put into the documents by a script, not typed. The specification was put together from two parts and six printed tables (`target/design-102/assemble2.pl`), the test cases from one part and one printed table (`fixtc.pl`).

### The design machine

- macOS 27.3.1 on arm64, rustc 1.101.0 (the pinned toolchain).
- The time zone database of the system: release 2026f (`/usr/share/zoneinfo/+VERSION`), 599 names.
- `croner` 5.1.2 and `jiff` 1.1.1, both from the local registry, with the features of the workspace list (`std` and `jiff`; `std` and `tzdb-zoneinfo`). `chrono` 0.4.46 is in the lock file of the prototype as an optional dependency of `croner` and was never compiled.
- Every build was `cargo build --offline --release`; nothing was fetched.

### The prototype

A scratch crate, `target/design-102/proto/` (`proto102`), with a workspace table and a target folder of its own, never a member of the workspace. Its library holds the dialect, the rule of section 5.5 as the construction of section 9 of the specification, a brute force walk over every minute of UTC that uses only `TimeZone::to_datetime`, and the search of `croner` on zoned date-times for comparison. A second scratch crate, `target/design-102/proto101/`, runs the merged `validate` of 101 on files.

Every binary was started under `perl -e 'alarm shift; exec @ARGV' <seconds> <binary>`, with `TZ` and `TZDIR` not set unless a line below says so. No run hit its limit, and `pgrep -fl design-102` showed no process of this worktree at the end.

| Binary | What it showed |
| --- | --- |
| `dialect` | What `croner` 5.1.2 accepts beyond the dialect (section 6.7 of the specification), and that it takes the canonical text of every expression of section 6.1 |
| `zones` | Which names `jiff` finds and which it refuses (section 6.3). Run also with `TZDIR` set to an empty folder and to a folder that does not exist (the library falls back to `/usr/share/zoneinfo`), and to a folder with only `Europe/Kyiv` in it (that folder is used) |
| `sweep` | 25 zones, every change of offset from 1972 to 2037 with two days on each side, 22 expressions: 39,930 windows, 21,955,706 fire times and 57,872,823 calls backwards. The construction and the brute force walk agreed everywhere: 0 differences. The search of `croner` on zoned date-times differs as section 6.7 lists |
| `fire` | Single expressions over a span, among them `30 23 30 3 *` in `America/Nuuk`, 2023 to 2025: the rule fires at `2024-03-31T01:00:00.000Z`, and `croner` skips that run under each of its three settings |
| `cost`, `first` | The numbers of B4: a usual call 0.2 to 1.2 µs, `0 0 29 2 *` across eight years 14 µs, `* * 29 2 *` in `Europe/Kyiv` 105 µs, `* 1 * * *` in the second pass 5 µs; the first lookup of a zone 1.2 ms, of another 0.26 ms, of a known one about 20 ns. `croner` gives an error for an expression that never fires only after 4 to 17 ms, which is one reason for `NoDate` |
| `size_a`, `size_b` | 888,112 bytes without `croner` and 985,392 with it; 689,360 and 774,304 when stripped |
| `accepted`, `messages`, `docs4` | The tables of sections 6.1, 6.2, 6.3 and the fault texts of section 6.6 |
| `cases4` | The 79 windows of section 6.4. For each the list of the construction is the list of the brute force walk, and the chain of `next_after`, `last_at_or_before` of every row, of one second before every row and of the end of the window are asserted. The output is byte for byte the same with `TZ=Pacific/Apia` |
| `points4` | The 75 rows of section 6.5; the same with `TZ=America/New_York` |
| `proto101` | The merged code of 101 gives no fault for a `schedule` today, sound or broken (15 files), and the two files that do not read give the texts of 100 that section 6.6 quotes. For `ORDER-S`, `CUT-A` and `CUT-B(100)` it gives their lists without the faults of this task; the lists of the specification add the two faults by 101, O1 and O4, and were not run, since the code does not exist yet. The case of the backlog (section 12, finding 1) gives the 101 entries that the review expects |

Checked by hand, from the rules of the zones and not from the output: every row of WAW-1 to WAW-4, KYIV-1 to KYIV-6 and KYIV-13 to KYIV-19, LON-1 to LON-3, NY-1 to NY-4 and NY-9 to NY-11, LHI-1 and LHI-2, SAO-1 and SAO-2, APIA-1 to APIA-5, MON-1 and UTC-15, and the number of rows of KYIV-7 to KYIV-12 and LHI-3 to LHI-8. The rules used: `Europe/Warsaw` and `Europe/Kyiv` change at 01:00 UTC on 2024-03-31 and 2024-10-27, as `Europe/London` does; `America/New_York` at 07:00 UTC on 2024-03-10 and at 06:00 UTC on 2024-11-03; `Australia/Lord_Howe` by 30 minutes at 15:00 UTC on 2024-04-06 and at 15:30 UTC on 2024-10-05; `America/Sao_Paulo` at 03:00 UTC on 2018-11-04 and at 02:00 UTC on 2019-02-17, and never since; `Pacific/Apia` skips 2011-12-30 at 10:00 UTC of that day; `Africa/Monrovia` is 44 minutes and 30 seconds behind UTC until 1972.

Other checks:

- `git grep` on `tests/acceptance/`: only `workflow_validate` calls `validate` and `check_bytes` from outside the crate, `schedule` stands there in comments only, and its one `match` on `ValidationError` has a `_` arm. No frozen test of 101 changes.
- The lock file of the prototype against the lock file of the workspace: the only new packages are `croner` and `chrono`.
- The source of `jiff` 1.1.1, read: where it looks for the database (`TZDIR`, then `/usr/share/zoneinfo`, `/usr/share/lib/zoneinfo`, `/etc/zoneinfo`), that it looks again at a zone file after five minutes of its own monotonic timer, that an empty database refuses every name, `utc` included, and that it takes a link in the folder as a zone, which is the ground of A8.
- A constant of the type `Timestamp` outside `pero-contracts` does not compile (E0493, `proto101/src/bin/endconst.rs`), so `Timetable::end()` is a function.

### What was not run

- Nothing on Linux. What the specification says about Linux (`localtime` in the folder of the database on Debian and Ubuntu, a system without the database) is read from the source of `jiff` and not tried.
- `scripts/check.sh`: this step changes no code and no manifest.
- No database release other than 2026f. The expected values lie in 2025 or earlier (UTC apart) and use only rules that the IANA database has held since 2022b, the first release with the name `Europe/Kyiv`.

### Changes outside the task folder

- `tasks/101-workflow-validate/spec.md`: M4 says 349 where it said 346, and one line at the top points to section 5.10 of this specification. `tasks/101-workflow-validate/test-cases.md`: case 163 names `EXAMPLE` of 011 where it named the `schedule` block of the concept, and one line at the top points to the cases that replace it. This is finding 4 of code review 1 of 101, which the review addresses to the owner of the specification. I judged that the designer of the next task of the same crate may make it: both corrections were already asked for by design review 1 of 101 (findings 2 and 3), neither changes what a test checks, and the code already follows the corrected reading. The statements of 101 that this task really changes (G1, D18, G5, O1, M1, M3, section 5.11, X3, section 7) are not edited in place: they are listed in section 5.10 and hold from the approval of this specification.
- `docs/open-questions.md`: two empty lines, before `## 114-state-history` and before `## 121-wrapper-logs`. Finding 3 of code review 1 of 101 is about the end of the section of 101, which was followed directly by the heading of 121 then; the section of 114 has been put between them since.

### The backlog of 101

| Finding of code review 1 | Who closes it |
| --- | --- |
| 1, the missing test for a list that is too long once the group of the commands is full | The developer of 102, as unit test (case 197) |
| 2, the ambiguous link `validate` in `lib.rs` | The developer of 102 (cases 205 and 212) |
| 3, the empty line in `docs/open-questions.md` | Done with this design |
| 4, M4 and case 163 of the documents of 101 | Done with this design |

### For the main session

- No split and no contracts task. A P3 note for the contracts owner is in section 10 of the specification: a `const` constructor of `Timestamp`.
- Twelve more headings of `docs/open-questions.md` have no empty line before them: those of 015, 012, 011, 020, 120, 130, 110, 150, 131, 140, 132 and 154. I left them: they stand between the sections of other tasks, and every changed line there can meet a branch in work.
- The branch starts at 2ffd336, and main has moved since (134 and 017). The new section stands at the end of `docs/open-questions.md`, after the section of 154, which is still the end of that file on main 9e0a27d.
- A8 is also a note for 131: `timezone: localtime` is accepted on Debian and Ubuntu, in a space file as in a workflow.

### Left behind

Everything is under `target/design-102/` in the worktree, which git ignores: 162 MB, of which 159 MB are the two build folders `proto/target` and `proto101/target`. Nothing is in the source tree and nothing in the system temp directory. `cargo clean` in the worktree removes all of it with the rest of `target/`, and so does the removal of the worktree.

- `proto/`, `proto101/`: the two scratch crates with their sources, lock files and build folders.
- `spec-part1.md`, `spec-part2.md`, `spec-part2b.md`, `spec-part2c.md`, `tc-part1.md`, `piece-*.md`, `assemble.pl`, `assemble2.pl`, `fix2.pl`, `fix3.pl`, `fixtc.pl`, `mkcases4.pl`, `mkpoints4.pl`, `wintable.pl`: the parts of the two documents and the scripts that put them together.
- `build-*.txt`, `out-*.txt`, `out-*.md`, `*.err`, `lock-*-names.txt`, `board.txt`, `main-open-questions.txt`: the output of builds and runs, and two files printed from git for comparison.
- `empty-tzdir/`, `tzdir-one/Europe/Kyiv`: the folders of the `TZDIR` runs; the second holds one copied zone file.
- `size_a.stripped`, `size_b.stripped`: the stripped copies of the two programs of the size comparison.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 1, before development and without the code of the task. The branch was first updated with main 9e0a27d (merge commit 42712bc, clean).

### Files and tests

One new target of the acceptance crate, `workflow_cron`, in `tests/acceptance/tests/workflow_cron/`: 15 new files, 195 tests, one per case of kind A (1 to 195). The number in a test name is the number of the case. No case is left out, and none is bent. No other file under `tests/acceptance/` is changed; `tests/acceptance/Cargo.toml` and `Cargo.lock` are unchanged, because Cargo discovers the target as it does those of the merged tasks, and the tests need only `pero-workflow` and `pero-contracts`, which the crate already names.

| File | Tests | Cases |
| --- | --- | --- |
| `main.rs` | none: the rules of the cases and the list of modules | |
| `support.rs` | none: `zone`, `cron`, `tt`, the check of an error (`check_cron_error`, `check_zone_error`, `check_schedule_error`, `check_fault`), the recipe of a window (`check_window`, `check_window_case`), a single call (`check_point_case`), `F` (`f`), the check of both functions (`faults_of`, `assert_faults`) | |
| `table_6_1.rs` to `table_6_6.rs` | none: the tables of sections 6.1 to 6.6, row for row | |
| `dialect.rs` | 7 | `case_001_…` to `case_007_…`: 1 (table 6.1), 2, 3 and 4 (table 6.2), 5, 6, 7 |
| `zones.rs` | 5 | `case_008_…` to `case_012_…`: 8, 9 and 10 (tables 6.3), 11, 12 |
| `timetables.rs` | 8 | `case_013_…` to `case_020_…`: 13 to 20 |
| `windows.rs` | 79 | `case_021_window_utc_1` to `case_099_window_end_2`: 21 to 99, one per window of section 6.4, the name ends with the label |
| `points.rs` | 75 | `case_100_point_pt1` to `case_174_point_pt75`: 100 to 174, one per row of section 6.5 |
| `intervals.rs` | 2 | `case_175_…`, `case_176_…` |
| `validation.rs` | 19 | `case_177_doc_1_…` to `case_189_doc_13_…` (177 to 189, DOC-1 to DOC-13), `case_190_order_s_…`, `case_191_cut_a_…`, `case_192_cut_b_…`, `case_193_doc_6_…`, `case_194_…`, `case_195_…` |

A table test (cases 1, 3, 4, 9, 10) names the case, the number of the row and its text in every failure. A window test names the case, the label, the step of the recipe and the row.

Four things go beyond the letter of a case; each holds only statements and literals of the specification:

- Case 2 also compares every two rows of section 6.1 with `==`: equal exactly when the table gives the same five lists (C7, D4).
- Case 7 also uses `CronField::ALL`, `as_str()`, `min()` and `max()` in `const` items, because section 4 writes them as `const`.
- Case 8 also asks `Zone::utc()` and `Zone::named("UTC")` for the first row of UTC-1 (Z1).
- The column “after the row before” of section 6.4 is held (`Row::At(n, moment, distance)`) and checked against the moments, and the count and the expression of every window in `test-cases.md` are checked against section 6.4.

### The points of design review 1, “For the acceptance test author”

| Point | What was done |
| --- | --- |
| Take every table as printed | The tables are copies; nothing was recomputed into them |
| No test from the general sentences of F10 and R7 | None. Case 175 checks what its row says: an interval starts where the one before ends, and the four lengths of WAW-1 and WAW-2 |
| Z6 has no test | None, and none for Android |
| NUL, tab, line break, U+00A0, U+2028 | Written as the Rust literals of the tables (`\0`, `\t`, `\n`, `\u{a0}`, `\u{2028}`); the second row of 6.2 is `"   "`. The comparison script reads the same escapes back |
| END-1 and END-2 | Their window ends at `9998-12-31T23:59:59.999Z`; step 2 of the recipe expects `None` after the last row for every window, and there the range ends before the window does |
| No name from the last paragraph of 6.3 | None is held, neither as found nor as refused |
| Case 16 (e) | The default `Mars/Olympus` is passed as it is, and the call must be `Ok` with the zone `Europe/Warsaw` |
| The helper `zone` | Its panic names the zone, the error of the product, the nine zones the tests need and “on Linux install the package tzdata, which fills /usr/share/zoneinfo”. Where a case expects an error or a fault and meets `ZoneError::NoDatabase` instead (cases 10, 11, 17 and the files of 177 to 193), `support::database_is_there` fails with the same text. The cases DOC-1 and DOC-4 make their zone with `zone` first, so that a missing zone is named and not shown as an unexpected fault |

### How the tables were compared with the specification

Two scripts under `target/accept-102/gen/`, in two directions:

- `gen.py` printed the rows of the Rust tables from the Markdown tables of section 6, and `gen2.py` the lines of `windows.rs` and `points.rs` from the cases 21 to 174. Nothing was typed.
- `check_tables.py <worktree>` reads the committed `.rs` files, builds the Markdown lines of the specification from them again and compares them with `spec.md` and `test-cases.md` line by line. Last run on the committed files: 6.1 29 lines, 6.2 82, 6.3 16 and 29, 6.4 374 lines (79 windows, 1,118 fire times), 6.5 75, 6.6 13 documents, the file and the six faults of `ORDER-S`, `SCHED`, the texts of `CUT-A` and `CUT-B`, the cases 21 to 99 (79 lines) and 100 to 174 (75 lines): all equal, `problems: 0`.

### The stand-in and the seeded faults

The target cannot compile against the crate before development. It was checked against a stand-in under `target/accept-102/ws/`, which is not committed and on which the committed tree does not depend: a scratch workspace with a crate `pero-workflow-standin` (library name `pero_workflow`) that passes the merged `pero-workflow` on through its public interface and adds the interface of section 4, written from section 5 on `jiff` 1.1.1 without `croner`, and a crate whose test target is the committed `tests/acceptance/tests/workflow_cron/main.rs`. Everything was built with `--offline`. The reference is written from the specification, not from the programs under `target/design-102/` and `target/dr1-102/`: of those I read only the manifest of the prototype, for the features of `jiff`.

- All 195 tests pass against the stand-in.
- 108 faults were seeded, one at a time (`ACCEPT102_FAULT=<n>`, list in `target/accept-102/gen/faults.txt`, results in `out/faults-summary-5.txt`): 99 are caught, 9 pass unnoticed. No run hit its limit.

The nine that pass. Closing one needs an expected value that is no literal of the specification, so I did not add a test; each is a possible case for a specification review:

| Fault | Statement | Covered by a case of kind U or R |
| --- | --- | --- |
| Q cuts the escaped form at 64 characters also inside an escape | M1, Q of 100 | R 211 (Q is the function of 100, used and not copied), and the tests of 100 |
| Round the clock only when both day fields are open too | C10 | None: no row of 6.1 and no window has all 24 hours with a restricted day |
| `schedule.timezone` is not judged when `enabled` is false | V6 | None: DOC-7 has `enabled: false` with a broken expression only |
| A number is read with arithmetic that wraps at 256 (`256` read as 0) | C5 | None: no out-of-range number of 6.2 or of case 5 falls into the range of its field when it is taken modulo 256 |
| `value` of `OutOfRange` loses its leading zeros | E2 | None: no out-of-range number of 6.2 or of case 5 is written with leading zeros |
| A carriage return separates fields | C1 | None: 6.2 has a tab, a line break, U+00A0 and U+2028, no carriage return |
| A fire time of a schedule round the clock is cut to a whole minute | F7 | None: `Africa/Monrovia`, the zone with seconds in its offset, has only MON-1, a time of day; case 200 (U) walks 2024, where no zone has such an offset |
| Inside one entry the range of the first number is judged before the form of the rest (`70-x`) | E1 | None |
| A range with a step equal to its distance is refused (`0-10/10`) | C5 | None |

### Runs

Machine: macOS 27.3.1 on arm64, rustc 1.101.0, zone database 2026f. Every command ran under a limit; test binaries were started under `perl -e 'alarm shift; exec @ARGV' <seconds>`; output is under `target/accept-102/out/`.

| Run | Arrangement | Result |
| --- | --- | --- |
| `workflow_cron` | stand-in | 195 passed, 0 failed, 0 ignored; the binary takes 0.05 to 0.12 s, with `--test-threads=1` 0.28 s |
| The same with `TZ=Pacific/Apia` and with `TZ=America/New_York` | stand-in | 195 passed, each (cases 201 of the integration tester will repeat it on the product) |
| The same with `TZDIR` set to an empty folder | stand-in | 195 passed: `jiff` falls back to `/usr/share/zoneinfo` (case 202) |
| The same with `TZDIR` set to a folder with only `Europe/Kyiv` | stand-in | 117 passed, 78 failed, and each of the 78 texts names its zone and `tzdata` |
| The same with a stand-in that answers `NoDatabase` for every name but `UTC` | stand-in | 70 passed, 125 failed, each text names `tzdata`. The 70 need no zone but UTC |
| 108 seeded faults | stand-in | 99 caught, 9 unnoticed, as above |
| `cargo clippy --offline -p accept102 --all-targets -- -D warnings` with `CLIPPY_CONF_DIR` set to the worktree | stand-in | exit 0, no warning for the test files (the stand-in itself allows `clippy::all`). The scratch crate has the lint table of `tests/acceptance/Cargo.toml` (`unsafe_code = "forbid"`), which does not take the table of the workspace; the files hold no `todo!`, `unimplemented!`, `unreachable!`, `dbg!` or print |
| `cargo fmt --all -- --check` | real tree | exit 0. The tables of 6.1 and 6.2 carry `#[rustfmt::skip]`, so that a row stays on one line |
| `cargo test --workspace --exclude pero-acceptance` | real tree | exit 0, 27 results, all ok |
| `cargo test -p pero-acceptance --lib --test <each of the 24 other targets>` | real tree | exit 0: the library and 24 targets, all ok (`workflow_parse` 196, `workflow_validate` 161) |
| `cargo test --offline -p pero-acceptance --test workflow_cron --no-run` | real tree | Does not compile, as expected before development: 20 errors, all E0432 (the names `CronError`, `CronExpr`, `CronField`, `ScheduleError`, `Timetable`, `Zone`, `ZoneError` are not in `pero_workflow`) and E0599 (no variants `InvalidCron` and `InvalidTimeZone`, and methods on the unresolved types) |

Not run:

- Nothing on Linux. A red run there for a missing zone is explained by the text of `zone`.
- A machine that really has no zone database: on this Mac `jiff` always finds `/usr/share/zoneinfo`. `NoDatabase` out of a real lookup is case 199 (U).
- `scripts/check.sh`: until development it is red for the acceptance crate, because `workflow_cron` cannot compile; the rest of the workspace is as on main.
- `cargo clippy --workspace --all-targets` on the real tree with the new target: it cannot pass before the target compiles. The developer's first `scripts/check.sh` is the first run of it.

### Moments after 2026

Every expected moment in a zone other than UTC lies in 2025 or earlier. Moments after 2026 stand only with `UTC`, which no release of the database changes: UTC-9 (to 2032), UTC-10 (2096 to 2108), PT13 to PT15, END-1, END-2 and PT67 to PT75 (3996 to 4000 and 9998). UTC-1, UTC-2 and PT1 to PT12 are in December 2026.

### The open questions of the person, and planned tasks

The tests freeze the design as approved. Which cases an answer would change:

- **A5, the border between the two kinds of schedule.** If every schedule followed the rule of times of day (the concept's two sentences, taken for every expression): the 13 windows KYIV-8, KYIV-10, KYIV-11, KYIV-12, KYIV-18, LON-5, NY-6, NY-8, NY-9, NY-10, LHI-3, LHI-5 and LHI-8 (cases 49, 51, 52, 53, 59, 65, 71, 73, 74, 75, 79, 81, 84), PT33 and PT35 to PT39 (cases 132, 134 to 138), case 19 (b), case 175 (NY-9, LHI-5) and the last column of case 1. If the border moved to “the hour field is written `*`”: case 1 (the row `0 0-23 * * *`), case 19 (b) and KYIV-18 (case 59). The border of `croner` (exactly one minute and one hour) would also move KYIV-13 to KYIV-17, NY-3 and NY-4 (cases 54 to 58, 68, 69) and case 176 to elapsed time.
- **A14, `croner`.** As designed, or without `croner` behind the same behaviour: no window changes. If `croner` applied the zone too: APIA-2 and APIA-5 (cases 93, 96) and PT47 to PT49 (cases 146 to 148). If the variant `CronError::Unsupported` went with the library: case 6 (a) and its part of (b), and the cases 198 (U), 203, 204 (C) and 209 (R), which are not mine.
- **A1, the dialect.** A wider dialect (names, `7` for Sunday, `?`) takes rows out of section 6.2, so cases 3 and 4 change by those rows; `7` also changes DOC-7 (case 183) and case 17 (d). Case 1 would gain rows. No window changes.
- **A8, `localtime`.** No test holds the name. Refusing it would add a row to case 10 and change none.
- A4 (two restricted day fields: either names the date) is also for the person: UTC-4 to UTC-7 and UTC-15 (cases 24 to 27, 35) turn on it. A13 is 210's to decide and changes no case here.

Planned tasks: 022 may reword the decision “Time” of `CLAUDE.md`; it changes no behaviour and no test, unless it removes `CronError::Unsupported` (see A14). 210 uses the timetable and changes no test of this target.

### Left behind by this step

Everything is under `target/accept-102/` in the worktree, which git ignores (378 MB, of which 375 MB are the build folder `ws/target`); `cargo clean` in the worktree or the removal of the worktree takes it away. Nothing is in the source tree, in the system temp directory or in a session folder, and no process is left (`pgrep -fl 'workflow_cron|accept-102'` shows none).

- `gen/`: `gen.py`, `gen2.py`, `check_tables.py`, `faults.txt`, `run_faults.sh`.
- `ws/`: the scratch workspace (`Cargo.toml`, a copy of the root `Cargo.lock`, `standin/`, `accept/`, `target/`).
- `out/`: the output of the builds, runs and sweeps.
- `empty-tzdir/` (empty) and `tzdir-one/Europe/Kyiv` (one copied zone file).

## Development, iteration 1

### What was built

All of it is in `crates/pero-workflow/`, exported from the root of `pero_workflow` as section 4 of the specification writes it.

| File | What |
| --- | --- |
| `src/cron.rs` (new) | `CronField`, `CronExpr` (`parse`, `values`, `is_round_the_clock`), `CronError` with the texts of M1. The reader of the dialect is Pero's own: the text is cut at spaces and tabs, each field is read into a set of bits, and the faults come in the order of E1 (the form of the whole entry, its first number, its second, their order, the step). A number of any length is read by a function that stops counting above 1,000, so nothing overflows or wraps. `NoDate` is judged from the sets (C9). The canonical text of the five sets (`*` for a full set, the ascending list otherwise) is given to `croner`, built with seconds and years disallowed; a refusal is `Unsupported` |
| `src/zone.rs` (new) | `Zone` (`utc`, `named`, `name`), `ZoneError`. `UTC` is answered without a lookup; every other text goes to a private `lookup(&TimeZoneDatabase, name)`, which `Zone::named` calls with `jiff::tz::db()` and unit case 199 with `TimeZoneDatabase::none()` |
| `src/timetable.rs` (new) | `Timetable` (`end`, `new`, `of`, `cron`, `zone`, `next_after`, `last_at_or_before`, `last_interval`), `ScheduleError`. The construction of section 9 |
| `src/fault.rs` | `ValidationError::InvalidCron { error }` and `InvalidTimeZone { error }`, after `DefaultNotAChoice` and before `ZeroDefaultTimeout`; their arms in `step()`, which still has no `_` arm. The field `error` carries no `#[source]` and no `#[from]` |
| `src/validate.rs` | `judge_schedule`, called between the loop over the parameters and the default timeout. The unit test `a_schedule_gives_no_fault_yet` is replaced (see “Unit tests”) |
| `src/lib.rs` | The two modules' exports and the crate text: it describes the check of `schedule`, the two kinds of schedule and the interval, no longer says that validation does not judge `schedule`, and links the function as ``[`validate()`]`` |
| `Cargo.toml` | `croner = { workspace = true }` and `jiff = { workspace = true }`, no feature of its own |

`error.rs`, `read.rs` and `check.rs` are unchanged; Q is `error::quoted`, used and not copied. No signature of 101 changed. No public signature holds a type of `jiff` or of `croner`. No function takes a clock, and none reads the system time, the zone of the machine or the environment.

### How the code keeps away from the zoned search of `croner` and from its panics

- `croner` is called in three places only: `CronParser::builder().seconds(Seconds::Disallowed).year(Year::Disallowed).build().parse(..)` in `CronExpr::parse` (and once more in unit case 198), and `Cron::find_next_occurrence` and `Cron::find_previous_occurrence` in `Timetable::calendar_next` and `Timetable::calendar_previous`. The argument of both searches is a `jiff::civil::DateTime`. No `jiff::Zoned` value exists anywhere in the crate, so the search on zoned date-times cannot be reached.
- On `jiff::civil::DateTime` the `resolve_civil` of `croner` always answers `Resolution::Single` (`time/jiff_impl.rs`), so the arms `Ambiguous` and `Gap` of its `walk`, the function `gap_edge` with its `unreachable!`, and `other_fold_edge` are never entered. The `debug_assert_eq!` in the arm `Single` compares a date-time with itself converted there and back. The unit tests and the 195 acceptance tests run in a debug build, with debug assertions on.
- Every `Result` of the library becomes `CronError::Unsupported` (the parser) or `None` (a search). No text of `croner` or of `jiff` is kept.
- The zone arithmetic is in `timetable.rs`, on `jiff::tz::TimeZone`: `to_datetime`, `to_offset`, `to_ambiguous_timestamp` (only its `offset()`), `following`, `preceding`, and `Offset::to_datetime` and `Offset::to_timestamp`.
- The loops: `next_time_of_day` over the named times of a repeated stretch; `last_time_of_day` over the fire times between its first candidate and the argument; `moment` over the changes of offset after a gap; the two searches by elapsed time over the changes of offset. None steps through minutes, hours or days, and no function calls itself.
- Design review 1, finding 8: the start of the stretch of a moment t in the search backwards is `preceding(t + 1 s).next()`, because `preceding(t)` leaves out a change at t itself and a change is a whole second. A unit test stands at the moments of three changes.

### Where the specification was read one way among several

1. **Z7, a zone file that cannot be read.** `lookup` gives `Unknown` for every lookup without a named zone when the database is not empty, also when the library failed for another reason than a missing name. Recorded as A17 in `docs/open-questions.md`.
2. **F4, a gap without a change after it.** `moment` walks `following` from the earlier of the two readings of the local time and takes the first change whose local time is at or after it; when the rules hold none, the search returns `None`. The walk has no cap of its own. Recorded as A18.
3. **C7, equality.** `CronExpr` compares its five sets; the value of the cron library inside is made from the sets alone and is not compared.
4. **C5, numbers.** A number above 1,000 is “too large”, whatever its digits: out of range as an end of a range, and a `Step` fault as a step. No field and no step that can be kept comes near 1,000.
5. **T3 at the start of the range.** `last_interval` looks for the start with the search backwards from one second before the end, without the range, and applies the range to both ends afterwards; so a fire time before 1970 is no start (PT59, PT63).
6. **Section 9, “take the earlier moment”.** For a time that happens twice and for a time in a gap the code takes the smaller of the two moments that the two offsets give, and does not rely on which of `before` and `after` is which.
7. **X10.** The sound half of the dropped unit test (the `FULL` example with its `schedule` block has no fault) is kept as a test of its own, `the_example_with_its_schedule_has_no_fault`.
8. **Case 200.** The walk starts one day before each window, so that it knows the local times already shown; UTC is walked as a tenth zone; every zone also gets a window without a change (2024-06-15). Where the walk holds no fire time at or before a probed minute, the test asserts that `last_at_or_before` is `None` or not later than the start of the walk. The test asserts the number of changes of 2024 that each zone must have (2 for Warsaw, Kyiv, London, New York and Lord Howe, 0 for the others), 23 windows in all, and more than 8,832 fire times, so that it cannot pass empty-handed.

### The eight gaps of the acceptance tests

Each is decided by a statement of section 5; none needed an assumption. Each fault was seeded by hand, one at a time, the unit tests were run under an alarm of 300 seconds, the named test failed, and the file was restored with `git checkout --`.

| Gap | Statement that decides | Unit test | Seeded fault, and what failed |
| --- | --- | --- | --- |
| C10 with a restricted day field | C10: “The minute and the day fields play no part”; with F3 for the fire times | `cron::tests::round_the_clock_is_judged_by_the_hour_field_alone`, `timetable::tests::a_restricted_day_field_does_not_change_the_kind_of_a_schedule` (`30 * 3 11 *` in New York fires at both 01:30 of 2024-11-03; `30 0-22 3 11 *` once) | `is_round_the_clock` also asks for both day fields open: both tests failed |
| V6 for `timezone` with `enabled: false` | V6: “the two are reported also for `enabled: false`” | `validate::tests::the_zone_of_a_schedule_that_is_off_is_judged` | The zone is skipped when `enabled` is `Some(false)`: it failed |
| C5, a number that wraps at 256 | C5: “A number of any length is read without overflow: one that is too large for its place is out of range (for a or b) or too large a step” | `cron::tests::a_number_does_not_wrap` (256, 259, 65,536, 65,539, 2^32, 2^64 and their kin as a value, as an end and as a step) | The value is taken modulo 256: it failed |
| E2, leading zeros in `value` | E2: “`value` keeps leading zeros” | `cron::tests::the_value_of_an_out_of_range_number_keeps_its_leading_zeros` (`060`, `0024`, `000`) | `value` without its leading zeros: it failed |
| C1, a carriage return | C1: “Every other character belongs to a field” | `cron::tests::a_carriage_return_is_part_of_a_field` (`"0 3 * * *\r"` is `Entry` with `"*\r"`; `"0\r3 * * *"` has 4 fields; also U+000B, U+000C, U+3000) | A carriage return separates fields: it failed |
| F7, round the clock where the offset has seconds | F3 with F2 (the second of the local time is 0) and F7 (“a whole second”, not always a whole minute) | `timetable::tests::round_the_clock_fires_on_the_local_minute_where_the_offset_has_seconds` (`0 * * * *` in `Africa/Monrovia`, 1971: `00:44:30Z`, `01:44:30Z`) | The fire time of a schedule round the clock is cut to a whole minute of UTC: it failed |
| E1, `70-x` | E1, 2.1 before 2.2: the form of the entry is judged first | `cron::tests::the_form_of_an_entry_is_judged_before_its_numbers` (`70-x`, `70-`, `70/2`, `70-80/x` and others are `Entry`; `70,x` is `OutOfRange`, the first entry decides) | The range of the first number is judged before the form of the rest: it failed |
| C5, a step equal to the distance | C5: “at least 1 and at most b − a” | `cron::tests::a_step_equal_to_the_distance_names_both_ends` (`0-10/10` is 0 and 10; `0-10/11` is refused) | A step equal to the distance is refused: it failed |

### Unit tests

63 unit tests in the crate (40 on main: one replaced, 23 added). The five cases of kind U:

| Case | Test |
| --- | --- |
| 196 | `validate::tests::a_schedule_built_by_hand_is_judged_without_a_panic`, in place of `a_schedule_gives_no_fault_yet` |
| 197 | `validate::tests::a_list_that_is_too_long_is_reported_when_the_commands_are_full` |
| 198 | `cron::tests::the_cron_library_takes_the_canonical_form_of_every_accepted_text` (the 29 texts of section 6.1) |
| 199 | `zone::tests::without_a_database_only_utc_is_known` |
| 200 | `timetable::tests::the_fire_times_are_those_of_the_walk_over_every_minute`. Its matcher of a named local time is written from the five sets and the day rule C8, without the cron library |

Others: the place of the two faults among those of 101, the bounds of the texts of the errors, `Timetable::end()` against `jiff`, the search backwards at the moment of a change, every search at the edges of the range in ten zones, `Timetable::of`, `NoDate`, the canonical text.

No unit case can run on one system only. A test that needs a zone fails with a text that names `tzdata` when the zone is missing.

### The backlog of 101

- Finding 1: the unit test of case 197, above. The merged code gives the 101 entries of the review; no code changed for it.
- Finding 2: the crate text links ``[`validate()`]``; `cargo doc -p pero-workflow --no-deps --document-private-items` with `RUSTDOCFLAGS=-D warnings` is clean (see “Runs”).
- Findings 3 and 4 were closed by the designer. Nothing under `tasks/101-workflow-validate/` was touched in this step.

### The lock file and the size

- `Cargo.lock`, changed once by the first build after the manifest and built with `--locked` since: two new packages, `croner` 5.1.2 (its entry names `chrono`, `jiff` and `serde`) and `chrono` 0.4.46 (its entry names `num-traits`), and the two lines `croner` and `jiff` in the entry of `pero-workflow`. 22 lines added, none removed, no other package entered or changed.
- `chrono` is not built: `cargo tree -i chrono` and `cargo tree --workspace -i chrono` print “nothing to print”. `cargo tree -p pero-workflow --depth 1` names `croner`, `jiff`, `pero-contracts`, `serde-saphyr` and `thiserror`.
- The features: `croner` with `std` and `jiff`; `jiff` with `std` and `tzdb-zoneinfo` (and `alloc` through them). No bundled database (`tzdb-bundle-*`) and no `tzdb-concatenated` is on (`cargo tree -p pero-workflow -e features`).
- The release binary `target/release/pero` (macOS, arm64, `cargo build --workspace --locked --release`): 5,801,056 bytes on the task branch before the change, 5,802,192 after: +1,136 bytes. The designer's +97 KB does not show yet, because the binary of today reaches `pero-workflow` only through `parse`: nothing in it calls `validate`, `check_bytes` or a timetable, so the linker drops `croner` and the new code. It will show when the first caller is linked (220 or 210).

### Runs

Machine: macOS on arm64, the pinned toolchain, the zone database of the system. Everything ran with `--locked --offline` after the one change of the lock file; nothing wanted the network. Output is under `target/dev1-102/`.

| Run | Result |
| --- | --- |
| `cargo test -p pero-workflow` | 63 passed, 0 failed |
| `cargo test -p pero-acceptance --test workflow_cron`, the first run against the product | 195 passed, 0 failed, at the first run; no frozen test contradicts the specification |
| The built `workflow_cron` binary under `perl -e 'alarm shift; exec @ARGV' 300`, five times | 195 passed each time, 0.05 to 0.09 s |
| The same with `TZ=Pacific/Apia`, with `TZ=America/New_York`, and with `--test-threads=1` | 195 passed each |
| `--test workflow_parse`, `--test workflow_validate`, `--test api_stub`, `--test skeleton` | 196, 161, 59 and 43 passed |
| The eight seeded faults, one at a time, the unit test binary under an alarm of 300 s | Each made its unit test fail (table above); no run hit its limit; the file was restored each time |
| `scripts/check.sh`, whole | Green, “all checks passed”: 54 test results, 2,460 passed, 0 failed, 0 ignored (main has 2,242; 195 and 23 are new) |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` and `cargo build --workspace --locked --release` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-workflow --no-deps --document-private-items` | exit 0, no warning |
| `git diff --exit-code 6f3bca4465cf2236ed41baabd5a12da15edb6632 HEAD -- tests/acceptance/tests/workflow_cron` | empty |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | the 15 files of `workflow_cron`, all added, nothing else |

Not run:

- Nothing on Linux. The first run against the zone database of Ubuntu is the check of the pull request. The Linux-target lint above compiles the code for Linux and runs nothing.
- `TZDIR` set to an empty folder (case 202) and a machine without a zone database: the integration tester's, and case 199 for `NoDatabase`.

### Left behind

`target/dev1-102/` in the worktree, ignored by git: the output of the builds and runs, `seed.sh` (the script that seeded one fault, ran the unit tests and restored the file with `git checkout --`), and `pero-base`, a copy of the release binary before the change. `cargo clean` in the worktree or the removal of the worktree takes it away. Nothing is in the source tree, in the system temp directory or in a session folder. `pgrep -fl 'workflow_cron|/out/pero_workflow-'` shows no process.

## Development, iteration 2

After code review 1 (`Verdict: changes requested`: one P2, four P3). Only tests changed: no line of product code outside `#[cfg(test)]` is different from 932f681, and nothing under `tests/acceptance/` was touched. The branch was not merged with main.

### The findings

1. **P2, the test for design review finding 8: closed.** New unit test `timetable::tests::a_change_that_is_no_fire_time_bounds_the_search_on_both_sides` in `crates/pero-workflow/src/timetable.rs`. The expected values were derived from F1, F3 and the changes that section 6.4 of the specification states, not taken from the review:
   - `0 * * * *` in `Australia/Lord_Howe` at the change of `2024-10-05T15:30:00.000Z` (local 02:00 becomes 02:30; offset 10:30 before, 11:00 after). The moment of the change shows 02:30 and is no fire time. For the change itself, 999 ms after it, 15:45 and 15:59:59.999: `last_at_or_before` is `14:30Z` (local 01:00), `next_after` is `16:00Z` (local 03:00), `last_interval` is 13:30 to 14:30. From the old stretch (14:30, 15:00, 15:29:59.999): `next_after` is `16:00Z` and not `15:30Z`, which only the old offset would call 02:00.
   - `30 * 4 11 *` in `America/Sao_Paulo` at the change of `2018-11-04T03:00:00.000Z` (local midnight becomes 01:00, the review's second case, here run): `last_at_or_before` of the change is `2017-11-05T01:30:00.000Z` (23:30 of 4 November 2017, in summer time) and not `02:30Z`, when the clock showed 23:30 of the 3rd; `next_after` is `03:30Z`.

   The review's own example (1985) agrees with the same reasoning; the test uses 2024 and 2018 because the specification prints those changes.

   **The mirror case in `next_after`.** `following(t)` leaving out a change at t itself is what the search forwards needs, so the same slip cannot be made there; the faults of that class are the comparison of the candidate with the end of the stretch and the restart at the change. Both were seeded (B and C below) and both were already caught before this iteration, by case 200 and by the older test; the new test adds the assertions for a change that is no fire time from the old stretch and catches B as well.
2. **P3, the order of E1 for the second number: closed.** Three assertions in `cron::tests::the_form_of_an_entry_is_judged_before_its_numbers` (`cron.rs`): `* * 5-0 * *`, `* * * 12-0 *` and `* * 31-00/2 * *` are `OutOfRange` with the second number as written, not `Backwards`.
3. **P3, the unit test without the text about `tzdata`: closed.** `validate::tests::the_example_with_its_schedule_has_no_fault` (`validate.rs`) now looks up `Europe/Warsaw` first and fails with the text of the other unit tests when the zone is missing. Run with `TZDIR` set, for the test process only, to a folder that holds only `Europe/Kyiv`: it fails with `the time zone "Europe/Warsaw" is not in the time zone database of the system: the tests need the IANA time zone database of the system, 2022b or newer (the package tzdata on Linux)`.
4. **P3, that only the exact text `UTC` skips the lookup: left open, on purpose.** On a machine with a database `Zone::named("utc")` gives the same value whether it is looked up or not, so a test can see the difference only on a machine without a database, by changing `TZDIR` of the process (which the rules forbid, and which would not help on a Mac or on Ubuntu, where the library falls back to `/usr/share/zoneinfo`), or through a private function in product code that takes the database and holds the comparison, as the review proposes. That function is a change of product code made for a test, which this iteration was told not to make. It is a three-line refactoring without a change of behaviour if the reviewer wants it; the committed comparison is `name == "UTC"` (`zone.rs`), right by reading.
5. **P3, the size: nothing changed**, as instructed; it is recorded for the person by the main session.

### Seeded faults

Each by hand, one at a time, the unit test binary under an alarm of 300 s, the file restored with `git checkout --` afterwards. No run hit its limit.

| Fault | Tests that failed |
| --- | --- |
| A: `let probe = from;` in `last_by_elapsed_time` (the fault of finding 1) | `a_change_that_is_no_fire_time_bounds_the_search_on_both_sides` (only this one; before this iteration none) |
| B: `candidate > end` in place of `candidate >= end` in `next_by_elapsed_time` | the new test and case 200 (`the_fire_times_are_those_of_the_walk_over_every_minute`) |
| C: the restart at the change with `inclusive` false | `the_search_backwards_at_the_moment_of_a_change_is_in_the_new_stretch` and case 200 |
| D: `candidate <= start` in place of `candidate < start` in `last_by_elapsed_time` | the same two |
| E: `Backwards` judged before the range of the second number (finding 2) | `the_form_of_an_entry_is_judged_before_its_numbers` |

### Runs

Output under `target/dev2-102/`; everything with `--locked --offline`.

| Run | Result |
| --- | --- |
| `cargo test -p pero-workflow` | 64 passed, 0 failed (63 before: one test added, two extended) |
| `cargo test -p pero-acceptance --test workflow_cron` | 195 passed |
| `cargo test -p pero-acceptance --test workflow_validate` | 161 passed |
| `scripts/check.sh`, whole | green, “all checks passed”: 2,461 passed, 0 failed, 0 ignored |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` | exit 0 |
| The freeze diff against 6f3bca4 for `tests/acceptance/tests/workflow_cron` | empty |

Not run: nothing on Linux; the release build and the size were not repeated, because no product code changed.

### Left behind

`target/dev2-102/`, ignored by git: the outputs, `seed.sh`, and `tzdir-one/Europe/Kyiv`, one copied zone file for the run of finding 3. `pgrep -fl 'workflow_cron|/out/pero_workflow-'` shows no process.

## Publish

Attempt 1. No product code and no test changed.

- `git merge origin/main` (main at c9908ff, which added 112 in `pero-state` and 133 in `pero-config`): clean, merge commit 04bbe12.
- `scripts/check.sh` on the merge commit: green, “all checks passed”: 2,602 passed, 0 failed, 0 ignored, in 59 test results; `workflow_cron` 195 passed. That is main’s 2,383 plus the 195 of `workflow_cron` plus 24 unit tests. Two lines say “did not run”, both from `pero-config` on macOS, where the file system refuses a name that is not UTF-8 (case 26 of `config_sources`, part a, and one unit test of the scan); neither belongs to this task.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0.
- Freeze: the diff against 6f3bca4 for `tests/acceptance/tests/workflow_cron` is empty; against main the branch adds exactly the 15 files under `tests/acceptance/tests/workflow_cron/` and changes nothing else under `tests/acceptance/`.
- Against main, `Cargo.lock` gains the packages `croner` and `chrono` and the two dependency lines of `pero-workflow` (22 lines), `crates/pero-workflow/Cargo.toml` gains `croner` and `jiff`, and the root `Cargo.toml` is unchanged.

Not run before the push: anything on Linux, Ubuntu’s zone database and `timezone: localtime` there included.

Left behind: `target/publish-102/`, ignored by git, with the outputs of this step.
