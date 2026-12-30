# 160-dashboard-ui-command: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the new section `160-dashboard-ui-command` of `docs/open-questions.md`. No product code and no test was written, and no tracked file outside these places was changed. The change of `docs/open-questions.md` only adds lines.

Test cases: 47 A, 11 U, 6 C, 8 R, 2 I. The acceptance target is `dashboard_ui`.

No split. One optional task is named in `spec.md`, section 11: wiring the command into the binary before 300 does.

### What was decided, and why

The reasons are in `spec.md`, section 3. In short:

- The task does not touch `crates/pero`. `ui` is a library function with the shape of `pero_api::cli::run`, and 300 gets the call (section 5.7). So no person can start `pero ui` before 300, unless the optional task is taken.
- Two keys. The link key works once and is answered with a redirect; the session key is the first path segment of every later request. The concept says “one-time key” and “without the key its local port serves nothing”; a key that works once cannot also be the key of every request of a page. The link key works once because a browser that is started with the link shows it in the process list.
- No cookie. A cookie of `127.0.0.1` belongs to every port of that address, so every local server would receive it and could set it.
- `Host` must be `127.0.0.1` or `localhost`, with any port; `Origin` must be absent or `http://` and the `Host`. The port is not compared, so `ssh -L` with another local port works.
- `Referrer-Policy` is `same-origin` and not `no-referrer`. With `no-referrer` the Fetch standard makes a browser write `Origin: null` on a same-origin request whose mode is not `cors`, and the `Origin` check would then refuse the dashboard's own request. This is my reading of the standard; no browser was run.
- Only the read-only commands are forwarded, by `CommandInfo::read_only`, as 013 asked. A new command needs no change here.
- The stop does not drain. The limits and the two time limits are those of 150, with 32 connections.
- `ui` uses the default of `hyper` for a client that closes its sending side: the connection ends and the forward is dropped. The server of 150 does the opposite (`half_close(true)`), because there a command must run to its end. Here a tab that is closed should free its connection.
- The pages are embedded by a build script without a dependency. The Vite output moves to `crates/pero-dashboard/pages/dist`, because the build script needs a folder to watch that always exists and that holds no `node_modules`.
- Without built pages the Rust build still works and embeds one page that says so. Two acceptance cases fail in that state, by intent.

### What was built and run

Everything ran on this Mac (Darwin 27.3.0, Rust 1.101.0), offline. Nothing ran on Linux and nothing as root. Every run had an alarm (`perl -e 'alarm shift; exec @ARGV'`), and `pgrep -fl design1-160` showed no process after each. No signal was sent. Every listener was bound to `127.0.0.1` with the port 0, and every connection went to such a listener of the same run.

Two scratch crates, each with a workspace of its own, under `target/design1-160/`.

`target/design1-160/embed`, a crate without dependencies, with a build script that lists a folder and generates `include_bytes!` lines:

- With `cargo::rerun-if-changed=pages`, where `pages` always exists: a second build compiled nothing. After `pages/dist/index.html` and two files below `pages/dist/assets` were created, the script ran again and the table had them. Without a change it did not run. A changed nested file and a new nested file each made it run. So watching the parent folder finds the appearance of `dist`.
- With a watched path that does not exist: the script ran and the crate was compiled on each of three builds in a row. That is why the output cannot stay in `ui/dist` and be watched there.
- Size and memory, with one embedded file of 2 097 152 random bytes: the debug binary grew from 642 168 to 2 755 720 bytes; the release binary has 2 611 904 bytes. The resident memory of the process (`ps -o rss=`) without touching the data was 1 744 KB in debug and 1 664 KB in release, against 1 712 to 1 728 KB before the data was embedded. After the process had read every embedded byte it was 3 776 KB and 3 696 KB. So embedded pages cost file size, and memory only where they are served.

`target/design1-160/gate`, with `hyper` 1.13.1 and Tokio as in the lock file of the workspace:

- `hyper` hands these to the service without refusing them: a request with no `Host`, in HTTP/1.1 and in HTTP/1.0; two `Host` headers, both visible; a target in absolute form, with a scheme and an authority; `OPTIONS *`; `CONNECT` with an authority and an empty path; paths with `//`, `%2e%2e` and `..`, with nothing decoded and nothing normalised. A fragment is dropped by the parser. So the gate must make every one of these checks itself, as G1 and G2 say.
- With `keep_alive(false)` every answer to an HTTP/1.1 request has `connection: close` and a second request on the connection is not served; an answer to an HTTP/1.0 request has no `connection` header. An answer to `HEAD` keeps its `content-length` and has no body. Bytes that are no HTTP get `400 Bad Request` with an empty body.
- The order host, origin, key and the entry behaved as the specification says: `GET /<K>` gave 303 with `location: /<S>/` and `content-length: 0`, a second `GET /<K>` gave 403, `/<S>` without the slash gave 403, and `/<S>/?x=1` gave 404. After the listener was dropped a connection was refused.
- `src/bin/drop.rs`: with the default of `hyper`, a client that closes the connection, or only its sending side, before the answer makes `hyper` end the connection and drop the future of the request. With `half_close(true)` the future was not dropped: that run ended by its own check with the exit code 101 and the text “timed out: the first request is dropped”, which was the result looked for and no fault.
- `src/bin/bind.rs`: a second bind of `127.0.0.1:<port>` while a listener of the same process holds the port fails with the kind `AddrInUse` (case 3); after the holder is dropped the bind works (cases 2, 60). A writer on a loopback connection whose peer never reads got 637 988 bytes in before it had to wait.

Also read, not built:

- `sysctl` of this Mac: `net.inet.tcp.autorcvbufmax` and `autosndbufmax` are 4 194 304. With the 637 988 bytes measured above, the answer of 16 MiB of case 41 is far more than a loopback connection takes here.
- `git check-ignore`: `crates/pero-dashboard/pages/dist/**` is ignored by the rule `dist` of `.gitignore`, and `crates/pero-dashboard/pages/not-built.html` is not. So `.gitignore` needs no change.

### What was not run, and what was only worked out by hand

- Linux. The second bind of a held port and the behaviour of `hyper` are expected to be the same there; that was not run. For case 41 the default limits of the TCP buffers on Linux, about 4 MiB to send and 6 MiB to receive, are from memory and were not measured. If a system takes 16 MiB without a reader, the case fails there and does not pass.
- Bun, Vite and the UI build. `node_modules` is absent in this worktree, and nothing was installed or fetched. So the two Vite settings of E9 were not tried, the size of today's pages is an estimate (about 200 KB, React and ReactDOM), and nobody has yet seen that the built `index.html` holds only addresses that start with `./`. Cases 19, 20 and 82 are the first to look.
- A browser. The reading of the Fetch standard about `Origin` and the referrer policy, the content security policy and the redirect were not tried in one. No test of this task uses a browser; 161 is the first task that can.
- `scripts/check.sh`, and any build or test of the workspace itself. The design changes no code.
- The acceptance cases themselves. The harness helper of section 5.5 is specified and not written.

### What the launch named and was not found

“Section 12 of 013 for what 021 added, as far as it is on this branch”: `tasks/013-contracts-api/spec.md` on this branch has no word about a task 021, and no task folder of that number exists here. Nothing was taken up from it. If 021 changes the table of commands, the read-only rule follows it without a change (F3).

### What is left under `target/`

Nothing outside `target/design1-160/` was created. Both folders are ignored by git and are not part of the commit.

- `target/design1-160/embed/`: `Cargo.toml`, `build.rs`, `src/main.rs`, `pages/not-built.html`, `pages/dist/` with four files, one of them `assets/big.bin` of 2 MiB, the logs `build1.log` to `build11.log`, and the build output in its own `target/`.
- `target/design1-160/gate/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/bin/drop.rs`, `src/bin/bind.rs`, the logs `build.log`, `build2.log`, `build3.log` and `run1.log` to `run4.log`, and the build output in its own `target/`.

The build output of each can be cleared with `cargo clean` in its folder, or with `cargo clean` of the worktree. The sources and the logs can only be removed with `rm`, so they stay.

### For the main session

- `scripts/check.sh` and CI need no change (`spec.md`, section 9).
- In a checkout in which the dashboard was never built, `cargo test --workspace` without the script has two failing acceptance cases, 19 and 20, by intent. `scripts/check.sh` is green in every checkout. The worktree of every later task starts in that state.
- Every run of the check rebuilds `pero-dashboard` and what depends on it once, because `vite build` rewrites the pages.
- For the person, from `docs/open-questions.md`: the literal reading of “one-time key” with the session key in the address; that another machine reaches the dashboard only through a forwarded port; that `pero ui` cannot be started from the binary before 300; the limit of 2 MiB and 256 files for the pages; the two cases that fail without built pages.

## Design 2

Design iteration 2 closes the findings of `design-review-1.md` (two P2, sixteen P3) with the decisions that the main session gave for it. Everything above this heading is the note of iteration 1, left as it was written; where the two disagree, this section holds. Three things of iteration 1 no longer hold: “`scripts/check.sh` and CI need no change”, “two acceptance cases fail by intent”, and “no person can start `pero ui` before 300”.

Written: `spec.md`, `test-cases.md`, this section, and the section `160-dashboard-ui-command` of `docs/open-questions.md`. No product code, no test, and no other tracked file: `scripts/check.sh` is specified and not edited. `git status --short` before the commit showed these four files and nothing else.

Test cases: 49 A, 11 U, 8 C, 8 R, 2 I. The acceptance target is `dashboard_ui`. No split.

### The two blocking findings

**Finding 1, two acceptance cases fail by intent.** Closed in the way the reviewer preferred and the main session decided. The four closing points of the review:

1. No case is expected to fail in a checkout in which the workspace builds. The second point of the old section 9 is gone; “Safety and waiting” says the new rule; A18 is withdrawn in the specification and in `docs/open-questions.md`; case 85 now says that the whole acceptance target passes before the first dashboard build. E5 is byte-identical.
2. Case 19 asserts the state that it finds: `pages_built()` equals “`pages/dist/index.html` is a regular file”, and `page_files()` is the files of `dist` or the one entry with the bytes of `pages/not-built.html`. The order, the limits and the content types hold in both states. So E5 and P6 have acceptance cases (19, 20, 21, 47).
3. Case 20 asserts for both states that every `src` and `href` value is relative and served; “at least one value, and one ends with `.js`” holds when the pages are built; without them there is no value and the page holds the sentence of E8.
4. The built state is demanded by one line of `scripts/check.sh`. `spec.md`, section 9, gives its text, its place (the new line 23, directly below `(cd "$ui" && bun run check)`) and its message, as statements SC1 to SC3; the developer commits it, and case 86 holds it (the diff of the script is that one line, no workflow file changed, and the line run by hand in a folder where its path names nothing prints the message and ends with 1). Both workflows run the script, so no workflow file changes.

One thing beyond the review belongs to this finding. `test -f` follows a symbolic link, and E2 of iteration 1 did not. With `dist/index.html` as a link to a file, the line would have passed while the build embedded the page of E5, and every case would have passed for the unbuilt state: a green check without the pages. E2 now counts such a link as built, as `test -f` does, and E4 then refuses it and fails the build. Unit case 68 has the case. Vite writes no links; the hole was closed because it cost one clause.

**Finding 2, the refusal text.** `KEY_TEXT` is the reviewer's wording, taken as it stands: a link opens once; who opens it for the first time was beaten to it and is read with their rights; stop the running `pero ui`, without a condition. The example of section 7 and the fourth row of “What the key protects” follow. It stays one fixed line of ASCII for every failure of the key check.

The main session asked to “keep the rule that the 403 texts tell an attacker nothing about which check failed” and pointed to minor 13. I read that with the review, which says that there are three texts, one per check, and that this is harmless. So there are still three: `HOST_TEXT`, `ORIGIN_TEXT`, `KEY_TEXT`. What is kept, and is now a statement of its own (G6, cases 6 and 8), is that every failure of the key check is one and the same answer, so that nothing about a key can be learnt; `Host` and `Origin` are decided before a key is compared (D6), and their texts say only which header of the requester's own was refused. If the main session meant one text for all three checks, that is a change of section 5.2 and of cases 11, 13, 14, 16, 17, 18 and 48, and it would take from a person behind a proxy the one hint why they are refused. I did not make it.

### The sixteen minor findings

All sixteen were taken; none is left.

| Minor | What was done | Where |
| --- | --- | --- |
| 1. The terminal says nothing when the spent link is asked for again | A `warn` record, the first time only, with the port and no key. The `info` record says that the link opens once | 5.3, G5; cases 47, 71, 92 |
| 2. The link key never expires | Settled as the simplest rule: an unopened link does not expire, and `ui` reads no clock for a key. It is said in K4, in the `info` record, in a row of “What the key protects”, and it is a question for the person with the other choice and its price | K4, A3, 5.3; `docs/open-questions.md`, A3 |
| 3. Two limits missing from “What the key protects” | Two rows: an earlier program on a fixed port, and a program on `[::1]` under `localhost`. The help text of `--port` says that the port 0 is safer | Section 3, 5.1 |
| 4. No case sends a WebSocket handshake | Statement N6 and acceptance case 48: a foreign `Origin`, the own origin on an API path, a page, and no key; no answer is 101 | N6; case 48 |
| 5. The content types have gaps | Eight extensions added: `jpg`, `jpeg`, `gif`, `webp`, `woff`, `ttf`, `wasm`, `webmanifest` | 5.4; case 65 |
| 6. Unit case 60 races for a port | Rewritten with the port 0 and two writers that keep what they are handed; the port is read from the kept line. C3 now says that the line is handed over with one `write_all`, which is what lets the case read it. See below for case 2 | C3; case 60 |
| 7. Case 82 expects that `ui/dist` does not exist | The clause is dropped, and the case says why the folder says nothing | Case 82 |
| 8. E4 asks for a line on standard error | The build script prints `cargo::error=the dashboard pages cannot be embedded: <reason>` on its standard output and ends; Cargo reports the line and fails the build. Tried, see below | E4; case 68 |
| 9. L3 says “pays nothing” | “Nothing beyond the table of the pages”, about 12 KiB at the limit of 256 entries, in every `pero` process | L3, D17 |
| 10. Two log statements without a case | Case 47 asserts the record of the unbuilt pages exactly when `pages_built()` is false; case 92 reads the clause of M3 | Cases 47, 92 |
| 11. F7 has a unit case only | Acceptance case 49 replaces unit case 64, with the statuses 642 and 999, and 1000 as an answer that `hyper` does not read (F8). Tried, see below | F7, 5.2; case 49 |
| 12. Case 41 leans on a number that nobody measured on Linux | The size stays. The case names the one fact it rests on, says that it was measured on macOS and not on Linux, and that the expectation is unverified until case 87, the first run of the check on Linux, proves it. It cannot pass where the fact does not hold | Cases 41, 87 |
| 13. D5 says “one fixed text” | D5 and A4 say one text per check, and one answer for every failure of the key check | D5, A4, G6 |
| 14. A forward has no time limit | Nothing changes here, as the review says. A note for 161: give up on a request that the page no longer needs | Section 12 |
| 15. `MAX_HEAD_BYTES` and cookies | A note for 161 and a row of “What the key protects” | Sections 3 and 12 |
| 16. What case 91 accepts as a comparison | `Keys` no longer derives `PartialEq`. K3 and case 91 name the form: the lengths first, then one pass over all bytes that collects their differences, no `==`, no early return | 5.1, K3; case 91 |

The three that the main session asked to settle, in one line each. Minor 2: an unopened link does not expire; it is an assumption and a question for the person. Minor 6: no case depends on winning a port. Minor 8: `cargo::error=`, printed with `println!`, which the lints accept in a build script.

On “no case may race”: case 60 has no race any more. Case 2 is the one case that needs a port that is both named and free, and it keeps its bounded repeat, which the review accepted (section 3.6 of the review). A try that lost its port is seen as such, by the bind error of C2 with the port in its text, and is repeated with a new port; no try can pass without a `ui` that serves on the port it was given, and the case fails only after twenty losses in a row. If no repeat at all is wanted, case 2 can be struck through specification review: that `ui` binds the port it is given is then held by case 3, which fails unless exactly the held port is tried, by case 1 for the printed port, and by the reading of case 90.

The notes of the review for 161, 300, 301 and the contracts owner (its sections 6 and 7) are in `spec.md`, section 12. Section 5.7 is now “What 162 and 300 call”, and 162-dashboard-wire-ui is named in sections 1, 11 and 12 and in A17.

### What changed beyond what a finding named

- G6 is a new statement. The answer with `KEY_TEXT` is the same for requests of one HTTP version that are not `HEAD`; the answer to `HEAD` has no body (H3), so “every request, byte for byte” would have been false.
- F7 now says which statuses can reach it: `hyper` hands on 600 to 999, and an answer whose status line it does not read is an error of F8.
- Case 8 also compares the refusal of the spent link with the refusal of an address without a key. Case 63 names section 5.3 among its statements. The coverage table was brought in line with the cases by a script (below).
- Case 87 is new: the developer who publishes the task reads the first Linux run and names what was unverified until then.

### What was built and run in iteration 2

Everything ran on this Mac (Darwin, Rust 1.101.0 from `rust-toolchain.toml`), offline, each run under `perl -e 'alarm shift; exec @ARGV'`. No signal was sent, nothing ran as root, and `pgrep -fl design2-160` showed no process at the end. The one listener was bound to `127.0.0.1` with the port 0 and spoke only with a client of the same run.

- `target/design2-160/err`, a crate without dependencies and with the lints of the workspace. A build script that prints `cargo::error=the dashboard pages cannot be embedded: dist/link.js is neither a file nor a folder` and ends with success: `cargo build` ended with 101 and the two lines `error: err-proto@0.0.0: the dashboard pages cannot be embedded: dist/link.js is neither a file nor a folder` and `error: build script logged errors`. Two such lines are both shown. The other way, a line through `writeln!(std::io::stderr())` and a failing exit code, gives Cargo's long report with the line below `--- stderr`. `cargo clippy --all-targets` with `print_stdout`, `print_stderr`, `unwrap_used`, `expect_used` and `panic` at `deny` passed with `println!` in the build script. That `eprintln!` and `unwrap` are refused there is the reviewer's probe; I did not run it again.
- `target/design2-160/status`, the client side of `hyper` 1.13.1 used as `Client::post` uses it, against a listener that writes one answer: the statuses 200, 599, 600, 642 and 999 came back with their body; `HTTP/1.1 1000 X` and `HTTP/1.1 099 X` gave the error `invalid HTTP status-code parsed`. In `crates/pero-api/src/client.rs` such an error becomes `ClientError::Transport`, whose text is the one that case 49 (c) expects.
- The line of `scripts/check.sh`. By hand, in a folder where its path names nothing: the message on standard error and the exit code 1, nothing created. Under `set -euo pipefail` with a file that exists the script went on. And the third command of case 86 as it is written, against a scratch copy of the script with the line as line 23 (`target/design2-160/line/`): it printed the message and `exit 1`, and `bash -n` accepts the copy. The real script was not touched and not run.
- `target/design2-160/check_cases.py`, read-only: 86 statements are defined, none twice; every table row has its columns; the counts are 49 A, 11 U, 8 C, 8 R, 2 I; every statement that a case names has that case in its coverage row and the other way round, except that the row of HU1 to HU10 is words; every statement has a coverage row; the case numbers that `spec.md` names exist.

Not run, in either iteration, and not counted as passed: anything on Linux; Bun, Vite and the UI build (`node_modules` is absent, nothing was installed or fetched); any browser; `scripts/check.sh`; any build or test of the workspace; the acceptance cases, which do not exist yet. Case 87 names what the first Linux run proves.

### What is changed and what is byte-identical to 986b077

`git diff --stat 986b077` over the four files: `spec.md` 679 to 738 lines, `test-cases.md` 265 to 280, `docs/open-questions.md` changed only from line 677 on (the section of this task; the script that edited it asserts that every line above the heading is as it was), and `notes.md` only added to.

The comparison was made with `python3 target/design2-160/compare.py`, which reads the two files and `git show 986b077:<file>`, cuts them at their headings and at the entries that start with an id, and compares the pieces as bytes. Its result, shortened as the line below the block says; the unshortened output is in `target/design2-160/compare.log`:

```
== spec.md ==
blocks by heading
  identical (15): 2. What exists; 4. The request in one picture; 5. Interface (its first lines); 5.5 The helper of the acceptance harness; 5.6 The exit of the command; 6. Behaviour (its first lines); The body of a request; Pages; The headers of an answer; Requests that are not HTTP; Time; Errors of accept; The stop; 8. Dependencies; 10. Size
  changed (20): the title block; 1. Scope; 3. Decisions; What the key protects, and what it does not; 5.1; 5.2; 5.3; 5.4; The command; The keys; The gate; Forwarding; Connections; Lightness and the log; The embedding; 7. Examples; 9. Files this task may touch; 11. Split; 12. Notes for other tasks; 13. Assumptions
  new (4): 5.7 What 162 and 300 call; The line of `scripts/check.sh`; CI; Outside the check
  gone (2): 5.7 What 300 gets; `scripts/check.sh` and CI
decisions
  identical (13): D2, D3, D4, D7, D8, D9, D10, D11, D12, D13, D14, D15, D16
  changed (4): D1, D5, D6, D17
statements
  identical (73): B1, C1, C2, C4, C5, C6, C7, C8, E1, E3, E5, E6, E7, E8, E9, F1, F2, F3, F4, F5, F6, F8, F9, F10, G1, G2, G3, G4, H1, H2, H3, H4, HU1 to HU10, K1, K2, K5, L1, L2, L4, M1, M2, M3, M4, N1, N2, N3, N4, N5, P1 to P6, T1 to T5, X1, X2, Z1, Z2, Z3
  changed (8): C3, E2, E4, F7, G5, K3, K4, L3
  new (5): G6, N6, SC1, SC2, SC3
  gone (0)
assumptions
  identical (10): A6, A7, A8, A9, A10, A11, A12, A14, A15, A16
  changed (8): A1, A2, A3, A4, A5, A13, A17, A18

== test-cases.md ==
blocks by heading
  identical (3): `Host` and `Origin` (A); Forwarding (A); Bytes that are no request (A)
  changed (12): the title block; Safety and waiting; Conventions; Start and the link (A); Without a key (A); The link works once (A); Pages (A); Time and limits (A); The stop, the start and the log (A); Unit tests (U); Commands, reading and the integration (C, R, I); Coverage
  new (1): Added in iteration 2 (A)
cases
  identical (58): 1, 3, 4, 5, 7, 9 to 18, 21 to 40, 42 to 46, 61, 62, 66, 67, 69, 70, 80, 81, 83, 84, 90, 93 to 99
  changed (15): 2, 6, 8, 19, 20, 41, 47, 60, 63, 65, 68, 82, 85, 91, 92
  new (5): 48, 49, 71, 86, 87
  gone (1): 64
```

The lists are those of the script, with the heading marks and the empty “new” and “gone” lines left out, runs of numbers written as ranges, and without its list of the coverage rows. Within the changed blocks the changes are: in section 1 two points (the line of the script; 162); in 5.1 the help text of `--port` and the derive of `Keys`; in 5.2 `KEY_TEXT`, the sentence above the table and one sentence below the last table; in 5.3 the `info` text and one new row; in 5.4 seven new rows of the table of content types; in 5.7 the heading, the first sentence and the last two sentences, the two code blocks being as they were; in “Conventions” the one entry `logs`; in “Safety and waiting” the points about the ports, about a case that cannot run, and about Linux.

The same without the script, for the entries whose first line changed. `<` and `>` together mean changed, `>` alone new, `<` alone gone. G5 does not show here, because its change is in its third point and not in its first line:

```
for f in spec.md test-cases.md; do
  diff <(git show 986b077:tasks/160-dashboard-ui-command/$f | grep -E '^(- (\*\*)?[A-Z]+[0-9]+\. |\| [0-9]+ \| )' | sort) \
       <(grep -E '^(- (\*\*)?[A-Z]+[0-9]+\. |\| [0-9]+ \| )' tasks/160-dashboard-ui-command/$f | sort) \
    | grep -oE '^[<>] (- (\*\*)?[A-Z]+[0-9]+|\| [0-9]+)' | tr -d '*|-' | tr -s ' ' | sort -u | tr '\n' ','; echo
done
```

```
< A1,< A13,< A17,< A18,< A2,< A3,< A4,< A5,< C3,< D1,< D17,< D5,< D6,< E2,< E4,< F7,< K3,< K4,< L3,> A1,> A13,> A17,> A18,> A2,> A3,> A4,> A5,> C3,> D1,> D17,> D5,> D6,> E2,> E4,> F7,> G6,> K3,> K4,> L3,> N6,> SC1,> SC2,> SC3,
< 19,< 2,< 20,< 41,< 47,< 6,< 60,< 63,< 64,< 65,< 68,< 8,< 82,< 85,< 91,< 92,> 19,> 2,> 20,> 41,> 47,> 48,> 49,> 6,> 60,> 63,> 65,> 68,> 71,> 8,> 82,> 85,> 86,> 87,> 91,> 92,
```

For the freeze: the cases that the acceptance test author writes are 1 to 49. Against iteration 1 the changed ones are 2, 6, 8, 19, 20, 41 and 47, and the new ones 48 and 49; no acceptance test exists yet, so nothing frozen changes.

### The files outside `crates/pero-dashboard` that the task changes

- `tests/acceptance/src/ui.rs`, new, and `tests/acceptance/tests/dashboard_ui/**`, new: the acceptance test author.
- `tests/acceptance/src/lib.rs`: the two lines `mod ui;` and `pub use ui::{ServedUi, tcp_connect, tcp_request};`. The acceptance test author.
- `tests/acceptance/Cargo.toml`: the one line `pero-dashboard = { workspace = true }` under `[dependencies]`. The acceptance test author.
- `scripts/check.sh`: the one line of section 9, as line 23. The developer.
- `Cargo.lock`: the dependency lists of `pero-dashboard` and `pero-acceptance`, no new package.
- `tasks/160-dashboard-ui-command/**` and the section of this task in `docs/open-questions.md`.

No workflow file, not `.gitignore`, not `crates/pero`, not `crates/pero-api`, not `crates/pero-contracts`.

### What is left under `target/`

Iteration 2 created nothing outside `target/design2-160/`, which git ignores. What iteration 1 left under `target/design1-160/` is as its note says, and `target/dr1-160/` is the reviewer's.

- `target/design2-160/err/` and `target/design2-160/status/`: the two scratch crates with their sources, lock files and logs. Their build output was cleared with `cargo clean` in each folder (93.6 MiB and 2.4 MiB).
- `target/design2-160/line/`: the scratch copy of `scripts/check.sh` with the line, two logs and an empty folder `target`.
- `target/design2-160/*.py` and their logs: the four scripts that made the edits of this iteration (`edit_spec.py`, `edit_cases.py`, `edit_cases2.py`, `edit_questions.py`; each replaces named lines and asserts that each is found once) and the two read-only checks (`check_cases.py`, `compare.py`); also `spec.diff`, `spec-case-refs.txt` and `first-lines.log`.

All of it is about 200 KB. It can only be removed with `rm`, so it stays.

### For the main session

- `scripts/check.sh` gets one line, in the pull request of this task, committed by the developer and checked by the code reviewer with case 86. No workflow file changes. The line must arrive together with the Vite settings of E9 (SC3): with the old output folder it would stop every check.
- No case fails by intent. In a new worktree, where the dashboard was never built, the workspace builds and every case passes, for the page that says that the pages are not built.
- Every run of the check still compiles `pero-dashboard` and what depends on it once more, about five seconds by the reviewer's measurement.
- Nothing of this task has run on Linux. Case 87 is for the developer who publishes: the first run of `check (ubuntu-latest)` proves case 41, case 3 and the cases that rest on `hyper`.
- The three 403 texts stay, as said above under finding 2.
- For the person, all in `docs/open-questions.md` and none of them holding the task: A1, A2, A5 and A13, each with the reviewer's leaning to keep it; A3, whether a link that nobody opened should expire; the line of `scripts/check.sh`, a decision of the main session to confirm or change; 162-dashboard-wire-ui, which the person may strike; one look in a browser once `pero ui` can be started; two optional lines for `CLAUDE.md`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 2, before any code of the task exists. No implementation code was read: there is none.

The target is `dashboard_ui`, with 49 tests, one for each case of kind A, the cases 1 to 49. No case is left out, and no disagreement between the specification and a test case was found. The name of every test starts with `case_<number>_`.

### The tests

| File under `tests/acceptance/tests/dashboard_ui/` | Tests |
| --- | --- |
| `start.rs` | `case_1_the_one_line_of_output_is_the_link_and_the_port_serves`, `case_2_a_named_port_is_the_port_of_the_link_and_serves`, `case_3_a_port_that_is_held_gives_the_bind_error_and_no_output`, `case_4_the_keys_are_the_hexadecimal_digits_of_the_two_halves_of_the_entropy`, `case_5_the_constants_and_the_default_limits` |
| `gate_key.rs` | `case_6_every_address_without_a_valid_key_gets_one_and_the_same_refusal`, `case_7_a_refusal_comes_after_the_body_was_read`, `case_8_the_link_is_answered_once_with_the_redirect_to_the_session`, `case_9_only_a_whole_get_spends_the_link`, `case_10_of_eight_requests_of_the_link_at_once_exactly_one_is_redirected`, `case_11_a_request_that_host_or_origin_refuses_does_not_spend_the_link` |
| `gate_host_origin.rs` | `case_12_the_host_is_the_loopback_address_or_localhost_with_any_port`, `case_13_every_other_host_is_refused`, `case_14_a_request_without_one_host_or_without_a_target_in_origin_form_is_refused`, `case_15_no_origin_and_the_origin_of_the_host_pass`, `case_16_every_other_origin_is_refused`, `case_17_the_first_check_that_fails_answers`, `case_18_a_preflight_request_is_a_request_like_every_other` |
| `pages.rs` | `case_19_the_table_of_the_pages_is_what_the_folder_of_the_pages_holds`, `case_20_every_address_of_the_first_page_is_relative_and_served`, `case_21_every_embedded_file_is_served_under_its_exact_path`, `case_22_a_path_that_is_no_embedded_file_is_no_page`, `case_23_a_page_is_read_with_get_only`, `case_24_every_kind_of_answer_has_the_fixed_headers` |
| `forward.rs` | `case_25_only_the_read_only_commands_reach_the_daemon`, `case_26_the_route_decides_first_and_sees_the_target_without_the_key`, `case_27_the_daemon_receives_the_target_and_the_body_and_nothing_else_of_the_request`, `case_28_a_body_up_to_the_limit_is_forwarded_whole_and_a_longer_one_is_not`, `case_29_an_answer_of_the_daemon_passes_with_its_status_and_its_body`, `case_30_the_dashboard_answers_as_the_socket_does_and_changes_nothing`, `case_31_a_large_answer_of_the_daemon_passes_whole`, `case_32_without_a_daemon_a_command_is_unavailable_and_the_rest_works`, `case_33_a_daemon_that_closes_without_an_answer_is_unavailable`, `case_34_connections_do_not_wait_for_each_other`, `case_35_a_client_that_goes_frees_its_connection_and_drops_its_forward` |
| `no_request.rs` | `case_36_bytes_that_are_no_request_get_no_page_and_do_not_end_the_server`, `case_37_a_connection_carries_one_request` |
| `time_limits.rs` | `case_38_an_idle_server_and_an_ended_connection_hold_no_sleep`, `case_39_a_request_has_30_seconds_from_the_moment_its_connection_is_accepted`, `case_40_a_forward_holds_no_sleep_and_has_no_time_limit`, `case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time`, `case_42_a_connection_beyond_the_limit_is_accepted_only_when_an_open_one_has_ended`, `case_43_a_limit_of_no_connection_is_taken_as_one` |
| `stop_and_log.rs` | `case_44_after_the_stop_the_port_is_gone`, `case_45_a_stop_waits_for_nothing`, `case_46_no_connection_to_the_socket_at_the_start_or_for_what_ui_answers_itself`, `case_47_the_log_holds_the_records_of_the_table_and_nothing_of_a_request` |
| `added.rs` | `case_48_a_websocket_handshake_is_a_request_like_every_other`, `case_49_a_status_of_the_daemon_that_is_not_from_200_to_599_is_not_sent` |

`main.rs` holds the rules of the target and the one logger of the test process, `support.rs` the fixtures, the texts and the checks that the cases share. Neither holds a test.

### The files under `tests/acceptance/` that the task adds or changes

New:

- `tests/acceptance/src/ui.rs`: `ServedUi`, `tcp_connect` and `tcp_request`, as section 5.5 of the specification gives them (HU1 to HU9).
- `tests/acceptance/tests/dashboard_ui/`: `main.rs`, `support.rs`, `start.rs`, `gate_key.rs`, `gate_host_origin.rs`, `pages.rs`, `forward.rs`, `no_request.rs`, `time_limits.rs`, `stop_and_log.rs`, `added.rs`.

Changed, three lines in all, each an added line:

- `tests/acceptance/src/lib.rs`, after `mod state;`: `mod ui;`
- `tests/acceptance/src/lib.rs`, after `pub use state::{StateDocs, tree};`: `pub use ui::{ServedUi, tcp_connect, tcp_request};`
- `tests/acceptance/Cargo.toml`, under `[dependencies]`, after `pero-contracts`: `pero-dashboard = { workspace = true }`

No other file under `tests/acceptance/` is touched.

Outside `tests/acceptance/`, `Cargo.lock` gains one line: `"pero-dashboard",` in the dependency list of the package `pero-acceptance`, after `"pero-contracts",`. `cargo metadata --offline` wrote it. It is the dependency list of an existing package and no new package, and it has to be committed, because `scripts/check.sh` runs Cargo with `--locked`. The acceptance commit of task 140 (89779a0) carried the same kind of line.

### The acceptance crate does not build until development

`src/ui.rs` calls `pero_dashboard::ui` and names `UiArgs`, `UiLimits` and `ENTROPY_BYTES`, which do not exist yet. So from this commit until the developer has built the interface of section 5.1, the library of `pero-acceptance` does not compile, and with it no target of the acceptance crate, the merged ones included: `cargo build --workspace`, `cargo test --workspace` and `scripts/check.sh` are red on this branch. That is the designed state of this step and no fault of a merged target. `cargo check -p pero-acceptance --lib --locked --offline` in the worktree ends with exactly two errors: `cannot find function ui in crate pero_dashboard` and `unresolved imports pero_dashboard::ENTROPY_BYTES, pero_dashboard::UiArgs, pero_dashboard::UiLimits`. `cargo build --workspace --exclude pero-acceptance --locked --offline` is green, and so is `cargo fmt --all -- --check`.

### What stood in for the crate

A stand-in of the interface of section 5.1, written from the specification, under `target/acc-160/` only and not committed: a `hyper` server with the gate, the pages, the forward, the limits and the stop, and with switches that put one deliberate fault into it, most of them read from an environment variable when `ui` starts. Two scratch workspaces under `target/acc-160/` hold it, `ws` with the page of E5 and `wsb` with a made-up `pages/dist` of five files. Their manifests name the real `tests/acceptance/src/lib.rs` and the real test targets by path, so what was compiled and run is the committed text and no copy. The lint section of the scratch acceptance manifest is that of the real one. Nothing was created in `crates/pero-dashboard`, and `crates/pero-dashboard/pages/dist` does not exist.

What ran, all on macOS, each built test binary under `perl -e 'alarm shift; exec @ARGV' 300`:

- `dashboard_ui` against the stand-in in the state "not built": 49 passed, in 30 runs, two of them with `--test-threads=1`. A run takes about 0.1 s.
- `dashboard_ui` against the stand-in with the made-up built pages: 49 passed, in 7 runs. So the cases 19, 20 and 47 pass in both states of the pages.
- `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` in the scratch workspace, with `CLIPPY_CONF_DIR` set to the worktree so that `clippy.toml` applies: no finding in the library, in `dashboard_ui` or in any of the 27 merged targets.
- `cargo test --offline -p pero-acceptance --no-run` in the scratch workspace: all 28 targets and the library compile and link against the harness with the addition.
- Five merged targets that start no process were run against the harness with the addition: `access` 56 passed, `api_stub` 59 passed, `state_runs` 76 passed, `state_workflows` 95 passed, `api_server` 47 passed with case 37 left out, because it starts `curl`. The other merged targets were compiled and not run: they start `pero`, steps or `curl`, or read the manifests of the workspace, which the scratch workspace does not have. The addition changes no existing item of the harness: one new module and one new line of exports.
- A search of the new files for `Instant`, `SystemTime`, `thread::sleep`, `tokio::time`, `todo!`, `unimplemented!`, `unreachable!`, `unsafe`, `println!`, `eprintln!` and `dbg!` finds only the text `'unsafe-inline'` of the content security policy.

What did not run: the real crate, which does not exist; anything on Linux; `scripts/check.sh`; Bun, Vite and `bun install`; any case against built pages of the real tree. Nothing ran as root, and no signal was sent.

### The deliberate faults, and which cases catch them

Each line is one fault of the stand-in and the cases that failed with it. Without a fault all 49 pass.

The gate:

| Fault | Cases that fail |
| --- | --- |
| The `Host` is not checked | 11, 13, 14, 17, 24 |
| The `Origin` is not checked | 11, 16, 17, 18, 24, 48 |
| The key is compared by prefix: a longer first part that starts with `S` is taken | 6, 7 |
| The key is compared by prefix: a shorter first part that `S` starts with is taken | 6, by the two addresses that the test adds to the list of the case (below) |
| The link opens twice | 8, 9, 10, 47 |
| A command that is not read-only is forwarded | 24, 25, 28, 30, 32, 46 |
| The listener binds `0.0.0.0` | 3, and only on macOS (below) |
| The key is checked before `Host` and `Origin` | 14, 17 |
| The key is compared without regard to case | 6 |
| The key is percent-decoded | 6 |
| A method other than `GET` spends the link | 9 |
| The spent link gets a text of its own | 8, 9, 10 |
| The session key is valid only after the link was opened | 35 cases, 8 among them |
| A `Host` passes only with the port of the listener | 12, 15 |
| The `Origin` is compared with regard to case | 15 |
| `Origin: null` passes | 16 |
| The redirect names the scheme and the host | 8, 10, 11 |

The answers and the pages:

| Fault | Cases that fail |
| --- | --- |
| A `Date` header; a CORS header; a cookie; no content security policy; no `Referrer-Policy` (five faults) | each: 6, 8, 9, 13, 16, 18, 21, 22, 23, 24, 48 |
| An unknown path is answered with `index.html` | 22, 24 |
| A page path with a query is served | 22 |
| `HEAD` of a page is answered as `GET` is | 23 |
| A wrong constant and one more entry in the table of the pages (built in, not switched) | 5, 19 |
| `Debug` of `Keys` shows the keys | 4 |
| A second line of output | 1, 2, 44 |

The forward:

| Fault | Cases that fail |
| --- | --- |
| The size of the body is checked before the read-only rule | 28 |
| The body is forwarded as text, not as its bytes | 27 |
| The status of the daemon is replaced by 200 | 24, 29, 30 |
| An answer of the daemon is cut at 64 KiB | 31, 41 |
| A status outside 200 to 599 is passed on | 49 |
| No `warn` record for such a status | 49 |
| A daemon that cannot be reached is `internal`, not `unavailable` | 24, 32, 33, 49 |
| The forward goes on when its client has gone | 35 |
| A client that closed its sending half keeps its connection | 35 |
| The route sees the target with `/api` | 21 cases, 26 among them |

Connections, time, the stop and the log:

| Fault | Cases that fail |
| --- | --- |
| More than one request on a connection | 44 cases, 37 among them |
| An idle server holds a sleep | 38, 39, 40, 42 |
| The sleep of the request is kept during the forward | 40, 42 |
| No limit for an answer that is not taken | 41 |
| One connection at a time | 34, 42, 45 |
| No limit of connections, and no record of it | 42 |
| A limit of 0 is taken as 0 | 43 |
| A stop waits for the open connections | 45 |
| The log names the target; the key; the body (three faults) | each: 47 |
| No `info` record; no `warn` for the second asking of the link (two faults) | each: 47 |
| The `warn` of E5 although the pages are built | 47, against the stand-in with built pages |

Every case was seen to fail with at least one fault. The cases 20 and 36 failed only with the two broad faults (the session key that is valid only after the link, and more than one request on a connection), so nothing here shows that they catch a fault of their own subject.

### Faults that no case catches

- **An answer before the body was read (B1).** With a stand-in that answers a refused request at once, case 7 still passes on macOS: the client writes a body of `MAX_REQUEST_BYTES + 1` bytes and reads the answer all the same. The case asserts only that the answer came, as `test-cases.md` writes it, and the write error is ignored as HU9 says for `tcp_request`. Four runs with this fault passed all 49. No case can tell the two servers apart on macOS. On Linux the result is not known.
- **A server without the limit of connections that still writes the record.** Case 42 passes against it. The case tells the two servers apart by the deadline of the third connection, and that depends on whether the server accepts the connection before or after the test moves the clock: nothing can be waited for, because the right server does nothing at that moment. In all eleven runs with this fault the server without the limit accepted after the clock had moved, and all 49 passed. The record of the level `warn` is what case 42 catches reliably: a server that neither limits nor logs fails it. The merged case 53 of `api_server` has the same form.
- **A listener on `0.0.0.0`.** No case asserts the address that the listener is bound to; the specification gives the tests no way to read it, and no test may connect to another address. Case 3 failed with this fault here only because macOS lets a wildcard listener bind a port that is held on `127.0.0.1`, so the expected bind error did not come. On Linux case 3 is expected to pass with this fault. The address is covered by case 90, of kind R (one bind, to `Ipv4Addr::LOCALHOST`), not by a case of kind A.

A shorter key was the fourth such fault with the list of case 6 as written: see the first entry below.

### Where a test says more or less than its case

None of these is a disagreement; each is a reading that the specification carries.

- **Case 6, two more addresses.** G6 names "a key of another length", and the list of the case holds only a longer one, `/<S>x/`. The test adds `/<S without its last character>/` and `/<K without its last character>`. Without them a server that compares only as many characters as it was sent passed all 49 tests; with them case 6 fails for it. The test also asserts that `K` holds a letter, as the case asserts for `S`, because `/<K in upper case>` is another key only then.
- **Case 23.** For the `HEAD` request the test asserts the `content-length` of `METHOD_TEXT`, by H3 and as case 9 does; case 23 does not name it.
- **Case 22.** For the `HEAD` request of a path that is no page the test asserts the status 404 and an empty body, and no more.
- **Case 26.** The header `allow: POST` is asserted for all three 405 answers, by F2.
- **Case 47.** The test also asserts the statuses 303 and 403 of the two requests of the link, so that a missing record cannot come from a request that did not arrive.
- **Case 49, minor 22 of design review 2.** The `warn` record is looked for with `wait_for`, never at the moment the answer is in hand.
- **Case 2.** The bounded retry is as specified: a lost try is detected and repeated, and the test fails after twenty losses in a row. No other case retries, and none names a port: every listener of a test binds `127.0.0.1` with the port 0.
- **"The port is gone" (cases 44, 45).** A connection to the port must be refused, or be accepted by some other program and not answered with 200. A connection that is accepted and then left without an end fails the test at the watchdog; it does not pass.
- **`ServedUi`.** The result of `ui` is recorded the moment `ui` returns, before the runtime of the thread is dropped, so `ended` and `wait_end` see it as soon as it exists. `Drop` begins the stop and waits for nothing.
- **The texts.** `HOST_TEXT`, `ORIGIN_TEXT`, `KEY_TEXT`, `PAGE_TEXT` and `METHOD_TEXT` are names of the specification and no exported constants, so `support.rs` writes them out, as section 5.2 has them. A change of a text is a change of the frozen tests. Minor 24 (the wording of `KEY_TEXT`) is backlog; the text is asserted as it stands.
- **The other minor findings of design review 2.** 17, 19 and 20 concern cases that are not of kind A (83; 80, 81 and 86; 82), and 21 a note for task 301. 18 and 23 name what no case covers; no test was added for them.

### Case 41 on Linux

Case 41 holds a client that reads nothing of an answer of 16 MiB and expects the server to cut the answer at the answer time. It rests on one fact of the system, as the case itself says: a loopback connection without a reader takes less than 16 MiB. On macOS the designer measured 637 988 bytes; on Linux nobody has measured it. The test is written as the case has it, and its Linux expectation is unverified until the first Linux run (case 87). Where the fact does not hold, the first wait of the test does not end and the test fails at the watchdog; it cannot pass. **If `check (ubuntu-latest)` fails in `dashboard_ui`, look at case 41 first**, then at case 3 (the bind error) and case 7 (the body beyond the limit, above).

### What is left under `target/`

Everything of this step is under `target/acc-160/`, which git ignores. No file was written elsewhere outside the tracked files named above, and no temporary folder is left: the tests make theirs with `tempfile`.

- `target/acc-160/make_ws.py`, `run.sh`, `ws.bin`, `wsb.bin`, `wsbad.bin`: the script that wrote the scratch workspaces, the script that runs a built test binary under the alarm, and the paths of the binaries.
- `target/acc-160/ws/` and `target/acc-160/wsb/`: the two scratch workspaces with the stand-in (`crates/pero-dashboard/src/lib.rs` in `ws`), the made-up pages of `wsb`, manifests and copies of the lock file.
- `target/acc-160/logs/` and the logs next to it (`build-*.log`, `clippy-*.log`, `real-*.log`, `metadata.json`, `metadata.err`): the output of every run named above, one file for each fault.
- The build output of the scratch workspaces, `target/acc-160/build/` (3.1 GiB) and `target/acc-160/ws/target/` (612.5 MiB), was cleared with `cargo clean` at the end of the step; both folders are gone, so the paths in the `*.bin` files name nothing any more. The stand-in can be built again with the commands that the logs show.

What remains is about 2 MiB. It can only be removed with `rm`, so it stays.

### For the main session

- The frozen files are the eleven of `tests/acceptance/tests/dashboard_ui/`, `tests/acceptance/src/ui.rs`, `tests/acceptance/src/lib.rs` and `tests/acceptance/Cargo.toml`.
- Until development has built the interface, no target of the acceptance crate compiles on this branch (above). The first thing the developer needs is the items of section 5.1.
- Three faults are caught by no case of kind A (above). The first two follow from how the cases 7 and 42 are written and would need a change of `test-cases.md` to close; the third needs a way to read the bound address.
- Case 6 has two addresses more than `test-cases.md` lists, by G6.

## Development 1

Development, iteration 1. Built: `pero ui` of the crate `pero-dashboard` as `spec.md` (design 2) gives it, the embedding of the pages, the two Vite settings and the line of `scripts/check.sh`. The command is not wired into the binary: `crates/pero` is untouched, and `cargo tree -p pero` does not name `pero-dashboard`.

### Files

In `crates/pero-dashboard` (lines):

| File | Lines | What |
| --- | --- | --- |
| `Cargo.toml` | 26 | The ten dependencies of section 8, and `tempfile` for the tests |
| `build.rs` | 51 | The three watched paths, the call of the rule function, the table written to `OUT_DIR`, the one `cargo::error=` line |
| `pages/not-built.html` | 22 | The page of E8, 834 bytes |
| `ui/vite.config.ts` | 13 | `base`, `outDir`, `emptyOutDir`, as section 5.4 |
| `src/lib.rs` | 34 | The modules and the public names of section 5.1 |
| `src/embed.rs` | 276 | The rule function `plan` of E6, the content types, the error and its line, the text of the table. `std` only; `build.rs` includes it by path |
| `src/pages.rs` | 40 | `PageFile`, the included table, `pages_built`, `page_files`, the exact lookup of P1 |
| `src/keys.rs` | 128 | `Keys`, the comparison of K3, the state of the link key (G5) |
| `src/gate.rs` | 177 | `Host`, `Origin`, the key, what a request is; a pure function of the head |
| `src/answer.rs` | 119 | The five texts and every answer, built by one function (H1) |
| `src/connection.rs` | 229 | One connection: the body, the decision, the forward, the two sleeps |
| `src/serving.rs` | 284 | `UiArgs`, `UiLimits`, `UiError`, the constants, `ui`, the one bind, the accept loop, the limit, the stop |
| `src/tests.rs`, `src/tests/*.rs` | 1 659 | 29 unit tests |

Product code with the build script: 1 338 lines. Outside `crates/pero-dashboard` and this file, two files changed:

- `scripts/check.sh`: the one line of section 9, as line 23. `git diff 88c0196 -- scripts/check.sh` adds that line and removes none.
- `Cargo.lock`: the dependency list of the package `pero-dashboard`, eleven names (the ten of section 8 and `tempfile`) inside a new `dependencies = [ … ]`, thirteen added lines. No new package.

Nothing under `tests/acceptance/` changed: `git diff --exit-code 88c0196 -- tests/acceptance` is empty. No workflow file, not `.gitignore`, not the root `Cargo.toml`, not `docs/open-questions.md` (no new question came up).

### How it is put together

- `ui` binds with `listen`, the one bind of the crate, to `(Ipv4Addr::LOCALHOST, port)`; writes the line with one `write_all` and a `flush`; logs; then runs `serve_from` over the listener. A failed write returns before anything is accepted, and the return drops the listener.
- `serve_from` is the loop of 150 without the drain: `shutdown` first in a biased `select!`, then the end of a connection, the pause after an error of `accept`, `accept` while there is room, and the collecting of ended tasks. At the stop it ends every task of its `JoinSet` and waits for them, then drops the listener.
- A connection is one task: `hyper` with `keep_alive(false)`, no date header, no timer, the default for a half-closed client (N3), `max_buf_size(MAX_HEAD_BYTES)`, and no upgrades. The task holds the one sleep of T5 next to the connection.
- `respond` decides what the request is from its head (`gate::plan`, which changes nothing), reads the body (kept only for a forward), drops the sleep of the request, and only then spends the link key or forwards. So a request that never becomes whole spends nothing (G5, M2).
- The forward is `client.post(target, body)` inside the future of the request, so a connection that ends drops it. Nothing of the browser's request but the target and the body is handed to the client.
- The table of the pages is two constants in a generated file: `BUILT` and `FILES`, each file as `include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/pages/…"))`. A page answer is `Bytes::from_static`.

### Departures from the specification, and readings

No statement of the specification is departed from. These are the places where a reviewer may ask:

1. **Case 83, two matches of the `grep` that are no fault.** `src/answer.rs` holds the text `'unsafe-inline'`, which is in the policy that H1 gives byte for byte. `build.rs` holds four `println!`, each of a `cargo::` line (the three watched paths and the line of E4); design review 2, minor 17, reads that as no match. The other texts of the case have no match: no `SystemTime`, `Instant`, `tokio::time`, `eprintln!`, `set_cookie`, `Set-Cookie`, `Access-Control`. The texts `unsafe_code` and `target_os` are nowhere in the crate (frozen case 81 of 010).
2. **The error of the embedding is written by hand, not with `thiserror`.** `src/embed.rs` is compiled by `build.rs` too, and a build script has no dependency (E1, section 8). `EmbedError` has `Display`, `Error` and its cause as the source, as the workspace rule asks; it is not public.
3. **`src/embed.rs` is a module of the library in every build**, with `#![cfg_attr(not(test), allow(dead_code))]` at its top: the library itself uses only `MAX_PAGE_FILES` and `MAX_PAGES_BYTES` from it, the build script and the unit tests use the rest. The alternative was to write the two limits twice. Nothing of the module runs in a `pero` process.
4. **E4, read strictly in two places.** The name `api` at the top of `dist` is refused whether it is a file or a folder, an empty folder included, and the error names `dist/api` also for `dist/api/x.js`. The characters of a folder name are checked like those of a file name, also when the folder holds no file. The checks run in this order for each entry, names taken in sorted order: UTF-8, the kind of the entry, the characters, `api`, then the two limits.
5. **The record of a refused request** (`debug`) is `refused a request by the check of its Host`, `… Origin` or `… key`: the name of the check and nothing of the request. A forward that failed logs the name of the command only, at `debug`; the text of the `ClientError` goes into the answer (F8), not into the log.
6. **The limit record after half the limit.** With a limit of 2, two open connections, one that ends and a third that is accepted log the record twice: the number has been at most half the limit in between (N4). The unit test says so.
7. **`listener.local_addr()` failing** after a successful bind is reported as `UiError::Bind` with `args.port`; the specification names no such failure.

### The first run of the page build

Before the run `crates/pero-dashboard/pages` held `not-built.html` only, and `ui/` had neither `node_modules` nor `dist`. `scripts/check.sh`, first run, exit code 0 (`target/dev1-160/check1.log`):

- `bun install --frozen-lockfile` installed 27 packages.
- `vite build` (Vite 8.4.6) with `base: "./"` and `outDir: "../pages/dist"` wrote `../pages/dist/index.html` (316 bytes) and `../pages/dist/assets/index-oqDv7z3f.js` (218 325 bytes). So the settings of E9 do what the design expected; nothing was written to `ui/dist`, which does not exist. The script tag of the built `index.html` is `src="./assets/index-oqDv7z3f.js"`: relative.
- The line of the script passed. `pages/dist` was written by that build alone: nothing was created or copied there by hand.
- Size of the built pages: 2 files, 218 641 bytes, against the caps of 256 files and 2 097 152 bytes.
- `git status --short` after the run shows no untracked file from the build: `pages/dist` and `ui/node_modules` are ignored.
- What the embedding adds to the `pero` binary: nothing yet, because `pero` does not depend on `pero-dashboard` until 162. `target/debug/pero` holds neither the built `index.html` nor the page of E8. The test binary `dashboard_ui` of the check holds the built `index.html`. A clean before-and-after size was not measured: the unbuilt state cannot be reached again in this worktree without removing files.

### What was run

All on this Mac (Darwin, Rust from `rust-toolchain.toml`). Nothing ran as root, no signal was sent, no server was started by hand, no browser. Logs are under `target/dev1-160/`.

- Case 85, before the first dashboard build, with `pages/dist` absent: `cargo build --workspace --locked` green; `cargo test -p pero-dashboard` 29 passed; `cargo test -p pero-acceptance --test dashboard_ui --locked` 49 passed, with cases 19, 20 and 47 in the unbuilt state (`pages_built()` false).
- `scripts/check.sh`: green, with the line in place. 57 test binaries, 2 680 tests passed, 0 failed. In it: `dashboard_ui` 49 passed, the unit tests of `pero-dashboard` 29 passed. Cases 19, 20 and 47 found the **built pages** in this run: case 19 asserts `pages_built()` against the folder, and the test binary of the run holds the built `index.html`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `dashboard_ui`, the test binary of the check, ten runs under `perl -e 'alarm shift; exec @ARGV' 300`, seven with the default threads and three with `--test-threads=1`: every run 49 passed, 0 failed. The same result in all ten.
- The unit tests of `pero-dashboard`, ten runs the same way, three with one thread: every run 29 passed.
- Case 84: `cargo tree -p pero-dashboard -e normal --depth 1` lists the ten crates of section 8 and no other; `-e build` lists none.
- Case 86, the third command: `(cd target && bash -c "$(sed -n '23p' ../scripts/check.sh)"; echo "exit $?")` printed the message of SC1 and `exit 1`.
- `pgrep -fl dashboard_ui` and `pgrep -fl pero_dashboard` after the runs: no process.

### The unit tests

29 tests. The eleven cases of kind U:

| Case | Test |
| --- | --- |
| 60 | `command::case_60_a_link_that_cannot_be_written_ends_ui_and_closes_the_listener` (port 0, both writers, the port read from the kept line) |
| 61 | `command::case_61_the_arguments_are_the_one_option_port` |
| 62 | `command::case_62_a_stop_that_is_complete_at_the_call_ends_ui_after_its_line` |
| 63 | `serving::case_63_errors_of_accept_pause_the_server_for_a_second_each_and_are_logged_once`, `serving::case_63_a_pause_after_an_error_of_accept_ends_when_a_connection_ends` |
| 65 | `embed::case_65_the_content_type_follows_from_the_extension` |
| 66 | `embed::case_66_without_an_index_file_the_pages_are_the_one_page_that_says_so` |
| 67 | `embed::case_67_built_pages_are_the_files_outside_the_dot_parts_in_byte_order` |
| 68 | `embed::case_68_built_pages_that_cannot_be_embedded_are_refused_with_their_path`, `embed::case_68_the_limits_of_the_pages_are_met_exactly_and_not_passed`, `embed::case_68_a_name_that_is_not_utf_8_is_refused` |
| 69 | `keys::case_69_a_key_matches_only_its_own_bytes` |
| 70 | `embed::case_70_the_page_of_the_unbuilt_pages_is_small_and_loads_nothing` |
| 71 | `keys::case_71_a_spent_link_is_refused_and_only_the_first_refusal_asks_for_the_record` |

The three faults that no frozen case catches (“Acceptance tests”, above):

- **An answer before the body is read (B1): held by a unit test.** `respond` is generic over the body of the request, and `serving::a_request_is_answered_only_after_its_body_was_read` gives it a body that counts the frames taken: a request that `Host` refuses is answered only after all three frames and the end of the body; a request without a key, a state-changing command and a read-only command, each with twenty frames of 65 536 bytes, are answered after exactly seventeen frames, the one that holds the first byte beyond the limit, and not at the end. A server that answers first takes no frame and fails. `serving::a_request_whose_body_breaks_spends_nothing` holds M2 with G5 the same way.
- **No limit of connections while the record is still written: held by a unit test.** `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit` runs the loop over a source that counts the calls of `accept`. With two connections open at a limit of 2 and a third that has connected and sent its whole request, the count does not grow and no third sleep appears, at a moment at which the loop has had every pass it can use (the helper `settle`, as in the unit tests of 150); when one of the two ends, the third is served. `serving::a_limit_of_no_connection_is_a_limit_of_one` does the same for the limit 0.
- **A listener on `0.0.0.0`: held by a unit test for the bind, and by case 90 for the rest.** `command::the_listener_is_bound_to_the_loopback_address_only` asserts that the listener of `listen`, the function with the one bind that `ui` calls, has the local address `127.0.0.1`. That there is no other bind in the crate is what case 90 reads; `grep -n "bind(" crates/pero-dashboard/src/*.rs` finds the one in `serving.rs`.

Further unit tests: K1 and K2; the gate as a function of the head (the order of the checks, the hosts and origins of cases 12, 13 and 16, the paths with and without a key, the route without the key); the stop with a connection open; that no record of a request holds a key, a target, a host or a body; that the table of this binary is the plan of the folder of the crate.

How the unit tests keep the rules: every listener is `listen(0)`, on `127.0.0.1` with a port of the system; every connection goes to such a listener of the same test; time is a `ManualClock`; a wait is a bounded number of `yield_now` passes and reads no time; the keys come from a fixed entropy; folders are `tempfile` folders. Symbolic links in case 68 are made with `std::os::unix::fs::symlink`.

### What was not run

- **Linux.** Nothing of this task has run there; only the linter was run for the Linux target. The first Linux run is the check of the pull request (case 87). If it is red in `dashboard_ui`, look first at **case 41** (it needs a loopback connection without a reader to take less than 16 MiB), then at **case 3** (the bind error of a held port) and **case 7** (the answer although the body is beyond the limit). Cases 14, 36, 37, 48 and 49 rest on `hyper` and are expected to be the same.
- **A browser.** Nothing was looked at in one; the command cannot be started from the binary before 162.
- **A release build**, and the size of a release binary with the pages.
- **The build script on pages it refuses**, as a real build: the refusals are held by the unit tests of the rule function and of `error_line`; no file was put into `pages/dist` to see Cargo report the line, because only the dashboard build may write there. The designer tried the `cargo::error=` line in a scratch crate (“Design 2”, above).

### Acceptance test defects

None found. All 49 frozen cases pass, in both states of the pages.

### What is left under `target/` and elsewhere

- `target/dev1-160/`: the logs of the runs named above. They can only be removed with `rm`, so they stay; `cargo clean` does not take them.
- `crates/pero-dashboard/pages/dist/` and `crates/pero-dashboard/ui/node_modules/`: written by `scripts/check.sh`, ignored by git, and what every later check rewrites or reuses.

## Development 2

Development, iteration 2. It closes `code-review-1.md`: finding 1 (P1) and, in the same round, the test gaps of findings 2 to 7 and 9. No new test showed a fault in the gate, the bind or the key handling: nothing of them changed.

### Product lines that changed

Two places, and nothing else of the product (`git diff cac818a -- crates/pero-dashboard/src/{answer,connection,embed,gate,keys,lib,pages,serving}.rs crates/pero-dashboard/build.rs`):

- `src/embed.rs`, in `walk`: one statement and its two-line comment, the open of finding 1.
- `src/connection.rs`: `Read` and `read_body` became `pub(crate)` (and `rustfmt` broke the signature into four lines), so that the unit test of N5 can call `read_body`. No behaviour changed.

### The findings

| Finding | What closes it | Where |
| --- | --- | --- |
| 1 (P1), E4: a file that cannot be read | `walk` opens every regular file before it is counted: `std::fs::File::open(folder.join(&name)).map_err(unread(shown.clone()))?`, between the look at `kind.is_dir()` and the two limits. The error is `EmbedError::Read` with `dist/<path>` and the error of the system, so the build script prints the one `cargo::error=` line. The test locks a file and then a folder with the mode 000 in its own `tempfile` folder; each is refused with `cannot read dist/assets/secret.js: <error of the system>` and `cannot read dist/locked/: <error of the system>`, and `refused` asserts the line. A guard puts the mode back when it is dropped, also when the test fails. Where the system denies nothing (the user id 0), the test fails with a message that says the case cannot run there; it does not pass | `src/embed.rs`; `tests/embed.rs`, `a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path` |
| 2, `Host` and `Origin` | The five values of the review and two more: the hosts `xlocalhost`, `x.localhost:80`, `x127.0.0.1`; the origins `http://x127.0.0.1:80`, `http://x.127.0.0.1:80`, `xttp://127.0.0.1:80`, `ws://x127.0.0.1:80` | `tests/gate.rs`, `a_host_is_the_loopback_address_or_localhost_with_any_port`, `an_origin_is_http_and_the_host` |
| 3, no other address for `ui` itself | A test over the product sources as they were compiled (`include_str!`): one `bind(` in all eight product files, and it is `TcpListener::bind((Ipv4Addr::LOCALHOST, port))` inside `listen`; `ui` holds `let (listener, port) = listen(args.port).await?;`, one call of `listen`, and hands that listener to `serve_from`, which is called once; no product file holds `UNSPECIFIED`, `Ipv6Addr`, `IpAddr`, `SocketAddr`, `lookup_host`, `ToSocketAddrs`, `UdpSocket`, `TcpSocket`, `from_std`, `0.0.0.0`, `[::` or `connect(`; the list of files is checked against the `mod` lines of `lib.rs`. The test binds nothing, so it is the same on Linux. The other way of the review, the line formed from `local_addr()`, would have changed product code and the letter of C3, so it was not taken | `tests/command.rs`, `the_product_sources_hold_one_bind_and_it_is_the_loopback_address` |
| 4, B1 for the other kinds of answer | Ten requests of twenty frames, each answered after exactly seventeen: an `Origin` refusal, `GET /<S>/` (200), `GET` and `POST` of `/<S>/nope` (404), `POST` and `HEAD` of `/<S>/` (405), `POST /<K>` (405), `GET /<K>` (303), `GET /<K>` again (403), an unknown command (404); and a command with `GET` (405, `Allow: POST`). The same test asserts the status, the body, the four headers of H1, `Content-Length`, and `Allow` and `Location` only where they belong | `tests/serving.rs`, `every_kind_of_answer_waits_for_the_body` |
| 5, N4, second half | A limit of 4: four open, one record; three, then four again, still one; two, then four, two records | `tests/serving.rs`, `reaching_the_limit_is_logged_again_only_after_half_of_it_was_free` |
| 6, N5 | `read_body` with `keep` false returns no byte and allocates none, with `keep` true the bytes; both stop at the seventeenth frame of a long body. See “left” below for the half that stays with reading | `tests/serving.rs`, `a_body_is_kept_only_when_it_is_asked_for` |
| 6, Z1 | 64 runs of the loop over a counting source, each with a connection waiting in the queue and a stop that is complete: the source is never asked | `tests/serving.rs`, `a_stop_that_is_complete_is_found_before_the_source_is_asked` |
| 6, Z3 | The loop runs in the task of the test with two connections open; right after its return `Rc::strong_count` of the shared state is 1 and no sleep is left | `tests/serving.rs`, `when_the_loop_returns_no_task_of_a_connection_is_left` |
| 6, F7 | A stand-in for the daemon on a Unix socket of the test answers 200, 599, 600 and 999: the first two pass, the last two are `internal`, with the `warn` record | `tests/serving.rs`, `a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` |
| 6, M1 | A head of 16 000 bytes is answered with 200; one of 20 000 bytes gets no page | `tests/serving.rs`, `a_connection_has_the_request_time_and_a_head_below_the_limit_is_served` |
| 7, unbounded waits | Both calls of `ui` in cases 60 and 62 are inside `bounded` | `tests/command.rs` |
| 9, the four readings | Recorded as assumptions in `docs/open-questions.md`, section `160-dashboard-ui-command`, one added entry | `docs/open-questions.md` |

From the statement table of the review, lines without a unit test that got one because it was cheap:

- **T1, T2, T3, T4** (faults T01, A01, A02): the forward test uses limits of 7 and 20 seconds. While the stand-in holds the request, the connection holds no sleep; after the answer the one sleep is 20 seconds after the moment the answer was ready. The connection test asserts the deadline of a silent connection, 7 seconds after the accept, and that it is closed then.
- **F5, F6, F8** (fault F06): the same test reads the head that the stand-in received (`POST /v1/daemon_status`, the three headers of the client, no key, no `Cookie`), the `Content-Type` of the forwarded answer, and that the `unavailable` message names the cause after the socket.
- **G1** (fault G12b): a wrong `Host` with a wrong `Origin` is refused by `Host`.
- **P3 to P5, H1, H3** (fault P01): in the test of finding 4.
- **C3, K5, 5.3** (faults G10c, U02; U01 where the pages are not built): case 62 now asserts the `info` record of the start, the record of the unbuilt pages exactly when `pages_built()` is false, and that no record holds a key.

### Left, and why

- **Finding 6, N5, the half in `respond`.** A `respond` that keeps the bytes of every body (`let keep = true`) still passes: what it keeps is dropped before it returns and shows nowhere. Holding it needs a change of the product code, which this round was not to make. It stays with case 93.
- **Finding 6, the arm that collects ended tasks** (`serving.rs`, `connections.join_next()`): not held, as in 150.
- **Finding 8**, the three edges (a fragment in the target, `Expect: 100-continue`, a 204 or 304 of the daemon with a body): backlog, as the review says. None was examined further.
- **C5, G6, K2, K4, L2, L3, E1, SC1 to SC3**: held by acceptance cases or by the cases of kind C and R, as the table of the review shows; no unit test was added.

### The faults of the review, run again

Each fault was put into one product file, the unit tests of the crate were built and run (`cargo test -p pero-dashboard --locked --lib`, under a time limit), the file was restored with `git checkout -- <file>`, and `git status --porcelain` was empty before the next (`target/dev2-160/faults.py`, its output in `faults.out`, one log for each fault). The faults are my reading of the review's names; its own patches are not in the repository.

Of the 13 that passed both test sets in the review, 11 now fail a unit test, one is half held, and one is no fault of behaviour:

| Fault | Unit test that fails now |
| --- | --- |
| G11b `ui` binds `UNSPECIFIED` itself | `command::the_product_sources_hold_one_bind_and_it_is_the_loopback_address`. Only this test was run for this fault, so that no wildcard listener was made |
| H01 a name that ends with `localhost` | `gate::a_host_is_the_loopback_address_or_localhost_with_any_port` |
| O01 the scheme of `Origin` not compared | `gate::an_origin_is_http_and_the_host` |
| O03 the host of `Origin` compared as a suffix | `gate::an_origin_is_http_and_the_host` |
| B01b an `Origin` refusal before the body | `serving::every_kind_of_answer_waits_for_the_body` |
| B01c a page request before the body | `serving::every_kind_of_answer_waits_for_the_body` |
| B03 every body kept | In `read_body`: `serving::a_body_is_kept_only_when_it_is_asked_for`. In `respond`: **none**, see “left” |
| N02 the record armed at every end | `serving::reaching_the_limit_is_logged_again_only_after_half_of_it_was_free` |
| Z02 the tasks ended but not waited for | `serving::when_the_loop_returns_no_task_of_a_connection_is_left` |
| Z03 `shutdown` not looked at first | `serving::a_stop_that_is_complete_is_found_before_the_source_is_asked` |
| F05 the status 600 passed on | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` |
| M01 half the limit of the head | `serving::a_connection_has_the_request_time_and_a_head_below_the_limit_is_served` |
| DC1 the `allow(dead_code)` removed | Not run: it is no fault of behaviour, the linter reports it |

Faults that failed only an acceptance case in the review and now fail a unit test too: G12b (`gate::the_checks_answer_in_the_order_host_origin_key`), G10c (`command::case_62_…`), T01, A01 and F06 (the forward test), A02 (the connection test), P01 (the test of finding 4). And the new line itself: with the open of `walk` removed, the test of finding 1 fails. U01 and U02 were not run: this tree has the built pages.

### What was run

All on this Mac, in the task worktree; logs under `target/dev2-160/`. Nothing ran as root, no signal was sent, no server was started by hand, no browser. `crates/pero-dashboard/pages/dist` was written only by `scripts/check.sh`.

- `scripts/check.sh`: green, exit code 0, with the code of this commit. 60 `test result` lines, 2 689 passed, 0 failed; `dashboard_ui` 49 passed; the unit tests of `pero-dashboard` 38 passed (29 before, 9 new tests). The pages were built, so cases 19, 20 and 47 saw the built pages.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- The unit test binary of the check, ten runs under `perl -e 'alarm shift; exec @ARGV' 300`, three with `--test-threads=1`: 38 passed in every run. The binary `dashboard_ui`, five runs the same way, two with one thread: 49 passed in every run.
- The 21 fault runs above.
- `git diff --exit-code 88c0196 -- tests/acceptance`: no difference.
- `pgrep -fl "pero_dashboard|dashboard_ui"` at the end: no process.

### What was not run

- **Linux**: nothing but the linter for its target. The test of finding 1 uses modes, which Linux and macOS treat alike for a user that is not the user id 0; a CI job that runs as the user id 0 would fail that test with its message, by design. The runners of GitHub Actions run as a user that is not 0; that was not tried.
- **The real `build.rs` on a file of the mode 000**: the reviewer's probe was not repeated, because nothing may be put into `pages/dist` by hand and no scratch package was made. The rule function that `build.rs` calls is what the test runs.
- A browser, a release build, and the unbuilt state of this worktree, as in development 1.

### Leftovers

- `target/dev2-160/`: logs, `faults.py` and `faults.out`. It can only be removed with `rm` and stays.
- No temporary folder of a test is left: the guard of the mode test put the modes back in every run, also in the run with the seeded fault.

## Publish

Attempt 1, by the developer session that publishes the task. No product code and no test was changed.

- **Merge.** `git merge origin/main` at main `18f3b9d` gave the merge commit `b62528c`, without a conflict. Before it the branch held main `5fd30e1`; main had six merges since: 021, 122, 156, 135, 113 and 019. `Cargo.lock`, `tests/acceptance/Cargo.toml` and `tests/acceptance/src/lib.rs` were merged by git and looked at: each holds the lines of this task (`"pero-dashboard",` in the lock entry of `pero-acceptance`; `pero-dashboard = { workspace = true }`; `mod ui;` and `pub use ui::{ServedUi, tcp_connect, tcp_request};`) next to the lines main added.
- **Build.** `cargo build --workspace --all-targets --locked` on the merged tree: green, no warning. This was the first build of the crate against the `pero-api` and `pero-contracts` of main.
- **Check.** `scripts/check.sh` on the merged tree, on this Mac: green, exit code 0, in the first run. 65 `test result` lines, 2 953 passed, 0 failed, 0 ignored. `dashboard_ui` 49, the unit tests of `pero-dashboard` 38, `api_server` 48, `api_stub` 59, `api_stub_apply` 38, `skeleton` 43. Case 41 passed. The pages were built by the check and its new line passed.
- **After the check.** `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green. `cargo build --workspace --locked`: green.
- **Freeze.** `git diff --exit-code 88c0196b3bdb00e30945f25013338d4b2a2a28b2 HEAD -- tests/acceptance/src/ui.rs tests/acceptance/tests/dashboard_ui`: no difference. Against main the branch adds `tests/acceptance/src/ui.rs` and the eleven files of `tests/acceptance/tests/dashboard_ui/`, and changes `tests/acceptance/src/lib.rs` and `tests/acceptance/Cargo.toml` by exactly the three lines above, with no line removed; no other file under `tests/acceptance/`.
- **Outside the crate.** `scripts/check.sh` gains one line and loses none; `.github` is unchanged.
- **Leftovers.** `target/publish-160/`: the logs of this publish. It can only be removed with `rm` and stays.

Case 87, the first run on Linux, follows the push; its result is in the report of the publish session, because no commit is made after the push.

### Second push

By a developer session whose only job was to publish again. No product code and no test was changed.

- **Why.** The first push, at `abb454e`, opened pull request #38. Its `check (ubuntu-latest)` went red, not in the code of this task: two frozen swap cases of the acceptance target `platform_open`, merged code of task 135, failed on Linux, and cargo stopped before the unit tests of `pero-dashboard`. Task 026 fixed those cases and was merged into main as `b48bcf7`. Main asks for a branch that is up to date, so the branch takes the new main and is pushed once more, as a merge commit on top of `abb454e`; the pushed branch is not rewritten.
- **Merge.** `git merge origin/main` at main `b48bcf7` gave the merge commit `4fe0cb3`, without a conflict. It brings 16 files, all of task 026: the task folder, `tasks/135-config-secrets-open/` and three files of `tests/acceptance/tests/platform_open/`.
- **Check.** `scripts/check.sh` on the merged tree, on this Mac: green, exit code 0, in the first run. 65 `test result` lines, 2 956 passed, 0 failed, 0 ignored. `dashboard_ui` 49, the unit tests of `pero-dashboard` 38, `platform_open` 30. Case 41 of `dashboard_ui` passed. The standard error lines of `platform_open`:
  - `platform_open: case 24: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 7386 moves, 20132 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19868 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p`
  - `platform_open: case 25: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 7230 moves, 20023 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19977 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p`
  - `platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 2549 moves, 19894 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20106 times (b) Ok(0640, me, 20) whose file gives twenty bytes y`
  - `platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 459395 calls returned, 4008 moves, 6409 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 452275 times (b) NotRegular(Link) with the path t/p: the name was the link, 711 times (c) Io with the path t/p whose source has the number of a link in a circle`
- **After the check.** `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green. `cargo build --workspace --locked`: green.
- **Freeze.** `git diff --exit-code 88c0196 HEAD -- tests/acceptance/src/ui.rs tests/acceptance/tests/dashboard_ui/`: no difference. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `tests/acceptance/src/ui.rs` and the eleven files of `tests/acceptance/tests/dashboard_ui/` as added, and `tests/acceptance/src/lib.rs` and `tests/acceptance/Cargo.toml` as changed, by the same three added lines as in attempt 1; nothing else.
- **Leftovers.** `target/publish2-160/`: the logs of this publish. It can only be removed with `rm` and stays.

The run on Linux follows the push; its result is in the report of the publish session, because no commit is made after the push.
