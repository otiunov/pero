# Notes of 033-platform-link-attempt

## Design, iteration 1

Written by the designer session of step 1. It left `spec.md`, `test-cases.md`, this file, the folder `probe/` and the section `## 033-platform-link-attempt` of `docs/open-questions.md`. It wrote no product code and no test.

Design review 1 asked for changes, and iteration 2 made them: the section “Design, iteration 2” below has the map of its findings. What follows here is the record of iteration 1 as it was written; where iteration 2 changed a decision, the paragraph says so in its last sentence. Design review 2 asked for one change more, and iteration 3 made it: the section “Design, iteration 3” below, and one sentence at the end of the paragraph on the hold that is made again.

### What the design is, in short

One public type of `pero-platform`, `WalkAttempt`, for one attempt to read many paths: `walk` of an absolute text, `entry` of one name below a place, `list`, `enter`, and the end check `holds`. The first 40 links of an attempt are held open, so the end check knows them exactly by device and file number. A later link is opened, asked and closed: it is known by its number, its text and its change date, read while the link has its name, and the end check holds it anew. The bound of kept links is the caller's. The type makes no second attempt: that stays with 138, as the board row says.

### Decisions, with the reason of each

The specification has them as D1 to D15, with their references. What is not obvious from there:

- **No driver for two attempts (D1).** The board row gives 137 E4 to 138. A closure that is run twice would also have to carry the answers of the caller through a generic parameter, for one caller.
- **`Place` is opaque (D2).** 028 asked that a caller can build every value of an attempt, for the double of 138. A place that a caller can build can name a path that no walk has walked, and the type exists to keep the system from following links. The trait of 138 takes the place as an associated type, which costs it one line.
- **No folder rule in an attempt (D4).** Counted from `record` in `crates/pero-platform/src/walk.rs`: the rule asks the walked path of every kept record of the same folder that has another name. Kept for all records of an attempt, a folder of n links would cost n(n − 1)/2 questions: 4 950 for 100 links, about 50 million for 10 000. The reader `l4-scan` of the probe keeps the rule for the held records alone, at most 40 questions more for every new link, and it was measured: 4 819 questions against 1 598 for a scan of 100 links on ext4. And for held links the end check already refuses every attempt in which the rule would have merged two paths.
- **Forty links held, not more (D5).** Design review 1 of 028, F11, asked this design to weigh holding more, “those that stand above a folder that is listed, for one”. Three ways were weighed:
  1. *More descriptors.* A service of macOS starts with a soft limit of 256, and a source may have thousands of links; any number moves the border and closes nothing.
  2. *Another choice of the forty:* hold a link only while its walk goes on, and let go of it when the look finds that it led to a file, so that the forty places go to the links that stand above folders. It would hold the moving links of every layout that was measured. It was not taken: it needs rules for a record that is held first and not held later, it still leaves two file links that move, and the order of the walks gives most of it for nothing (a caller walks its roots first; section 12 of the specification, for 138).
  3. *An identity that needs no descriptor:* the file handle of Linux. It was measured to close the rest on ext4 completely (below). It is one foreign call with `unsafe` in `src/sys/`, a rule by file system, and cases that must run on ext4, so it is proposed as a row of its own, `039-platform-link-handle`, and not put into this pull request.
- **The end check of a link that is not held is one new hold (D6).** The sketch of 028 asked the path twice, with `symlink_metadata` and `read_link`. That can be answers about two links, and `read_link` is the question that 028 took out of the walk.
- **Nothing is asked twice at the end check (D10).** Changed after the lines of macOS 26 arrived: a handle gave no text there 38 313 times in 400 000 holds while its link was replaced. At the end check that can only cost an attempt.
- **The swapper of the tests rests after every 1 001 moves (D14).** This went through three drafts. The first gave the swapper the limit of 036 on macOS, eight moves while no call returns. It was taken out: a call of these cases is a whole scan, the limit would put all moves on the first questions of a call, and eight moves are a whole number of the cycles of two and four moves, so every rest would show the same state. The second draft had no limit at all and relied on attempts that hold between two moves. Then the probe was run with one attempt for a call, as the cases make them (run 3 and the Mac; M16 of the specification): under a swapper that never rests so few attempts hold on ext4 and overlayfs, once a link after the fortieth is known by its change date too, that a round which must see two different answers would end by luck, and nobody knows the share on macOS 26. The third draft is the one in the specification: bursts of 1 001 moves without a pause, and after each a rest until two calls more have returned. The race is the same inside a burst, and each rest gives one attempt on a tree at rest, which holds; two rests show two different states in every case, because 1 001 is a multiple of neither cycle.
- **Case 25, the one swap case behind forty links.** It makes the rest visible where it exists and is strict where it does not: it asks the volume whether a number comes back (101 links, two of them with one number) and only then counts the mix in the place of failing on it. *Iteration 2:* case 26 is a second one, for the layout in which the rest is widest, and the fixed case 13 stages that layout without a swapper.
- **The change date (D6), and why it came in late.** (*Iteration 2:* what this paragraph says of a kernel before 6.13 was read and not run, and design review 1 showed with a stand-in that the change date is worth almost nothing inside one attempt there; the specification now says so in H4, D6 and section 13.) The first draft knew a link that is not held by its number and its text, as the sketch of 028 does. Container run 1 showed what that is worth on ext4: with one link under two mounts behind 41 links at rest, 127 959 of 500 000 scans were a mix. Run 2 then ran the walk of 137 in the same layout as a baseline: 3 355 of 200 000. So the draft would have made the daemon worse than it is today for links after the fortieth; a hold is several calls where `read_link` is one, so more moves fall between two checks. Three remedies were weighed: the file handle (the row 039), more held links (D5), and the change date. The change date is in the answer that the hold of 028 already has, so it costs no call, no `unsafe` and no branch by system: `HeldLink` in `src/sys/mod.rs` gets two fields (K1). Run 2 measured it: it was never the same for a link with the number and the text of an earlier one, also when only every second or every fourth link was asked; no attempt failed at rest on four file systems; and no layout gave a mix. Asking only some of the links is the harder test, as this session reads the kernel: from 6.13 on it stamps a later date on a change of an entry whose date was asked, so a loop that asks every link helps the date along. It is not a proof. What a kernel before 6.13 does is read from the history of the kernel (the multigrain timestamps) and was not run; this loop has no older kernel at hand.
- **A hold that finds its link gone is made again (R2), and why it came in last.** One race was at first only thought through: a link that is replaced between the open of its hold and the answer of the handle about itself. The date that such a handle gives is the date of the removal, which nobody had asked before, so a link that is made in the same tick can get it. Run 3 then counted it, with the command `premise-back`: two holds of one link with at least two replacements wholly between them, under a swapper that never rests. Without a rule the number, the text and the change date of the first hold came back in 2 306 of 500 000 pairs on ext4 and in 213 on overlayfs, and still in 109 and 80 with the folder asked before every hold. So the second draft, number, text and change date, was not enough either, although none of its swap runs had given a mix. The handle of such a hold says what happened: its link count is 0. The rule of the third draft: in an attempt a hold with the link count 0, after a question about the entry that counted more, is a hold that gave nothing and is made again, and at the end check it means that the path does not hold. The same run measured it: none of 1 000 000 pairs on ext4 and none of 1 000 000 on overlayfs, with one pair in which the number and the date came back with the other text. That pair is read as a handle that was asked in the very moment of a removal, which is what the first limit of section 13 of the specification now names. Run 4 ran every swap layout again with the rule. The rule costs no call, because the link count is in the answer that the hold of 028 already has (`HeldLink::names`). It is the attempt's alone: the walk of one path holds every link and knows none by a date, so it stays as it is, and unit case 61 holds that. The guard, a question that counted more than 0, is for a file system that gives no link counts; none was at hand, so the guard was not run, and the probe has the rule without it. *Iteration 2:* the rule was wrong in what it took the link count to mean, and in its reach. A count of 0 says that the replacement has begun, not that the link has left its name, so “finds its link gone” became “a late hold”; and the rule now holds for a link that is not held alone (D16 of the specification, and the section below). *Iteration 3:* the guard is gone. A question about the entry counts 0 as well while a replacement lasts, so the guard would have let through the very holds that the rule is there for; design review 2 counted it. The rule is now what the probe always had: a hold is late by the count of its handle alone (D19 of the specification, and “Design, iteration 3” below).
- **The change date of a held record is not compared (C2).** It would also show a link that was moved away and put back while it was held, which the premise of 028 excludes. That was not measured and is not claimed; it is an idea for the backlog.
- **`src/sys/mod.rs` changes after all (K1).** An earlier draft said that nothing in `src/sys/` changes. `HeldLink` does not carry the change date, so it gets two fields, filled from the answer that `hold_link` already has. The frozen cases 77 of `platform` and 26 of `platform_open` search for texts (`unsafe`, a choice by system, `libc::`) and are not touched by that.
- **A record keeps its text at its own length (B2).** `grown_text` in `src/sys/mod.rs` reads the text into a vector of 1 024 bytes and cuts its length, not its room. A walk of one path keeps at most 41 such texts; an attempt at the bound would keep 10 000, about 10 MB of room for texts of a few bytes. The probe showed it (the largest resident set of a scan of 9 999 links, with and without the room), and the specification asks for the text at its own length, with a unit case.
- **Where the section of `docs/open-questions.md` stands.** Behind the section of 028, not at the end of the file: main has added the sections of 036 and 037 at the end since this branch was made, and a section added there would be a conflict when the branch is updated.

### What was weighed for the split

The type with its unit cases and its target is one pull request. The file handle is the only part that was cut off, as the proposed row 039; nothing else waits for it. 138 and 225 are on the board and need nothing more from this task than section 12 of the specification.

## Design, iteration 2

Written by the designer session of step 1, iteration 2, from `design-review-1.md` (`Verdict: changes requested`: one P1, two P2, eight P3). It changed `spec.md`, `test-cases.md`, this file, `probe/` and the section of `docs/open-questions.md`. It wrote no product code and no test, and it did not merge main.

### What changed, in short

Three changes of behaviour, and the rest is words and cases:

1. The items of a `Listing` are `Result<OsString, AttemptError>` (finding 1).
2. A late hold, which is a hold whose handle gives the link count 0, is made again only for a link that is not held and will not be; for a held link it is the answer of the old link, as in a read of one path (finding 2).
3. A place carries the mark of its attempt, and another attempt refuses it with `OtherAttempt`, a tenth variant (finding 6).

And `#[must_use]` on the attempt and on `holds`; the acceptance cases 13, 14 and 26; the unit cases 62 to 65; seven rows in V5; and the limit beyond the fortieth link stated for both kinds of kernel.

### The findings of design review 1, and what changed for each

| Finding | Level | What changed | Where |
| --- | --- | --- | --- |
| 1. `Listing` hands on a bare `std::io::Error` | P1 | Taken as the review proposes. An error of the system for one entry is the item `Err(AttemptError::Io)` with that error as its source and the walked path of the listed folder as its `path`; the listing goes on after it | Specification: section 4 (the item type, the field `path`), D12, Q3, G2, section 12 point 1. Cases: unit 56 and 57 |
| 2. One replacement can cost sixteen holds and both attempts | P2 | The effect was reproduced first, then the rule was cut down to a link that is not held, and the same load gave no refused call (the numbers are below). R2 now judges a hold by the number of its handle, in three cases; a late hold of a held link is used. “Finds its link gone” is “late” everywhere, with the sentence that the count says no more than that the replacement has begun. H5 says what one move costs for each kind of link, and every sentence that said “never” or “at most one hold” was rewritten. What stays for a link after the fortieth is stated with its numbers and not closed | Specification: the words of section 5, R2, R3, X1, C2, H5, H7, K4, D16, point 2 of “The four points”, T5, T6, the row of case 24 in V5, section 8 (point 5 of “Decided here”, point 1 for 138), section 12 points 8 and 10, a limit of its own in section 13, section 15, A10. Cases: 24, and unit 49, 51, 54, 60, 61 and the new 65 |
| 3. The rest beyond the fortieth link is stated for one kernel | P2 | Words, as asked, and one run of the stand-in of the review by this design. On a kernel before 6.13, on a file system that gives a number again, the rule for a link after the fortieth is number and text alone for the length of an attempt; one link under two walked paths is then met by a mix six to eight times as often as with the walk of 137, and two links that each go there and back as often as today | Specification: H4, D6, the doc comment of `WalkAttempt` (section 4), section 11 (“What it is worth, by kernel”), section 12 point 6, the first limit of section 13, A4, section 15, M20. `docs/open-questions.md`: A4 and the first entry for the person |
| 4. V5 has no row for five outcomes | P3 | Taken: the seven rows of ruling 8 of the review, and the sentence that a task merged on the Linux check alone is not a running task | Specification: V5 |
| 5. Nothing keeps a caller from forgetting `holds` | P3 | Taken: `#[must_use]` on `WalkAttempt` and on `holds`, each with a text; and 138 is told to end every attempt in one function | Specification: section 4, D18, section 12 point 2. Cases: the review row 72 |
| 6. A place of another attempt is asked as if it had been walked | P3 | Taken, by the first of the two ways that the review names: the place carries a mark, and `entry`, `list` and `enter` answer `OtherAttempt` for a foreign one and ask nothing | Specification: section 4, D2, D17, Q5, Q8, R7, B4, X3, section 12 point 4, A11. Cases: acceptance 14, unit 51, 52 and 64, the review row 70 |
| 7. The listing is outside H1 | P3 | Taken: H1 says so in its last sentence, and the doc comments of `list` and `Listing` say it | Specification: H1, section 4, a limit of its own in section 13, a point in section 15, section 12 point 6 |
| 8. A link that is refused leaves no record; two variants have no case | P3 | Taken, with one correction of the premise. Read against 028 L2 to L8, the link of a `ForeignLink` and the last link of a `TooManyLinks` do have a record, which is made before they are refused, and the end check asks it. The link of an `UnreadableLink` and of a `NoFollowMount` has none. X3 says both, and the second is a limit | Specification: X3, section 8 point 4, section 13. Cases: unit 62 (`ForeignLink`), 63 (`UnreadableLink`) and 54 (`NoFollowMount`, also for a number that a held record has) |
| 9. The layout in which the first limit is widest has no acceptance case | P3 | Taken: case 13 is case 10 behind 41 links, and case 26 is case 23 behind them with the rule of case 25 for a volume that gives a number again. Two conventions carry them: “the fill” and “the volume gives a number again” | Cases: 8 (reworded), 13, 25, 26, the rows 73, 74 and 76. Specification: T5, T7, the paragraphs behind T9, V3 |
| 10. Section 10 does not say who pays a scan | P3 | Taken: a bullet with the sums for a scan twice a minute, and the point for 138 and 222 that a scan at the bound blocks | Specification: section 10, section 12 point 11 and the paragraph of 222 |
| 11. Small things in the cases | P3 | Taken, all four: the question to the volume is named a heuristic, with what follows when it errs; a count of 0 is not “the limit is empty”; B4 has a row of the code review; a full attempt is asked a text that `walk` would refuse | Specification: section 7 (the two paragraphs behind T9), V3. Cases: 25, 26, unit 51 and 52, the rows 71, 74 and 76 |

No finding was left for the backlog. What stays open is in “Open points” below.

Two more things that the main session asked for with the review: the recipe of case 74 names the volume twice (`-v pero-linux-ext4:/e -v pero-linux-ext4:/e2`), and the specification says that every volume of the loop lies on one ext4 device (section 2, and row 74).

### The rule of the link count (finding 2), and how it was settled

The review asked that the effect be reproduced before the rule is settled. Container run 5 did that, with the load of the review: a paced swapper, and four other processes that each write one small file on the same ext4 device again and again and ask for it to be on disk.

- *The rule of iteration 1* (`PROBE_NLINK=1`: every late hold of an attempt is made again), every link held, 200 000 calls of two attempts each: 409 and 250 calls refused with two links, 224 with one link under two mounts, 624 on overlayfs. Every one of them had sixteen late holds in a row in each of its two attempts. With one attempt for a call, as case 24 makes them, an attempt that was out of date followed another 346 times. The review had counted 79 and 132; the load of this run was heavier.
- *The rule of iteration 2* (`PROBE_NLINK=2`), the same layouts under the same load: 0 refused calls in 200 000, three times with two links on ext4, once with one link under two mounts and once on overlayfs; and with one attempt for a call no attempt that was out of date followed another, in three runs of 200 000.
- *Behind 41 links* the two rules are one, because no moving link is held, and the refused calls are there under both: 70 and 101 of 200 000 with the rule of iteration 2, 64 with that of iteration 1, and 31 with one link under two mounts. That is what the specification now states as a limit and does not close.

Three ways out were weighed (D16 of the specification has them in full):

1. *The rule for a link that is not held alone,* which the review proposes. Taken. The link count is there for the change date, and the change date is compared only for a link that is not held; a held link is known by its number, which no new link gets while its handle is open.
2. *For a held link, make the hold again and take the sixteenth as it is,* the variant that the review names beside it. Not taken: it would read the new link at once where the taken rule lets the attempt fail at its end check, but it is a rule with two ends for one kind of hold, and no statement needs what it gains.
3. *Keep the handle of a late hold of a link after the fortieth,* so that such a link is known by its number after all. Not taken: the end check of a record that is not held meets the same slow replacement, and the descriptors would need a bound of their own.

The price of the taken rule: a late hold of a held link is now a record that fails at the end check, where iteration 1 would have read the new link. That costs the attempt on its way and never the one after it.

How a hold is judged is by the number of its handle, and not by “will this link be held”: the number of a held record (used), the number of no record while the attempt has fewer than 40 records (used, and held), and every other hold (made again when it is late). That is one comparison that the walk already makes for R3, and it is what the probe has in `gone_counts`.

### The limit by kernel (finding 3)

Only words were asked, and the words are in the places that the table names. This design also ran the stand-in of the review once (`PROBE_TICK_NS=4000000`, container run 6), with the walk of 137 beside it, so that the sentence for the person stands on two runs: one link under two mounts behind 41 links, under a swapper that never rests, gave a mix in 14 133 of 100 000 calls with the attempt and in 1 799 with the walk of 137. The review had 31 109 of 200 000 and 2 584 of 100 000. With one attempt for a call and the swapper in bursts, which is case 26, it was 3 332 of 40 000. Two links that each go there and back gave none with the attempt and 4 of 100 000 with the walk of 137.

### Where sections 8 and 12 differ from the words that the review wrote for the board

The review wrote the texts for the rows of 138, 225 and 222, and the main session holds them until design review 2. Sections 8 and 12 of the specification say what those texts say, with three additions for 138 and none for 225 and 222:

- a place of another attempt is refused with `OtherAttempt`, so the second attempt of 138 starts from its own texts and uses no place of the first (section 12, point 4);
- the items of a listing are `AttemptError` (section 12, point 1);
- the paced cases 25, 26 and 29 of `config_links` are answered as far as this design can: in each the one link that moves is `cur` above the space or above the root, which a scan or a lookup reads before any link below it, so it is held (section 12, point 10). The check against the order of walks of 138 stays with its design.

The text of row 039 in section 11 is the one of the review, with two additions: it names the cases 13, 25 and 26 as the ones that it makes strict, and it asks its design whether a late hold must still be made again where a file handle is given.

## Design, iteration 3

Written by the designer session of step 1, iteration 3, from `design-review-2.md` (`Verdict: changes requested`: one P2, one P3). It is the last design iteration that the process allows. It changed `spec.md`, `test-cases.md`, this file, `probe/` (two scripts and two outputs more) and the section of `docs/open-questions.md`. It wrote no product code and no test, it built nothing, and it did not merge main.

### The two findings, and what changed for each

| Finding | Level | What changed | Where |
| --- | --- | --- | --- |
| 1. A hold that is made inside a replacement is not late as R2 states it | P2 | The way (a) of the review. A hold is late when its handle gave the link count 0, whatever the question about the entry had counted: the condition on the question is gone from the definition, from R2 and from C2, and a record keeps no count of a question. That is the rule of the probe, so every number of the design is now of the stated rule, and no run had to be made again. What the condition was there for, a file system whose links count 0 while they are at rest, is answered by a stated refusal (G4) with a unit case | The list below |
| 2. Nothing holds that the last link of a `TooManyLinks` keeps its record | P3 | Unit case 43 has the two assertions of unit case 62: a second `entry` of the refused walk makes no hold, and the end check asks the path of the last link and is false when it then gives another number. The case now names its three links, so that the last link of the refused walk is new to the attempt and its record is made by that walk | `test-cases.md`: unit 43 |

### Why the way (a), and not (b)

The way (b) would have kept the condition and made the probe ask what the question counted. It was not taken, for three reasons. The condition is wrong in what it takes a count of 0 in a question to mean, by the design’s own D16: the name gives a link whose replacement has begun to a question as it gives it to a hold, and design review 2 counted that (M21 of the specification). With the condition the rule would do about half its work: the number, the text and the change date came back in 704 and 1 531 of 500 000 pairs of holds on ext4 against 1 587 with no rule. And (b) needed every run for a link that is not held to be made again, with many statements corrected after them, in the last iteration; (a) makes the stated rule the measured one and needs no run.

### A file system whose links count 0 while they are at rest

The answer is a stated refusal. On such a file system the handle of every link gives the count 0, so every hold of a link that is not held is late. An attempt that already has 40 records and then reads a link of that file system whose number no held record has is out of date after sixteen holds, also in a tree that nobody changes; a caller that makes two attempts refuses every time. The first 40 links of an attempt are read there as everywhere: a held link is used whatever its count, and its end check compares the number alone. It is a named refusal and never a wrong read. It is G4 of the specification, a limit of its own in section 13, assumption A12, one sentence of the doc comment of `WalkAttempt`, and unit case 66.

The other answer, telling such a file system apart inside the attempt, was weighed and not taken. The only thing to tell it by is what a question about a link counts, and a replacement answers that with 0 as well. Read for a device (“no question about a link of this device has counted above 0 so far in this attempt”), it would still judge the first link of a device that an attempt meets after its fortieth record by one question, which may fall into a replacement. It would be a second rule that no probe ran, for a file system that nobody in the loop has seen.

None of the file systems that the loop has run is such a one. Asked directly in this iteration (M22 of the specification): a link that was just made, and the link that replaced it by a rename, count 1 on ext4, tmpfs and overlayfs of the kernel 7.0.12 and on APFS of macOS 27. And the runs of the earlier iterations say the same of the handle: at rest 5 000 scans of 100 links with the rule asked exactly the questions of a reader without it on ext4, tmpfs and overlayfs, and on APFS every one of 50 000 calls that walked 41 links at rest, the forty-first of which is not held, was answered while a paced swapper moved two other links. What a link at rest counts on macOS 26, on the runners, on xfs, on btrfs and on a network mount was not asked.

### Every place that rests on the rule

“The rule” is: a hold is late when its handle gave the link count 0, whatever the question about the entry had counted; a late hold of a link that is not held, and will not be, is made again in a walk and does not hold at the end check. Each place below was read against that sentence in this iteration. *Changed* is a place whose words changed; *as it was* is a place that was read and is true of the rule as it stands, because it was written from the probe, which never had the condition.

In `spec.md`:

- The head of the file: *changed*, it names what iteration 3 changed.
- Section 2, the reader “the attempt of this design”: *changed*, it says that the reader judges a hold by the count of its handle alone. The sentence that says what *late* means: *changed*, it points to section 5 and has no second meaning. The line on which iteration ran what: *changed*.
- Section 2, the numbers: M17 (“with the rule”: 0 of 1 000 000 pairs on ext4 and 0 of 1 000 000 on overlayfs; sixteen late holds in a row in 29 and 2 pairs), the rows of the attempt of this design in M7 to M11 with the counts of holds that were made again, M16, M18 with its table and “What the rows say”, M19 and M20: *as they were*. M21, the run of design review 2 with the question in front of the hold, and M22, what a link at rest counts: *new*.
- Section 3: D6, the paragraph “The change date counts only when the hold was not late”: *changed* (“and nothing else says it”). D16: *as it was*. D19: *new*.
- Section 4: the doc comment of `WalkAttempt`: *changed*, a fourth sentence on the limits of a link after the fortieth.
- Section 5: the words (a record, a late hold): *changed*. R2: the three cases *as they were*, the paragraph behind them *changed*. R3 and X1: *as they were*. C2: *changed*. H4, the third paragraph of H5, and H7: *as they were*. The first paragraph of H5: *changed*, it names G4 as its one exception. G4: *new*. K4: *changed*, an attempt reads the link count of the hold alone.
- Section 6, the sentence that the link count is read from the answer of the hold: *as it was*.
- Section 7: the paragraph on the unit tests: *changed* (the cases 40 to 66, and what 66 holds). The paragraph on a volume whose links count 0 at rest: *new*. T5, T6 and the rows of V5: *as they were*.
- Section 8: point 5 of “Decided here”: *as it was*. Point 1 for 138: *changed*, one sentence on the refusal of G4.
- Section 11: the sentence in front of the row of 039: *changed*, the final words are those of design review 2. The row and its paragraphs, which ask whether a late hold must still be made again where a handle is given: *as they were*.
- Section 12: point 8 for 138: *changed*, one sentence on the limit of G4. “For the board”: *changed*. Point 10: *as it was*.
- Section 13: the first limit: *changed*, one sentence with the numbers of M21. The second limit, one slow replacement: *as it was*. The limit of a file system whose links count 0 at rest: *new*. “Under a swapper that never pauses”: *as it was*.
- Section 14: A4: *as it was*. A10: *changed*. A12: *new*.
- Section 15: “Other file systems”, “The link count on macOS 26” and “The probe is not the product”: *changed*. “The question in front of the hold”: *new*. “Other kernels”, “Why a replacement lasts on ext4” and “The end check of the probe”: *as they were*.

In `test-cases.md`:

- Unit 49 and 60: *changed*. The parts with a question that counts 0 are turned: such a hold does not hold at the end check and is made again in a walk, as any late hold.
- Unit 61 and 65: *changed*. Each is made with a question that counts 1 and with one that counts 0, and nothing differs: the walk of one path and a held link take a late hold as the answer whatever the question counted.
- Unit 66: *new*, for G4.
- Unit 51 (sixteen late holds of the forty-first link) and 54: *as they were*.
- The review row 72: *changed*, the doc comment has the fourth sentence.
- Acceptance case 12: *changed*, a note that it fails on a volume whose links count 0 at rest; the case itself does not change. The cases 8, 13, 24, 25 and 26 and the row 74: *as they were*.

In `docs/open-questions.md`, the section of this task:

- The head, A10 and “Not verified”: *changed*. A12: *new*. A4: *as it was*.
- “For the main session”, the points 1 and 2: *changed*.
- For the person, entry 1: the sentence “in none of 2 000 000 pairs of holds with that rule” is true as it stands now, as design review 2 says, and has the pairs of the review beside it; the entry names both reviews and says that the answer is worth having before 138 is published for Linux. Entry 3: *as it was*. The three entries say what the short form of design review 2 says.

### What the board rows rest on

Design review 2 wrote the final words for the rows of 138, 225, 222 and 039, and they are on the board. Iteration 3 changes nothing that a row rests on: the rule that it restated is the one whose numbers the rows have, and no word of a row names the condition that went. One thing is new for the design of 138 and is in no row: the limit of G4, that a scan or a lookup on a file system whose links count 0 at rest is refused every time once it reads a link there after the fortieth of its attempt, with the text of 137 E4 although nothing changed (section 12, point 8, of the specification).

## What was measured, where and how

The instrument is the probe of 028 (`tasks/028-platform-link-walk/probe/src/main.rs`) with additions of this design. `probe/probe.diff` in this folder is the difference to that file; applied to a copy of it, with the `Cargo.toml` of the probe of 028, it gives the program that ran in iteration 1. `probe/probe-2.diff` is the difference from that program to the one that ran in iteration 2: what design review 1 added in its scratch copy, and what iteration 2 added on top. `probe/run/` has the thirteen scripts of the seven container runs, and `probe/out/` the outputs as they were written; in the outputs of the runs 1, 5 and 6 the line of the root mount is shortened, because it named the folders of the container runtime, and nothing else in an output was changed.

What the additions of iteration 1 are:

- the readers `latect-scan` (40 held, no folder rule, a link that is not held known by its number, its text and its change date, the end check as section 5 of the specification has it; with `PROBE_NLINK=1` a hold whose handle gives the link count 0 is made again, and that is the attempt of this design; without it, it is the second draft, which the specification calls “number, text and change date”), `late-scan` (the same without the change date: the first draft, which the specification calls “number and text”), `latefh-scan` (the file handle of Linux in the place of the text) and `l4-scan` (`late-scan` with the folder rule of 028 for the held records, for its cost);
- the layouts `late-two`, `late-alt` and `late-plain` (the layouts `scan-two`, `scan-alt` and `scan-plain` of 028 behind 41 links `fill/fNN` at rest that every attempt walks first), `late-wide` (`late-two` with `PROBE_WIDE` links at rest between the two moving links in the order of the records) and `scan-n` (`PROBE_N` workflow files that are all links);
- the command `premise-handle` (a link is replaced again and again and asked each time for its number, its text, its change date and its file handle; with `PROBE_ASK_EVERY=k` only every k-th link is asked; with `PROBE_FID=1` the call is made again with `AT_HANDLE_FID` where the plain one is refused);
- `cost` also prints the most descriptors at an end check (`PROBE_FDS=1`, counted in `/dev/fd`), the largest resident set of the process, and the calls that gave another answer than the first; a record keeps its text at its own length unless `PROBE_KEEP_BUFFER` is set;
- `swap` with `PROBE_ATTEMPTS=1` makes one attempt for a call, as the swap cases of the design do, and with `PROBE_BURST=n` its swapper rests after every n moves until two calls more have returned. These two were added after container run 2 had started, so the lines of the runs 1 and 2 do not print them;
- the command `premise-back` (a second thread replaces one link as fast as it can, with two texts in turn; the reader holds the link, waits until three replacements more were counted, holds it again, and counts how often the number, the text and the change date of the first hold came back; with `PROBE_ASK_FOLDER=1` the folder of the link is asked before every hold, and with `PROBE_NLINK=1` a hold whose handle gives the link count 0 is made again, at most sixteen times);
- `swap` prints, from run 3 on, `gone_rule` (whether `PROBE_NLINK` was set) and the holds that gave a link without a name under that rule.

What `probe-2.diff` adds. Of design review 1, taken over as it was:

- `PROBE_TICK_NS=<n>` cuts every change date that a reader takes from a handle down to a whole number of ticks of `n` nanoseconds: the stand-in for a kernel before 6.13;
- `PROBE_LOAD=<n>` starts `n` threads that each write one small file in the base folder again and again and ask for it to be on disk, while a `swap` runs;
- a reason for every attempt that did not hold, printed for the refused calls as `refused calls by the reasons of their two attempts`: 1 no link at a hold, 2 sixteen holds gave nothing, 3 a known number with another text, 4 a known number with another change date, and for the end check 11 a late hold, 12 another number, 13 another change date, 14 another text, 15 no link or an error, 16 sixteen holds without a text, 17 a held link with another number.

Of iteration 2:

- `PROBE_NLINK=2` is the rule of the link count as R2 has it now: a late hold is made again only when its number is that of a record that is not held, or of no record while the attempt already has 40 (the function `gone_counts`). `PROBE_NLINK=1` stays the rule of iteration 1, for every link. `gone_rule=` in a line of `swap` is now that mode, 0, 1 or 2;
- `late_holds_taken` in a line of `swap`: the late holds that were used as they are;
- the line `refused calls right after a refused call`, which with `PROBE_ATTEMPTS=1` counts what case 24 forbids; and the reasons are recorded for a call of one attempt too, with 0 as the second.

The names in the output are those of iteration 1: `holds_of_a_link_without_a_name` counts the late holds that were made again.

A *call* of a reader in `swap` is a scan as 137 makes it, with a second attempt when the first was out of date, unless the line says `attempts=1`; `REFUSED` is a call whose attempts were all out of date. `paced=0` is a swapper that never waits, unless the line names a burst; `paced=1` makes one move and the next when two calls more have returned.

### The machines

- The Mac of the loop: macOS 27.3.1 (build 26C91), 12 processors, APFS. It was loaded by other sessions while the runs were made, so its times are upper bounds.
- Linux: `docker run --rm --name pero-linux-design1-033` with the image `ubuntu:26.04`, the kernel 7.0.12-linuxkit, 12 processors, the user `pero` (id 1001) with a limit of 1024 descriptors; `/e` and `/e2` are the volume `pero-linux-ext4` (ext4, mounted twice), `/t` is tmpfs, `/tmp` is the overlayfs of the container. The probe was built into `/tgt/u033/t` and cleared with `cargo clean` at the end of each run.
- macOS 26: no machine of the loop. The lines of run 53090826004 of `check-macos` (the merged change of 036) were handed to this session by the main session while the design was written; they are E1 to E6 in section 2 of the specification. Nothing of this design ran there.

### The runs

The outputs are in `probe/out/`; the specification, section 2, has what each means.

- **Container run 1** (`probe/run/outer.sh` and `inner.sh`, output `probe/out/linux-r1.out`): the premise of a file handle on ext4, tmpfs and overlayfs; the attempt with every link held (`scan-two`, `scan-alt`); `late-two` with the three readers on ext4 and with two on tmpfs and overlayfs; `late-alt` with the three readers on ext4; three paced runs; the costs. The command, from the root of the worktree: `docker run --rm --name pero-linux-design1-033 -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-ext4:/e2 -v pero-linux-target-137:/tgt --tmpfs /t:exec,mode=1777 -v "$PWD":/src:ro ubuntu:26.04 bash /src/target/design1-033/linux/outer.sh r1`. It took 44 minutes.
- **Container run 2** (`outer2.sh` and `inner2.sh`, output `probe/out/linux-r2.out`), the same command with `outer2.sh r2`: the file handle with `AT_HANDLE_FID` on overlayfs; the premise of the change date with every second and every fourth link asked; the readers at rest; `late-alt` and `late-two` with the change date and with the walk of 137; `late-wide`; the scan of 9 999 links with the text of a record at its own length. It took 37 minutes.
- **Container run 3** (`outer3.sh` and `inner3.sh`, output `probe/out/linux-r3.out`), the same command with `outer3.sh r3`: `premise-back` on ext4, tmpfs and overlayfs, four times each (as it is, with the folder asked, with the rule of the link count, with both); and, with one attempt for a call and without the rule, the swapper in bursts of 1 001 moves against the layouts of the cases 20, 21, 23 and 25, and the swapper that never rests against the same. It took 4 minutes.
- **Container run 4** (`outer4.sh` and `inner4.sh`, output `probe/out/linux-r4.out`), the same command with `outer4.sh r4`: the attempt as the design has it at the end, with the rule of the link count (`PROBE_NLINK=1`) in every line. At rest on the three file systems; `late-alt`, `late-two` (ext4 and overlayfs) and `late-wide` with two attempts for a call and a swapper that never rests; `late-alt` and `late-two` paced; and twelve of the thirteen runs of run 3 with one attempt for a call, in bursts and never resting. It took 14 minutes. No run of the four gave a line `BUILD FAILED` or an exit code other than 0.
- **The Mac** (output `probe/out/mac.out`, put together from the lines of the single runs): the premise, `late-two`, `late-wide` and `late-alt` (with `PROBE_ALT` set to the path of the folder behind `/System/Volumes/Data`) with `late-scan`, not paced; the costs of `scan-100`, `scan-100links` and `scan-n` with `old-scan`, `late-scan` and `latect-scan`; `premise-back` with 20 000 pairs; and, with one attempt for a call and `latect-scan`, `late-two` and `scan-alt` with the swapper in bursts and with the one that never rests, each without and with the rule of the link count.

The runs of iteration 2. The container was started as before, with `--init` and the name of this iteration: `docker run --rm --init --name pero-linux-design2-033 -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-ext4:/e2 -v pero-linux-target-137:/tgt --tmpfs /t:exec,mode=1777 -v "$PWD":/src:ro ubuntu:26.04 timeout <seconds> bash /src/target/design2-033/linux/outer5.sh <run> <inner script>`, from the root of the worktree, with 2400 seconds for run 5 and 3300 for run 6. `outer5.sh` does the setup as the root of the container and runs the inner script as the user `pero`; it also prints the mounts, which is how the one ext4 device under all four volumes was read (`254:1 … /dev/vda1` for `/cargo`, `/e`, `/e2` and `/tgt`).

- **Container run 5** (`outer5.sh` with `r5 inner5.sh`, output `probe/out/linux-r5.out`): finding 2. The paced swapper against the attempt while four processes, each a loop of `dd` with `conv=fsync`, keep the journal of the volume busy; the load ends when the script makes the file `stop-load`, and by a time limit of its own. Every link held: two links with the rule of iteration 1 (twice) and of iteration 2 (three times), with two attempts for a call, and the same with one attempt (once and three times); one link under two mounts, and two links on overlayfs, with each rule. Behind 41 links: two links with the rule of iteration 2 (twice) and of iteration 1, one link under two mounts, and two links with one attempt for a call. 200 000 calls each. It took 6 minutes. M18 of the specification.
- **Container run 6** (`outer5.sh` with `r6 inner6.sh`, output `probe/out/linux-r6.out`): the attempt with the rule of iteration 2 on a volume that the run did not load. At rest on ext4, tmpfs and overlayfs; paced and never resting with two attempts for a call; one attempt for a call in bursts and never resting, for the layouts of the cases 20, 21, 23, 25 and 26; and the change date cut to a tick of 4 milliseconds, for one link under two mounts and for two links behind 41 links, with the attempt and with the walk of 137, and once each in bursts. It took 9 minutes. M16, M19 and M20 of the specification. Neither run gave a line `BUILD FAILED` or an exit code other than 0, and both ended with `cargo clean` and an empty `/tgt/u033`.
- **The Mac** (output `probe/out/mac-2.out`, put together from the lines of seven single runs, each with the command in a remark): with the rule of iteration 2, one link under a second path in bursts and never resting, held and behind 41 links; two links, both held, paced with one attempt for a call, which is case 24; two links in bursts; and two links behind 41 links, paced, with two threads of load. The probe was built into `target/design2-033/build` and cleared with `cargo clean`.

What the runs of iteration 2 did not do: other sessions were building on the same ext4 device while run 6 ran, so “a volume that the run did not load” means no more than it says.

The runs of iteration 3. No probe was built or run: the rule that iteration 3 states is the one that the probe of the runs 3 to 6 had. What was asked is what a symbolic link at rest counts (M22 of the specification).

- **Container run 7** (`outer7.sh` with `r7`, which runs `inner7.sh` as the user `pero`; output `probe/out/linux-r7.out`): on ext4, tmpfs and overlayfs a link is made and asked with `stat` for its link count, and a second link is renamed over it and asked again. The count was 1 in all six answers. The command, from the root of the worktree: `docker run --rm --init --name pero-linux-design3-033 -v pero-linux-ext4:/e --tmpfs /t:exec,mode=1777 -v "$PWD":/src:ro ubuntu:26.04 timeout 300 bash /src/target/design3-033/linux/outer7.sh r7`. Nothing was built, so the volumes `pero-linux-cargo` and `pero-linux-target-137` were not mounted. It took less than a second, and the exit code was 0.
- **The Mac** (output `probe/out/mac-3.out`, with the five commands as remarks): the same on APFS, with `ln -s`, `mv -f -h` and `stat -f`. The count was 1 in both answers.

What these runs are not: `stat` asks as the question about an entry asks, by the name; no handle was asked in this iteration. That a handle of a link at rest gives the same count is what the runs at rest of the iterations 1 and 2 say (no scan at rest asked a question more with the rule than without it), and it is the count of the same object.

Two things that the runs showed and that are not in a statement:

- In the layout `late-two` on ext4 the reader with number and text alone gave no mix in 500 000 calls although 62 of 100 calls were answered with both links replaced about ten times during the attempt. On overlayfs the same layout gave 10 mixes in 300 000 calls (2 in the repeat of run 2), and `late-alt` on ext4 gave 127 959 in 500 000. The difference is timing, not a rule: `late-two` needs two moves between two checks that follow each other within a few microseconds, and `late-alt` needs one; a move takes about 6 microseconds on this ext4. With the change date none of the three layouts gave a mix.
- The reader `latefh-scan` on overlayfs in run 1 refused all 300 000 calls: without `PROBE_FID` it gets no file handle there, and a reader that has none refuses every attempt with a link that is not held. That line says nothing about the design.

## The lines of the macOS run of 036

The board row promised this design the line of the system, the four premise lines and the nine lines of the swap cases from the macOS run report of 036. They arrived from the main session during the design, as read from the log of run 53090826004 (macOS 26.7.3, build 25G342, image `macos-26-arm64`, 3 processors). They are in the specification, section 2, as E1 to E6, each with what it means for this design: the question of the end check for a held link answered every time (E2); a hold loses its text under a replacement, up to fifteen times in a row (E3); a held link keeps its number and no new link gets it (E4). They are evidence, not a premise of a statement: every statement of section 5 holds as written on Linux and on macOS 27, and H7 says what is different on macOS 26. Should the design reviewer get lines that differ from E1 to E6, the place to correct is that list.

## Open points

The state after iteration 3. Section 15 of the specification has the full list of what was not verified.

- **The run on macOS 26.** Nothing of this design ran there. The publish session makes one run of `check-macos` on the pushed branch (specification, section 7, V1 to V6). It is read for three things: that an attempt on a tree at rest holds there every time, on which the end of every round stands; what share of the attempts inside a burst holds there; and the rule of case 24, that one move of a held link costs at most one attempt, on a system where a hold can lose its text under a replacement. When that run has its seven lines of the swap cases and the line of the system, they go to the board, and whoever reads them compares them with E1 to E6 of section 2 of the specification.
- **The first limit of section 13 of the specification:** a link after the fortieth on a file system that gives a file number again. On a kernel from 6.13 on it is a measurement on one kernel, 7.0.12, and no proof: no run gave a mix. On a kernel before 6.13 it is wide, by a stand-in and not by a run on such a kernel: a mix in 14 to 21 of 100 calls for one link under two mounts behind 41 links under a swapper that never rests, where the walk of 137 gives 2 to 3. The row `039-platform-link-handle` would close it on Linux; the person decides, and both design reviews recommend to build it at ordinary priority and not to hold 138 for it.
- **No kernel before 6.13 was run.** The loop has none. The runner of the pull request check may be one: the publish session reports from that log the line of the system, the lines of the cases 25 and 26 and their lines `did not run` and `did not check` (specification, V3). Case 26, the layout that shows the limit most, does not run there, because the temporary folder of that runner has no second path; a count of 0 from case 25 is not “the limit is empty on that kernel”.
- **One slow replacement of a link after the fortieth** can cost both attempts of a caller: 31 to 101 of 200 000 calls under the load of run 5, none on a volume that the run did not load, none on APFS. Stated as a limit, not closed. Why a replacement lasts on ext4 is the reading of design review 1 and was not traced; how long it lasts under another load, on another disk, or on xfs or btrfs, is not known.
- **Case 24 itself was not run,** because the type does not exist. The reader of the probe with one attempt for a call stands for it: under the load of run 5 no attempt that was out of date followed another in 600 000 calls, and on the Mac none in 200 000.
- **xfs, btrfs and network mounts** were not measured.
- **The frozen targets of `pero-config`** were not run against the attempt. That is the first thing 138 does; its design also checks that the link which its paced cases 25, 26 and 29 move is among the first 40 of an attempt in its order of walks.
- **A listing under a replacement** was not measured on any system, and the run of 036 on macOS 26 has no line for it. The specification puts the names of a listing outside H1 and says no more.
- **What the probe does not have.** The mark of an attempt (Q8) and the item type of a listing (Q3) were not run; they are held by the acceptance case 14 and the unit cases 56, 57 and 64. The end check of the probe makes up to sixteen holds of a link that is not held when a hold has no answer for its text, where the specification makes one (C2); no hold was without an answer in any run (`no_text=0` in every line), so the numbers are those of one hold.
- **A file system whose links count 0 while they are at rest.** The guard of the iterations 1 and 2, a question that counted more than 0, is gone (D19 of the specification). On such a file system an attempt that reads a link there after its fortieth record is out of date, every time: a stated refusal (G4, and a limit of section 13). None of ext4, tmpfs, overlayfs and APFS is such a one, by the direct question of this iteration; no other file system was asked, and what macOS 26 and the two runners count for a link at rest is not known. Unit case 66 holds the statement against the double, and no run showed it. Should a runner be such a volume, the fixed cases 4, 8, 12 and 13 fail there and name `OutOfDate`.
- **The question in front of the hold** was run by design review 2 alone, with a program of its own (M21 of the specification); the design did not repeat it. No scan was ever run with the guard, by the design or by a review.
- **The acceptance target was not written out.** The swapper in bursts and the paced one ran in the probe (M16 and M18 of the specification); the seven swap cases themselves are first run when the acceptance test author and the developer have written them.

## Leftovers

Nothing was deleted with `rm`, and nothing outside the worktree and the two Docker volumes below was written. What stays:

- In the worktree, below `target/design1-033/`, which git ignores and which goes with the worktree: `probe/` (the scratch copy of the probe with the additions of this design), `build/` and `build2/` (its build folders on the Mac, cleared with `cargo clean`), `linux/` (the eight scripts; `probe/run/` of this folder has copies), `mac/` (the test trees of the Mac runs, some tens of thousands of small links and files in `ph`, `ph2`, `pb1`, `s1` to `s3`, `b1` to `b8` and `c1` to `c16`), the logs `build-mac.log` to `build-mac8.log`, the outputs `linux-r1.out` to `linux-r4.out`, `mac-late-wide.out`, `mac-late-alt.out`, `mac-premise.out`, `mac-burst.out` to `mac-burst4.out` and `mac-free1.out` to `mac-free4.out` (`probe/out/` of this folder has their lines), and `036-spec.md` (a copy of the specification of 036 as merged).
- On the Docker volume `pero-linux-ext4`: the folder `design1-033` with `r1` to `r4`, the test trees of the four container runs. They can only be removed with `rm` inside a container, so they stay.
- On the Docker volume `pero-linux-target-137`: the folder `u033`, empty after `cargo clean` (each run ends with `ls -A /tgt/u033`, which printed nothing).
- No container, image, volume or network was made or left. No process of this session is running.

Of iteration 2, on top of the above, which is as it was:

- In the worktree, below `target/design2-033/`: `probe/` (the scratch copy of the probe of design review 1 with the additions of iteration 2; `probe/probe-2.diff` of this folder has the difference), `build/` (its build folder on the Mac, cleared with `cargo clean`), `linux/` (the three scripts; `probe/run/` has copies), `out/` (the outputs of the two container runs, of the build and of the seven Mac runs; `probe/out/` has their lines) and `mac/` with `m1` to `m7`, the test trees of the seven Mac runs. Nothing was written into `target/design1-033/` or into `target/dr1-033/`, the scratch folder of the design reviewer.
- On the Docker volume `pero-linux-ext4`: the folder `design2-033` with `r5` and `r6`, the test trees of the two container runs; `r5` also has the four small files `load1` to `load4` of the load and the empty file `stop-load`. They can only be removed with `rm` inside a container, so they stay.
- On the Docker volume `pero-linux-target-137`: the folder `u033`, empty after the `cargo clean` of each run.
- No container, image, volume or network was made or left. No process of this session is running.

Of iteration 3, on top of the above, which is as it was:

- In the worktree, below `target/design3-033/`: `linux/` (the two scripts `outer7.sh` and `inner7.sh`; `probe/run/` has copies), `out/linux-r7.out` (`probe/out/` has a copy) and `mac/rest/` with one symbolic link, `l`. Nothing was built, so there is no build folder. Nothing was written into the scratch folders of the earlier iterations or of the design reviewer.
- On the Docker volume `pero-linux-ext4`: the folder `design3-033` with `r7`, which holds one symbolic link, `l`. It can only be removed with `rm` inside a container, so it stays.
- The volumes `pero-linux-cargo` and `pero-linux-target-137` were not mounted in this iteration. The link on the tmpfs and the one on the overlayfs of the container went with the container.
- No container, image, volume or network was made or left. No process of this session is running.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 3, before any code of the task exists. The task branch was first updated with main by an ordinary merge, which was clean: the merge commit is `ddf2bb7`. The merge base was `07828a7`, so the merge brought six tasks of main (036, 037, 201, 027, 152 and 231), with changes of `crates/pero-platform` by 036 among them; the main session had named `e354354` as the base.

### The files

All of them are new, and all are in `tests/acceptance/tests/platform_attempt/`. No other file under `tests/acceptance/` changed: no file of another target, not `tests/acceptance/Cargo.toml` (Cargo finds the target by its `main.rs`; the manifest lists no target), and nothing under `tests/acceptance/src/`.

| File | Tests | What it holds |
| --- | --- | --- |
| `main.rs` | 0 | The comment of the target with the rules T1 to T9, and the modules |
| `support.rs` | 0 | The conventions of `test-cases.md`: the folder with its two texts, `dir`, `file`, `link`, `put`, `remove`, the guard of a mode, the fill, the question whether the volume gives a number again, the lines `did not run` and `did not check`, and the checks of an answer (`Place(p; n)`, `File`, `Folder`, `Io(K)`, `IoAs(q)` and one for each variant that a case names) |
| `support/mounts.rs` | 0 | A copy of the one of `platform_walk`: `/proc/self/mountinfo` and the second path of a folder |
| `support/swap.rs` | 0 | The two swappers of T5, the reader and its verdicts (T6), the rounds, the floors, the lock and the lines (T7) |
| `at_rest.rs` | 2 | The cases 1 and 2 |
| `places.rs` | 3 | The cases 3, 4 and 14 |
| `folders.rs` | 2 | The cases 5 and 6 |
| `end_check.rs` | 2 | The cases 7 and 8 |
| `two_paths.rs` | 3 | The cases 9, 10 and 13 |
| `bounds.rs` | 2 | The cases 11 and 12 |
| `swapped.rs` | 7 | The cases 20 to 26 |

The target has 21 tests, one for each case of kind A:

| Case | Test |
| --- | --- |
| 1 | `at_rest::case_01_a_walk_of_a_text_and_what_it_gives` |
| 2 | `at_rest::case_02_texts_that_are_refused_and_errors_that_are_answers` |
| 3 | `places::case_03_the_entry_of_a_folder_at_a_place` |
| 4 | `places::case_04_the_count_of_links_goes_on_below_a_place` |
| 5 | `folders::case_05_the_listing` |
| 6 | `folders::case_06_whether_a_folder_may_be_entered` |
| 7 | `end_check::case_07_the_end_check_of_links_that_are_held` |
| 8 | `end_check::case_08_the_end_check_of_a_link_that_is_not_held` |
| 9 | `two_paths::case_09_one_link_under_two_spellings` |
| 10 | `two_paths::case_10_one_link_under_a_second_path_of_its_folder` |
| 11 | `bounds::case_11_the_bound` |
| 12 | `bounds::case_12_ten_thousand_links_in_one_attempt` |
| 13 | `two_paths::case_13_one_link_under_a_second_path_of_its_folder_after_the_fortieth_link` |
| 14 | `places::case_14_a_place_of_another_attempt` |
| 20 | `swapped::case_20_one_link_above_a_tree` |
| 21 | `swapped::case_21_two_links_that_each_go_there_and_back` |
| 22 | `swapped::case_22_one_link_under_two_spellings_replaced` |
| 23 | `swapped::case_23_one_link_under_a_second_path_replaced` |
| 24 | `swapped::case_24_one_move_costs_at_most_one_attempt` |
| 25 | `swapped::case_25_two_links_that_each_go_there_and_back_after_the_fortieth_link` |
| 26 | `swapped::case_26_one_link_under_a_second_path_replaced_after_the_fortieth_link` |

The cases 40 to 66 (unit), 70 to 72 (review) and 73 to 75 (integration and publish) are not in the target.

### What the tests use of the interface

The names and signatures of section 4 of the specification, and nothing beside them: `WalkAttempt::new`, `walk`, `entry`, `list`, `enter`, `holds`; `Place::path`, `Place::links`, `Clone`, `==` and `Debug` of a place; the ten public fields of `Found`, `is_file`, `is_folder` and `Debug`; `Listing` as an iterator whose item is written out as `Result<OsString, AttemptError>`; and of `AttemptError` the variants `NotAbsolute`, `Io`, `TooManyLinks`, `OutOfDate`, `TooManyKept`, `NotAName` and `OtherAttempt` with their fields, `Debug` and `Display`. No test matches the error exhaustively, and none names `ForeignLink`, `UnreadableLink` or `NoFollowMount`. Of what is on main the target uses `pero_platform::walk_path` (case 1), `current_uid`, `EntryKind`, `Platform::current()` and `pero_acceptance::wait_for`.

The target does not compile on the branch until the type exists. `cargo fmt --all -- --check` passes on the branch with the new files.

### How the tests read the specification

- *The verdict of a call* (T6, and the paragraph above case 20). A step that answered `OutOfDate` makes the call out of date. After any other step that failed, by an error or by an entry that is not what it must be, the attempt is still ended with `holds()`: false is out of date, and true is not allowed, with the text of the step. `holds()` is called in every call, whatever came before.
- *The folder that a case asks about* before its first round or part (the cases 9, 10, 13, 22, 23, 25 and 26) is the folder of that first round or part, and it is then used for it. Case 22 leaves the empty file `casecheck` in it, and the cases 13, 25 and 26 the folder `number-again`; no answer reads either.
- *The second path* of a folder in `t` (the cases 23 and 26) is found from the folder without its links, `c`, as in the cases 10 and 13.
- *The line of the system* on Linux ends with `its mount <mount point>, type <file system type>, options <options>`. T7 names these three values and no source, so the source that the line of `platform_walk` has is left out. The folder in the line is the folder without its links.
- *The mix* is named in the lists of every case that can give one (21 to 26), so that a failure says “the mix”. It is an allowed answer in the cases 25 and 26 alone, where the volume gives a number again, and only there the line has `K times the mix`.
- *The reader thread is never joined* (T7): a call that never returned would hold the join. On every path but the watchdog it has handed over its result before the round ends, which is the last thing it does. The swapper is joined in every round, after `wait_for` saw its mark. So one thread of a round can be alive for a moment after its round, and after a watchdog until the process ends; no other thread and no process is left.
- *As the user id 0* the cases 5 and 6 write their line of T9 and skip the one step that a mode cannot close. Nothing was run as the user id 0.

Nothing was written to `docs/open-questions.md`: the points above are readings of sentences that the specification has, and none decides something that the concept leaves open.

### The stand-in

The target was run against a stand-in of the design, in a scratch copy of the tree at the merge commit under `target/acc-033/src/`, which git ignores: a module of some 760 lines in the scratch copy of `pero-platform` with the five public types of section 4, the questions Q1 to Q8, the records R1 to R7, the states and the end check, on top of the parts, the link rules and `hold_link` that main has; `HeldLink` got the change date there (K1). It is not the implementation of the task, it has no unit test, and nothing of it is committed. The developer does not get it and does not need it.

A variable of the environment switched deliberate faults on in the stand-in, one or more at a time, without a new build. The faults, each by what it breaks:

| Fault | What the stand-in does wrong |
| --- | --- |
| `no-end-check` | The end check is left out: `holds()` is true unless the attempt is out of date |
| `held-unchecked` | The end check skips the held records |
| `unheld-unchecked` | The end check skips the records that are not held |
| `unheld-number-only` | The end check of a record that is not held compares the number alone, not the text and the change date |
| `no-ctime` | The change date is compared nowhere, in the walk (R3) and at the end check (C2) |
| `end-late-ok` | The end check takes a late hold of a link that is not held |
| `late-used` | A late hold of a link that is not held is used in the walk (R2, case 3, left out) |
| `late-all` | Every late hold is made again, also of a held link: the rule of iteration 1 |
| `old-condition` | A hold is late only when the question about the entry had counted above 0: the condition of iteration 2 |
| `hold-41` | The first 41 records are held |
| `hold-all` | Every record is held |
| `r3-skip` | R3, case 3, is left out: a number of a record that is not held answers from the record, whatever the text and the date |
| `second-path-unkept` | The second walked path of a held record is not kept (R3, case 1) |
| `kept-refused` | A kept path that is crossed again is refused when the attempt keeps as many paths as its bound |
| `bound+1` | The bound is off by one: `bound + 1` kept paths are no error |
| `full-not-sticky` | A full attempt answers the next call as an open one |
| `x1-not-sticky` | An attempt that is out of date answers the next call as an open one, and its end check is made |
| `error-records-dropped` | The records of a walk that failed are dropped |
| `other-place` | A place of another attempt is taken |
| `eq-no-mark` | Two places are equal by path and count alone |
| `place-after-name` | `entry` judges the name before the place (Q5) |
| `state-after-place` | The place is judged before the state (Q5) |
| `names-ok` | `entry` refuses no name |
| `entry-count-0` | `entry` starts its count of links at 0 |
| `enter-ok` | `enter` asks nothing and is `Ok` |
| `list-dots` | A listing gives `.` and `..` too |
| `list-path` | The error of `list` has another `path` |
| `item-error-dropped` | An error of an item of a listing is dropped |
| `path-wrong` | The field `path` of an error of a walk is not what the call asked |
| `mode-raw` | `Found::mode` is the whole mode |
| `size-0` | `Found::size` is 0 |
| `astray` | The place of a `walk` has the text that was given as its path, so later questions let the system follow its links (H6) |
| `sticky-next` | The attempt after one that did not hold is out of date from its start |

### What was run against the stand-in without a fault

Every run below is the whole target with `--nocapture`, 21 tests, against the stand-in with no fault. Every one of them passed: no test failed in any run, and no round was ended by the watchdog.

**macOS 27.3.1 (build 26C91), APFS, 12 processors: 9 runs, each `21 passed`.** Five runs one after the other, 65 to 95 seconds each, and four runs side by side as four test programs, 164 to 165 seconds each. Lines beside those of the swap cases: `platform_attempt: case 5 did not check: the volume takes no name that is not UTF-8` in every run, and no other: the cases 9, 10, 13, 22, 23 and 26 ran, and the cases 13, 25 and 26 wrote no `did not check`, because APFS gives no number again. The line of the system, with the folder written here as `<c>`: `platform_attempt: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <c>`.

The lines of the swap cases of the first run, which ran alone:

```
platform_attempt: case 20: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 27332 moves, 20806 times a.yaml=1,b.yaml=1, 20811 times a.yaml=2,b.yaml=2, 8383 times out of date
platform_attempt: case 21: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 45087 moves, 4393 times m.yaml=1,w.yaml=1, 13920 times m.yaml=2,w.yaml=1, 9018 times m.yaml=2,w.yaml=2, 22669 times out of date
platform_attempt: case 22: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 59323 moves, 2635 times x.yaml=1,y.yaml=1, 2740 times x.yaml=2,y.yaml=2, 44625 times out of date
platform_attempt: case 23: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 59474 moves, 2664 times x.yaml=1,y.yaml=1, 2576 times x.yaml=2,y.yaml=2, 44760 times out of date
platform_attempt: case 24: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 17490 moves, 11683 times m.yaml=1,w.yaml=1, 23665 times m.yaml=2,w.yaml=1, 11972 times m.yaml=2,w.yaml=2, 2680 times out of date
platform_attempt: case 25: 5 of 5 rounds passed; the numbers of the reader: 10000 calls returned, 103881 moves, 46 times m.yaml=1,w.yaml=1, 855 times m.yaml=2,w.yaml=1, 52 times m.yaml=2,w.yaml=2, 9047 times out of date
platform_attempt: case 26: 5 of 5 rounds passed; the numbers of the reader: 10000 calls returned, 106025 moves, 92 times x.yaml=1,y.yaml=1, 99 times x.yaml=2,y.yaml=2, 9809 times out of date
```

Over the nine runs, the moves and the calls that were out of date, as the least and the most of a run (the calls are the floor times the rounds in every run: 50 000, and 10 000 in the cases 25 and 26):

| Case | Moves | Out of date | Out of date, of the four runs side by side |
| --- | --- | --- | --- |
| 20 | 27 252 to 36 830 | 8 196 to 21 316 | 20 598 to 21 316 |
| 21 | 44 904 to 58 868 | 22 141 to 23 436 | 22 141 to 22 567 |
| 22 | 58 759 to 85 880 | 43 988 to 47 718 | 43 988 to 47 116 |
| 23 | 59 382 to 83 450 | 43 970 to 48 306 | 43 970 to 45 455 |
| 24 | 16 838 to 20 226 | 2 312 to 9 875 | 7 663 to 9 268 |
| 25 | 103 881 to 142 354 | 9 047 to 9 452 | 9 163 to 9 183 |
| 26 | 105 933 to 145 309 | 9 619 to 9 811 | 9 619 to 9 650 |

In case 24 the share of calls that were out of date rose from 5 to 20 of 100 under the load of other test programs, and no two followed each other in any of the 450 000 calls.

Later in the step, beside three programs that ran with a fault, the swap cases ran once more without one (`7 passed`, 174 seconds), and case 26 ran once alone (`1 passed`, 16.9 seconds for its five rounds, under a load average of 35 to 44 from other sessions).

**Linux 7.0.12-linuxkit, in a container of `ubuntu:26.04`, as the user id 1001, 12 processors, 1 024 descriptors.** One container made all runs: one run on ext4 and one on tmpfs side by side, then twice two runs on ext4 and two on tmpfs side by side as four test programs, and then the swap cases alone on ext4 in four test programs side by side.

*ext4, with the temporary folder below `/e` and the same volume at `/e2`: 5 runs of the whole target, each `21 passed`, 62 to 73 seconds each.* The line of the system: `platform_attempt: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/acc-033/tmp/<folder>; its mount /e, type ext4, options rw,relatime`. Lines beside those of the swap cases, in every run: `did not run: the volume of the temporary folder tells case apart` for the cases 9 and 22, and `did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass` for the cases 13, 25 and 26. The cases 10, 13, 23 and 26 ran, and case 5 checked the name that is no UTF-8. The lines of the swap cases of the first run:

```
platform_attempt: case 20: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 542698 moves, 955 times a.yaml=1,b.yaml=1, 863 times a.yaml=2,b.yaml=2, 198182 times out of date
platform_attempt: case 21: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 977170 moves, 278 times m.yaml=1,w.yaml=1, 1517 times m.yaml=2,w.yaml=1, 389 times m.yaml=2,w.yaml=2, 197816 times out of date
platform_attempt: case 23: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 1386390 moves, 781 times x.yaml=1,y.yaml=1, 807 times x.yaml=2,y.yaml=2, 198412 times out of date
platform_attempt: case 24: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 99929 moves, 25109 times m.yaml=1,w.yaml=1, 75087 times m.yaml=2,w.yaml=1, 49969 times m.yaml=2,w.yaml=2, 49835 times out of date
platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2872614 moves, 1282 times m.yaml=1,w.yaml=1, 2612 times m.yaml=2,w.yaml=1, 1319 times m.yaml=2,w.yaml=2, 0 times the mix, 34787 times out of date
platform_attempt: case 26: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 3050197 moves, 2654 times x.yaml=1,y.yaml=1, 2644 times x.yaml=2,y.yaml=2, 0 times the mix, 34702 times out of date
```

The four other runs, which ran two and two beside two runs on tmpfs:

| Case | Moves | Out of date | The mix |
| --- | --- | --- | --- |
| 20 | 395 502 to 416 653 | 163 708 to 172 282 of 200 000 | |
| 21 | 713 028 to 744 412 | 168 658 to 173 813 of 200 000 | |
| 23 | 1 036 408 to 1 142 510 | 175 345 to 198 792 of 200 000 | |
| 24 | 98 639 to 99 576 | 46 843 to 48 372 of 200 000 | |
| 25 | 1 994 857 to 2 170 074 | 35 828 to 36 115 of 40 000 | 0 in every run |
| 26 | 2 110 531 to 2 164 208 | 34 771 to 36 186 of 40 000 | 0 in every run |

*The mix was counted 0 times in the cases 25 and 26 in every run on ext4.* That is the count of this kernel, 7.0.12, against a stand-in, and it does not say that the first limit of section 13 of the specification is empty there or on another kernel: the layout of case 25 is the one that shows it least (specification, section 7).

*The swap cases alone on ext4, four test programs side by side, each `7 passed`, 94 to 96 seconds each,* while the container of another session worked on the same ext4 device. The mix was counted 0 times in the cases 25 and 26 in each of the four. Out of date: 85 520 to 147 599 of 200 000 in case 20, 152 569 to 158 733 in case 21, 164 562 to 186 719 in case 23, 33 538 to 47 868 in case 24 (for 68 542 to 95 816 moves), 27 935 to 33 219 of 40 000 in case 25 and 28 115 to 33 580 in case 26.

In case 24 on ext4 about every second move cost one attempt (some 47 000 to 50 000 calls out of date for some 99 000 moves in the whole runs), and no two calls that were out of date followed each other in the 1 800 000 calls of the nine programs. In the cases 20 to 23 the swapper in bursts makes several moves in the time of one call on Linux, so most calls are out of date there (43 to 99 of 100, by the load), and the answers come mostly from the rests; every round still saw both answers and ended by its floors, as D14 of the specification says it must.

*tmpfs, with the temporary folder below `/t`: 5 runs of the whole target, each `21 passed`, 31 to 36 seconds each.* The line of the system: `platform_attempt: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /t/tmp/<folder>; its mount /t, type tmpfs, options rw,nosuid,nodev,relatime`. Lines beside those of the swap cases, in every run: `did not run: the volume of the temporary folder tells case apart` for the cases 9 and 22, and `did not run: the temporary folder has no second path` for the cases 10, 13, 23 and 26. Case 25 wrote no `did not check`: tmpfs gives no number again, so the mix is not allowed there. The lines of the swap cases of the first run:

```
platform_attempt: case 20: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 1064636 moves, 1011 times a.yaml=1,b.yaml=1, 1085 times a.yaml=2,b.yaml=2, 197904 times out of date
platform_attempt: case 21: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 1987335 moves, 562 times m.yaml=1,w.yaml=1, 1247 times m.yaml=2,w.yaml=1, 640 times m.yaml=2,w.yaml=2, 197551 times out of date
platform_attempt: case 24: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 100011 moves, 45659 times m.yaml=1,w.yaml=1, 95094 times m.yaml=2,w.yaml=1, 49990 times m.yaml=2,w.yaml=2, 9257 times out of date
platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 5702541 moves, 2575 times m.yaml=1,w.yaml=1, 5220 times m.yaml=2,w.yaml=1, 2597 times m.yaml=2,w.yaml=2, 29608 times out of date
```

In the four other runs the calls that were out of date were 185 232 to 194 777 of 200 000 in case 20, 191 813 to 195 853 in case 21, 12 837 to 14 840 in case 24 and 30 996 to 31 297 of 40 000 in case 25.

After every run in the container the temporary folders of the runs, `/e/acc-033/tmp` and `/t/tmp`, were empty: every test removed what it made, also the tests that failed under a fault.

### What the faults showed

33 faults were switched on one at a time, and one pair, `astray` with `no-end-check`: an attempt that went astray gives an answer that no state has only when nothing refuses it afterwards. The fixed cases ran under 32 of them, all but `sticky-next`, on macOS, on ext4 and on tmpfs. The swap cases ran under the faults that touch what they hold, and under every fault that no fixed case had failed by, on each of the three.

**23 of the 33 faults failed at least one test; 10 failed none.** The cases that failed, by their numbers:

| Fault | Fixed cases, macOS | Fixed cases, ext4 | Fixed cases, tmpfs | Swap cases |
| --- | --- | --- | --- | --- |
| `mode-raw` | 1 | 1 | 1 | |
| `size-0` | 1, 3 | 1, 3 | 1, 3 | macOS: 20 to 26. ext4: 20, 21, 23 to 26 |
| `path-wrong` | 1, 2, 3, 4, 6, 7, 9, 11, 12, 14 | 1, 2, 3, 4, 6, 7, 11, 12, 14 | as ext4 | |
| `names-ok` | 3 | 3 | 3 | |
| `entry-count-0` | 4 | 4 | 4 | |
| `list-dots` | 5, 12 | 5, 12 | 5, 12 | |
| `list-path` | 5 | 5 | 5 | |
| `enter-ok` | 6 | 6 | 6 | |
| `no-end-check` | 7, 8, 9, 10, 11, 13 | 7, 8, 10, 11, 13 | 7, 8, 11 | macOS: 22, 23 and 26 at the first calls, 21 and 25 in some programs. ext4: 21, 23. tmpfs: 21, 25 |
| `held-unchecked` | 7, 8, 9, 10, 11 | 7, 8, 10, 11 | 7, 8, 11 | macOS: 22, 23. ext4: 21, 23. tmpfs: 21 |
| `unheld-unchecked` | 8, 13 | 8, 13 | 8 | macOS: 26. ext4: none. tmpfs: 25 |
| `astray` | 1, 4, 5, 7, 8, 9, 10, 11, 13 | 1, 4, 5, 7, 8, 10, 11, 13 | 1, 4, 5, 7, 8, 11 | With `no-end-check`, macOS: 20, 21, 22, 23, 26. ext4: 20, 21, 23, 26 |
| `kept-refused` | 11 | 11 | 11 | |
| `bound+1` | 9, 11, 12, 14 | 11, 12, 14 | 11, 12, 14 | |
| `full-not-sticky` | 11, 14 | 11, 14 | 11, 14 | |
| `other-place` | 14 | 14 | 14 | |
| `eq-no-mark` | 14 | 14 | 14 | |
| `place-after-name` | 14 | 14 | 14 | |
| `state-after-place` | 14 | 14 | 14 | |
| `error-records-dropped` | 7 | 7 | 7 | |
| `hold-all` | none | 12 | 12 | |
| `late-all` | none | none | none | ext4: 24, in 5 of 6 programs. tmpfs: 24, in 2 of 5. macOS: none, in 4 |
| `sticky-next` | | | | 24 on each of the three, at call 2 on macOS and at call 8 on Linux |

The differences between the systems are the cases that do not run everywhere: case 9 on macOS alone, and the cases 10 and 13 not on tmpfs.

**Every test fails under at least one fault, wherever it runs.** One fault for each, with where the failure came when it is not the first call:

| Case | A fault that fails it |
| --- | --- |
| 1 | `mode-raw` |
| 2 | `path-wrong` |
| 3 | `names-ok` |
| 4 | `entry-count-0` |
| 5 | `list-path`, `list-dots` |
| 6 | `enter-ok` |
| 7 | `error-records-dropped`, `held-unchecked` |
| 8 | `unheld-unchecked` |
| 9 | `held-unchecked` (macOS; the case does not run on the two Linux volumes) |
| 10 | `held-unchecked` |
| 11 | `kept-refused`, `full-not-sticky` |
| 12 | `list-dots`, `bound+1`; and `hold-all` where the process may open 1 024 descriptors: `entry` of the link number 1 022 then answers `Io` with “Too many open files” |
| 13 | `unheld-unchecked` |
| 14 | `other-place`, `eq-no-mark`, `place-after-name`, `state-after-place` |
| 20 | `astray` with `no-end-check`: `a.yaml=2,b.yaml=1` at call 16 on macOS, `a.yaml=1,b.yaml=2` at call 229 on ext4 |
| 21 | `no-end-check`, by the mix. On Linux in each of the five programs that ran without the end check of the held links, at the calls 12 to 147 of the first round. On macOS in 5 of 8 such programs: a mix comes there about once in 10 000 to 25 000 calls |
| 22 | `no-end-check`, at the first calls (macOS; the case does not run on the two Linux volumes) |
| 23 | `no-end-check`, at the first calls on macOS and at the calls 4 to 133 on ext4 |
| 24 | `sticky-next`; and `late-all` on Linux, as the table above says |
| 25 | `no-end-check` and `unheld-unchecked` on tmpfs, at the calls 21 and 3; on macOS `no-end-check` in 4 of 6 programs; on ext4 `size-0` alone, see below |
| 26 | `unheld-unchecked` and `no-end-check` on macOS, at the first calls; on ext4 `astray` with `no-end-check`, by an error `NotFound` in an attempt that held, in the fifth round, and `size-0` |

**On ext4 no swap case fails when the end check of the links that are not held is left out.** The volume gives a number again, so the cases 25 and 26 count the mix and allow it, as the specification says, and the cases 20 to 24 keep fewer than 41 links. What such a fault changes there is the count: with the correct stand-in the mix was counted 0 times in every one of the programs on ext4; with `unheld-unchecked` 1 501 times in case 25 and 20 629 times in case 26, of 40 000 calls each; with `no-end-check` 1 351 and 18 570 times; with `unheld-number-only` 5 and 570 times; with `no-ctime` 0 and 494 times. The fixed cases 8 and 13 fail under `unheld-unchecked` and `no-end-check` on ext4 too, and the cases 25 and 26 fail under them on tmpfs and on macOS.

**The cases 20 and 24 do not see a missing end check, by what they hold.** Case 20 moves one link above the whole tree, so every answer of one walk is an answer of one state; it fails when an attempt goes astray. Case 24 holds that one move costs at most one attempt, and without an end check no call is out of date at all.

### What no acceptance test catches

Ten faults passed all 21 tests on macOS, on ext4 and on tmpfs; on macOS the first program of `unheld-number-only` and the first of `no-ctime` lost a round of case 26 to the watchdog, which the last part of this section describes, and both passed when they ran again. Each breaks a rule that needs the double of the unit tests: a hold that is late, a link count that the test chooses, a number that comes back with another text or another change date, the count of the handles that are alive, a listing whose item fails. The unit cases of `test-cases.md` that hold each:

| Fault | Unit case |
| --- | --- |
| `late-used` | 60 |
| `old-condition` | 49, 60, 65, 66 |
| `end-late-ok` | 49 |
| `unheld-number-only` | 49 |
| `no-ctime` | 46, 49 |
| `r3-skip` | 46, 51 |
| `hold-41` | 44, 65 |
| `second-path-unkept` | 45, 50 |
| `x1-not-sticky` | 51 |
| `item-error-dropped` | 56 |

Two more are caught only in part. `hold-all` fails case 12 where the process may open fewer descriptors than the case has links, as in the container (1 024), and passed on the Mac of this step (1 048 576); unit case 44 holds it everywhere. `late-all`, the rule of iteration 1, fails case 24 on Linux in most programs and in none of four on macOS; unit case 65 holds it everywhere.

The two faults `unheld-number-only` and `no-ctime` show on ext4 as a count of the mix above 0 in the cases 25 and 26, as written above, and as nothing else.

### Two rounds that the watchdog ended

In one batch of four test programs side by side on macOS, which ran the swap cases under four of the faults that no test catches (`unheld-number-only`, `no-ctime`, `end-late-ok` and `second-path-unkept`), a round of case 26 was ended by the watchdog of 60 seconds in two of the four programs: round 3 with `1924 calls returned, 34843 moves, 47 times x.yaml=1,y.yaml=1, 38 times x.yaml=2,y.yaml=2, 1839 times out of date`, and round 4 with `299 calls returned, 13533 moves, 9 times x.yaml=1,y.yaml=1, 10 times x.yaml=2,y.yaml=2, 280 times out of date`, against the floors of 2 000 calls and 1 000 moves. No answer was named. The load average of the machine was 57 on its 12 processors right after that batch: other sessions were building, and the event daemon of the file system used more than four processors. The two other programs of the batch passed, and the two faults passed when they ran again in a batch of four.

This is the sentence of T4 and the row of the table of section 7, “a swap case was ended by the watchdog and names no answer, with calls and moves that still rise and with answers among them: a runner too slow for the floors”. A round of case 26 takes about 3.4 seconds on this Mac when the case runs alone (16.9 seconds for its five rounds, under a load average of 35 to 44), so the watchdog leaves it a factor of some 17; in those two rounds the calls returned 18 and some 120 times more slowly over the minute. It happened in two programs of that one batch and in no other run of this step, on macOS or in the container. The cases 25 and 26 are the ones with the least room, because one call of theirs crosses 41 links and more. Nothing in the tests was changed for it: the floors and the wait are those of T7.

### What a later step must know

*The developer.*

- The target compiles once `pero_platform` exports `WalkAttempt`, `Place`, `Found`, `Listing` and `AttemptError` from the root of the crate with the names, the fields and the signatures of section 4. It needs no new dependency: `tempfile` is in the manifest of the acceptance crate already.
- The files are frozen at the last commit of this step. A test that fails names its case, its step and the answer it got; a swap case that fails names the round, the call and the answer, and says `This failure names an answer: it is never flaky and is never run again`.
- Case 12 makes one attempt over 10 000 links. An implementation that keeps a descriptor for every link fails it wherever the process may open fewer descriptors than that, which is so in the container of this step (1 024); it passes where the limit is higher, as in the shell of the Mac of this step (1 048 576). The fortieth and the forty-first link themselves are told apart only by the unit cases 44 and 65.
- What the target does not hold, and the unit cases of `test-cases.md` do, is listed under “What no acceptance test catches” above. Those rows are the only check of their rules.
- A run of the whole target in a debug build took 65 seconds on macOS when it ran alone, and 62 to 73 seconds on ext4 and 31 to 36 on tmpfs beside one to three other test programs, against the stand-in. The swap cases take turns under one lock, and the fixed cases run beside them.

*The code reviewer.* The rules that only unit cases hold: the late hold of a link that is not held (R2, case 3; the unit case 60), the condition of a late hold (49, 60, 65, 66), the text and the change date of a link that is not held, in the walk and at the end check (R3, case 3, and C2; 46, 49, 51), the forty-first link (44, 65), the second path of a held link (45, 50), X1 (51) and the error of an item of a listing (56). A green acceptance target says nothing about them. That a late hold of a held link is used and not made again (65) is held by case 24 on Linux, in most runs and not in every one.

*The integration tester.*

- The lines to report are the line of the system, the seven lines of the swap cases and every line `did not run` and `did not check`. Against the stand-in they were: on macOS on APFS only `case 5 did not check`; on ext4 with its volume mounted twice `did not run` for the cases 9 and 22 and `did not check` for the cases 13, 25 and 26; on tmpfs `did not run` for the cases 9, 22, 10, 13, 23 and 26. So the cases 9 and 22 run on macOS alone, and the cases 10, 13, 23 and 26 run on Linux only where the temporary folder has a second path (row 74: `TMPDIR` below a volume that is mounted a second time).
- Where the volume gives a number again (ext4), the cases 25 and 26 count the mix and allow it, as the specification says. The count was 0 in every run of the correct stand-in on kernel 7.0.12, and it was 1 036 to 20 629 of 40 000 calls when the end check of the links that are not held was left out, and 0 to 570 when it compared the number alone or no change date. So on such a volume a missing end check after the fortieth link does not fail the cases 25 and 26; it shows in their count, and it fails the fixed cases 8 and 13 and, on tmpfs and on macOS, the cases 25 and 26 themselves. A count of 0 does not say that the first limit of section 13 is empty, and a count above 0 is not a failure by itself; a count in the thousands is worth a sentence in the report.
- Case 24 is the one case whose rule is about a count: no two calls in a row are out of date. It held in 450 000 calls on macOS, 1 800 000 on ext4 and 1 000 000 on tmpfs against the stand-in, alone and beside three other test programs, and while the container of another session worked on the same ext4 device.
- A round that the watchdog ends names no answer and writes `the watchdog of 60 seconds has passed while waiting for case N, round R: the reader of the swap to end`, and then the numbers of the reader. It happened twice in this step, in case 26 on macOS under a load average above 50 (“Two rounds that the watchdog ended”); section 7 of the specification says how such a line is read. On a loaded Mac the cases 25 and 26 are the first to meet it.
- The reader thread of a round is never joined (T7); see “How the tests read the specification”.

### What this step left, and its slips

Left in place, because only `rm` removes it:

- `target/acc-033/` in the task worktree, 31 MB, which git ignores: `src/` (the scratch copy of the tree at the merge commit with the stand-in and the two scripts of the container), the logs of the builds and of the runs, `faults/` and `runs/`. Its build folder `target/acc-033/build/` was cleared with `cargo clean` and is gone.
- In the Docker volume `pero-linux-ext4` the empty folders `acc-033/` and `acc-033/tmp/`. In the volume `pero-linux-target-137` the empty folder `u033a/`: its build folder was cleared with `cargo clean`. The builds in the container ran offline, so nothing was added to `pero-linux-cargo`.
- No container, image, volume or network was made or left, and no process of this step is running. `~/.pero` did not exist at the start and does not exist at the end.
- The tests on the Mac worked in the temporary folder of the system. It was not looked at, because it lies outside what this step may read; in the container the same tests left nothing, also after failures.

Slips of the rules of the loop:

- One command that only read logs was a pipe into `sed`, `sort` and `awk` with a `;` inside the `awk` program, against “one command per call, no `;`”. It changed nothing.
- To read the load after the two rounds that the watchdog ended, `uptime` was run three times and `ps` once over the processes of the whole machine. Nothing of another session was touched.

Nothing was pushed, no pull request was opened, no GitHub workflow was started, no `rm` was run, nothing ran as root on the Mac, and the `pero` binary was never started.

## Development 1

Development, iteration 1, on 2027-01-01. The branch was first merged with main 1b86457 (tasks 166 and 202); the merge was clean. No frozen test failed at any point, so nothing is handed to the specification review.

### The files

- `crates/pero-platform/src/attempt.rs`, new, 2506 lines, the unit tests from line 825 on: `WalkAttempt`, `Place`, `Found`, `Listing`, `AttemptError`, as section 4 of the specification writes them. It holds none of the texts `unsafe`, `target_os` and `libc::` (K2).
- `crates/pero-platform/src/sys/mod.rs`: `HeldLink` got the two fields of the change date, `changed_seconds` and `changed_nanoseconds`, filled in `hold_link` from the answer it already has. Nothing else (K1).
- `crates/pero-platform/src/lib.rs`: `mod attempt;`, the `pub use` of the five names, and the sentence of the crate comment (K3).
- `crates/pero-platform/src/walk.rs`: the machinery of the walk is shared and not copied (K4). What the attempt uses became `pub(crate)`; `About` and `Seen` carry the size and the dates; `Ask` got the listing of a folder; a new private trait `Links` stands between `step` and the book of links, with the walk's own `Kept` as its first implementation; the tail of `step` is the function `cross`; `hold` takes a condition that says which answer is made again. The unit cases of 028 and 036 keep their names and their assertions.
- No manifest changed and no dependency was added (K5).

### The readings taken where the specification leaves room

- **A hold that is made again.** `hold` of the walk is called with the condition “the link count is 0 and the number is not that of a held record of this attempt”. So a late hold is the answer for a held record and is made again, up to 16 times, for a number that is not held and for a new link. For a new link while the attempt has fewer than 40 records the late hold is also used as it is: the condition is the one of R2 and D19, read by the count of records before the hold. The link count of a question (`symlink_metadata`) is never read.
- **The bound before the link is opened (R6).** The bound is compared with the count of kept paths before the hold, so a full attempt opens nothing.
- **The order of the end check (C4).** Every kept path carries a running number; the end check sorts by it. A second walked path of a held link is a kept path of its own and is asked on its own (C2), and nothing is asked twice.
- **The map by number.** The records are also found by (device, file number) in a `BTreeMap`, so a walk of many links does not search the list.
- **`holds` clears the book** after the check, so the 40 handles are closed when it returns, also when the value is dropped later.
- **A hold that is no symbolic link** (`Halt::NotRegular` of the shared machinery, which the walk of one path reports as “not a regular file”) makes the attempt out of date: the entry was a link when it was asked and is none now.
- **Q5 for `entry`, `list` and `enter`.** The order is the state, then the mark of the place, then the checks that ask nothing (the name), then the questions. A place of another attempt is refused before anything is asked (case 64).
- **Case 42 counts the target twice**: once as the last part of the text of the link and once as the look at what was found. That is the count of the shared machinery, unchanged from 028.
- **The test double is shared.** `walk::tests` is `pub(crate)` in test builds, and `attempt::tests` builds its worlds on the same `Double`, with a script per path whose last answer repeats. A path that no script names fails the test at once, so a broken rule cannot make a unit test wait.

### The unit tests

27 tests in `attempt::tests`, `case_40_…` to `case_66_…`, one per unit case of `test-cases.md`. On every system the whole crate has 154 unit tests, all green.

Each fault of the author's list was seeded in a scratch copy of the tree (`target/dev1-033/copy/`, never in a tracked file) and the 27 tests were run against it. Every fault fails at least the cases that the task names, and none hangs (each run under 0.1 s):

| Fault | Cases asked for | Cases that fail |
| --- | --- | --- |
| none | | 27 pass |
| `late-used` | 60 | 51, 60, 65, 66 |
| `old-condition` | 49, 60, 65, 66 | 49, 60, 65, 66 |
| `end-late-ok` | 49 | 49 |
| `unheld-number-only` | 49 | 49 |
| `no-ctime` | 46, 49 | 46, 49, 60 |
| `r3-skip` | 46, 51 | 46, 51, 60 |
| `hold-41` | 44, 65 | 43, 44, 46, 49, 51, 60, 65, 66 |
| `second-path-unkept` | 45, 50 | 45, 50, 65 |
| `x1-not-sticky` | 51 | 46, 51, 54, 56, 60, 66 |
| `item-error-dropped` | 56 | 56 |
| `hold-all` | | 43, 44, 46, 49, 51, 59, 60, 65, 66 |
| `late-all` | | 65, 66 |

### What was run

`cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before any other run of the acceptance crate: 1 passed.

**macOS** (27.3.1, build 26C91, APFS, 12 processors; load average 15 before the first run). `platform_attempt` three times alone, each 21 passed and 0 failed, in 69.5 s, 78.9 s and 68.0 s, and a fourth time inside `scripts/check.sh`. The only extra line of every run: `case 5 did not check: the volume takes no name that is not UTF-8`. No `did not run`, no watchdog, and no mix is named (none is allowed there). Every swap case passed 5 of 5 rounds. Calls; moves; the answers in the order of the test's line; out of date:

| Case | Run 1 | Run 2 | Run 3 | In the check |
| --- | --- | --- | --- | --- |
| 20 | 50000; 27747; 19918, 19981; 10101 | 50000; 27277; 20316, 20638; 9046 | 50000; 27658; 19890, 19770; 10340 | 50000; 29295; 18242, 18377; 13381 |
| 21 | 50000; 45283; 4306, 13710, 9428; 22556 | 50000; 46651; 4409, 14092, 9632; 21867 | 50000; 45590; 4033, 13658, 9490; 22819 | 50000; 47216; 3371, 13472, 9829; 23328 |
| 22 | 50000; 59001; 3796, 3780; 42424 | 50000; 61199; 3131, 3130; 43739 | 50000; 59255; 3345, 3375; 43280 | 50000; 59403; 2787, 2859; 44354 |
| 23 | 50000; 60033; 2927, 3109; 43964 | 50000; 60020; 3223, 3310; 43467 | 50000; 60379; 3071, 3029; 43900 | 50000; 59619; 2747, 2729; 44524 |
| 24 | 50000; 17466; 11476, 23419, 11950; 3155 | 50000; 17439; 11531, 23397, 11948; 3124 | 50000; 17323; 11619, 23642, 12041; 2698 | 50000; 17249; 11810, 23872, 12046; 2272 |
| 25 | 10000; 104142; 47, 947, 98; 8908 | 10000; 107773; 179, 1112, 286; 8423 | 10000; 104767; 48, 927, 86; 8939 | 10000; 103402; 45, 1025, 80; 8850 |
| 26 | 10000; 106510; 94, 104; 9802 | 10000; 109030; 173, 194; 9633 | 10000; 106468; 87, 104; 9809 | 10000; 104947; 94, 94; 9812 |

`scripts/check.sh` on the Mac: green, 95 test programs. A first run stopped at the formatting step, because two places of `attempt.rs` had been edited after the last `cargo fmt`; after `cargo fmt --all` the second run passed whole. The frozen targets `platform`, `platform_walk`, `platform_open` and `platform_mode` are green in it, unchanged.

**Linux** (container of `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, as an ordinary user, descriptor limit 1024, load average about 2). One container run did all of this:

- `cargo fmt --all -- --check`: exit 0. `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit 0.
- The unit tests of `pero-platform`: 154 passed on ext4 and 154 on tmpfs.
- `platform_attempt` three times with the temporary folder on ext4 (the volume at `/e`, mounted a second time at `/e2`; options `rw,relatime`) and three times on tmpfs. Each of the six runs: 21 passed, 0 failed; 63 to 69 s on ext4 and about 31 s on tmpfs. Every swap case that ran passed 20 of 20 rounds.
- `platform_walk` 25 passed, `platform` 64, `platform_open` 31, `platform_mode` 27, on ext4 and again on tmpfs.
- Nothing was left in either temporary folder.

The lines on ext4, the same in the three runs: cases 9 and 22 `did not run: the volume of the temporary folder tells case apart`; cases 13, 25 and 26 `did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass`. Calls; moves; answers; the mix where the case counts it; out of date:

| Case | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 20 | 200000; 579281; 1380, 1335; 197285 | 200000; 560443; 1082, 1015; 197903 | 200000; 577164; 1517, 1545; 196938 |
| 21 | 200000; 1032021; 273, 1496, 402; 197829 | 200000; 1010111; 310, 1533, 467; 197690 | 200000; 1037492; 284, 1564, 387; 197765 |
| 23 | 200000; 1373996; 2177, 2129; 195694 | 200000; 1359814; 767, 777; 198456 | 200000; 1383414; 779, 772; 198449 |
| 24 | 200000; 99967; 25045, 75034, 50016; 49905 | 200000; 99988; 25063, 75043, 50002; 49892 | 200000; 97377; 26276, 76337, 49872; 47515 |
| 25 | 40000; 2828764; 1621, 3220, 1596; mix 0; 33563 | 40000; 2848594; 1339, 2742, 1370; mix 0; 34549 | 40000; 2799001; 1633, 3293, 1674; mix 0; 33400 |
| 26 | 40000; 2936707; 2693, 2728; mix 0; 34579 | 40000; 2956010; 2581, 2560; mix 0; 34859 | 40000; 2929068; 3576, 3608; mix 0; 32816 |

The mix of cases 25 and 26, which ext4 allows, was seen 0 times in 240 000 calls.

The lines on tmpfs, the same in the three runs: cases 9 and 22 `did not run: the volume of the temporary folder tells case apart`; cases 10, 13, 23 and 26 `did not run: the temporary folder has no second path`. Case 25 is checked there and names no mix.

| Case | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 20 | 200000; 1127288; 1065, 972; 197963 | 200000; 1123270; 842, 862; 198296 | 200000; 1107859; 872, 832; 198296 |
| 21 | 200000; 2065761; 749, 1632, 727; 196892 | 200000; 2059231; 592, 1295, 662; 197451 | 200000; 2051764; 594, 1313, 650; 197443 |
| 24 | 200000; 99465; 41245, 90786, 49935; 18034 | 200000; 100016; 42657, 91778, 49991; 15574 | 200000; 99987; 43171, 91998, 50020; 14811 |
| 25 | 40000; 5674958; 2738, 5487, 2748; 29027 | 40000; 5672000; 2622, 5314, 2646; 29418 | 40000; 5661723; 2605, 5263, 2648; 29484 |

No case named `OutOfDate` where it should not (cases 4, 8, 12, 13), no run named a wrong answer, and the watchdog ended no round on any system.

The freeze check `git diff --exit-code b8d2526 HEAD -- tests/acceptance/tests/platform_attempt` is empty, and this step changed no file under `tests/acceptance/`.

### What was not run

- Case 22 ran only on macOS, and cases 9 and 22 on no Linux volume here, because both Linux volumes tell case apart. Cases 10, 13, 23 and 26 did not run on tmpfs, and 13, 25 and 26 ran on ext4 without their check of the mix: the test's own lines say so, and that is what the specification expects of these volumes.
- Case 5 was not checked on APFS, which takes no name that is not UTF-8.
- `hold-all` against the frozen case 12 under a low descriptor limit, and `late-all` against the frozen case 24 on Linux, were not tried with the acceptance crate: both faults were seeded only for the unit tests.
- A file system whose links count 0 at rest (G4) was not at hand; case 66 covers the rule with the double.
- The whole `scripts/check.sh` was not run on Linux, only the lint, the unit tests of the crate and the five platform targets. The workflow `check-macos` was not started: it belongs to the publish step.

### Leftovers

Left in place, because only `rm` removes it:

- `target/dev1-033/` in the task worktree, 32 MB, which git ignores: `logs/`, `linux/` (the two scripts of the container) and `copy/` (the scratch copy of the tree with the seeded faults; its build folder was cleared with `cargo clean`).
- `target/dev1-033-case67.log` in the task worktree, one log file, beside the scratch folder and not inside it (see the slips).
- In the Docker volume `pero-linux-ext4` the empty folders `dev1-033/` and `dev1-033/tmp/`. In the volume `pero-linux-target-137` the folder `u033d/`, whose build folder was cleared with `cargo clean` (1.4 GiB removed). The builds in the container ran offline, so nothing was added to `pero-linux-cargo`.
- No container, image, volume or network was made or left, and no process of this step is running. `~/.pero` did not exist at the start and does not exist at the end.

### Slips of the rules of the loop

- One edit of the tracked file `crates/pero-platform/src/walk.rs` (the wider visibility of the test double and its listing) was made by a Python program given in a heredoc, against “edit files with the file tools, not with a heredoc”. The result is what was meant: the build, the tests and the lint are green on it.
- The log of case 67 was written to `target/dev1-033-case67.log`, beside the scratch folder and not under it, because the folder did not exist yet.
- The first whole check on the Mac was started before the last `cargo fmt`, and stopped at the formatting step; it cost one run.

Nothing was pushed, no pull request was opened, no GitHub workflow was started, no `rm` was run, nothing ran as root on the Mac, nothing was killed, and the `pero` binary was never started.

## Publish

Publish, attempt 1, on 2027-01-01, written before the push. This step changes no code and no test.

### What is pushed

The branch `task/033-platform-link-attempt`, once and without force. Its head is the commit that adds this section; its parent is `0489da3` (integration 1 approved). The tree of the code and of the tests is that of the merge commit `586096e`, which merged main `2cc2ba2` into the branch: the commits after it add only `integration-1.md` and this section.

### What was checked before the push

- `git fetch origin`: `origin/main` is still `2cc2ba2`, an ancestor of the head. So nothing was merged in this step and the check was not run again: it ran on this tree.
- The tree was clean.
- The freeze: `git diff --exit-code b8d2526 HEAD -- tests/acceptance/tests/platform_attempt` is empty, and `git diff --name-only origin/main...HEAD -- tests/acceptance/` names only the eleven files of `tests/acceptance/tests/platform_attempt/`.
- No changed line of `git diff origin/main...HEAD` holds a user name, a home folder or a machine path. The only `@` of the difference are the hunk marks of the two probe differences under `tasks/033-platform-link-attempt/probe/`.

### What ran locally, and where

Nothing ran in this step. What stands behind the push is the integration step, on the tree of `586096e` (`integration-1.md`):

- macOS 27.3.1 (build 26C91), APFS: `scripts/check.sh` green, 96 test programs, 4 646 tests passed; `platform_attempt` 21 passed there and in 20 runs more.
- Linux, a container of `ubuntu:26.04`, kernel 7.0.12-linuxkit: `scripts/check.sh` green on tmpfs, 96 test programs, 4 643 tests passed; `platform_attempt` 21 passed on tmpfs and four times on ext4 with two mount points.

### What is not verified at the push

- macOS 26. It is tried by one run of `check-macos` for the pushed branch, started by this step after the pull request is open, as V2 of section 7 of the specification says. Its result and the lines of V3 and of row 76 go to the main session in the report of this step, because nothing is committed after the push.
- The kernel and the volume of the runner of the pull request check, whose lines of the cases 25 and 26 are reported in the same way.
- A kernel before 6.13.
