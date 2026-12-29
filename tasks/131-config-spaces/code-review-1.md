Verdict: approved

# 131-config-spaces: code review 1

Reviewed at d94361f: the local diff `git diff origin/main...HEAD`, with main at 657cad7. The product code is the one commit d94361f: `crates/pero-config/` and one line of `Cargo.lock`. Read against `spec.md` (section 6 decides), `test-cases.md`, `design-review-1.md`, the notes of the acceptance test author and of the developer, `tasks/130-config-main/spec.md` for the rules that 131 reuses, the sections “Layout on disk and configuration”, “Spaces and sources”, “Space inheritance”, “Parameters, context and variables”, “How the daemon learns about changes”, “Notifications”, “Time zones” and “Resources and concurrency” of `docs/concept.md`, and `CLAUDE.md` of this worktree.

Open: 0 P0, 0 P1, 0 P2, 6 P3.

The code does what the specification says, statement by statement. `scripts/check.sh` is green, the frozen acceptance tests are unchanged and all 72 pass, the 62 frozen tests of 130 pass, and no rule of `CLAUDE.md` is broken. No input that I could build made the load panic, wait or read beyond its bounds. The six findings are minor and go to the backlog: five are gaps in the tests that the mutants found, and one is the wording of a message of the TOML reader. None of them is a fault of the code as it is.

## Findings

### 1. P3: no test checks that `notify.recovered` of a parent is not inherited

- **Where:** `crates/pero-config/src/spaces.rs:697` to `spaces.rs:700` (the code, which is right); the frozen case 67 at `tests/acceptance/tests/config_spaces/values.rs:244`; the unit test at `spaces.rs:832`.
- **Reference:** Q10 (“`notify_recovered()` likewise. The parent is not looked at”); test case 67.
- **What is wrong:** a `Space` whose `notify_recovered()` falls back to the commands of its parent before those of the main file passes all 103 tests (mutant S58b), while the same fault for `failed` fails case 67 (mutant S58). The parent of case 67 names `notify.failed` only. A unit test in which the parent names both events closes the gap; the parent of case 67 is for the next specification review.

### 2. P3: no test checks that a space file with a refused name is not opened

- **Where:** `crates/pero-config/src/spaces.rs:67` and `spaces.rs:68` (the name is checked before the read, as it must be); the frozen case 29 at `tests/acceptance/tests/config_spaces/files_folder.rs:140`; the unit test at `spaces.rs:790`.
- **Reference:** S4 (“Neither file is opened”); Z1, step 3 (“its name (S4), reading it and its TOML (S5, S6)”).
- **What is wrong:** with the two lines swapped, so that `Prod.toml` and `system.toml` are asked about, opened and read before their names are looked at, every test passes (mutant S14). The files of case 29 are readable files with an unknown key, which shows that such a file is not read as TOML, not that it is left closed. A unit test with a folder named `Prod.toml` (the swapped order answers `NotAFile`) or with a file of more than 1 MiB closes it without a device.

### 3. P3: three orders of K5 and K6 are not tested

- **Where:** `crates/pero-config/src/tables.rs:194` to `tables.rs:196` (pools), `tables.rs:219` to `tables.rs:227` (`run` before `workdir`), `tables.rs:238` (the secrets); the unit test at `tables.rs:315`; the frozen cases 16 and 41 at `tests/acceptance/tests/config_spaces/main_file.rs:585` and `file_values.rs:230`.
- **Reference:** K5 (“The entries are checked as in K4”: in the byte order of the keys, the key before the value); K6 (“in a command in this order: 1. `run` … 2. `workdir`”; “`secrets` as written”).
- **What is wrong:** four faults pass all tests. The pools are checked in the reverse order of their keys (T11b); the value of a pool is checked before its key (T13); `workdir` is checked before `run` (T17b); the secrets of a command are stored in the reverse order (T22b). For the variables the same two faults fail a test, and for a command the pairs `run` and `timeout`, `workdir` and `timeout`, `timeout` and `secrets` are covered by case 41. The secrets of case 16 are `A`, `B`, `A`, which reads the same from both ends. Four more lines in the unit test at `tables.rs:315` and a list such as `A`, `B`, `C` close them.

### 4. P3: the order and one path of `ignored()` are not tested in a way that holds on every volume

- **Where:** `crates/pero-config/src/spaces.rs:104` (the sort) and `spaces.rs:86` (the path of an unreadable entry); the frozen cases 49 and 55 at `tests/acceptance/tests/config_spaces/spaces_root.rs:27` and `spaces_root.rs:171`.
- **Reference:** N6 (“in the byte order of the paths”; “`Config::spaces_root()` without the `/` characters at its end”).
- **What is wrong:**
  - Without the sort every test passes on this machine (mutant S40). `root_entries` keeps the order in which the system lists the folder, and this APFS volume lists the four ignored folders of case 49 in their byte order by itself: `ls -f` gives `prod`, `Docs`, `a.b`, `my team`, `system`. Another set of names is listed out of order here (`Zed`, `zeta`, `Alpha2`, `0`, `a.b`, …). So case 49 guards the sort only where the volume happens to list these four names differently; whether Linux does is not known. A unit test that does not depend on the listing closes it, for example by sorting in a private function that is given the entries in a fixed, unsorted order.
  - An unreadable entry whose path keeps the `/` characters at the end of the spaces root passes all tests (mutant S92). Case 55 has a root with two `/` at its end, a folder with a refused name and two spaces, but no link that leads nowhere.

### 5. P3: the replaced control characters in the messages of `ReservedSpace` and `ReadSpacesRoot` are not tested

- **Where:** `crates/pero-config/src/error.rs:149` to `error.rs:153` and `error.rs:158`; the frozen case 3 at `tests/acceptance/tests/config_spaces/surface.rs:128`.
- **Reference:** Z5 (“The chain of an error that `Spaces::load` returns is one line without a control character”); section 5.4.
- **What is wrong:** each of the two variants passes all tests when it writes its path as it is (mutants E03 and E04); for `ReadSpaceFiles` and `SpaceFileName` the same fault fails case 3 (E01, E02). `ReservedSpace` can hold such a path: with the main file in a folder whose name has a line feed, a tab and U+2028, the code as it is prints one line (probe, below). `ReadSpacesRoot` cannot after a load of 130, because 130 V2 refuses a root with a control character, so for it only an error built by hand differs. This is finding 2 of the code review of 130 again, for two new variants; the unit test at `error.rs:369` can build every variant that writes a path.

### 6. P3: a TOML date in the place of a table gives a message that names a private key of the reader

- **Where:** `crates/pero-config/src/tables.rs:79` to `tables.rs:100` (`TableOnly`), `tables.rs:105`, `tables.rs:108` and `tables.rs:114`.
- **Reference:** K4, K5 and K6 (“a value of the wrong TOML type [is a fault] of 130 F2”); 130 F3 (the message is that of the reader).
- **What is wrong:** the error is the right one, `ConfigError::File` at the place of the value, in the main file and in a space file. Only its text misleads: `vars = 1979-05-27` and `pools = 1979-05-27` give `invalid type: string "$__toml_private_datetime", expected a spanned value`, and `notify = 1979-05-27` gives ``unknown field `$__toml_private_datetime`, expected `failed` or `recovered` ``, which reads as an unknown key where the value has the wrong type. The reader hands a date over as a table with that one key, and the three table types take a table. No statement fixes the text, so this is for the backlog: a visitor that refuses that key by name, or a line in the documentation of the files.

## What was judged

1. **Section 6, statement by statement.** M1 to M7, K1 to K8, S1 to S8, N1 to N6, H1 to H3, Q1 to Q11, X1 to X4 and Z1 to Z6 are implemented as written, and the messages of section 5.4 are those of the specification.
   - **Which spaces exist.** `Spaces::load` (`spaces.rs:56`) reads the space files in the byte order of their names (`spaces.rs:421`), then the folders of the spaces root, and keeps one draft for a name (`spaces.rs:92`); `all()` comes out of a `BTreeMap`, so its order never depends on the listing. `ignored()` holds the four kinds of N3 to N5 and is sorted (`spaces.rs:104`).
   - **The file rules of 130.** A space file goes through `file::read` and `file::parse` of 130, unchanged but for the type that names the keys: the kind is asked once with links followed, only a regular file is opened, at most `MAX_FILE_BYTES + 1` bytes are read, the text is UTF-8, and unknown keys are refused by `deny_unknown_fields` on `SpaceFileSettings`, `FileSettings`, `RawNotify` and `RawCommand`.
   - **The keys.** A space file has the nine keys of section 5.2 and no other; the main file gains `timezone`, `schedules_on`, `vars`, `pools` and `notify`; `SETTINGS` gains the rows `timezone` and `schedules_on` and has 12 rows. The six mutants on the two rows and their variables all fail a test.
   - **The parents.** `own_values` refuses `system` and the own name at the value (`spaces.rs:439`); `check_parents` (`spaces.rs:605`) reports an unknown parent and then a parent with a parent, in the byte order of the names; two spaces that name each other are a case of the second.
   - **What is inherited.** `space` (`spaces.rs:635`) takes the time zone from the own file, then the parent, then the daemon; the variables and the pools from the daemon, then the parent, then the own file, each pool with its owner. The schedule default, the notifications, the apps root, the mode and the folder never look at the parent.
   - **The paths.** X1, then X2 for `folder` and `apps_root`, then X3 for both, with `overlap` of 130 (`spaces.rs:476` to `spaces.rs:501`). Nothing else is compared.
   - **The time zone.** `zone_exists` (`spaces.rs:348`) is the only code of the crate that names `jiff`; it is reached from `Spaces::load` alone (`spaces.rs:57` and `spaces.rs:462`).
2. **What 130 froze.** `Config::load` and `ClientConfig::load` keep their signatures and reach no `jiff` code: they check the text of `timezone` only (K2) and never ask whether the zone exists. The 62 frozen tests of 130 pass. `error.rs` only adds variants and makes `one_line` visible in the crate; `file.rs` adds five keys and makes `parse` generic; `load.rs` adds five fields and six methods; `value.rs` adds `switch`. No access key exists in either file type: `administrators`, `admins`, `access`, `members`, `level`, `secrets` and `secrets_file` are unknown fields in both files, and `PERO_DAEMON_ADMINISTRATORS`, `PERO_DAEMON_ACCESS` and `PERO_DAEMON_ADMINS` name no setting (probe).
3. **Robustness.** The section “Hostile inputs” below. No panic, no wait and no unbounded read on any input. The load opens nothing but regular files that it asked about first, writes nothing, and follows a link only where N3, S2 and S5 say so.
4. **Lightness.** The section “Lightness” below.
5. **The design review.** Finding 1 is closed: every array in the place of `vars`, `pools`, `notify` or a command is `ConfigError::File` at the value, with the reader's “invalid type: sequence”, and so is every other wrong type that I tried (24 texts, each in the main file and in a space file, `target/cr1/probe-arrays.log`). The frozen tests do not cover it; the unit test `tables::tests::an_array_in_the_place_of_a_table_is_refused_by_the_reader` does, and it is the only test that fails when `TableOnly` reads an array (mutant T02). Findings 2 to 9 are as the review saw them, none worse:
   - Finding 2: `prod.TOML` is passed over without a word, and the folder `prod` gives a space of defaults.
   - Finding 3, on this APFS volume, which ignores case: with a space file `prod` and a folder `Prod`, the folder is ignored with `InvalidName` and `folder()` of `prod` is `<root>/prod`, which the volume serves from `Prod`. The code compares texts and never asks the volume.
   - Finding 5: `folder = "<root>"` and a folder inside the folder of another space load without a report.
   - Finding 6: an integer outside the range of the reader is `ConfigError::File` at the value.
   - Finding 7: a NUL in `run` is loaded.
6. **The machine.** Names and paths are compared as texts (`same_components`, `spaces.rs:599`, compares components and follows no link). The crate reads nothing of the process; `jiff` reads the variable `TZDIR` and the zoneinfo folder, which Z6 allows. Zone names are matched by `jiff` without regard to case on every system, not by the volume: `europe/berlin` and `utc` exist, and `timezone()` gives the text as written, as K2 says.
7. **Code rules.** No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` or indexing that can fail outside the tests; the one `unwrap_or_default` (`spaces.rs:357`) is on a slice that ends at a `/`. No `unsafe`, no `cfg(target_os)`, no printing, no reading of the system time by the crate. The errors are `thiserror` enums in the forms of 130, with the failing value in the fields. A value of `vars` appears in `ControlCharacter`, as K4 says; it is no secret and is bounded by the 1 MiB of the file. `ConfigError` has 120 bytes and `ValueError` 64, below the 128 of the linter; a variant with one more text will cross it. The public names are those of sections 5.3 and 5.4 and no more: `Source`, `TableOnly` and `Tables` are visible in the crate only, and every public item has its documentation comment.
8. **Tests.** Case 26 is `spaces::tests::the_folder_of_the_space_files_is_found_from_the_text_of_the_path`; case 73 is `a_name_that_is_not_utf8_is_read_with_the_replacement_character` and `a_folder_with_a_name_that_is_not_utf8_is_ignored_where_it_can_be_created`. The unit tests wait for no time, use no network and work in temporary folders. Cases 74, 75 and 80, of kind R, hold by reading. The mutants are in the section after the checks.

Still open from 130 and not worse: nothing ties a row of `SETTINGS` to the code that reads its variable (finding 5 of the code review of 130). The developer says so in `notes.md`.

## Checks

Run on macOS 27.3.1 with the toolchain 1.101.0, at d94361f with a clean tree. Every test binary was started directly under `perl -e 'alarm shift; exec @ARGV' 300`; none reached the limit, and `pgrep -fl "config_spaces-|config_main-|pero_config-"` showed nothing after each batch. The outputs are `target/cr1/base-*.log`.

| Check | Result |
| --- | --- |
| `cargo test -p pero-config` | 31 passed; the documentation tests: none |
| `cargo test -p pero-acceptance --test config_spaces` | 72 passed |
| `cargo test -p pero-acceptance --test config_main` | 62 passed |
| `cargo test -p pero-acceptance --test skeleton` | 43 passed |
| `scripts/check.sh` | Exit 0, “all checks passed”; 1016 tests passed, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |
| `git diff --exit-code 32140905e0831bb2e209a85885f0457485da693a HEAD -- tests/acceptance/` | Exit 0, empty |
| `git diff --name-only main...HEAD` | Only files that section 9 lists; under `tests/acceptance/` only the 12 new files of `tests/acceptance/tests/config_spaces/` |

The manifest gains the one line `jiff = { workspace = true }`, and `Cargo.lock` the one line `"jiff",`. The features `std` and `tzdb-zoneinfo` come from `[workspace.dependencies]`, so the crate does not rest on the features that another crate turns on.

## Mutants

165 deliberate faults, one at a time, in a copy of the sources in the scratch workspace `target/cr1/ws/`, never in `crates/`: 91 in `spaces.rs`, 35 in `tables.rs`, 18 in `load.rs`, 4 in `value.rs`, 6 in `settings.rs`, 8 in `error.rs` and 3 in `file.rs`. Each ran against the 31 unit tests, the 72 frozen tests of 131 and the 62 of 130. The scratch copy was restored and equals the committed sources.

- **152 fail a test:** 51 fail the unit tests and the acceptance tests, 100 only the acceptance tests, and 1 only the unit tests (T02: an array is read in the place of a table).
- **0 do not compile.**
- **13 pass unnoticed:**

| Mutant | The fault | Statement | Judgement |
| --- | --- | --- | --- |
| S58b | `notify.recovered` is taken from the parent | Q10 | Finding 1 |
| S14 | A space file is read before its name is checked | S4 | Finding 2 |
| T11b | The pools are checked in the reverse order | K5 | Finding 3 |
| T13 | The value of a pool is checked before its key | K5 | Finding 3 |
| T17b | `workdir` is checked before `run` | K6 | Finding 3 |
| T22b | The secrets of a command are stored in the reverse order | K6 | Finding 3 |
| S40 | `ignored()` is not sorted | N6 | Finding 4 |
| S92 | The path of an unreadable entry keeps the `/` at the end of the root | N6 | Finding 4 |
| E03 | `ReservedSpace` writes its path with the control characters | Z5 | Finding 5 |
| E04 | `ReadSpacesRoot` writes its path with the control characters | Z5 | Finding 5 |
| S02 | `UTC` is looked up like any zone | K2, Z2 | No finding. The result is the same on a machine with the time zone database; it differs only without one, where `jiff` refuses `UTC` too. `jiff` finds its database once for the process, so a test cannot hide it. Case 74 leaves this to the reviewer: `spaces.rs:349` compares the text first |
| S94 | The path of a space file drops `/` characters at the end of the folder | S3 | No finding: the folder of S1 always ends with `spaces.d`, so the result is the same for every input |
| F03 | The read takes `MAX_FILE_BYTES + 2` bytes | S5, 130 P7 | No new finding: the code is that of 130, unchanged by this branch, and finding 4 of the code review of 130 covers it |

The list with the tests that each mutant fails is `target/cr1/mutation.log`, and the faults themselves are in `target/cr1/mutate.py`.

## Hostile inputs

A scratch program, `target/cr1/probe/`, depends on the crate by path and runs every load on a thread with a watchdog of 30 seconds. No load panicked or reached the watchdog; every one below returned in less than 10 ms unless a time is given. The outputs are `target/cr1/probe-*.log`.

- **In the place of `spaces.d`:** a named pipe, and a link to one: `ReadSpaceFiles` with “Not a directory” at once, nothing is opened. A link to itself: `ReadSpaceFiles` with the error of the link loop. A link that leads nowhere: no space file, as for a missing folder. A link to a folder: followed.
- **In the place of a space file:** a link loop: `Read`. A link to a named pipe, a socket, `/dev/null`, a folder: `NotAFile`, not opened.
- **In the place of the spaces root:** a named pipe: `ReadSpacesRoot`; a link to itself: the same.
- **Entries of the spaces root:** a pipe, a link to a pipe, a socket and a link to `/dev/null` are passed over; a link that leads nowhere and a link to itself are ignored with `Unreadable`. Links named `dot`, `rootlink` and `slash` that lead to `.`, to the root itself and to `/` each become a space with the folder `<root>/<name>`: N3 says so, and 134 should know that such a folder can hold the whole root or the whole machine.
- **Many entries:** 2 000 space files, 3 000 other entries of `spaces.d` and 5 500 folders load in 62 ms, as 7 000 spaces and 500 ignored folders.
- **Files of the limit size, 1 MiB each:** 88 305 variables in 60 ms; 96 333 pools in 64 ms; 26 886 commands in 20 ms; one megabyte of secrets in 22 ms; one variable, one `run` or one `folder` of a megabyte in 1 to 4 ms.
- **Nesting:** arrays, inline tables, dotted keys and headers, alone and inside `vars`, `notify` and a command, at the depths 30, 75, 200, 5 000 and to the end of the megabyte: `ConfigError::File`, with the reader's “max recursion depth met” where the depth decides. 32 runs, no crash.
- **Zones:** `UTC`, `utc`, `Etc/UTC`, `GMT`, `Europe/Berlin`, `europe/berlin`, `EST5EDT`, `posixrules` and `Factory` exist here. Refused with `UnknownTimeZone`: `UTC` with a space, `Z`, `Europe`, `America/Argentina`, `../../../etc/passwd`, `/etc/passwd`, `Europe/../Europe/Berlin`, `Europe//Berlin`, `./Europe/Berlin`, `zone.tab`, `tzdata.zi`, `+VERSION`, `localtime`, `posix/Europe/Berlin`, `right/Europe/Berlin`, `leapseconds`, `Etc/Unknown`, a POSIX rule, `+02:00`, a name with U+00A0. `jiff` looks a name up in the list of names that it read from the folder and never joins the text to a path, so no text leads out of the database. A zone of a million letters is refused in 1.6 ms.
- **Control characters:** with the main file in a folder named with a line feed, a tab and U+2028, the chains of `ReservedSpace`, `SpaceFileName`, `File`, `Value` (a mode and an unknown parent) and `ReadSpaceFiles` are each one line without a control character.
- **A relative main file:** `pero.toml` gives `files_folder()` equal to `spaces.d` and the space file `spaces.d/prod.toml`, as S1 says.
- **Long messages:** an error holds its value whole, as the specification says, so a refused value of a megabyte gives a message of a megabyte: a variable with a tab, a zone of a million letters, a key of a megabyte. The size of a file bounds it. Whoever logs these errors should know it.
- **Not bounded, by design:** the number of space files and of entries of the spaces root. The memory of a load grows with what the two folders hold; Z4 bounds one file, not their number.

Entries that appear or vanish while a folder is read were judged by reading, not run. A space file that vanishes after the listing is `Read` with “not found” (S5); an entry of the spaces root that vanishes before it is asked about is ignored with `Unreadable` (N3); an error of the listing itself is `ReadSpaceFiles` or `ReadSpacesRoot`, which is the choice the developer recorded. None of them panics or loops.

## Lightness

Measured with the release build of the scratch program, for 100 spaces that each have a space file, with a time zone, two variables, two pools and one notification, and a folder; half of them name a parent.

| What | Result |
| --- | --- |
| The first load of a process, every zone `UTC` | 2.8 ms |
| The first load, one other zone in all files | 3.6 ms |
| The first load, ten other zones | 6.0 ms |
| A later load | 2.2 to 2.3 ms |
| Memory after the first load | 1.0 to 1.3 MB more than before it |
| One loaded `Spaces` of these 100 spaces | About 0.25 MB, from the 5 MB that 20 more of them took while they were held at once |
| Open descriptors and threads, before and after | 4 and 4; 1 and 1 |

Nothing is kept open or running, and the crate keeps nothing between two calls: it has no static value. What stays is the copy of the list of zone names and of the zones that were asked for, which `jiff` keeps for the process (Z3). `jiff` reads the variable `TZDIR`, then looks for `/usr/share/zoneinfo`, `/usr/share/lib/zoneinfo` and `/etc/zoneinfo`, lists the folder that it finds once, and reads the file of a zone when it is first asked for; the first question of a process costs 2 to 5.5 ms here and a later one about 0.05 ms. Its copy has a lifetime that `jiff` measures itself; that is inside the library and not code of the crate. A daemon whose zones are all `UTC` never asks (`spaces.rs:349`). The specification gives no bound for these times, so they are measures and not findings.

## Linux

Nothing ran on Linux; for Linux the code was only compiled and linted. What the first run in GitHub Actions could break:

- **The zone database.** The frozen cases 34, 39, 40, 62, 63 and 70 are the first tests of the repository that look a zone up in the database of the system. Each calls `require_the_zone_database` of the support file first, which fails with a message that names `tzdata` when `Europe/Berlin` or `America/New_York` is missing. `check.yml` runs on `ubuntu-latest` without a container; that image is expected to have `/usr/share/zoneinfo`, and this was not seen. No test uses a name that differs between systems (`posixrules`, `Factory`, `localtime`, `posix/…`, `right/…`).
- **A folder name that is not UTF-8.** The test at `spaces.rs:766` returns at line 771 here, because APFS refuses the name, so lines 773 to 786 have never run. Read with care: `Config::load(None, …)` needs no `HOME` when the three roots are given (`load.rs:61` to `load.rs:69`); the socket is `/x/data/pero.sock`; the root is the temporary folder without a `/` at its end, so the expected path `{root}/x` with U+FFFD is the one that `root_folder` builds (`spaces.rs:580`); the zone is `UTC` and is not looked up; `all()` is empty because the only entry is ignored. The leading `.` of a temporary folder on Linux is in the root, not in an entry, and the rule of N3 looks at entries only. I expect the test to pass.
- **The kinds of the system errors.** `NotADirectory` for a file in the place of `spaces.d` or of the spaces root (cases 27 and 57) and `NotFound` (case 31) are the same error numbers on Linux. A pipe, a socket and `/dev/null` are refused by their kind before any open (case 79), which does not depend on the system. No frozen test changes permissions, so none depends on the user. Case 79 runs the command `mkfifo` and binds a socket in the temporary folder, whose path is shorter on Linux than here.
- **The order of a listing.** Linux lists a folder in another order than APFS. The code sorts the space files and the ignored folders, and `all()` comes out of a map, so the results do not depend on it; see finding 4 for the one test that may.

## Not verified

- Anything on Linux, as above.
- A machine without a time zone database: that `UTC` is still accepted there holds by reading only (mutant S02).
- Entries that appear or vanish during a listing: by reading only.
- Whether the first Linux run catches mutant S40.

## Leftovers

Everything is below `target/cr1/` in the task worktree, ignored by git, 1.4 GB, and goes with the next `cargo clean` there: the outputs of the checks, the scratch workspace `ws/` with its build output, the probe program with its build output, the runner `mutate.py` with `mutation.log`, and `tmp/` with the case folders of the probe, which hold named pipes, links, link loops, a socket file, 7 500 folders of the many-entries run and files of a megabyte. No `rm` was run and no process was signalled. Outside the worktree lie three output files of this session, which only `rm` removes; `notes.md` names them.
