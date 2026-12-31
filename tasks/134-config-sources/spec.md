# 134-config-sources: specification

Design iteration 1. Part “Config and spaces”, crate `crates/pero-config/`. Depends on 131-config-spaces (merged). Split from 131 by its design (`tasks/131-config-spaces/spec.md`, section 10).

Task 136-config-open changed statements of this specification: `WorkflowFile::read` reads the symbolic links of the path itself and opens the file with `pero_platform::open_regular`, which does not wait. Changed: D4 and D19; the steps 1 and 2 of B2; G4; W3; A11; the note for 232 and 302. The scan and the lookup of a working directory are as they were. The old and the new text of each change stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.

Task 137-config-scan-links changed statements of this specification: the scan and the lookup of a working directory read the symbolic links on their way themselves, with the walk of 136, and never ask the system to follow one; one call is at most two attempts, and an attempt asks every link again at its end. Changed: D4, D9 and D27; the words “a question” and “a listing” of section 5.1; C2, C4 and F6; step 4 of L6, L10 and L11; G4; point 8 of the note for 222 and 210, and the note for 232 and 302. No public item changed. How the questions are asked, what an attempt is and what holds when a link is replaced stand in section 5 of `tasks/137-config-scan-links/spec.md`, and the old and the new text of each change in its section 7. This file holds the new text, and it holds from the merge of 137.

## 1. Scope

The board line: the scan of the sources and the workflow files of a space folder, and the lookup of a working directory by the apps root search order.

In scope:

- `scan_space`: for the folder of a folder-managed space, the sources that the folder holds and the workflow files of their `pero/` folders, each with its path, the root of its source and a stamp that changes when the file changes; and beside them the entries that could not be read.
- `WorkflowFile::read`: the bytes of one workflow file, through a bound that the caller names.
- `SpaceScan::same_as` and `SpaceScan::hides`: the two questions that the periodic check and the reload ask of a scan.
- `resolve_workdir`: the folder that a working directory of a step, a hook or a notification names, by the rules of the concept: under the source root when it starts with `./`, otherwise in the apps roots in their order.

The border. This task finds files and reads their names, their kinds, their dates and, when asked, their bytes. It hands its callers paths, roots, stamps, faults and bytes. It does not read YAML, does not know the name of a workflow, computes no hash, compares nothing with an accepted version, and accepts, rejects, removes and stores nothing: that is 101 (layer 1 and the hash), 111 (the store), 220 (layer 2) and 222 (the reload, 016 B38 to B41).

Out of scope:

- Deciding which files of a reload are new, changed, duplicates or gone (222), and when the periodic check runs (210).
- Reading the configuration: the folder of a space and its apps roots come from `Space::folder()` and `Space::apps_roots()` of 131, as values.
- API-managed spaces: their workflow files are the accepted copies in the data root (111). They have no folder, and nothing is scanned for them. `resolve_workdir` serves them as every other space.
- Whether the program of a command is found, whether a schema file exists and every other check of layer 2 (220).
- An open that never waits for another process: it needs a call of the operating system that only `pero-platform` may make (section 10, “Changes elsewhere”).
- Anything of `docs/later.md`: workflows kept on S3 and the workflow editor write workflow files through the daemon, into the data root, and do not touch this scan.

## 2. Decisions

Each decision names what it follows from. “Concept” is `docs/concept.md` with the heading of the section; “CLAUDE” is `CLAUDE.md` with the name of the rule. A decision that the concept does not cover is an assumption: section 11 lists them, and `docs/open-questions.md` has them under `## 134-config-sources`.

- D1. **The border is the bytes.** The scan gives paths and stamps, the read gives bytes, and nothing here interprets them. Follows from the board line and from 016 B38, which defines the path and the root of a workflow file and leaves “which files of that folder these are” to this part; from CLAUDE, “Design rules” (a workflow is accepted by the daemon after the preflight check, and the copy is kept by the store); and from 111, which takes the accepted text and the two paths as values.
- D2. **No dependency on `pero-workflow`, and none on 101.** Task 101 (`check_bytes`, layer 1) is not merged. This task does not wait for it and does not use `parse_bytes` either: it never reads YAML, so it needs neither. The one thing it would take from that crate is the size limit of a workflow file, and the caller passes it to `WorkflowFile::read` as a number. So the two crates stay unrelated, 222 joins them, and no size limit is written down twice.
- D3. **Plain synchronous functions; the caller owns the thread.** The crate gets no Tokio and starts no thread. The results are owned values that are `Send + 'static`, so a caller moves the call to `tokio::task::spawn_blocking` when it wants to. CLAUDE, “Async runtime”: small reads are done in place, long blocking work goes to a blocking thread. A scan is a small read on a local disk (section 8, measured) and can be a long one when the spaces root is a network drive, which only the caller’s deployment knows; advice in section 10. This keeps the rule of 130 to 132 that `pero-config` is a library without a runtime, and it keeps the thin clients, which link this crate for `ClientConfig`, free of anything new.
- D4. **Only `std`; nothing of `pero-platform`.** The scan and the lookup need listings and questions about what a path names, and the stamp needs the numbers that `std::os::unix::fs::MetadataExt` gives on both systems. No code asks which system it runs on. CLAUDE, “Platform module”. What differs between volumes (letters, forms of a name) is decided by the volume and not by the system, so asking the system would give the wrong answer (D21). (Text of 136: the decision holds for the scan and for the lookup. `WorkflowFile::read` opens its file with `pero_platform::open_regular` from 136 on, so the crate depends on `pero-platform`; it still asks nowhere which system it runs on. 136 D7.) (Text of 137: from 137 on the scan and the lookup ask the file system through the private walk of 136, `src/links.rs`, which reads the effective user id with `pero_platform::current_uid` in one place, 136 X13. The stamp is still made of what `std::os::unix::fs::MetadataExt` gives, and no code asks which system it runs on. 137 D1.)
- D5. **What a source is on disk.** Concept, “Spaces and sources”: “A space folder is either a single source itself or holds several sources as subfolders”, and the workflows of a source “live in an agreed folder, pero/, at the root of the clone”. So: when the space folder holds a folder `pero`, it is the one source. Otherwise every direct subfolder that holds a folder `pero` is a source. Nothing deeper is looked at. The rule that the own `pero` wins, so that no source lies inside another source of the same space, is an assumption (A1). It has one consequence that a person must know: in a space of several sources no source can be a folder named `pero`.
- D6. **Which files are workflow files.** A regular file directly in the `pero` folder whose name does not start with `.` and ends with `.yaml` or `.yml`, the letters of the ending in any case. Subfolders of `pero` are not read. The concept says “the workflow YAML files” and no more; assumption A3. The two rules together pass over what editors and tools leave behind (`.export.yaml.swp`, `export.yaml~`, `#export.yaml#`, `export.yaml.bak`, `.DS_Store`) without a list of such names. The ending is compared without regard to case because a file `Export.YAML` that is silently not a workflow is the quiet fault that 131, design review 1, finding 2, named for space files. Every such file is a workflow file: the daemon has no way to tell another YAML file apart, so a file in `pero` that is no workflow is rejected by layer 1 at every reload (for the person).
- D7. **The name of a workflow is not the name of its file.** 016 B38: a file names a workflow by its field `name`, when it passes layer 1. So this task does not compare a file name with anything, does not require it to be a `WorkflowName`, and reports no duplicates: two sources may both hold `nightly.yaml`, and several files that name one workflow are 016 B39, step 2, which is 222. This answers 011 A22 as 131 intended (A4).
- D8. **A name that starts with `.` is passed over**, as a source and as a workflow file: `.git`, `.github`, `.venv` and the temporary files of editors. As 131 N3 does for the folders of the spaces root (A2).
- D9. **Links are followed, and nothing is refused for being a link.** The space folder, a source, a `pero` folder and a workflow file may each be a link, also one that leads out of the source or out of the spaces root. Concept, “Layout on disk and configuration”: “a space can point to any folder”; and the daemon “knows nothing about git” (CLAUDE, “Design rules”), so it does not know where a clone ends. Refusing a link out of the source would protect nothing: whoever can write a workflow file of a space can run any command as the user of the daemon (concept, “Access to spaces”, the two known limitations: the right to change a workflow of a folder-managed space belongs to whoever can write to the folder, and every step runs as the daemon’s user), and that includes reading every file a link could lead to. A link that the system cannot follow, one that leads nowhere or in a circle, is reported as a fault of that entry (D12). The scan never goes deeper than two folders, so no link makes it run in a circle. Nothing here writes, so no link can make the daemon write outside the data root (A5). (Text of 137: “followed” means from 137 on that the scan reads the text of every link itself and goes on from it, by the walk of 136; the system is never asked to follow one. “A link that the system cannot follow” reads: a link that leads nowhere, or one on whose way more than 40 links lie. Three kinds of link are refused that the system may follow: more than 40 on one way, a link of another user at the end of a question in a folder that every user may write, and on macOS a link whose text may not be read. 137 G1 has every difference.)
- D10. **Paths are texts and are not resolved.** A path of the result is the text of the space folder, a `/`, and names as the listing gave them. No link is replaced by its target and nothing is made canonical. CLAUDE, “Paths”; 016 M4 and B39 compare the paths of files as texts, byte by byte, and the record of a workflow keeps the path of its file as a text (`source_file`), so the same file must give the same text at every scan. A resolved path would change when a link is moved and would make an unchanged file look like a moved one.
- D11. **The order of the result is the byte order of the paths**, not the order of the listing, which differs between file systems. 016 B39: what a reload does never depends on the order in which the files are read.
- D12. **One bad entry does not hide the sound ones.** There are two levels. A fault that leaves nothing to say about the space fails the call (`ScanError`): the folder is missing, is no folder, cannot be listed, or holds more than the limit. Every other fault belongs to one entry (`ScanEntryError`) and is returned beside the sources and files that were read. Asked by the board line of this task (question 4); A7.
- D13. **A space folder that is missing or cannot be read is an error, never an empty result.** An empty result would make the reload remove every workflow of the space (016 B39, step 4): a drive that is mounted late, or a folder that a sync tool replaces, would wipe the space. A folder that exists and holds no source is an empty result, and then every workflow is removed. This is the design that 131 intended and its design review marked for the person (131 A16); A6.
- D14. **`hides` tells the reload what it must not remove.** A fault means “something is here and I could not read it”. A workflow whose file lies at or below the path of a fault may still be there, so step 4 of 016 B39 must treat it as a file that the reload rejected. `SpaceScan::hides(path)` answers exactly that, so the rule is written once and tested here.
- D15. **A limit of 10 000 entries for one scan** (`MAX_SCAN_ENTRIES`), counted over everything that the listings of the scan return. More is `ScanError::TooManyEntries`. The lightness budget is written for 100 workflows; the limit is a hundred times that, bounds the memory of one scan at about 2.5 MB and its time on a local disk at about 20 ms (section 8), and turns a space folder that points at the wrong place, such as a home folder, into a clear error instead of a slow daemon (A9).
- D16. **A name that is not UTF-8 or holds a control character is a fault, not a workflow file and not a source.** CLAUDE, “Paths”: Pero works only with UTF-8 paths. A path with a control character would break the one-line messages and the log, and 130 V2 refuses such paths in the configuration. Only an entry that would otherwise be a source or a workflow file is reported; any other entry with such a name is passed over like every other entry (A8).
- D17. **A file date is not the clock, and it is only compared for equality.** The scan gives every file a `FileStamp`: an opaque value that is equal for a file that did not change and that differs when the size, one of the two dates that the system keeps for a change, or the file itself (a replacement by rename) differs. No date is compared with the clock or with another date by order, so a date in the future or in the past is a value like any other and nothing here reads the time. CLAUDE, “Clock”; concept, “How the daemon learns about changes” (“a check of file dates”). A test sets the date of a file with `std::fs::File::set_modified` to a moment built from `std::time::UNIX_EPOCH`, which reads no clock and waits for nothing. What a stamp cannot see, and why that is safe, is T4 (A10).
- D18. **`same_as` is the periodic check’s question.** Two scans are the same when they have the same sources, the same files with the same stamps, and the same faults at the same paths. The periodic check keeps the last scan of each space and reloads when the next one is not the same. Defining “changed” here keeps the rule next to the stamp and under the tests of this task; when the check runs is 210.
- D19. **The read takes the bound from its caller and trusts only what it opened.** `read` reads the symbolic links of the path itself, asks what the path then names (so that a named pipe is refused without being opened), opens the file with `pero_platform::open_regular`, which does not wait, and then takes the kind and the size from the opened file itself and reads at most the bound plus one byte. So the bytes that are returned are always those of a regular file of at most the bound, whatever happened to the path in between, and no change of the path makes the open wait. (Text of 136: the whole decision but its title. The old text had one question with links followed and an open of `std`, and it named one window: a path that is a regular file at the question and a named pipe at the open made the open wait for a writer. 136 closed it; 136, X1 to X14 and Y1.)
- D20. **Nothing is kept between two calls.** No cache, no `static`. What a caller wants to remember, it holds as a value (the last `SpaceScan`). As 131 Z3 and 132 F1; the lightness budget.
- D21. **The system decides what a text names.** The scan asks for `<folder>/pero` and for the folder of the space by their texts. On a volume that ignores upper and lower case, a folder `Pero` therefore is the `pero` folder, and the folder `<spaces root>/Prod` is the folder of the space `prod`, although `Spaces::ignored()` of 131 lists it as ignored (131, design review 1, finding 3). On a volume that keeps case the same texts name nothing: `Pero` is not looked at, and the space folder is missing (`ScanError::Missing`). This task adds no rule of its own: the paths of the result have the configured text for the folder and the listed names below it. A name is not put into another Unicode form either: the bytes are those of the listing. Section 10 passes the report on to 300 (A20).
- D22. **The scan reads the folder it is given and knows no other space.** A space whose folder is the spaces root, or lies inside the folder of another space, is scanned by the same rules (131, design review 1, finding 5; 131 A14 allows two spaces on one folder). A file that two scans find is then a workflow file of both spaces, with the same path and the same root, and each space accepts it for itself. Whether that is reported at the start is passed on to 300 (A19).
- D23. **The working directory: text rules first.** Concept, “Spaces and sources” and “Environments”: a working directory is relative to the apps root, or to the workflow’s own source when it starts with `./`, “and never to where the daemon was started”. So an absolute path is refused, and so is a `..` component, which would leave the root that the rule names. The empty text and a control character are refused as 131 K6 does for the commands of the configuration. `.` alone means the source root, as `./` does. Nothing else in the text has a meaning: `~`, `$HOME` and `*` are names (A16, A15).
- D24. **The search order is the list it is given.** Concept, “Apps root search order”: “the daemon looks for an application there first and, if it is not found, in the main apps root”. The list is `Space::apps_roots()` of 131: the own apps root of the space when it has one, then the main one; the apps root of a parent is not in it (131 Q5). What is looked for is the whole working directory: the first root in which that path exists decides. The other reading, that the first component is the application and decides the root, is recorded as a question for the person (A12).
- D25. **Only “nothing is there” moves the search on.** When a root holds something at the path, that root decides: a folder that the daemon’s user may enter is the answer; a file, a folder that cannot be entered, and a question that fails for any other reason are errors, and the next root is not asked. A quiet fallback to the main copy of an application, because the developer’s copy has a wrong mode, would run other code than the person expects (A13).
- D26. **Found means: a folder that the user of the daemon may enter.** Concept, “Preflight check”, layer 2: “every working directory exists”. A folder that exists and cannot be entered fails the step at its start, at night; the lookup can see it with one more question that `std` offers on both systems, about the folder’s own entry `.`, which the system answers only for a folder that the user may search. Whether the user may read what lies in the folder is the command’s business (A14).
- D27. **The lookup returns a text and resolves no link.** The result is the root, a `/` and the cleaned working directory. It is what the engine records as `Invocation.workdir` (012) and what the check shows as `CheckedCommand.workdir` (016 B27): “the full path each step resolved to, so it is always clear which copy of an application ran” (concept, “Spaces and sources”). Links are followed, also a link of a source that leads out of it, for the reason of D9 (A18). (Text of 137: the old sentence had “followed by the system”. The lookup reads the links itself, 137 L1. It still returns the text and no walked path, 137 D6.)
- D28. **The source root is a value of the caller.** For a workflow of a folder-managed space it is `WorkflowFile::source_root()`, for an applied workflow the path that `pero apply` sent (concept, “Source root for applied workflows”), both kept by the store as `source_root`. Without one, a working directory that starts with `./` resolves to no folder (016 B27): `WorkdirError::NoSourceRoot`.
- D29. **No base type of the contracts appears in the interface.** `SpaceName`: the functions take a folder and a list of roots, and the caller knows the space. `WorkflowName`: the scan does not know it (D7). `ContentHash`: not computed here (D1). `Timestamp`: a file date is not a moment of the clock and is not shown to anybody (D17). A path is a `String` (CLAUDE, “Paths”).
- D30. **Messages** follow 130 to 132: lower case, no full stop, one line; a path is written without quotes, with every control character replaced by U+FFFD; a text that a person typed, such as a working directory, is written with `{:?}`. The fields hold the texts unchanged. CLAUDE, “Errors”.
- D31. **No split.** The scan, the read and the lookup are about 550 lines without comments in the throwaway implementation (`notes.md`), and 60 acceptance cases; 132, with 64, was of that size.

## 3. What this task adds and what it changes

Added to the crate root of `pero-config`: two functions, three types, four error enums and two constants (section 5). Nothing that 130, 131 or 132 exported changes, no setting is added, no key of a file, no row of `SETTINGS`, and no variant of `ConfigError`, `ValueError` or `SecretsError`.

Changed: the documentation comment of the crate in `src/lib.rs`, whose last sentence says that the sources belong to task 134.

Not changed: `crates/pero-config/Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml`, the contracts, and every frozen test of 130, 131 and 132.

## 4. Layout and ownership

The task owns nothing new outside `crates/pero-config/`. As in 130 to 132, no module of the crate is public and every public item is exported from the crate root. The new code lives in files of its own (suggested: `src/sources.rs` for the scan and the read, `src/workdir.rs` for the lookup), with the error enums next to the code that returns them; `src/lib.rs` gets the two `mod` lines, the export lines and the documentation.

## 5. Interface

### 5.1 Words

- *The space folder* is the folder that `scan_space` is given: `Space::folder()` of a folder-managed space.
- *A question* about a path asks what the path names, with links followed: the scan and the lookup read the text of every symbolic link on the way themselves, and the system is asked only about a path in which no part is a link (137 P1 to P6). *A listing* reads the entries of a folder (`std::fs::read_dir`), at the path that the walk came to (137 P7). The file system is asked with `std::fs::read_link`, `std::fs::symlink_metadata` and `std::fs::read_dir` and in no other way (137 P9). (Text of 137: the whole item. The old one had `std::fs::metadata` for a question and ended “Nothing else is asked of the file system by the scan and the lookup.”)
- *The stem* is the text of the space folder without the `/` characters at its end.
- *A source* is a folder whose entry `pero` is a folder. *Its root* is the path of the source, and *its workflows folder* is `<root>/pero`.
- *A workflow file* is what F1 and F2 define. *Its path* is absolute and *its root* is the root of its source, the words of 016 B38.
- *A fault* is a `ScanEntryError`: one entry that the scan could not use and reports beside its result.
- *A control character* is a character of the Unicode category Cc, as in 130: U+0000 to U+001F and U+007F to U+009F.
- *The chain* of an error is its text and the texts of its causes, joined by `: `, as in 130.

### 5.2 Public items

All at the crate root of `pero_config`.

```rust
/// The name of the folder of a source that holds its workflow files.
pub const WORKFLOWS_FOLDER: &str = "pero";

/// The most entries that the listings of one scan may return.
pub const MAX_SCAN_ENTRIES: usize = 10_000;

/// Reads the sources and the workflow files of the folder of a folder-managed space.
pub fn scan_space(folder: &str) -> Result<SpaceScan, ScanError>;

/// What one scan found.
#[derive(Debug)]
pub struct SpaceScan { /* private */ }

impl SpaceScan {
    /// The roots of the sources, in the byte order of their texts.
    pub fn sources(&self) -> &[String];
    /// The workflow files, in the byte order of their paths.
    pub fn files(&self) -> &[WorkflowFile];
    /// The entries that could not be read, in the byte order of their paths.
    pub fn faults(&self) -> &[ScanEntryError];
    /// Whether a fault lies at this path or above it.
    pub fn hides(&self, path: &str) -> bool;
    /// Whether the two scans found the same sources, files, stamps and faults.
    pub fn same_as(&self, other: &SpaceScan) -> bool;
}

/// One workflow file as a scan found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowFile { /* private */ }

impl WorkflowFile {
    /// The absolute path of the file.
    pub fn path(&self) -> &str;
    /// The root of the source that holds the file.
    pub fn source_root(&self) -> &str;
    /// What the scan saw of the file.
    pub fn stamp(&self) -> FileStamp;
    /// The bytes that the file holds now, when they are at most `max_bytes`.
    pub fn read(&self, max_bytes: usize) -> Result<Vec<u8>, WorkflowFileError>;
}

/// What a scan saw of a file without reading it. Equal for a file that did not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileStamp { /* private */ }

impl FileStamp {
    /// The size of the file in bytes, at the scan.
    pub fn size(&self) -> u64;
}

/// Finds the folder that a working directory names.
pub fn resolve_workdir(
    workdir: Option<&str>,
    apps_roots: &[String],
    source_root: Option<&str>,
) -> Result<String, WorkdirError>;
```

Two `WorkflowFile` values are equal when their paths, their roots and their stamps are equal. `SpaceScan`, `WorkflowFile`, `FileStamp` and the four error enums are `Send + Sync + 'static`. `SpaceScan` is not `Clone` and not `PartialEq`, because a fault keeps the error of the system as its cause; `same_as` is its comparison. The text that `Debug` gives for any of these types is not part of the interface.

The arguments of `resolve_workdir`: `workdir` is the field `workdir` of a `Step` or a `Hook` (011), absent when the command names none; `apps_roots` is `Space::apps_roots()` (131); `source_root` is the `source_root` of the workflow, absent when it has none.

### 5.3 Errors

None is `#[non_exhaustive]`. In every message, `{path}` and `{folder}` without `:?` stand for the text with every control character replaced by U+FFFD (D30); the fields hold the text as it is.

```rust
/// Why a scan gave nothing.
#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("the space folder {folder:?} is not an absolute path")]
    NotAbsolute { folder: String },
    #[error("the space folder {folder} does not exist")]
    Missing { folder: String },
    #[error("the space folder {folder} is not a folder")]
    NotAFolder { folder: String },
    #[error("cannot read {path}")]
    Read { path: String, #[source] source: std::io::Error },
    #[error("the space folder {folder} and the pero folders of its sources hold more than {limit} entries")]
    TooManyEntries { folder: String, limit: usize },
}

/// One entry that a scan could not use.
#[derive(Debug, thiserror::Error)]
pub enum ScanEntryError {
    #[error("cannot read {path}")]
    Read { path: String, #[source] source: std::io::Error },
    #[error("the entry {path} has the name of a workflow file and is not a regular file")]
    NotAFile { path: String },
    #[error("the entry {path} has a name that is not valid UTF-8")]
    NotUtf8 { path: String },
    #[error("the entry {path} has a name that holds a control character")]
    ControlCharacter { path: String },
}

impl ScanEntryError {
    /// The path of the entry: the field `path` of every variant.
    pub fn path(&self) -> &str;
}

/// Why the bytes of a workflow file were not read.
#[derive(Debug, thiserror::Error)]
pub enum WorkflowFileError {
    #[error("cannot read the workflow file {path}")]
    Read { path: String, #[source] source: std::io::Error },
    #[error("the workflow file {path} is not a regular file")]
    NotAFile { path: String },
    #[error("the workflow file {path} has more than {limit} bytes")]
    TooLarge { path: String, limit: usize },
}

/// Why a working directory names no folder.
#[derive(Debug, thiserror::Error)]
pub enum WorkdirError {
    #[error("the working directory is empty: leave it out to run in the apps root itself")]
    Empty,
    #[error("the working directory {workdir:?} holds a control character")]
    ControlCharacter { workdir: String },
    #[error("the working directory {workdir:?} is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./")]
    Absolute { workdir: String },
    #[error("the working directory {workdir:?} holds the path component \"..\"")]
    ParentComponent { workdir: String },
    #[error("the working directory {workdir:?} is relative to the source of the workflow, and the workflow has no source root")]
    NoSourceRoot { workdir: String },
    #[error("the root {root:?} is not an absolute path")]
    RootNotAbsolute { root: String },
    /// The message is below.
    NotFound { workdir: Option<String>, candidates: Vec<String> },
    #[error("{subject} leads to {path}, which is not a folder")]
    NotAFolder { workdir: Option<String>, path: String },
    #[error("cannot look at {path}, where {subject} leads")]
    Read { workdir: Option<String>, path: String, #[source] source: std::io::Error },
    #[error("cannot enter the folder {path}, where {subject} leads")]
    CannotEnter { workdir: Option<String>, path: String, #[source] source: std::io::Error },
}
```

In the last four variants, `workdir` is the working directory as the caller gave it, absent when the caller gave none, and `{subject}` stands for:

- `the working directory {workdir:?}`, when there is one, for example `the working directory "tasks/portal"`;
- `the working directory of a command that names none`, when there is none.

The message of `NotFound` is `{subject} is not found: nothing is at {candidates}`, with the candidates in their order, each written as a `{path}`, joined by a comma and a space; with no candidate it is `{subject} is not found: there is no apps root to look in`.

`source()` is the `source` field for the variants that have one, and `None` for the others. The field of a `ScanError`, a `ScanEntryError` or a `WorkflowFileError` that is named `folder` or `path` always starts with `/`, except in `ScanError::NotAbsolute`.

## 6. Behaviour

### The space folder

- C1. `scan_space(folder)` with a text that does not start with `/` returns `ScanError::NotAbsolute { folder }`, and the file system is not asked.
- C2. Otherwise one question is asked about `folder`, the text as given. When the system answers that nothing is there, which it also does for a link that leads nowhere: `ScanError::Missing { folder }`. When the question fails in any other way: `ScanError::Read { path: folder, source }`. When the path names something that is not a folder: `ScanError::NotAFolder { folder }`. (Text of 137: the question is a walk of the text and one look at its end, 137 N1. `ScanError::Read` with the folder as given is also the refusal of a scan whose two attempts were both out of date, and of an attempt that read more than 10 000 links: 137 E4 and E6.)
- C3. Every path of the result is the stem, a `/` and names, joined as texts. Nothing is resolved or cleaned: a link in the text stays, a `.` or `..` component of the given text stays, and no letter changes. So a folder given with `/` characters at its end gives the same result as without them; the error values of C1, C2, S4 and N1 keep the text as given, in `folder` and in the `path` of C2 and S4. For the folder `/` the stem is empty, the root of the one source is `/`, and its workflows folder is `/pero`.
- C4. In one attempt a scan lists the space folder at most once and the workflows folder of each source once, and nothing else. It never goes deeper, so no link makes it run in a circle. (Text of 137: “In one attempt”. A scan makes at most two attempts, 137 E4 and N6.)

### Sources

- S1. One question is asked about `<stem>/pero`. When it names a folder, the space folder is the one source of the space and its root is the stem (`/` for the folder `/`). The space folder is then not listed: its other entries are not looked at, also when they hold `pero` folders of their own.
- S2. When nothing is at `<stem>/pero`, or what is there is not a folder, the space folder is listed. An entry with the name `n` is a source with the root `<stem>/n` when all of these hold: `n` does not start with `.`; the entry is a folder; its entry `pero` is a folder; `n` is valid UTF-8 and holds no control character.
- S3. When the question about `<stem>/pero` fails in any other way than “nothing is there”: `ScanError::Read { path: "<stem>/pero", source }`.
- S4. When the listing of the space folder fails, at its start or at any entry: `ScanError::Read { path: folder, source }`.
- S5. These entries of the space folder are passed over without a word, whatever their names: an entry whose name starts with `.`; an entry that is not a folder; a folder that has no entry `pero`; a folder whose entry `pero` is not a folder.
- S6. For an entry of the space folder whose name does not start with `.`, the steps are taken in this order, and the first that applies ends the look at the entry. In a fault, the path is `<stem>/n`, with every part of `n` that is not valid UTF-8 replaced by U+FFFD.
  1. The question about the entry fails: the fault `Read { path, source }`. A link that leads nowhere gives this, with a cause of the kind `NotFound`.
  2. The entry is not a folder: passed over (S5).
  3. The question about its entry `pero` finds nothing, or something that is not a folder: passed over (S5). It fails in another way: the fault `Read { path: "<path>/pero", source }`.
  4. `n` is not valid UTF-8: the fault `NotUtf8 { path }`.
  5. `n` holds a control character: the fault `ControlCharacter { path }`.
  6. Otherwise the entry is a source (S2).
- S7. The root of every source is in `sources()`, also when its workflows folder holds no workflow file and when it cannot be listed (F3).

### Workflow files

- F1. The workflows folder of every source is listed. An entry is *a candidate* when its name does not start with `.` and ends with `.yaml` or `.yml`, where the ASCII letters of the ending are compared without regard to case: `a.yaml`, `b.yml`, `C.YAML` and `d.Yml` are candidates. Every other entry is passed over without a word and without a question about it: `e.yaml.bak`, `g.yaml~`, `#h.yaml#`, `.i.yaml.swp`, `.yaml`, `yaml`, `notes.txt`, a subfolder `schemas`.
- F2. For a candidate with the name `n` the steps are taken in this order, and the first that applies ends the look at the entry. The path is `<root>/pero/n` (`/pero/n` for the root `/`), with every part of `n` that is not valid UTF-8 replaced by U+FFFD.
  1. `n` is not valid UTF-8: the fault `NotUtf8 { path }`.
  2. `n` holds a control character: the fault `ControlCharacter { path }`.
  3. The question about the path fails: the fault `Read { path, source }`. A link that leads nowhere gives this with a cause of the kind `NotFound`, and so does a file that was removed between the listing and the question.
  4. The path names something that is not a regular file, such as a folder, a named pipe or a socket: the fault `NotAFile { path }`.
  5. Otherwise it is a workflow file with that path, the root of the source as `source_root()`, and a stamp taken from the answer of the question of step 3.
- F3. When the listing of a workflows folder fails, at its start or at any entry, the source gives the result one fault, `Read { path: "<root>/pero", source }`, and nothing else: none of its files and no other fault of it.
- F4. A folder inside a workflows folder is never listed. One whose name is a candidate is a fault by F2, step 4.
- F5. The scan opens no file and reads no byte of one. A named pipe in a workflows folder does not make it wait.
- F6. Links are followed in every question (D9). A source that is a link, a `pero` that is a link and a workflow file that is a link are a source, a workflows folder and a workflow file, with the paths of C3, which go through the link. When a link makes one folder appear as two sources, each has its own files with its own paths. (Text of 137: the links are read by the scan and not followed by the system, 137 P6 and N2 to N4, and within one attempt every link has one text, 137 P3.)

### The limit

- N1. Every entry that a listing of the scan returns is counted, whatever its name and kind: those of the space folder (S2) and those of every workflows folder. When the count passes `MAX_SCAN_ENTRIES`, the scan returns `ScanError::TooManyEntries { folder, limit: MAX_SCAN_ENTRIES }`, with `folder` as given. Exactly 10 000 entries are no error. In the case of S1 the space folder is not listed, so its entries do not count.

### The result

- R1. `sources()`, `files()` and `faults()` are sorted by the bytes of the root, of `path()` and of `ScanEntryError::path()`. So the files of the source `a-b` come before those of the source `a`, because `-` is less than `/`, while the root of `a` comes before the root of `a-b`.
- R2. `hides(path)` is true exactly when some fault has a path `p` such that `path` is `p`, or `path` starts with `p` followed by `/`. It compares texts and asks nothing of the file system.
- R3. `a.same_as(&b)` is true exactly when `a.sources() == b.sources()`, `a.files() == b.files()`, and the two lists of faults have the same length and, entry by entry, the same variant and the same `path()`. The cause of a `Read` fault is not compared. `same_as` is symmetric, and every scan is the same as itself.
- R4. A space folder that exists and holds no source gives `Ok`, with no source, no file and no fault. No failure is ever returned as an empty result (D13).
- R5. Nothing is kept between two calls. Two scans of a folder in which nothing changed in between are the same by R3.
- R6. An entry that the scan passes over (S5, F1) never changes a result: a scan before and a scan after such an entry is created, changed or removed are the same by R3, as long as the limit of N1 is not passed.

### Stamps

- T1. `stamp()` is taken at the scan, from the answer of the question that F2 asks, so for a link it describes the file that the link leads to. It holds five things that the answer says about the file: its device, its file number on that device, its size in bytes, its modification date and its change date, the dates as exactly as the system gives them. Two stamps are equal exactly when all five are equal. Nothing else is in a stamp: not the access date, the mode or the path. `stamp().size()` is the size.
- T2. So two scans give a workflow file equal stamps when, between them, nothing wrote to the file, replaced it, or changed what the system records about it, such as its mode, its owner, its names and its dates. Reading the file, with `read` or otherwise, does not change its stamp.
- T3. And two scans give a workflow file different stamps when, between them, any of these changed: its size; its modification date, by any amount that the file system keeps; or the file itself, which a rename of another file onto its path does, also when the new file has the same size and the same modification date.
- T4. Nothing more is promised to a caller. Bytes that are changed in place, with the same size, while both dates of the file stay the same within what the file system keeps, give an equal stamp; some file systems keep whole seconds only, and the change date of others moves in steps of some milliseconds. And a different stamp does not mean other bytes: a change of the mode gives one too. So a stamp is a reason to read the file again and never a proof that it did not change: the reload command reads the bytes of every file (016 B41).
- T5. No date is compared with the clock, and no two dates are compared by order. A file dated in the future, or before 1970, is scanned like any other, and its stamp obeys T2 and T3.

### Reading the bytes

- B1. `read(max_bytes)` returns the bytes that the file at `path()` holds at the call, all of them and unchanged, when they are at most `max_bytes`. Nothing is decoded or checked: bytes that are not UTF-8, a byte order mark and NUL bytes are returned as they are. An empty file gives no bytes.
- B2. The steps, in this order; the first that fails is returned, each with `path()` as `path`:
  1. The symbolic links of the path are read, and what the path then names is asked once (136, X1 to X6 and X12 to X14). A question fails: `WorkflowFileError::Read`; so do the four errors that the crate builds (136, section 4): a path with more than 40 symbolic links, a path that had changed again at the second attempt, a path that ends in a symbolic link of another user in a folder that every user may write, and a symbolic link that the user of the daemon may not read. The path names something that is not a regular file: `NotAFile`, and nothing is opened, so a named pipe does not make the call wait. (Text of 136: the links, which the system followed in the one question that this step was: “One question about the path. It fails: `WorkflowFileError::Read`.”)
  2. The file is opened for reading, with `pero_platform::open_regular`, which does not wait. It fails: `Read`. In two cases the steps 1 and 2 are made a second time, at once (136 X8). (Text of 136: the open that does not wait, and the second sentence.)
  3. The opened file is asked what it is. It is not a regular file: `NotAFile`. Its size is more than `max_bytes`: `TooLarge { path, limit: max_bytes }`, and no byte is read.
  4. At most `max_bytes + 1` bytes are read. A failure: `Read`. More than `max_bytes` bytes arrived: `TooLarge { path, limit: max_bytes }`.
- B3. The read does not use the stamp. A file that changed since the scan gives its new bytes; one that is gone gives `Read` with a cause of the kind `NotFound`; one that became a folder or a named pipe gives `NotAFile`.
- B4. `read(0)` returns the bytes of an empty file and `TooLarge { limit: 0 }` for every other. `read(usize::MAX)` reads a file of any size that fits into memory.
- B5. The read opens one file for reading and nothing else: it writes, creates, removes and locks nothing.

### The working directory

`resolve_workdir(workdir, apps_roots, source_root)`.

- L1. The text of a working directory is checked first, in this order, and the first rule that applies is returned. Nothing is asked of the file system before L1 to L4 have passed.
  1. It is the empty text: `WorkdirError::Empty`.
  2. It holds a control character: `ControlCharacter { workdir }`.
  3. It starts with `/`: `Absolute { workdir }`.
  4. One of the parts between its `/` characters is `..`: `ParentComponent { workdir }`. A part such as `a..b`, `...` or `..a` is a name.
- L2. A working directory is *relative to the source* when it is `.` or starts with `./`. Every other one, and an absent one, is *relative to the apps root*. A name that only starts with a dot, such as `.config`, is relative to the apps root.
- L3. *The rest* of a working directory is its parts between the `/` characters, without the empty parts and without the parts that are `.`, joined by `/`. The rest of `./app/`, of `.//app` and of `./app/.` is `app`; the rest of `.`, of `./` and of an absent working directory is empty.
- L4. The roots of the lookup: for a working directory relative to the source, the source root alone, and when `source_root` is absent: `NoSourceRoot { workdir }`. For any other, `apps_roots` in the order of the list. When one of the roots of the lookup does not start with `/`, the first such root in the order is returned as `RootNotAbsolute { root }`. `apps_roots` is not looked at for a working directory relative to the source, and `source_root` is not looked at for any other, not even for this check.
- L5. The *candidate* of a root is the root without the `/` characters at its end, then, when the rest is not empty, a `/` and the rest. For a root that is nothing but `/` characters it is `/` and the rest.
- L6. The roots are asked in their order, each with one question about its candidate:
  1. Nothing is there, which the system also answers for a link that leads nowhere: the next root is asked.
  2. The question fails in any other way: `Read { workdir, path: candidate, source }`. This is also what a candidate gives whose path leads through a file, with a cause of the kind `NotADirectory`.
  3. The candidate names something that is not a folder: `NotAFolder { workdir, path: candidate }`.
  4. The candidate names a folder: one more question is asked, about the folder’s own entry `.`, at the path that the walk came to. When the folder may be entered, the candidate is returned. Otherwise: `CannotEnter { workdir, path: candidate, source }`. (Text of 137: the old step asked “about the candidate followed by `/.`” and said “When it succeeds” and “When it fails”. 137 P8 and L1.)

  In the steps 2 to 4 no further root is asked (D25).
- L7. When every root answered “nothing is there”, and when the list of roots is empty: `NotFound { workdir, candidates }`, with the candidates of all roots in their order.
- L8. The returned path is the candidate, a text. It starts with `/`, holds no `.` and no `..` component that the working directory brought, and no link in it is replaced by its target (D27).
- L9. A folder is found when the user of the process may search it, whatever its other permissions: a folder that can be entered and not listed is found. Whether a command can read or run anything in it is not looked at.
- L10. Links are followed in every question: the lookup reads them itself, with the walk of 136, and all roots of one lookup are asked within one attempt (137 L1, L2). (Text of 137: the old sentence read “Links are followed by the system in every question.” `Read` with the candidate of the first root is also the refusal of a lookup whose two attempts were both out of date, 137 E4.) A link at the place of the candidate that leads to a folder is found, with the path through the link; one that leads nowhere is “nothing is there”; one that leads to a file is `NotAFolder`. A link inside a source that leads out of it is followed like any other.
- L11. In one attempt the lookup asks only the questions of L6: at most one for every root, and one more for the root that is found. It lists nothing, opens nothing and writes nothing. (Text of 137: “In one attempt”, and “asks only” for “asks the file system only”: a question is a walk of the candidate, which asks the system once for every part, and an attempt asks its links again at its end. A lookup makes at most two attempts. 137 L1, E2, E4.)
- L12. In `NotFound`, `NotAFolder`, `Read` and `CannotEnter`, the field `workdir` is the working directory exactly as it was given, and absent when none was given.

### General rules

- G1. No input makes a function of this task panic: no text of a folder, a working directory or a root, and no name, kind or content of anything on the disk.
- G2. Every message of section 5.3 starts in lower case and has no full stop at its end. The chain of every error that these functions return is one line without a control character, except for what the system writes as the cause.
- G3. `scan_space`, `hides`, `same_as` and `resolve_workdir` create, change, remove, open and lock nothing. `read` opens one file for reading.
- G4. The functions read nothing of the process: not the clock, the environment or the current directory, and not the user, with one exception: `WorkflowFile::read`, `scan_space` and `resolve_workdir` read the effective user id when a question of theirs ends in a symbolic link that lies in a folder which every user may write and which has the sticky bit, to compare it with the owner of the link (136 X13). (Text of 137: `scan_space` and `resolve_workdir` in the exception, and “a question of theirs” for “its path”. 137 P4, G2.) (Text of 136: the exception. The old sentence read “The functions read nothing of the process: not the clock, the environment, the user or the current directory.”) They are not `async`, start no thread and keep nothing in a `static`. They block the calling thread for as long as the file system takes to answer.
- G5. The crate still writes no log and prints nothing.

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. The frozen acceptance tests of 130, 131 and 132 are unchanged and pass: `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets` shows nothing, and the three targets pass.
- W3. `crates/pero-config/Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` are unchanged. The dependency tree of `pero-config` names none of `pero-workflow`, `log` and `clap`. (Text of 136: the old sentence named `tokio` and `pero-platform` too. From 136 on the crate depends on `pero-platform`, which brings `libc` and `tokio` into the tree. 136 D7 and W2.)
- W4. The branch changes only files that section 9 lists.
- W5. 130 W4 and 132 W5 hold for the new files: no file below `crates/pero-config/src` holds the text `unsafe_code` or `target_os`, also not in a comment, and no line there that is no comment line names `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var` or `env::remove_var`. Frozen tests of 130 and 132 check it.
- W6. Every public item has a documentation comment with the meaning that section 5 gives it, and the documentation of the crate says what this task built.

## 7. Examples

The spaces root is `/srv/pero/spaces`, the main apps root `/srv/pero/apps`. The space `prod` has no apps root of its own; the space `anna` has `/home/anna/apps`.

```text
/srv/pero/spaces/prod/
  .git/
  docs/
  old -> /srv/removed            a link that leads nowhere
  billing/
    app/
    pero/
      export.yml                 30 bytes; its field name is portal-export
      invoices.yaml
      README.md
      .export.yml.swp
      schemas/result.yaml
  crm/
    pero/
      sync.yaml
/srv/pero/apps/
  hooks/
  tasks/portal/
/home/anna/apps/
  tasks/portal/
```

`scan_space("/srv/pero/spaces/prod")` returns `Ok`:

- `sources()`: `/srv/pero/spaces/prod/billing`, `/srv/pero/spaces/prod/crm`.
- `files()`, as path and root: `/srv/pero/spaces/prod/billing/pero/export.yml` with `/srv/pero/spaces/prod/billing`; `/srv/pero/spaces/prod/billing/pero/invoices.yaml` with the same root; `/srv/pero/spaces/prod/crm/pero/sync.yaml` with `/srv/pero/spaces/prod/crm`. The stamp of the first has the size 30, and `read(262_144)` of it returns its 30 bytes.
- `faults()`: one, `Read` with the path `/srv/pero/spaces/prod/old` and a cause of the kind `NotFound`. Its chain on Linux: `cannot read /srv/pero/spaces/prod/old: No such file or directory (os error 2)`.
- `hides("/srv/pero/spaces/prod/old/pero/legacy.yaml")` is true: a workflow that was accepted from that file is not removed by this reload. `hides("/srv/pero/spaces/prod/crm/pero/gone.yaml")` is false: a workflow whose file is gone from a source that was read is removed.

The working directories of a workflow from `billing`, whose source root is `/srv/pero/spaces/prod/billing`:

| `workdir` | `apps_roots` | Result |
| --- | --- | --- |
| `tasks/portal` | of `prod`: `/srv/pero/apps` | `/srv/pero/apps/tasks/portal` |
| `tasks/portal` | of `anna`: `/home/anna/apps`, `/srv/pero/apps` | `/home/anna/apps/tasks/portal` |
| `hooks` | of `anna` | `/srv/pero/apps/hooks` |
| `./app` | any | `/srv/pero/spaces/prod/billing/app` |
| absent | of `anna` | `/home/anna/apps` |
| `tasks/billing` | of `anna` | `NotFound`: `the working directory "tasks/billing" is not found: nothing is at /home/anna/apps/tasks/billing, /srv/pero/apps/tasks/billing` |
| `./app`, for a workflow without a source root | any | `NoSourceRoot`: `the working directory "./app" is relative to the source of the workflow, and the workflow has no source root` |

## 8. Dependencies

None is new: not to the workspace, not to the crate and not to `Cargo.lock`. `crates/pero-config/Cargo.toml` does not change. The task uses `std` and `thiserror`, which the crate has. The crate still does not depend on Tokio, `pero-platform`, `pero-workflow`, `clap` or `log`.

The acceptance tests need nothing new either: `tests/acceptance/Cargo.toml` already has `pero-config` and `tempfile`, and the harness has `wait_for`.

The cost, measured with the throwaway implementation on macOS (APFS, a release build, the files in the cache of the system; `notes.md`). The lightness budget is written for 100 workflows.

| Space folder | One scan | Reading every file | Held by a `SpaceScan` |
| --- | --- | --- | --- |
| 1 source, 100 workflow files | 0.2 ms | 4 ms | about 25 KB |
| 50 sources, 2 workflow files each | 1.2 ms | | |
| 1 source, 1 000 workflow files | 1.6 ms | 20 ms | about 250 KB |
| 1 source, 10 000 workflow files, the limit | 20 ms | 250 ms | about 2.5 MB |

A scan asks one question for every candidate and two for every subfolder of a space with several sources, and reads no byte. With the check of file dates every half a minute, one scan of 100 files is about 0.2 ms of work in 30 s. The memory is that of the paths: a `WorkflowFile` holds its path, the root of its source and a stamp of 56 bytes.

## 9. Files this task may touch

- `crates/pero-config/src/**` and `crates/pero-config/tests/**`.
- By the acceptance test author only: `tests/acceptance/tests/config_sources/**`, a new test target with a `main.rs` that lists its modules, as `config_secrets` is. The other targets, `tests/acceptance/Cargo.toml` and the harness in `tests/acceptance/src/` are not touched.
- `docs/open-questions.md` and `tasks/134-config-sources/**`.

Nothing else. In particular not `crates/pero-config/Cargo.toml`, not `Cargo.lock`, not the contracts and not `crates/pero-platform/`.

## 10. Split and notes for other tasks

### Split

None (D31).

### Changes elsewhere

One proposal for the board; this task does not need it to be complete.

| Id | Part | Scope | Depends on |
| --- | --- | --- | --- |
| 135-config-secrets-open (exists, waiting): widen it | `pero-platform`, then `pero-config` | The open of a regular file that never waits for another process, offered by `pero-platform`, and used by the read of a secrets file (132) and by `WorkflowFile::read` (B2, step 2), so that the window of D19 is closed for both. If 135 is kept as it is, the same as a task of its own, after 135 | 134, 132 |

### What later tasks may rely on

The statements of section 6 are the contract; each line names the ones it uses.

- **222 (the reload) and 210 (the periodic check).**
  1. For a folder-managed space, call `scan_space(space.folder())`. An API-managed space has no folder and is not scanned.
  2. A `ScanError` means that nothing is known about the space (R4): the reload changes nothing and removes nothing in that space and reports the error with its chain. `ScanError::Missing` is the usual state of a space that has a space file and whose folder is not there yet (131, design review 1, point 4): its files are found when the folder appears.
  3. `WorkflowFile::path()` is the `source_file` and `WorkflowFile::source_root()` the `source_root` of 016 B39, as texts that are the same at every scan of an unchanged folder (C3, R5). The files come in the order of 016 M4 (R1).
  4. `read(pero_workflow::MAX_WORKFLOW_BYTES)` gives the bytes for `check_bytes` of 101 (B1). A `WorkflowFileError` is a file that the reload rejects, with the chain of the error as its finding.
  5. Every entry of `faults()` is a path that the reload rejects (016 B40: an entry `rejected` with the path as `file` and the chain as the finding), and step 4 of 016 B39 does not remove a workflow whose record has a `source_file` with `scan.hides(source_file)` (R2, D14).
  6. Several files that name one workflow, in one source or in several, are 016 B39, step 2: this task reports none (D7).
  7. The periodic check keeps the last `SpaceScan` of each space and runs the steps of the reload when the new scan is not `same_as` the last (R3, T2, T3). What it cannot see is T4, and a change of the environment, such as an application that is deployed later: the reload command reads everything. A scan that failed is a state too; comparing the chain of the error with that of the last scan reports a missing folder once and not every half a minute.
  8. Advice: act on a changed scan only when the next scan is the same as it. A scan can fall into the middle of a `git pull` and see a file half written or a `pero` folder that is being replaced; a file that is read half written fails layer 1 and sends a notification for nothing. (Text of 137: this is a rule and no longer advice, for the reload command too: 136, section 13, and it stays after 137. A scan that is made while a symbolic link on its way is replaced by a rename now gives the old state, the new state or a `ScanError` (137 H1, H2), so the rule is not needed for that. It is needed for what 137 H4 lists, above all for a link that is removed and made again and for a change that is made in place. A scan that is refused because its links changed during both attempts is a `ScanError` like every other: point 2 holds for it.)
  9. Advice: run the scan and the reads of one reload on a blocking thread (D3): the spaces root may be a network drive, and the window of D19 is then a thread that waits and not a daemon that stands still.
- **200, 202 (the engine).**
  1. `resolve_workdir(step.workdir.as_deref(), space.apps_roots(), record.source_root.as_deref())` gives the text for `Invocation.workdir` (L8). The same call serves hooks and notifications.
  2. Look the folder up at every start of a step, not once at acceptance: an application is deployed while the daemon runs, and the search order then finds another copy (D24).
  3. An error means that the step cannot start; its chain is one line (G2) that says why.
  4. For a default notification of a space (131 K6), pass the source root of the workflow that the notification is about; for the notification of the gate on reload, the root of the rejected file. A workflow without a source root then gets `NoSourceRoot` for a `./` path, as its own steps would (A21).
  5. The lookup does not check that a command can read the folder (L9).
- **220 (layer 2).** `CheckedCommand.workdir` is the `Ok` of the same call, and absent on an error, whose chain is the message of the finding (016 B27). `NoSourceRoot` is the case “the request has none” of B27. The roots are those of the space of the request.
- **221 (apply).** The `source_root` of a request is used as it is (L4, L5); 016 already checks that it starts with `/`. `WORKFLOWS_FOLDER` is the name of the folder that marks the root of a clone.
- **300 (assembly).** Two things to report at the start, at the level `warn`, with the canonical paths that the note of 131 already asks for: a space folder that is the spaces root or holds, or lies inside, the folder of another space (D22); and a folder of the spaces root that `Spaces::ignored()` lists while a space of the same name in other letters exists, on a volume that ignores case (D21).
- **232, 302 (documentation and installation).** What a person must know: what a source is and that a source cannot be named `pero` (D5); which files are workflow files, and that every other YAML file belongs into a subfolder of `pero` or elsewhere (D6); that a space folder which is removed keeps its workflows running, while an empty one removes them (D13); that links are followed (D9). (Text of 136: and that a symbolic link on the path of a source may be replaced by a rename while the daemon runs, with what 136, section 13, says of it.) (Text of 137: and what 137, section 12, adds to it: where a deploy makes its spare link, and that it changes or removes the old tree only after the link has left it.)

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 134-config-sources`.

- A1. The space folder is the one source when it holds a folder `pero`; otherwise its direct subfolders that hold one are the sources. Nothing deeper is a source, and no source lies inside another.
- A2. An entry whose name starts with `.` is passed over, as a source and as a workflow file.
- A3. A workflow file is a regular file directly in `pero` whose name ends with `.yaml` or `.yml`, in any case of the letters. Every such file is a workflow file. Subfolders of `pero` are not read.
- A4. The name of a file says nothing about the name of the workflow, and need not be a workflow name (the answer to 011 A22).
- A5. Links are followed everywhere, also out of the source; a link that cannot be followed is a fault of its entry.
- A6. A space folder that is missing or cannot be read fails the scan and removes nothing; one that exists and holds no source is an empty result.
- A7. An entry that cannot be read is reported beside the result, and a workflow whose file lies at or below it is not removed.
- A8. A source or a workflow file whose name is not UTF-8 or holds a control character is a fault.
- A9. A scan stops with an error after 10 000 listed entries.
- A10. A change is seen through the size, the modification date, the change date and the identity of the file, compared for equality; a change in place that keeps all of them is not seen by the periodic check.
- A11. The read takes its bound from the caller. (Text of 136: the old line went on “and the open can wait in the window of D19”; 136 closed that window.)
- A12. The whole working directory is looked for in each apps root; the first root that holds it wins.
- A13. Only “nothing is there” moves the search to the next apps root.
- A14. A working directory is found when it is a folder that the daemon’s user may enter.
- A15. `.` and `./` name the source root itself; an absent working directory is the first apps root that exists.
- A16. An absolute working directory, a `..` component, a control character and the empty text are refused; nothing else in the text has a meaning.
- A17. The functions are synchronous, and the caller chooses the thread.
- A18. The path that a lookup returns is a text; links in it are followed and not resolved.
- A19. Space folders that hold one another are scanned as they are; a file can then be a workflow file of two spaces.
- A20. On a volume that ignores case the system decides what the texts `pero` and the folder of a space name.
- A21. A `./` working directory of a default notification is relative to the source of the workflow that the notification is about.
