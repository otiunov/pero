Verdict: changes requested

# Code review 1 of 160-dashboard-ui-command

Step 4, iteration 1 of at most 5. Reviewed: `git diff main...HEAD` at `a307227` (merge base `5fd30e1`; main is `29ab853` today), 40 files, the development commit `a307227`. One P1 finding is open. No P0, no P2. Eight P3 findings go to the backlog.

I found no way through the gate. Every attacker of design review 1 is stopped by a code path that I read and that a test holds (section “The gate”). `scripts/check.sh` is green on the clean tree: 2 680 tests, `dashboard_ui` 49, the unit tests of the crate 29.

Two ratings to say plainly.

- Finding 1 is P1 by the definition of the level, “contradicts the specification”: a sentence of E4 is not met, and a build of the real `build.rs` shows it. Its weight is small: the build fails all the same, and the compiler names the file and the error of the system. It is the only finding that blocks, and it closes with a few lines and one test.
- Findings 2 and 3 are faults of the gate and of the bind that pass every test, while the code is right in each place. I rate them P3, as code review 1 of 150 rated statements that no test holds (its finding 7). If the rule of the launch, “any way through the gate is a P0”, is meant to reach tests that let a wrong gate pass, findings 2 and 3 are the ones to raise. They are additions to tests that exist, in files that the fix of finding 1 opens anyway; the same round can take them.

## Findings

### P1

1. **P1. A file of the pages that cannot be read does not fail the build “in the same way”.** `crates/pero-dashboard/src/embed.rs:228-253`. E4, last sentence: “A folder or a file that cannot be read fails the build in the same way, with the path and the error of the system.” The rule function looks at an entry with `symlink_metadata` only and never opens a file, so a file that the building user cannot read passes `plan`, the script writes its table, and the build then fails in the compiler at the `include_bytes!` of the generated `pages.rs`, not with the one `cargo::error=` line and not with the path below `pages`. Run with the real `build.rs` on a scratch `pages` folder whose `dist/secret.js` has the mode 000 (probe f, `target/cr1-160/probe.log`):

   ```
   error: couldn't read `…/probe/f-unreadable-file/pages/dist/secret.js`: Permission denied (os error 13)
    --> …/out/pages.rs:6:90
   error: could not compile `probe-f-unreadable-file` (lib) due to 1 previous error
   ```

   A folder of the mode 000 does what E4 says (probe g): `error: probe-g-unreadable-folder@0.0.0: the dashboard pages cannot be embedded: cannot read dist/locked/: Permission denied (os error 13)`. No unit test makes the rule function meet a real file or folder that it cannot read: `src/tests/embed.rs:296-308` builds `EmbedError::Read` by hand and holds only the form of the line.

   What closes it: (a) in `walk`, open every regular file before it is counted, for example `std::fs::File::open(folder.join(&name)).map_err(unread(shown.clone()))?` between the look at `kind.is_dir()` and the two limits, so that the error is `EmbedError::Read` with `dist/<path>` and the error of the system; (b) a unit test of the rule function on a built `pages` with one file of the mode 000, and one with a folder of the mode 000: each is an error whose text starts with `cannot read dist/<path>` and ends with the text of the system, and whose line is `cargo::error=the dashboard pages cannot be embedded: ` followed by that text. The test puts the modes back before its folder is removed. Under the user id 0 the system denies nothing: the test must say so and not pass silently.

### P3, for the backlog

2. **P3. Three faults in the comparisons of `Host` and `Origin` pass every test.** `crates/pero-dashboard/src/gate.rs:73` and `:85`; the lists of `src/tests/gate.rs:27-46` and `:55-65`, and of the frozen cases 13 and 16. G2 (“another name”), G3 (“another scheme, another name”). The code compares exactly. The tests hold the front end of each comparison (`127.0.0.1.example.com`, `localhost.`, `http://127.0.0.1:80.example.com`) and the back end only for `127.0.0.1` (`x@127.0.0.1:80`). So these pass all 29 and all 49: a `Host` name that only ends with `localhost` (fault H01), an `Origin` whose host only ends with the `Host` value (O03), and any seven bytes in place of `http://` (O01). Closes with values in the two lists of the unit tests: the hosts `xlocalhost` and `x.localhost:80`; the origins `http://x127.0.0.1:80`, `http://x.127.0.0.1:80` and `xttp://127.0.0.1:80`.
3. **P3. That `ui` binds no other address is held for `listen` only.** `crates/pero-dashboard/src/tests/command.rs:179-198`; `crates/pero-dashboard/src/serving.rs:113`. C1, D3, case 90. The test asserts the address of the listener that `listen` gives. A `ui` that binds `Ipv4Addr::UNSPECIFIED` itself and does not call `listen` (fault G11b) passes all 29 unit tests. Of the frozen cases only case 3 fails, on macOS and at the watchdog of 60 seconds, because macOS lets a wildcard listener take a port that is held on `127.0.0.1`; on Linux, the required check, the bind fails as case 3 expects, so nothing is expected to fail there. The statement rests on case 90, which I read: one bind, `serving.rs:86`. `notes.md` says the same (“held by a unit test for the bind, and by case 90 for the rest”). Two ways to hold it by a test: `ui` forms its line and its `info` record from `listener.local_addr()`, so that a wrong address fails the frozen cases 1 and 2 on both systems; or a unit test over the product sources (`include_str!`) that finds one `bind(`, in `listen`, the call of `listen` in `ui`, and none of `UNSPECIFIED`, `Ipv6Addr`, `SocketAddr`, `lookup_host`, `ToSocketAddrs` and `UdpSocket`.
4. **P3. B1 is held for five of the nine kinds of answer.** `crates/pero-dashboard/src/tests/serving.rs:346-427`; `crates/pero-dashboard/src/connection.rs:133-134`. B1; `notes.md`, “Faults that no case catches”. The unit test gives `respond` a counted body for a `Host` refusal, a key refusal, a `forbidden` and a `too_large`; the entry is held by `a_request_whose_body_breaks_spends_nothing` and case 9. A server that answers an `Origin` refusal without reading the body (B01b), or a page request, which is the 200, the 404 and the 405 (B01c), passes every test; no frozen case can tell on macOS. Closes in the same test: one request of twenty frames for each of an `Origin` refusal, `GET /<S>/`, `GET /<S>/nope` and `POST /<S>/`, each answered after seventeen frames.
5. **P3. The second half of N4 has no test.** `crates/pero-dashboard/src/serving.rs:196`; `src/tests/serving.rs:184-224`. N4: “it does not log it again before the number has been at most half the limit”. The unit test and case 42 use a limit of 2, where one connection less is already half. With the record armed again at every end of a connection (N02) all tests pass. Closes with a limit of 4: four open, one ends, a fifth is accepted, and there is still one record; two more end, two are accepted, and there are two.
6. **P3. Statements that only reading holds.** The code is right in each place; a fault that breaks it passes every test.
   - N5, `connection.rs:133`: with `keep` always true (B03) the bytes of a body that is not forwarded stay in memory. `read_body` can be called by a unit test with `keep` false.
   - Z1, `serving.rs:244-246`: without `biased` (Z03) a stop that is complete at the call may come after an `accept`. Unit case 62 has no connection waiting. A source of the test that has one ready, and `asked == 0` after the return, holds it; without `biased` the order is random, so such a test fails for the fault in most runs and never for the right code.
   - Z3, `serving.rs:281`: with `abort_all()` and no wait (Z02) the tasks are ended only after `serve_from` has returned. `Rc::strong_count` of the shared state right after the return holds it.
   - F7, `connection.rs:203`: the status 600 is passed on with `200..=600` (F05); case 49 uses 642 and 999, case 29 stops at 599.
   - M1, `connection.rs:67`: with half the limit (M01) a head between 8 193 and 16 384 bytes is refused; case 36 sends 20 000 bytes, no test sends a head just below the limit.
   - Not seeded: the arm `serving.rs:273`, which collects ended tasks. Code review 1 of 150 found the same arm unheld there (its V35).
7. **P3. Unit cases 60 and 62 wait for `ui` without a bound.** `crates/pero-dashboard/src/tests/command.rs:79-88` and `:162-171`. `CLAUDE.md`, “Tests and time”; finding 4 of code review 1 of 150. Both await `ui` directly, case 60 with a `shutdown` that never completes. A `ui` that swallows the error of the write, or does not look at `shutdown`, hangs the test binary and does not fail it. By reading; not run. `super::bounded`, which the other tests use, closes it.
8. **P3. Three edges that no statement and no test covers.** By reading the sources of `http` 1.6.0 and `hyper` 1.13.1; not run.
   - `http` drops a fragment from a request target before the gate sees it, so `GET /<K>#x` is the entry and `GET /<S>/index.html#x` the page, against the letter of G4 and P1 (“nothing is normalised”). Both need the key, and a browser sends no fragment: no way through the gate.
   - With `Expect: 100-continue`, `hyper` writes `HTTP/1.1 100 Continue` when the body is first asked for. That is no answer of section 5.2, but it is bytes before the body is read (B1) and without the headers of H1.
   - F6 passes on a status from 200 to 599 “unchanged”; what `hyper` does with a 204 or a 304 of the daemon that has a body was not examined. The daemon of 150 sends neither.
9. **P3. Four readings of the developer are in no document that decides.** `tasks/160-dashboard-ui-command/notes.md`, “Departures from the specification, and readings”, entries 2, 3, 4 and 7. `CLAUDE.md`, “Source of truth”. A session that may write `docs/open-questions.md` should record under `## 160-dashboard-ui-command`, as assumptions: `EmbedError` is written by hand because `build.rs` compiles the same file without a dependency; `src/embed.rs` allows dead code outside tests; `api` at the top of `dist` is refused also as an empty folder, and the name of a folder is checked like the name of a file; a `local_addr()` that fails after the bind is `UiError::Bind`. I rule on the first three below and accept all four.

## The gate (point 1)

The order of the checks is the order of G1: the form of the target (`gate.rs:108-114`), `Host` (`:117-120`), `Origin` (`:123-127`), the key (`:130-150`). Nothing before line 130 touches a key. Faults G12 and G12b, which move a check, fail case 17.

| Attacker | What stops it | Code | Held by |
| --- | --- | --- | --- |
| Another user of the machine who connects to the port | No key in the path: 403 with `KEY_TEXT`. Up to 32 connections for 30 seconds each, and nothing of the daemon | `gate.rs:142-150`; `serving.rs:241`, `:251`; `connection.rs:54-57` | Cases 6, 7, 39, 42; faults G05, G05b, G06, G07, G07c, K01, N01, N03 |
| A page of another site, a plain cross-site request | The browser sends its `Origin`, which is not `http://` and the `Host`: 403 with `ORIGIN_TEXT`, before a key is compared. No answer has a CORS header, so nothing is read either | `gate.rs:81-87`, `:123-127`; `answer.rs:36-48` | Cases 11, 16, 17, 18, 24; fault G03 |
| A forged `Host`, or two of them | Exactly one `Host`, compared exactly: 403 with `HOST_TEXT` | `gate.rs:65-77`, `:90-100`, `:117-120` | Cases 13, 14; faults G01, G02, H02, H03, H04. Finding 2 for a name that ends with `localhost` |
| DNS rebinding: a name of the attacker that was pointed at `127.0.0.1` | The `Host` is that name: refused by G2, whatever key the path holds | The same | Case 13 (`127.0.0.1.example.com`, `localhost.example.com:<p>`), case 17 |
| A form post | A browser sends `Origin` with a cross-site `POST`, the page's or `null`: refused by G3. A command that changes state is refused in any case (F3) | `gate.rs:123-127`, `:165-171` | Case 16 (`null`), case 25; fault G09 |
| An image or a script tag | A `GET` that may come without `Origin`: it needs the session key in its path, 403 without. With a leaked session key it gets a page, which is a public file of the dashboard, and nothing of the daemon: a command is `POST` only, `route` answers 405 | `gate.rs:142-150`, `:162-163` | Cases 6, 26 (a), 48 (b) |
| A WebSocket attempt | With the `Origin` of the page: refused by G3. The connection is served without upgrades, so no answer is 101 | `gate.rs:123-127`; `connection.rs:64-68` | Case 48 |
| A reader of the link, from the scrollback, the process list or the history, after it was opened | The link key is spent: 403 with `KEY_TEXT`, and the `warn` record once. `/<K>/` is no session path | `keys.rs:112-127`; `connection.rs:160-173`; `gate.rs:135-141` | Cases 6, 8, 47, unit case 71; faults G08, G08c, K01 |
| The same reader before the browser has used the link | Wins the session: the limit that the specification accepts (A1). The first user gets `KEY_TEXT`, and the terminal the `warn` record | `keys.rs:113-121` | Cases 8, 47 |

- **G6, the bytes.** Every failure of the key check ends in `answer::refused(Refusal::Key)` (`answer.rs:56-63`): one builder, the same headers in the same order (`answer.rs:36-48`). Case 6 compares all its refusals with each other, status, headers in their order and body; case 8 compares the spent link with an address without a key. The fallback of `answer.rs:71-73` cannot be reached, and it is the same answer.
- **G6, the work.** The head decides (`gate::plan`), the body is read (`connection.rs:134`), then `decide`. A failure of the key check is one `debug` record and the answer. The spent link is one call of `Link::enter` more and, once, the `warn` record; it is told apart only by the link key, which whoever sends it holds already. A request that `Host` or `Origin` refuses is decided before `key_matches` is called at all (D6).
- **How a key is compared.** `keys.rs:67-77`: the lengths first, then one pass over all 32 bytes that collects `ours ^ theirs` with `|=`, then `== 0` of one byte. No `==` of slices, no early return after the lengths. The length is no secret. `Keys` has no `PartialEq` (`keys.rs:17`). The callers cut the path by position and compare bytes (`gate.rs:135-147`): nothing is decoded, no case is folded. Faults: a longer path (G05, G05b), a shorter one (G06), a folded case (G07), the last byte ignored (G07c, unit case 69 only).
- **How the keys are made.** `keys.rs:26-32` and `:53-61`: the lower-case hexadecimal digits of the bytes 0 to 15 and 16 to 31. `ui` uses `entropy` for this and for nothing else (`serving.rs:114`); the crate has no other random source (grep).
- **The link works once, also when two requests race.** `Link::enter` (`keys.rs:112-127`) reads and sets a `Cell` with no `await` between, on the one thread of the runtime, and is called when the answer of a whole request is decided (`connection.rs:160`). Case 10 sends eight at once; faults G08 (opens twice), G08b (another method spends) and G08d (a broken request spends) fail.
- **No key in a record, an error or a header for the daemon.** The eleven calls of the `log` macros (`connection.rs:86`, `:88`, `:155`, `:165`, `:167`, `:209`, `:213`; `serving.rs:123`, `:127`, `:180`, `:265`) take a port, a limit, the name of a check, the name of a command, a status, the error of `accept`, and the error of `hyper`, whose `Display` is a fixed description. `UiError` holds a port and an error of the system. The target that `route` quotes and that `ClientError` names is the one behind `/<S>/api` (`gate.rs:159`). `Client::post` takes a target and a body and no header. The link key leaves in the line of C3 (`serving.rs:119`), the session key in the `Location` (`answer.rs:68-77`), and nowhere else. Faults G10a, G10b and G10c fail case 47, the first two also the unit test.

## Read-only and the forward (point 2)

- **The contract decides.** `gate.rs:162-175`: `route(method, target)` of `pero_contracts`, then `command.read_only`. The product files hold no name of a command (grep for the nineteen names: no match). Fault G09 fails cases 24, 25, 28, 30, 32 and 46 and two unit tests.
- **Nothing but a command is forwarded.** The only call of the client is `client.post(target, body)` (`connection.rs:202`), reached only through `Plan::Forward`, which only the last arm of `gate.rs:172-175` makes.
- **No header of the browser.** `post` has no parameter for one. Case 27 reads what the daemon receives: three headers of the client and the body.
- **The path cannot be bent.** The forwarded target is the request target without its first 37 bytes, and `route` accepts exactly `/v1/<name>`: a query, `..`, a doubled slash, a percent-encoding or another version is `unknown_command` (cases 26 (c), (e), (f)), an absolute form is refused by G1 (`gate.rs:108-111`, case 14 (e)), and a path that does not begin with `/<S>/` byte for byte never reaches `route`. So a forwarded target is always `/v1/<name>` of a read-only command. The two `get` calls that cut the path (`gate.rs:148`, `:159`) cannot fall between two bytes of a character: the 37 bytes before the cut are ASCII once the key has matched.

## Limits and the clock (point 3)

- **One request for a connection:** `keep_alive(false)` (`connection.rs:65`); cases 24 and 37.
- **32 connections:** `room` and the guard of `accept` (`serving.rs:241`, `:251`); a `Slot` is held by the task of the connection and counts down in `Drop` (`:191-201`). Cases 35, 42, 43; faults N01 and N03 fail both unit tests.
- **The two 30 seconds, by the clock that is passed in:** `connection.rs:54-57` from the time of the accept (`serving.rs:254`), dropped at `:138` when the request is whole, and `:143-147` when the answer is ready. The poll takes the connection first, then the sleep (`:73-82`). Faults T01, T02, A01 and A02 fail cases 40, 41 and 42.
- **Sizes:** the head by `max_buf_size(MAX_HEAD_BYTES)` (`connection.rs:67`), the body by `read_body` (`:102-118`), which stops at the first byte beyond the limit and keeps bytes only for a forward (`:133`). Fault B04, which reads on to the end, fails the unit test.
- **No time outside the clock:** `hyper` gets no timer and no date header (`connection.rs:64-68`); grep finds no `tokio::time`, `Instant` or `SystemTime`; the linter rejects them; the harness runs `ui` on a runtime without the time driver (HU1).
- **One thread:** `JoinSet::spawn_local`, `Rc`, `Cell`, `RefCell`, `Notify`; no `spawn_blocking`, no thread. The features of Tokio are `rt`, `net`, `macros` and `sync`.
- **A slow or silent client:** it holds a slot until `a + 30 s` when its request is not whole (case 39), and until `r + 30 s` when it does not take the answer (case 41). While a forward runs there is no limit, as T3 says; a client that leaves ends it (N3, case 35).
- **The stop does not wait:** `serving.rs:246`, first in a biased `select!`, then `connections.shutdown().await` (`:281`), which ends every task; a task that was ended has nothing to wait for. Case 45 stops with a forward and a half request open, with the clock not moved.

The pause after an error of `accept` (`serving.rs:249-250`, `:263-270`): a connection that ended before the error cannot end the pause early, because its signal is taken by the earlier arm of the same pass. Faults X01, X02 and X03 fail the two tests of unit case 63.

## The embedding and the build script (point 4)

`build.rs` reads the two folders that Cargo names (`:33`), lists `pages` through `embed::plan`, and writes one file, `OUT_DIR/pages.rs` (`:44`). It prints three `cargo::rerun-if-changed` lines and, for a fault, one line that always starts with `cargo::error=` (`:21-27`). It starts no process and has no dependency (`cargo tree -e build`: none).

The real `build.rs` as the build script of ten scratch packages under `target/cr1-160/probe/`, each with a `pages` folder of its own (`target/cr1-160/probe.log`):

| Probe | Result |
| --- | --- |
| No `dist` | Builds; `BUILT = false`, one entry from `not-built.html` |
| A built `dist` with a folder `.vite` | Builds; `BUILT = true`, the table sorted, `.vite` left out |
| `dist/index.html` is a link to a file | `error: …: the dashboard pages cannot be embedded: dist/index.html is neither a regular file nor a folder`, then `error: build script logged errors` |
| `dist/index.html` is a link to nothing | Builds as not built (E2: `test -f` is false) |
| A name with a space; `api` at the top; 257 files; a link below | Each one line of the same form, with the path, or with `dist` and the limit |
| A folder of the mode 000 | `…: cannot read dist/locked/: Permission denied (os error 13)` |
| A file of the mode 000 | The compiler fails, not the script: finding 1 |

A path inside the pages cannot leave the folder: the table is built from names that hold only ASCII letters, digits, `.`, `-` and `_` (`embed.rs:172-175`), links are refused and not followed (`:228-231`, fault E01), and at run time a page is an exact entry of the table (`pages.rs:34-40`); no file is opened. The caps are checked before a file is added (`embed.rs:242-248`; the unit test meets 256 files and 2 097 152 bytes exactly and passes each by one). The content types are the table of 5.4 (unit case 65). The headers of H1 are set by the one builder, `answer.rs:36-48`.

The four notes of the developer:

- **(a) Case 83.** No finding. The match in `src/answer.rs:32` is `'unsafe-inline'` inside the policy that H1 gives byte for byte. The four `println!` of `build.rs` (`:21`, `:22`, `:23`, `:26`) each print a `cargo::` line, which design review 2, minor 17, reads as no match. The other texts of the case have no match.
- **(b) `EmbedError` by hand.** No finding. E1 and section 8 give the build script no dependency, and E6 wants one function for the script and the tests, so the file cannot use `thiserror`. The type has `Display`, `Error` and its cause as the source, its fields hold the failing path, and it is in no public signature: the module is private and `lib.rs:28` exports only the two limits. The decision “Errors” speaks of what a library crate returns.
- **(c) `#![cfg_attr(not(test), allow(dead_code))]`, `embed.rs:11`.** No finding. The dead code is real: with the line removed (fault DC1) the library build warns for thirteen items, everything of the file but the two limits, and `-D warnings` would stop the check. They are alive in the build script and in the tests. `CLAUDE.md` forbids a crate an `allow` of its own for `async_fn_in_trait` only. Merged code allows `dead_code` the same way, with a written reason (`crates/pero-platform/src/group.rs:21-24`); this one has its reason in the two lines above it and is off in tests, so a test build still warns for what nothing uses.
- **(d) E4 read strictly.** Accepted: `api` at the top refused also as a folder, and the name of a folder checked like the name of a file, both fail closed and name the path. Not met in one place: finding 1.

## Lightness (point 5)

By reading. The crate has no `static`, no lazy value and nothing that runs before `ui` is called. `BUILT` and `FILES` are constants of the generated file, the bytes are `include_bytes!`, and a page answer is `Bytes::from_static` (`answer.rs:94-100`). What a process that never runs `pero ui` pays is the table of at most 256 entries (L3). Today `pero` does not link the crate at all (`cargo tree -p pero` does not name it); 162 changes that. `ui` starts no thread and no process, opens no file, reads no environment variable and holds no sleep while idle (case 38).

## The cases of kind C and R (point 6)

| Case | Result |
| --- | --- |
| 80 | `git diff main...HEAD -- Cargo.lock`: 14 lines added, no `[[package]]`. `pero-dashboard` in the list of `pero-acceptance`, and the list of `pero-dashboard`, eleven names |
| 81 | 40 files, all of section 9. Outside the crate, the acceptance crate and the task folder: `Cargo.lock`, `scripts/check.sh` and `docs/open-questions.md` (25 lines added, none removed). `git diff --exit-code 88c0196 HEAD -- tests/acceptance`: no difference |
| 82 | After the check: 2 files, 218 641 bytes (316 and 218 325), within 256 and 2 097 152. Both are newer than a marker made before the check (minor 20). `git status --short` is empty. No `ui/dist` |
| 83 | Only `answer.rs:32` and `build.rs:21`, `:22`, `:23`, `:26`: note (a) above |
| 84 | `cargo tree -p pero-dashboard -e normal --depth 1`: the ten crates of section 8. `-e build`: none |
| 86 | The diff adds one line and removes none. Line 23 is the line of section 9 byte for byte (`cmp`), directly below `(cd "$ui" && bun run check)`. No workflow file changed. Run in `target/`, it prints the message of SC1 and `exit 1`, and creates nothing |
| 90 | One bind in the product files, `serving.rs:86`, to `Ipv4Addr::LOCALHOST` and the port. No `Ipv6Addr`, `UNSPECIFIED`, `SocketAddr`, `lookup_host`, `ToSocketAddrs`, `UdpSocket`, and no `connect(` (grep). The crate reaches the socket only through `Client::post` |
| 91 | Holds: section “The gate” |
| 92 | The eleven calls are the texts of 5.3. The record of a spent link is written once (`keys.rs:114`). A connection that ends without a byte logs at `debug` or nothing |
| 93 | `connection.rs:102-118`: ends at the first byte beyond the limit; kept only for `Plan::Forward` |
| 94 | Section “Lightness” |
| 95 | Section “The embedding and the build script”; the three watched paths, `build.rs:21-23`; the function is `embed::plan`, which the unit tests call |
| 96 | No thread, process, file, environment variable or random source in `src/` outside `embed.rs`, which only the build script and the tests run (grep) |
| 97 | `serving.rs:240-284`: the waits are the `select!` and two sleeps of the clock; `shutdown` is the first arm at every pass, also the first; the tasks are ended and waited for before the return |

Cases 85 and 87 belong to the developer, 98 and 99 to the integration tester.

## Seeded faults (point 7)

Sixty faults, one at a time, each in one product file of `crates/pero-dashboard/src`. For each: the unit tests of the crate and the target `dashboard_ui` were built and run, each test binary under an alarm of 300 seconds; the file was restored with `git checkout -- <file>` and `git status --porcelain` was empty before the next. Without a fault: 29 and 49 passed. 47 faults fail at least one test, 15 of them a unit test only and 9 an acceptance case only. 13 pass both.

| Fault | Unit test that fails | Acceptance case that fails |
| --- | --- | --- |
| G01 no `Host` check | order of the checks; body first | 11, 13, 17, 24 |
| G02 the first of two equal headers is taken | order of the checks | 14, 16 |
| G03 no `Origin` check | order of the checks | 11, 16, 17, 18, 24, 48 |
| G04 an absolute target passes | order of the checks | 14 |
| G04b a target without `/` passes | order of the checks | 14 |
| G05 the session key as a prefix of a longer text | order of the checks | 6, 7 |
| G05b the link key as a prefix of a longer text | order of the checks | 6 |
| G06 a shorter text matches | order of the checks; case 69 | 6 |
| G07 the case of a key is folded | order of the checks; case 69 | 6 |
| G07c the last byte of a key is not compared | case 69 | none |
| K01 the link key opens the session area | order of the checks | 6 |
| G08 the link opens twice | case 71; record once; broken body; no record of a request | 8, 9, 10, 47 |
| G08b another method spends the link | case 71 | 9 |
| G08c the record at every refusal | case 71; record once | none |
| G08d a broken request spends the link | broken body | 9 |
| G09 a state-changing command is forwarded | routed without the key; body first | 24, 25, 28, 30, 32, 46 |
| G10a the session key in a `debug` record | no record of a request | 47 |
| G10b the target in a record | no record of a request | 47 |
| G10c the link key in a record at the start | none | 47 |
| G11 `listen` binds `UNSPECIFIED` | the listener is bound to the loopback address | 3, on macOS, at the watchdog |
| G11b `ui` binds `UNSPECIFIED` itself | **none** | 3, on macOS, at the watchdog; none expected on Linux |
| G12 the key before `Host` and `Origin` | order of the checks; body first | 17 |
| G12b `Origin` before `Host` | none | 17 |
| H01 a name that ends with `localhost` | **none** | **none** |
| H02 a name that starts with `127.` | hosts | 13 |
| H03 a name that starts with `localhost` | hosts | 13 |
| H04 a name that ends with `127.0.0.1` | hosts | 13 |
| O01 the scheme of `Origin` not compared | **none** | **none** |
| O03 the host of `Origin` compared as a suffix | **none** | **none** |
| B01a refusals answered before the body | body first | none |
| B01b an `Origin` refusal answered before the body | **none** | **none** |
| B01c a page request answered before the body | **none** | **none** |
| B01d errors of the API answered before the body | body first | none |
| B01e the entry answered before the body | broken body | 9 |
| B03 every body kept | **none** | **none** |
| B04 the body read to its end beyond the limit | body first | none |
| N01 no limit, the record still written | limit; limit of 0 | none |
| N02 the record armed at every end | **none** | **none** |
| N03 the limit plus one | limit; limit of 0 | none |
| T01 the sleep of the request kept during the forward | none | 40, 42 |
| T02 no sleep of the answer | body first | 41, at the watchdog |
| A01 the answer limit is the request time | none | 41, at the watchdog |
| A02 the request limit is the answer time | none | 42, at the watchdog |
| X01 every error of `accept` logged | case 63, first test | none |
| X02 a connection that ends does not end the pause | case 63, second test | none |
| X03 no pause | case 63, both tests | none |
| Z02 the tasks ended but not waited for | **none** | **none** |
| Z03 `shutdown` not looked at first | **none** | **none** |
| C01 the line in two writes | case 60 | none |
| U01 no record of the unbuilt pages | none | none: the pages are built in this tree; case 47 asserts the record where they are not |
| U02 the record of the unbuilt pages with built pages | none | 47 |
| P01 `HEAD` of a page answered as `GET` | none | 9, 23 |
| F05 the status 600 passed on | **none** | **none** |
| F06 the cause of a failed forward left out of the answer | none | 32 |
| M01 half the limit of the head | **none** | **none** |
| E01 a link in the pages is followed | case 68 | none |
| E02 a link at `index.html` is “not built” | case 68 | none |
| E05 `api` refused at any depth | case 68 | none |
| E08 the table not sorted | case 67 | none |
| DC1 the `allow(dead_code)` removed | none: 13 warnings of the library build | none |

The unit tests by their short names: “order of the checks” is `gate::the_checks_answer_in_the_order_host_origin_key`, “hosts” `gate::a_host_is_the_loopback_address_or_localhost_with_any_port`, “routed without the key” `gate::an_api_request_is_routed_without_the_key_and_forwarded_only_when_read_only`, “body first” `serving::a_request_is_answered_only_after_its_body_was_read`, “broken body” `serving::a_request_whose_body_breaks_spends_nothing`, “no record of a request” `serving::no_record_holds_anything_of_a_request`, “limit” `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit`, “limit of 0” `serving::a_limit_of_no_connection_is_a_limit_of_one`, “record once” `keys::the_record_of_a_spent_link_is_asked_for_once_whatever_the_method`, “the listener is bound to the loopback address” `command::the_listener_is_bound_to_the_loopback_address_only`.

The fault that binds another address was run only as `Ipv4Addr::UNSPECIFIED`, twice (G11 and G11b), only for these two test targets, and restored at once. The port was the port of each test: 0 everywhere but in the cases 2 and 3, which name a port that the system had just given to a listener of the test. In case 3 the wildcard listener of the faulty `ui` stayed on that port for the 60 seconds of the watchdog, behind the gate, and ended with the test binary.

### Statement by statement

A is an acceptance case, U a unit test of the crate, R what I read or ran. A fault in the last column failed the test named for the statement; **bold** marks a gap and its finding.

| Statement | A | U | R | Faults that confirm it, and gaps |
| --- | --- | --- | --- | --- |
| C1 | 1, 2 | the listener is bound (for `listen`) | case 90 | G11. **G11b: finding 3** |
| C2 | 3 | the listener is bound | | not seeded |
| C3 | 1, 2, 47 | 60, 62 | case 92 | C01, U02 |
| C4 | | 60 | | not seeded; finding 7 |
| C5 | 1, 44 | | the line is flushed before `serve_from` is called | |
| C6 | 32, 46 | | case 96 | |
| C7 | every case fixes the keys | | case 96 | |
| C8 | | 61 | | |
| K1 | 1, 4 | the keys are the digits | | |
| K2 | 4 | | case 91 | |
| K3 | 6 | 69 | case 91 | G05, G05b, G06, G07, G07c |
| K4 | 8 | | no clock is read for a key | |
| K5 | 47 | no record of a request | case 91 | G10a, G10b, G10c |
| B1 | 7, 28 (cannot tell on macOS) | body first; broken body | case 93 | B01a, B01d, B01e, B04. **B01b, B01c: finding 4** |
| G1 | 11, 14, 17 | order of the checks | | G04, G04b, G12, G12b |
| G2 | 11 to 15 | hosts; order of the checks | | G01, G02, H02, H03, H04. **H01: finding 2** |
| G3 | 11, 15, 16, 18, 48 | `an_origin_is_http_and_the_host`; order of the checks | | G03. **O01, O03: finding 2** |
| G4 | 6, 7 | order of the checks | | G05, G05b, K01 |
| G5 | 6, 8, 9, 10, 11, 47 | 71; record once; broken body | case 92 | G08, G08b, G08c, G08d |
| G6 | 6, 8 | | one builder, `answer.rs:56-63` | |
| P1 | 20, 21, 22 | the table of this binary | `pages.rs:34-40` | |
| P2, P3 | 22 | order of the checks | | |
| P4 | 20, 21 | | | |
| P5 | 23 | | | P01 |
| P6 | 20, 21 | | case 85, by the developer | |
| F1, F2 | 18, 26, 27, 48 | routed without the key | | |
| F3 | 25, 30, 32, 46 | routed without the key; body first | | G09 |
| F4 | 28 | body first | | |
| F5 | 25, 27, 30 | | one call, `connection.rs:202` | |
| F6 | 25, 27, 29, 30, 31 | | | |
| F7 | 49 | | | **F05, at 600: finding 6** |
| F8 | 32, 33, 49 | | | F06 |
| F9 | 26, 28 | routed without the key; body first | | |
| F10 | 27 | | only `HOST` and `ORIGIN` are read, `gate.rs:117`, `:123` | |
| H1, H2 | 18, 21, 24 | | case 83 | |
| H3 | 9, 23 | | | P01 |
| H4 | every case: no time driver (HU1) | | cases 83, 97 | |
| M1 | 36 | | | **M01, below the limit: finding 6** |
| M2 | 9, 36 | broken body | | G08d |
| M3, M4 | 36 | | case 92 | |
| N1 | 24, 37 | | | |
| N2 | 34 | | | |
| N3 | 35 | | | |
| N4, first half | 35, 42, 43 | limit; limit of 0 | | N01, N03 |
| N4, second half | | | `serving.rs:196` | **N02: finding 5** |
| N5 | | | case 93 | **B03: finding 6** |
| N6 | 48 | | | |
| T1 | 39, 42 | | | A02 |
| T2, T3 | 39, 40 | body first | | T01 |
| T4 | 41 | body first | | T02, A01 |
| T5 | 38, 39, 40 | 63 | case 97 | |
| X1, X2 | | 63, two tests | | X01, X02, X03 |
| Z1 | | 62 | case 97 | **Z03: finding 6** |
| Z2 | 44, 45 | a stop closes an open connection | case 97 | |
| Z3 | 44, 45 | a stop closes an open connection | case 97 | **Z02: finding 6** |
| L1 | 38 | | | |
| L2, L3 | | | cases 94, 96 | |
| L4 | 47 | no record of a request | case 92 | G10a, G10b, G10c |
| E1 | | | cases 84, 95 | |
| E2 | 19 | 66, 68 | probe | E02 |
| E3 | 19 | 65, 67 | probe | E08 |
| E4, the six faults | 19 | 68, three tests | case 82; probe | E01, E05 |
| E4, the last sentence | | the form of the line only | probe | **finding 1** |
| E5 | 19, 20, 47 | 66 | probe; case 85, by the developer | U02; U01 cannot be seen in a built tree |
| E6 | | 66, 67, 68 | case 95 | |
| E7 | 19 | the table of this binary | case 94 | |
| E8 | 20 | 70 | 22 lines, 834 bytes | |
| E9 | 20 | | case 82; the file is the block of 5.4 | |
| SC1 to SC3 | | | case 86 | |
| 5.1 | 3, 4, 5, 43 | 61 | the exports of `lib.rs:28-34` | |
| 5.2, 5.3 | 8, 24, 42, 47, 49 | 63, 71 | the texts, byte for byte | |
| 5.4 | 19 | 65 | | |
| 5.6 | 44 | 62 | | |
| HU1 to HU10 | the frozen harness | | unchanged since `88c0196` | |

## The three faults of the acceptance test author (point 8)

- **An answer before the body is read.** The unit test holds the statement, not one fault, for the answers it sends: it counts the frames that `respond` takes, three to the end for a `Host` refusal and seventeen of twenty for a key refusal, a `forbidden` and a `too_large`, and it fails for a server that answers refusals first (B01a), that answers its own errors first (B01d) and that reads on beyond the limit (B04). The entry is held by the other test and by case 9 (B01e). It does not hold B1 for an `Origin` refusal and for a page request (B01b, B01c): finding 4.
- **The limit of connections while the record is written.** The two unit tests hold the first half of N4 as a statement: they count the calls of `accept` of the source, and both fail for a server without the limit (N01) and for a limit of one more (N03). The assertion that nothing was accepted is made after fifty passes of the runtime; it can pass for a server that accepts later than that, it cannot fail for a right one, and both faults failed it here. The second half of N4 is not held: finding 5.
- **A listener on `0.0.0.0`.** The unit test holds one fault, another address inside `listen` (G11). A bind elsewhere passes it (G11b): finding 3. The notes of the developer say this correctly.

## What ran

All on this Mac, in the task worktree. Nothing ran as root, no signal was sent, no server was started by hand, no browser, no connection to another host.

- `scripts/check.sh`, once, on the clean tree: green, exit code 0. 60 `test result` lines, 2 680 passed, 0 failed, 0 ignored; `dashboard_ui` 49 passed; the unit tests of `pero-dashboard` 29 passed. Vite 8.4.6 wrote `pages/dist/index.html` (316 bytes) and `pages/dist/assets/index-oqDv7z3f.js` (218 325 bytes). `git status --porcelain` was empty afterwards.
- `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning.
- The sixty faults and the run without one: 61 builds of the two test targets and 61 runs of each test binary. No test failed that the fault of its run does not explain.
- The ten builds of the probe of the build script.
- The commands of the cases 80 to 84 and 86, and the greps of the sections above.

## What did not run

- **Linux.** Nothing of this task has run there; only the linter was run for the Linux target. Case 87 is the first run.
- **A browser**, and `pero ui` as a command: it is not wired into the binary (162), and no server was to be started by hand.
- **The unbuilt state** of this worktree (case 85 is the developer's): it cannot be reached again without removing files. The probe showed the unbuilt branch of the build script on a scratch package.
- **A release build.**
- **A fault that hangs the unit tests** (finding 7), and the three edges of finding 8: by reading only.

## What the first run on Linux could break

The frozen expectation most at risk is **case 41**: it needs a loopback connection without a reader to take less than 16 MiB. With the default limits of Linux for the two buffers of a connection, a few megabytes each, the write stops well before that, so I expect it to pass; a system with larger limits makes the first wait of the case run into the watchdog. Then **case 3**: a second bind of a port that a listener of the test holds must fail. On Linux it does, also with the address reuse that Tokio sets, because the first socket listens. Then **case 7**: the server reads the whole body of `MAX_REQUEST_BYTES + 1` bytes before it answers (`connection.rs:102-118`), so nothing is left unread that could reset the connection. Cases 14, 36, 37, 48 and 49 rest on `hyper` alone. One thing is weaker on Linux than here: a `ui` that binds the wildcard address fails nothing there (finding 3).

## Leftovers and the state of the tree

- The tree is clean. No file differs from `a307227` but this review; every seeded fault was restored and confirmed with `git status --porcelain`.
- `crates/pero-dashboard/pages/dist` was written by `scripts/check.sh` alone, never by hand. It is ignored by git.
- No process of mine is left: `pgrep -fl "dashboard_ui|pero_dashboard"` finds nothing.
- `target/cr1-160/`, 1.6 MB, ignored by git, can only be removed with `rm` and stays: `check.log`, `clippy-linux.log`, `probe.log`, `more.out`, the four `summary-*.txt`, the scripts `mut.py`, `faults.py` and `probe.py` with `__pycache__/`, the logs of the faults in `m/`, the ten scratch packages in `probe/`, and six small files of the cases of kind C (`stat.txt`, `changed.txt`, `check-marker`, `status-before-check.txt`, `line23.txt`, `spec-line.txt`). The build output of the probe, `target/cr1-160/probe/target`, was cleared with `cargo clean`.
