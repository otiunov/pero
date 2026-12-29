Verdict: approved

# Integration tests 1 of 102-workflow-cron

Tested: the local branch `task/102-workflow-cron` at e3411b0. The tree was clean and the committed tree was run. The branch holds main 9e0a27d. Main is now c9908ff, and the publish step makes that merge. Machine: macOS on arm64, rustc 1.101.0 (the pinned toolchain), the system's time zone database 2026f. Every test binary and the probe ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, and every `cargo` command under `timeout`. No run hit its limit. All output is under `target/it1-102/`.

Nothing failed. No test failed, no test was flaky, no failure comes from merged code, and the probe found no contradiction of section 5 of the specification. There are no P0, P1 or P2 findings, and this step adds no P3. The section "For the person" lists what follows from the statements but would surprise a reader.

## Runs

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh`, whole | 0 | “all checks passed”, 57 result lines, 2,461 passed, 0 failed, 0 ignored; 43.6 s wall |
| 2 | `cargo test --locked -p pero-acceptance --test workflow_cron` | 0 | 195 passed, 0 failed |
| 2a | The built binary `target/debug/build/pero-acceptance/0abb4fa53ff8d18c/out/workflow_cron-0abb4fa53ff8d18c`, six times, under an alarm of 300 s | 0 each | 195 passed each time; 0.04 to 0.05 s by the harness, 0.06 to 0.08 s wall |
| 2b | The same binary with `TZ=Pacific/Apia`, `TZ=America/New_York` and `TZ=UTC` set for the process | 0 each | 195 passed each; 0.04 s by the harness, 0.06 to 0.07 s wall |
| 2c | The same binary with `--test-threads=1` | 0 | 195 passed, 0.15 s |
| 2d | The same binary with `TZDIR` set to an empty folder (`target/it1-102/empty`) | 0 | 195 passed |
| 2e | `TZ=Pacific/Apia cargo test …`, `TZ=America/New_York cargo test …`, `TZDIR=<empty> cargo test …`, each `--locked -p pero-acceptance --test workflow_cron` | 0 each | 195 passed each |
| 3 | `cargo test --locked -p pero-workflow` | 0 | 64 passed (unit), 0 doc-tests |
| 3a | `--test workflow_parse`, `--test workflow_validate`, `--test api_stub`, `--test skeleton` (each `cargo test --locked -p pero-acceptance`) | 0 each | 196, 161, 59 and 43 passed |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 0 | no warning |
| 4a | `cargo build --workspace --locked` and `cargo build --workspace --locked --release` | 0, 0 | built |
| 4b | `cargo tree -i chrono` and `cargo tree --workspace -i chrono` | 0, 0 | both print only `warning: nothing to print.` |
| 4c | `cargo tree -p pero-workflow --depth 1` | 0 | `croner v5.1.2`, `jiff v1.1.1`, `pero-contracts`, `serde-saphyr v3.2.0`, `thiserror v2.0.24` |
| 4d | `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-workflow --no-deps --document-private-items` | 0 | no warning |
| 5 | The probe, `target/it1-102/probe/`: debug build for the files, the API and the walks, release build for the costs | 0 each | below |
| 5a | A daemon of the built binary under an alarm of 12 s, with `pero run` against it (`target/it1-102/d/try.sh`) | below | below |
| 6 | `git diff --exit-code 6f3bca4465cf2236ed41baabd5a12da15edb6632 HEAD -- tests/acceptance/tests/workflow_cron` | 0 | empty |
| 6a | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | 0 | 15 lines, all `A`, all under `tests/acceptance/tests/workflow_cron/`: the 15 files that `notes.md` lists. Nothing else |

## The cases of kind C and I

| Case | How it ran | Result |
| --- | --- | --- |
| 201 | Runs 2b and 2e: `TZ=Pacific/Apia` and `TZ=America/New_York`, by `cargo test` and on the built binary, and `TZ=UTC` on the binary | 195 passed each time, as without the variable (G3) |
| 202 | Runs 2d and 2e, with `TZDIR` at `target/it1-102/empty` (case 202 names `target/it-102/empty`; only the folder name differs) | 195 passed: `jiff` falls back to `/usr/share/zoneinfo` (Z6) |
| 203 | Runs 4b and 4c | As expected: the five crates, and nothing to print for `chrono` |
| 204 | `git diff --stat main...HEAD` and `git diff main...HEAD -- Cargo.lock` | 32 files, all allowed by section 11: `Cargo.lock`, the manifest and six source files of `crates/pero-workflow`, the section of 102 in `docs/open-questions.md` (with the two empty lines of section 12), the two documents of 101 with 4 changed lines each, the task folder, and the 15 new test files. `Cargo.lock` adds the packages `chrono` 0.4.46 and `croner` 5.1.2 and the lines `croner` and `jiff` in the entry of `pero-workflow`; nothing else changes |
| 205 | Run 4d | No warning |
| 206 | `git diff main...HEAD -- tests/acceptance/tests/workflow_validate` | Empty (0 lines) |
| 214 (I) | Run 1, plus runs 3 and 3a on their own | Green: `workflow_validate` 161, `workflow_parse` 196 and `skeleton` 43 pass unchanged, and `crates/pero` builds unchanged |

## The probe

A scratch cargo project under `target/it1-102/probe/` with an empty `[workspace]` table and its own target folder. It depends by path on `pero-workflow`, `pero-api` and `pero-contracts`, uses a copy of the workspace lock file, and was built offline. It uses only public interfaces. It also uses `jiff` 1.1.1, but only to sort fire times into local days and to list the moments at which a zone's offset changes, never to compute an expected fire time. It is not committed. Every moment given to Pero is a literal or derived from one. `std::time::Instant` measures only the costs.

### Workflow files: `check_bytes` against `parse` plus `validate`

54 files (`target/it1-102/probe-files-api.txt`). For each file that reads, `check_bytes` gave the same findings as the faults of `validate`, in the same order: layer `file`, no step for a schedule fault, the message equal to the `Display` text. Its `result` matched too (`Ok` of the same workflow, or `Invalid` of the same list), and the hash was that of the bytes. For each file that does not read, `check_bytes` gave the one finding of `parse`. There were 0 mismatches.

- **The example of the concept.** As written, it does not read: first `line 1, column 1: the field format is missing`, then, with `format: 1` added, `line 11, column 3: the field catchup belongs to catch-up, which this version of Pero does not have`. That is the reader of 100, and DOC-1 of section 6.6 is the block without catch-up for this reason. With only the fields of the first version (four steps, `concurrency`, `defaults` with `retries`, the hooks, `notify` with `failed` and `recovered`, and the `schedule` block `0 3 * * *` / `Europe/Warsaw` / `enabled: true`), it has no fault. `Timetable::of` takes `Europe/Warsaw` whatever the default zone (also `Mars/Olympus` and the empty text), and `next_after(2024-03-30T12:00:00.000Z)` is `2024-03-31T01:00:00.000Z`, 03:00 just after the gap (WAW-1).
- **Good expressions** (`0 3 * * *`, `*/15 * * * *`, `0 9-17 * * 1-5`, a tab, blanks at both ends, `0 0 29 2 *`, `0 0 1 * 1`, `0 0-23 * * *`, a folded block text `>-`) have no fault.
- **Every kind of `CronError` that a text can reach**: `FieldCount` (`0 3 * *`, `@daily`, six fields, the empty text), `Entry` (`MON`), `OutOfRange` (`7` for the day of week, `60`), `Backwards` (`30-10`), `Step` (`*/0`, `*/60`) and `NoDate` (`0 0 30 2 *`, `0 0 31 4,6,9,11 *`). Each gives one fault, `schedule.cron is not valid: ` followed by the text of M1, and `Timetable::of` gives the same error as `ScheduleError::Cron` for every default zone. `Unsupported` cannot be reached from a text (C11).
- **Zones.** These are accepted: `Europe/Warsaw`, `UTC`, `utc`, `europe/WARSAW` (the name becomes `Europe/Warsaw`), `Etc/UTC`, and old names and links that the macOS folder holds (`Europe/Kiev`, `US/Eastern`, `EST5EDT`, `Etc/GMT-2`, `GMT`; Z9). These are refused with `Unknown` and one fault each: `Mars/Olympus`, blanks before or after a name, `+02:00`, `UTC+2`, `Z`, the empty text, `posix/…`, `right/…`, `../zoneinfo/Europe/Warsaw` and `localtime`. macOS has no file `localtime` in its zone folder; A8 is about Debian and Ubuntu and could not be tried here.
- **`enabled: false`** with a broken expression and an unknown zone gives both faults (V6). With a sound expression and no zone it gives none.
- **No `timezone`.** Layer 1 looks nothing up and reports nothing (V3), whatever the zone of the space is. Only `Timetable::of` meets the default: with `UTC` or `Europe/Kyiv` it is `Ok` in that zone, and with `Mars/Olympus` or the empty text it is `ScheduleError::Zone(Unknown)`. So 210 must pass `UTC` itself when a space sets no zone, as the concept says ("If it is not set, UTC applies"). `Timetable::of` does not do that, and section 1.1 gives that job to 210.
- **Both faults together, with faults of 101**, in the order of V4. The file `MULTI` gave: `vars names the variable A more than once`, `the parameter p has the type choice and no choices`, the cron fault (`"0 3 * * 7"`), the zone fault (`"Europe/Warsaw "` with a trailing blank), `defaults.timeout is 0s, …`, `the step id a is used by 2 steps, …`, `a: needs names b, …`, `c: needs names the step itself`. `ORDER-S` gave exactly the six faults of section 6.6. A file that has `schedule` and `vars` below `steps` gives the same order (vars, cron, zone, then the step): the order follows 101, O1, not the order of the file. A YAML number as `cron` and as `timezone` gives the texts `5` and `7` and both faults (DOC-10). Without `cron`, or with `catchup`, the file does not read (the reader of 100, section 6.6).

### Today's API surface

- **The stub engine of 154** (`pero_api::stub::Stub`, called through `pero_api::server::Commands` as its own unit tests call it). It seeds a workflow with `cron: "0 0 30 2 *"` and `timezone: Mars/Olympus`. `Stub::new` is `Ok`, because the seed reads its files with `parse` only, and it is `Ok` for the space zone `Mars/Olympus` too. `workflow_list` and `workflow_show` answer 200 with the schedule and `"active": true`. `workflow_pause` and `workflow_resume` work on it. `workflow_check`, `workflow_apply` and `run_start` answer 503 `the stub engine does not serve the command …`. `daemon_status` shows the space zone as given, `Mars/Olympus` included. Layer 1 of this task is not reached through the stub, as section 10 (note for 156) expects.
- **The binary** (`pero daemon` of the skeleton, under an alarm of 12 s, with the test clock file, in `target/it1-102/d/`). It serves only `run_start` and the schema. `pero run team bad` (the faulty schedule) and `pero run team good` (`0 3 * * *` in `Europe/Warsaw`) both exit 1 with `pero: the skeleton cannot run the workflow …: it runs one step with id, run and timeout, and nothing else`. `pero run team nosuch` exits 1 with `the workflow nosuch has no accepted version in the space team`. The binary refuses every workflow that has a `schedule`, sound or not, and nothing in it calls `validate`, `check_bytes` or a timetable. The daemon ended at its alarm (exit 142) and started no step.

So no path of today's API reaches the two new faults. They reach the user once 156 serves `workflow_check`, or when 220 to 222 and 210 come.

### A scheduler's use of the timetable: walks

29 walks (`target/it1-102/probe-walks-debug.txt`), in the debug build, with the debug assertions of the dependencies on. Each starts at S and calls `next_after` from each result until the result passes the end of the window. For every fire time f, with p the fire time before it and pp the one before that, it checks:

- the result is later than the argument (strictly increasing) and has no milliseconds;
- `last_at_or_before(f)` and `last_at_or_before(f + 999 ms)` are f, and `last_at_or_before(f − 1 ms)` is p;
- `next_after(f − 1 ms)` is f;
- `last_interval(f)`, `last_interval(f + 1 ms)` and `last_interval(f + 1 s)` are p to f;
- at the moment halfway between p and f: `last_at_or_before` is p, `next_after` is f, and `last_interval` is pp to p.

At every change of offset c inside the window, at c − 1 s, c − 1 ms, c, c + 1 ms, c + 999 ms and c + 1 s, the three functions also had to agree with the list from the walk. In total that is about 7.8 million comparisons over 706,073 fire times. **Violations: 0 in every walk.** None of the one-year walks ended with `None`. The three walks that run to `Timestamp::MAX` end with `None` exactly after the last fire time of the range (W25 to W27).

| Walk | Schedule, zone, span | Fire times | Per full local day (a person expects) | On the change days |
| --- | --- | --- | --- | --- |
| W1 | `0 * * * *`, Europe/Kyiv, 2024 | 8,832 | 24 on 365 days (24) | 2024-03-31: 23, 2024-10-27: 25 |
| W2 | `0 * * * *`, America/New_York, 2024 | 8,832 | 24 on 365 days (24) | 03-10: 23, 11-03: 25 |
| W3 | `*/15 * * * *`, America/New_York, 2024 | 35,328 | 96 (96) | 92 and 100 |
| W4 | `30 2 * * *`, Europe/Warsaw, 2024: gap and overlap | 368 | 1 on all 367 days (1) | 03-31: 1, at 03:00 local; 10-27: 1, at the first 02:30. Intervals 23 h 30 min ×2, 24 h ×364, 25 h ×1 |
| W5 | `30 1 * * *`, America/New_York, 2024: overlap | 368 | 1 on all 367 days (1) | 1 and 1, the first 01:30; intervals 23 h, 24 h, 25 h |
| W6 | `0 3 * * *`, Europe/Warsaw, 2024 (the concept) | 368 | 1 (1) | 1 and 1; intervals 23 h ×1, 24 h ×365, 25 h ×1 |
| W7 | `0 3 * * *`, Europe/Kyiv, 2024: 03:00 in the gap | 368 | 1 (1) | 03-31: 1, at 04:00 local; 10-27: 1, the first 03:00 |
| W8 | `30 1 * * 0`, Europe/London, 2024: weekly, gap and overlap | 53 | 1 every Sunday | 03-31: at 02:00 local; 10-27: the first 01:30; intervals 167 h 30 min ×2, 168 h ×49, 169 h ×1 |
| W9 | `0 3 31 * *`, Europe/Kyiv, 2023-06 to 2025-06: monthly on the 31st | 14 | the months with a 31st | 2024-03-31: at 04:00 local |
| W10 | `0 0 29 2 *`, Europe/Kyiv, 2019 to 2033 | 4 | 2020, 2024, 2028, 2032, each 29 February | none (no change in February) |
| W11 | `0 0 29 2 *`, UTC, 2095 to 2109 | 3 | 2096, 2104, 2108; 70,104 h across 2100 | none |
| W12 | `0 * * * *`, Australia/Lord_Howe, 2024: half-hour change | 8,831 | 24 on 366 days | 2024-04-07: 24, 2024-10-06: 23; intervals of 90 minutes ×2 |
| W13 | `*/30 * * * *`, Australia/Lord_Howe, 2024 | 17,664 | 48 | 49 and 47 |
| W14 | `30 * * * *`, Australia/Lord_Howe, 2024 | 8,833 | 24 | 25 and 24; intervals of 30 minutes ×2 |
| W15 | `*/15 * * * *`, Australia/Lord_Howe, 2024 | 35,328 | 96 | 98 and 94 |
| W16 | `0 12 * * *`, Pacific/Apia, 2011-06 to 2012-06 | 367 | 1 on 364 days (1) | 2011-12-30 does not exist (0); 2011-12-31: 2 (00:00 and 12:00), intervals of 12 h ×2 |
| W17 | `0 * * * *`, Pacific/Apia, same span | 8,784 | 24 | 2011-09-24: 23, 2011-12-31: 24, 2012-04-01: 25; every interval 1 h |
| W18 | `0 0 * * *`, America/Sao_Paulo, 2018-07 to 2019-07: midnight in the gap | 365 | 1 on all 364 days (1) | 2018-11-04: at 01:00 local; 2019-02-16: 1 |
| W19 | `0 */2 * * *`, America/New_York, 2024 | 4,416 | 12 on all 367 days (12) | 12 and 12; intervals 1 h ×1, 3 h ×1 |
| W20 | `* 1 * * *`, America/New_York, 2024 | 22,080 | 60 on all 367 days (60) | 60 and 60, all in the first pass |
| W21 | `0 0-22 * * *`, Europe/Kyiv, 2024 | 8,463 | 23 on 366 days (23) | **2024-03-31: 22**, 2024-10-27: 23 |
| W22 | `0 * * * *`, Africa/Monrovia, 1971-06 to 1972-06 | 8,784 | 24 | 1972-01-07: 23; one interval of 1 h 15 min 30 s |
| W23 | `0 3 * * *`, Africa/Monrovia, same span | 366 | 1 on all 366 days | 1; one interval of 23 h 15 min 30 s |
| W24 | `* * * * *`, Europe/Kyiv, 2024 | 527,040 | 1,440 (1,440) | 1,380 and 1,500 |
| W25 | `0 0 1 1 *`, UTC, 3990 to `Timestamp::MAX` | 10 | | the last is `4000-01-01T00:00:00.000Z` = `Timetable::end()`, then `None` |
| W26 | `0 3 * * *`, UTC, 3999-12-20 to `Timestamp::MAX` | 12 | | the last is `3999-12-31T03:00:00.000Z`, then `None` (END-2) |
| W27 | `* * * * *`, Europe/Kyiv, 3999-12-31T21:00Z to `Timestamp::MAX` | 180 | | the last is `4000-01-01T00:00:00.000Z`, then `None` |
| W28 | `0 2 * * *`, Asia/Kolkata, from `1970-01-01T00:00:00.000Z` | 9 | 1 | `last_at_or_before(S)` is `None`; the first is `1970-01-01T20:30:00.000Z` (PT65, PT66) |
| W29 | `30 23 30 3 *`, America/Nuuk, 2023 to 2025 | 3 | | 2024: `2024-03-31T01:00:00.000Z`, 00:00 local of the 31st |

Every count matches F3 to F6 and F10. Two of them differ from what a person writing the schedule would count, W16 and W21; both are explained in the next section.

## For the person

These follow from the statements of section 5 and contradict none. A reader of the schedule would probably not expect them.

1. **`0 0-22 * * *` in `Europe/Kyiv` runs 22 times on 31 March 2024, not 23** (W21). 03:00 does not exist that day. Its run fires at the first moment after the gap, which is 04:00 local (`2024-03-31T01:00:00.000Z`). That moment is also the moment of 04:00, and a moment fires only once (F4, F5, F6). So a schedule of times of day that names two hours next to each other loses one run on the day the clock skips the earlier hour. A schedule that names all 24 hours (`0 * * * *`) loses it too, by F3, and the person expects that. `0 */2 * * *` in New York keeps its 12, because 02:00 moves to 03:00, which is not named (W19).
2. **The missing day of `Pacific/Apia`** (W16, D10, A6). `0 12 * * *` has no run dated 30 December 2011. That run fires at 00:00 local of the 31st, so the 31st has two runs, 12 hours apart, and the intervals are 12 h, 12 h. `30 23 30 3 *` in `America/Nuuk` behaves the same way in 2024: the run of 30 March fires at 00:00 of 31 March (W29). A task that reads the date of its run from the local clock sees the 31st twice.
3. **Hourly schedules in `Australia/Lord_Howe`** (W12, W14, F3). The clock there changes by 30 minutes. `0 * * * *` has two intervals of 90 minutes a year and runs 23 times on the short day (23.5 hours) and 24 on the long one (24.5 hours). `30 * * * *` runs 24 and 25 times, with two intervals of 30 minutes. LHI-3 to LHI-6 print exactly this.
4. **Old names and links are accepted as zones on macOS** (Z9, A7): `Etc/GMT-2`, `EST5EDT`, `US/Eastern`, `GMT`, `Europe/Kiev`. `Etc/GMT-2` is two hours *ahead* of UTC, because POSIX reverses the sign. A person who means UTC−2 and writes it gets the wrong zone without a fault.
5. **Today a schedule that cannot run looks active in the stub engine.** The seed of the stub (154) reads with `parse` only. A workflow with `0 0 30 2 *` in `Mars/Olympus` is shown with `"active": true`, and the space zone `Mars/Olympus` is shown as it was given. This is no code of 102 and nothing a user meets yet. It is a note for 156 (which serves `workflow_check`) and for 210/131 (which decide what an unknown zone does to a schedule; R2).

## Costs (reported, not asserted)

Release build of the probe, two runs (`target/it1-102/probe-cost-1.txt`, `-2.txt`). The two runs agree within a few per cent; where they differ, both numbers are given.

| What | Time |
| --- | --- |
| `Timetable::of`, the first lookup of `Europe/Warsaw` in the process | 1.0 to 1.2 ms |
| `Timetable::of`, the zone already looked up / no zone written (default `UTC`) | 0.75 µs / 0.76 µs |
| `CronExpr::parse("0 3 * * *")` | 0.58 µs |
| `next_after`, `0 3 * * *` in `Europe/Warsaw`, moments over 2024 | 0.12 µs |
| `last_at_or_before`, same / `last_interval`, same | 0.36 µs / 0.76 µs |
| `next_after` and `last_at_or_before`, `*/15 * * * *` in `America/New_York` | 0.10 µs and 0.11 µs |
| `next_after(2096-03-01)`, `0 0 29 2 *` in UTC (eight years) | 11 µs |
| `next_after(2096-03-01)` and `last_at_or_before(2103-12-31)`, `* * 29 2 *` in `Europe/Kyiv` | 105 µs and 60 µs |
| `next_after` at the start of a second pass, `* 1 * * *` in New York / `last_at_or_before` in it | 5.1 µs / 0.30 µs |
| A year of `* * * * *` by `next_after`, in UTC, `Europe/Kyiv`, `Australia/Lord_Howe` | 527,040 fire times in 50, 54 and 55 ms (0.10 µs each) |
| `validate`, 100 steps in a chain, a schedule in `Europe/Warsaw` / the same without `timezone` | 14.5 µs / 14.3 µs |
| `check_bytes` of the same file (reading the YAML included) | 430 µs |

Memory. `size_of::<Timetable>()` is 440 bytes, `Zone` 32 and `CronExpr` 408. The resident memory (`ps -o rss`) of the probe was 1,984 KB at start and about 4.8 MB after the timings above. That level was not traced: it includes 500 readings of the 100-step file by `check_bytes`, and five zones were looked up by then. From that level:

- 50 more zones looked up: +80 to +96 KB;
- 100 timetables in 100 other zones: +400 to +416 KB;
- calling `next_after` and `last_interval` on each of the 100: +0 KB;
- all 418 zones of `zone.tab`: about +1.5 MB more (6.4 MB in total).

So 100 workflows in 100 different zones keep about 0.5 MB of zone data and timetables, under 2 % of the 30 MB budget. The first lookup of each zone costs about 1 ms (later ones 0.03 to 0.1 ms), so a daemon pays a few milliseconds at start for 100 zones. That counts against the start budget of one second.

## Flaky

None. All six plain runs of the binary, the three `TZ` runs, the one-thread run and the `TZDIR` runs gave 195 passed.

## Failure in merged code

None.

## What did not run

- **Linux and the zone database of Ubuntu.** Nothing ran on Linux. The Linux lint compiles for Linux and runs nothing. The first run there is the check of the pull request. A missing zone there fails with a text that names the zone and `tzdata`. A8 (`localtime`, which is in the folder on Debian and Ubuntu) could not be tried on macOS, which has no such file.
- **A machine without a time zone database.** `NoDatabase` from a real lookup is unit case 199. On this Mac `jiff` always falls back to `/usr/share/zoneinfo`, also with `TZDIR` set to an empty folder.
- **The merge with main c9908ff.** The publish step makes it. Code review 2 reports that a trial merge has no conflict, and main changed no file of `crates/pero-workflow/`, no manifest and not `Cargo.lock`.

## Left under `target/`

`target/it1-102/` in the worktree, ignored by git, about 670 MB. Most of it is the two build folders of the probe under `probe/target/`. It holds:

- the logs of every run (`*.log`), the outputs of the probe (`probe-*.txt`) and the empty folder `empty/`;
- the probe itself (`probe/Cargo.toml`, `probe/Cargo.lock`, `probe/src/main.rs`, `probe/target/`);
- the daemon trial `d/`: `try.sh`, `try.log`, the clock file, two workflow files under `spaces/team/pero/`, the empty `apps/` and `data/`, the outputs, and the socket file `d/s.sock`, which the daemon left behind when its alarm ended it.

Nothing was deleted and nothing was written to the source tree, the system temp directory or a session folder. `cargo clean` or the removal of the worktree takes all of it, the socket file included. The runs also rebuilt `target/debug`, `target/release`, `target/x86_64-unknown-linux-gnu` and `target/doc`.

No process is left: `pgrep -fl 'workflow_cron|/out/pero_workflow-|it1-102'` found nothing (exit 1).
