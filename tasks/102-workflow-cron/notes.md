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
