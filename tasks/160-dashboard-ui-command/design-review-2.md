Verdict: approved

# 160-dashboard-ui-command: design review 2

Reviewed: `spec.md`, `test-cases.md`, `notes.md` (“Design 2”) and the section `160-dashboard-ui-command` of `docs/open-questions.md` at 7f5cf78, which is one commit on review 1 (d4c1b4e). Iteration 2 of at most 3.

Both blocking findings of review 1 are closed. All sixteen minor findings were taken. The revision brings no finding above P3: eight new minor findings are in section 2, for the backlog, and none blocks. Nothing is open at P0, P1 or P2.

Names: “finding 1” and “finding 2” are the blocking findings of review 1, “minor 1” to “minor 16” its minor findings, and “minor 17” to “minor 24” the new ones of this review. F1, P1, M1 and the like are statements of the specification.

What this approval does not rest on, because it could not be run here: anything on Linux, Bun and Vite, a browser, `scripts/check.sh`. Section 8 lists what was run and what was not.

## 1. The findings of review 1

### Finding 1 (P2), two acceptance cases fail by intent: closed

The four closing points of review 1, each against the files:

1. No case is expected to fail where E5 says that the workspace builds. The second point of the old section 9 is gone, and “Outside the check” says the new rule. A18 is withdrawn in section 13 and in `docs/open-questions.md`. “Safety and waiting” says the rule. Case 85 now expects the whole target `dashboard_ui` to pass before the first dashboard build. E5 is byte-identical (section 3.1).
2. Case 19 states one thing for both states: `pages_built()` equals “`pages/dist/index.html` is a regular file when the test runs”, and `page_files()` is the files of `dist` or the one entry with the bytes of `pages/not-built.html`. The order, the limits and the content types hold in both.
3. Case 20 holds in both states that every `src` and `href` value is relative and served. “At least one value, and one ends with `.js`” holds when `pages_built()` is true; otherwise there is no value and the page holds the sentence of E8.
4. The built state is demanded in one place: one line of `scripts/check.sh`, given byte for byte in section 9 with its place, as SC1 to SC3, with case 86. Section 9 lists the script for that one line.

I went through every acceptance case for one that still needs the built pages: none does. Cases 12, 21, 22 and 24 hold for the one page of E5 as for the built ones.

### Finding 2 (P2), the refusal text: closed

`KEY_TEXT` is the wording of review 1, character for character (compared with `grep -F`; it stands once in section 5.2 and once in the example of section 7). The fourth row of “What the key protects” follows it. It is one line of ASCII, and G6 makes it one answer for every failure of the key check.

### The minor findings (P3): all closed

| Minor | Ruling | Where |
| --- | --- | --- |
| 1. No word in the terminal when the spent link is asked for again | Closed. A `warn` record, the first time only, with the port and no key; the `info` record says that the link opens once | 5.3, G5; cases 47, 71, 92 |
| 2. The link key never expires | Closed as a finding. It is now a stated rule (K4), said in the `info` record and in the table of section 3, and a question for the person (A3). My leaning is in section 4 | K4, A3 |
| 3. Two limits missing from “What the key protects” | Closed. Two rows, and the help text of `--port` | Section 3, 5.1 |
| 4. No case sends a WebSocket handshake | Closed. N6 and case 48 | N6; case 48 |
| 5. The content types have gaps | Closed. The eight extensions are in the table and in case 65 | 5.4; case 65 |
| 6. Unit case 60 races for a port | Closed. The port 0, and the port read from the refused line. C3 now says that the line is handed over with one `write_all`, which the case needs | C3; case 60 |
| 7. Case 82 expects that `ui/dist` does not exist | Closed. The clause is gone | Case 82 |
| 8. E4 asks for a line on standard error | Closed. `cargo::error=`, tried by the designer; I read the logs. It opened minor 17 | E4; case 68 |
| 9. L3 says “pays nothing” | Closed | L3, D17 |
| 10. Two log statements without a case | Closed | Cases 47, 92 |
| 11. F7 has a unit case only | Closed. Acceptance case 49 | Case 49 |
| 12. Case 41 leans on a Linux number that nobody measured | Closed as a finding. The case names the one fact it rests on and cannot pass where it does not hold. The fact stays unverified on Linux until the first run there (case 87, section 3.5) | Cases 41, 87 |
| 13. D5 says “one fixed text” | Closed. One text per check, one answer for every failure of the key check | D5, A4, G6 |
| 14. A forward has no time limit | Closed. A note for 161 | Section 12 |
| 15. `MAX_HEAD_BYTES` and cookies | Closed. A note for 161 and a row of the table | Sections 3 and 12 |
| 16. What case 91 accepts as a comparison | Closed. `Keys` has no `PartialEq`; K3 and case 91 name the form | 5.1, K3; case 91 |

## 2. New minor findings (P3, backlog)

None blocks. Each says what would close it.

- **Minor 17. Case 83 forbids `println!` in `build.rs`, and E4 now asks for it** (case 83, unchanged since iteration 1; E1, E4; `CLAUDE.md`, “Output and log”). The `grep` of case 83 runs over `crates/pero-dashboard/build.rs` too and expects no `println!` outside a comment. A build script can speak to Cargo only on its standard output, for the watched paths of E1 and for the line of E4, and E4 now says in so many words that it does so with `println!`. A script that follows E4 fails case 83 by its letter. What closes it: case 83 looks for `println!` in `src` only, and keeps `eprintln!` for both. Until the document says so, this is how I read it, and the main session should hand it to the developer and the code reviewer: a `println!` in `build.rs` that writes a `cargo::` line is what E1 and E4 ask for and is no match of case 83.
- **Minor 18. The new sentence of K4 has no case that moves the clock** (K4, A3, the `info` record of 5.3; case 8). “An unopened link stays valid for as long as `ui` runs” is what the `info` record now promises and what A3 puts before the person, and no case opens the link after time has passed: case 8 does not move the clock, and case 40 moves it for a request that carries the session key. What closes it: one step at the end of case 40, after the day on the clock: `get("/<K>")` is 303. An expiry cannot come in by accident, and case 91 reads every use of a key, so this is minor.
- **Minor 19. Cases 80, 81 and 86 compare with `main` by two dots, and case 86 finds the line by its number** (cases 80, 81, 86; `CLAUDE.md`, “Push once per task”: the code reviewer reviews the local diff between main and the task branch). When main has moved since the branch was cut, `git diff main` also shows, turned round, what other tasks merged, and “only the files of section 9” is then false for a reason that is not this task's. `git diff main...HEAD` shows the task's own changes; case 54 of 156 has that form. And a change of the script on main before this task is merged moves “line 23”. The statement is “directly below `(cd "$ui" && bun run check)`”; the third command can find the line by its text. What closes it: three dots in the three cases, and in case 86 `grep -n` for the start of the line in place of `sed -n '23p'`.
- **Minor 20. The line shows that the page is there, not that this run wrote it** (SC1; case 82). In a worktree where an earlier build left `pages/dist`, a later change that makes Vite write elsewhere stays green locally and turns red only on GitHub, where every checkout is new. Nothing to change in the line. Case 82 can carry the proof: Vite empties the folder and writes every file anew, so after a run of the check no file of `pages/dist` is older than the start of that run. What closes it: case 82 says so, for example with a marker file made under `target/` before the run and `find crates/pero-dashboard/pages/dist -type f ! -newer <marker>`, which prints nothing. For the developer: never make `pages/dist` by hand in the worktree; the unit cases 66 to 68 use folders of their own.
- **Minor 21. The note for 301 in section 12 brings finding 1 back** (section 12, “For 301-failure-and-budget-tests”; section 9, “Outside the check”). A test that “runs against a binary that holds the built pages, and asserts that it does” fails in every checkout in which the dashboard was not built, by intent. What closes it: the note says what section 9 says for this task. The test measures the binary that it finds; what it says about the pages (their bytes are not resident) it asserts when `pages_built()` is true, and line 23 of the check makes that the state of every check run. The same holds for a test of 162 or of 300 that looks at a page.
- **Minor 22. Case 49 does not say when it looks for the `warn` record** (case 49; F7, 5.3). F7 does not order the record and the answer, so a test that looks at `logs` the moment it has the answer of (a) can be early. What closes it: the case says “`wait_for` a record …”, or looks after the stop as case 47 does. The acceptance test author can write it that way without a change of the specification: the conventions allow `wait_for` for something that must happen.
- **Minor 23. F7 says which statuses `hyper` hands on and leaves 100 to 199 unsaid** (F7, F8). By my reading the client of `hyper` takes them as interim answers and goes on waiting for the final one, so such an answer ends in F8 when the daemon closes, or waits as T3 allows. Not run. What closes it: one clause in F7. The daemon of this project never sends one.
- **Minor 24. `KEY_TEXT` alarms a reader whose link was only damaged** (5.2, G6; the wording is mine, from review 1). A link that the terminal or a copy cut short gets the same answer as a link that was taken, as G6 demands, and its second sentence tells that reader that someone reads with their rights. The price is one needless restart, and the terminal tells the two apart: the `warn` record of G5 appears only when the whole link was asked for again. Nothing to change now. If the text is ever opened again: “If you are opening the whole link for the first time”.

## 3. The questions of this launch

### 3.1 The revision itself, and what the notes call byte-identical

`git diff --stat 986b077 d4c1b4e` names only `design-review-1.md`, so the commit 7f5cf78 is the whole revision: `spec.md`, `test-cases.md`, `notes.md` and the section of this task in `docs/open-questions.md`. `scripts/check.sh` and the workflow files are untouched.

I compared the two iterations with a script of my own (`target/dr2-160/compare.py`, read-only), which cuts both files into entries and compares them as bytes. Its result agrees with the lists of the notes in every entry:

- `spec.md`: of the statements, decisions and assumptions 96 are identical, 20 changed (A1, A2, A3, A4, A5, A13, A17, A18, C3, D1, D5, D6, D17, E2, E4, F7, G5, K3, K4, L3), 5 are new (G6, N6, SC1, SC2, SC3) and none is gone. E5, E9, HU1 to HU10 and G1 to G4 are identical.
- `test-cases.md`: 58 rows identical, 15 changed (2, 6, 8, 19, 20, 41, 47, 60, 63, 65, 68, 82, 85, 91, 92), 5 new (48, 49, 71, 86, 87), 1 gone (64). The counts are right: 49 A, 11 U, 8 C, 8 R, 2 I.
- Every statement has a coverage row, every case that a row names exists, and the statements column of every case agrees with its coverage row.
- The sections that the notes call unchanged have no hunk in the diff. The diff of `docs/open-questions.md` begins at the heading of this task.

The new and the changed statements, read for faults:

- G6 is right to leave out `HEAD` and to speak of one HTTP version; cases 6 and 8 between them send all five kinds of failure that G6 names, and `HttpAnswer` keeps the headers in their order, so “the same headers in the same order” can be asserted.
- G5 with its record: only a holder of the link key can cause the record, it is written once, and it holds the port and no key (L4). Case 47 looks for it after both servers have stopped, so nothing races.
- N6 and case 48 agree with my probe of review 1: a handshake is a plain `GET` for `hyper`, and `tcp_request` adds no `Connection` header of its own (HU9).
- F7, F8 and case 49: I read `crates/pero-api/src/client.rs`: every error of the exchange becomes `ClientError::Transport`, whose text is the one that case 49 (c) expects. Minors 22 and 23.
- K3: “the lengths first” and “no early return” do not contradict each other: the length of a key is no secret.
- E2 and E4: section 3.2.
- C3, K4, L3, D5, D6, D17, the texts of 5.2 and 5.3, the rows of 5.4 and of the table in section 3: no fault. Minor 18 for K4.
- A check of the unchanged cases against the changed statements found one conflict: case 83 (minor 17). I found no other.

The attribution in `docs/open-questions.md` is right: review 1 did weigh the stricter rule for a second request of the link and would not take it, and it did agree with the reading of “Tests do not use the network”.

### 3.2 The line of `scripts/check.sh`

**Against the script as it is on this branch.** Line 4 is `set -euo pipefail`, line 6 moves to the root of the repository, line 22 is `(cd "$ui" && bun run check)` in a subshell, so the folder of the script itself does not change, and line 23 is empty. The line takes the place of line 23 above that empty line, as section 9 says. A `test` on the left of `||` does not end a script under `set -e`, and `exit 1` inside the braces ends the script itself. The line is the same bytes in `spec.md` and in `docs/open-questions.md`, and is ASCII.

**Run** (`target/dr2-160/line_probe.py`): the line under `set -euo pipefail`, followed by an `echo` that stands for the cargo steps, in folders of a temporary folder that removed itself.

| State of `crates/pero-dashboard/pages/dist/index.html` | Result |
| --- | --- |
| No `pages/dist` | The message of SC1 on standard error, exit 1, the `echo` not reached, nothing created |
| A regular file | Goes on |
| A symbolic link to a file | Goes on |
| A symbolic link to nothing | The message, exit 1 |
| A folder | The message, exit 1 |
| `dist` itself a symbolic link to a folder that holds the page | Goes on |

The third command of case 86, against a copy of the script with the line as line 23: `bash -n` accepts the copy; the command prints the message and `exit 1` under `bash` and under `zsh`, and leaves `target` empty.

**Does it hold in a new worktree after `bun run check`?** By reasoning, yes; nobody has run it. Vite resolves `build.outDir` against the root of the project, which is the folder in which `vite build` runs, `crates/pero-dashboard/ui`; `../pages/dist` is then `crates/pero-dashboard/pages/dist`, and the `index.html` of the project is written at the top of the output folder. For an output folder outside the root Vite does not empty it and warns unless `emptyOutDir` is set, which E9 sets. `base: "./"` is the setting that Vite documents for relative addresses. `pages/` exists in every checkout, because `not-built.html` is tracked. Biome looks at the folder `ui` only, so the new folder is outside it; `tsc` includes `vite.config.ts`, and the three settings are typed options; the formatter of the project is set to spaces, as the block of section 5.4 is written. The project has no `public` folder, and its `index.html` names one script, so the built page will hold one `src="./assets/….js"`, which is what case 20 expects. This is my knowledge of Vite, not a run: the first run of the check in development is the first proof.

**If Vite writes elsewhere.** The check then stops at line 23 with its message. That is a departure to report, and nothing is bent around it:

- The developer does not change the path of the line, does not point `build.rs` at another folder, and adds no copy step to the script or to `package.json` (E9: nothing else of the UI project changes).
- Another folder is a change of the specification: E2, E9, SC1 and the frozen case 19 name it. The developer writes into `notes.md` what Vite wrote and where, with the output of the build, and reports the task as blocked on the design.
- If the same folder is reached only by another form of the setting, an absolute path built from the folder of the config file for example, every statement but the code block of section 5.4 still holds. That is a departure for `notes.md` and for the code reviewer to rule on; the line, the folder and the cases stay as they are.

**Would a case then assert on the placeholder without saying so?** Inside the check none runs: line 23 stops the script before the first cargo step. Outside the check `cargo test` passes for the page of E5. That is the designed state of every new worktree, and it is not a silent pass in the sense of the rule, because cases 19, 20 and 47 each assert what the specification says of that state. But a green `cargo test` proves nothing about the built pages, and a developer must not read it so. The proof is a green `scripts/check.sh` (case 98) with cases 82 and 86. One state is left open: an old `pages/dist` (minor 20).

**E2 and E4: can a check be green with the placeholder embedded?** I found no way.

- E2 is now what `test -f` says: a regular file, or a link to one. The table above shows `test -f` in each state. So where the line passes, E2 says “built”, and the page of E5 is not embedded.
- A link at `dist/index.html`: the line passes, E2 says built, E4 refuses the link, the build fails, the check is red. Unit case 68 has the case. Before the change this was the hole: the line passed and the build embedded the page of E5.
- A link to nothing, or a folder, at that path: the line fails, and E2 says “not built”. They agree.
- A page that cannot be read: `test -f` passes, E2 says built, and E4 fails the build with the path and the error of the system.
- `dist` itself a link to a folder: the line passes and E2 says built. What is embedded is then the built pages of that folder, not the placeholder.
- A build script that Cargo did not run again after the pages appeared: case 19 fails, because `pages_built()` is false while the page is there.

### 3.3 Where the built state is proven

A case that asserts the state it finds proves neither state by itself. The built state is proven by two things together:

1. Line 23 (SC1, held by case 86): in every run of the check, `pages/dist/index.html` exists before the first cargo step.
2. Case 19: `pages_built()` equals what the folder says when the test runs, and the table equals the folder, file for file and byte for byte. With point 1 that is: `pages_built()` is true, and what is embedded is what Vite wrote.

Cases 20 and 47 then assert what holds for built pages only: the page names a script, and no `ui` logs the record of the unbuilt pages. Cases 82 and 98 are the code reviewer's and the integration tester's view of the same run.

After a green `scripts/check.sh` no frozen case can be looking at the placeholder. For that the page would have to exist while `pages_built()` is false, and case 19 fails on exactly that.

The chain rests on the line staying in the script. Case 86 is read once, for this task; afterwards the line is guarded by the review of whoever changes the check command, as every line of the script is.

### 3.4 The three 403 texts

Three texts stay. One text for all is not needed, and I give it no level. Each attacker of review 1 again:

- Another user of the machine, on a connection of their own. They choose their `Host` and `Origin`, so `HOST_TEXT` and `ORIGIN_TEXT` tell them which of their own two headers was refused, and they pass both checks at will by sending `Host: 127.0.0.1` and no `Origin`. What they meet then is the key check, where G6 gives one answer. One text for all would hide nothing from them.
- A page of another site: a plain request, a form post, an image or script tag, a WebSocket attempt. It reads no status, no header and no body of the answer, because no answer has a CORS header (H2); from a tag it sees “loaded” or “failed”, and every 403 is “failed”, whichever text. By time it learns nothing either: `Host` and `Origin` are decided before a key is compared (D6), and the comparison of a key takes the same time whatever the key (K3).
- A page behind DNS rebinding. It can read the answer, because the answer comes from its own name, and the answer is `HOST_TEXT` whatever the path and whatever the key. It learns that `pero ui` runs on that port. With one text for all it would learn the same, from that text and from the set of headers. The concept asks that the port “serves nothing” without the key, not that it cannot be recognised.
- A reader of the link from the scrollback, the process list or the history. They hold a key, and the texts tell them nothing they lack. A spent link is answered as a wrong address is (case 8).

G6 is enough for the key check: the bytes are the same for every failure, and K3 keeps the time the same. Two things that differ by intent are no oracle. The unspent link with another method is answered with 405 (G5): that tells a requester that their key is the link key, and only a holder of the link key can ask it. The record of G5 is written to the terminal of the user and not to the requester.

If the main session still wants one text, that is taste and no finding. It takes from a person behind a proxy or a forwarded name the one hint why they are refused, and it changes section 5.2 and cases 11, 13, 14, 16, 17, 18 and 48, as the designer says.

### 3.5 Case 2 and case 87

**Case 2, the bounded repeat: acceptable.** The case does not depend on time: nothing is measured and nothing is waited for. It depends on a port that another program can take in the moment between two calls, and the revision made the handling exact. A lost try is recognised by the error of C2 with the port in its text; any other error fails the case; no try can pass without a `ui` that serves on the port it was given; twenty lost tries fail it. Twenty losses in a row are no real event, and what is left is what `CLAUDE.md`, “Tests”, says of a flaky test. I would keep the case: without it nothing shows that `ui` serves on the port that `--port` names. Case 3 shows only that it tries that port.

**Case 87, a reading by the developer who publishes: acceptable**, for these reasons:

- It replaces no automatic case. Each statement that it names has a case of its own (3, 14, 36, 37, 41, 48, 49); the coverage rows list 87 beside them and never alone.
- It cannot be skipped silently. The job `check (ubuntu-latest)` is the required check on main, the publish session has to report its result (`CLAUDE.md`, “Push once per task”), and a red run is a finding. What the case adds is the duty to say in that report that the target `dashboard_ui` ran, and which three expectations were unverified until then.
- It does not depend on time.

Two remarks. The main session should name case 87 when it starts the publish session, so that the report says it. And the price of a wrong expectation is a round after the one push: a number of a frozen case changes only through specification review.

What I can say of the three expectations by reasoning, not run on Linux:

- Case 41. With the default settings of Linux, a connection whose reader reads nothing holds at most its send buffer and its receive buffer, 4 MiB and 6 MiB at their upper limits, and the receive buffer hardly grows while nothing is read. 16 MiB is above the sum. The case fails and does not pass if that is wrong.
- Case 3. A second bind of a port on which a listener of the same address is listening is refused on Linux, also with `SO_REUSEADDR` on both, which is what `std` and Tokio set.
- The cases that rest on `hyper` (14, 36, 37, 48, 49): the parser is the same code on both systems.

### 3.6 The lock file, and frozen cases of other tasks

**No new package: confirmed from the manifests, not by a build.** Every dependency of section 8 is in `[workspace.dependencies]` and is already used by `pero-api`, with the same features or more:

| Section 8 asks | `crates/pero-api/Cargo.toml` has |
| --- | --- |
| `hyper` with `server` | `hyper` with `server` and `client` |
| `tokio` with `rt`, `net`, `macros`, and `sync` if used | `tokio` with `rt`, `net`, `macros`, `sync` |
| `bytes`, `clap`, `http-body-util`, `hyper-util`, `log`, `thiserror`, `pero-contracts` | The same seven, with the features of the workspace |
| `tempfile` for the tests | The same |

`pero-dashboard` is already a member of the workspace and has an entry in `Cargo.lock` without dependencies; each package above stands in the lock file once. So the lock file gains a list of dependencies for `pero-dashboard` and the name `pero-dashboard` in the list of `pero-acceptance`, and nothing else, and no dependency is built with a feature that it does not have today. I did not produce the change: it needs an edit of two manifests, which is not mine to make. Cases 80 and 84 hold it at code review.

**Frozen cases of other tasks that read a manifest**, all read in `tests/acceptance/tests/`:

| Case | What it fixes | Touched by 160? |
| --- | --- | --- |
| 010, `contracts_foundation`, case 75 | The root manifest lists the shared dependencies and the crates | No: the root manifest does not change |
| 010, case 80 | No manifest, the one of `tests/acceptance` included, turns on `full` or `rt-multi-thread` of Tokio | No: section 8 names neither |
| 010, case 81 | No file under `crates/*/src` but those of `pero-platform` holds the text `unsafe_code` or `target_os` | No, as long as the developer keeps both texts out of `crates/pero-dashboard/src`: no `#![forbid(unsafe_code)]`. `build.rs` is not scanned |
| 014, `platform`, cases 74 and 76 | The entries of the root manifest for the platform crate, and the manifest of `pero-platform` | No |
| 013, `contracts_api`, case 90 | `serde_json` in the root manifest | No |

No frozen test reads `Cargo.lock`, and none names `pero-dashboard` but the list of case 75. No target reads the manifest of the acceptance crate but case 80.

Case 54 of 156 is not on this branch; I read it from the branch `task/156-api-stub-apply` with `git show`. It is a command of that task's code reviewer: `git diff --stat main...HEAD` over `Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml`, `tests/acceptance/src` and more prints nothing. With three dots it shows only what the branch of 156 changed, so what 160 changes in those files does not appear in it, whichever of the two is merged first. Under `tests/acceptance` 156 adds only files in `tests/acceptance/tests/api_stub_apply/`, and it changes no manifest and not the lock file, so the two tasks meet in no file of the build; both add a section to `docs/open-questions.md`.

The other way round, 160 leans on the stub that 156 changes: case 30 uses `Stub::new(seed, clock)`, the `Clone` of `Stub` and `snapshot()`. On the branch of 156 all three are as on main, and `Seed` still compares with `==`; 156 only adds to the stub. So case 30 holds whichever task is merged first.

### 3.7 What remains

Nothing that blocks. The eight minor findings of section 2 are for the backlog. Two of them are worth a sentence to the roles of this task without a change of the documents: minor 17 to the developer and the code reviewer, minor 22 to the acceptance test author.

## 4. For the person

None of these holds the task. Each has an assumption in `docs/open-questions.md` that the design is built on.

- A1, A2, A5 and A13: my leanings of review 1 stand. Keep all four.
- A3, new as a question: should a link that nobody opened stop working after a while? My leaning: keep the rule that it does not, for the first version. Such a link ends at its first opening and with the command, and the `info` record now says so in the terminal. A limit would add a number that a frozen test fixes, a third cause behind one refusal text that cannot say which cause it was, and a state in which the command runs and can no longer be opened.
- The line of `scripts/check.sh`: a decision of the main session, to confirm or change. I recommend confirming it. It is one line, it changes no workflow file, and with case 19 it is what makes a check red when the pages were not embedded.
- 162-dashboard-wire-ui: keep it on the board. It is the only way to put a browser in front of the gate before 300.
- One look in a browser once `pero ui` can be started: the list is in `docs/open-questions.md`, “One look in a browser”. Everything in this design that faces a browser is still a reading of standards.
- Two optional lines for `CLAUDE.md`, neither needed for this task: that a test may connect to `127.0.0.1` on a port that the system chose for a listener of the same test, and that the dashboard build writes to `crates/pero-dashboard/pages/dist`.

## 5. For the main session

- The design is approved. The next step is 2a.
- The files of this task under `tests/acceptance/`, for the freeze record: `src/ui.rs` (new), the two lines of `src/lib.rs`, the one line of `Cargo.toml`, and `tests/dashboard_ui/**` (new). `Cargo.lock` is the developer's and is not under `tests/acceptance/`.
- For the acceptance test author: minor 22. The look for the `warn` record in case 49 is written with `wait_for`, or after the stop.
- For the developer and the code reviewer:
  - Minor 17: a `println!` in `build.rs` that writes a `cargo::` line is no match of case 83.
  - If Vite does not write `crates/pero-dashboard/pages/dist/index.html`, the rule of section 3.2 holds: report it, change neither the line nor the folder.
  - `pages/dist` is never made by hand in the worktree (minor 20).
  - The texts `unsafe_code` and `target_os` stay out of `crates/pero-dashboard/src` (case 81 of 010).
  - Where main has moved, cases 80, 81 and 86 are read with `git diff main...HEAD` (minor 19).
- For the publish session: name case 87, so that its report says that the target `dashboard_ui` ran on Linux.
- `CLAUDE.md` needs no change.
- The backlog: minors 17 to 24.

## 6. Notes for 161

Section 12 of the specification stands; it now holds the notes of review 1. Beyond it:

- A test on the Rust side that looks at the pages asserts the state that it finds, as cases 19, 20 and 47 of this task do. What holds only for built pages stands behind `pages_built()`, and a run of the check has them, by line 23. A test that demands the built pages everywhere is finding 1 again. Tests of what the pages do belong to the UI project and run in `bun run check`.
- Cases 19 to 22 are frozen before 161 starts. The built `index.html` must name at least one script by `src="./….js"`, with the value in double quotes as Vite writes it; every `src` and `href` is relative; and none of `nope`, `index.htm`, `api`, `apix`, `runs/1` or `assets` is a file of the pages.
- The row `wasm` of section 5.4 gives the file its type, and the policy of H1 still forbids compiling WebAssembly. A page that needs it needs a change of H1, which is a change of this specification and of frozen cases.
- Every run of the check writes `pages/dist` anew, and `pero-dashboard` with everything that depends on it is compiled once more: about five seconds today, growing with the number of acceptance targets.

## 7. Notes for 162, 300 and 301

- 162 and 300: section 5.7 of the specification. `crates/pero/Cargo.toml` already has `getrandom`; only `pero-dashboard` is new there, and the lock file then changes in the list of `pero`.
- 162: the test of the taken port holds a listener of its own on `127.0.0.1` with a port that the system chose, for as long as it runs, as case 3 does; then nothing races. The test that stops the command reads the port from the printed line.
- 162 and 300: a test of the binary that looks at a page follows the state that it finds (minor 21). That a released binary holds the built pages is said by a test of the release, which runs after the dashboard build, not by a test of the workspace.
- 300: the logger of the binary writes `info` and above to standard error, so the records of section 5.3, the one of a link asked for twice included, appear next to the link. Standard output stays the one line. No option opens a browser (A7).
- 301: the test of the idle memory, in the form of minor 21: it measures the binary that it finds, and asserts that the bytes of the pages are not resident when `pages_built()` is true. Which system it runs on it asks `pero-platform`. On Linux the table of the pages, about 12 KiB at the limit, is private memory of every `pero` process (L3).

## 8. What was run, what was not, and what is left

Run, on this Mac (Darwin 27.3.0), offline, each run under an alarm; no signal was sent, nothing ran as root, no listener was bound and no connection opened, and `pgrep` shows nothing of this review afterwards:

- `target/dr2-160/compare.py`, read-only, for section 3.1. Its output is in `target/dr2-160/compare.log`.
- `target/dr2-160/line_probe.py`, for section 3.2. It starts only `bash` and `zsh`, and everything it creates is inside one temporary folder under `target/dr2-160/`, which removed itself. Its output is in `target/dr2-160/line_probe.log`.
- Reading: the diff of the revision; `scripts/check.sh` and both workflow files; the manifests and `Cargo.lock`; `crates/pero-api/src/client.rs`; the frozen tests of section 3.6; the UI project; the logs and sources of the designer's prototypes under `target/design2-160/`, which I did not run again. From the branch `task/156-api-stub-apply`, with `git show` and without leaving this worktree: its test cases and the public interface of its stub.

Not run, and not counted as passed:

- Anything on Linux: cases 3 and 41 and the cases that rest on `hyper` (section 3.5 is reasoning).
- Bun and Vite: where the build writes, what the built `index.html` holds, the size of the pages (section 3.2 is reasoning).
- Any browser.
- `scripts/check.sh`, and any build or test of the workspace in this iteration.
- The change of the lock file (section 3.6 is a reading of the manifests).
- What `hyper` does with a status from 100 to 199 (minor 23).
- The acceptance cases, which do not exist yet.

This iteration changed no tracked file and no date of one, and built nothing. `git status --short` is empty apart from this file before its commit.

Left under `target/`, which git ignores; it can only be removed with `rm`, so it stays: `target/dr2-160/` with `compare.py`, `compare.log`, `line_probe.py`, `line_probe.log`, the four diffs of the revision (`spec.diff`, `cases.diff`, `notes.diff`, `oq.diff`), `workspace-tests.txt` and `ws-deps.txt`, about 170 KB. `target/dr1-160/` of review 1 is as its section 8 says.
