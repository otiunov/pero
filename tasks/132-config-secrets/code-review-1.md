Verdict: changes requested

# Code review 1 of 132-config-secrets

Reviewed: the development commit 5e7db5c on top of the freeze commit 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6, as `git diff 6f42783 5e7db5c` and, for the whole branch, `git diff origin/main...HEAD`; main is 3423232 and the branch holds it. Machine: macOS, an ordinary user, a volume that keeps modes. Nothing was run on Linux.

In short: the code does what the specification says, statement by statement, and I found no way for a value or a text of a line to reach an error, a `Debug` text, a log or a panic message. The check is green and the freeze holds. The verdict is `changes requested` for the tests alone: two rules of the specification can be broken without any of the 48 unit tests or the 64 frozen tests failing, and each break lets through something that the specification refuses.

## Findings

No P0 and no P1 finding.

### P2

1. **P2. No test holds the rule of single quotes for a backslash.** `crates/pero-config/src/secret_text.rs:340-345` and `:447-456` (the rows of single quotes and of `AfterQuote` in the unit tests of case 65); specification E8 (“Every character between the quotes stands for itself”), D10 (“a person whose value was silently read … has a step that fails with a wrong password”), test case 65 (“E1 to E13”). A reader in which `\'` inside single quotes stands for a quote accepts `A='made\'up'` with the value `made'up`, which E8 refuses as `AfterQuote`, and refuses `A='made-up\'`, which E8 accepts; a reader in which `\\` there stands for one backslash gives `a\b` for `A='a\\b'`. Both pass all 48 unit tests and all 64 frozen tests (mutants T81 and T82). The only row with a backslash in single quotes has it in front of an `n`.
2. **P2. No test asks `names` of a child whose parent's file is not there.** `crates/pero-config/src/secrets.rs:406-416` and `:443-469` (unit tests), frozen case 54 (b), which asks `fetch` only; specification D6 (“every call that needs the file fails with `SecretsError::Read`”), P3 (“every file of the space is read … and the first failure is the error”). A provider whose `names` passes over a parent file that does not exist answers with the names of the child alone and passes every test (mutant S64); the check of 220 would then report every inherited secret as not defined instead of the fault of the deployment, which is the outcome D6 names as its reason.

What closes them: unit tests in the crate, which the developer owns. For 1, rows such as `A='\'` gives `\`, `A='made-up\'` gives `made-up\`, `A='a\\b'` gives `a\\b` with both backslashes, and `A='made\'up'` is `AfterQuote`. For 2, `names(dev)` after the file of `prod` was renamed away is `Read` with the space `prod`, the path of the file of `prod` and the kind `NotFound`. The frozen tests need no change for this verdict; their lists have the same holes, which is finding 5.

### P3

3. **P3. Between the one look at the path and the open, the path can come to name something else, and then the kind and the mode that were looked at are not those of what is read.** `crates/pero-config/src/secrets.rs:221` (the look) and `:237` (the open), the documentation at `:205-211` and `:81-100`; specification F2 steps 1 to 4, F3, F4, F5, P8; concept “Secrets” (“readable only by the daemon’s user”) and “Access to spaces” (the known limitations on file system permissions and on steps); design review 1, finding 4. The code does exactly what F2 and F5 demand, so this is no contradiction; the section “The window” below says what it gives and why I rate it P3 with a task for the board. The documentation of `read` says such a file “is refused without being opened” and does not say that this holds only while the path does not change; a sentence there and in the documentation of `EnvFileSecrets`, that the folder of the file must be writable only by the user of the daemon or an administrator, is something the developer can add now.
4. **P3. P8 promises more than F3 allows, and E8 does not follow the reason that D10 gives for the format.** Specification P8 (“never waits for another process (F2, step 2)”) against F3 (“What a path gives that is changed between step 1 and step 4 is not fixed”): the probe below made a call wait for another process for as long as that process liked. And D10 (“accepts what they agree on and refuses what they read differently”) against E8: a backslash in single quotes is read differently by `sh` and by the dotenv library of Python, as far as I know that library (I did not run it here), so `A='a\\b'` is a line that E8 accepts and that the two read differently. For the designer; the code follows E8 and F2.
5. **P3. The lists of the frozen cases have the holes of findings 1 and 2, and three more that let a stricter reader through.** `tasks/132-config-secrets/test-cases.md`, the lists of the cases 37, 39 and 44 and the cases 28 and 54 (b); `crates/pero-config/src/secret_text.rs:355-357`, `crates/pero-config/src/secrets.rs:476-482`; specification E3, E8, F2 step 3, P3. Not caught by any test: a reader that passes `export` over only when a space follows it directly, so `export<TAB>A=x` is refused (mutant T21; E3 says “a space or a tab”); an `OpenToOthers` whose mode holds nine bits instead of twelve (S29; the comment at `secrets.rs:476` says “its twelve bits” and the test uses `0o640`); a reader that refuses a file for one of the three bits above `0o777` (S66; F2 step 3 refuses for the bits of `0o077` only). A change of a frozen list goes through specification review; unit rows are the developer's to add.
6. **P3. The unit tests of `secrets.rs` alone miss twelve faults of the provider and of the file read that the frozen tests catch.** `crates/pero-config/src/secrets.rs:397-545`; role rule “Unit tests cover the logic”. They are listed under “Mutation pass”: among them a link that is not followed, the mode of the link taken for that of the file, only the read bits or only the bits of the group refused, the content looked at before the mode, and a failure of the own file passed over by `fetch`. The two cases of kind U (65 and 66) ask for the reader of the text and the line of `NotUtf8` only, so this is for the backlog.
7. **P3. The unit tests set a mode without reading it back.** `crates/pero-config/src/secrets.rs:356-358`; `tasks/132-config-secrets/notes.md` (“Cases 27 to 30 need a temporary folder on a volume that keeps modes”). On a volume that ignores modes the test at `:472` fails at an assertion about `OpenToOthers` and does not say why; the frozen `set_mode` says so.

## The ten points

1. **Leaks: none found.** What each type can hold and show:
   - `SecretValue` (`secrets.rs:30`): the value. `Debug` is written by hand and writes `SecretValue(..)` in both forms; there is no `Display`, `Clone`, `PartialEq`, `serde` or conversion into a text. `expose` is called at no line outside the test modules (the search under case 74 below); line 384 is inside `mod tests`, which starts at line 270.
   - `EnvFileSecrets` and `Known` (`secrets.rs:101`, `:107`, derived `Debug`): space names, the paths of the secrets files and the parents; nothing of a file.
   - `Definitions` (`secret_text.rs:17`): names, line numbers and values; it has no `Debug`, and it is private to the crate. `LineFault` (`secret_text.rs:41`, derived `Debug`): a line number and a `SecretLineError`.
   - `SecretsError`: `space`, `file` (the path as the space file has it), `line`, `mode`, `names` (accepted names), and as `#[source]` either the `std::io::Error` of the look, the open or the read, which holds a code of the system and no bytes, or a `SecretLineError`. `SecretLineError`: `NoEquals` and `NotAName` have no field; every other variant holds the name, which `SecretName::new` accepted, and `Duplicate` the number of the first line. The three new `ValueError` variants hold the value of the key `secrets_file` and the path it overlaps, which are settings and not secrets.
   - A line such as `made-up-value-without-equals` gives `NoEquals`, which holds nothing of it. A line whose text in front of the first `=` has the form of a name gives that text as the name, also when a person meant it as a value; the documentation says so in `lib.rs:34-40` and at `SecretLineError` (`error.rs:515-520`), honestly.
   - The error of `SecretName::new` (`EnvNameError`, which repeats the text) is dropped at `secret_text.rs:103`; the `Utf8Error` is used for `valid_up_to()` only and is not kept (`secrets.rs:249-259`); `String::from_utf8`, whose error holds the whole buffer, is not used. No buffer is returned inside an error.
   - Outside the tests the two files hold no `unwrap`, `expect`, `panic!`, slicing by index, `format!` or log call (search below); the one cut of the bytes is `bytes.get(..)` with `unwrap_or_default`. The fuzz pass found no panic in 21 171 026 texts and 40 000 byte strings.
2. **The file read against F2: as specified.** One `fs::metadata` with links followed; anything but a regular file is `NotAFile` and is not opened; the mode is `& 0o7777` and is refused for a bit of `0o077`, without an open; then one `File::open` and one `take(MAX_FILE_BYTES + 1).read_to_end`; then the size, the encoding and the lines, in that order. The owner, access lists and the folders are not looked at (F4). Bounds, by probe: 1 048 575 and 1 048 576 bytes are read, 1 048 577 and 1 048 578 are `FileTooLarge`, exactly 1 048 576 bytes with a last byte that is not UTF-8 are `NotUtf8` at line 2; a sparse file of 8 GiB is refused as `FileTooLarge` in 0 ms, so the bound is applied before the bytes are held. The value limit holds at 32 767, 32 768 and 32 769 bytes in all three forms and with characters of 2, 3 and 4 bytes. Design review 1 asked for the mode from the opened handle “where the specification allows”: it does not allow it, because F5 and case 72 fix one question and nothing else. The window that follows is finding 3.
3. **The reader against E1 to E13: no difference found** in the fuzz pass below, in either direction.
4. **The provider: as specified.** `names` reads the own file, then the file of the parent, and the first failure is the error; `fetch` reads the own file whole and the file of the parent only when a name is missing; the own value wins; `NotDefined` holds each missing name once in the byte order of the names (a `BTreeSet`); a name asked twice has one entry; an empty list answers before the space is looked at. `file_of_parent` goes one level and only to the parent that the space file names, so no other space is reachable. The provider holds a map from the space to a path and a parent, and no `static` or cell exists in the two files. `EnvFileSecrets::new` and `Spaces::load` touch no file.
5. **`secrets_file`: as K1 to K5.** A key of a space file only, checked as a text after the checks of 131 S7, against the data root, the socket, the spaces root and the folder of the same space file. The frozen tests of 130 and 131 are unchanged and pass.
6. **Rules: hold.** Typed errors named `…Error` with `thiserror`, the cause as `#[source]`, messages in lower case without a full stop; no `unwrap`, `expect` or panic outside tests; no `unsafe`, no `cfg(target_os)` and neither text in a comment; no printing, no log, no Tokio, no `pero-platform`, no new dependency; `async fn` in the trait, no `Send` bound; `deny_unknown_fields` on the space file as before.
7. **Tests: findings 1, 2, 5, 6 and 7.** The unit tests wait for nothing, use no network, no pipe and no thread, and work in folders of `tempfile`. The unit tests of the cases 65 and 66 catch 79 of the 82 mutants of the reader of the text; the three they miss are in the findings 1 and 5.
8. **Linux: see “Linux”.**
9. **The freeze holds.** `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock crates/pero-config/Cargo.toml` shows nothing, exit 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `M tests/acceptance/Cargo.toml` and the eight added files of `config_secrets`, nothing else. `git diff --exit-code origin/main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/src crates/pero-config/Cargo.toml` shows nothing. The branch changes only files that section 9 of the specification lists.
10. **The runs: see “Runs”.**

### The cases of kind C, each run as a reading and a search

| Case | What I did | Result |
| --- | --- | --- |
| 72 | Searched the two files outside their test modules for every call of the file system, the environment, the time and a process | Three hits: `fs::metadata` at `secrets.rs:221`, `File::open` at `:237`, `take(MAX_FILE_BYTES + 1).read_to_end` at `:240-241`. Holds |
| 73 | Searched for `static`, `OnceLock`, `OnceCell`, `LazyLock`, `Mutex`, `RefCell`, `Cell<`, `thread_local`; read `names` and `fetch` | No hit. `names` builds no `SecretValue`; `fetch` builds one for each asked name. Holds |
| 74 | Read how every error is built; searched for `expose`, `EnvNameError`, `format!`, `to_string(`, `write!` outside tests | `expose` only at its definition and in documentation; `EnvNameError` is a source only in `ValueError::EnvName` of 131 (`error.rs:282`, commit 3c43189), not in this diff; no `format!` in the two files. Holds |
| 75 | Searched the crate for `log::`, `println!`, `eprintln!`, `dbg!` | No hit. Holds |
| 76 | Read the documentation comments | Every public item has one; `expose` says where the text may go; `lib.rs` says what the task built. Holds |
| 77 | Read `Spaces::load` for the key | The value is checked as a text only; the file system calls of `spaces.rs` are those of 131. Holds |

## The window (finding 3)

**What the specification demands.** F2: the system is asked once what the path names, with links followed (step 1); anything but a regular file is refused and “is not opened” (step 2); a mode with a bit of `0o077` is refused and “the file is not opened” (step 3); then the file is opened and read (step 4). F3: “What a path gives that is changed between step 1 and step 4 is not fixed.” F5: reading asks “the one question of step 1 and does the one bounded read of step 4, and nothing else”, which case 72 checks. F4: the folders above the file are not looked at.

**What the code does.** Exactly that: `fs::metadata(file)` at line 221, `File::open(file)` at line 237, by the path both times. A second question on the opened handle would break F5 and case 72. An open that does not wait needs a flag whose number differs between Linux and macOS, so it belongs to `pero-platform`, which D23 keeps out of this crate. The developer cannot close the window inside this specification.

**What a process that can write the folder of the file gets in the window**, measured against the committed code with a second thread that renames entries in a temporary folder:

- A named pipe. After 11 628 reads (407 of the real file, 11 220 `NotAFile`) the reader was held inside `open` for as long as the other side chose. When a writer came, the answer came from the pipe: the secret had the value `made-up-from-the-pipe`, and the mode of the pipe, `0666`, was never looked at. The daemon has one thread and reads in place (P8; `CLAUDE.md`, “Async runtime”), so while it is held there is no schedule, no API and no stop.
- A file with a wider mode. In 148 357 reads against 964 swaps, the file of the mode `0644` was read 25 times; 7 675 reads gave the real file and 140 657 were `OpenToOthers`.

Every question for the names of the secrets of the space through the API is one read, and so is every start of a step that names a secret, so a caller who may ask for the names can have as many reads as the race needs.

**Who can write the folder, and what the window adds for each.**

- An administrator of the machine: nothing.
- The user of the daemon, and so every step of every space (concept, “Access to spaces”: “every step runs as the daemon’s operating system user, so a step can read files on disk, including another space’s secrets file”). Such a process can already read and replace every secrets file and stop the daemon with a signal. The window adds nothing.
- Any other user, and only where the operator has put the file into a folder that this user may write. Without the window that user can already take the file away, so that every step of the space that names a secret fails, and can put a link to another regular file of the user of the daemon in its place, for example the secrets file of another space; on macOS an access list can give the daemon a file of that user's own without changing the mode (not run here), and a daemon that runs as the user id 0 reads any file of the mode `0600`. What only the window gives: holding the whole daemon for as long as that user likes, and, on Linux with a daemon that is not the user id 0, values of that user's choosing as the secrets of the space and of its children. Design review 1 wrote that “the race gives no new right”; for these two the probes say otherwise.

**The level.** I rate it by what a party gets that it did not have. Where only the user of the daemon and an administrator can write the folder, that is nothing, however often the race is won. Where another user can write it, the gain is real and large: the availability of the whole daemon, and the integrity of the secrets of one space. No confidentiality is lost through the window, because what is read in it are bytes that the other party supplied. That other party holds the secrets of the space in its hands without any race already, by a decision the approved specification took (F4, A8). The concept takes the same position for the folder of a folder-managed space (“File system permissions must match the intended access; the daemon does not control them”); for the folder of a secrets file it says nothing. The code follows F2 and F5 to the letter. So this is P3 for this task and does not block it. It is not minor for the product, and two things are missing that the main session should put on the board:

- Nothing tells the operator that the folder matters. The resolution of design review 1, finding 4 (a sentence in D8 and F3 and in the note for 232 and 302: the folder of a secrets file is writable only by the user of the daemon or an administrator, and lies on a local volume that keeps modes) was not taken up. It belongs into the documentation of 302 and the checks of `pero install` (232), and one sentence can go into the documentation of `EnvFileSecrets` now.
- The hardening: open without waiting, through `pero-platform`, then take the kind and the mode from the opened handle and read from that handle. It closes both halves, changes F2, F5, D23 and case 72, makes P8 true, and is a design task; it should be decided before 300 puts the provider on the one thread of the daemon.

## Fuzz pass

The reader `secret_text::read` is a pure function over a text, and private to the crate, so the fuzz ran as a scratch test module added to the file for the runs and taken out again (`target/cr1-132/fuzz_text_module.rs`).

**How a result was judged right.** I wrote a second reader from E1 to E13 alone, over a list of characters with positions and without the string functions the code uses, and compared the two for every input: the same names with the same values, or the same line with the same `SecretLineError`, fields included. For every accepted input the module also asserted that each name is one that `SecretName::new` accepts, and that each value is not empty, has at most 32 768 bytes and no control character.

**Inputs: 21 171 026 texts, no difference and no panic.**

| Part | Inputs | Valid with a name |
| --- | --- | --- |
| Every text of up to 7 tokens from an alphabet of 10 | 11 111 111 | 49 167 |
| Every text of up to 6 tokens from a second alphabet of 10 | 1 111 111 | 16 254 |
| Every text of up to 6 tokens from an alphabet of 11, quotes and control characters among them | 1 948 717 | 12 328 |
| Random tokens | 4 000 000 | 5 709 |
| Random lines built from parts of valid and faulty lines | 3 000 000 | 33 075 |
| The bounds of a value: 32 767, 32 768 and 32 769 bytes in the three forms, with characters of 1 to 4 bytes | 87 | 39 |

Every fault was reached: `NoEquals`, `NotAName`, `Duplicate`, `Space`, `Unclosed`, `AfterQuote`, `Escape`, `ControlCharacter`, `Empty`, `TooLong`. The tokens include the line feed, the carriage return, the byte order mark, the space, the tab, `export`, `#`, `=`, both quotes, the backslash, `$`, a NUL and letters of several bytes.

**Bytes through a file: 40 000 byte strings** through the private `read(space, file)`, each written to a file of the mode `0600` in a temporary folder: 35 119 were not UTF-8, and the line of `NotUtf8` agreed with a UTF-8 check written by hand; 2 211 were valid and 2 670 had a faulty line, each as the second reader said. No panic.

That the fuzz can see a fault is shown by the mutants: with T21 on it reported 110 201 differences, with T76 50 310, with T81 14 689, with T82 878.

## Mutation pass

**Method.** One build of the two files with 135 switches, each read from an environment variable, and the committed test modules unchanged below them; then the unit test binary and the binary of `config_secrets` were started once for every mutant, directly, each under `perl -e 'alarm shift; exec @ARGV' 300`, with the output in a file. With no switch on, the build passed 48 and 64 tests before each of the four batches, and the fuzz found no difference with it before three of them. 82 mutants are in `secret_text.rs` and 53 in `secrets.rs`. The first batch of 111 goes through the statements of the specification one by one; the later three were chosen from what other readers of env files do (escapes in single quotes, `;` comments, a colon as the separator, expansion of `$NAME`, a tilde, a comment after a value without a blank).

| Outcome | Mutants |
| --- | --- |
| Caught by the unit tests, and by the frozen tests too | 116 |
| Caught by the frozen tests only | 12 |
| Caught by the unit tests only | 0 |
| Caught only by a time limit | 0 by the alarm of 300 s; see S47 below |
| Not caught | 7 |

No run reached its alarm: every exit code was 0 or 101. After every batch `pgrep -fl "config_secrets-|pero_config-"` found nothing.

**The three leak mutants were caught by both suites:** `Debug` of a value shows the value (S42), `Debug` shows the length of the value (S48), the error of a faulty line holds the text of the line after the path (S71, 16 frozen tests fail).

**Caught by the frozen tests only** (finding 6): `fetch` without names reads the own file (S02); `names` reads the file of the parent first (S05); `names` passes over any failure of the file of the parent (S07); `fetch` passes over a failure of the own file (S13); a link is not followed in the look (S21); only a folder is refused by its kind (S23); only the bits of the group are refused (S26); only the read bits are refused (S27); the content is looked at before the mode (S31); the file is opened before the look (S47); the mode is that of the link (S60); `fetch` passes over a file of the parent that is not there (S65).

**A time limit inside a test.** S47 fails only through the watchdog of 60 s of the frozen case 24, which ends the test as a failure, as the case says it should; S22 (the kind is not looked at) and S23 fail assertions as well and also run into that watchdog. The thread that is held in the open ends with the test process; no process was left.

**Not caught by any test, by what each would let through:**

| Mutant | What it lets through | Statement | Finding |
| --- | --- | --- | --- |
| T81 | `A='made\'up'` is accepted with the value `made'up`; `A='made-up\'` is refused | E8 | 1 (P2) |
| T82 | `A='a\\b'` gives `a\b` without a word | E8, D10 | 1 (P2) |
| S64 | `names` of a child succeeds when the file of the parent is not there | D6, P3 | 2 (P2) |
| T21 | `export<TAB>A=x` is refused as `NotAName` | E3 | 5 (P3) |
| S29 | `OpenToOthers` reports `0o640` for a file of the mode `0o4640` | F2 step 3 | 5 (P3) |
| S66 | A file of the mode `0o4600`, `0o2600` or `0o1600` is refused | F2 step 3 | 5 (P3) |
| S35 | The read has no bound: a file of any size is held in memory before it is refused | F2 step 4, lightness budget | none: only the use of memory shows it, case 72 covers it by reading, and the probe with 8 GiB covers the committed code |

## Runs

All on the committed code, each with a time limit and its output in a file under `target/cr1-132/`.

| Run | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0, “all checks passed”; 1 570 tests passed, 0 failed, 0 ignored, in 45 result lines. Case 29 printed no line about skipping itself |
| `cargo test -p pero-config --locked` | 48 passed, 0 failed; again 48 after the sources were put back |
| `cargo test -p pero-acceptance --locked --test config_secrets` | 64 passed, 0 failed; again 64 after the sources were put back |
| `cargo test -p pero-acceptance --locked --test config_main --test config_spaces` | 62 and 72 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning. It really compiled the crate: I first ran `cargo clean -p pero-config -p pero-acceptance --target x86_64-unknown-linux-gnu` (6 123 files removed), and the lint then printed `Checking pero-config` and `Checking pero-acceptance` |
| `cargo tree -p pero-config -e normal` | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`; none of `log`, `tokio`, `pero-platform`, `clap` |

The developer's numbers (1 570, 48, 64, 62 and 72) are confirmed.

## Linux

Nothing of this task has run on Linux; the first real run is the check on GitHub. What I did: the lint for the Linux target compiled the crate and every test of it, and I read each frozen test for what could differ on `ubuntu-latest`, where the job runs `scripts/check.sh` as the user `runner`, outside a container.

- The kind and the mode are taken before any open, so a folder, a link to `/dev/null`, a Unix socket and a named pipe never reach `open` on either system, and what `open` gives for each of them there plays no part.
- The kinds that the tests compare are `NotFound` and `PermissionDenied`, which are the same on both systems; case 26, a path through a regular file, compares no kind.
- Case 29 (the modes `0o000` and `0o200`) needs a user that is not the user id 0: `runner` is such a user, and as the user id 0 the case ends without a check. In a job that ran as the user id 0 the refusal of an unreadable file would be tested nowhere.
- `mkfifo` exists there, the temporary folder lies on a volume that keeps modes, the paths of the sockets are short, and the tests set every mode they need, so the mode mask plays no part.

I see no frozen test and no unit test that is likely to fail there and rate the risk as low. Not covered by any run on any system: the user id 0, and a volume that ignores modes, on which every secrets file is refused or accepted whatever its mode (design review 1, finding 4).

## Left behind

- No source file and no test is changed: after each batch the two files were put back with `git checkout --`, `git status --porcelain` was empty before this file was written, and the build output matches the committed code again.
- No process: `pgrep -fl "config_secrets-|pero_config-"` found nothing after the last run. I sent no signal.
- I ran no `rm` and wrote no deletion. The probes and the fuzz worked in folders of `tempfile`, which remove themselves as those of the crate's own tests do; inside them the probes renamed files, made one named pipe with `mkfifo` and one sparse file of 8 GiB.
- `cargo clean -p pero-config -p pero-acceptance --target x86_64-unknown-linux-gnu` removed build output only.
- Scratch, all below `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/cr1-132/`, left in place:
  - Logs of the runs: `check.log`, `unit.log`, `unit-after.log`, `acc-secrets.log`, `acc-secrets-after.log`, `acc-frozen.log`, `clippy-linux-clean.log`, `clippy-linux.log`, `tree.log`.
  - The fuzz and the probes: `fuzz_text_module.rs`, `probe_secrets_module.rs`, `fuzz-build.json`, `fuzz-build.log`, `fuzz-binary.txt`, `fuzz-text.log`, `probe-bytes.log`, `probe-window.log`.
  - The mutation pass: `mut_secret_text_head.rs`, `mut_secrets_head.rs`, `instrument.py`, `patch4.py`, `run_mutants.sh`, `mutants.txt`, `mutants1.txt`, `mutants2.txt`, `mutants3.txt`, `mutants4.txt`, `mut-build-unit.json`, `mut-build-unit.log`, `mut-build-acc.json`, `mut-build-acc.log`, `mut-unit-binary.txt`, `mut-acc-binary.txt`, and the folder `mut/` with 294 files: two logs for each of the 135 mutants (`<id>.unit.log`, `<id>.acc.log`), the baselines `BASE*.log`, the fuzz logs of T21, T76, T81 and T82, `driver*.log` and `summary*.txt`.
- `tasks/132-config-secrets/code-review-1-wip.md`, which held the state of this review during the pause, is removed with `git rm` in the commit that adds this file.
