Verdict: approved

# Code review 1 of 134-config-sources

Reviewed: the development commit 157bc46 on top of the freeze commit b16e4e9a287d9c1c02430cf20e66246c83250303, as `git diff origin/main...HEAD` (20 files, 6 465 lines added and 2 removed; the code is `crates/pero-config/src/sources.rs`, `crates/pero-config/src/workdir.rs` and 20 lines of `crates/pero-config/src/lib.rs`). The branch point is main ba6a6c4. Machine: macOS 27.3.1 on arm64, an APFS volume that ignores case, an ordinary user (id 502). Nothing was run on Linux.

In short: the code does what the specification says, statement by statement. It writes nothing, removes nothing and opens nothing during a scan; the one open is in `WorkflowFile::read`, behind a question about the path, and what stays open there is the window that D19 names. My own reference implementation agrees with the scan on 3 000 generated trees and with the lookup on 40 000 calls, 60 000 texts found no way out of a root without a link, and 300 000 random names agree with a plain reading of F1, F2 and S6. The check is green and the freeze holds. Of 72 seeded faults, five pass every test; each of the five is a small hole in the tests and none lets through something that harms a workflow, so they are P3. No P0, P1 or P2 finding is open.

During the review main moved from ba6a6c4 to 2ffd336 (154-api-stub, which changes `Cargo.lock` and `docs/open-questions.md`). Everything below was run on the branch as it is, on top of ba6a6c4. `git merge-tree --write-tree origin/main HEAD` exits 0, so no conflict is expected; updating the branch and running the check again belongs to the publishing step.

## Findings

No P0, no P1 and no P2 finding.

### P3

1. **P3. No test tells the change date of a stamp from its modification date.** `crates/pero-config/src/sources.rs:214-215` (the code), `:959-978` (`a_stamp_holds_what_the_system_says_about_the_file`) and `:923` (`every_part_of_a_stamp_decides_its_equality`, which builds its stamps in the test); specification T1 (“its modification date and its change date”), gap 6 of the acceptance tests in `notes.md`. A stamp whose change date is filled from the modification date (mutant M11) passes all 72 unit tests and all 60 frozen tests: the test at `:959` compares with the answer of the system for a file that was just made, and there the two dates are equal. Such a stamp is a stamp without the change date, which is the fault gap 6 names; the test catches it only when the field is left at zero (M10). The effect of that fault would be small, because T4 promises a caller nothing that rests on the change date alone and the reload reads the bytes of every file. Closed by one step in the test at `:959`: set the modification date of the file to a fixed moment with `set_modified` before the scan, so that the two dates differ.
2. **P3. No test holds that `same_as` compares the path of a fault, nor the roots of the sources.** `crates/pero-config/src/sources.rs:365-374`, the tests at `:882-902`; specification R3 (“the same variant and the same `path()`”, “`a.sources() == b.sources()`”). A `same_as` that compares the variants of the faults and not their paths (M43), and one that compares the number of the sources and not their roots (X22), pass every test. Frozen case 32 catches a missing fault and a missing source (M40, M41), not a moved one. The effect would be a reload that the periodic check does not start although a fault moved to another entry or an empty source was replaced by another; no file is involved in either, since a file that comes or goes changes `files()`. Closed by two assertions in the test at `:882`: two scans built with one fault each, of one variant at two paths, are not the same; two scans with one source each, of two roots, are not the same.
3. **P3. No test holds the upper control characters in the name of a workflow file.** `crates/pero-config/src/sources.rs:599` (the code, which is right: `char::is_control`), `:795` (the only row of the unit test, a line feed), frozen case 25 (a line feed); specification section 2 (“U+0000 to U+001F and U+007F to U+009F”), F2 step 2, D16. A check that sees only what lies below U+0020 (X10) passes every test, and a file named `a<U+0085>b.yaml` or `a<DEL>.yaml` would then be a workflow file whose path goes into records and logs. The same fault in the name of a source is caught by the row with U+0085 at `:808` (X10b), and in a working directory by frozen case 43 (W18). Closed by one row beside `:795` with U+007F or U+0085.
4. **P3. No test counts a hidden entry of the space folder.** `crates/pero-config/src/sources.rs:484-488`; specification N1 (“Every entry that a listing of the scan returns is counted, whatever its name and kind”). A count that is taken after the hidden names are passed over (X31) passes every test; the same fault in a workflows folder is caught (M30, frozen case 29 and a unit test), and entries of the space folder that are not counted at all are caught by frozen case 30 (M31). Closed by a call of `scan_within` with a small limit on a space folder of dot files.
5. **P3. The unit tests alone miss 24 seeded faults that the frozen tests catch.** `crates/pero-config/src/sources.rs:679-1194`, `crates/pero-config/src/workdir.rs:258-342`; role rule “Unit tests cover the logic”. They are marked in the table under “Mutation pass”. The lookup is the thinnest: none of its five unit tests asks the file system, so L2 for a name that starts with a dot, L4, L6, L7, L8 and L12 rest on the frozen cases 43 to 57 alone (W04 to W08, W11, W15, W17, W18, X39). In the scan it is S1, S3 and S6 steps 3 and 4 (M15, M16, M18, M20), F2 steps 3 and 4 and F3 (M22, M26, M27, X27), the count of the space folder (M31), three parts of R3 (M40, M41, M42), the question before the open (M44) and the stamp of a link (M50). The cases of kind U ask for the names and the paths only, and the eight gaps each have their test, so this is for the backlog.
6. **P3. The unit test with real names that are not UTF-8 cannot fail where it must run.** `crates/pero-config/src/sources.rs:833-878`; `notes.md`, “Development, iteration 1” (“when the file system refuses it, the test writes one line … and passes”). It writes its line directly to `std::io::stderr()`, as asked, and then passes on every system, Linux included; frozen case 26 fails on Linux when the name is refused (`files.rs:194-202`), because it can ask `pero-platform`. The crate cannot: W3 keeps its manifest unchanged and its tree free of `pero-platform`, so this is not the developer's to close inside this task. What the test would show is held without it by case 61 (pure, runs everywhere), by the order test at `:882`, and by frozen case 26 on Linux. The test has not run on any system yet; I walked it for Linux by reading and expect it to pass (see “Linux”).
7. **P3. The second assumption of the developer is not marked for the person, and the sentence the person reads says the opposite.** `docs/open-questions.md:552` against `:525` (A5: “A link that leads nowhere or in a circle is a fault of its entry”); specification D9, A5 against S6 step 3; design review 1, finding 2. The code follows the numbered statement and test case 19 (d) as written (“`S/d` gives none”), and the frozen case 19 leaves that folder out on purpose, so nothing contradicts a statement that a test holds. But the decision is the one that removes the workflows of one source of several when its `pero` link breaks, while the same link as the `pero` of the space folder keeps them (`sources.rs:1156-1177` shows both). That is a choice for the person, and the entry should start with “For the person” and say that A5 does not hold for this case.
8. **P3. The documentation of `read` says that only a process that can write into the workflows folder can make the call wait.** `crates/pero-config/src/sources.rs:256-260`; specification D19, G4; design review 1, finding 8. That holds for the first of the two cases it names, the swap to a named pipe. The second, “a file on a mount that hangs”, needs no such process: a network volume that stops answering does it alone, and it makes the questions of the scan and of the lookup wait as well. One clause closes it.

What closes 1 to 4 and 8: lines in the unit tests and in one comment, which the developer owns. They do not block; the main session can give them to the backlog as one task.

Two things I saw that are no findings. The third assumption (`docs/open-questions.md:553`) records as an assumption what N1 and the frozen cases 29 and 30 decide; the mutant that reads it the other way (M32) fails both. And a listing that returned one name twice would give two files with one path; the specification is silent, no file system here did it, and the reload of 016 rejects two files that name one workflow.

## The twelve points

1. **System calls: the scan opens nothing and cannot wait on a pipe or a device.** Every call of the product code on the file system, with its line:

   | Where | Call | What it can wait for |
   | --- | --- | --- |
   | `sources.rs:404`, `:433`, `:491`, `:505`, `:550` | `fs::metadata` (`stat`, links followed) on the space folder, its `pero`, an entry, the `pero` of an entry, a candidate | Only the file system itself: a mount that does not answer. A named pipe, a device and a link loop answer at once |
   | `sources.rs:482`, `:537` | `fs::read_dir` (`opendir`, `readdir`, `closedir`) on the space folder and on each workflows folder | The same. On a pipe or a device `opendir` fails at once with “not a directory”. A huge folder ends at entry 10 001 |
   | `sources.rs:275` | `fs::metadata` in `read` | The same |
   | `sources.rs:279` | `fs::File::open`, read only | A named pipe that took the place of the file after line 275 (the window of D19), and a mount that does not answer |
   | `sources.rs:280`, `:288-290` | `fstat` and reads of the opened file, at most `max_bytes + 1` bytes | A regular file whose read waits |
   | `workdir.rs:174`, `:192` | `fs::metadata` on the candidate of each root that is reached, and on `<found>/.` | As the first row |

   Counted with an interposing library on a real scan: `lstat` 0, `open` 0, `readlink` 0, `realpath` 0, `access` 0, no call that changes anything. Probed under an alarm, none of which fired: a workflows folder that holds a named pipe, links to `/dev/zero`, `/dev/null` and `/dev/tty`, two link loops, a link to a pipe and two links out of the folder returns at once with 3 files and 8 faults (`NotAFile` for the pipe and the devices, `Read` for the loops); a `pero` that is a pipe is passed over; `scan_space` of a pipe and of `/dev/zero` is `NotAFolder`. A file of the scan whose path then became a pipe, a link to `/dev/zero`, a folder or a link to a terminal is `NotAFile` from `read` without an open (frozen case 42 holds it: mutant M44 ran into the watchdog of that case). A sparse file of 8 GiB is refused as `TooLarge` after 18 microseconds and no read.
2. **Never an empty result where the scan could not see: sound, within what the design accepts.** Every failure on the way, by reading and by the generated trees: the space folder missing, not a folder or not answering is `ScanError` (`:404-422`); a question about its `pero` that fails otherwise than “nothing is there” is `ScanError::Read` (`:439`); a listing of the space folder that fails at its start or at an entry is `ScanError::Read` (`:482-483`); an entry or its `pero` that cannot be asked about is a fault at that path (`:494-500`, `:509-515`); a listing of a workflows folder that fails at its start or at an entry gives one fault at `<root>/pero` and drops what it had collected, because the files go into vectors of their own first (`:534-575`); a candidate that cannot be asked about is a fault (`:557`). The only empty answers without a fault are those of design review 1, findings 1 and 2: a folder that exists and holds no source, a subfolder without a `pero` folder, and the `pero` link of a subfolder that leads nowhere (finding 7 above). `hides(path)` is R2 exactly (`:351-356`): a fault at a file hides that path and texts below it, not `x.yaml.bak` beside it; a fault at `<root>/pero` hides every file of that source and not the root; a fault at an entry of the space folder hides everything below the entry; a path outside the space, and another text for the same file (two `/`, a `.`, another link), is not hidden. One observation: the path of a `NotUtf8` fault holds U+FFFD and can equal the path of a real entry whose name holds that character; the code never asks the system with such a text (`:490`, `:502-504` use the real name), so the only effect is `hides` true for that entry, which is the safe side, on Linux only.
3. **The limit: as N1 says.** `Counter::one_more` runs for every listed entry before its name is looked at (`:484`, `:539`); in the case of S1 the space folder is not listed and not counted. Run on the one large tree: 10 000 entries in one `pero` pass; the same folder as one source of several is 10 001 with the entry of the space folder and gives `TooManyEntries` with the folder as given. Passing the limit inside a workflows folder fails the whole call; that is N1 and the frozen cases 29 and 30, not a reading. A large folder beside the sources is one entry and is never listed, however much it holds; it fails the space only when it holds a `pero` folder with that many entries, which makes it a source by A1. More than 10 000 entries directly in a space folder of several sources fail it too, whatever they are; that is the case D15 wants.
4. **Order, equality and cost: sound.** The three lists are sorted by bytes, the faults with the variant as the second key (`:319-322`). On the 3 000 trees two and three scans of an unchanged folder were the same in both directions, also after reads; 3 000 rounds of fault lists in shuffled orders gave one order, so the flapping of design review 1, finding 11, is gone. `same_as` turned false after one byte more, a modification date moved by a second and by a nanosecond, a replacement by rename with the same size and date, a change of the mode, a second name, a rename, one fault more and one source more; it stayed true after a read, after the access date alone was set, after entries that are passed over came and went, and when a fault had another cause at the same path. Cost, counted: one source with 100 workflow files, 20 other entries and 30 folders beside `pero` is 102 `stat` calls and one listing, nothing else; ten sources are 57 `stat` calls and 11 listings; an entry that is no candidate gets no call. `same_as` and `hides` make no call. Measured in a release build: 100 files 0.19 ms a scan and 0.5 microseconds a `same_as`; 10 000 files 14.9 ms and 0.12 ms. A `WorkflowFile` is 104 bytes and a `FileStamp` 56.
5. **`FileStamp`: `std` only.** `std::os::unix::fs::MetadataExt` (`:12`), no `cfg`, and the linter for `x86_64-unknown-linux-gnu` passes, so both targets compile the same lines; `secrets.rs` already imports from `std::os::unix` in the same way. The texts `unsafe_code` and `target_os` are nowhere under `crates/pero-config/src`, and the frozen cases of 010, 130 and 132 that look for them pass. Seconds are `i64`, so a date before 1970 and one in 2100 are values like any other (frozen case 38 ran whole); nanoseconds are kept (1 ns survived on this volume); the type derives equality and a hash and nothing that orders.
6. **`read`: sound.** The four steps of B2 in their order (`:275-293`). The size comes from the opened file, and the read goes through `take(bound + 1)` with a saturating addition into an empty vector, so nothing is allocated from a size that a file claims. A file that grew while 1 289 reads ran never gave more than the bound: 267 answers within it, 1 022 `TooLarge`. A file that shrank is read by its size now (gap 1). `max_bytes` of 0 gives the empty file and refuses one byte; `usize::MAX` gives the bytes on disk. Errors: gone or a loop is `Read`; a folder, a pipe, a device or a link to one is `NotAFile`; a file without permission is `Read` with the kind of the system; more than the bound is `TooLarge { limit: max_bytes }`.
7. **`resolve_workdir`: agrees with the concept and with L1 to L12.** The text rules come first and in the order of L1: empty, control character, absolute, a `..` component in any position (`a/../b`, `a/..`, `./..`); `..a`, `a..` and `...` are plain names. `.` and `./` give the source root; `./x`, `.//x`, `./x/` and `./x/.` give `<source>/x`; a name that starts with a dot without the `/` is relative to the apps roots. `None` gives the first apps root that is there. The roots are tried in their order, only “nothing is there” moves on, something that is no folder is `NotAFolder`, a folder that cannot be entered is `CannotEnter` (the question goes to `<path>/.`), a source lookup without a source root is `NoSourceRoot`, and the first root of the lookup that is not absolute is `RootNotAbsolute`, before any question. The returned text is the root without the `/` at its end, a `/` and the cleaned rest: never resolved, no two `/`, no `/` at the end, no `.` component. 40 000 generated calls agree with my reference; 60 000 texts with fullwidth dots, zero-width characters, `%2e%2e`, backslashes and the like, in a tree without links, found 2 312 folders, every one inside its root.
8. **Names: sound.** A name that is not UTF-8 never becomes a `String` except through the lossy text of a fault path, and never names a source or a file; the questions about such an entry use its real name. 300 000 random byte names (invalid UTF-8, C0, DEL, C1, endings in every case) agree with a plain reading of F1, F2 and S6. The paths are the names of the listing byte for byte: a composed and a decomposed name stay as they were made, and nothing is normalised or folded. This volume takes a name in the other Unicode form and in other case for the same file, and refuses a second file that differs by case only; the scan then keeps the text it was given.
9. **The unit tests.** Case 61 (`sources.rs:748`) and case 62 (`sources.rs:817`, `workdir.rs:264`) are present and test what the cases say. Each of the eight gap tests fails for its fault (table below: M01 to M10, M12 to M14), with finding 1 as the one variant that slips through. The test with real names is finding 6. No unit test sleeps, reads the clock or starts a process; six runs left no temporary folder behind; the tests that take permissions away give them back before their assertions.
10. **Errors: sound.** The 33 messages of the list in `test-cases.md` are those of the four enums, word for word, and the frozen cases 3 to 6 compare them. Lower case, no full stop, one line through `one_line`, the failing value in the fields as given, the cause as `#[source]`, no `#[non_exhaustive]`, no `String` as an error. Nothing secret passes through this code, and no byte of a workflow file reaches an error.
11. **Nothing else changed.** The `pub use` lines of `lib.rs` only gained the names of sections 5.2 and 5.3; no module is public. No manifest and no lock file is in the diff, and the tree of `pero-config` names none of `tokio`, `pero-platform`, `pero-workflow`, `log` and `clap`. No print macro, no `cfg` besides `cfg(test)`, no `unsafe`. The compiler finds no public item without a documentation comment (`-W missing-docs`: 0 warnings), and `cargo doc` with warnings denied passes.
12. **The four assumptions.** The first (faults with one path in the order of the variants) is the simplest decision, contradicts nothing and needs no person; two `Read` faults at one path still stand in the order of the listing, which `same_as` cannot tell apart. The second is finding 7: sound as a reading, and a question for the person. The third is not an assumption: N1 and two frozen cases decide it. The fourth (the access date is not in a stamp, and where setting it moves the change date the stamp moves) follows T1 and T2 and needs no person.

### The cases of kind R, each by reading

| Case | Result |
| --- | --- |
| 68 | Holds. `fs::metadata` and `fs::read_dir` only; no `canonicalize`, `symlink_metadata` or open; the space folder is listed at most once and each workflows folder once, with no recursion; a listing that fails at an entry is the error of S4 (`:483`) or the one fault of F3 (`:538`, `:569-575`) |
| 69 | Holds. The question, the open, the question to the opened file, the bounded read (`:275-293`); `saturating_add`; `Vec::new()` |
| 70 | Holds. L1 (`workdir.rs:210-230`) and L4 (`:148-167`) before any question; one `fs::metadata` for each root reached and one more for the folder found; only `NotFound` moves on; the returned text is the candidate |
| 71 | Holds. No `static`, no cache, no clock, environment, user or current directory; nothing `async`, no thread, no Tokio, `log` or print; a stamp holds the five things of T1 in seven numbers |
| 72 | Holds. No `unwrap`, `expect`, `panic!` or indexing outside the tests; every test works in a folder it made |
| 73 | Holds. See point 11 |

## Mutation pass

72 faults, one at a time, in the committed code; after each one the unit tests of `pero-config` (72) and the frozen target `config_sources` (60) ran, and the file was put back with `git checkout --`. Caught by both: 22. By the unit tests alone: 17. By the frozen tests alone: 24 (finding 5). By none: 9, of which five are the holes of findings 1 to 4, three cannot be seen without a race or are the same in their results (M45, M46, M47; case 69 holds them by reading), and one is an equivalent mutant (Y01).

| Id | Seeded fault | Unit tests | Frozen cases |
| --- | --- | --- | --- |
| M01 | gap 1: the read also judges the size by the kept stamp | fails: 1 | pass |
| M02 | gap 2: `TooManyEntries` holds the stem, not the text as given | fails: 1 | pass |
| M03 | gap 2: `Missing` holds the stem, not the text as given | fails: 1 | fails: 08 |
| M04 | gap 2: `Read` of a failed listing holds the stem | fails: 1 | pass |
| M05 | gap 3: an entry of a workflows folder that is no candidate is asked about | fails: 1 | pass |
| M06 | gap 4: a hidden entry of a workflows folder is asked about | fails: 1 | pass |
| M07 | gap 4: a hidden entry of the space folder is asked about | fails: 1 | pass |
| M08 | gap 5: a stamp without the device | fails: 1 | pass |
| M09 | gap 5: a stamp without the file number | fails: 1 | pass |
| M10 | gap 6: a stamp without the change date | fails: 1 | pass |
| M11 | gap 6: the change date of a stamp is its modification date | pass | pass (finding 1) |
| M12 | gap 7: the access date is in a stamp | fails: 2 | pass |
| M13 | gap 8: the modification date cut to whole seconds | fails: 2 | pass |
| M14 | gap 8: the change date cut to whole seconds | fails: 1 | pass |
| M14b | the modification date of a stamp is its change date | fails: 1 | pass |
| M14c | a stamp holds the mode in the place of the change date fraction | fails: 1 | pass |
| M15 | S1: anything named `pero` makes the space folder the one source | pass | fails: 16 |
| M16 | S3: a failed question about the own `pero` lists the space folder | pass | fails: 19, 20 |
| M17 | S6.1: an entry that cannot be asked about is passed over | fails: 1 | fails: 19, 31, 32, 60 |
| M18 | S6.3: a `pero` that cannot be asked about is passed over | pass | fails: 19, 21 |
| M19 | S6.3: a subfolder without `pero` is a fault | fails: 1 | fails: 15, 25, 32, 58, 60 |
| M20 | S6: the name of an entry is judged before the questions | pass | fails: 25 |
| M22 | F3: a workflows folder that cannot be listed fails the scan | pass | fails: 21 |
| M24 | F1: the ending is compared with regard to case | fails: 1 | fails: 22, 59 |
| M26 | F2.4: a candidate that is no regular file is passed over | pass | fails: 23, 24, 31, 32 |
| M27 | F2.3: a candidate that cannot be asked about is passed over | pass | fails: 21, 24, 32 |
| M29 | N1: the limit itself is refused | fails: 1 | fails: 29, 30 |
| M30 | N1: hidden entries of a workflows folder do not count | fails: 1 | fails: 29 |
| M31 | N1: the entries of the space folder do not count | pass | fails: 30 |
| M32 | N1 against F3: over the limit inside a workflows folder is a fault of the source | fails: 1 | fails: 29, 30 |
| M33 | R1: the files are not sorted | fails: 1 | fails: 7 cases |
| M34 | R1: the sources are not sorted | fails: 1 | fails: 15, 17, 18, 21, 60 |
| M35 | design review finding 11: faults with one path keep the order of the listing | fails: 1 | pass |
| M35b | R1: the faults are not sorted | fails: 1 | fails: 21, 23, 24, 31, 32 |
| M36 | R2: `hides` is true for every text that starts with the path of a fault | fails: 1 | fails: 31 |
| M37 | R2: `hides` is true for the path of a fault alone | fails: 2 | fails: 6 cases |
| M39 | R3: `same_as` does not compare the variant of a fault | fails: 1 | fails: 32 |
| M40 | R3: `same_as` does not compare the number of faults | pass | fails: 32 |
| M41 | R3: `same_as` does not compare the sources | pass | fails: 32 |
| M42 | R3: `same_as` compares the paths of the files and not their stamps | pass | fails: 35 |
| M43 | R3: `same_as` does not compare the paths of the faults | pass | pass (finding 2) |
| M44 | B2.1: the read opens without asking what the path names | pass | fails: 42, by its watchdog |
| M45 | B2.3: the read does not ask the opened file what it is | pass | pass (needs a race) |
| M46 | B2.3: the read does not look at the size of the opened file before it reads | pass | pass (same results) |
| M47 | B2.4: the read is bounded by `max_bytes` and not by one more | pass | pass (needs a file that grows) |
| M49 | B4: the bound plus one overflows | fails: 1 | fails: 39 |
| M50 | T1: the stamp is that of the link and not of the file it leads to | pass | fails: 24 |
| M51 | C3: the listing and the paths use a resolved space folder | fails: 3 | fails: 33 cases |
| W01 | L1: an absolute path is refused before a control character | fails: 1 | fails: 43 |
| W02 | L1: two dots anywhere are refused | fails: 1 | fails: 46 |
| W03 | L2: a dot alone is relative to the apps root | fails: 1 | fails: 51, 52 |
| W04 | L2: a name that starts with a dot is relative to the source | pass | fails: 46, 51 |
| W05 | L6: every failure of the system moves on to the next root | pass | fails: 50, 55, 57 |
| W06 | L6: something that is no folder moves on to the next root | pass | fails: 49, 50, 55 |
| W07 | L6.4: the folder is not asked whether it can be entered | pass | fails: 57 |
| W08 | L4: the apps roots are checked also when they are not used | pass | fails: 53 |
| W09 | L3: the dot parts stay in the rest | fails: 1 | fails: 48, 51, 53, 55, 60 |
| W10 | L5: the root keeps the slashes at its end | fails: 1 | fails: 51, 54 |
| W11 | L12: the field `workdir` holds the cleaned text | pass | fails: 48, 51 |
| W14 | L5: the candidate of a root of slashes alone is empty | fails: 1 | pass |
| W15 | L4: the last root that is not absolute is named | pass | fails: 53 |
| W16 | L4: without a source root the apps roots are searched | fails: 1 | fails: 52, 60 |
| W17 | L8: the returned path is resolved | pass | fails: 9 cases |
| W18 | L1: a control character above U+001F in a working directory is not seen | pass | fails: 43 |
| X10 | F2.2: a control character above U+001F in the name of a workflow file is not seen | pass | pass (finding 3) |
| X10b | S6.5: a control character above U+001F in the name of a source is not seen | fails: 1 | pass |
| X22 | R3: `same_as` compares the number of the sources and not their roots | pass | pass (finding 2) |
| X27 | F2.4: a candidate is a workflow file unless it is a folder | pass | fails: 23 |
| X31 | N1: hidden entries of the space folder do not count | pass | pass (finding 4) |
| X38 | T1: the size of a stamp is taken from the blocks of the file | fails: 2 | fails: 8 cases |
| X39 | L7: `NotFound` names the last candidate alone | pass | fails: 6 cases |
| Y01 | L1: the `..` rule is applied to the cleaned rest and not to the text | pass | pass (equivalent) |

## Runs

| What | Result |
| --- | --- |
| `scripts/check.sh` | exit 0, “all checks passed”; 2 114 tests passed, 0 failed, 0 ignored (`config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `skeleton` 43, unit tests of `pero-config` 72). Two lines “did not run” on standard error: frozen case 26 and the unit test with real names, both because this volume refuses a name that is not UTF-8 (error 92) |
| The unit tests and the frozen target, six times each, from the built binaries under an alarm | 72 of 72 and 60 of 60 every time; no process and no temporary folder left |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo doc -p pero-config --no-deps --document-private-items` with warnings denied; `cargo rustc -p pero-config --lib -- -W missing-docs` | exit 0, no warning |
| `cargo tree --locked -p pero-config -e normal` | none of `tokio`, `pero-platform`, `pero-workflow`, `log`, `clap` |
| The freeze: `git diff --exit-code b16e4e9 HEAD -- tests/acceptance/tests/config_sources`; the files under `tests/acceptance/` in the diff; W2 and W3 against the branch point ba6a6c4 | exit 0; exactly the 12 files; exit 0 |
| Differential scan: 3 000 generated trees with folders, files, links that lead nowhere, in a circle and out of the folder, links to `/dev/zero` and `/dev/null`, named pipes, modes 000 and 0400, control characters, hidden names; the folder given with `/`, `//`, through a link and with `..` | equal to my reference in every tree: 2 793 `Ok`, 207 `ScanError::Read`; 2 659 sources, 1 554 files, 4 619 faults |
| Differential lookup: 40 000 calls; 60 000 texts in a tree without links | all equal; nothing found outside a root |
| Names: 300 000 random byte names against a plain reading of F1, F2, S6; 3 000 rounds of shuffled fault lists (a test module added for the run and removed with `git checkout --`) | all equal; one order |
| Probes under an alarm for pipes, devices, loops, a growing file, a sparse file of 8 GiB; call counts with an interposing library; the one large tree of 10 000 files | see points 1, 3, 4 and 6; no alarm fired |
| 72 seeded faults | see “Mutation pass”; the tree was clean after each |

## Linux

Nothing ran on Linux: the Docker daemon is not running on this machine and I did not start it. The linter for the Linux target passes, so the code compiles there. By reading, for Linux: the unit test with real names (`sources.rs:847`) gives one source, one file and three `NotUtf8` faults in the order it asserts, and `same_as` holds; the access date test (`:1016`) passes on either of its branches, whether the change date moved or stayed within one tick of the kernel's clock; the test of the millisecond (`:983`) passes on a volume that keeps nanoseconds; the frozen cases 10, 20, 21, 25 to 27, 32 to 38, 55 to 57 and 59 hold. The first real run is the check of the pull request.

## Not run

- Anything on Linux: frozen case 26, the unit test with real names that are not UTF-8, the Linux branch of the access date test.
- The user id 0; a volume that keeps case; a volume without a change date or without milliseconds; a network mount; a mount that hangs.
- A listing that fails at an entry (S4, F3): by reading only.
- The folder `/` as a space folder: by the unit test of case 62 and by reading only; I did not scan the root of this machine.

## Left behind

No `rm` was run and nothing was deleted in another way. No process was signalled, and none of mine is left (`pgrep` shows nothing for this worktree). `git status --porcelain` and `git diff` were empty before this file was written; every seeded fault was put back with `git checkout --`.

Scratch, all outside the source tree:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/cr1-134/` (210 MB, ignored by git; `cargo clean` in the worktree takes it):
  - `probe/`: the scratch package with my reference implementation, the probes, the call counter and its interposing library in C;
  - `probe-target/` (110 MB) and `doc-target/` (82 MB): build output of the probes and of the documentation;
  - `big/`: the one large tree, `space/pero/` with 10 000 empty files, and three small folders of links (`multi`, `beside`, `beside2`);
  - `mutate.pl`: the driver of the mutation pass;
  - `logs/`: the output of every run named above, with `mutants/` (433 files) and its `summary.txt`;
  - `check.log`, `check.exit`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/fifo-probe/`: a named pipe `p` and a link `lp` to it, from the probe of `opendir`. Nothing waits on the pipe. It can only be removed with `rm`.
