Verdict: approved

# Code review 1 of 220-preflight-layers

Reviewed: the development commit 53c804b on top of the freeze commit 05a9446, as `git diff origin/main...HEAD` (28 files, 6 813 lines added and 1 removed; the development commit alone is 7 files and 1 440 lines: the four source files of `crates/pero-preflight`, its manifest, six lines of `Cargo.lock` and a section of `notes.md`). The branch point is main 18f3b9d. Machine: macOS 27.3.1 on arm64, 12 cores, an ordinary user (id 502), with other sessions building at the same time (load average 11 to 13). Nothing was run on Linux except the linter for the Linux target.

In short: the code does what the specification says, statement by statement. I read all 792 lines of product code and found no statement that it breaks, no rule of `CLAUDE.md` that it breaks, and nothing that it does beyond what was asked. It asks the file system one kind of question (`stat`, links followed), in two places of its own and through `resolve_workdir`; it opens, lists, writes and starts nothing and reads nothing of the process. The check is green, the freeze holds, the bounds hold for inputs built to break them, and the cost is near what section 15 states. Of 99 seeded faults 89 fail a test and 10 pass every test; each of the ten is a hole in the tests, and none of them is a fault of the code. No P0, P1 or P2 finding is open; six P3 findings are for the backlog.

## Findings

No P0, no P1 and no P2 finding.

### P3

1. **P3. A cut answer is built whole before it is cut.** `crates/pero-preflight/src/environment.rs:118-131` (the general findings), `:133-207` (the loop over the commands), `:218-231` (`cut`); `CLAUDE.md`, “Lightness budget” and the goal of low resource use; specification F3 and section 15, “Memory”. Every finding is formatted, bounded and pushed with a clone of its key, and only then all but 100 are dropped. Measured in a release build: for a file that passes layer 1, 254 939 bytes, 1 000 steps that each name 58 secrets which the space does not have, the peak memory footprint of the process is 5.0 MB when layer 1 alone reads the file and 15.5 MB with `check_environment`, so about 10 MB are spent on 58 000 findings of which 100 are returned. The questions of P4 to P6 and S3 also go on for commands whose findings can no longer be listed. It contradicts no statement, it is bounded by the 256 KiB of layer 1, nothing is kept after the call, and the time is small (11 to 13 ms), so this is P3. F3 uses only the first 100 findings and the fact that there were more: not pushing a command finding once `found` holds 101, and a general one once `general` holds 101, closes it; W1 must still run for every command (K2). Worth doing before 222 calls this for every changed file of a pull.

2. **P3. `Q` has two homes, and the test of this one does not hold it to the debug form.** `crates/pero-preflight/src/text.rs:49-76` against `crates/pero-workflow/src/error.rs:205-232`; the unit test at `text.rs:165-183`; specification 5.1 (“`Q(text)` is the function Q of 100, M3: the debug form that Rust gives a `str`”), test case 108, `notes.md`, “Development 1”. The two bodies are the same text today (compared with `diff`). But two seeded faults in the copy pass all 21 unit tests and all 105 frozen tests: a `Q` that writes a character as `char::escape_default` does (fault 98: it differs for `'`, for every printable character that is not ASCII, and for NUL), and a `Q` that counts bytes where it must count characters (fault 99). The test of `pero-workflow` has such rows (`error.rs:276-277`); this one has none. So the copy can drift from its origin without a red test. My ruling on the developer's point (2) is P3 and not P2: the developer may not make the function public in another crate, the rule is fixed by one statement that both specifications cite, and a drift would change the look of a quoted value only, because what keeps a control character or a reordering character out of a message is `B`, which every answer of every frozen test is held to. Closed by the follow-up that the developer proposes (one public home for `Q`); until then by three rows in the test at `text.rs:167`: a text with `'`, one with a printable letter that is not ASCII, and one of 40 such letters.

3. **P3. Eight more seeded faults pass every test: holes in the unit tests.** `crates/pero-preflight/src/environment.rs:371-686`, `crates/pero-preflight/src/lib.rs:121-126`; role rule “Unit tests cover the logic”. The code is right in all eight; no test would notice if it were not.
   - (a) K1 (2), the order `on_success`, `on_failure`, `always` (faults 3 and 4). No workflow of any test has an entry in `on_failure` together with one in `on_success` or `always`. Closed by one entry in each of the three lists in the test at `environment.rs:601`.
   - (b) S4, “S1 still applies” (fault 19). When the working directory resolves to no folder, nothing holds that a `check.schema` that is absolute or has a `..` part still gives its finding. Closed by a second step in the test at `environment.rs:573`.
   - (c) P1 (fault 92). Nothing holds that `probe` is looked at when `run` names no program, as in `run: exec tool` with `probe: nope`: a `break` in the place of the `continue` at `environment.rs:172` passes. Of the ten this is the likeliest slip of a later change.
   - (d) P5 for `probe` (fault 32) and the exact name `PATH` (fault 94). A secret `PATH` that silences the bare word of `run` only, and a secret `PATH_PREFIX` that silences the lookup too, pass. Closed by a `probe` and a second secret in the test at `environment.rs:504`.
   - (e) S1 (2) (fault 44). A check that refuses only ASCII control characters in `check.file` and `check.schema` passes: every test uses a line feed, an escape or a NUL. Closed by a row with U+0085. The same fault in `B` is caught by the unit test of case 107.
   - (f) 5.2, `passed` (fault 91). A `passed` that is also true when there is no command passes: no test has findings and no command. Closed by a workflow value without steps and with one variable that the space does not have.

4. **P3. The unit tests alone miss 37 seeded faults that only the frozen tests catch.** `crates/pero-preflight/src/environment.rs:371-686`; role rule “Unit tests cover the logic”. The six cases of kind U (107 to 112) are all there and exact, and the nine tests of layer 2 hold its shape; but these statements rest on the frozen target alone: K1 (3) (which commands come first), K2 for a cut answer, K3, N1 with V3, N2 for a name written twice, all of N3, the order of N3 before N1, the chain in M3 and M5, P4 (1) to (4) and an absolute word, links (D13), the entries of `PATH` in P5, P6 (1), every rule of S1, S2, all of S3, F4 (that a message goes through `B`), R4, V1, and G2 (a pipe is not opened). They are marked in the table under “Seeded faults”. For the backlog: the frozen tests are frozen, and a later task of this crate that breaks one of these gets a red check all the same.

5. **P3. The documentation says of “the functions” what holds for layer 2 only.** `crates/pero-preflight/src/lib.rs:34-40` (“The functions ask the file system for the kind and the mode of paths and nothing else. They open, list, create, change and remove nothing, read nothing of the process … and keep nothing after a call”); specification G2 and G3 against R1 and section 7 (“The schedule. It is layer 1, judged against the zone database of the daemon’s machine”). `check_file` runs layer 1 first, and layer 1 looks a named time zone up in the database of the system through `jiff::tz::db()` (`crates/pero-workflow/src/validate.rs:193`, `zone.rs:59-63`), a value of the library that lives as long as the process. So for a file with a schedule in a zone other than UTC, `check_file` does read files, and something is kept after the call; what that library reads and keeps was decided by 102. Every sentence of the paragraph is true of `check_environment` and of the code of this crate, which is what G2 and G3 can mean. One clause closes it: “layer 1, which `check_file` runs first, reads the time zone database of the system for a schedule that names a zone”. The specification has the same looseness in G2 and G3; nothing in a test depends on it.

6. **P3. One rule is written twice in the crate.** `crates/pero-preflight/src/word.rs:118` against `crates/pero-preflight/src/text.rs:110-112`; specification P3 (5) and S1 (4). `word.rs` writes `word.split('/').any(|part| part == "..")` out, and `text.rs` has it as `has_parent_component`, which `environment.rs` uses for S1. One call in `word.rs` keeps the two statements on one line of code.

What closes 2, 3, 5 and 6 is lines in unit tests, one clause of a comment and one call; 1 is about ten lines of `check_environment`. The developer owns all of it. None blocks; the main session can give them to the backlog as one task of `pero-preflight`, best before 222.

## The seven points

### 1. The rule of the crate: what the check does to the system

By search, on the product code (everything outside the three test modules, which start at `environment.rs:371`, `text.rs:127` and `word.rs:127`): the command of case 102 prints no line; a wider search for `fs::`, `std::os`, `std::io`, `std::time`, `Instant`, `SystemTime`, `thread`, `spawn`, `Command`, `process`, `env::`, `static`, `OnceLock`, `Mutex`, `Cell`, `unsafe`, `cfg(`, `unwrap(`, `expect(`, `panic!`, `println!`, `eprintln!`, `dbg!`, `log`, `async`, `await` and every name of `std::fs` that opens, lists or writes finds in the product code exactly five lines: the three imports `std::fs`, `std::io` and `std::os::unix::fs::PermissionsExt`, and the two calls of `fs::metadata` (`target/cr1-220/grep-wide.txt`). The list of the shell words is a `const`; there is no `static`.

By reading, every question the code asks:

| Call | Where | The path | What of it a workflow chooses |
| --- | --- | --- | --- |
| `fs::metadata` | `pero-config/src/workdir.rs:174`, called from `environment.rs:156` | A root without the `/` at its end, a `/` and the rest of the working directory; for each root in its order until one answers anything but “nothing is there” | The working directory: 134 L1 refuses the empty text, a control character, an absolute path and a `..` part before any question |
| `fs::metadata` | `workdir.rs:192` | The folder that was found, and `/.` | The same |
| `fs::metadata` in `ask`, `environment.rs:248`, from `:274` | P4 | The word itself when it starts with `/`; otherwise `J(folder, rest(word))` | The word: plain characters only and no `..` part (P3), so a relative word stays under the folder as a text. An absolute word names any path of the machine: that is D20 and A17, with the person |
| the same, from `:303` | P5 | `J(place, word)` for every entry of `PATH` until one holds a program | The word has no `/` and is neither `.` nor `..`; the places come from the configuration |
| the same, from `:317` | P6 (2) | `J(folder, word)` | The same |
| `fs::metadata`, `environment.rs:357` | S3 | `J(folder, rest(schema))` | The schema path: S1 refuses the empty text, a control character, an absolute path and a `..` part first |

So a text of a workflow leaves the roots in the two ways the specification names and in no third: an absolute program word (A17), and a link, which every question follows (D13, A15); no call uses `symlink_metadata`. No relative path is ever asked about, so the current directory of the process plays no part: a resolved folder starts with `/` (`workdir.rs:165`), and an entry of `PATH` that does not is put under it (`environment.rs:298-302`). `check.file` is never asked about (S2).

Nothing is opened, so a named pipe and a device answer at once: `stat` does not wait for them. The frozen cases 62 and 80 hold that for a pipe, and they fail when the question is replaced by an open (faults 40 and 51, each at the watchdog of 60 seconds for the pipe and at once for a file whose mode forbids reading). What can make a call wait is the file system itself, a mount that does not answer: that is T3 of the specification, for the callers. A path with a NUL, a path of 100 000 characters and a path of 50 000 parts each give an error of the question and a bounded message (point 4).

Layer 1, which `check_file` calls as R1 says, is merged code of 100 to 102 and not part of this diff; what it reads is finding 5.

### 2. The statements against the code

| Statements | Code | Result |
| --- | --- | --- |
| 5.2, the public items | `lib.rs:42-170`: seven items at the root, the modules private, the derives and signatures as written | Holds; cases 1 and 2 compile against it |
| V1 to V3 | `lib.rs:89-106`; `environment.rs:125`, `:148` (`contains_key` only) | Hold |
| K1 to K3 | `environment.rs:35-90`, `:203-206` | Hold. The order is steps, `on_success`, `on_failure`, `always`, then the two notification lists with the commands of the workflow first; the index runs over the joined list |
| N1 to N4 | `environment.rs:119-154` | Hold |
| W1 to W3 | `environment.rs:156-166` | Hold: one call for every command, the chain of the error as the message |
| P1 to P3, 5.3 | `environment.rs:168-178`; `word.rs:6-125` | Hold. The 78 words equal the table of 5.3 (unit test, and the test of the frozen case 41) |
| P4 to P8 | `environment.rs:247-323` | Hold, rule by rule and in the order of P4 (1) to (5); P5 asks nothing when the command names the secret `PATH`; P6 (1) takes the first candidate; P6 (2) asks one question more |
| S1 to S4 | `environment.rs:180-201`, `:327-369` | Hold |
| F1 to F7, M1 to M19 | `environment.rs:93-99`, `:218-231`; `text.rs:19-125` | Hold. Every message is made in one function, which applies `B`; the nineteen texts equal the table of F4 word for word |
| R1 to R5 | `lib.rs:144-170` | Hold. `error.findings()` is what `FileCheck::findings()` returns for a file that fails (`pero-workflow/src/check.rs:45-50`) |
| G1 to G5 | The whole crate; `lib.rs:1-40` | Hold for the code of this crate; finding 5 for the wording. No slice by bytes, no index, no subtraction that can go below zero (`cut` truncates first); 30 000 generated workflows and the inputs of point 4 gave no panic |
| X1, X2 | `Cargo.toml`; the check | Hold: `cargo tree -p pero-preflight -e normal --depth 1` lists the crate and exactly `pero-config`, `pero-contracts`, `pero-workflow` |

The five things the developer recorded:

1. **The lock entry has four names.** Right. Section 11 says “the three edges”; X1 of the same specification asks for `tempfile` as a dev-dependency, and Cargo writes that edge into the lock file. The six lines are what `--locked` needs and nothing else. No finding against the code; the sentence of section 11 is one name short.
2. **`Q` is a copy.** P3: finding 2.
3. **`PermissionsExt`.** Within the rule, and I say so explicitly: `CLAUDE.md` keeps for the platform module what goes “beyond what `std` and Tokio offer”, `unsafe` and `cfg(target_os)`. `std::os::unix::fs::PermissionsExt::mode` is `std`; the crate has no `cfg` but `cfg(test)` and no `unsafe`; `pero-config` reads a mode the same way (`secrets.rs`, `sources.rs`). Linux and macOS compile the same lines, which the linter for `x86_64-unknown-linux-gnu` confirmed again after the sources were touched, and the three execute bits are `0o111` on both.
4. **The documentation does not name Tokio.** Fine: the crate does not depend on it, and T1 of the specification names the call for the callers.
5. **No memory of lookups within a call.** Allowed by section 15. The cost is in point 4.

### 3. Seeded faults

99 faults, one at a time, written into the product file in place by `target/cr1-220/seed/seed.py`; for each, the unit tests of the crate and the frozen target were built and run, and the file was written back with the bytes of the commit. 89 fail a test: 44 fail both kinds, 8 fail unit tests only, 37 fail frozen tests only. 10 pass every test. For each of the ten I checked in the build logs that both test binaries were compiled again with the fault in them.

The ten that pass, with the statement each breaks: faults 3 and 4 (K1 (2)), 19 (S4), 32 (P5 with P1), 44 (S1 (2)), 91 (5.2, `passed`), 92 (P1), 94 (P5, D14), 98 and 99 (5.1, `Q`). They are findings 2 and 3.

Gaps of the frozen tests, recorded here and not to be closed there: the ten above, and the eight that only a unit test catches: faults 60, 61 and 62 (`B` does not replace U+202A, U+2028, or U+0080 to U+009F: the frozen cases use U+202E, U+2066 and U+2069), 63 (`...` after exactly 300 characters), 68 (`J` after a folder that ends with `/`: the paths of case 99 still resolve with two slashes), 70 (a chain with two causes), 78 (a line feed before `(`), 96 (P6 (1) against P6 (2): the advice although an entry of `PATH` holds the file without an execute permission).

“Unit” is the number of unit tests that fail; “Frozen” lists the cases whose tests fail.

| # | Statement | The fault | Unit | Frozen | Result |
| --- | --- | --- | --- | --- | --- |
| 1 | K1 (3), D7 | In an extended notification list the default commands of the space stand first | - | 8, 12 | caught |
| 2 | K1 (replace) | The default commands count in the mode replace too | 1 | 9, 11, 19 | caught |
| 3 | K1 (2) | The entries of `always` stand before those of `on_failure` | - | - | **passes** |
| 4 | K1 (2) | The entries of `on_failure` stand before those of `on_success` | - | - | **passes** |
| 5 | K1 (3) | The index of a default command counts from 0 again, not in the joined list | 1 | 8, 12 | caught |
| 6 | K1 (4) | `notify_recovered` is extended by the default commands of `notify_failed` | 1 | 8, 10, 12, 13, 19, 20, 100 | caught |
| 7 | K2 | The list of commands is cut to 100 when the findings were cut | - | 116 | caught |
| 8 | K3, N2 | The secrets of a list command are not looked at | - | 8, 10, 14, 15, 19, 20, 100 | caught |
| 9 | K3, W1 | A list command is resolved without the source root | - | 8, 10, 13, 19 | caught |
| 10 | N1, V3 | A variable whose value is empty counts as missing | - | 6, 15, 16, 18, 21, 100 | caught |
| 11 | N2 | A secret that a command names twice gives one finding | - | 20 | caught |
| 12 | N3 (2) | The error of the names is reported also when no command names a secret | - | 17, 19 | caught |
| 13 | N3 (1), K1 | Only a step that names a secret makes the error a finding, not a list command | - | 19 | caught |
| 14 | N3, M3 | The message of N3 is the text of the error without its causes | - | 16, 18, 19 | caught |
| 15 | F2 | The findings of N1 stand before the finding of N3 | - | 16 | caught |
| 16 | F2 | The finding of N4 stands before those of N2 | 1 | 14, 81 | caught |
| 17 | W1, M5 | The message of W1 is the text of the error without its causes | - | 31 | caught |
| 18 | P1, D18 | A command whose folder is not found has its programs looked for under the first apps root | 1 | 7, 8, 10, 13, 19, 68, 100 | caught |
| 19 | S4 | S1 of `check.schema` is skipped when the working directory resolved to no folder | - | - | **passes** |
| 20 | P1, P7 | The probe is not looked at when `run` gave a finding | 1 | 65, 81 | caught |
| 21 | F2 | The finding of `probe` stands before that of `run` | 1 | 65, 81 | caught |
| 22 | P4 (2) | Every failed question about a word with a slash is M6 | - | 59, 64, 114 | caught |
| 23 | P4 (4), P5 (1) | Only the execute permission of the owner counts | - | 46 | caught |
| 24 | P4 (4), P5 (1) | All three execute permissions are needed | 1 | 46 | caught |
| 25 | D13, P4, P5 | A question about a program does not follow links | - | 45, 61 | caught |
| 26 | P4 (3) | Everything that is not a folder counts as a regular file | - | 62 | caught |
| 27 | P4 (3), P5 (2) | A folder with an execute permission counts as a program | 1 | 45, 49, 58, 60, 114 | caught |
| 28 | P4, 5.1 (rest) | The candidate of a word with a slash keeps the word as it is written | 2 | 7, 42, 54, 56, 57, 58 and 8 more | caught |
| 29 | P4 | A word that starts with a slash is looked for under the folder | - | 60 | caught |
| 30 | P5, D14 | The secret `PATH` also silences a word with a slash | - | 54 | caught |
| 31 | P5, D14 | A command that names the secret `PATH` gets the lookup all the same | 1 | 54 | caught |
| 32 | P5, P1 | The secret `PATH` silences the bare word of `run` and not that of `probe` | - | - | **passes** |
| 33 | P5 | An entry of `PATH` that is not absolute is not put under the folder | - | 50, 53 | caught |
| 34 | P5 | The empty entries of `PATH` are passed over | - | 50 | caught |
| 35 | P5 (2) | A file without an execute permission ends the search | - | 44 | caught |
| 36 | P5 (2) | A folder of the name in an entry of `PATH` ends the search with M7 | - | 45 | caught |
| 37 | P6 (1) | M8 names the last candidate without an execute permission, not the first | - | 44 | caught |
| 38 | P6 (2) | The advice is given also for a file without an execute permission | 1 | 49 | caught |
| 39 | P6 (2), M11 | The advice is never given | 1 | 49, 52, 114 | caught |
| 40 | G2, D3 | The question about a program opens the path | - | 46, 62 | caught |
| 41 | S1 (order) | An absolute path is judged before a control character | - | 76 | caught |
| 42 | S1 (order) | A `..` part is judged before an absolute path | - | 76 | caught |
| 43 | S1 (4) | Two dots anywhere in the text count as a `..` part | - | 75 | caught |
| 44 | S1 (2) | Only an ASCII control character is refused, not U+0080 to U+009F | - | - | **passes** |
| 45 | S1, S3, F2 | A fault of `check.file` hides what `check.schema` has | 1 | 73, 74, 75, 76, 81 | caught |
| 46 | S3 (3) | Everything that is not a folder counts as a schema file | - | 80 | caught |
| 47 | S3 (4) | A schema file that nobody may read is refused | - | 78 | caught |
| 48 | S3, 5.1 (rest) | The candidate of a schema keeps the text as it is written | - | 71 | caught |
| 49 | S3 (2) | Every failed question about a schema is M16 | - | 72, 114 | caught |
| 50 | D13, S3 | The question about a schema does not follow links | - | 79 | caught |
| 51 | G2, D3 | The question about a schema opens the path | - | 78, 80 | caught |
| 52 | F3 | The finding of the cut stands at the end | 1 | 83, 84, 116 | caught |
| 53 | F3 | The finding of the cut stands before the general findings | 1 | 84, 85 | caught |
| 54 | F3 | An answer of exactly 100 findings is cut | 1 | 82 | caught |
| 55 | F3 | 100 command findings are kept whatever the number of general ones | 1 | 84, 85 | caught |
| 56 | F3 | The general findings are not cut to 100 | 1 | 85 | caught |
| 57 | F4 | A message does not go through `B` | - | 86, 87, 88, 96, 114, 115 | caught |
| 58 | 5.1 (B), F4 | U+2066 to U+2069 are not replaced | 1 | 115 | caught |
| 59 | 5.1 (B), F4 | U+2069 is not replaced | 1 | 115 | caught |
| 60 | 5.1 (B), F4 | U+202A is not replaced | 1 | - | caught |
| 61 | 5.1 (B), F4 | U+2028 is not replaced | 1 | - | caught |
| 62 | 5.1 (B), F4 | Only ASCII control characters are replaced, not U+0080 to U+009F | 1 | - | caught |
| 63 | 5.1 (B) | A text of exactly 300 characters gets the three dots | 1 | - | caught |
| 64 | 5.1 (B) | A message is cut after 299 characters | 2 | 86, 114 | caught |
| 65 | 5.1 (Q) | `Q` cuts after 63 characters | 1 | 77, 114 | caught |
| 66 | 5.1 (Q) | `Q` cuts a form of exactly 64 characters | 1 | 77, 114 | caught |
| 67 | 5.1 (rest) | `rest` keeps the parts that are a dot | 3 | 7, 42, 54, 56, 57, 58 and 10 more | caught |
| 68 | 5.1 (J) | `J` writes a slash also after a folder that ends with one | 1 | - | caught |
| 69 | 5.1 (J) | `J` of an empty text is the folder and a slash | 1 | 58, 71 | caught |
| 70 | 5.1 (chain) | The chain stops after the first cause | 1 | - | caught |
| 71 | P2 | A line feed at the start of a text is not passed over | 1 | 37 | caught |
| 72 | P2 | Every white space at the start is passed over | 1 | 40 | caught |
| 73 | P2 | `+` is no plain character | 1 | 38 | caught |
| 74 | P2 | A colon is a plain character | 1 | 39 | caught |
| 75 | P2 | Every letter of Unicode is a plain character | 1 | 40 | caught |
| 76 | P3 (2) | A carriage return may follow the word | 1 | 40 | caught |
| 77 | P3 (2) | A semicolon may follow the word | 1 | 39 | caught |
| 78 | P3 (3) | Line feeds are passed over before the `(` too | 1 | - | caught |
| 79 | P3 (3) | A `(` after the word is not looked at | 1 | 39 | caught |
| 80 | P3 (4) | A word may start with `+` | 1 | 40 | caught |
| 81 | P3 (5) | Only a `..` at the start of the word is refused | 2 | 40 | caught |
| 82 | P3 (5) | A `..` part of the word is not refused | 2 | 40 | caught |
| 83 | 5.3 | The word `sleep` is not in the list | 2 | 41 | caught |
| 84 | 5.3 | A word is compared with the list without regard to case | 1 | 38 | caught |
| 85 | 5.3 | A word that starts with a shell word is no program word | 3 | 7, 38, 42, 54, 56, 57 and 9 more | caught |
| 86 | R2 | A file that fails layer 1 has the layers `file` and `environment` | 1 | 92, 93, 94 | caught |
| 87 | R4 | A file that passes has the probe layer too | - | 90, 95 | caught |
| 88 | R3 | The workflow is absent when layer 2 found something | 1 | 7, 91, 100, 117 | caught |
| 89 | R3 | The report of a file has no commands | 1 | 7, 90, 91 | caught |
| 90 | V1 | `of` takes the two notification lists the wrong way round | - | 3 | caught |
| 91 | 5.2 | `passed` is true when there is no command | - | - | **passes** |
| 92 | P1 | The probe is not looked at when `run` names no program | - | - | **passes** |
| 93 | N3 (1) | With the error of the names every named secret is reported as not defined too | - | 16, 18, 19 | caught |
| 94 | P5, D14 | A secret whose name only starts with `PATH` silences the lookup | - | - | **passes** |
| 95 | D14, G3 | The `PATH` of the daemon process is searched, not the setting | 2 | 4, 5, 8, 9, 10, 11 and 46 more | caught |
| 96 | P6 (1) | The advice is given although an entry of `PATH` holds the file without an execute permission | 1 | - | caught |
| 97 | S2 | `check.file` is looked for, and a folder at its place is a finding | - | 78 | caught |
| 98 | 5.1 (Q) | `Q` writes a character as `char::escape_default` does, not as the debug form of a text | - | - | **passes** |
| 99 | 5.1 (Q) | `Q` counts the bytes of a form, not its characters | - | - | **passes** |

After the last fault: `git status --porcelain` prints nothing, and `shasum -a 256 -c` of the four source files, the manifest and `Cargo.lock` against the sums taken before the first fault answers OK for all six; `git hash-object` of the five files of the crate equals the blobs of 53c804b. Then the unit tests (21 passed), the frozen target (105 passed), both linters and the format check ran once more on the restored tree.

### 4. The limits and the cost

A scratch program outside the workspace, `target/cr1-220/probe/`, with path dependencies on the four crates, in a release build. It checks for every answer: at most 101 findings; with 101, exactly one M19, about no single command, with only general findings before it and only command findings behind it; no M19 otherwise; one command in `commands` for every command of K1; every message at most 303 characters, ending with `...` when it has 303, and with none of the characters that `B` replaces; and two calls give equal answers. All of it held, without a panic, for:

- 5 000 steps with seven faults each (101 findings, 5 000 commands); 10 000 variables that the space does not have (the first 100, then M19); 99 general findings before 300 command findings (99, M19, one command finding);
- names of 64 characters for the space, a variable, a secret, a pool and a step: the longest `Display` text of a finding has 234 characters;
- a bare word of 100 000 letters, the same word under `./`, as an absolute path and before arguments, a word of 50 000 parts, 100 000 blanks before a word, a text of 1 000 000 line feeds: `Q` shows 64 characters, and the candidate that the system refuses as too long gives M9 with the cause whole and 303 characters;
- text that is not ASCII in the source root, the working directory, the paths of the result check and 2 000 apps roots: `é`, `日`, `😀`, `e` with a combining accent, U+202E, U+2066, U+0085 and U+0007, 400 to 500 of each, so that every cut falls inside a run of characters of two to four bytes. Every such message has exactly 303 characters and is cut between two characters; U+202E and U+2066 appear as U+FFFD in a path and as an escape inside `Q`;
- a `PATH` of 10 000 entries, of 10 001 empty entries, with a NUL, and one that is neither ASCII nor absolute; no apps root; an apps root with a NUL; `/` as apps root and as `PATH`;
- 30 000 generated workflows of one to three steps whose `run`, `probe`, `workdir`, `check.file` and `check.schema` are drawn from 56 pieces (plain words, `..`, `/`, blanks, line feeds, carriage returns, shell characters, shell words, letters that are not ASCII, control characters, the characters that `B` replaces), against environments with generated `PATH`, source roots and apps roots: 72 363 findings;
- `check_file` for a file of 200 steps with a working directory of 400 letters each: `refusal()` has 148 characters, under the 512 of R5.

One thing the long inputs show again, and it is not of this task: a message of M5 can lose its reason to the cut, because 134 writes the working directory or the path first (`cannot look at <a long path>...`). That is finding 1 of design review 2, on the backlog for `pero-config`.

The cost, release build, with the load of other sessions on the machine; least and median of seven calls, the first two rows in folders made for the run:

| What | Least | Median | Section 15 |
| --- | --- | --- | --- |
| 1 000 steps, a word of its own for `run` and for `probe`, `PATH` of 30 folders, no folder holds them (64 000 questions) | 105 ms | 107 to 109 ms | about 90 ms |
| The same, the last folder holds them (62 000 questions) | 102 ms | 104 ms | about 90 ms |
| 1 000 steps that share one program, `PATH` of two folders | 4.0 ms | 4.1 to 5.0 ms | about 3.5 ms, with a memory within the call |
| 100 files of 5 steps with a probe and a result check, layers 1 and 2 | 8.2 ms | 8.4 to 9.4 ms | about 8 ms |
| 1 000 steps with 60 missing secrets each | 11 ms | 12 to 13 ms | not stated |

That is about 1.6 microseconds for a question, against the 1.5 of the specification, on a machine that was busy. The numbers of questions are those of section 15, by reading: two for the working directory of a command, one for a word with a slash, one for every entry of `PATH` and one more when no entry holds a bare word, one for a schema. No run was judged by its time. The memory of a cut answer is finding 1.

### 5. Messages

- Every message is made in `finding` (`environment.rs:93-99`), which applies `B`; no other place builds a `CheckFinding`.
- The fixed text of every row starts with a lower-case letter and has no full stop at its end; I compared the nineteen texts with the table of F4, and the helper of the frozen tests holds the two rules, the bound and the replaced characters against every answer of all 105 tests.
- The offending value is named in every row that has one: the name of a variable, a secret or a pool; the program word and the path of a result check through `Q`; the candidate at the end.
- No value of a secret can reach a message, by the types: the function is given `Result<&BTreeSet<SecretName>, &SecretsError>`, and a step and a hook hold `SecretName`s. A name can stand in M2 and in M3. `SecretsError` and `SecretLineError` hold a space, a path, a line number, a mode, a name and an error of the system, and their documentation says that no variant holds a value or the text of a line (`pero-config/src/error.rs:405-416`, `:519-537`); the one limit that 132 documents there, a value on a line of its own that has the form of a name, is theirs and reaches M3 unchanged.
- No value of a variable can reach a message: of `environment.vars` and `environment.pools` only `contains_key` is called (`environment.rs:125`, `:148`), and frozen case 21 holds it.
- The cause in M9 and M18 is the `Display` text of the error of the system, and it passes `B` like everything else.

### 6. Code rules

No `unwrap`, `expect` or `panic` outside tests: the four `unwrap_or` are not panics, and the linter denies the three. No error type, as D6 decides, and no `Result` in a public signature. No printing and no log. No `cfg(target_os)` and no `unsafe`. No type of this crate is read from a file or a request, so there is no `serde` and nothing for `deny_unknown_fields`. Where a value has a base type the interface uses it: `SpaceName`, `VarName`, `PoolName`, `SecretName`, `ContentHash`, `StepKey`; paths are texts, as “Paths” decides. No clock, no time, no runtime, no global. The unit tests work in `tempfile::TempDir`s, start no process, use no network and wait for nothing. Messages follow “Errors”: lower case at the start, no full stop, the value named. The dependencies are the three of section 10 and `tempfile` for tests, each with `workspace = true`. `cargo doc` for the crate, private items included, gives no warning.

### 7. What ran

All in the task worktree, every command under a time limit, the output under `target/cr1-220/`.

| What | Result | Output |
| --- | --- | --- |
| `scripts/check.sh` on the clean tree at 53c804b, before anything else | Green, exit 0: 2 992 tests passed, 0 failed, 0 ignored, in 48 test binaries and 14 runs of documentation tests. `preflight_layers` 105 passed, the unit tests of `pero-preflight` 21 passed, `platform_open` 27 passed. The two “did not run” lines of the log are those of 134 on this volume | `check1.log` |
| The test binary of `preflight_layers`, five times in a row | 105 passed each time | `runs/seq1.log` to `seq5.log` |
| The same binary, four copies at once, three rounds | 105 passed in all twelve; no “did not run” line, so the cases 31, 47 and 64 ran | `runs/par*.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean, twice: on the tree as found, and after the seeds had touched the sources, when it checked `pero-preflight` again | `clippy-linux.log`, `final-clippy-linux.log` |
| `cargo tree -p pero-preflight -e normal --depth 1` (case 105) | The crate and exactly `pero-config`, `pero-contracts`, `pero-workflow` | `tree.log` |
| The command of case 102 | No line | |
| `git diff --exit-code 05a9446 HEAD -- tests/acceptance/` | Prints nothing. The development commit touches no file under `tests/acceptance/`; against main the branch changes there only `Cargo.toml` and `tests/preflight_layers/` | |
| 99 seeded faults | 89 caught, 10 pass (point 3) | `seed/` |
| The scratch program: bounds, 30 000 generated workflows, cost, memory | Point 4 and finding 1 | `probe-*.log` |
| On the restored tree: the unit tests, the frozen target, the linter for the host, `cargo fmt --all -- --check`, `cargo doc -p pero-preflight` | 21 passed; 105 passed; clean; clean; no warning | `final-*.log`, `doc.log` |
| `git merge-tree --write-tree origin/main HEAD` | Exit 0: main is still 18f3b9d and merges without a conflict | `merge-tree.log` |

Nothing was flaky: no test failed and passed on a rerun, `platform_open` passed, and the race of `pero_exe()` did not show. One small thing in `notes.md`, “Development 1”: it counts 77 test binaries, and the developer's own log has 62 runs (48 binaries and 14 runs of documentation tests) with the same 2 992 tests. The developer's other numbers agree with mine.

## What did not run

- Anything on Linux, except the linter for its target. I walked the code for it by reading: the questions, the kinds of error (`NotFound` against the others) and the mode bits are the same on both systems.
- The permission cases 31, 47 and 64 as the user id 0, and the code on a network volume or on a mount that does not answer.
- A trace of the system calls of a check: the tools for it need root on macOS. That nothing is opened rests on the search and the reading of point 1 and on the faults 40 and 51.
- `scripts/check.sh` a second time after the seeds: the sources are the committed bytes by checksum, and the tests of the crate, the frozen target and the linters ran again on them.
- No workflow command, no wrapper and no `pero` was started by anything I ran beyond what `scripts/check.sh` starts; no signal was sent; nothing ran as root.

## Leftovers

Nothing in the source tree: `git status --porcelain` is empty apart from this file. Under `target/cr1-220/` of the task worktree, ignored by git, 48 MB in about 6 500 files: the logs named above; `seed/` with the driver, its results and two build logs and two run logs for each fault; `probe/` with the sources of the scratch program and its lock file; `probe-tmp/` with the folders and the about 6 000 one-byte files that the cost runs made as programs of a `PATH`. The build output of the scratch program was cleared with `cargo clean --target-dir` (126 MiB). All of it goes with `cargo clean` or with the worktree. No process is left: `pgrep -fl "cr1probe220|preflight_layers-|pero_preflight-|mkfifo"` shows none.
