# 137-config-scan-links: the scan and the lookup read their links themselves

Design iteration 1. Part “Config and spaces”, crate `crates/pero-config/`. The task changes code only there.

The words of 134 and of 136 are used as they stand there. A statement of another task is cited with its number in front: “134 S6”, “136 X13”. A statement without a number in front is of this specification: P, E, N, L, H, G and W are statements of section 5, T of section 6, D a decision of section 3, M a row of section 2.

Task 139-config-links-macos-26 changed ten places of this specification. None changes a statement of the scan or of the lookup themselves; they follow from the change of 136 X3, by which a walk no longer takes an error of the kind `InvalidInput` from `read_link` as proof that an entry is no symbolic link: E3 names one more way in which an attempt is out of date, G3 and section 10 count one `symlink_metadata` more for every part of a path that is no link, and T5 says on which macOS its numbers were measured. The old and the new text of each stand in section 8 of `tasks/139-config-links-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 139.

## 1. Scope

The line of the board: “Proposed by the 136 design and confirmed as its own task by its design review 1: `scan_space` and `resolve_workdir` of 134 use the link walk of 136, so that a workflow source behind a replaced link is read rightly in the scan too (the person’s decision of 2026-12-30 is fully met for a source only with this task). Until it is merged, 222 acts on a changed scan only when a second scan agrees, and keeps that rule after it (finding 7 of the review).”

The decision of the person that binds this design, of 2026-12-30: a secrets file or a workflow source may sit behind a symbolic link that is replaced while the daemon runs, such as the `current` link of a deploy. A read through such a link gives the old state, the new state or a named refusal, and never a third thing: a mix of two trees, a file of neither, a wrong folder listed as if it were the source.

136 met that decision for the two reads of one file. A scan is not one read: it asks about a folder, lists it, and asks about every entry, and on main each of these questions lets the system follow the links anew. So a scan that runs while a link is replaced can return the sources of one tree with the files of the other (M2), and on ext4 a single question can go on from the folder that holds the link (136 M9, M10). The lookup of a working directory asks two questions and can answer with something that neither tree holds, or quietly fall back to the copy in the main apps root (M6).

**In scope.**

- `scan_space` and `resolve_workdir` read the symbolic links on their way themselves, with the walk of 136, and never ask the system to follow one (P1 to P9).
- One call is made of *attempts*. An attempt has one text for every link, asks about every entry below the path that it walked, and asks every link again at its end. An attempt whose links changed is thrown away; there is a second attempt and never a third; then a named refusal (E1 to E7).
- What a call then promises when a link is replaced, and what it does not (H1 to H5).
- The statements of 134 that this changes, in the files of 134 (section 7), and one row of 136.
- A new frozen acceptance target, `config_links`.
- The six backlog findings of the code review of 136 (section 13).

**Out of scope.**

- The two reads of 136, of a secrets file and of a workflow file. They keep their steps and their two cases for a second attempt (136 X8); this task adds one unit test and one acceptance case for them, from the backlog, and changes no line of what they do (D9).
- The rule of 222 and 210, to act on a changed scan only when a second scan agrees. It stays where it is; H4 says what it is still needed for.
- The walk as a part of `pero-platform` (028), the swap of the walk of this crate for that one (138), the working directory of the wrapper (125), and the questions that `pero-preflight` asks below a working directory (section 11 proposes a task).
- A mount with the option `nosymfollow`, and a link that is known by its device and its file number and not by its path: both are 028.
- The data root. Nothing here reads it.
- A space that the API manages: it has no folder that is scanned (134).

## 2. What was measured

The probe of this design is one program, `tasks/137-config-scan-links/probe/src/main.rs`. It holds the scan and the lookup of this specification as a program of its own, beside `pero_config::scan_space` and `pero_config::resolve_workdir` of main, and two shapes that the design does not take. It ran on two systems:

- **macOS** 27.3.1 on APFS, 12 processors, as the user 502.
- **Linux**, the kernel 7.0.12 (arm64) in a container of the image `ubuntu:26.04`, 12 processors, as an ordinary user (1001), with `fs.protected_symlinks` 1, on three file systems: an ext4 volume, a tmpfs, and the overlayfs of the container.

`notes.md`, “Design 1”, says how each run was made, and `probe/out/` has the output of every run. *A swap* is a second thread that replaces a link by a rename, again and again, while the first thread calls; *paced* means that it waits for two calls between two moves. An answer is *neither* when it is not the result for the first tree, not the result for the second, and not the refusal of E4.

| # | What | Result |
| --- | --- | --- |
| M1 | **Fixed paths, main beside the design.** 69 layouts on APFS and 66 on each file system of Linux: a plain space folder, texts with `/`, `.` and `..`, sources, workflows folders and workflow files that are links, links that lead nowhere or in a circle, chains of 32, 33, 40 and 41 links, folders that are closed, a folder with the sticky bit, the lookup with two roots, and on macOS links that may not be read | APFS: 49 the same, 20 differ. Linux, on each of the three: 55 the same, 11 differ. Every difference is one that G1 lists: the built text in the place of the error of the system for a circle and for more than 40 links (9 layouts on each system); 33 to 40 links, read on macOS where the system refuses (6 layouts); the closed space folder with a `/` at its end (1); the lookup through a link text that ends with `/` to a closed folder (1); a link that may not be read, on macOS (3). A layout with 10 000 links on the way of a scan is read, with 31 769 questions; one link more is the refusal of E6 |
| M2 | **The scan of main under a swap.** The link above the space folder (the layout of case 20), the space folder itself (21), one source (22), two workflow files through one link (23), one workflow file (24); and with the old tree taken away after each move, paced (25, 26) | *Neither*, on APFS in 50 000 scans each: 31 111; 32 151; 11 186; 1 211; 0 of 100 000; and paced 8 495 and 5 603. On ext4: 3 948 444 of 4 000 000; 3 947 962 of 4 000 000; 73 371 of 200 000; 191 799 of 2 000 000; 27 of 2 000 000; and paced 45 820 and 32 792 of 200 000. On tmpfs, case 20: 198 272 of 200 000. The answers are sources of one tree with files of the other, and faults `NotFound` for files that are there at every moment. On ext4 49 of them, in the 4 000 000 scans of the layouts of the cases 23 and 24, came from the folder that holds the link: 22 results with a file of the decoy beside the link, and 27 faults `NotAFile` for a workflow file that is a link to a file at every moment. That is the fault of the kernel that 136 measured (its M9, M10) |
| M3 | **A scan that reads the links itself, and walks the whole text anew for every question**, with the two attempts of 136 for each | *Neither*, on APFS in 50 000 scans each, for the layouts of the cases 20 to 23: 49 940; 48 181; 28 578; 8 184. On ext4 in 200 000 each: 199 260; 199 312; 145 940; 178 839. Each question is right for itself, and the result is a mix |
| M4 | **One attempt with one text for every link, and no end check** | While both trees stand: no answer that is *neither*, in 300 000 scans on APFS and 1 000 000 on ext4, over the layouts of the cases 20 to 24. With the old tree taken away after each move (25, 26): 711 and 1 306 of 50 000 on APFS; 66 943 and 38 509 of 200 000 on ext4. Of the 38 509, at least 33 340 were a result without any fault: the sources of the old tree with a part of its files. The lookup of case 29: `Ok` with the folder of the second root, a quiet fall back, 378 times in 2 000 000 on ext4, and 97 times `CannotEnter` for a folder that both trees have; 3 in 500 000 on APFS |
| M5 | **The scan of the design under a swap**, in the layouts of the cases 20 to 26, with relative and with absolute link texts | No answer that is *neither*, and none from a decoy: 20 000 000 scans on ext4, 7 000 000 on tmpfs, 3 000 000 on overlayfs and 3 100 000 on APFS |
| M6 | **The lookup under a swap**, in the layouts of the cases 27 to 29 | *Main*, case 27: `CannotEnter` with `NotFound`, an error that neither tree gives, 389 547 times in 8 000 000 on ext4, 154 179 in 2 000 000 on tmpfs, 84 729 in 2 000 000 on overlayfs and 3 759 in 500 000 on APFS; on ext4 22 answers more came from the decoy, 12 `NotAFolder` and 10 `CannotEnter` with `NotADirectory`. Case 28: 39 times in 8 000 000 on ext4 `CannotEnter`, which says that a folder was found, where the link leads to a file or to nothing at every moment; never in 2 000 000 on tmpfs, 2 000 000 on overlayfs and 500 000 on APFS. Case 29, paced: 4 answers from the decoy in 2 000 000 on ext4, and once in 200 000 on APFS the folder of the second root. So on ext4 65 lookups in 18 000 000 answered from the folder that holds the link. *The design:* no answer that is *neither* in 26 000 000 lookups on ext4, 9 000 000 on tmpfs, 4 000 000 on overlayfs and 10 500 000 on APFS |
| M7 | **One listing while an entry of the listed folder is renamed over**, in folders of 100, 3 000 and 9 000 entries | The entry that was renamed over was listed exactly once in every listing, and no other entry was missing or doubled: 1 480 000 listings on each of ext4, tmpfs and overlayfs, 670 000 on APFS |
| M8 | **The spare link of a move inside the folder that is listed** | A spare link `app.next` in the space folder (case 22 with `put`): the design returned it as a source of its own, or as a fault for an entry that was gone when it was asked, in 10 919 of 100 000 scans on APFS and 78 822 of 200 000 on ext4. With the spare link outside the space folder: none (M5). A spare link `a.yaml.next` in a workflows folder (case 24 with `put`): none in 100 000 scans on APFS and 200 000 on ext4; the name is no workflow file |
| M9 | **The cost, nothing moved** | Section 10. Questions of one scan: `p` more than main for a space folder of `p` parts, and none more for a source or a file that is no link |
| M10 | **The secrets read of 136, its link in turn to a file of the user and to `/bin/sh`** (case 30) | The read as merged: the value or `ForeignOwner`, and nothing else, in 3 000 000 reads on each of ext4, tmpfs and overlayfs and 700 000 on APFS. A read that takes the owner from a question about the path: `OpenToOthers` with the mode of `/bin/sh`, 72 063 times in 1 000 000 on ext4, 197 868 on tmpfs, 85 028 on overlayfs, and 9 797 in 200 000 on APFS |
| M11 | **The count of links over the whole way** | With 39 links on the way to the space folder, a workflow file that is a link to a file is read, and one that leads through two links is not; with 40 links, a workflow file that is a link is not read. On Linux main refuses exactly the same paths, with the error of the system: the kernel counts in the same way. macOS refuses from 33 |
| M12 | **How often the design refuses** | With a swapper that does nothing but move the link: of the scans between 3 in 1 000 (case 23 on APFS) and 89 in 100 (case 23 on ext4); of the lookups between 2 in 3 500 000 (case 28 on APFS) and 74 in 100 (case 27 with absolute texts on ext4). With a paced swapper: never, in 6 800 000 scans and 10 500 000 lookups on ext4, tmpfs and APFS, in the layouts of the cases 20 to 29 |

## 3. Decisions

- D1. **The scan and the lookup never ask the system to follow a symbolic link.** They read the text of every link with `std::fs::read_link` and go on themselves, as the two reads of 136 do. The decision of the person; 136, section 12, which names this task; 136 M9 and M10: on ext4 a question with links followed went astray 20 times in 8 000 000 and a listing 37 times in 4 000 000 while a link above was replaced. `CLAUDE.md`, “Design rules”: the folder is the source of truth, so what the daemon reads of it must be what it holds.
- D2. **One attempt has one text for every link, and asks everything below the path that it walked.** Reading the links is not enough: a scan asks dozens of questions, and when each of them walks its whole path anew, each is right for itself and the result mixes two trees (M3: 49 940 of 50 000 scans on APFS and 199 260 of 200 000 on ext4, with a link above the space folder). So the kept texts of 136 X12 belong to the attempt and not to one walk, and a question about an entry starts at the walked path of its folder and not at the text of the space folder. This is the rule of 136 X12, “one text for one link in one attempt”, with a scan or a lookup as the attempt.
- D3. **At its end an attempt asks every link again.** An attempt that holds on to the old tree is right only while that tree stands. A deploy removes the old tree after it has moved the link, and an attempt that is still listing it then returns a part of it as if it were all (M4: 38 509 of 200 000 scans on ext4, of which at least 33 340 named the sources of the old tree and no fault at all; 1 306 of 50 000 on APFS). The attempt cannot see that from what it finds; it can see that a link no longer has the text that it read. So every kept link is read again when the attempt has its result, and a difference throws the result away. One `read_link` for every link that was read is the whole price (G3).
- D4. **Two attempts, then a named refusal, and never a result that is marked as not settled.** The decision of the person names three answers, and a result with a mark would be a fourth that every caller has to remember to look at. A refusal is a `ScanError` or a `WorkdirError`, and both callers already do the safe thing with those: “A `ScanError` means that nothing is known about the space: the reload changes nothing and removes nothing in that space” (134, section 10), and a step that cannot find its working directory does not start. Two attempts and not more, because one deploy is one change and the second attempt then sees the new tree; a call that stays out of date twice is under a load that a third attempt would not outlast either, and the time of a call stays bounded (D15 of 134, the lightness budget).
- D5. **No public signature changes, and no variant is added.** The errors that the crate builds reach a caller as the `source` of the `Read` variants that are there, as 136 decided for its two reads (136, section 4). `ScanError`, `ScanEntryError` and `WorkdirError` are not `#[non_exhaustive]` (`CLAUDE.md`, “Errors”), so a new variant would break every `match`; the frozen tests of 134 and of 016 call these functions; and 138 swaps the walk without touching a caller. On main one line outside tests calls `resolve_workdir`, `crates/pero-preflight/src/environment.rs:156`, and it takes the chain of the error and matches no variant; nothing outside tests calls `scan_space` yet.
- D6. **The lookup still returns the candidate, a text.** 134 D27 and L8 stand: the text is what the engine records as `Invocation.workdir` and what the check shows, and “a resolved path would change when a link is moved” (134 D10). The walked path stays inside the lookup. What follows from it is said in H5 and passed on to 125: the folder that a step enters later is the one that the text names then.
- D7. **An entry that is no link costs one question, as on main.** An entry of a listing is first asked with `std::fs::symlink_metadata`; only when that says “a symbolic link” is its text read. The other order, `read_link` first as the walk of 136 does for the parts of a path, would cost two questions for every plain file. The lightness budget is the first criterion (`CLAUDE.md`), and a scan of 100 workflow files runs at the start and every half a minute (concept, “How the daemon learns about changes”).
- D8. **An attempt keeps at most 10 000 link texts.** The listings of a scan are bounded by 134 N1, but every entry may be a link whose text leads through 39 more, so the kept texts are bounded only by 400 000 without a rule of their own. The bound is `MAX_SCAN_ENTRIES`, the number that 134 D15 chose for “a hundred times the lightness budget”; a space with more links than that on the way to its workflow files points at the wrong place. Assumption A3.
- D9. **The two reads of 136 keep 136 X8.** They could take the end check too, and it would close two limits of 136 for them (section 14 of 136: two different links of one path, one link under two walked paths). It is not done here: the board gives this task the scan and the lookup, the frozen tests of 136 hold X8 as written, and 138 touches the same lines again. Section 11 records it for 028 and 138.
- D10. **Where a deploy makes its spare link is said to the person and not checked by code.** A scan reports what a folder holds. A spare link that a deploy makes inside the space folder is an entry of that folder for a moment, and the scan may list it (M8). That is a true state of the folder and not a mix. The names that a scan passes over, those that start with `.`, give a deploy a place for it (134 S5, F1); section 12 gives the words to 232 and 302.
- D11. **The walk stays a private module with a border that holds no path.** `src/sources.rs` and `src/workdir.rs` get *places* from `src/links.rs` and ask about entries of places; they never see a walked path and never build one. 028 moves the walk to `pero-platform`, where a place may well be an open folder and not a path, and 138 then changes `src/links.rs` alone (section 11). That is what the main session asked of this design: “so that 138 is a swap of the walk and not a redesign”.
- D12. **The refusal has a text of its own.** 136 has “a symbolic link took the place of a part of the path while it was read” for its own case: a link where the walk saw none. An attempt of a scan is out of date mostly for another reason, a link whose text changed, and often that link is far from the path that the error names. A text that says what happened serves the person who reads the log: `a symbolic link changed during each of the two attempts to read it`. No link is named in it: which link an attempt finds changed first is not the same in every run, and a test must be able to expect the text.
- D13. **A path that nobody changes is answered as the system answers it, with the differences that 136 G2 lists and two more.** G1 has them. The two that are new are refusals in both forms and differ in the variant or in the field `path` only.
- D14. **No split.** The change is the border of `src/links.rs`, the two functions that use it, and the tests: by the prototype about 200 new lines in `src/links.rs` and about 150 changed lines in `scan_space` and `resolve_workdir`, tests not counted. Section 11.

## 4. Interface

### 4.1 Words

- *The walk* is that of 136: X1 to X5, X9 and X12 to X14, with what P1 to P4 say.
- *A walked path* is an absolute path, as bytes, in which every part was no symbolic link when the walk asked it (136 X2).
- *A place* is a walked path together with the number of link texts that were read or used again on the way to it.
- *An attempt* is one try of a scan or of a lookup to come to its result. *Its kept texts* are the texts of the links that it read, each with the walked path of its link (136 X12).
- An attempt is *out of date* when it found that a symbolic link on its way changed while it ran (E2, E3). An attempt that is not out of date *holds*.
- *A question* and *a listing* are the words of 134, section 5.1, as section 7 changes them.
- `TOO_MANY` is the text `more than 40 symbolic links on the path`, and `UNREADABLE(l)` the text `the symbolic link <l> may not be read by the user of the daemon`, both of 136, section 4. `CHANGED` is the text `a symbolic link changed during each of the two attempts to read it`. `TOO_MANY_KEPT` is the text `more than 10000 symbolic links were read`; it is built from the bound of E6, written in decimal without a separator, so an attempt whose bound a unit test set to 4 has the text `more than 4 symbolic links were read`.

### 4.2 Public items

No public item is added, removed or changed in its form:

```rust
pub fn scan_space(folder: &str) -> Result<SpaceScan, ScanError>;

pub fn resolve_workdir(
    workdir: Option<&str>,
    apps_roots: &[String],
    source_root: Option<&str>,
) -> Result<String, WorkdirError>;
```

`ScanError`, `ScanEntryError`, `WorkflowFileError` and `WorkdirError` keep their variants, their fields and their messages. `SpaceScan`, `WorkflowFile`, `FileStamp`, `MAX_SCAN_ENTRIES` and `WORKFLOWS_FOLDER` are as they were.

### 4.3 The errors that the crate builds

Five errors are built by the crate and reach a caller of the scan or of the lookup as the `source` of `ScanError::Read`, of the fault `ScanEntryError::Read` or of `WorkdirError::Read`, with exactly these kinds and texts. The first, the third and the fourth are those of 136 and arise in the walk; which variant carries one is decided by the question that met it (N1 to N4, L1).

| When | Carried by | Kind | Text of the source |
| --- | --- | --- | --- |
| A walk read or used again more than 40 link texts on the way from `/` (136 X9, P2) | The variant of the question | `Other` | `more than 40 symbolic links on the path` |
| The second attempt was out of date (E4) | `ScanError::Read` with the folder as given; `WorkdirError::Read` with the candidate of the first root | `Other` | `a symbolic link changed during each of the two attempts to read it` |
| A question ends in a link of another user, in a folder that every user may write (136 X13, P4) | The variant of the question | `PermissionDenied` | `the symbolic link <link> is not followed: it belongs to the user with the id <owner>, and every user may write the folder that holds it` |
| A link whose text the user of the daemon may not read (136 X14) | The variant of the question | `PermissionDenied` | `the symbolic link <link> may not be read by the user of the daemon` |
| An attempt read more than 10 000 links (E6) | `ScanError::Read` with the folder as given; `WorkdirError::Read` with the candidate that was asked | `Other` | `more than 10000 symbolic links were read` |

`<link>` and `<owner>` are as 136, section 4, writes them: the walked path of the link, and the user id of its owner in decimal. The messages of the variants are unchanged, so the chain of a refused scan of the folder `/srv/spaces/billing` is `cannot read /srv/spaces/billing: a symbolic link changed during each of the two attempts to read it`.

The `source` of `WorkdirError::CannotEnter` is always an error of the system.

### 4.4 The private border

Private, and named here only so that the statements and the unit tests can speak of it. The developer may shape it otherwise, as long as section 5 holds, D11 holds, and the unit tests of `test-cases.md` have what they call.

```rust
// crates/pero-config/src/links.rs, a private module

/// One attempt of a scan or of a lookup. It keeps the text of every link that it read.
pub(crate) struct Attempt<A: Ask> { /* the questions, the kept texts, the bound of E6 */ }

/// A walked path and the number of link texts used on the way to it. Nothing outside this
/// module reads what is in it.
pub(crate) struct Place { /* private */ }

/// What a place names: its kind and what a stamp is made of (134 T1).
pub(crate) struct Named { /* the kind; the device, the file number, the size, the two dates */ }

/// Why a question of an attempt has no answer.
pub(crate) enum Stop {
    /// A question failed, or the walk gave up (136 X9, X13, X14).
    Io(std::io::Error),
    /// A link came where the walk saw none, or went where it read one (136 X6, X13).
    OutOfDate,
    /// The attempt would keep more texts than the bound of E6.
    Full,
}

impl<A: Ask> Attempt<A> {
    /// Walks an absolute text from `/` and looks at what it names (P1, P2, P5).
    pub(crate) fn path(&mut self, text: &[u8]) -> Result<(Place, Named), Stop>;
    /// What the entry `name` of the folder at `place` names (P6).
    pub(crate) fn entry(&mut self, place: &Place, name: &[u8]) -> Result<(Place, Named), Stop>;
    /// The names of the entries of the folder at `place`, as the listing gives them (P7).
    pub(crate) fn list(&mut self, place: &Place) -> std::io::Result<A::Names>;
    /// Whether the user of the process may enter the folder at `place` (P8).
    pub(crate) fn enter(&mut self, place: &Place) -> std::io::Result<()>;
    /// Whether every link that the attempt read still has the text that was kept (E2).
    pub(crate) fn holds(&mut self) -> bool;
}
```

`Ask` is the private trait of 136 through which the walk asks the file system, with the listing added to it. Three things are asked of the shape, for the unit tests (cases 40 to 48): the scan and the lookup are generic over `Ask`, so that a test can put its own in the place of the system, count the questions and change a folder between two of them; the bound of E6 is a value that a test can set; and the decision of E4, whether there is a second attempt and what a second one that is out of date becomes, is one function for the scan and the lookup. `open_file` of 136 keeps its signature and what it does.

## 5. Behaviour

### Places and questions

- P1. *An attempt starts with nothing.* It has no kept text. A walk of a text that starts with `/` starts at the place whose walked path is `/` and whose count is 0 (136 X2).
- P2. *A walk can start at any place.* It then starts with the walked path and with the count of that place, and takes the parts that it is given by 136 X3 and X4. The count goes on from the count of the place, so 136 X9 counts the link texts over the whole way from `/` to the end of the walk: the links on the way to a folder count for a question about an entry of that folder (M11). The place at the end of a walk has the walked path and the count that the walk ended with.
- P3. *One text for one link in one attempt.* 136 X12 holds with the attempt as its span: every text that the system gives to any walk of the attempt is kept, with the walked path of its link, at the moment it is read and before anything is counted; when any later walk of the same attempt comes to an entry with the same bytes, it takes the kept text and asks nothing. A text that is used again counts for 136 X9 as one that is read. What is kept ends with the attempt.
- P4. *136 X13 and X14 hold for every walk of an attempt as they are written.* “At the last part” is the last part of what one walk is given, and of the text of a link that was itself at the last part. So for a question about an entry (P6) the entry is at the last part, and for the walk of a text (N1, L1) the last part of the text is.
- P5. *The look.* A place is asked once with `std::fs::symlink_metadata` for its walked path. An error is the answer. A symbolic link means that the attempt is out of date (136 X6). Anything else is what the place names: its kind, and the five things of a stamp (134 T1).
- P6. *The question about an entry.* What the entry `n` of the folder at a place names is asked in this order:
  1. When the attempt keeps a text for the walked path of the place with `n` added: step 3.
  2. Otherwise the entry is asked with `std::fs::symlink_metadata`. An error is the answer of the question. An entry that is no symbolic link is the answer: its place is the walked path with `n` added, with the count of the folder’s place.
  3. A symbolic link: the one part `n` is walked from the place of the folder (P2 to P4), and the place at the end of that walk is looked at (P5).

  The answer is a place and what it names, an error, “out of date”, or “full” (E6).
- P7. *The listing.* The folder at a place is listed with `std::fs::read_dir` for its walked path. The names are taken as bytes, as the listing gives them.
- P8. *Whether a folder may be entered.* The folder at a place is asked with `std::fs::read_link` for its walked path followed by `/.`. An error of the kind `InvalidInput` means that it may; every other error is the answer. It is the question of 136 X4, and what 134 D26 calls the question about the folder’s own entry `.`.
- P9. A scan and a lookup ask the file system in these three ways and in no other: `std::fs::read_link`, `std::fs::symlink_metadata` and `std::fs::read_dir`. Every one of them names a walked path, and at most one part more; none follows a link at its last part but `read_dir`, whose path is a walked path. So the system is never asked to follow a link that an attempt found. Nothing is opened but a folder for its listing.

### One attempt, its end, and the second

- E1. A scan and a lookup first check their texts as 134 says (134 C1; 134 L1 to L4). Those errors are returned before the file system is asked, and no attempt is made. Then the call makes an attempt: every question of 134 C2 to F6 and N1, or of 134 L5 to L7, is asked as N1 to N5 and L1 to L3 say, within one attempt.
- E2. *The end check.* When an attempt has come to its result, which is the value or any error of the call, every kept text is asked again: `std::fs::read_link` for the walked path of each link that the attempt read, once. The attempt holds when every answer is the kept text, byte for byte. A text that differs, and an error of any kind, make the attempt out of date. An attempt that kept no text holds without a question.
- E3. An attempt is also out of date at the moment a look or a walk says so (P5; 136 X13: an entry that was a link and is none any more; 136 X3, text of 139: an entry that the system calls a link and whose text it did not give in sixteen questions). It stops there, and its end check is not made.
- E4. *The second attempt.* The result of an attempt that holds is the result of the call. An attempt that is out of date gives nothing of what it found to the caller; the call makes a second attempt, from the given texts and with no kept text. The result of a second attempt that holds is the result of the call. A second attempt that is out of date is a refusal with the second row of the table in section 4.3:
  - of a scan: `ScanError::Read { path, source }` with the folder as given;
  - of a lookup: `WorkdirError::Read { workdir, path, source }`, where `path` is the candidate of the first root of the lookup (134 L4, L5), whichever root the attempt was asking when it was found out of date. The refusal says that nothing is known about any root, and one fixed path lets a test and a log line expect it.

  There is never a third attempt.
- E5. An error is a result like a value. Of a scan `Missing`, `NotAFolder`, `Read` and `TooManyEntries`, of a lookup `NotFound`, `NotAFolder`, `Read` and `CannotEnter`, with the errors that the walk builds among the causes of `Read`: each is returned only by an attempt that holds. Nothing but “out of date” leads to a second attempt.
- E6. *The bound.* An attempt keeps at most 10 000 texts, which is `MAX_SCAN_ENTRIES`. A walk that reads a text when 10 000 are kept ends the questions of the attempt as “full”: the result of the attempt is the fifth row of the table in section 4.3, as `ScanError::Read` with the folder as given, or as `WorkdirError::Read` with the candidate that was being asked. E2 and E4 hold for it as for every result. Exactly 10 000 texts are no error.
- E7. The count of 134 N1 starts at 0 in every attempt.

### The scan

N1 to N4 say how the questions of 134 are asked. The answers are mapped as 134 says, and every statement of 134 that section 7 does not change holds as written.

- N1. *134 C2.* The text of the folder, as given, is walked from `/` (P1, P2), and the place at its end is looked at (P5). The walk or the look fails with an error of the kind `NotFound`: `Missing`. Either fails in another way: `ScanError::Read { path: folder, source }`. The place names something that is not a folder: `NotAFolder`. Otherwise it is *the place of the space folder*.
- N2. *134 S1 and S3.* The question about `<stem>/pero` is the question about the entry `pero` of the place of the space folder (P6). It names a folder: the space folder is the one source, and that place is the place of its workflows folder. Its answer is an error of the kind `NotFound`, or something that is not a folder: 134 S2. Any other error: `ScanError::Read { path: "<stem>/pero", source }`.
- N3. *134 S2, S4 and S6.* The space folder is listed at its place (P7). The question about an entry with the name `n` is P6 for `n` at that place, and the question about its entry `pero` is P6 for `pero` at the place that the first question gave. The steps and their order are those of 134 S6.
- N4. *134 F1 to F3.* The workflows folder of a source is listed at its place. The question of 134 F2, step 3, is P6 for the name at that place, and the stamp is taken from its answer: it describes the file that the walk came to.
- N5. Every path in a result and in a field of an error is a text as 134 C3 builds it: the stem, a `/` and names. No walked path is in a `SpaceScan` or in a field. The walked path of one link is in the text of the errors of 136 X13 and X14.
- N6. In one attempt the space folder is listed at most once and the workflows folder of every source once (134 C4). A scan makes at most two attempts.
- N7. “Out of date” and “full” from any question of N1 to N4 end the attempt at once, by E3 and E6; they are never a fault of an entry.

### The lookup

- L1. *134 L6.* For every root in its order, the candidate, a text that starts with `/`, is walked from `/`, and the place at its end is looked at.
  1. The walk or the look fails with an error of the kind `NotFound`: the next root is asked.
  2. Either fails in another way: `Read { workdir, path: candidate, source }`.
  3. The place names something that is not a folder: `NotAFolder { workdir, path: candidate }`.
  4. The place names a folder: P8. It may be entered: the candidate is returned, the text of 134 L8. Otherwise: `CannotEnter { workdir, path: candidate, source }` with the error of P8.
- L2. All roots of one lookup are asked within one attempt. So a link that the candidates of two roots cross has one text for both.
- L3. A lookup lists nothing and opens nothing (134 L11, G3).

### What holds when a link is replaced

A symbolic link is *on the way* of a call when a walk of the call reads it: a link on the path of the space folder, of a source, of a workflows folder or of a workflow file, of an apps root, of a source root or of the working directory below it, or in the text of such a link. *The tree behind a text* is everything that the call asks about through that text.

- H1. *Links that are replaced by a rename, any number of them and any number of times, with nothing else changed.* A call returns what the same call returns when nothing moves and every link on its way has one of the texts that it had during the call, one text for each link; or the refusal of E4. When one link on the way is replaced, however often, that is the old state or the new state. When several are replaced, and none of them gets back, during one attempt, a text that it had before in that attempt, the texts are those that the links had together at one moment of the call: the moment at which the end check began. A call never returns sources of one tree with files of another, two files that lead through one link to two trees, or anything from the folder that holds a link (M5, M6). For a lookup that is: the candidate of a root under which the folder is there in one of the two trees, the error that one of the two trees gives (`NotFound`, `NotAFolder`, `Read` or `CannotEnter`), or the refusal; whether the link is on the way of an apps root of the space, of the main apps root or of the source root makes no difference, since each is a text that is walked from `/` (L1).
- H2. *The tree behind the old text is changed, moved away or removed after the link was replaced, and not before.* H1 holds, as long as no link on the way gets back, during one attempt, a text that it had before in that attempt. An attempt that was listing the old tree finds at its end that the link has another text and is thrown away (D3); the second attempt answers for the new tree. In particular a lookup does not fall back to a later root because the tree behind the first root was removed under it (M6).
- H3. *No question goes astray.* No question of a scan or of a lookup lets the system follow a link (P9), so the fault of Linux on ext4 has nothing to act on (136 M9, M10). Main showed the fault in the scan and in the lookup: on ext4 49 scans in 4 000 000 and 65 lookups in 18 000 000 answered from the folder that holds the link (M2, M6). The design: no such answer in 20 000 000 scans and 26 000 000 lookups on ext4 (M5, M6).
- H4. *What is not promised.* Each of these can give a result that is neither the old state nor the new one. Each of them shows a state for a moment, so a second scan made right after the first sees another one, and for each the rule of 222 stands, to act on a changed scan only when a second scan made right after it is the same (134 R3):
  1. A link that is removed and made again, and not replaced by a rename: between the two steps nothing is there, and the scan says so (`Missing`, a fault of the kind `NotFound`, or a source less). 136 G6.
  2. A change that is made in place and not behind a link: a `git pull` in the clone, a file that is written, a folder that is renamed over another. No link is read again for it, so one attempt can see a part of it.
  3. A spare link that a deploy makes inside a folder which the scan lists: the scan may list it as an entry of its own (M8, D10).
  4. A tree that is changed before the link has left it, or a link that points to a tree which is still being written.
  5. A link that gets back, during one attempt, a text that it had before in that attempt. When the tree behind that text was changed in between, the attempt can return a part of it; and when two links or more go back and forth during one attempt, it can return each with a text that it had, in a combination that they never had at one moment. A scan of 100 workflow files takes less than a millisecond on a local disk (section 10); two deploys within one attempt are needed.
  6. A folder on the way that was no link when it was walked and is replaced by a link afterwards: a listing of that walked path follows the new link. 136, section 14, has the same limit for a read.
  7. One link that is reached under two walked paths, on a volume that ignores case or through two mounts, and that is replaced twice during one attempt. With one replacement the end check finds it: one of the two kept texts no longer is the text of the link.
  8. A file system on which a listing leaves out, or gives twice, an entry that is renamed over while the folder is listed. POSIX allows it. It was not seen on APFS, ext4, tmpfs and overlayfs (M7).
- H5. *What a result is worth afterwards.* A `SpaceScan` and the text of a working directory describe the moment of the call. `WorkflowFile::read` walks its path anew (136 Y3) and may read a file of the next tree; the stamp is there to tell (134 T4, B3). The folder that a step enters is the one that the returned text names when the step starts (D6; 125).

### A path that nobody changes

- G1. A scan and a lookup answer as on main, for every folder and every working directory, with these differences and no others. The first five are those of 136 G2, which now hold for the scan and the lookup too.
  1. *More than 40 links on the way of one question:* the error `TOO_MANY`, of the kind `Other`, where the system has an error of its own kind. It is carried as before: `ScanError::Read`, a fault `Read`, or `WorkdirError::Read`.
  2. *33 to 40 links on macOS:* followed, where the system refuses the path.
  3. *A question that ends in a link of another user, in a folder that every user may write and that has the sticky bit:* refused by 136 X13. Linux refuses it too while `fs.protected_symlinks` is 1, with an error of the same kind and another text; macOS follows it.
  4. *On macOS, a link whose text the user of the daemon may not read:* refused by 136 X14, where the system follows the link. It is the one difference by which a folder that was scanned until this task is refused.
  5. *On Linux, a link on a mount with the option `nosymfollow`:* followed, where the system refuses it. It is the one difference by which a scan reads what the system refuses.
  6. *A space folder that may not be searched, given with a `/` at its end:* `ScanError::Read` with the folder as given, by 136 X4, where main has `ScanError::Read` with `<stem>/pero`. The kind is `PermissionDenied` in both.
  7. *A working directory whose candidate is, or leads through, a link whose text ends with `/` and leads to a folder that may not be searched:* `WorkdirError::Read`, by 136 X4, where main has `CannotEnter`. The kind is `PermissionDenied` in both.
  8. The links of `/proc` that stand for an open file, and a path without links that is longer than the system takes in one call: as 136 G2, points 6 and 7.
- G2. The scan and the lookup read one more thing of the process than before: the effective user id, in 136 X13 only (134 G4 as section 7 changes it). They still read no clock and no environment, start no thread, keep nothing between two calls and write no log.
- G3. *The cost.* With `p` the number of parts of the text of the space folder, and for a folder on whose way no link lies: one attempt asks `p` times `read_link` and, after each of them, one `symlink_metadata` for the same part (136 X3; text of 139), one `symlink_metadata` for the folder, one for its entry `pero`, one for every entry that 134 asks about, and one `read_dir` for every folder that 134 lists; its end check asks nothing. Against main that is `2p` questions more for a scan (text of 139: `2p` for `p`) and none more for a file. Every link on the way adds: one `read_link` for the link and one for every part of its text, with one `symlink_metadata` more for every part of the text that names an entry which is no link (text of 139); one `symlink_metadata` for the folder of the link when the link is at the last part of its question, and one more for the link when that folder is one of 136 X13; one `symlink_metadata` for what it leads to, when it is an entry; and one `read_link` at the end check. A lookup asks, for every root that it reaches, one `read_link` for every part of the candidate, one `symlink_metadata` more for every part of it that is there and is no link (text of 139), one `symlink_metadata`, and one `read_link` more for the folder that is found. Section 10 has the numbers.

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. No frozen acceptance test changes: `git diff --exit-code main -- tests/acceptance` names only new files, all below `tests/acceptance/tests/config_links/`. The targets `config_sources`, `config_open` and `preflight_layers` pass as they are.
- W3. `Cargo.toml`, `Cargo.lock`, `crates/pero-config/Cargo.toml` and `tests/acceptance/Cargo.toml` are unchanged. No dependency is added.
- W4. The branch changes only the files that section 9 lists.
- W5. The documentation comments say what this task changed: those of `scan_space` and of `resolve_workdir` say that the symbolic links are read by the crate and never followed by the system, that a call makes at most two attempts, and name the refusal of E4; the comment of every field `source` whose error the crate may have built says so, and that is the field of `SecretsError::Read`, `WorkflowFileError::Read`, `ScanError::Read`, `ScanEntryError::Read` and `WorkdirError::Read`; the documentation of the crate no longer says that the scan and the lookup let the system follow links.
- W6. No file below `crates/pero-config/src` holds the text `unsafe_code` or `target_os`, also not in a comment (134 W5). `src/sources.rs` and `src/workdir.rs` ask the file system only through `src/links.rs`: outside their test modules they call none of `std::fs::metadata`, `symlink_metadata`, `read_link`, `read_dir` and `canonicalize`, open no file by a path, and call no method of `std::path::Path` that asks the file system.
- W7. The documents of 134 and of 136 hold the texts of section 7: `git apply --check -R --unidiff-zero tasks/137-config-scan-links/amendments.diff` succeeds.

## 6. How it is tested

`test-cases.md` has the cases. The rules below bind every case of kind A; they are those of 136, section 6, T1 to T7, for a new target, with what a third allowed answer changes.

- T1. A test works in a new temporary folder, without a clock, without a runtime that waits and without the network. It never sleeps, reads the time or asserts how long something took. It waits only with `pero_acceptance::wait_for`, whose watchdog only ends a failing test. Outside its folder a test names `/bin/sh`, in case 30; and on Linux the support of the swap cases reads `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo` once in a run, for one line of its output on which no verdict depends.
- T2. Both systems run every case, and the acceptance crate has no `cfg(target_os)` and no `unsafe`. Two things depend on the system, as `pero_platform::Platform::current()` names it: the number of rounds of a swap case, and one command of case 6.
- T3. A swap case is rounds, counted answers, a bound and a watchdog, in the form that 135, 026 and 136 settled; `test-cases.md`, “The swap”, has it in full. Every answer of a call is decided at once: it is the first allowed answer, the second, the refusal where the case allows it, or it fails the case and is named. **Such a failure is never flaky and is never run again.**
- T4. No swap case passes by counting nothing: a round ends only when the reader has made its floor of calls, the swapper its floor of moves, and the reader has seen the first and the second allowed answer at least once each. A round in which the swap was not seen is ended by the watchdog and fails. The refusal need not be seen.
- T5. The bound for an answer that is not allowed is zero in every swap case. It was measured for each of them, with the scan and the lookup of this design and with the secrets read of 136 as merged, on macOS on APFS and on Linux on ext4, tmpfs and overlayfs (M5, M6, M10): no such answer in 33 100 000 scans, 49 500 000 lookups and 9 700 000 reads. (Text of 139: the macOS of these runs was 27. On a runner with macOS 26.7.3 the cases 20, 23, 27 and 30 each met an answer that is not allowed, in the first run of the target there; 139 has the cause, and the change of 136 X3 that answers it.)
- T6. *What a paced case allows.* With a paced swapper no call sees more than one move, so a second attempt is never out of date: the refusal of E4 is not allowed in the cases 25, 26 and 29, and an answer with it fails them. It was never seen with a paced swapper, in 6 800 000 scans and 10 500 000 lookups on ext4, tmpfs and APFS (M12). With a swapper that is not paced, between 3 in 1 000 and 89 in 100 of the scans and between fewer than 1 in 1 000 000 and 74 in 100 of the lookups ended with the refusal, by the layout and the file system (M12), and the cases 20 to 24, 27 and 28 allow it.
- T7. *What catches what.* A swap catches a fault by number and not for certain. For every fault that the probe ran, the table gives the cases that fail and how often the fault showed. A unit test holds each rule of this task for certain on both systems; the last row is a rule of 136.

  | The fault | The cases that fail, and how often an answer of the fault is not allowed | Held for certain by |
  | --- | --- | --- |
  | The scan of main: every question lets the system follow the links anew (M2) | 20 and 21: 62 to 64 of 100 scans on APFS, 99 of 100 on ext4. 22: 22 of 100 on APFS, 37 of 100 on ext4. 23: 2 of 100 on APFS, 10 of 100 on ext4. 25 and 26: 17 and 11 of 100 on APFS, 23 and 16 of 100 on ext4. 24: only the fault of the kernel, 27 in 2 000 000 on ext4, which is less than once in a run of the case, and never elsewhere; that case guards the form of a listing while an entry is renamed over (M7) and is no catch of this fault | The fixed cases 2 and 3, on both systems; the unit cases 41 and 44; case 73 |
  | A scan that reads the links itself and walks the whole text anew for every question (M3) | 20 to 23: 99, 96, 57 and 16 of 100 scans on APFS; 99, 99, 73 and 89 of 100 on ext4 | The unit cases 40, 41 and 44 |
  | A scan with one text for every link and no end check (M4) | 25 and 26: 14 and 26 of 1 000 scans on APFS; 33 and 19 of 100 on ext4. None of 20 to 24 | The unit cases 44 and 45 |
  | The lookup of main (M6) | 27: 7 of 1 000 lookups on APFS, 49 on ext4, 77 on tmpfs, 42 on overlayfs. 28: on ext4 only, 39 in 8 000 000, which is about 5 in a run of the case there. 29: 4 in 2 000 000 on ext4 and 1 in 200 000 on APFS, so not in most runs | The fixed cases 2, 3 and 8; the unit cases 41 and 46; case 73 |
  | A lookup with one text for every link and no end check (M4) | 29: 475 in 2 000 000 on ext4, about 95 in a run of the case there; 3 in 500 000 on APFS, where a run of two rounds seldom meets one. None of 27 and 28 | The unit case 46, on both systems |
  | A scan or a lookup that returns the refusal after one attempt that was out of date | 25, 26 and 29, which do not allow the refusal. Not run by the probe | The unit cases 43, 44 and 46 |
  | A read of a secrets file that takes the owner from a question about the path (M10) | 30: 49 of 1 000 reads on APFS, 72 on ext4, 198 on tmpfs, 85 on overlayfs | No unit test of this task; 136 holds it by the reading of its case 50 |

  A run of a case is its rounds: on Linux 20 rounds, which are at least 60 000 scans in each of the cases 20 to 26, 1 000 000 lookups in each of the cases 27 and 28 and 400 000 in case 29; on macOS 2 rounds, a tenth of that. So each fault that the probe ran is caught in every run on both systems by at least one case, with three limits: case 28 catches only the fault of the kernel, on ext4 alone; case 29 catches a lookup without the end check on Linux alone; and case 24 catches nothing by number. That is why case 74 runs the target on ext4 before the task is published, and why each of these rules has a unit test.

- T8. The swap cases take turns, one at a time, as in 136 (its T6): the fault of Linux needs a processor for each of the two threads.
- T9. A case that depends on who runs it gives its verdict for an ordinary user and says on standard error what it did not check for the user id 0, in the form of 136 (`as_user_0`).

## 7. Changed statements of 134 and 136

134 and 136 are closed, and their statements stand in their own files. As 136 did for 132, 133 and 134, the developer of 137 writes the new text into those files: a pointer paragraph at the head of each file, and the new text in the place of the old one, with a mark “(Text of 137: …)” that says what changed. Each change below has its place, its old text and its new text. An old text stands exactly once in its file; it was taken from the file by a program and not typed. A change replaces the old text by the new text and touches nothing else of the line. There are 22 changes in three files, and they hold from the merge of 137.

None of these files is a frozen test. The changes are of documents, and they are part of the pull request of 137, where the code reviewer reads them (case 64). What changes for the frozen tests is in section 8: nothing.

The file `tasks/137-config-scan-links/amendments.diff` holds all changes of this section as one diff, made by the same program from the same texts: `git apply --unidiff-zero tasks/137-config-scan-links/amendments.diff` makes them, and the same command with `--check -R` tells afterwards that they are in the files exactly (W7). This section is the text that binds. Where the diff no longer applies, because main has changed one of the files since, the developer makes that change by hand from this section and says so in `notes.md`.

### 7.1 `tasks/134-config-sources/spec.md`

The reason is the same for every change of this file unless it names another: the scan and the lookup no longer let the system follow a link (D1), a call is made of attempts (D2 to D4), and nothing of the public form changes (D5, D6).

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Task 136-config-open changed statements of this specification:
```

The new paragraph:

```text
Task 137-config-scan-links changed statements of this specification: the scan and the lookup of a working directory read the symbolic links on their way themselves, with the walk of 136, and never ask the system to follow one; one call is at most two attempts, and an attempt asks every link again at its end. Changed: D4, D9 and D27; the words “a question” and “a listing” of section 5.1; C2, C4 and F6; step 4 of L6, L10 and L11; G4; point 8 of the note for 222 and 210, and the note for 232 and 302. No public item changed. How the questions are asked, what an attempt is and what holds when a link is replaced stand in section 5 of `tasks/137-config-scan-links/spec.md`, and the old and the new text of each change in its section 7. This file holds the new text, and it holds from the merge of 137.
```

**(b) D4.** A text is added at the end of the decision. Old:

```text
it still asks nowhere which system it runs on. 136 D7.)
```

New:

```text
it still asks nowhere which system it runs on. 136 D7.) (Text of 137: from 137 on the scan and the lookup ask the file system through the private walk of 136, `src/links.rs`, which reads the effective user id with `pero_platform::current_uid` in one place, 136 X13. The stamp is still made of what `std::os::unix::fs::MetadataExt` gives, and no code asks which system it runs on. 137 D1.)
```

**(c) D9.** A text is added at the end of the decision. Old:

```text
Nothing here writes, so no link can make the daemon write outside the data root (A5).
```

New:

```text
Nothing here writes, so no link can make the daemon write outside the data root (A5). (Text of 137: “followed” means from 137 on that the scan reads the text of every link itself and goes on from it, by the walk of 136; the system is never asked to follow one. “A link that the system cannot follow” reads: a link that leads nowhere, or one on whose way more than 40 links lie. Three kinds of link are refused that the system may follow: more than 40 on one way, a link of another user at the end of a question in a folder that every user may write, and on macOS a link whose text may not be read. 137 G1 has every difference.)
```

**(d) D27.** The last sentence of the decision. Old:

```text
Links are followed by the system, also a link of a source that leads out of it, for the reason of D9 (A18).
```

New:

```text
Links are followed, also a link of a source that leads out of it, for the reason of D9 (A18). (Text of 137: the old sentence had “followed by the system”. The lookup reads the links itself, 137 L1. It still returns the text and no walked path, 137 D6.)
```

**(e) Section 5.1, the words “a question” and “a listing”.** The item of the list of words. Old:

```text
*A question* about a path asks the system what the path names, with links followed (`std::fs::metadata`). *A listing* reads the entries of a folder (`std::fs::read_dir`). Nothing else is asked of the file system by the scan and the lookup.
```

New:

```text
*A question* about a path asks what the path names, with links followed: the scan and the lookup read the text of every symbolic link on the way themselves, and the system is asked only about a path in which no part is a link (137 P1 to P6). *A listing* reads the entries of a folder (`std::fs::read_dir`), at the path that the walk came to (137 P7). The file system is asked with `std::fs::read_link`, `std::fs::symlink_metadata` and `std::fs::read_dir` and in no other way (137 P9). (Text of 137: the whole item. The old one had `std::fs::metadata` for a question and ended “Nothing else is asked of the file system by the scan and the lookup.”)
```

**(f) C2.** A text is added at the end of the statement. Old:

```text
When the path names something that is not a folder: `ScanError::NotAFolder { folder }`.
```

New:

```text
When the path names something that is not a folder: `ScanError::NotAFolder { folder }`. (Text of 137: the question is a walk of the text and one look at its end, 137 N1. `ScanError::Read` with the folder as given is also the refusal of a scan whose two attempts were both out of date, and of an attempt that read more than 10 000 links: 137 E4 and E6.)
```

**(g) C4.** The whole statement. Old:

```text
A scan lists the space folder at most once and the workflows folder of each source once, and nothing else. It never goes deeper, so no link makes it run in a circle.
```

New:

```text
In one attempt a scan lists the space folder at most once and the workflows folder of each source once, and nothing else. It never goes deeper, so no link makes it run in a circle. (Text of 137: “In one attempt”. A scan makes at most two attempts, 137 E4 and N6.)
```

**(h) F6.** A text is added at the end of the statement. Old:

```text
When a link makes one folder appear as two sources, each has its own files with its own paths.
```

New:

```text
When a link makes one folder appear as two sources, each has its own files with its own paths. (Text of 137: the links are read by the scan and not followed by the system, 137 P6 and N2 to N4, and within one attempt every link has one text, 137 P3.)
```

**(i) L6, step 4.** The whole step. Old:

```text
The candidate names a folder: one more question is asked, about the candidate followed by `/.`. When it succeeds, the candidate is returned. When it fails: `CannotEnter { workdir, path: candidate, source }`.
```

New:

```text
The candidate names a folder: one more question is asked, about the folder’s own entry `.`, at the path that the walk came to. When the folder may be entered, the candidate is returned. Otherwise: `CannotEnter { workdir, path: candidate, source }`. (Text of 137: the old step asked “about the candidate followed by `/.`” and said “When it succeeds” and “When it fails”. 137 P8 and L1.)
```

**(j) L10.** The first sentence of the statement. Old:

```text
Links are followed by the system in every question.
```

New:

```text
Links are followed in every question: the lookup reads them itself, with the walk of 136, and all roots of one lookup are asked within one attempt (137 L1, L2). (Text of 137: the old sentence read “Links are followed by the system in every question.” `Read` with the candidate of the first root is also the refusal of a lookup whose two attempts were both out of date, 137 E4.)
```

**(k) L11.** The whole statement. Old:

```text
The lookup asks the file system only the questions of L6: at most one for every root, and one more for the root that is found. It lists nothing, opens nothing and writes nothing.
```

New:

```text
In one attempt the lookup asks only the questions of L6: at most one for every root, and one more for the root that is found. It lists nothing, opens nothing and writes nothing. (Text of 137: “In one attempt”, and “asks only” for “asks the file system only”: a question is a walk of the candidate, which asks the system once for every part, and an attempt asks its links again at its end. A lookup makes at most two attempts. 137 L1, E2, E4.)
```

**(l) G4.** The exception in the first sentence. Old:

```text
with one exception: `WorkflowFile::read` reads the effective user id when its path ends in a symbolic link that lies in a folder which every user may write and which has the sticky bit, to compare it with the owner of the link (136 X13).
```

New:

```text
with one exception: `WorkflowFile::read`, `scan_space` and `resolve_workdir` read the effective user id when a question of theirs ends in a symbolic link that lies in a folder which every user may write and which has the sticky bit, to compare it with the owner of the link (136 X13). (Text of 137: `scan_space` and `resolve_workdir` in the exception, and “a question of theirs” for “its path”. 137 P4, G2.)
```

**(m) The note for 222 and 210, point 8.** A text is added at the end of the point. Old:

```text
a file that is read half written fails layer 1 and sends a notification for nothing.
```

New:

```text
a file that is read half written fails layer 1 and sends a notification for nothing. (Text of 137: this is a rule and no longer advice, for the reload command too: 136, section 13, and it stays after 137. A scan that is made while a symbolic link on its way is replaced by a rename now gives the old state, the new state or a `ScanError` (137 H1, H2), so the rule is not needed for that. It is needed for what 137 H4 lists, above all for a link that is removed and made again and for a change that is made in place. A scan that is refused because its links changed during both attempts is a `ScanError` like every other: point 2 holds for it.)
```

**(n) The note for 232 and 302.** A text is added at the end of the note. Old:

```text
with what 136, section 13, says of it.)
```

New:

```text
with what 136, section 13, says of it.) (Text of 137: and what 137, section 12, adds to it: where a deploy makes its spare link, and that it changes or removes the old tree only after the link has left it.)
```

### 7.2 `tasks/134-config-sources/test-cases.md`

Both cases are readings of the code. Their numbers stay, and each is read together with a case of this task, because what `src/sources.rs` and `src/workdir.rs` reach is now `src/links.rs`.

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Task 136-config-open changed two cases of this file, 65 and 69,
```

The new paragraph:

```text
Task 137-config-scan-links changed two cases of this file, 68 and 70, which are readings of the code. The old and the new text of each stand in section 7 of `tasks/137-config-scan-links/spec.md`. This file holds the new text, and it holds from the merge of 137. No case of kind A changed, and the frozen target `config_sources` is as it was.
```

**(b) Case 68.** The cell “Expected”. Old:

```text
It asks the file system by `std::fs::metadata` and `std::fs::read_dir` only: no `canonicalize`, no `symlink_metadata` that decides anything, no open of a file. It lists the space folder at most once and each workflows folder once, and no listing is inside a recursion or a loop over what a listing found below a workflows folder.
```

New:

```text
It asks the file system only through `src/links.rs`, as case 60 of 137 reads it: no `std::fs::metadata`, no `canonicalize`, no open of a file. In one attempt it lists the space folder at most once and each workflows folder once, and no listing is inside a recursion or a loop over what a listing found below a workflows folder. (Text of 137: the first sentence, and “In one attempt”. The case is read together with case 60 of 137.)
```

**(c) Case 70.** The cell “Expected”. Old:

```text
The file system is asked only by `std::fs::metadata`, once for every root that is reached and once more for the folder that is found.
```

New:

```text
The file system is asked only through `src/links.rs`, as case 61 of 137 reads it: in one attempt one walk and one look for every root that is reached, and one question more for the folder that is found. (Text of 137: this sentence. The case is read together with case 61 of 137.)
```

### 7.3 `tasks/136-config-open/spec.md`

Two findings of the code review of 136, for the backlog (section 13, points 3 and 4). Neither changes what a read of 136 does, and no frozen test of 136 holds either text.

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
This task builds on 130 to 135 and on 026.
```

The new paragraph:

```text
Task 137-config-scan-links changed four places of this specification, none of which changes what a read does: D6, X12 and the last point of section 11 say how many link texts one walk keeps, and one row of the table in T6 says on which system two cases catch a fault. Both are findings of code review 1 (its findings 4 and 3). The old and the new text of each stand in section 7 of `tasks/137-config-scan-links/spec.md`. This file holds the new text, and it holds from the merge of 137.
```

**(b) D6.** The end of the third sentence. Old:

```text
so a circle through one link ends at the bound as before, and at most 40 texts are ever kept.
```

New:

```text
so a circle through one link ends at the bound as before, and at most 41 texts are ever kept by one walk. (Text of 137: 41 for 40, and “by one walk”. X12 says why.)
```

**(c) X12.** The fourth sentence of the statement. Old:

```text
A text that is used again counts as X3 says, so at most 40 texts are kept.
```

New:

```text
A text that is used again counts as X3 says, so one walk keeps at most 41 texts: a text is kept when the system gives it, before it is counted, and the walk that ends by X9 has kept the text that ended it. (Text of 137: the old sentence ended “so at most 40 texts are kept”. Code review 1, finding 4: the code keeps first and counts then, which is what X3 says, and nothing can be observed of the one text more. An attempt of a scan or of a lookup keeps the texts of all its walks, 137 P3 and E6.)
```

**(d) T6, the row “No second attempt after `NotFound`”.** The whole row. Old:

```text
| No second attempt after `NotFound` | 32, 37 | both, on every file system | Linux: about 110 in 400 000 calls. macOS: about 3 in 40 000 (M15) |
```

New:

```text
| No second attempt after `NotFound` | 32, 37 | Linux, on every file system | About 110 in 400 000 calls. On macOS the probe saw about 3 in 40 000 (M15), which the two rounds of a case there do not reach: with this fault in the code the target passed on macOS, 31 of 31 (code review 1, finding 3). The unit tests hold it on both systems: case 43, and the test of the walk that 137 widens (137, case 49). (Text of 137: the third cell read “both, on every file system”, and the fourth “Linux: about 110 in 400 000 calls. macOS: about 3 in 40 000 (M15)”.) |
```

**(e) Section 11, “Memory and descriptors”.** One number. Old:

```text
the kept texts of at most 40 links with their walked paths (X12)
```

New:

```text
the kept texts of at most 41 links with their walked paths (X12; text of 137: 41 for 40)
```

## 8. The frozen tests

No line that another task froze under `tests/acceptance/` changes. The freeze of this task is the new folder `tests/acceptance/tests/config_links/` and nothing else.

Three frozen targets call what this task changes, and each stays as it is:

- **`config_sources` (134)** calls `scan_space` and `resolve_workdir` on folders that nobody moves. The probe ran the layouts of its cases with main and with the design side by side (M1). Where the design answers otherwise than main (G1), no frozen case looks: the cases with a link in a circle compare the variant and the path and say of the cause “the kind of the cause differs by system and is not compared” (`folder.rs:69`, `files.rs:123`, `workdir.rs:546`); no case has more than 32 links on a way, a space folder that is closed and given with a `/` at its end, or a working directory behind a link whose text ends with `/`.
- **`config_open` (136)** calls `scan_space` to get the `WorkflowFile` values that it reads, each time before a swapper starts. Its case 16 scans through a link of the user of the tests in a folder with the sticky bit; the design follows that link as main does (M1).
- **`preflight_layers` (220)** calls `resolve_workdir` through the check, on folders without links below the temporary folder.

That the three targets pass is not known from a run: there is no `pero-config` of this design yet (section 16). The first run is `scripts/check.sh` of the developer (W1, W2).

One finding of the code review of 136 asks for a case that the frozen target `config_open` lacks: a swap that tells the owner of the opened file from the owner of what the path names. It is not added to that target. It is case 30 of the new target (section 13, point 2), so no frozen file changes for it.

## 9. Files and the crate

The task owns the crate `pero-config`.

The developer changes:

| File | What |
| --- | --- |
| `crates/pero-config/src/links.rs` | The attempt of a scan and of a lookup: the place, the question about an entry, the listing, the enter check, the end check, the bound, and the decision on a second attempt (section 4.4; P1 to P9, E1 to E7), with their unit tests. `open_file` and the walk of 136 keep what they do. One part more in one unit test of 136 (section 13, point 1) |
| `crates/pero-config/src/sources.rs` | `scan_space` asks through `links` (N1 to N7). The comments of W5, among them that of the field `source` of `WorkflowFileError::Read` |
| `crates/pero-config/src/workdir.rs` | `resolve_workdir` asks through `links` (L1 to L3). The comments of W5 |
| `crates/pero-config/src/error.rs` | One comment: that of the field `source` of `SecretsError::Read` (W5; section 13, point 5). No code |
| `tasks/134-config-sources/spec.md`, `test-cases.md` | Sections 7.1 and 7.2 |
| `tasks/136-config-open/spec.md` | Section 7.3 |
| `tasks/137-config-scan-links/notes.md` | What was done |

The design leaves these in the task folder beside the two files of the designer: `amendments.diff` (section 7); `notes.md` with the section “Design 1”; and the folder `probe/`, which is the record of section 2 and nothing else: the one program (`src/main.rs` with its manifest), the scripts of its runs (`run/`) and the output of every run (`out/`). The folder is no part of the workspace: its manifest has a `[workspace]` table of its own, so `cargo build --workspace` and `scripts/check.sh` do not see it, and nobody changes it after the design. The developer writes the code from this specification and not from the program, and the acceptance test author does not read it. The design also changes `docs/open-questions.md`: the section `## 137-config-scan-links`, and one empty line in the section of 136 (section 13, point 6).

The acceptance test author adds `tests/acceptance/tests/config_links/`, with `main.rs` and its modules, and a list of the tests in `notes.md`. Cargo finds the target by its folder; no manifest changes.

Nothing else is touched. In particular: nothing below `crates/pero-platform/` and `crates/pero-preflight/`; `crates/pero-config/src/secrets.rs`, `lib.rs` unless its crate comment says how the scan follows links (W5), and the other files of the crate that are not named above; every `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and every other target under `tests/acceptance/tests/`; `clippy.toml`, `scripts/`, the CI files and `CLAUDE.md`.

## 10. Dependencies and cost

- **No new dependency**, of the crate or of the workspace (W3). The scan and the lookup use `std::fs::read_link`, `std::fs::symlink_metadata`, `std::fs::read_dir`, and `pero_platform::current_uid`, which the walk of 136 calls already.
- **Questions, for a folder without links on its way** (G3; counted by the probe, M9). A scan asks one `read_link` and one `symlink_metadata` for every part of the text of the space folder, and nothing more than main for a source or a file: with a space folder of 5 parts, 113 questions where main asks 103 for one source with 100 workflow files, and 263 where main asks 253 for 50 sources with 2 files each. (Text of 139: the `symlink_metadata` for every part, 113 for 108 and 263 for 258. The probe counted 108 and 258; the new numbers follow from them and from 136 X3.) The end check asks nothing.
- **Questions, with links.** One link above the space folder: 2 more for a scan, the text of the link and the end check, plus one for every part of its text. A workflow file that is a link costs, beside the one question that tells that it is a link: its text, one question for every part of the text, the folder of the link (136 X13), the look at what it leads to, and the end check; 10 questions more for a text of 6 parts, and by the text of 139 one more for every part of the text that names an entry which is no link, 16 at most.
- **Time, nothing moved** (M9). One scan of one source with 100 workflow files: 73.7 microseconds on ext4 where main takes 69.9, 65.5 on tmpfs (main 66.3), 78.9 on overlayfs (76.2) and 167.8 on APFS (164.4). With 50 sources of 2 files: 219.6 microseconds on ext4 (main 214.9), 191.0 on tmpfs (183.4), 247.9 on overlayfs (237.1) and 1 209.5 on APFS (1 229.8). With 100 workflow files that are all links with a text of 6 parts: 479.3 microseconds on ext4 (main 79.5), 454.7 on tmpfs (71.0), 531.7 on overlayfs (106.5) and 969.0 on APFS (213.0); here main lets the system follow each link in one call, and the design asks 10 questions for it. One lookup with two roots, found in the second: 5.61 microseconds on ext4 (main 1.23), 5.20 on tmpfs (1.65), 5.02 on overlayfs (1.38) and 19.41 on APFS (3.15); the lookup asks one question for every part of every candidate, where main asks one for the whole candidate. (Text of 139: the times of this point were measured before 139 added the `symlink_metadata` after a `read_link` that gave no text. They were not measured again; section 9 of the specification of 139 says what the added questions cost.)
- **When.** A scan runs for every folder-managed space at the start, at a reload and at every periodic check, which is every half a minute. A daemon with 100 workflow files in plain files therefore asks two questions more for every part of the path of its space folder in half a minute, 8 to 26 for the 4 to 13 parts of the probe, some microseconds (text of 139: two for one); with 100 workflow files that are all links it spends about 0.4 milliseconds more in half a minute, on macOS about 0.8. A lookup runs when a step, a hook or a notification starts and when a check asks; the 4 to 16 microseconds that it costs more stand beside the start of a process. An idle daemon makes no lookup. The lightness budget is not touched.
- **A second attempt** doubles the call. It is made only when a link on the way changed during the first (E4), so once for a deploy that moves its link during a scan.
- **Memory.** A call keeps nothing after it returns (134 R5). While it runs, an attempt holds the texts of the links that it read, each with its walked path: nothing for a space without links, about 20 kilobytes for 100 workflow files that are links, and at the bound of E6, with paths of 100 bytes, about 2 megabytes. The budget of 30 megabytes is measured on an idle daemon, which holds no attempt.
- **Time at the bound.** A scan with 10 000 links on its way, 250 workflow files through 40 links each, asked 31 769 questions in the probe, the end check among them (M1).

## 11. Split, and tasks elsewhere

The task fits one pull request: one private module grows by the attempt and its border, two functions are moved onto it in place, one acceptance target is new, and three documents get marked changes. By the prototype that is about 200 new lines in `src/links.rs` and about 150 changed lines in `scan_space` and `resolve_workdir`, tests not counted. It is not split.

One task is new, and it is in another crate. In the form of the board:

| Id | Part | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `224-preflight-environment-links` | Preflight and apply | Layer 2 of the check asks two questions below the working directory that `resolve_workdir` found, and both let the system follow links: what the program of a command names (`crates/pero-preflight/src/environment.rs:248`) and whether a schema file is there (`:357`), each with `std::fs::metadata` for a path made of the returned text. While a link above the working directory is replaced, such a question can answer for the other tree than the lookup did, and on ext4 it can go astray as the scan did (136 M9). The finding is then wrong for one check: a program “not found” that is there. The two questions are asked with the walk of `pero-platform` (028), in one attempt with the lookup if 028 offers that. Until then 222 should not let one failed check of layer 2 stand for long; that is for its design | 028, 137 | Nobody; 222 should know of it |

No change of the contracts and none of `pero-platform` is needed by this task.

**What 028 must offer, so that 138 is a swap.** 138 replaces `src/links.rs` by calls of `pero-platform`. It is a swap and no redesign when the walk of 028 offers what section 4.4 names, in whatever form: an attempt that keeps one text, or one handle, for every link over all its walks; a walk of an absolute text; a question about one entry of a place that costs one call for an entry that is no link; a listing at a place; the question whether a folder may be entered; the end check over everything the attempt read; the count of links carried from a place into a walk below it (P2); and a bound on what an attempt keeps. `src/sources.rs` and `src/workdir.rs` see places and never a path (D11), so a place may be an open folder there. Two things get better in 028 without a change here: a link that is known by its device and its file number closes H4, point 7; and a walk by folder handles closes H4, point 6.

**For 028 and 138, a thing that this task did not take (D9).** The two reads of 136 could take the end check of E2 as well. It would close two limits of 136, section 14, for them: two different links of one path that are both replaced within one read, and one link under two walked paths that is replaced once. Its price is one `read_link` for every link of the path and a second kind of “out of date” in 136 X8. It belongs to the task that touches the reads next, which is 138.

## 12. Notes for other tasks

- **The main session.**
  1. One row for the board (section 11): `224-preflight-environment-links`. 137 waits for nothing new.
  2. The freeze of this task is `tests/acceptance/tests/config_links/` alone (section 8).
  3. As for 136, the Linux cases should not be left to the pull request check alone: the cases that look for the fault of Linux catch it only on ext4 and only by number (T7). The integration tester runs the target `config_links` in a container on the ext4 volume before the task is published (case 74; `notes.md`, “Design 1”, has a model of the script).
  4. The points for the person are in section 15.
- **The acceptance test author.** The target `config_links` has a support module of its own; test targets share no code. Its swap support is that of `config_open` with three things more: an answer may be the refusal (T3), a swapper may take a spare name that the case gives (the cases 22 and 24), and a case may have one allowed answer only (case 29). The helpers for a secrets file in case 30 are a copy of those of `config_open`. Nothing of `tests/acceptance/src/` changes.
- **138 (`pero-config` calls the walk of `pero-platform`).** It changes `src/links.rs` and nothing above it (D11; section 11). The unit cases 40 to 48 of `test-cases.md` are written against the border of section 4.4 and move with what they test or stay, as 138 decides; the acceptance cases of 137 call `scan_space` and `resolve_workdir` and survive the swap unchanged.
- **222 (the reload) and 210 (the periodic check).**
  1. *The two-scan rule stays* (136, section 13, point 3). What this task takes off it and what it leaves is H1 to H4: a scan that is made while a link on its way is replaced by a rename is now the old state, the new state or a `ScanError`, also when the old tree is removed right after the move. The rule is still needed for a link that is removed and made again, for a change in place such as a `git pull`, for a spare link inside a listed folder, and for the other points of H4. Each of these shows a state for a moment, and a second scan made right after the first sees another one.
  2. A scan that is refused because its links changed during both attempts is a `ScanError::Read` like every other (134, “What later tasks may rely on”, point 2): nothing is known, nothing changes, and the next check scans again. Its chain ends with `a symbolic link changed during each of the two attempts to read it`. Do not match that text; no decision needs it.
  3. `SpaceScan::same_as` is as it was. Two scans of the old state and of the new state differ as before.
- **200 and 202 (the engine).** `resolve_workdir` keeps its form (D5, D6). An error means that the step cannot start now, as before. One error is new in its cause: `WorkdirError::Read` whose chain ends with the text of E4, when a link on the way of the candidates changed during both attempts. It needs a move of a link during the first attempt and one more during the second, within the microseconds that a lookup takes (section 10), which the one move of a deploy cannot be; the engine treats it as every other `WorkdirError`, and a new attempt of the step looks the folder up anew. The text that is returned still holds the link (H5): the folder that the step enters is found by the wrapper (125).
- **220 (layer 2).** The check calls `resolve_workdir` and gets the same form. Its own two questions below the folder are the task of section 11.
- **125 (the working directory in the wrapper).** The decision that 136, section 12, left to this design is taken: `resolve_workdir` returns the path as given and no walked path (D6). So the wrapper gets a text that may hold a link which is replaced, and it walks that text itself, as 125 is described.
- **232 and 302 (install and the documentation).** Two items more for the words of 136, section 13, which have nine:
  10. *Where a deploy makes its spare link.* The link that item 3 makes under another name and renames must not be seen as a source: make it outside the space folder, or give it a name that starts with a dot, such as `.app.new`. In a workflows folder a name like `a.yaml.new` is safe as it is, because only names that end with `.yaml` or `.yml` are workflow files. A spare link `app.new` in a space folder is, for the moment that it exists, a source of its own with the workflows of the new release (M8).
  11. *When the old release may be changed.* A deploy changes or removes the old tree only after it has moved the link. Then a scan or a lookup that was reading the old tree notices the move and reads the new one (H2). A tree that is changed while the link still points to it is read as it is at that moment, half written or half removed (H4).

  And item 3 of that list now holds for the scan and for the lookup of a working directory too, with the limit that 136 names for the wrapper until 125.

## 13. The backlog of the code review of 136

The board gives this task the six P3 findings of `tasks/136-config-open/code-review-1.md`. Each is taken, and none changes what a read of 136 does.

1. **X8 (b) for a `NotFound` that the look or the open meets is held by no test on macOS** (`links.rs:388`). *Taken, as a unit test:* case 49. The unit test `a_target_that_is_removed_after_its_link_was_read_is_walked_again` gets one part more, as the finding describes it: a function of the test in the place of the questions replaces the link and moves the folder `r1` away directly after the question for the last part of the path, `<c>/r1/f`, so that the `NotFound` comes from the look and not from the walk; the read must give the file of the new target. It runs on both systems.
2. **No test tells the owner of the opened file from the owner of what the path names** (`secrets.rs:231-239`), “for the designer; the tests are frozen”. *Taken, as a new acceptance case in the new target:* case 30. The link that a space file names leads in turn to a secrets file of the user and to `/bin/sh`. A read that takes the owner from a question about the path answers `OpenToOthers` with the mode of `/bin/sh` there: 9 797 times in 200 000 reads on APFS (M10). The read of 136 as merged gave only the value or `ForeignOwner`, in 9 700 000 reads on the four file systems. No file of the frozen target `config_open` changes.
3. **The row of T6 “No second attempt after `NotFound` | 32, 37 | both” does not hold on macOS.** *Taken, as a marked change of the specification of 136:* section 7.3 (d). The row says Linux, and names the unit tests that hold the fault on both systems.
4. **The walk holds a 41st kept text for a moment** (`links.rs:292`). *Taken, as a marked change of the specification of 136, and no change of the code:* section 7.3 (b), (c) and (e). 136 X3 says that a text is kept when the system gave it and counted then, and the code does that; it was the sentence “so at most 40 texts are kept” that was wrong by one. P3 of this specification says the same order for an attempt, and E6 bounds what an attempt keeps.
5. **Two comments of a field `source` still say “The error of the system”** (`error.rs:441`, `sources.rs:157`). *Taken:* W5. With this task three more fields of that kind carry errors that the crate builds, so all five comments are written anew: `SecretsError::Read`, `WorkflowFileError::Read`, `ScanError::Read`, `ScanEntryError::Read` and `WorkdirError::Read`. Case 63 reads them.
6. **A missing empty line in `docs/open-questions.md`**, in front of “Added by development 1 of 136:”. *Taken by this design:* the commit of the design adds the line.

## 14. Known limits

- **What H4 lists.** Eight ways to a result that is neither the old state nor the new one, each outside what a rename of a link can do or what one attempt can see. The rule of 222 stands for them.
- **A refusal is possible where the system would have answered.** A call whose links change during both attempts returns no result. With a swapper that does nothing else, between fewer than 1 in 1 000 000 and 89 in 100 of the calls ended so (M12); with one move for every two calls, none. For a scan it costs one periodic check. For a lookup it is a step that does not start (section 12, the note for 200).
- **The result is a moment.** A scan and a lookup say what was there during the call. The read of a workflow file and the start of a step come later and walk their paths anew (H5).
- **The questions of layer 2 below a working directory** still follow links through the system (section 11).
- **What 136, section 14, lists for the walk** holds for every walk of an attempt as well: the gap between the two questions of 136 X13, a mount with `nosymfollow` (136 D21), and a link that may not be read on macOS (136 X14).
- **The swap cases catch by number.** Three faults are caught on Linux only, and the kernel fault only on ext4 (T7). A unit test holds each rule for certain on both systems.

## 15. Assumptions, and what is for the person

The concept says how the daemon learns of changed workflow files, by the reload command and a periodic check, and that the folder is the source of truth. It does not say what a scan is while the folder changes under it. The decision of the person of 2026-12-30 says it for one read. These are the assumptions that carry it over to a scan and a lookup; `docs/open-questions.md` has them under `## 137-config-scan-links`.

- **A1.** “The old state or the new state” of a scan is a statement about the whole result: what the same scan returns when nothing moves and every link on its way has one of the texts that it had during the call (H1). A result is never made of two trees.
- **A2.** A call makes at most two attempts and then refuses (D4). There is no result with a mark “not settled”.
- **A3.** The refusal is carried by the `Read` variants that exist, with a text of its own, and no variant is added (D5, D12).
- **A4.** An attempt keeps at most 10 000 link texts, the number of `MAX_SCAN_ENTRIES` (D8).
- **A5.** The lookup returns the path as given, not the walked path (D6).
- **A6.** Where a deploy makes its spare link, and when it removes the old tree, is said to the operator and not checked (D10; section 12).
- **A7.** The rule of 136 X13 is asked for an entry of a listing as for the last part of a path, which is what Linux does for the question that main asks about the entry (P4).
- **A8.** The two reads of 136 do not get the end check in this task (D9).

**For the person:**

1. *The decision is met for a source in the scan with this task, in this sense:* while a link on the way of a space folder, of a source, of a workflows folder or of a workflow file is replaced by a rename, a scan returns the old state, the new state or an error, and the same holds for the lookup of a working directory behind a link, an apps root included. It was measured: no other answer in 33 100 000 scans and 49 500 000 lookups on ext4, tmpfs, overlayfs and APFS, where main gave a mix in up to 99 of 100 scans. The step itself still enters its folder through the system until 125.
2. *What it is not:* a promise for a deploy that changes a tree in place, that removes its link and makes it again, or that makes its spare link as a visible entry of the space folder (H4). The rule of 222, a second scan before the daemon acts, stays for those. Is that split right, or should the daemon also try to notice a tree that changes without a link moving? The design does not: nothing but the links can be asked again at a bounded price.
3. *A refusal can stop a step.* When the links on the way of a working directory change during both attempts of one lookup, the lookup refuses and the step does not start. One move of a link cannot do that: it needs a second move within the microseconds of the second attempt. A script that moves links in a loop can, and so can a deploy that moves two links on the way of one lookup at almost the same moment. The design leaves it to the retries of the step. If a step must never fail for this, 200 can look up a second time.
4. *The words for the operator* get two items (section 12): where the spare link is made, and that the old release is removed after the move.
5. *One task is proposed outside the crate* (section 11): the two questions of layer 2 below a working directory.
6. *On macOS a scan refuses what 136 already refuses for a read:* a link whose text the user of the daemon may not read (136 X14). From this task on, such a link above a space folder fails the scan of the space, and such a link as a source or as a workflow file is a fault of that entry, where the scan of main followed it (M1). The way out is the one of 136: `chmod -h a+r <link>`.

## 16. Not verified

- **The cases were not written out as tests.** The probe is a program of its own: it holds the scan and the lookup of this specification beside those of main and ran them on the layouts of the cases. So an expected value of `test-cases.md` follows from the statements and from the probe, and step 2a is the first time that the cases meet a compiler.
- **The frozen targets were not run against the design** (section 8).
- **Nothing ran as the user 0**, and nothing with a link of a second user: the refusal of 136 X13 for an entry of a listing is held by a unit test with built values (case 47) and by the reading of case 62. 136 ran the rule itself with a second user (its M32).
- **Not run:** a mount with `nosymfollow`; the links of `/proc`; a path longer than the system takes; a volume that ignores case with one link under two spellings; a network file system; a listing of a folder with more than 9 000 entries while one is renamed over.
- **H1 for several links** was run with one link that is replaced and with two workflow files that lead through one link. Two different links that are replaced in one call were not staged; the statement follows from E2.
- **The numbers of section 10** are of one machine, a Mac with 12 processors and its container host. They say what the design costs beside main there, not what a scan costs on a disk of a server.
- **macOS has no ext4**, so the fault of Linux was seen in the container alone, on the kernel 7.0.12.
