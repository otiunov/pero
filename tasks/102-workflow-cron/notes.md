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
