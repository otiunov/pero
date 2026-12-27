Verdict: changes requested

# 015-contracts-log: design review 1

Reviewed: `spec.md` and `test-cases.md` at commit b43436e, and the section `## 015-contracts-log` of `docs/open-questions.md`, against `docs/concept.md`, `docs/later.md` and `CLAUDE.md`.

Findings: P0 none, P1 none, P2 two (findings 1 and 2), P3 five (findings 3 to 7).

The format itself holds: the position, the header, the note and the map were checked against the designer's throwaway implementation and against a simulation written for this review (see “How this was checked”), and nothing in them has to change. Both P2 findings are about rules that the writer of a file must keep and that the specification gives only as advice. Each is resolved by one statement in section 6 and one entry in the assumptions; no type, no function and no test case changes.

## Findings

### 1. P2: how a log file changes over time is advice, not part of the contract

- Specification: statements F4, F5 and F6; decisions L4 and L11; assumptions A2 and A10; section 10, the notes for 112 (“Open the file once per request…”) and for 121 (“Dropping the middle: write a new file next to the log… then rename it over the log”), which that section calls “advice from this design, not part of the contract”.
- Concept and rules: concept “State files” (“Writes always go through a temporary file and a rename. A half-written file never exists”), “Logs” (the cap, the dropped middle); `CLAUDE.md`, “Design rules” (“Every state file has exactly one writer… Writes go through a temporary file and a rename. No locks”) and “Source of truth” (an undefined point is recorded, not decided silently).

The reading of section 5.9 is right only if every file that a reader opens is one version of the log: bytes that are in a file never change, a file grows only by appended entries, and a drop of the middle replaces the file in one step. These three rules are written nowhere but in the notes of section 10. F5 and F6 describe a file at rest, so a writer that shortens the file in place keeps both, and a reader that works at that moment gets a header, a note and offsets that do not agree: wrong entries under wrong positions, with no error. The reviewer of 121 has only F6 to hold that task to.

The same gap is in the record. The specification appends to the log in place, which the rule “writes go through a temporary file and a rename” does not allow for a state file. L4 says that a log is not a state file, but only as the reason for text in place of JSON; no assumption says that the rule is knowingly not applied to appends, why, and what replaces “a half-written file never exists”.

Resolved by:

- a statement in section 6, next to F6, with the rules of the writer over time: the header is written in the first write; after that the file changes only by appended bytes, or by being replaced as a whole, through a new file and a rename, by a file that keeps F5 and F6; no byte that is in a file is ever changed or removed in place. With it, the sentence for 112 (“a handle keeps showing one version of the file”) follows from a statement;
- an assumption in section 11 and in `docs/open-questions.md`: a log is not one of the state files of the concept's table; it has one writer and no locks, as they have; an append does not go through a temporary file and a rename, because a file of up to the cap cannot be written again for every line; F4 stands in for “a half-written file never exists”; the drop of the middle is the one write that does follow the rule.

### 2. P2: nothing in the contract keeps a secret from being split between two entries

- Specification: decision L8 and assumption A5 (the entry limit and `+`); decision L15; the comment of `LogLine::text` in section 5.5 (“after masking”); F6; section 10, the note for 121 (“Mask before cutting a line into entries…”), which is advice.
- Concept and rules: concept “Logs” (“Secrets are masked in the wrapper, because every line passes through it”) and “Secrets” (“Values are masked in logs”); `CLAUDE.md`, “Design rules” (“Secret values never appear in YAML, state files, logs or the archive. The wrapper masks them in logs”).

The entry limit adds a border inside a line that the concept does not have. A secret that lies across the cut is written in two parts, a mask that looks at one entry finds neither, and every client that joins `continued` entries prints the secret whole. The specification sees this and names who prevents it and how, but only in the advice for 121; F6, the rules that the writer keeps, has nothing on it.

L8 also points the other way. It promises that the wrapper “never holds more than one entry of a line that does not end”. That bound is what an implementation gets when it cuts first and masks each entry. To mask before the cut, the wrapper has to hold back the end of what it has read, up to the longest secret less one byte, until the next bytes show whether a secret began there.

Resolved by:

- a rule in F6: no secret value is in the text of an entry, and none is in the texts of the entries of one stream read one after the other, with or without a line feed between them; the writer masks the output of each stream before it cuts it into lines and into entries;
- L8 corrected: the wrapper holds one entry and, in front of the cut, what the mask still holds back, which is bounded by the longest secret.

### 3. P3: a file whose header is not written yet

- Specification: the grammar of section 5.1; F4; section 5.9, step 1; H4 (“no bytes at all” is `Malformed`); section 10, the note for 112 (“A file of zero bytes is a log whose header is not written yet”).
- Concept: “Investigation commands”, following a log.

Between the creation of the file and the first write the file has no bytes. That is an ordinary state for a client that follows a step from its start, and the reference procedure of 5.9 answers it with `Malformed`. That it is an empty log is said only in the advice for 112, and a file with some bytes and no line feed, a first write cut short by a full disk, is not covered at all. One statement would settle both: a file without any line feed has no header yet; it has no entries and its end is the position 0.

### 4. P3: the comment of `continued` is narrower than the format

- Specification: the comment of `LogLine::continued` in section 5.5 (“the command wrote both as one line, which was longer than one entry holds”); decision L8; against the table of section 5.1 and F6.7, which define `+` without a reason.

121 may have another reason to end an entry before the line ends: a part of a line written out when the command stops writing for a while, so that a follower sees a prompt or a progress line. The format takes that as it is. The comment should keep the general meaning, that both entries are parts of one line of output, and leave the reason to the writer, so that the meaning of `+` does not have to change later.

### 5. P3: `offset_of` for a note of 0 bytes

- Specification: M2, M4, J4, G1.

`LogGap` is plain data and may hold `bytes: 0` (J4). Then the first and the third row of the `offset_of` table both apply at `p = a` and give different offsets, `h + a` and `h + a + n`. M2 should say that the first row that applies decides, which is what the throwaway implementation does, or that the result is not defined for a note that `encode` refuses. Case 55 only asks that the call returns.

### 6. P3: four consequences that the notes for 013, 112 and 161 leave out

- Specification: section 10, the notes for 013, 112, and 151 to 153 and 161; F3; M2.

- The note in an answer has the position `gap_at`. For a follower whose place was dropped that is below the position it sent, and it is the position of an entry that the client may still show, the first dropped one. A client must not take an entry before its own position for an error, and must not tell entries apart by the position alone.
- How much one follower missed can be computed exactly in bytes: the position of the entry after the note less the position the follower sent. Only the number of lines cannot. The note for 013 says only that the numbers of the note may be too large.
- A search does not find a text that lies across the cut between two entries of one long line.
- One entry holds up to 16 384 bytes of text, and JSON writes a control character as six bytes. The limit of one answer, which 013 decides, has to count bytes and not only entries: 200 entries can be 3 MB in the file and close to 20 MB as JSON.

### 7. P3: the table of section 8 will be out of date when development starts

- Specification: section 8 (“`serde_json`… stays under `[dev-dependencies]` of `pero-contracts`”); X2.

011 and 012 both move that line to `[dependencies]` and are merged before this task. X2 stays right, since this task changes no manifest. The table should say that this task does not move the line, wherever it is, so that the developer does not move it back.

## The three decisions

1. **The module `pero_contracts::step_log` and the four lines in `src/lib.rs` (L1, A1): sound.** A new module cannot exist without one line in that file, and the other places are worse: `src/state/` would give two tasks one folder and make this task wait for 012, and `src/api/` belongs to a task that is not designed. Rules K1 to K4 are rules of the 010 specification for 011 to 013, not of the concept or of `CLAUDE.md`, and `CLAUDE.md` lets a contracts task change the contracts crate. The exception is recorded (section 3, A1). One line would be the smallest edit; the three lines of documentation are worth it, because without them the crate documentation would name three owned folders and show a fourth. Checked: no frozen acceptance test of 010 looks at the module list (its case 81 only searches the sources for two texts, and its case 2 was a check by reading); the branches of 011, 012 and 014 do not change `src/lib.rs`.
2. **013 depends on this task and carries `LogEntry` and `LogPosition` (L2, A9): sound.** Lines as text would make the 29-byte prefix part of the API, against “only the daemon knows the file layout”. What the answer carries is the content of an entry, not its bytes; if the file format ever moves away from it, 013 can still define its own type then. For lightness: one poll costs two reads of at most 36 and 83 bytes and the new entries; nothing is held between polls, and the rename at a drop does not disturb a follower. JSON puts 90 bytes around the text of an entry, where the file has 30. The one thing to watch is the size of an answer in bytes (finding 6). The position is a string in JSON while `bytes` of the note, a distance between two positions, is a number; that is uneven and harmless.
3. **The position is defined here, as bytes ever written (L3, L14, A8): sound, and it was checked hard.**
   - While the wrapper writes: a position is an offset less the header, or less the header and the note plus the dropped bytes, so an append changes no position, and bytes after the last line feed are outside the log (F4).
   - When the middle is dropped between two reads: the simulation ran 40 logs of 6 000 entries each, with more than three drops per log, some of which also took entries from the head, and with five followers that polled at different rates, some reads ending in a half-written entry. No follower got an entry twice, none lost an entry without getting the note in the same answer, no position it held was refused, and the end never moved back.
   - Without reading the whole file: the header is in the first 36 bytes and names the place of the note, the note is in the 83 bytes at that place, and the rest is arithmetic (`LogMap`).
   - A position in the dropped part: the follower gets the note, with the position `gap_at`, and everything after it, and continues from the end. In a second test every position from 0 to past the end of one log was tried: each is the start of an entry, or lies in the dropped part and gives the note, or fails the check of step 3 of section 5.9 (not after a line feed, or past the end). None lands silently inside an entry.
   - What the decision rests on is finding 1: all of this is true for one version of a file, so the replacement at a drop must be a rule and not advice.

## The other points that were asked

- **A writer that appends and may be killed at any moment.** An entry exists once its line feed is in the file (L11, F4, F6.5), and case 41 reads files that end inside an entry. A cut-off last line is defined. The file before its header is finding 3.
- **The cap.** With one file and append only, the middle cannot be dropped without writing the kept part again; there is no call for it that both Linux and macOS have. A new file and a rename is the right way, and each drop costs one copy of what is kept, which 121 can hold to about twice the output by dropping in large steps. “Exactly one writer” is respected and stated (L11; section 10, the note for 230). “Through a temporary file and a rename” is respected for the drop and not applied to appends, and neither is recorded: finding 1.
- **The header with the format version (A3).** Needed now: it carries the place of the note, without which a reader that starts at the end would have to scan the file, and it lets a newer daemon read the log of an older wrapper that is still running after an upgrade. `Unsupported` is found within the first 36 bytes even when a later header is longer.
- **The note (A7).** The concept asks for it. One cumulative note at the place of the gap, found through the header, is the simplest form that needs no scan.
- **The limit of 16 384 bytes with `+` (A5).** Needed now: without a bound, one line without a line feed is as large as the cap, in the reader's buffer and in an API answer. Cutting loses nothing, where shortening the line would. Its cost is finding 2.
- **The JSON form and the schemas (A9).** Needed once 013 carries the types. The schemas that `schemars` writes for the throwaway implementation are those of K1 to K5.
- **`docs/later.md`.** The archive keeps the last 200 lines of a failed step as text, made from entries by a later task; logs go neither into the archive nor into the backup, and stay as files with Postgres as well. A pod's log written by the daemon uses the same functions and still has one writer. Nothing of a later wave is built.
- **No input or output.** Every function takes bytes or values and returns values or appends to a `Vec<u8>`; none takes a path, a file or a clock, and the module does not use Tokio (G3, case 63). The throwaway implementation builds with `serde`, `schemars` and `thiserror` alone.
- **Base types.** `Timestamp` for both times, `FormatVersion` for `LOG_FORMAT`, `FormatVersionError` as the source of `Unsupported`. The numbers of the note and the position have no base type; the position gets its own type here.
- **Manifests.** Confirmed from sections 3, 8 and 9, statement X2 and cases 65 and 66: no `Cargo.toml`, not `Cargo.lock`, not `tests/acceptance/Cargo.toml`. The acceptance crate already lists `pero-contracts`, `schemars`, `serde` and `serde_json`, and the workspace turns on the `derive` feature that case 50 needs.
- **Test cases.** Every statement of section 6 has a case, F6 and J6 with the reason given. The kinds are marked: 55 of kind A, 4 of kind U (57 to 60), 4 of kind C, 3 of kind R. The cases of kind A name only public items and give exact inputs and exact results, so they can be written without the implementation; `read_after` is a function of the test, and it could be written for this review from section 5.9 alone. Spot checks of the expected values by hand (cases 36 to 38 and 43, the lengths and offsets of E1 to E4) agree. The statements that findings 1 and 2 ask for are rules for the writer and need no case here, as F6 has none.
- **Size and place.** One module, no dependency, one pull request. Compatible with 010 as merged: `Timestamp` writes 24 bytes and does not read the second 60, `FormatVersion::check_supported` gives the error that H3 names, and the helpers of `src/time.rs` that section 8 mentions exist.

## How this was checked

- The designer's throwaway implementation in `target/design-015/`: `cargo test --offline`, 67 tests, all pass.
- A probe written for this review in `target/review-015/` of the worktree, on top of that implementation: `tests/follow.rs`, with the two tests described under decision 3. Both pass.
- The four example files in `spec.md` were measured as they stand in the document: 142, 225, 222 and 211 bytes.
- Read-only, in the worktrees of 011, 012 and 014: which shared files those branches change.

`target/` is ignored by git. The build output of both folders was removed with `cargo clean` inside them; the sources of the probe stay in `target/review-015/` and go with a `cargo clean` at the root of the worktree. Nothing needs `rm`.
