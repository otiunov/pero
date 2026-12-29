Verdict: approved

# Design review 1 of 101-workflow-validate

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 101-workflow-validate` of `docs/open-questions.md` at commit 37f10ad, against `docs/concept.md`, `CLAUDE.md`, `docs/later.md` (for compatibility only), the specifications of 100, 011, 012, 013 and 016, the design and code reviews of 100, and the merged crates `pero-contracts` and `pero-workflow`.

No P0, P1 or P2 finding is open. Eleven P3 findings follow for the backlog. Finding 1 is a gap in the test cases that is cheap to close before the acceptance tests are frozen; “For the main session” says how. Four assumptions and one figure are for the person.

## What was run

I wrote an implementation of sections 4 and 5 of my own, from the text of the specification alone, without reading the designer's `validate.rs`, and typed every kind A case from `test-cases.md`. It is scratch code under `target/dr1-101/proto/`, a package outside the workspace that depends on the merged `pero-contracts` and `pero-workflow` by path. Every binary ran under `perl -e 'alarm shift; exec @ARGV' <seconds>` with its output in a file.

| Check | Result |
| --- | --- |
| `cargo build --offline --release` of the package, five times | Exit 0 each time (toolchain 1.101.0, `serde-saphyr` 3.2.0) |
| Every kind A case that goes through `validate`: 167 files, 1,114 faults, each list compared in full as `Display` texts, with the message rules M2 to M6, G1 and F1 to F3 asserted on every fault | 0 differences on the first run of the independent implementation |
| The hand-built values of cases 140 to 151 and the values that the file cases name (the ring of case 52, the lengths 339 and 346 of case 54) | 0 differences. Case 151: first text 244 characters. `Cycle { steps: [] }` reads as the specification says |
| Cases 152 to 162 and case 7: `check_bytes`, the five hashes, the `Display` texts of `FileError`, the findings as JSON | 0 differences. All five hashes are right. Case 161 reads `fault 1 of 101: more than 100 faults were found, and only the first 100 are listed` |
| Case 9: every start of `HELLO`, `FULL`, `ORDER` and `F("", "")` through `check_bytes` | 2,205 starts (409 `Ok`, 1,653 `Read`, 143 `Invalid`), no panic, 0 differences; the designer's number |
| Times, release build: a complete graph of 1,000 hand-built steps (999,000 `needs` entries, case 55); 1,000 steps that each need all before them; a ring; 125 cycles with long walks; a cycle at every step of a path; the file of case 34; `MANY(9000)`; 17,764 doubled names in `vars`; a million hand-built steps | 92 ms; 52 ms; 0.3 ms; 26 ms; 0.9 ms; 34 ms with reading; 23 ms with reading; 16 ms with reading; 0.003 ms. No function of the search calls itself |
| A ring of 1,000 steps with ids of 64 characters | A file of 161,049 bytes reads, and its one fault has 349 characters (finding 2) |
| The heap that a `Workflow` value holds, with a counting allocator | `HELLO` 1.2 KB; `FULL` 5.3 KB; `MANY(1000)` 295 KB; 1,000 steps in a file of 262,049 bytes 529 KB (finding 4) |
| The ten names of `LATER_FIELDS`, each in a file | The reader refuses each with `LaterField` at its place; none reaches `validate` |
| No kind A file holds the word `schedule`, and no workflow that a kind A case reads has a `schedule` | Confirmed (X3) |
| `refusal()` of 016 on a report whose more than 100 faults are all about commands, and on the longest ring | 129 and 410 characters, both under `MAX_MESSAGE_CHARS` |
| Nine wrong variants of my implementation against all kind A cases | Seven pass every case (finding 1). The two controls are caught: `TooManyFaults` put last (6 differences) and a cycle that is not turned to its first step (1 difference) |
| The four cases that finding 1 proposes, against the specification variant and the seven wrong variants | The specification variant gives the expected lists; each wrong variant fails at least one case |

Not run: `scripts/check.sh`, `cargo test` and `cargo clippy` of the workspace, because the design changes no code; nothing on Linux; no merge with main; the designer's prototype was not rebuilt or rerun.

## Findings

All are P3.

1. **P3. Four statements have a part that no acceptance case fixes.** Specification: O1, H1, S2; `test-cases.md`, cases 13 to 17, 71 to 73, 127 to 131 and the coverage rows of S2, H1 and O1 to O4. Reference: 016, B26; the role's check “the test cases cover every behaviour statement”. Seven wrong implementations pass all 157 kind A cases: `TooManyCommands` reported among the faults of the commands, at the place of its list, which breaks B26; `TooManyCommands` reported before every other fault; no list judged at all once one list is too long, against the last sentence of H1; the cycle search run and `needs` judged above `MAX_STEPS`, against S2; `ZeroDefaultTimeout` after `NoSteps`; the five `TooManyCommands` in another order than O1 names. The reason is that case 128 has each long list alone in a file without another fault, cases 15 to 17 have no `needs`, and no case has `defaults: {timeout: 0s}` with `steps: []`. Four cases close all seven; I ran them, and the expected lists are those of the specification as written:
   - `"format: 1\nname: w\nvars: [A, A]\nsteps:\n  - {id: a, run: echo}\nalways:\n"`, 101 lines `"  - {run: x}\n"`, `"on_success:\n"`, 101 such lines, `"on_failure:\n  - {run: \"\"}\n"`. Expected: DV(A), TMC(on_success), TMC(always), NT(a), BR(on_failure.0), NT(on_failure.0).
   - `G` of the 1,001 items `s0: s1 nope` and `s{i}: s{(i + 1) mod 1001}` for i from 1 to 1,000. Expected: TMS(1001) and nothing else.
   - `"format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps: []\n"`. Expected: ZD, then `the workflow has no steps`.
   - `G(k, c, x, a, m, q, b, z, e, t, h, d, d, h, t, e, z, b, q, m, a, x, c, k)`. Expected: ID(k, 2), ID(c, 2), ID(x, 2), ID(a, 2), ID(m, 2), ID(q, 2), ID(b, 2), ID(z, 2), ID(e, 2), ID(t, 2), ID(h, 2), ID(d, 2). Cases 20 and 21 fix the order of S3 with two ids, which an order taken from a hash map meets by chance in one run of two; no wrong variant of mine needed this case.

   Graded P3 and not P2 because each gap is a corner that needs more than 100 commands in one list or more than 1,000 steps, the cost of a miss is a finding out of place or one too many, the code review reads the same statements, and earlier reviews graded gaps of this size the same way (100, design review 1, finding 11; 013, design review 2, finding 21). The statements are normative, so the cases are worth having before the freeze.

2. **P3. The longest text that `validate` makes has 349 characters, not 346.** Specification: M4, second sentence; `notes.md`, “the longest text has 346 characters”. Reference: 100, M4; `MAX_MESSAGE_CHARS` of 013. The figure holds for a cycle whose number of steps has one digit. A ring of 1,000 steps with ids of 64 characters fits a file of 161,049 bytes, and its text has 349 characters. The bound of 400 holds for every value, also one built by hand (at most 365), and case 54 is right as written. Correct the sentence.

3. **P3. `FULL` is not “the example of the concept”, and the second half of case 163 does not read if taken by its words.** Specification: section 6.1, `FULL`; `test-cases.md`, case 163. Reference: concept, “Format draft”; 011, section 3.2, `EXAMPLE`; 100, K2. `FULL` is the `EXAMPLE` of 011 without its `schedule` block. The `schedule` block of the concept holds `catchup` and `max_catchup`, which the reader refuses, so “`FULL` with the `schedule` block of the concept” gives a fault of reading and not “none”. The designer's `round5` ran only the first half of the case. Say “the `EXAMPLE` of 011” in both places. The case is a unit test, so nothing frozen depends on it.

4. **P3. The board note on memory is neither settled nor passed on, and the limit of D12 does not bound what D12 says it bounds.** Specification: D12 (“the daemon keeps what it needs of a workflow in memory under the lightness budget”); section 9, the `size_of` figures; `notes.md`, the table of board notes, which leaves this one out. Reference: `CLAUDE.md`, “Lightness budget”; 100, design review 1, finding 12 (“to 101 and 210: measure what the daemon keeps for 100 files at the size limit against the 30 MB”). Measured: a valid workflow of 1,000 steps in a file at the size limit holds 0.53 MB on the heap as a `Workflow` value, so 100 such workflows kept whole hold about 53 MB; `MANY(1000)` holds 0.29 MB and `FULL` 5 KB. The file size bounds this, the step limit does not. Nothing in 101 breaks the budget, because 101 keeps nothing. Add a note for 210 with these figures: 100 whole `Workflow` values of the largest allowed size do not fit 30 MB, so 210 decides what the daemon keeps of a workflow, or the budget test names the size of its 100 workflows.

5. **P3. The time zone check of 102 cannot keep G1 and D18 as they stand.** Specification: X2; G1; D18; section 10, the note for 102. Reference: concept, “Preflight check”, layer 1 (“a valid cron expression and time zone”); `CLAUDE.md`, “Time” (the zone rules of the system's zoneinfo database). Whether `Nowhere/None` is a time zone is answered by files of the system, so `validate` of 102 reads files, and its result depends on the installed database and not on its argument alone. The signature can stay, and no frozen case of 101 breaks, since none has a `schedule`. The note for 102 foresees only “a moment in time”. Name this case in the note, and word G1 and D18 so that the one exception has a place.

6. **P3. The note for 200 lets the engine assume W1 to W7 without saying how it gets them.** Specification: section 10, the note for 200; section 5.11. Reference: `CLAUDE.md`, “Design rules” (runs start from the accepted copy in the data root), “Code rules” (no panic; `unreachable!` is denied). The accepted copy is a file: an older binary with fewer rules or a hand may have written it. Say that 200 gets the guarantees by calling `check_bytes` on the copy when it loads it, which took at most 34 ms for the files at the size limit that I measured, or that it answers a broken guarantee with a typed error. An order of steps computed “with W2 to W4” must also end on a graph that has a cycle.

7. **P3. A6 names the difference with 012 but not who removes it.** Specification: A6; section 10, the note for 202 and 220. Reference: 012, K6 and the text of `StepKey::Entry` (“for a notification the position is that in the list that ran”); 016, B25 to B27. This is a stated difference and no contradiction with 016: a report of layer 1 has no `commands` and findings of one layer only, and the order of B26 holds. It does depart from the sentence of 012. The note advises 202 to put the commands of the workflow first; it should also say what happens otherwise: 220, which knows the space, then moves the index of a layer 1 finding or the text of `CheckFinding::step` gets a sentence in a contracts task. Without that a person in a space with defaults in the mode `extend` reads `notify_failed.0` in `pero check` and another key for the same command in a run.

8. **P3. A user meets the limits only in the message that refuses the file.** Specification: D12, A2, the three constants. Reference: concept, agents as first-class users; `CLAUDE.md`, “JSON Schema” (the published schema is generated from the contract types). The schema that `workflow_schema` gives has no `maxItems` for `steps` or the five lists, because the constants live in `pero-workflow`. A workflow written by an agent from the schema can therefore be refused for a rule the schema does not show. Record a follow-up for the contracts owner (the limits as schema bounds, if the person keeps A2) and for whichever task writes the description of the format.

9. **P3. The note on control characters leaves out the daemon's log.** Specification: D11, C4, A4; section 10, the note for 152, 153 and 161. Reference: `CLAUDE.md`, “Output and log” (the logger writes lines). A `run`, a `workdir`, a check path or a `default` may hold a line break or an escape character, and a log line that repeats one is split or forged. Add 200, 220 and 222 to the note: a text of the file goes into a log line only in an escaped form. With that the decision of A4 is sound: a NUL is the one character that an argument of `sh -c`, a path and the value of an environment variable cannot carry, every other character is a matter of printing, and the messages of this task hold none (M5, checked on every fault).

10. **P3. Two messages say less than they could.** Specification: M1, C(`steps`) and H(`expected`). Reference: 016, B28 (“names the offending value”); D2 (“fix a file in one round”). A cycle of more than three steps shows three ids, and `CheckFinding` carries only the message, so a person or an agent with a cycle of six steps does not learn the other three. Three is the most that fits 400 characters when the ids have 64 characters, but ids are seldom that long, and a rule such as “as many ids as fit 200 characters” would show an ordinary cycle in full. This choice is not among the assumptions. H gives no hint for `number`, where `default: "3"` and `default: 010` are the usual slips (“write the number without quotes”). Both are wording that the frozen tests will fix, so decide before the freeze or leave as is.

11. **P3. G3 speaks of validation only, and `check_bytes` also runs the reader.** Specification: G3, D13; section 10, the note for 220. Reference: 100, code review 1, finding 10 (the library recurses 64 levels for a nested file: 160 KiB of stack in a release build, over 1 MiB in a debug build). One sentence in the note for 220, 221 and 300 would say that the warning about a thread with a small stack holds for `check_bytes` as for `parse`.

## The points the main session asked about

- **Interface.** Agrees with the technical decisions: typed enums named `…Error` with the failing value in the fields, no `String` as an error, not `#[non_exhaustive]`, `ContentHash::of` over the bytes that were checked, base types throughout. `FileError::Read` shows the text of the `ParseError` unchanged and has no source, as 100 decided for its own error (100, A6). The conversion uses `CheckFinding`, `CheckLayer`, `StepKey` and `CommandList` of the contracts as 013, 012 and 016 define them; there is no parallel finding type. A file that fails to read has exactly one finding (case 159).
- **Completeness.** Every rule of layer 1 in the concept is in 100 (syntax, unknown fields, the fields of later waves), in this design (cycles, defaults against types, the required timeout, ids and `needs`) or left by name to 102 (cron and time zone). Nothing in the design needs the configuration, the file system or a space. No field of a later wave reaches `validate`; the reader refuses all ten.
- **Limits, A2.** Justified as an assumption for the person, with the reservation of finding 4 on the memory argument. They are stated in the messages and the constants (finding 8). The cycle search is bounded without recursion: at most 500 walks, 92 ms in the worst graph I could build by hand, which no file can hold.
- **A3.** The design keeps B26 as written: the entry about the cut has no key and stands after the last fault about no single command and before every fault of a command. No contracts change is needed. The cost is for the person: when all of more than 100 faults are about commands, `refusal()` of `workflow_apply` quotes the entry about the cut and no fault.
- **A4.** Sound; see finding 9.
- **A6.** A stated difference that later tasks can live with; see finding 7.
- **What a finding may quote.** No field of a workflow file holds a secret value: `secrets` and `vars` hold names. A message repeats names, numbers and at most 64 characters of a `default` or a choice, never `run`, `probe`, `workdir`, a check path or a `description`. The longest text from a file is 349 characters (finding 2).
- **Order.** Fixed and said: parameters in the order of their names, steps and the entries of `vars`, `needs`, `secrets` and `choices` in the order of the file, duplicated ids in the order of the first step (O1, O2, S3). The same bytes gave the same list on every repeated call.
- **102.** No kind A case holds a `schedule` block, so the variants of 102 at the place of X1 change no frozen file. Finding 5 is the one reservation.
- **W1 to W7.** Each follows from an empty result, checked statement by statement against the rules; finding 6 is about how 200 uses them.
- **Test cases.** Writable from the text alone: my typing of all kind A cases met my implementation of the specification with no difference, the hand-built values of cases 140 to 151 and the text of case 161 included. The acceptance crate already lists `pero-workflow`, `pero-contracts` and `serde_json`, and Cargo finds the new folder by itself, so no manifest and no lock line is needed.
- **Size.** One pull request. The implementation is about 500 lines, and the acceptance cases are tables. If a split were ever wanted: `validate` with `ValidationError` and the messages first, then `check_bytes`, `FileCheck`, `FileError` and the findings.
- **Assumptions.** A1 to A14 are in `docs/open-questions.md` as in section 13, and none contradicts the concept.

## For the person

- A2: at most 1,000 steps, 100 commands in each hook and notification list, 100 faults listed. The step limit does not protect the 30 MB budget by itself: 100 workflows at both limits hold about 53 MB if the daemon keeps them whole (finding 4).
- A3: the entry “more than 100 faults were found” stands before the faults of the commands. When every fault is about a command, a refused `pero apply` shows only that entry; `pero check` shows the first 100 faults.
- A4: only a NUL is refused in the texts that reach the operating system. Every other control character may stand, and whoever prints such a text escapes it.
- A6: `pero check` names a notification command by its position in the file's own list, which can differ from the key of the same command in a run when the space adds defaults in the mode `extend` (finding 7).
- Finding 10: whether a cycle message shows three ids or as many as fit.

## For the main session

- Finding 1: give the four cases to the acceptance test author together with the approved specification. They test statements O1, H1, S2 and S3 as the specification words them, so they need no change of the specification. Findings 2 and 3 are corrections of two sentences and of one unit case; they change no acceptance test.
- Notes to carry, beside section 10 of the specification: to 102, finding 5; to 200, findings 6 and 9; to 210, finding 4; to 202 and 220, finding 7; to 220, 221, 222 and 300, findings 9 and 11; to the contracts owner, finding 8.
- I did not merge main ffcec34 into the branch.

## Leftovers

Everything is under `target/dr1-101/` of the worktree, which git ignores; nothing in the source tree was changed, and no process is left (`pgrep -fl dr1probe` finds none).

- `target/dr1-101/proto/`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `src/` with `main.rs`, `validate.rs`, `cases.rs` and `docs.rs`. Its build output, 116 MiB, was removed with `cargo clean` in that folder.
- `target/dr1-101/`, about 660 KB: `board.txt` (a read-only copy of the board, taken with `git show board:tasks/board.md`), `spec-index.txt`, `build-1.log` to `build-5.log`, `clean-1.log`, `cases-1.txt`, `values-1.txt`, `files-1.txt`, `prefix-1.txt`, `misc-1.txt`, `measure-1.txt`, `memory-1.txt` (a scratch file of mine was over the size limit and my own driver stopped), `memory-2.txt`, `mutant-0-*.txt` to `mutant-9-*.txt` and `extra-0.txt` to `extra-7.txt`.

These files cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or with the worktree.
