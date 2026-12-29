Verdict: approved

# Code review 1 of 133-config-access

Reviewed: the development commits 6f9ea4a and 4fc112e on top of the freeze commit de722217468e28dd39aadca93bfe94d541c075c0, as `git diff origin/main...HEAD` at head 4fc112e. The branch point is main 9e0a27d. The code is six files of `crates/pero-config/src/`, 538 lines added and 8 removed: `access.rs` new with 385 lines, `spaces.rs` +97/−3, `load.rs` +22/−4, `error.rs` +17, `lib.rs` +15/−1 and `file.rs` +2, which are the numbers the developer reports. Machine: macOS 27.3.1 on arm64, Rust 1.101.0. Nothing ran on Linux.

In short: the code does what the specification says, statement by statement. A reader of the two keys that I wrote from the specification agrees with the product on 120 000 generated files, in the value and in the first fault with its place, and both loads of the main file gave the same error every time. Access is the own value of a space in both directions. The six lines of section 10 compile and build the map of section 7 as written. Of 32 faults of my own the unit tests catch 20, the frozen target 11 more, and one is caught by no test of the repository (finding 1). `scripts/check.sh` is green, twice, with 2 291 tests.

During the review main moved from 9e0a27d to d602b7c (112-state-logs: `pero-state`, its tests and `docs/open-questions.md`). Everything below ran on the branch as it is. `git merge-tree --write-tree origin/main HEAD` exits 0, so no conflict is expected; updating the branch and running the check again belongs to the publishing step.

## Findings

No P0, no P1 and no P2 finding.

### P3

1. **P3. No test holds that a name of `access` with white space that is no control character is taken as it is written.** `crates/pero-config/src/access.rs:125-127` (the code, which is right: only `value::check_text`), the unit tests at `:213-309`, frozen case 23; specification N3 (“nothing is trimmed”, “Every other text is a name”), S4. A check that also refuses a key of `access` with U+00A0, U+2028 or U+3000 (fault m17 below) passes the 79 unit tests and the 42 frozen cases; only my generated files find it. The same fault in `administrators` (m20) fails frozen case 07, so the gap is the space file alone. One row in a unit test closes it.
2. **P3. The unit tests alone miss 11 of my 32 seeded faults; the frozen target catches them.** `crates/pero-config/src/access.rs:160-178` (the tests read a document type of their own, not `FileSettings` and `SpaceFileSettings`), `crates/pero-config/src/load.rs:221` (`Config::administrators()` has no caller in the tests of the crate), `:314`, `:400-403`, `crates/pero-config/src/spaces.rs:533`; role rule “Unit tests cover the logic”; M7, M10, S4, S5, S7. They fall into five groups: nothing goes through a main load, so the set that `Values::over` drops (m1) and the place of the key in step 3 (m30) rest on frozen cases 05 to 10 and 17; the place of `access` after `secrets_file` (m31) rests on case 34; the group side and the later entries are not asked (m7, m8, m11, m22: names of groups unchecked in either key, `administrator` for a group, `administrator` in a second entry); two level texts (m10, m14: a level checked as a text of 130 first, `reader` followed by anything); and two single ones (m9: the access of a space that is managed through the API; m20: a name of `administrators` with white space other than a space). The table under “Seeded faults” marks them. The wrapper on the two product fields (`file.rs:36`, `spaces.rs:337`) is held the same way, by frozen cases 11 and 27 only.
3. **P3. A message holds the whole refused text, bounded only by the bound of the file.** `crates/pero-config/src/error.rs:388`, `:399` (`{value:?}` of `NotAnAccessLevel` and `NamedTwice`), and `ControlCharacter` of 130 for a name; specification G2, section 5.4, A7; 130 G5 and D25. A main file of 1 048 576 bytes with one name of 524 273 characters U+0085 gives a chain of 3 145 822 bytes; G2 holds for it (one line, no control character). This is the convention of every `{value:?}` of 130 and 131 and nothing new, but by A7 every client command now prints such a chain for a fault in `administrators`. A bound on the text inside a message is a backlog item of the crate, not of this task.
4. **P3. One comment line of 120 characters.** `crates/pero-config/src/load.rs:238`; specification W6 (the comment of `ClientConfig::load`, changed for M9). The other comment lines of the change are wrapped at 100; `cargo fmt` does not wrap comments, so the check does not see it.

What closes 1, 2 and 4: rows in the unit tests and one wrapped line, which the developer owns. They do not block; the main session can give all four to the backlog as one task.

Three things I saw that are no findings. The inner tables `access.users` and `access.groups` go through `TableOnly` as well (`access.rs:67-68`), which section 4 asks for and which changes no result: without it (m5) every test and every generated file reads the same, as `notes.md` says. The order “the text of a name first, then its repetition” of M6 cannot be seen from outside, because a refused name is reported at its first element. And the list at the end of the message of an unknown key names one key more than on main (point 10).

## The ten points

1. **The statements against the code: all hold.**
   - Where a key may stand. `administrators` is a field of `FileSettings` only (`file.rs:36`) and `access` of `SpaceFileSettings` only (`spaces.rs:337`); both types refuse unknown fields, so `access` in the main file is `ConfigError::File` with ``unknown field `access` `` from both loads (S1) and `administrators` in a space file the same with its name (M1). `SETTINGS` is untouched, so the three variables of M8 are unknown variables (frozen case 18).
   - Shapes. `RawAdministrators` and `RawAccess` carry `#[serde(deny_unknown_fields)]` (`access.rs:50`, `:65`), and both keys are read through `TableOnly` (M3, S3). Measured: an array, an array of arrays or of tables, a string, a number, `[[administrators]]`, `[administrators.users]` as a table, a list in the place of a level table, a level that is no string, a bare key with a dot, an unknown key in either table, a key or a table twice, and `alice` with `"alice"` all give `ConfigError::File`, with the place or the line that M3 and S3 fix.
   - Levels (S5). `level()` (`access.rs:138-150`) compares with `==` against `AccessLevel::as_str()`: `reader` and `member` are the two levels, exactly `administrator` is `AdministratorLevel`, and every other text is `NotAnAccessLevel` with the text unchanged: `Administrator`, `ADMINISTRATOR`, `administrator` with a space before or after it, the empty text, a text with a line feed. The developer’s reading is the one the statement gives (“Texts are compared byte for byte”).
   - Names (N1 to N5). Only `value::check_text` is applied (`access.rs:90`, `:126`): the empty text and a control character are refused, everything else is kept byte for byte. Measured with dots, quotes, backslashes, upper case, digits only, U+00A0, U+2028, U+2029, U+FEFF, U+200B and names of 300, 5 000 and 70 000 characters. The same text under `users` and `groups` gives two subjects, and names that differ by case are two subjects. Nothing is looked up (case 46).
   - `NamedTwice` (M5) arises in one place, `access.rs:93-97`: a repetition inside one list of `administrators`, at the later element; the same text in both lists is not twice. A repeated key of `access` never reaches the check: the TOML reader refuses it as `duplicate key` at the line of the second (S3).
   - Order (M6, M7, S6, S7). Users before groups, in the order of the array for `administrators` and in the byte order of the names for `access`, entry by entry with the name before the level (`access.rs:124-130`), which is the developer’s reading of S6 and the one the statement gives. `administrators` is the last field of the struct literal in `file_values` (`load.rs:400-403`), after the tables; `access` follows `secrets_file` (`spaces.rs:533`) and comes before the parents. Measured against faults of `log_level`, `notify`, an unknown variable, a refused variable, `pools`, `secrets_file`, `managed_by` of a later file and `parent`.
   - Places. A refused name carries the place of the quote that opens the element or of the first character of the key; a refused level that of the quote that opens the value; the setting is `administrators` or `access` (M4, S4, S5). Compared with my reader for every refused value of the generated files, line and column.
2. **S8, no inheritance: holds in both directions.** The parent’s values reach a child in one function, `space()` (`spaces.rs:700-770`). `above` (`:704-706`) is the own values of the parent and is read twice: for the time zone (`:726`) and in the loop that lays variables and pools over those of the daemon (`:736-745`). `access` is `own.access.clone()` (`:768`), and `drafts` is read only by the name of the parent, so nothing of a child reaches its parent. A space without a file has `Own::default()` (`:100`) and so an empty map; a file without the key gives the empty map at `access.rs:113-115`. A chain of three cannot load: `check_parents` (`:670-697`) refuses it with `ParentHasParent { value: "p", parent: "g" }`, so there is no second level to flow over. By run: 2 000 rounds of a parent, three children, a lone space and a folder; every `access()` equalled the entries of its own file, while the same 6 000 children did get the time zone, the variables and the pools of the parent, and 696 subjects that a child and its parent name with different levels kept the level of each file. The faults d4a, d4b, m19 and m37 fail the unit test of `spaces.rs:956`.
3. **Both loads check `administrators`: yes, in shared code.** `Config::load` and `ClientConfig::load` (`load.rs:241`) both call `gather` (`:323-339`), which calls `file_values`, which calls `access::administrators`. The client keeps nothing of it: `ClientConfig` has the three fields of 130 (`:228-232`, 56 bytes), the set is dropped with `Values`, and a load with a valid key equals a load without it (M9). A fault gives the same error from both loads, compared as `Debug` text and as chain: for every one of 60 000 generated main files, for 13 named faults, and for the deep documents below.
4. **My own reader against the product: 120 000 files, no difference.** The reader is built on `toml::de::DeTable::parse` and a walk by hand, without `serde`, from N2, M3 to M7 and S3 to S7. The generator writes the three forms of TOML, names and levels from the pools the point names, wrong shapes, unknown keys, duplicates, syntax faults, and faults of other settings to fix the order; it records what it meant, so my reader was checked against that too. Three seeds, each 20 000 main files and 20 000 space files. For the default seed:

   | | Main files | Space files |
   | --- | --- | --- |
   | Loaded, value equal | 9 514 (24 438 subjects) | 9 120 (22 634 subjects) |
   | Fault of the document | 3 203: place compared 1 546, line 607, variant only 1 050 | 3 112: place compared 1 752, line 261, variant only 1 099 |
   | Refused value, by variant | `ControlCharacter` 2 172, `Empty` 156, `NamedTwice` 2 384 | `AdministratorLevel` 172, `ControlCharacter` 2 139, `Empty` 190, `NotAnAccessLevel` 2 864 |
   | Another fault comes first or last | `log_level` 707, `notify` 617, unknown variable 662, `max_steps` 585 | `pools` 714, `secrets_file` 665, `managed_by` 530, `parent` 494 |
   | Faults of my reader against the intent of the generator | 0 | 0 |
   | Differences in the value or in the first fault with its place | 0 | 0 |

   The other two seeds: 0 differences each. G1 by a separate probe: arrays, inline tables, dotted keys and table headers 100 to 400 000 deep under both keys are refused by the TOML reader (`cannot recurse…`) or by the bound of the file, a list of 111 109 users and a table of 56 172 groups load, and one group named 200 000 times is `NamedTwice`; no process ended.
5. **Error texts: as G2 and 130 G5 ask.** The three messages are those of section 5.4, word for word (frozen case 03). Every chain of the 120 000 files starts in lower case, has no full stop at its end, and holds no control character and no U+2028 or U+2029; a tab, NEL, ESC, DEL, U+2028 and U+202E in a name or a level are written escaped by `{value:?}`. The chains have the form of the four of section 7, and frozen cases 19 and 35 hold one of each kind whole. Length: finding 3. No message holds a secret: the two keys hold names and level texts, which section 5.4 declares no secrets, and the new code reads no secrets file and no variable.
6. **The interface: as section 5.3, and nothing else changed.** `administrators()` returns `&BTreeSet<AccessSubject>` and `access()` `&BTreeMap<AccessSubject, AccessLevel>`. The derives of `AccessSubject` are those of the specification; `User` stands before `Group`, which R4 fixes and frozen cases 02, 05 and 20 depend on (fault m26), while section 10 does not, because it collects into ordered containers of 140. No `serde` on `AccessSubject` is right: it is never read from a file or written to one; the two private types that the reader fills are, and they refuse unknown fields. `type Kind = fn(String) -> AccessSubject` (`access.rs:61`) is a documented name for the one thing both loops take, used at `:83` and `:116`; it is the remedy the lint itself names and no way around it, and no `allow` was added anywhere. The public surface, compared line by line between main and the branch: added are `AccessSubject` with `name`, `Config::administrators`, `Space::access`, the export and the three variants; nothing of 130, 131, 132 or 134 changed, and `settings.rs`, `sources.rs`, `workdir.rs`, `secrets.rs`, `tables.rs`, `value.rs` and `environment.rs` are untouched. No dependency on `pero-access`: no manifest and no lock file changed, `cargo tree -p pero-config --edges normal --depth 1` shows `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`, and the search of case 52 finds no line.
7. **Section 10: the six lines work as written.** In a scratch crate against the merged `pero-access` and this branch’s `pero-config`, the function `subject` and the six lines, word for word, compile without a warning; the one annotation, on `grants`, is enough, and the other two `collect` calls take their types from it and from `AccessMap::new`. For the configuration of section 7 the map equals the one written by hand, `alice`, `bob` and `carol` get the levels the section says, and `names_other_than` answers as R3 says. The frozen `build` (`tests/acceptance/tests/config_access/support.rs:457-486`) is the same code; the one difference is a loop over the names of further spaces (`:482-484`) in the place of `grants.insert(system, Grants::new())`. Cases 37 and 38 call it with the system space, case 39 with and without it, case 42 without.
8. **The unit tests: each of the seven fails for the fault it is for.** Details in “Seeded faults”. Case 43 and the answers to the cases of kind R are below.
9. **Code rules: hold.** The lines of the change outside tests have no `unwrap`, `expect`, `panic!`, `todo!`, no indexing and no slicing. Errors are typed: the three variants hold the failing value and have no source of their own (section 5.4), and `ConfigError::Value` keeps the `ValueError` as `#[source]` as before. No print, no log, no clock, no system time, no `unsafe`, no `allow`. The branch changes only paths of section 9: the six files of the crate, `docs/open-questions.md` (21 lines added, all in the section `## 133-config-access`, by the designer’s commit alone), the task folder and the 8 frozen files (by the author’s commit alone); the developer’s two commits touch `crates/pero-config/src/` and `notes.md`. The user name and the host name of this machine: no hit in the diff, and no path of a home folder. Two group names that this machine also has occur as the common words the specification itself uses, as `notes.md` explains.
10. **The neighbours: unchanged and green, and no case takes another path.** `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `access` 56 and `skeleton` 43 pass; their files and the harness do not differ from main. No case of the four configuration targets writes `administrators`, `access` or `admin` as a key, so every file they write is read as before, with two more optional fields that are absent. One input of 130 and 131 reads differently: the message of an unknown key ends with the list of the known keys, which now ends with `administrators` in the main file and with `access` in a space file. The frozen cases hold the start of that message (130 F3) and pass.

### The cases of kind U and R

- **43 (U).** `access.rs:214`: a `match` without a wildcard arm over the three variants of `AccessLevel`, each read through `level()` and through a space file. With `administrator` read as a level (fault c43) it fails, with two other unit tests and frozen cases 31 and 35.
- **44 (R), W6.** `AccessSubject`, its two variants and `name` (`access.rs:22-45`), `Config::administrators` (`load.rs:219-223`), `Space::access` (`spaces.rs:237-243`) and the three variants with their fields (`error.rs:387-403`) have the comments of section 5. The documentation of the crate has a paragraph for this task (`lib.rs:54-66`), and the sentence “Not built here” is gone. Holds.
- **45 (R).** Both private types refuse unknown fields; both keys go through `TableOnly`; `administrators` is checked in the code both loads share, after `notify`; `access` after `secrets_file` and before `check_parents`. Holds (points 1 and 3).
- **46 (R).** `access.rs` imports the two collections, `AccessLevel`, `serde::Deserialize`, `toml::Spanned` and three modules of the crate. It asks nothing of the system, the environment, a clock or a file, writes no log and prints nothing; `Space::access()` comes from the own values (point 2). Holds.
- **47 (R), W7.** `settings.rs` is untouched, `ConfigError` has its variants of main, and `ClientConfig` has its three methods of 130; only one comment of it changed. Holds.

## Seeded faults

One at a time with `target/cr1-133/seed.py` and `target/cr1-133/mutate.sh`: seed, build and run the unit tests, the frozen target and my generated files (4 000 of each kind), restore with `git checkout -- crates/pero-config/src`, and go on only when `git status --porcelain` is empty. 40 runs, the first without a fault (79, 42 and 4 passed). The faults are my own choice and wording; I did not match them against the list of the acceptance author, so some will coincide in kind.

The developer’s four, in my wording, and case 43: each of the four fails exactly one unit test and no frozen case, as `notes.md` says.

| Id | Fault | Unit tests | Frozen cases | My files |
| --- | --- | --- | --- | --- |
| d1 | S5: `administrator` in any case gives `AdministratorLevel` | fails 1 | pass | fails |
| d2 | S5: `administrator` with white space around it gives `AdministratorLevel` | fails 1 | pass | fails |
| d3 | S6: every name of a table is checked before its first level | fails 1 | pass | fails |
| d4a | S8: a subject that the parent names too gets the higher level in the child | fails 1 | pass | fails |
| d4b | S8: the same in the parent, from a child | fails 1 | pass | fails |
| c43 | The text `administrator` is read as the level `Administrator` | fails 3, case 43 among them | 31, 35 | fails |

My own:

| Id | Fault | Unit tests | Frozen cases | My files |
| --- | --- | --- | --- | --- |
| m1 | `Values::over` loses the administrators of the main file | **pass** | 05 to 10, 16, 37 to 40 | fails |
| m2 | `NotAnAccessLevel` holds the trimmed text | fails 1 | 32 | fails |
| m3 | A refused level is reported at the place of its key | fails 3 | 31, 32, 34, 35, 36 | fails |
| m4 | A refused level is reported with the setting `administrators` | fails 3 | 31, 32, 34, 35, 36 | fails |
| m6 | Only a repetition that follows directly is found | fails 1 | 16, 19 | fails |
| m7 | The names of the groups of `access` are not checked | **pass** | 33 | fails |
| m8 | `administrator` as the level of a group is `NotAnAccessLevel` | **pass** | 31 | fails |
| m9 | The access of a space that is managed through the API is dropped | **pass** | 24, 37 | fails |
| m10 | A level is first checked as a text of 130 V3 | **pass** | 32 | fails |
| m11 | The names of the groups of `administrators` are not checked | **pass** | 15, 19 | fails |
| m12 | A subject that the main file names as an administrator loses its entry in a space | fails 1 | 38 | fails |
| m13 | The entries of a table of `access` are walked in the reverse byte order | fails 1 | 34 | fails |
| m14 | `reader` followed by anything is `reader` | **pass** | 32 | fails |
| m15 | The setting of a fault of the administrators is written `administrator` | fails 1 | 15, 16, 17, 19 | fails |
| m16 | The groups of `access` are not read when the file has no `users` table | fails 1 | 9 cases | fails |
| m17 | A name of `access` with white space other than a space is refused | **pass** | **pass** | fails |
| m18 | The groups of `administrators` are not read when the file has no `users` list | fails 1 | 06, 15, 16, 19 | fails |
| m19 | The access of a space file is kept for the space files that follow it | fails 1 | 24, 37, 42 | fails |
| m20 | A name of `administrators` with white space other than a space is refused | **pass** | 07 | fails |
| m21 | `NamedTwice` is reported with the empty text | fails 1 | 16, 17, 19 | fails |
| m22 | `administrator` is refused only for the first entry of a table | **pass** | 31, 35 | fails |
| m23 | The table `administrators` takes a key that it does not know | fails 1 | 12 | fails |
| m24 | The table `access` takes a key that it does not know | fails 1 | 28 | fails |
| m26 | The groups are ordered before the users | fails 1 | 02, 05, 20 | pass |
| m30 | The administrators are checked before the other values of the main file | **pass** | 17 | fails |
| m31 | The access of a space file is checked before its secrets file | **pass** | 34 | fails |
| m32 | The groups of `administrators` are checked before the users | fails 1 | 17 | fails |
| m33 | The groups of `access` are checked before the users | fails 1 | 34 | fails |
| m34 | A name in `users` and in `groups` of `administrators` is named twice | fails 1 | 08, 16 | fails |
| m35 | A name twice in one list of `administrators` is accepted | fails 1 | 16, 17, 19 | fails |
| m36 | `name()` of a group lacks its last character | fails 1 | 02, 38 | pass |
| m37 | A space whose file has no `access` table gets the access of its parent | fails 1 | 24 | fails |

m5 is no fault but a check of a claim in `notes.md` (the inner tables of `access` without `TableOnly`): everything passes, as claimed. m26 and m36 pass my files because my comparison uses the product’s own type and never calls `name()`.

Of the 32: the unit tests catch 20; the frozen target catches 11 that the unit tests miss (m1, m7, m8, m9, m10, m11, m14, m20, m22, m30, m31; finding 2); one is caught by no test of the repository (m17; finding 1). None passes everything.

Which of the seven new unit tests failed, and for what:

| Unit test | Faults that fail it |
| --- | --- |
| `a_space_gives_the_reader_and_the_member_level_and_never_the_administrator_level` (case 43) | c43, m3, m4 |
| `the_word_administrator_in_another_case_or_with_a_space_is_no_level` | d1, d2, c43, m2, m3, m4, m16 |
| `the_level_of_an_entry_is_checked_before_the_name_of_the_next_entry` | d3, c43, m3, m4, m13, m33 |
| `the_administrators_are_checked_users_first_and_each_name_before_its_repetition` | m6, m15, m18, m21, m32, m34, m35 |
| `an_array_in_the_place_of_a_table_and_an_unknown_key_are_refused_by_the_reader` | m23, m24 |
| `a_subject_has_its_name_and_users_come_before_groups` | m26, m36 |
| `a_subject_that_a_space_and_its_parent_name_keeps_the_level_of_each_file` (`spaces.rs`) | d4a, d4b, m12, m19, m37 |

## Runs

All on macOS, in the task worktree, on the committed tree. Every `cargo` command and every test binary ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with the output in a file under `target/cr1-133/`. No run hit its limit.

| Run | Result |
| --- | --- |
| `scripts/check.sh`, whole, before the seeded faults | Exit 0; 57 result lines, 2 291 passed, 0 failed, 0 ignored. The linter and the build were served from the developer’s build of the same tree |
| `scripts/check.sh`, whole, after the last restore | Exit 0; 2 291 passed, 0 failed, 0 ignored. The linter and the build compiled `pero-config` and `pero-acceptance` anew. The line of case 42 is printed (the user name and 13 group names, none left out) |
| `cargo build --workspace --locked` | Exit 0 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning; `pero-config` and `pero-acceptance` were checked anew for that target |
| `cargo test -p pero-config`: the unit tests, then the documentation tests | 79 passed; 0 documentation tests |
| `cargo test -p pero-acceptance --test config_access` | 42 passed in each of five runs, once more on one thread, in both runs of the check and in the run without a fault of the seeding script: nine runs |
| The targets `config_main`, `config_spaces`, `config_secrets`, `config_sources`, `access`, `skeleton` | 62, 72, 64, 60, 56 and 43 passed |
| `git diff --exit-code de722217468e28dd39aadca93bfe94d541c075c0 HEAD -- tests/acceptance/tests/config_access` | Empty, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | The 8 files of `config_access`, all added |
| `git diff --exit-code origin/main...HEAD -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml clippy.toml scripts CLAUDE.md docs/concept.md docs/later.md docs/kickoff.md .claude .github` | Empty, exit 0 |
| The search of case 52 and the texts of W5, on the files of the head commit | No line |
| `cargo tree --offline --locked -p pero-config --edges normal --depth 1` | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` |
| My reader against the product, three seeds | 120 000 files, 0 differences (point 4) |
| S8 by run, and a chain of three | 2 000 rounds without a difference; `ParentHasParent` (point 2) |
| Section 10 in a scratch crate | Compiles without a warning; 1 test passed (point 7) |
| Texts and both loads | 4 tests passed (points 3 and 5) |
| Deep and wide documents, and the message of an unknown key | 2 tests passed, in 1.9 s (points 4 and 10) |
| Seeded faults | 40 runs; the tree was clean after each (above) |

## Linux

Not run. What stands in for it is the linter for `x86_64-unknown-linux-gnu`, which passes. The change has no code that depends on the system: no `cfg`, no call of the system, and no file is read beyond the two that 130 and 131 read. Frozen case 42 reads the names of the system through `pero-platform` and will run on Linux for the first time in the check of the pull request.

## Not run

- The cases of kind C, 48 to 55, as such: they are the integration tester’s. Their commands ran here as parts of other points (48, 49, 50 and 52 by the runs above; 54 by the line of case 42), except the ten runs in a row of case 55: there were nine runs, at different times.
- Nothing was matched against the list of faults of the acceptance author one by one.

## For the person

Nothing new. The code follows the eight assumptions that the designer marked for the person in `docs/open-questions.md` (A2, A4, A6 to A11), and the developer added none. The proposed task of section 10 (a share of connections for each user, in `pero-api`) is the main session’s to place.

## Left behind

`target/cr1-133/`, 3.7 MB, ignored by git: the two logs of the check, two patches of the branch diff, `seed.py`, `mutate.sh`, `runs.sh`, the lists of the public lines of main and of the branch, `merge-tree.txt`, the logs under `logs/` (320 files of the seeded faults, 24 of the runs), and the scratch workspace `ws/` with its four test files (`diff.rs`, `texts.rs`, `sec10.rs`, `deep.rs`, 2 922 lines) without its build output, which `cargo clean` removed there (13 891 files, 607.6 MiB). Nothing was deleted with `rm`, and nothing needs it: a `cargo clean` of the worktree takes the folder with the rest of `target/`. Every temporary folder of a test was removed by the test itself. No file is left outside `target/`.

Processes: `pgrep -fl 'config_access|/out/pero_config-|cr1-133'` after the last run shows nothing. No process was signalled.

The tree: `git status --porcelain` showed only this file before the commit, and `git diff HEAD -- crates tests` is empty.
