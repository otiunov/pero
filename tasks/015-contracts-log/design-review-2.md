Verdict: approved

# 015-contracts-log: design review 2

Reviewed: `spec.md` and `test-cases.md` at commit 21cb7d2, the changes since review 1 (`git diff ff65021 21cb7d2`), `notes.md` under “Design, iteration 2”, and the assumptions A13 and A14 in `docs/open-questions.md`, against `docs/concept.md`, `docs/later.md` and `CLAUDE.md`.

Findings: P0 none, P1 none, P2 none, P3 three (findings 1 to 3). Both P2 findings of review 1 are closed, and the changes opened nothing at P2 or above.

## The findings of review 1

| Finding | Level | State | Where it was checked |
| --- | --- | --- | --- |
| 1. How a log file changes over time is advice, not part of the contract | P2 | Closed | F7.1 to F7.5 are rules of the writer, next to F6. F8.1 to F8.3 say what a reader may rely on and what its own part is. A13 records that the rule “writes go through a temporary file and a rename” is knowingly not applied to an append, why, what stands in its place (F4, F7.1, F7.2), and that the drop of the middle does follow it. The notes of section 10 for 112, 121 and 230 now point to statements. See “F7 and F8 against the reader” below |
| 2. Nothing in the contract keeps a secret from being split between two entries | P2 | Closed | F6.8 is a rule of the writer: masking before cutting, per stream, over the output as one run of bytes. L8 no longer promises “never more than one entry”; it names the entry and what the mask holds back. L19 and A14 record the decision. See “F6.8” below |
| 3. A file whose header is not written yet | P3 | Closed | F7.1; one clause each in sections 5.1 and 5.9; the note for 112 |
| 4. The comment of `continued` is narrower than the format | P3 | Closed | Section 5.5, the comments of `LogLine` and of `continued` |
| 5. `offset_of` for a note of 0 bytes | P3 | Closed, by taking the case out of the contract | M2, last paragraph. What is left is finding 1 below |
| 6. Four consequences that the notes leave out | P3 | Closed | Section 10, the notes for 013, 112, and 151 to 153 and 161 |
| 7. The table of section 8 will be out of date | P3 | Closed | Sections 3 and 8 |

## Findings

### 1. P3: no case gives `LogMap` a note of 0 bytes or 0 lines

- Specification: G1; M2, the new last paragraph (“G1 holds for such a note as for every other”); M3; J4. Test cases: case 55, whose notes have `size` 1, 86, `u64::MAX - 1` and `u64::MAX`; the row of G1 in the coverage table.
- Rules: `CLAUDE.md`, “Code rules” (no panic outside tests).

M2 now names the note of 0 bytes and promises that nothing panics for it, and `LogGap` is plain data that JSON reads with zeros (J4). But no case builds a map from such a note, so nothing runs `with_gap`, `offset_of` or `position_of` with a zero. The risk is concrete: a common way to count the digits that M3 needs, `ilog10`, panics for 0, and an implementation that uses it passes every case. No file can cause it, since `LogEntry::decode` refuses such a note. Resolved by adding 0 to the sizes of case 55, for `bytes` and for `lines`. Until a task does that, the code reviewer of this task reads `with_gap` for it.

### 2. P3: the tests that 112 and 121 owe to F7 and F8.1 are not named

- Specification: section 10, the notes for 112 and 121; `test-cases.md`, the rows of F7 and F8 in the coverage table (“for task 121”, “for task 112”).
- Concept and rules: concept “Investigation commands” (following a log); `CLAUDE.md`, “Design rules” (one writer, no locks).

For F6.8 the note for 121 lists the four tests that 121 owes. F7 and F8.1 are rules of the same weight, their checks are handed to 121 and 112 in the same way, and no test is named for them. The designers of those tasks would have to find them again. Resolved by one line each in section 10, or by the main session passing these on:

- for 112: a request whose file is replaced between two of its reads; a request for a file without its header, empty and with a part of the header; a request with a position taken before a drop;
- for 121: after a drop, a handle that the test opened before it still shows the replaced file byte for byte, and the name of the log never leads to a half-written file; between two drops the bytes that were in the file do not change.

The probe of this review (see “How this was checked”) shows that such tests need a real file in a temporary folder and no waiting.

### 3. P3: what F6.8 and F7.4 leave to 121 without naming it

- Specification: F6.8, A14, L19, F7.4; section 10, the note for 121.
- Concept and rules: concept “Secrets”, “Logs”; `CLAUDE.md`, “Design rules” (secret values never appear in logs).

None of these breaks a statement. Each is a decision that 121 will meet, and A12 and A14 do not list them:

- Secret values that overlap in the output. With the values `abc` and `bcd`, the output `abcd` becomes the mask and `d`. F6.8 holds, since no value is shown whole; whether the rest of the second value is masked too is for 121.
- An empty value, and a value of one or two characters, which would mask a large part of every log. A14 leaves “which values the mask looks for” to 121; these two should be named there.
- Bytes that are held back are not in the file until the stream goes on. A prompt without a line feed that ends with the first letters of a secret value stays cut short for a follower. It is bounded by the longest value, and worth a sentence for 151 to 153.
- What counts as the end of a stream when the wrapper stops reading without an end of file, for example when a process outside the group keeps the pipe open after the kill: the bytes held back are let go then as well. A wrapper that is killed itself loses them, which shows no secret.
- A new file that is renamed before its data is on the disk can be empty or cut short after a power failure. Whether the wrapper syncs the new file before the rename is for 121; the reader’s answer to a header that names a note beyond the end of the file is for 112.

## The points that were asked

### F7 and F8 against the reader of section 5.9

The reader is right for every sequence that F7 allows. The reasoning, and then the check.

- Inside one file. By F7.2 and F7.3 no byte that is in a file changes, and the header and the note lie in front of every append. So whatever a request has read through its handle is still what the file holds at its last read, and the reads of one request, whenever they happen, are reads of that one version. An entry of which only the beginning is in the file is not returned (F4), and the next request gets it whole.
- Across a drop. By F7.4 the name of the log leads to a whole file at every moment, the replaced one or the new one, and the replaced file is never written again. A handle that was opened before the rename keeps showing the replaced file, complete and at rest. A request therefore never sees a header of one file with offsets of the other, which is what review 1 asked to rule out.
- From one request to the next. F8.2 was checked kind by kind against the three cases of F3. The position of an entry stays the position of that entry or becomes the position of a dropped one. The position of an earlier note stays inside the dropped part, because the run of dropped entries only grows (F6.3), at either end. An earlier end of the log is the start of an entry, the end, or the position of a dropped entry. F8.1 gives the order of versions that F8.3 needs: a handle opened after another request has ended shows the same version or a later one, also when the earlier request held its handle across the rename, because the replaced file did not change after it.
- A file without its header. F7.1 says what it is, a log without entries whose end is the position 0, and how a reader knows it: no line feed and fewer than `MAX_HEADER_LEN` bytes. `LogHeader::decode`, H4 and the steps of section 5.9 did not change, and cases 32, 33 and 58 already ask `Malformed` for every beginning of a header. The procedure is defined for a file that has its header and F8.3 covers the other case in words; that is consistent. A header of a later format that is longer than 36 bytes is still read as `Unsupported` once 36 bytes are there (H3, step 2).

Checked with a writer and a reader on a real file (`target/review-015/tests/handles.rs`). The writer keeps F7: it creates the file empty, writes the header in up to two writes, appends entries whole or in two parts, and drops the middle through a new file and a rename. The reader keeps F8.1: one handle per request, small reads, and between any two reads the writer does nothing, one step or several, the rename included. In 12 logs there were 10 632 requests; 6 976 of them held their handle across at least one rename, 30 met a file without its header, and 7 076 got a note. Every answer equals what the procedure of section 5.9 gives for the bytes behind that handle at its last read, no position from an earlier request was refused, and the three points of F8.3 hold against the list of what the writer wrote. A second test does what F8.1 forbids, a second open in the middle of a request: of 389 requests with a drop between the two opens, all 389 gave an error or a wrong answer. So the rule is needed and it is enough.

What this rests on: a rename replaces a name in one step, and an open handle keeps the replaced file. Linux and macOS both give that on a local file system; the probe ran on macOS. `docs/later.md` keeps it true later: “A run executes on the local disk. Live state is not written to S3 or NFS”, and logs stay as files on the machine where the step ran. A log of a pod that the daemon writes still has one writer, which F7.5 and F6.8 name as “the writer”.

A13 does not contradict the concept or `CLAUDE.md`. The concept’s table of state files has three rows and lists logs apart from the state in “Run folder”; a file that grows to the cap cannot be written again for every line; and the assumption says what holds instead. It is recorded for the person.

### F6.8

The rule can be kept, it keeps every secret value of a stream whole or masked and never split, and it costs what L8 now says.

- “Fewer bytes than the longest secret value.” What is held back is the beginning of a value that is not complete, so at most one byte less than the longest value. It is enough: a value that completes later begins at a place from which everything read so far is a beginning of it, and the longest such end of the bytes read contains all the others. The bound is reached: the probe held back 19 999 bytes for a value of 20 000.
- Both streams. One mask per stream, and the rule speaks of the output of one stream. Entries of different streams are never joined, so nothing puts a value together from both.
- The end of the output. The bytes held back are let go, as the rule says. An output that is nothing but the beginning of a value comes out whole.
- A step that is killed. Its pipes end, which is the end of the stream. If the wrapper itself is killed, the bytes held back are lost with whatever else it had not written; the file shows no secret at any moment, also when it ends in half an entry.
- A value with a line feed. It is masked before there are lines, so the lines that held it become one line with the mask.
- A value longer than one entry. Up to its length less one byte is held back, more than `MAX_TEXT_LEN`. That is the memory that L8 names, next to the values themselves, which the wrapper holds anyway. The buffer in front of the file never held more than 16 384 bytes.
- A part of a line written out early. The bytes held back stay held, and the entries still join to the masked output.
- The concept. “Secrets are masked in the wrapper, because every line passes through it” and “Values are masked in logs” say where the mask is, not what it looks at. A mask over the stream masks everything that a mask over lines would, and also what lies across a border. Nothing else is asked of 121 than this order, and A14 records it.

Checked with a writer for two streams that does what F6.8 says (`target/review-015/tests/masking.rs`), with the real limit of 16 384 bytes. On purpose: a value across byte 16 384 at each of its 20 places; a value in two reads at every split; a value with line feeds; a value of 20 000 bytes; every beginning of a value at the end of a stream. At random: about 2 000 runs with small alphabets, so that values overlap themselves, each other and the text; reads of 1 byte up to the whole output; in half of them parts of lines written out early; the writer stopped at random moments. In every run the entries of a stream, joined as a client joins them, are exactly the output masked as a whole, whatever the reads were; no value is in the file; the two bounds hold. A third test masks one entry at a time, and the client that joins the entries prints the secret.

### The cases 67 and 68

Both check their statements through the public interface, and both can be written from the specification alone.

- Case 67 (F8.3). All expected values were computed again by hand from M1, M2 and the offsets of E1 to E4: the five followers, every answer and every position to continue from. They agree. The versions are given byte for byte (`E0` is the header alone, `E1f` is E1 and the first 29 bytes of e4), and they are versions in the sense of F7, which the sentence added to section 7 states.
- Case 68 (F8.2). The ten pairs and every position in them were worked through: each offset is the length of the header, follows a line feed, or is the end of the file; each run ends at 131, 214, 244 or 277; a note has the position 45. The case asks for the offset of step 3; `read_after` is a function of the test, so the test can look at it there.
- The procedure they use is section 5.9, which was written out once more for this review without the designer’s code.
- F8.1, F7 and F6.8 have no case here, with the reason in the coverage table. That is right for a module that opens no file and masks nothing; finding 2 is about naming the tests where they belong.
- Case 62 gained one sentence for the new text of X3. No other case changed and no number moved: 68 cases, 57 of kind A, 4 U, 4 C, 3 R.

### The changes for the P3 findings, and the three decisions

- `git diff ff65021 21cb7d2 -- tasks/015-contracts-log/spec.md` changes no type, no signature, no constant, no error and no statement about a function, as `notes.md` says. In section 5 only the comments of `LogLine` and `continued` and the first paragraph of 5.9 differ.
- Finding 3 took F7.1 and three clauses. It opened no question: for a file of 36 bytes or more without a line feed among the first 36, `LogHeader::decode` answers as before (H3, H4).
- The sentence in M2 takes a case out of the contract. Its one loose end is finding 1.
- The module `step_log` and the four lines in `src/lib.rs`: untouched. main is still at 5e4c55b, and the branches of 011, 012 and 014 still do not change `src/lib.rs`.
- 013 depends on 015: untouched. The new notes for 013 were checked: the bytes that one follower missed are the position after the note less the position it sent, or less the position of the note; 200 entries are 3.3 MB of text and close to 20 MB as JSON when every byte is a control character.
- `LogPosition` and `LogMap`: untouched, and F8.2 and F8.3 now state what review 1 had tested.
- Nothing of a later wave is built. No dependency and no manifest changes. The task is still one module and one pull request.
- A13 and A14 are in `docs/open-questions.md` under the heading of the task, each as a question with the assumption, and neither contradicts the concept.

## How this was checked

- The designer’s throwaway implementation in `target/design-015/`: `cargo test --offline`, 71 tests, all pass, among them cases 67 and 68 and the simulation of F8.3.
- Two probes written for this review in `target/review-015/tests/`, on top of that implementation: `handles.rs`, two tests, and `masking.rs`, three tests, both described above. With `follow.rs` of review 1 that is seven tests; all pass with `cargo test --offline` there, in about half a minute.
- Cases 67 and 68 by hand.
- Read-only: `git log main`, and the files that the branches of 011, 012 and 014 change.

## Scratch files

`target/` is ignored by git. The build output of both folders was removed with `cargo clean` inside them. The sources of the probes and an empty folder `target/review-015/tmp/` stay and go with a `cargo clean` at the root of the worktree.

One leftover needs `rm` and is recorded in `notes.md`: a folder with one file of 10 bytes in the system temp directory, left by the first run of the handle probe, which failed on a mistake in the probe before it removed its folder.
