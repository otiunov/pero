# 134-config-sources: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6; “5.2”, “5.3” and “7” are sections of it, and “D9” is a decision of its section 2.

Task 136-config-open changed two cases of this file, 65 and 69, which are a command and a reading of the code. The old and the new text of each stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed, and the frozen target `config_sources` is as it was.

Task 137-config-scan-links changed two cases of this file, 68 and 70, which are readings of the code. The old and the new text of each stand in section 7 of `tasks/137-config-scan-links/spec.md`. This file holds the new text, and it holds from the merge of 137. No case of kind A changed, and the frozen target `config_sources` is as it was.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/config_sources/` from the specification, before development, by a session that does not read the implementation. The folder is one new test target, `config_sources`, with a `main.rs` that lists its modules, as `config_secrets` is. The tests call `pero-config` in process, on temporary folders that they make themselves, without a clock, without a runtime and without the network. None starts `pero`; of the harness of 020 they use one function, `wait_for`, in the cases 23 and 42.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch, `git diff main...HEAD` in the task worktree.
- **I**: integration test with a running daemon. There is none: nothing calls these functions from the binary before 222 and 300.

Every expected value of kind A below was produced on macOS by a throwaway implementation of the interface, with the cases written out as tests (`notes.md` says where it lies and what ran). Nothing ran on Linux. What differs by system is kept out of the expected values: the text that the system writes as the cause of an error, of which only `kind()` is compared, in the cases that say so; the kind of the error for a link that leads in a circle, which is never compared; whether a name that is not UTF-8 can be created (case 26); and whether the volume ignores upper and lower case (case 59).

## Conventions for the tests

- **The case folder.** `t` is the path of a new `tempfile::tempdir()`, as a text, used as it is and not made canonical: on macOS it leads through a link, and the results keep that text (C3). `S` is the text `<t>/space`. A *case folder* is such a folder with the empty folder `S`; a *bare case folder* has nothing in it. Every case, and every part of a case that says “new”, starts with a new case folder; a case that needs a bare one says so.
- **Writing.** `dir(p)` creates the folder `p` with the folders above it. `file(p)` writes a file with the one byte `x`, and `file(p, bytes)` one with those bytes, creating the folders above it. `link(p, target)` creates a symbolic link at `p` with `std::os::unix::fs::symlink(target, p)`, creating the folders above `p`; the target is written out in full. `pipe(p)` runs the command `mkfifo` with that path through `std::process::Command` and checks that it succeeded; nothing ever opens the pipe. `mode(p, m)` sets the mode with `std::fs::set_permissions`. `date(p, s)` opens the file for writing and calls `set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(s))`. In all of them `p` is a full path such as `S/pero/a.yaml`.
- **Modes are given back.** A case that takes a permission away with `mode` calls the function under test, keeps the result, sets the mode `0o755` again and only then checks the result, so that the temporary folder can always be removed.
- **Scanning.** `scan()` stands for `scan_space(S)`; where the expected column names sources, files or faults, the call must have returned `Ok`. “Sources: a, b” means that `sources()` holds exactly these texts in this order; “no source” that it is empty. “Files: a, b” means that the `path()` values of `files()` are exactly these in this order; “roots: …” names their `source_root()` values in the same order. “Faults: …” lists `faults()` in order, and “no fault” means that it is empty. A case that names only some of the three says nothing about the others.
- **Faults.** `Read(p, K)` stands for `ScanEntryError::Read` whose `path` is `p` and whose `source.kind()` is `std::io::ErrorKind::K`; `Read(p)` compares the path only. `NotAFile(p)`, `NotUtf8(p)` and `ControlCharacter(p)` are the variants with that path. For every fault the tests also check that `path()` returns the same text.
- **Errors.** A test names the variant it expects and treats every other result as a failure with a wildcard arm; it never matches an error enum of the crate exhaustively. Of the cause of an error only `kind()` is compared, where a case names it; its text never is.
- **The chain** of an error is built by the test from `Display` and `source()`, with `: ` between the texts.
- **The lookup.** `OWN` is `<t>/own`, `MAIN` is `<t>/main` and `SRC` is `<t>/src`. `APPS` is the list of `OWN` and `MAIN`, in this order. `look(w)` stands for `resolve_workdir(Some(w), &APPS, Some(SRC))` and `look(none)` for `resolve_workdir(None, &APPS, Some(SRC))`; a case that calls with other arguments writes them as `look(w, roots, source)`, with `no source` for `None`. None of the three folders exists unless the case creates it. “Gives `p`” means `Ok(p)`. `NotFound(w, [a, b])` stands for `WorkdirError::NotFound { workdir: Some(w), candidates: [a, b] }`, with `none` for an absent working directory.
- **Texts.** What cannot be seen is written with these names: `<LF>` a line feed, `<TAB>` a tab, `<NUL>` U+0000, `<BEL>` U+0007, `<ESC>` U+001B, `<DEL>` U+007F, `<NEL>` U+0085, `<SP>` a space at the start or the end of a text, `<0xFF>` the byte FF, and `�` the character U+FFFD. Every other character is itself.
- **Waiting.** In the cases 23 and 42 the call under test runs in a new thread, which sends the result through a `std::sync::mpsc` channel; the test waits with `pero_acceptance::wait_for`, each poll being one `try_recv`. A function that opened the pipe would wait for a writer that never comes, and the watchdog of `wait_for` then ends the test as a failure.
- **A case that does not run.** A case that cannot run where it is says so with one line on standard error, written directly to `std::io::stderr()` so that it is seen in every run, of the form `config_sources: case 26 did not run: <reason>`, and then ends as passed. There are two reasons:
  - *The user is not stopped by permissions* (the user id 0). The cases 20, 21 and 57, and the second part of case 28, first make a folder of the mode `0o000` in a temporary folder of their own and try to list it; when the listing succeeds, they give the mode back and do not run.
  - *The file system refuses a name that is not UTF-8.* Case 26 only; macOS refuses, Linux does not.
- **The process.** No test reads or changes the environment or the current directory of its process, and none reads a clock or waits for time to pass.
- **Sizes.** The largest file that a test writes has 262 145 bytes. The cases 29 and 30 create about 10 000 empty files each; no other case creates more than thirty entries.
- **Paths that never end.** No test names `/dev/zero`, `/dev/random` or a terminal, and no test scans or looks up below a folder that it did not make, except for texts that name nothing.

## The public items

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Name from the crate root: `scan_space`, `resolve_workdir`, `SpaceScan`, `WorkflowFile`, `FileStamp`, `ScanError`, `ScanEntryError`, `WorkflowFileError`, `WorkdirError`, `WORKFLOWS_FOLDER`, `MAX_SCAN_ENTRIES` | All are found there. `WORKFLOWS_FOLDER` is a `&str` and equals `pero`. `MAX_SCAN_ENTRIES` is a `usize` and equals 10 000 | 5.2 | A |
| 2 | Nothing | Compile-time checks with generic functions and function pointers | `SpaceScan`, `WorkflowFile` and `FileStamp` are `Debug + Send + Sync + 'static`. `WorkflowFile` and `FileStamp` are `Clone + PartialEq + Eq`; `FileStamp` is also `Copy + Hash`. The four error enums are `std::error::Error + Send + Sync + 'static`. These coercions compile: `scan_space` to `fn(&str) -> Result<SpaceScan, ScanError>`; `resolve_workdir` to `fn(Option<&str>, &[String], Option<&str>) -> Result<String, WorkdirError>`; `SpaceScan::sources` to `fn(&SpaceScan) -> &[String]`; `SpaceScan::files` to `fn(&SpaceScan) -> &[WorkflowFile]`; `SpaceScan::faults` to `fn(&SpaceScan) -> &[ScanEntryError]`; `SpaceScan::hides` to `fn(&SpaceScan, &str) -> bool`; `SpaceScan::same_as` to `fn(&SpaceScan, &SpaceScan) -> bool`; `WorkflowFile::path` and `WorkflowFile::source_root` to `fn(&WorkflowFile) -> &str`; `WorkflowFile::stamp` to `fn(&WorkflowFile) -> FileStamp`; `WorkflowFile::read` to `fn(&WorkflowFile, usize) -> Result<Vec<u8>, WorkflowFileError>`; `FileStamp::size` to `fn(&FileStamp) -> u64`; `ScanEntryError::path` to `fn(&ScanEntryError) -> &str` | 5.2, 5.3, D3 | A |
| 3 | `ScanError` values built by the test, as the list “Messages” below gives them; the cause of a `Read` is `std::io::Error::new(PermissionDenied, "made up")` | `to_string()` and `source()` of each | The texts of the list. `source()` is `Some` for `Read` and `None` for the others. The field of the value built with a line feed still holds the line feed | 5.3, G2 | A |
| 4 | `ScanEntryError` values built by the test, as the list gives them | `to_string()`, `source()` and `path()` of each | The texts of the list. `source()` is `Some` for `Read` only. `path()` is the field `path`, unchanged: for the last value it holds the line feed | 5.3, G2 | A |
| 5 | `WorkflowFileError` values built by the test, as the list gives them; the cause of `Read` has the kind `NotFound` | `to_string()` and `source()` of each | The texts of the list. `source()` is `Some` for `Read` only | 5.3, G2 | A |
| 6 | `WorkdirError` values built by the test, as the list gives them | `to_string()` and `source()` of each | The texts of the list. `source()` is `Some` for `Read` and `CannotEnter` and `None` for the others | 5.3, G2 | A |

### Messages (cases 3 to 6)

Each value is followed by its text.

```text
ScanError::NotAbsolute { folder: "spaces/prod" }
  the space folder "spaces/prod" is not an absolute path
ScanError::NotAbsolute { folder: "a<LF>b" }
  the space folder "a\nb" is not an absolute path
ScanError::Missing { folder: "/srv/spaces/prod" }
  the space folder /srv/spaces/prod does not exist
ScanError::NotAFolder { folder: "/srv/spaces/prod" }
  the space folder /srv/spaces/prod is not a folder
ScanError::Read { path: "/srv/spaces/prod/pero" }
  cannot read /srv/spaces/prod/pero
ScanError::Read { path: "/srv/spaces/a<LF>b" }
  cannot read /srv/spaces/a�b
ScanError::TooManyEntries { folder: "/srv/spaces/prod", limit: 10000 }
  the space folder /srv/spaces/prod and the pero folders of its sources hold more than 10000 entries

ScanEntryError::Read { path: "/srv/spaces/prod/billing/pero" }
  cannot read /srv/spaces/prod/billing/pero
ScanEntryError::NotAFile { path: "/srv/spaces/prod/pero/export.yaml" }
  the entry /srv/spaces/prod/pero/export.yaml has the name of a workflow file and is not a regular file
ScanEntryError::NotUtf8 { path: "/srv/spaces/prod/pero/bad�.yaml" }
  the entry /srv/spaces/prod/pero/bad�.yaml has a name that is not valid UTF-8
ScanEntryError::ControlCharacter { path: "/srv/spaces/prod/pero/a<LF>b.yaml" }
  the entry /srv/spaces/prod/pero/a�b.yaml has a name that holds a control character

WorkflowFileError::Read { path: "/srv/spaces/prod/pero/export.yaml" }
  cannot read the workflow file /srv/spaces/prod/pero/export.yaml
WorkflowFileError::NotAFile { path: "/srv/spaces/prod/pero/export.yaml" }
  the workflow file /srv/spaces/prod/pero/export.yaml is not a regular file
WorkflowFileError::TooLarge { path: "/srv/spaces/prod/pero/export.yaml", limit: 262144 }
  the workflow file /srv/spaces/prod/pero/export.yaml has more than 262144 bytes
WorkflowFileError::TooLarge { path: "/srv/spaces/prod/pero/a<TAB>b.yaml", limit: 0 }
  the workflow file /srv/spaces/prod/pero/a�b.yaml has more than 0 bytes

WorkdirError::Empty
  the working directory is empty: leave it out to run in the apps root itself
WorkdirError::ControlCharacter { workdir: "a<LF>b" }
  the working directory "a\nb" holds a control character
WorkdirError::Absolute { workdir: "/opt/app" }
  the working directory "/opt/app" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./
WorkdirError::ParentComponent { workdir: "../app" }
  the working directory "../app" holds the path component ".."
WorkdirError::NoSourceRoot { workdir: "./app" }
  the working directory "./app" is relative to the source of the workflow, and the workflow has no source root
WorkdirError::RootNotAbsolute { root: "apps" }
  the root "apps" is not an absolute path
WorkdirError::NotFound { workdir: Some("tasks/portal"), candidates: ["/home/anna/apps/tasks/portal", "/srv/apps/tasks/portal"] }
  the working directory "tasks/portal" is not found: nothing is at /home/anna/apps/tasks/portal, /srv/apps/tasks/portal
WorkdirError::NotFound { workdir: Some("./app"), candidates: ["/srv/spaces/prod/billing/app"] }
  the working directory "./app" is not found: nothing is at /srv/spaces/prod/billing/app
WorkdirError::NotFound { workdir: None, candidates: ["/srv/apps"] }
  the working directory of a command that names none is not found: nothing is at /srv/apps
WorkdirError::NotFound { workdir: Some("x"), candidates: [] }
  the working directory "x" is not found: there is no apps root to look in
WorkdirError::NotFound { workdir: None, candidates: [] }
  the working directory of a command that names none is not found: there is no apps root to look in
WorkdirError::NotFound { workdir: Some("it's \"x\""), candidates: ["/r/a<LF>b/it's \"x\""] }
  the working directory "it's \"x\"" is not found: nothing is at /r/a�b/it's "x"
WorkdirError::NotAFolder { workdir: Some("tasks/portal"), path: "/srv/apps/tasks/portal" }
  the working directory "tasks/portal" leads to /srv/apps/tasks/portal, which is not a folder
WorkdirError::NotAFolder { workdir: None, path: "/srv/apps" }
  the working directory of a command that names none leads to /srv/apps, which is not a folder
WorkdirError::Read { workdir: Some("tasks/portal"), path: "/srv/apps/tasks/portal" }
  cannot look at /srv/apps/tasks/portal, where the working directory "tasks/portal" leads
WorkdirError::Read { workdir: None, path: "/srv/apps" }
  cannot look at /srv/apps, where the working directory of a command that names none leads
WorkdirError::CannotEnter { workdir: Some("./app"), path: "/home/anna/clone/app" }
  cannot enter the folder /home/anna/clone/app, where the working directory "./app" leads
WorkdirError::CannotEnter { workdir: None, path: "/srv/apps" }
  cannot enter the folder /srv/apps, where the working directory of a command that names none leads
```

In the value with `it's "x"`, the working directory is the eight characters `it's "x"`; the message writes it as Rust writes a text with `{:?}`, with a backslash before each of the two double quotes, and writes the candidate without quotes and without backslashes.

## The space folder

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | Nothing | `scan_space` of each text: the empty text, `space`, `./space`, `~/space`, `spaces/prod`, `<SP>/space` | Each is `ScanError::NotAbsolute` with that text as `folder` | C1 | A |
| 8 | Bare case folder; `link(<t>/space, <t>/gone)`, where `<t>/gone` does not exist | `scan_space(<t>/nope)`; `scan_space(<t>/nope/)`; `scan_space(<t>/space)` | `ScanError::Missing` with the folder `<t>/nope`, `<t>/nope/` and `<t>/space`: the text as given | C2, C3 | A |
| 9 | Bare case folder; `file(<t>/space)`; `link(<t>/link, <t>/space)` | `scan_space(<t>/space)`; `scan_space(<t>/link)` | Both are `ScanError::NotAFolder` with the folder as given | C2 | A |
| 10 | Bare case folder; `file(<t>/plain)`; `link(<t>/loop, <t>/loop)` | `scan_space(<t>/plain/space)`; `scan_space(<t>/loop)`; `scan_space` of the four characters `/a<NUL>b` | Each is `ScanError::Read` with the given text as `path`. The cause of the first has the kind `NotADirectory`, that of the third `InvalidInput`; the kind of the second is not compared. The text of the third error is `cannot read /a�b` | C2, G1, G2 | A |
| 11 | Bare case folder; `file(<t>/real/pero/a.yaml)`; `link(<t>/space, <t>/real)` | `scan()` | Sources: `S`. Files: `S/pero/a.yaml`, root `S`. No fault. The paths go through the link | C3, F6, D9, D10 | A |
| 12 | (a) `file(S/pero/a.yaml)`. (b) New: `file(S/billing/pero/a.yaml)` | (a) `scan_space` of `S/` and of `S//`. (b) `scan_space(S/)` | (a) Both: sources `S`; files `S/pero/a.yaml`, root `S`. (b) Sources: `S/billing`. Files: `S/billing/pero/a.yaml`. No path has two `/` characters in a row | C3 | A |

## Sources

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 13 | `file(S/pero/a.yaml)`; `file(S/sub/pero/b.yaml)` | `scan()` | Sources: `S`. Files: `S/pero/a.yaml`, root `S`. No fault. The subfolder is not a source | S1 | A |
| 14 | (a) The empty `S`. (b) New: `dir(S/pero)` | `scan()` | (a) No source, no file, no fault. (b) Sources: `S`. No file, no fault | R4, S1, S7 | A |
| 15 | `file(S/billing/pero/x.yaml)`; `file(S/crm/pero/y.yml)`; `file(S/docs/readme.md)`; `file(S/notes.yaml)`; `file(S/.hidden/pero/h.yaml)`; `dir(S/empty/pero)`; `file(S/group/billing/pero/deep.yaml)`; `file(S/odd/pero)`, a file named `pero` | `scan()` | Sources: `S/billing`, `S/crm`, `S/empty`. Files: `S/billing/pero/x.yaml`, `S/crm/pero/y.yml`; roots `S/billing`, `S/crm`. No fault | S2, S5, S7, C4, D5, D8 | A |
| 16 | `file(S/pero)`, a file named `pero`; `file(S/a/pero/w.yaml)` | `scan()` | Sources: `S/a`. Files: `S/a/pero/w.yaml`. No fault | S2 | A |
| 17 | `file(S/a/pero/x.yaml)`; `file(S/a-b/pero/x.yaml)`; `file(S/B/pero/x.yaml)`; `file(S/a0/pero/x.yaml)`; `file(S/a/pero/Z.yaml)` | `scan()` | Sources: `S/B`, `S/a`, `S/a-b`, `S/a0`. Files: `S/B/pero/x.yaml`, `S/a-b/pero/x.yaml`, `S/a/pero/Z.yaml`, `S/a/pero/x.yaml`, `S/a0/pero/x.yaml` | R1, D11, F1 | A |
| 18 | (a) `file(<t>/clones/billing/pero/x.yaml)`; `link(S/billing, <t>/clones/billing)`; `file(<t>/elsewhere/y.yaml)`; `dir(S/crm)`; `link(S/crm/pero, <t>/elsewhere)`. (b) New: `file(<t>/elsewhere/a.yaml)`; `link(S/pero, <t>/elsewhere)`. (c) New: `file(S/real/a.yaml)`; `link(S/pero, real)`, a relative target | `scan()` | (a) Sources: `S/billing`, `S/crm`. Files: `S/billing/pero/x.yaml`, `S/crm/pero/y.yaml`. No fault. (b) and (c) Sources: `S`. Files: `S/pero/a.yaml`. No fault | F6, S1, S2, D9 | A |
| 19 | (a) `link(S/gone, <t>/nothing)`; `file(S/a/pero/x.yaml)`. (b) New: `link(S/pero, <t>/nothing)`. (c) New: `link(S/pero, S/pero)`. (d) New: `dir(S/a)`; `link(S/a/pero, S/a/pero)`; `link(S/b, S/b)`; `file(S/c/pero/x.yaml)`; `dir(S/d)`; `link(S/d/pero, <t>/nothing)`. `<t>/nothing` never exists | (a), (b), (d) `scan()`; (c) `scan_space(S)` | (a) Sources: `S/a`. Files: `S/a/pero/x.yaml`. Faults: `Read(S/gone, NotFound)`. `hides(S/gone/pero/w.yaml)` is true and `hides(S/a/pero/x.yaml)` false. (b) No source, no file. Faults: `Read(S/pero, NotFound)`. `hides(S/pero/a.yaml)` is true. (c) `ScanError::Read` with the path `S/pero`. (d) Sources: `S/c`. Files: `S/c/pero/x.yaml`. Faults: `Read(S/a/pero)`, `Read(S/b)`; `S/d` gives none | S2, S3, S6, R2, D12 | A |
| 20 | Four parts, each new. (a) `file(S/pero/a.yaml)`; `mode(S, 0o000)`. (b) The same with `0o400`. (c) `file(S/a/pero/a.yaml)`; `mode(S, 0o300)`. (d) `file(S/pero/a.yaml)`; `mode(S, 0o100)`. Does not run for a user whom permissions do not stop | `scan_space(S)` | (a), (b) `ScanError::Read` with the path `S/pero` and the kind `PermissionDenied`. (c) `ScanError::Read` with the path `S` and the kind `PermissionDenied`. (d) `Ok`. Sources: `S`. Files: `S/pero/a.yaml` | S1, S3, S4 | A |
| 21 | `file(S/a/pero/x.yaml)`; `file(S/b/pero/x.yaml)`; `file(S/c/pero/x.yaml)`; `file(S/c/pero/y.yaml)`; `file(S/d/pero/x.yaml)`; `mode(S/a, 0o000)`; `mode(S/b/pero, 0o000)`; `mode(S/c/pero, 0o400)`. Does not run for a user whom permissions do not stop | `scan()` | Sources: `S/b`, `S/c`, `S/d`. Files: `S/d/pero/x.yaml`. Faults: `Read(S/a/pero, PermissionDenied)`, `Read(S/b/pero, PermissionDenied)`, `Read(S/c/pero/x.yaml, PermissionDenied)`, `Read(S/c/pero/y.yaml, PermissionDenied)`. `hides` is true for `S/a/pero/x.yaml`, `S/b/pero/x.yaml` and `S/c/pero/x.yaml`, and false for `S/c/pero/z.yaml` and `S/d/pero/x.yaml` | S6, S7, F2, F3, R2, D12 | A |

## Workflow files

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | In `S/pero`, a file for each name: `a.yaml`, `b.yml`, `C.YAML`, `d.Yml`, `e.yaml.bak`, `f.txt`, `yaml`, `.hidden.yaml`, `g.yaml~`, `#h.yaml#`, `.i.yaml.swp`, `j.json`, `k.yaml.tmp`, `.yaml`, `l.yaml<SP>`, `n`, `o.yaml.`, `p yaml`, `q.yamll`, `r.ya ml`, `s .yaml`, `ü.yml`; and `file(S/pero/sub/m.yaml)`; `dir(S/pero/folder)` | `scan()` | Files: `S/pero/C.YAML`, `S/pero/a.yaml`, `S/pero/b.yml`, `S/pero/d.Yml`, `S/pero/s .yaml`, `S/pero/ü.yml`. No fault | F1, F4, R1, D6, D8 | A |
| 23 | `file(S/pero/a.yaml)`; `file(S/pero/dir.yaml/inner.yaml)`, so `dir.yaml` is a folder; `pipe(S/pero/p.yml)` | `scan()`, called as “Waiting” says | The result arrives. Files: `S/pero/a.yaml`. Faults: `NotAFile(S/pero/dir.yaml)`, `NotAFile(S/pero/p.yml)`. `hides` is true for `S/pero/p.yml` and for `S/pero/dir.yaml/inner.yaml` | F2, F4, F5, R2 | A |
| 24 | `file(<t>/outside/real.yaml, "from outside")`, 12 bytes; `link(S/pero/l.yaml, <t>/outside/real.yaml)`; `link(S/pero/d.yaml, <t>/nothing)`; `link(S/pero/loop.yaml, S/pero/loop.yaml)`; `link(S/pero/dir.yaml, <t>/outside)`; `link(S/pero/plain, <t>/outside/real.yaml)` | `scan()`; then `read(100)` of the one file | Files: `S/pero/l.yaml`; its stamp has the size 12, and the read gives the 12 bytes. Faults: `Read(S/pero/d.yaml, NotFound)`, `NotAFile(S/pero/dir.yaml)`, `Read(S/pero/loop.yaml)` | F2, F6, T1, B1, D9 | A |
| 25 | (a) `file(S/pero/a.yaml)`; a file `S/pero/a<LF>b.yaml`; a file `S/pero/tab<TAB>here.txt`. (b) New: `file(S/bad<BEL>name/pero/x.yaml)`; `file(S/quiet<BEL>name/readme.md)`; `file(S/good/pero/x.yaml)` | `scan()` | (a) Files: `S/pero/a.yaml`. Faults: `ControlCharacter(S/pero/a<LF>b.yaml)`; its text is `the entry S/pero/a�b.yaml has a name that holds a control character`, with `S` written out, and its `path()` holds the line feed. (b) Sources: `S/good`. Files: `S/good/pero/x.yaml`. Faults: `ControlCharacter(S/bad<BEL>name)`. `hides(S/bad<BEL>name/pero/x.yaml)` is true | S5, S6, F1, F2, G2, D16 | A |
| 26 | `file(S/pero/a.yaml)`; then a file in `S/pero` whose name is the bytes `bad<0xFF>.yaml`, built with `std::os::unix::ffi::OsStrExt::from_bytes`. When the file system refuses to create it, the case does not run, as “A case that does not run” says | `scan()` | Files: `S/pero/a.yaml`. Faults: `NotUtf8(S/pero/bad�.yaml)` | F2, D16 | A |
| 27 | `file(S/pero/café.yaml)`, the name written with the one character U+00E9; `file(S/pero/日本.yml)` | The test lists `S/pero` itself with `std::fs::read_dir`, turns each name into `S/pero/<name>` and sorts the texts by their bytes; then `scan()` | Files: exactly the texts of that list, in that order. The names are those of the listing, in whatever form the volume gives them | C3, F2, D21 | A |
| 28 | `file(S/pero/a.yaml)`; `mode(S/pero/a.yaml, 0o000)` | `scan()`; then, unless permissions do not stop the user, `read(100)` of the file | Files: `S/pero/a.yaml`. No fault: the scan opens nothing. The read is `WorkflowFileError::Read` with the path `S/pero/a.yaml` and the kind `PermissionDenied` | F5, B2 | A |

## The limit

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | `dir(S/pero)`; in it 9 990 empty files `n0.txt` to `n9989.txt`, 9 empty files `w0.yaml` to `w8.yaml`, and `dir(S/pero/sub)`: 10 000 entries | `scan()`; then an empty file `S/pero/.one-more` is created and `scan_space(S)` is called again | The first: `Ok`, with 9 files. The second: `ScanError::TooManyEntries { folder: S, limit: 10000 }`. An entry that is passed over counts | N1, D15 | A |
| 30 | In `S`, 4 998 empty files `f0` to `f4997`; `dir(S/a/pero)`; `dir(S/b/pero)`; in each of the two `pero` folders 2 500 empty files `n0` to `n2499`. The listings return 5 000, 2 500 and 2 500 entries | `scan()`; then an empty file `S/b/pero/one-more` is created and `scan_space(S)` is called again | The first: `Ok`, with two sources and no file. The second: `ScanError::TooManyEntries { folder: S, limit: 10000 }`. The count runs over the space folder and every workflows folder | N1 | A |

## The result

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 31 | (a) `link(S/gone, <t>/nothing)`; `file(S/a/pero/q.yaml)`; `dir(S/a/pero/p.yaml)`. (b) New: `file(S/pero/a.yaml)` | (a) `scan()`, which has two faults, at `S/a/pero/p.yaml` and at `S/gone`; then `hides` of each text of the expected column. (b) `scan()`, then `hides(S/pero/a.yaml)` | (a) True: `S/gone`, `S/gone/pero/x.yaml`, `S/gone/`, `S/a/pero/p.yaml`. False: `S/gone-2/pero/x.yaml`, `S/gon`, `S/a/pero/p.yaml.bak`, `S/a/pero/q.yaml`, `S/a/pero`, `S/a`, `S`, the empty text, `/`. (b) False | R2, D14 | A |
| 32 | `file(S/a/pero/x.yaml)`; `link(S/gone, <t>/nothing)`. The steps follow one another in one case folder, and each scan is kept. (1) `scan()` twice. (2) `file(S/a/pero/.hidden.yaml)`; `file(S/a/pero/notes.txt)`; `file(S/readme.md)`; `dir(S/no-pero)`; `scan()`. (3) The link `S/gone` is removed and `link(S/gone, S/gone)` made; `scan()`. (4) `dir(S/b/pero)`; `scan()`. (5) `file(S/b/pero/y.yaml)`; `scan()`. (6) The file `S/b/pero/y.yaml` is removed and `dir(S/b/pero/y.yaml)` made; `scan()`. (7) That folder is removed and `link(S/b/pero/y.yaml, <t>/nothing)` made; `scan()`. (8) The link `S/gone` is removed; `scan()` | `same_as` between the scans that the expected column names | (1) Each is the same as itself and as the other, in both directions, and their `files()` are equal. (2) The same as the first: entries that are passed over change nothing. (3) The same as the first: it has one fault, a `Read` at `S/gone`, with another cause. (4) Not the same as the first, in both directions: a source more. (5) Not the same as (4): a file more. (6) and (7) each have two faults; they are not the same: at `S/b/pero/y.yaml` one has `NotAFile` and the other `Read`. (8) Not the same as (7): a fault less | R3, R5, R6, D18 | A |
| 33 | `file(S/billing/pero/x.yaml)`; `file(S/crm/pero/y.yml, "y")`; `link(S/gone, <t>/nothing)`; `dir(<t>/apps/billing)`. The test records, for every entry below `<t>`, without following links: its path, its mode, its size and its modification date | `scan()`; `read(10)` of every file; `hides(S/gone/pero/a.yaml)`; `same_as` of the scan with itself; `resolve_workdir(Some("billing"), [<t>/apps], None)`; `resolve_workdir(Some("./x"), [<t>/apps], Some(S/billing))`; `scan_space(<t>/nope)`. Then the test records the entries again | The two records are equal: nothing was created, removed or changed | G3, B5, L11 | A |

## Stamps

`A` is the path `S/pero/a.yaml`, and “the stamp” is that of the file at `A`. Every case starts with a new case folder.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | `file(A, "12345")`; `file(S/pero/empty.yaml, "")`; `date(A, 1700000000)` | `scan()` twice; then `read(10)` of the file at `A` and a third `scan()` | The size of the stamp is 5, and that of `empty.yaml` is 0. The three stamps are equal, and so are the three `WorkflowFile` values of `A`; the three scans are `same_as` one another. The read gives `12345` | T1, T2, R5 | A |
| 35 | `file(A, "12345")`; `date(A, 1700000000)`; `scan()` | `date(A, 1700000001)`; `scan()` | The stamp differs from the one before, and so does the `WorkflowFile`; the two scans are not `same_as`. The size is still 5, and `read(10)` still gives `12345` | T3, R3 | A |
| 36 | `file(A, "12345")`; `date(A, 1700000001)`; `scan()` | The file is written again with the six bytes `123456`; `date(A, 1700000001)`; `scan()` | The stamp differs from the one before, and its size is 6 | T3, T1 | A |
| 37 | `file(A, "123456")`; `date(A, 1700000001)`; `scan()` | `file(<t>/new.yaml, "abcdef")`; `date(<t>/new.yaml, 1700000001)`; `std::fs::rename(<t>/new.yaml, A)`; `scan()` | The stamp differs from the one before, although the size, 6, and the modification date are the same; `read(10)` of the new value gives `abcdef` | T3, B3 | A |
| 38 | `file(A, "12345")` | `date(A, 4102444800)`, the year 2100; `scan()`. `date(A, 1)`; `scan()`. Then the file is opened for writing and `set_modified(UNIX_EPOCH - 86 400 s)` is called; when the file system refuses that date, the test writes `config_sources: case 38 did not run for a date before 1970: <error>` to standard error and leaves this part out; otherwise `scan()` | Every scan is `Ok` with the one file `A`. The three stamps differ from one another | T5, T3 | A |

## Reading the bytes

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 39 | `file(S/pero/a.yaml, bytes)`, where the bytes are `EF BB BF 61 0D 0A FF 00 7A 0A`, ten of them; `file(S/pero/empty.yml, "")`; scanned | For `a.yaml`: `read(10)`, `read(11)`, `read(usize::MAX)`, `read(9)`, `read(1)`, `read(0)`. For `empty.yml`: `read(0)`, `read(5)` | The first three give exactly the ten bytes. The next three are `WorkflowFileError::TooLarge` with the path `S/pero/a.yaml` and the limit 9, 1 and 0. The empty file gives no bytes, both times | B1, B2, B4 | A |
| 40 | `file(S/pero/big.yaml, bytes)` with 262 145 bytes `#`; scanned | `read(262144)`; `read(262145)` | The stamp has the size 262 145. The first is `TooLarge` with the limit 262 144; the second gives 262 145 bytes | B2, T1 | A |
| 41 | `S/pero` with `a.yaml`, `b.yaml` and `c.yaml`, each holding `old`; scanned once, and the three `WorkflowFile` values are kept. Then: `a.yaml` is written again with `new and longer`; `b.yaml` is removed; `c.yaml` is removed and `dir(S/pero/c.yaml)` made | With the kept values: `read(100)` and `read(3)` of `a.yaml`; `read(100)` of `b.yaml`; `read(100)` of `c.yaml` | `a.yaml`: the 14 new bytes, and `TooLarge` with the limit 3, while its kept stamp still has the size 3. `b.yaml`: `WorkflowFileError::Read` with the path `S/pero/b.yaml` and the kind `NotFound`. `c.yaml`: `WorkflowFileError::NotAFile` with the path `S/pero/c.yaml` | B3, B2 | A |
| 42 | `file(S/pero/d.yaml, "old")`; scanned, and the `WorkflowFile` is kept. Then the file is removed and `pipe(S/pero/d.yaml)` made | `read(100)` with the kept value, called as “Waiting” says | The result arrives and is `WorkflowFileError::NotAFile` with the path `S/pero/d.yaml` | B2, B3, D19 | A |

## The working directory

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | Bare case folder | `look` of the empty text; then of each of `a<LF>b`, `<TAB>`, `a<NUL>b`, `/a<LF>`, `../a<DEL>`, `<NEL>`, `./a<ESC>` | The first is `WorkdirError::Empty`. Each of the others is `ControlCharacter` with the text as `workdir`: this check comes before those for `/` and `..` | L1 | A |
| 44 | Bare case folder | `look` of each of `/abs`, `/`, `//`, `/a/../b`, `/.`, `/<SP>` | Each is `Absolute` with the text | L1, D23 | A |
| 45 | Bare case folder | `look` of each of `..`, `../x`, `a/../b`, `./..`, `a/..`, `./../x`, `a//..`, `.././x` | Each is `ParentComponent` with the text | L1, D23 | A |
| 46 | Bare case folder | `look` of each of `a..b`, `...`, `..a`, `a..`, `..<SP>`, `a/...`, `~`, `~/x`, `<SP>`, `a b`, `-x`, `$HOME`, `*` | Each is `NotFound(w, [OWN/w, MAIN/w])` with the text as `w`: none of them has a meaning | L1, L7, D23 | A |
| 47 | Bare case folder; `dir(OWN/billing)`; `dir(MAIN/billing/etl)`; `dir(MAIN/crm)`; `dir(SRC/billing)`; `dir(SRC/crm)`; `dir(SRC/only-here)`; `dir(<t>/third/billing)` | (1) `look(billing)`. (2) `look(crm)`. (3) `look(billing/etl, APPS, no source)`. (4) `look(only-here)`. (5) `look(billing, [MAIN, OWN], no source)`. (6) `look(billing, [<t>/third, OWN, MAIN], no source)` and the same with `crm`. (7) `look(crm, [OWN, OWN], no source)` | (1) Gives `OWN/billing`. (2) Gives `MAIN/crm`. (3) Gives `MAIN/billing/etl`: the whole path is looked for, and `OWN/billing` does not stop the search. (4) `NotFound(only-here, [OWN/only-here, MAIN/only-here])`: the source root is not searched. Its text is `the working directory "only-here" is not found: nothing is at OWN/only-here, MAIN/only-here`, with the two paths written out. (5) Gives `MAIN/billing`. (6) Gives `<t>/third/billing` and `MAIN/crm`. (7) `NotFound(crm, [OWN/crm, OWN/crm])` | L4, L6, L7, L8, D24 | A |
| 48 | Bare case folder; `dir(MAIN/billing/etl)`; `dir(MAIN/my app/données)` | `look` of each of `billing/etl`, `billing/etl/`, `billing//etl`, `billing/./etl`, `billing/etl/.`, `billing///etl//`; `look(my app/données)`; `look(billing//nope/./x/)` | The first six give `MAIN/billing/etl`. Then `MAIN/my app/données`. The last is `NotFound(billing//nope/./x/, [OWN/billing/nope/x, MAIN/billing/nope/x])`: the field keeps the text as given, and the candidates are clean | L3, L5, L8, L12 | A |
| 49 | Bare case folder; `dir(SRC)`. The steps follow one another | (1) `look(none)`. (2) `dir(MAIN)`; `look(none)`. (3) `dir(OWN)`; `look(none)`. (4) New bare case folder: `file(OWN)`, a file; `dir(MAIN)`; `look(none, APPS, no source)` | (1) `NotFound(none, [OWN, MAIN])`, with the text `the working directory of a command that names none is not found: nothing is at OWN, MAIN`, the paths written out. (2) Gives `MAIN`. (3) Gives `OWN`. (4) `NotAFolder` with no working directory and the path `OWN` | L2, L3, L5, L6, L7, L12 | A |
| 50 | Bare case folder; `file(OWN/billing)`, a file; `dir(MAIN/billing/etl)` | `look(billing)`; `look(billing/etl)` | The first is `NotAFolder` with the working directory `billing` and the path `OWN/billing`; its text is `the working directory "billing" leads to OWN/billing, which is not a folder`. The second is `Read` with the working directory `billing/etl`, the path `OWN/billing/etl` and the kind `NotADirectory`; its text is `cannot look at OWN/billing/etl, where the working directory "billing/etl" leads`. The main root, which holds both, is not asked | L6, L12, D25 | A |
| 51 | Bare case folder; `dir(SRC/app/jobs)`; `dir(OWN/app)`; `dir(OWN/nope)`; `dir(MAIN/nope)`; `dir(MAIN/.config)`; `dir(MAIN/.a)` | (1) `look` of each of `./app`, `./app/`, `.//app`. (2) `look` of `./app/jobs` and of `./app/./jobs/`. (3) `look` of each of `./`, `.`, `.//`, `./.`. (4) `look(./app, APPS, SRC/)` and `look(./, APPS, SRC//)`. (5) `look(./nope)`. (6) `look(.config)`; `look(.a)`. (7) `look(., APPS, <t>/gone)` | (1) `SRC/app`, not `OWN/app`. (2) `SRC/app/jobs`. (3) `SRC`. (4) `SRC/app` and `SRC`. (5) `NotFound(./nope, [SRC/nope])`: the apps roots, which both hold `nope`, are not searched. (6) `MAIN/.config` and `MAIN/.a`: a name that starts with a dot is relative to the apps root. (7) `NotFound(., [<t>/gone])` | L2, L3, L4, L5, L7, D28 | A |
| 52 | Bare case folder; `dir(OWN/app)` | `look(w, APPS, no source)` for each of `./app`, `.`, `./`, `./nope` | Each is `NoSourceRoot` with the text as `workdir` | L4, D28 | A |
| 53 | Bare case folder; `dir(OWN/x)`; `dir(SRC/x)` | For each list of apps roots, (a) `[apps]`, (b) `[OWN, rel]`, (c) `[the empty text, apps]`, (d) `[./apps]`: `look(x, list, SRC)`, `look(none, list, SRC)` and `look(./x, list, SRC)`. Then `look(./x, [OWN], src)` and `look(x, [OWN], src)`, where `src` is the three letters. Then `look(../x, [apps], no source)` and `look` of the empty text with `[apps]` | For each list, the first two are `RootNotAbsolute` with the root `apps`, `rel`, the empty text and `./apps`; in (b) the folder `OWN/x` exists and is not returned. The third gives `SRC/x`: the apps roots are not looked at. Then `RootNotAbsolute` with the root `src`, and `OWN/x`: the source root is not looked at. The last two are `ParentComponent` and `Empty`: the text is checked first | L4, L1 | A |
| 54 | Bare case folder; `dir(OWN/x)` | (1) `look(x, [], SRC)` and `look(none, [], SRC)`, with an empty list. (2) `look(x, [OWN/, MAIN//], no source)`; `look(none, …)` and `look(y, …)` with the same list | (1) `NotFound(x, [])` with the text `the working directory "x" is not found: there is no apps root to look in`, and `NotFound(none, [])`. (2) `OWN/x`; `OWN`; `NotFound(y, [OWN/y, MAIN/y])`: no candidate has two `/` characters in a row | L5, L7 | A |
| 55 | Bare case folder; `dir(<t>/elsewhere/inner)`; `file(<t>/plain)`; `link(OWN/billing, <t>/elsewhere)`; `link(OWN/crm, <t>/nothing)`; `dir(MAIN/crm)`; `link(OWN/doc, <t>/plain)`; `dir(MAIN/doc)`; `link(OWN/loop, OWN/loop)`; `dir(MAIN/loop)`; `dir(SRC)`; `link(SRC/app, <t>/elsewhere)`; `link(SRC/up, ..)`, a relative target | `look` of each of `billing`, `billing/inner`, `crm`, `doc`, `loop`, `./app/inner`, `./up/elsewhere` | `OWN/billing` and `OWN/billing/inner`: the path through the link, not its target. `MAIN/crm`: a link that leads nowhere is “nothing is there”. `NotAFolder` with the path `OWN/doc`. `Read` with the path `OWN/loop`, the kind not compared. `SRC/app/inner` and `SRC/up/elsewhere`: a link of the source that leads out of it is followed | L8, L10, L6, D27 | A |
| 56 | Bare case folder | `look(x, [/r<NUL>], no source)`, the root being the three characters; `look(w)` where `w` is `a/` written 10 000 times; `look` of each of `<NUL>`, `//`, `./.`, `a//`, U+FEFF, `a` U+2028 `b`, U+202E `x`, `%s`, `a:b`, `é` | The first is `Read` with the path `/r<NUL>/x` and the kind `InvalidInput`; its text is `cannot look at /r�/x, where the working directory "x" leads`. Every other call returns: an `Err` of any variant, and no panic | G1, G2, L6 | A |
| 57 | Bare case folder; `dir(OWN)`; `dir(MAIN/billing)`; `dir(MAIN/locked)`; `dir(MAIN/enter-only)`; `dir(<t>/solo)`. Does not run for a user whom permissions do not stop. Each part takes one permission away and gives it back | (1) `mode(MAIN/enter-only, 0o100)`; `look(enter-only)`. (2) For each mode of `0o000`, `0o400`, `0o600`: `mode(MAIN/locked, m)`; `look(locked)`. (3) `mode(OWN, 0o000)`; `look(billing)` and `look(none)`. (4) `dir(OWN/billing)`; `mode(OWN/billing, 0o000)`; `look(billing)`. (5) `mode(<t>/solo, 0o000)`; `look(none, [<t>/solo], no source)` | (1) Gives `MAIN/enter-only`. (2) Each is `CannotEnter` with the working directory `locked`, the path `MAIN/locked` and the kind `PermissionDenied`. (3) `Read` with the working directory `billing`, the path `OWN/billing` and the kind `PermissionDenied`, although `MAIN/billing` exists; and `CannotEnter` with no working directory and the path `OWN`. (4) `CannotEnter` with the path `OWN/billing`: the main root is not asked. (5) `CannotEnter` with no working directory and the path `<t>/solo` | L6, L9, L12, D25, D26 | A |

## Volumes, nested folders and the example

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 58 | Bare case folder; `file(<t>/spaces/prod/pero/a.yaml)`; `file(<t>/spaces/team/billing/pero/b.yaml)` | `scan_space` of `<t>/spaces`, `<t>/spaces/prod`, `<t>/spaces/team`, `<t>/spaces/team/billing` and `<t>/spaces/team/../prod` | `<t>/spaces`: sources `<t>/spaces/prod`; files `<t>/spaces/prod/pero/a.yaml`; `team` is not a source of it. `<t>/spaces/prod`: the same sources and equal `files()`, and the two scans are `same_as`. `<t>/spaces/team`: sources `<t>/spaces/team/billing`. `<t>/spaces/team/billing`: the same root, and `files()` equal to those of `team`. The last: sources `<t>/spaces/team/../prod`, files `<t>/spaces/team/../prod/pero/a.yaml`; its stamp equals that of the scan of `prod`, and the two `WorkflowFile` values are not equal, because the paths differ | C3, S1, S2, T2, D22, D10 | A |
| 59 | The test asks the volume once: in a case folder, `file(S/Pero/a.yaml)`, and `folds` is whether `std::fs::metadata(S/pero)` succeeds. Then, each new: (a) that folder. (b) `file(S/billing/PERO/a.yaml)`. (c) Bare: `file(<t>/Prod/pero/a.yaml)`. (d) `file(S/Billing/pero/Export.YAML)` | (a), (b), (d) `scan()`. (c) `scan_space(<t>/prod)` | When `folds` is true: (a) sources `S`, files `S/pero/a.yaml`; (b) sources `S/billing`, files `S/billing/pero/a.yaml`; (c) sources `<t>/prod`, files `<t>/prod/pero/a.yaml`. When it is false: (a) and (b) no source, no file, no fault; (c) `ScanError::Missing` with the folder `<t>/prod`. In both: (d) sources `S/Billing`, files `S/Billing/pero/Export.YAML`: a name of the listing keeps its letters | D21, C2, C3, S1, S2 | A |
| 60 | Bare case folder with the tree of section 7 below `<t>` in the place of `/srv/pero` and of `/home`: `file(<t>/spaces/prod/billing/pero/export.yml, "format: 1<LF>name: portal-export<LF>")`, 30 bytes; `file(<t>/spaces/prod/billing/pero/invoices.yaml)`; `file(<t>/spaces/prod/billing/pero/README.md)`; `file(<t>/spaces/prod/billing/pero/.export.yml.swp)`; `file(<t>/spaces/prod/billing/pero/schemas/result.yaml)`; `dir(<t>/spaces/prod/billing/app)`; `file(<t>/spaces/prod/crm/pero/sync.yaml)`; `dir(<t>/spaces/prod/.git)`; `dir(<t>/spaces/prod/docs)`; `link(<t>/spaces/prod/old, <t>/removed)`; `dir(<t>/apps/hooks)`; `dir(<t>/apps/tasks/portal)`; `dir(<t>/anna/tasks/portal)`. `P` is `<t>/spaces/prod`, `PROD` the list `[<t>/apps]`, `ANNA` the list `[<t>/anna, <t>/apps]` | `scan_space(P)`; `read(262144)` of the first file; `hides` of `P/old/pero/legacy.yaml` and of `P/crm/pero/gone.yaml`. With `R`, the `source_root()` of the first file: `look(tasks/portal, PROD, R)`; `look(tasks/portal, ANNA, R)`; `look(hooks, ANNA, R)`; `look(./app, ANNA, R)`; `look(none, ANNA, R)`; `look(tasks/billing, ANNA, R)`; `look(./app, ANNA, no source)` | Sources: `P/billing`, `P/crm`. Files: `P/billing/pero/export.yml`, `P/billing/pero/invoices.yaml`, `P/crm/pero/sync.yaml`; roots `P/billing`, `P/billing`, `P/crm`. The first stamp has the size 30 and the read gives the 30 bytes. Faults: `Read(P/old, NotFound)`. `hides`: true, then false. The lookups: `<t>/apps/tasks/portal`; `<t>/anna/tasks/portal`; `<t>/apps/hooks`; `P/billing/app`; `<t>/anna`; `NotFound(tasks/billing, [<t>/anna/tasks/billing, <t>/apps/tasks/billing])`; `NoSourceRoot` with `./app` | 7 | A |

## Unit tests: kind U, written by the developer

Two things cannot be reached by a test that works on a real folder on both systems: macOS refuses to create a name that is not UTF-8, and no test may scan the folder `/`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 61 | The code that decides about the name of an entry, as the developer shapes it, called with names built by `std::ffi::OsString::from_vec`, so that the test needs no file with such a name | The name `bad<0xFF>.yaml` as an entry of the workflows folder of the root `/s/a`; the name `x<0xFF>` as an entry of the space folder with the stem `/s`, taken as a folder that holds a folder `pero`; the name `<0xFF>.txt` in a workflows folder | The first is the fault `NotUtf8` with the path `/s/a/pero/bad�.yaml`. The second is the fault `NotUtf8` with the path `/s/x�`. The third is passed over: it is no candidate | S6, F1, F2 | U |
| 62 | The code that builds the paths, as the developer shapes it | The stem of `/`, of `//` and of `/s/`; the root and the workflows folder of the one source for the empty stem; the path of the workflow file `a.yaml` there; the candidate of the roots `/` and `//` for the rest `a` and for the empty rest | The stems are empty, empty and `/s`. The root is `/`, the workflows folder `/pero` and the path `/pero/a.yaml`. The candidates are `/a` and `/` | C3, L5 | U |

## Commands: kind C, run by the integration tester

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | The task worktree, with the acceptance tests of step 2a | `scripts/check.sh` | It exits with 0 | W1 | C |
| 64 | The task worktree | `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets`; `cargo test -p pero-acceptance --test config_main --test config_spaces --test config_secrets` | The diff prints nothing and exits with 0. The three targets pass, among them the tests of 130 and 132 that read every file below `crates/pero-config/src` | W2, W5 | C |
| 65 | The task worktree, built | `git diff --exit-code main -- crates/pero-config/Cargo.toml Cargo.lock tests/acceptance/Cargo.toml`; `cargo tree -p pero-config -e normal` | (Text of 136: this row described the diff of 134 and a tree without `pero-platform`: “The diff prints nothing. The tree names none of `tokio`, `pero-platform`, `pero-workflow`, `log` and `clap`”. From 136 on the crate depends on `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.) | W3, D2, D3, D4 | C |
| 66 | The task worktree | `git diff --name-only main...HEAD` | Every path is one that section 9 of the specification lists | W4 | C |
| 67 | The task worktree | `cargo test -p pero-acceptance --test config_sources`, with standard error kept in a file under `target/` | The target passes. The lines `config_sources: case … did not run` are recorded in `integration-N.md`. On macOS, where the integration tester runs, there is exactly one, for case 26; on Linux, where the check of GitHub runs, none is expected. There is none for the cases 20, 21, 28 and 57, unless the tests ran as the user id 0, which the report then says. A line of case 38 is recorded too | F2, S6, L6 | C |

## Review: kind R, checked by the code reviewer

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 68 | The diff | Read the code that `scan_space` reaches | It asks the file system only through `src/links.rs`, as case 60 of 137 reads it: no `std::fs::metadata`, no `canonicalize`, no open of a file. In one attempt it lists the space folder at most once and each workflows folder once, and no listing is inside a recursion or a loop over what a listing found below a workflows folder. (Text of 137: the first sentence, and “In one attempt”. The case is read together with case 60 of 137.) A listing that fails at an entry is handled as S4 and F3 say and is not skipped. The count of N1 is taken for every entry before its name is looked at | C4, S4, F3, F5, N1, G3 | R |
| 69 | The diff | Read `WorkflowFile::read` | (Text of 136: this row described a question about the path and an open of `std`: “The four steps of B2 in their order: the question about the path, the open for reading, the question to the opened file, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. Nothing is allocated from the size that the file claims without the bound”. The read is described by 136, X1 to X14 and Y1, and read by case 51 of `tasks/136-config-open/test-cases.md`; a reviewer holds the code against that case and not against this row.) | B2, B4, B5, D19 | R |
| 70 | The diff | Read the code that `resolve_workdir` reaches | The checks of L1 and L4 come before any question. The file system is asked only through `src/links.rs`, as case 61 of 137 reads it: in one attempt one walk and one look for every root that is reached, and one question more for the folder that is found. (Text of 137: this sentence. The case is read together with case 61 of 137.) Only the kind `NotFound` moves on to the next root. No path is made canonical, and the returned text is the candidate | L1, L4, L6, L8, L11 | R |
| 71 | The diff | Read the new files as a whole | No `static`, no cache and nothing kept between two calls. Nothing reads the clock, the environment, the user or the current directory. No function is `async`, no thread is started, the crate does not name Tokio, `log` or a print macro. A stamp holds the five things of T1 and nothing else, and a file date is used only inside the stamp and only compared for equality | R5, T1, T5, G4, G5, D17, D20 | R |
| 72 | The diff | Read the code outside the tests, and the tests of the crate | No `unwrap`, `expect`, `panic!` or indexing that can fail on a name, a path or a text of a caller. Where a name is not valid UTF-8, the path of the fault is built with the replacement character and the entry is never used as a source or a file. No test of the crate names a path that never ends, scans a folder that it did not make, reads a clock or sleeps | G1, S6, F2 | R |
| 73 | The diff | Read `crates/pero-config/src/lib.rs` and the public items | No module is public. The names that this task adds to the crate root are exactly those of sections 5.2 and 5.3, and none of 130, 131 and 132 is gone. No type is `#[non_exhaustive]`. The fields of `SpaceScan`, `WorkflowFile` and `FileStamp` are private. Every public item has a documentation comment with the meaning that section 5 gives it, and the documentation of the crate says what this task built. No new file holds the texts that W5 names, also not in a comment | W5, W6, 5.2, 5.3 | R |

## Coverage

| Statement | Cases |
| --- | --- |
| C1 | 7 |
| C2 | 8, 9, 10, 59 |
| C3 | 8, 11, 12, 27, 58, 59, 62 |
| C4 | 15, 68 |
| S1 | 13, 14, 18, 20, 58, 59 |
| S2 | 15, 16, 18, 19, 58, 59 |
| S3 | 19, 20 |
| S4 | 20, 68 |
| S5 | 15, 25 |
| S6 | 19, 21, 25, 61, 67, 72 |
| S7 | 14, 15, 21 |
| F1 | 17, 22, 25, 61 |
| F2 | 21, 23, 24, 25, 26, 27, 28, 61, 67, 72 |
| F3 | 21, 68 |
| F4 | 22, 23 |
| F5 | 23, 28, 68 |
| F6 | 11, 18, 24 |
| N1 | 29, 30, 68 |
| R1 | 17, 22 |
| R2 | 19, 21, 23, 31 |
| R3 | 32, 35 |
| R4 | 14 |
| R5 | 32, 34, 71 |
| R6 | 32 |
| T1 | 24, 34, 36, 40, 71 |
| T2 | 34, 58 |
| T3 | 35, 36, 37, 38 |
| T4 | no case: it says what is not promised |
| T5 | 38, 71 |
| B1 | 24, 39 |
| B2 | 28, 39, 40, 41, 42, 69 |
| B3 | 37, 41, 42 |
| B4 | 39, 69 |
| B5 | 33, 69 |
| L1 | 43, 44, 45, 46, 53, 70 |
| L2 | 49, 51 |
| L3 | 48, 49, 51 |
| L4 | 47, 51, 52, 53, 70 |
| L5 | 48, 49, 51, 54, 62 |
| L6 | 47, 49, 50, 55, 56, 57, 67, 70 |
| L7 | 46, 47, 49, 51, 54 |
| L8 | 47, 48, 55, 70 |
| L9 | 57 |
| L10 | 55 |
| L11 | 33, 70 |
| L12 | 48, 49, 50, 57 |
| G1 | 10, 56, 72 |
| G2 | 3, 4, 5, 6, 10, 25, 56 |
| G3 | 33, 68 |
| G4 | 71 |
| G5 | 71 |
| W1 | 63 |
| W2 | 64 |
| W3 | 65 |
| W4 | 66 |
| W5 | 64, 73 |
| W6 | 73 |
| 5.2 | 1, 2, 73 |
| 5.3 | 2, 3, 4, 5, 6, 73 |
| 7 | 60 |

The count by kind: 60 of kind A (1 to 60), 2 of kind U (61 and 62), 5 of kind C (63 to 67), 6 of kind R (68 to 73) and none of kind I.
