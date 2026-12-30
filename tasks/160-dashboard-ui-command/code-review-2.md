Verdict: approved

# Code review 2 of 160-dashboard-ui-command

Step 4, iteration 2 of at most 5. Reviewed: `git diff cac818a HEAD` at `9e0f501`, one commit, 8 files, 773 lines added and 23 removed. Of the product it changes three lines of `src/embed.rs` and the visibility of two items of `src/connection.rs`; the rest is unit tests, one entry of `docs/open-questions.md` and the notes. Finding 1 of review 1, the only one that blocked, is closed. No P0, P1 or P2 is open. Five P3 findings go to the backlog.

I found no way through the gate. No product line of the gate, the keys or the bind changed, every gate fault of review 1 was run again and fails a test, and each of them now fails a unit test. `scripts/check.sh` is green on the clean tree: 2 689 tests, `dashboard_ui` 49, the unit tests of the crate 38.

Two things to say plainly, before the details.

- **Frozen case 41 failed twice, in runs with several copies of `dashboard_ui` at once** (finding 10). The client got the whole answer of 16 MiB although the clock had passed the answer time. 2 of 463 runs of the whole target on the clean tree; none of the runs alone, and not the check. I rate it P3 and ask the main session for a separate task, for three reasons: `CLAUDE.md`, “Tests”, calls a test that fails and then passes without a code change flaky and not a finding; the complete cure is in a frozen test, which the developer may not touch; and the cause is my reading, not proven by a run. Read to the letter, T4 is not met in those two runs, which would be P1; the finding says why I do not read it so, and what the product could still do.
- **My own runs disturbed the machine for some seconds.** The runs with copies at once used up the ephemeral ports: at 07:39:59 and 07:40:00 local time six of my runs failed with `Can't assign requested address (os error 49)`. A test of another session that failed at about that time with this error on `127.0.0.1` failed because of my runs. The other runs with copies at once were at 07:33:51 to 07:34:16 and at 07:37:08 to 07:37:20; my logs show no such error there. I ran no copies at once after I saw it.

## The findings of review 1

| Finding | Level | Now | By what |
| --- | --- | --- | --- |
| 1, E4: a file that cannot be read | P1 | **closed** | The real `build.rs` on a scratch `pages` folder: one `cargo::error=` line for a file of the mode 000 (section “The open in `walk`”). The unit test fails without the open (fault E09), with the wrong path (E10) and when a `.` part is opened (E11) |
| 2, `Host` and `Origin` compared exactly | P3 | **closed** | H01, O01 and O03 fail `gate::a_host_is_…` and `gate::an_origin_is_…` |
| 3, no other address for `ui` itself | P3 | **closed**, as far as a test over the sources holds it | G11b and G11e fail `command::the_product_sources_hold_one_bind_…`. What the test does not hold stays with case 90 (section “The test over the sources”, finding 13) |
| 4, B1 for every kind of answer | P3 | **closed** | B01b, B01c and the new B01f fail `serving::every_kind_of_answer_waits_for_the_body` |
| 5, N4, second half | P3 | **closed** | N02, and the new N02b and N02c, fail `serving::reaching_the_limit_is_logged_again_…`: the test holds “at most half” from both sides |
| 6, statements that only reading holds | P3 | **partly**: Z1, Z3, M1, F7 at 600 and N5 in `read_body` are held now. Open: N5 in `respond`, and the arm that collects ended tasks | Z03, Z02 and Z02b, M01 and M01b, F05 and F05c, B03b fail a unit test; B03 and J01 pass both test sets (finding 11) |
| 7, unit cases 60 and 62 wait without a bound | P3 | **closed** | By reading: both calls of `ui` are inside `bounded` (`src/tests/command.rs:82-94`, `:170-182`) |
| 8, three edges | P3 | **open**, unchanged | Finding 14 |
| 9, four readings in no deciding document | P3 | **closed** | `docs/open-questions.md:699` (section “The entry of `docs/open-questions.md`”) |

## Findings

All P3, for the backlog. The numbers go on from review 1.

10. **P3, for a separate task. Frozen case 41 can fail under load: the answer is not cut.** `tests/acceptance/tests/dashboard_ui/time_limits.rs:115-120`; `crates/pero-dashboard/src/connection.rs:71-82`. T4; test case 41; `CLAUDE.md`, “Tests” (a flaky test) and “Tests and time” (“never depends on how long something takes”).

    What I saw: on the clean tree `time_limits::case_41_…` failed twice at `time_limits.rs:120` with `16777585 bytes`, which is the head of the answer and all 16 777 216 bytes of its body. Both failures were in runs of the whole target with several copies at once: one of 48 runs with six or twelve at once, one of 84 runs with three at once (`target/cr2-160/load/dashboard_ui.at-once-6.0.3.log`, `target/cr2-160/load41/more-all-x3.6.2.log`). In all: 2 of 463 runs of the whole target; 0 of 19 runs alone; 0 of 520 runs of case 41 alone or of the group `time_limits::`, also with 8 and 24 copies at once; and no failure in the check or in the fault runs in which the case is expected to pass. The case and the product lines are those of review 1, which ran no copies at once: this is not new in this iteration.

    The cause, by reading; no run proves it. After `ui.clock.advance(secs(20))` the test reads at once (`x.rest()`), so from that moment the socket takes bytes again. The task of the connection polls the connection first and looks at the sleep only when the connection waits (`connection.rs:73-81`), and `hyper` writes for as long as the socket takes bytes (`proto/h1/io.rs:289-309` of hyper 1.13.1). Usually the server fills the socket faster than the test empties it: the write waits, the sleep is looked at, and the answer is cut. When the thread of the server runs late or slowly, which is what load does, the reader stays ahead, the whole rest of the answer is written in one pass, the connection ends, and the sleep is never looked at. That pass is either the one that the sleep woke, or the one in which the answer became ready, if the clock moved while it was still writing; I cannot tell which it was. The first wait of the case had ended both times, so the answer was ready and not written in full when the clock moved: the fact of the system that the case names (a connection without a reader takes less than 16 MiB) held.

    Why P3 and not more. With a real clock this is an answer that ends within one pass of the task after its time. No client can tell that from a late wake-up, and no slot is held longer, because the connection ends in that pass either way. It shows only where a test moves the clock by twenty seconds and reads in the same instant. Read to the letter, T4 (“When the sleep completes first, the connection is closed, whatever part of the answer was written”) is not met in those two runs, and that would be P1. I do not read it so: on one thread a sleep cannot end a pass that is running. What the product could still do is the second part below. `CLAUDE.md` calls a test that fails and then passes without a code change flaky and not a finding, and asks for a separate task.

    What closes it, in two parts that a separate task can take together:
    - The frozen case, through specification review: nothing reads while the server decides. One way: the case gives `ui` a limit of one connection and asks for `g` before `x.rest()`. `g` is accepted only when the connection of `x` has ended (N4, as cases 42 and 43 use it), and until then nobody reads, so the server cannot write on. This is complete: it also covers a clock that moves during the pass in which the answer became ready.
    - The product, `connection.rs:73`: look at the sleep before the connection is polled, and again after it as now, so that a time limit that has passed ends the connection before another byte is read or written. As a seeded change, restored like the faults (`R01` in `target/cr2-160/faults2.py`), it passes all 38 unit tests and all 49 cases, one run each. It closes the pass that the sleep woke and not the pass in which the answer became ready, so by itself it makes the failure rarer and does not end it. A unit test can hold it without a race: a peer that has read what is there, the clock moved past the answer time, and the peer then gets no further byte.
11. **P3. Left of finding 6 of review 1: two statements that only reading holds.**
    - N5 in `respond`, `crates/pero-dashboard/src/connection.rs:136`. With `let keep = true` (fault B03) every test passes: `read_body` is held now, the choice of `respond` is not. Case 93 reads it, and I read it again: only `Plan::Forward` keeps the bytes. A test needs the choice as a function of its own, such as `fn kept(plan: &Plan) -> bool`.
    - The arm that collects ended tasks, `crates/pero-dashboard/src/serving.rs:273`. Without it (fault J01, seeded this time) every test passes. Its comment says that no rule of the server hangs on it; the memory of a long session does: a task that has ended stays in the `JoinSet` until it is collected, so a `ui` that runs for days would keep something for every connection it ever served. Same arm, same state as in 150.
12. **P3. The lower end of F7 has no test.** `crates/pero-dashboard/src/connection.rs:206`; `src/tests/serving.rs:880-885`; frozen case 49. F7, N6 (“no answer has the status 101”). With `(100..=599)` (fault F05b) every test passes. The specification says that of the statuses outside the range `hyper` hands on those from 600 to 999; by reading `proto/h1/role.rs:1311-1318` of hyper 1.13.1, its client drops 100 and 102 to 199 and hands on 101 with an empty body. The code refuses it, correctly. Not run; the daemon of 150 never answers 101. Closes with one more row in the forward test: `101 Switching Protocols` is `internal`, with its `warn` record.
13. **P3. The test over the product sources sees a new module only when it is declared as `mod x;` in `lib.rs`.** `crates/pero-dashboard/src/tests/command.rs:227-238`. C1, D3, case 90. The list of files is checked against the lines of `lib.rs` that start with `mod ` and end with `;`. A module declared as `pub(crate) mod x;`, a module declared inside another file, and a file taken in with `#[path]` or `include!` are not counted, and what they hold is not scanned. Nothing of the kind exists today (`pages.rs:16` includes the generated table, which holds only the pages). Closes by taking a visibility off the front of the line, and by refusing `mod `, `#[path` and a second `include!` in the scanned files.
14. **P3. Finding 8 of review 1 is unchanged**: a fragment in the request target, `Expect: 100-continue`, and a 204 or 304 of the daemon with a body. None was examined further, by the developer or by me.

## The open in `walk` (point 1)

`crates/pero-dashboard/src/embed.rs:242-244`: one statement, where review 1 asked for it, after the look at `kind.is_dir()` and before the two limits.

**The real build script.** As in review 1, scratch packages under `target/cr2-160/probe/` name the real `crates/pero-dashboard/build.rs` as their build script, which includes the real `src/embed.rs`; each has a `pages` folder of its own (`target/cr2-160/probe.py`, output in `probe.log` and `probe-2.log`). Twenty packages this time:

| Entry below `dist` | What Cargo shows |
| --- | --- |
| A file of the mode 000, at the top and below `assets/` | `error: probe-f-file-000@0.0.0: the dashboard pages cannot be embedded: cannot read dist/secret.js: Permission denied (os error 13)`, and the same with `dist/assets/secret.js`. **This was the compiler error of finding 1** |
| `index.html` of the mode 000 | `cannot read dist/index.html: Permission denied (os error 13)` |
| A file of the mode 200 | `cannot read dist/writeonly.js: Permission denied (os error 13)` |
| A folder of the mode 000 | `cannot read dist/locked/: Permission denied (os error 13)`, as before |
| A folder of the mode 400, which lists and does not let through | `cannot read dist/listed/x.js: Permission denied (os error 13)` |
| A link: at `index.html`, below a folder, to a file outside `dist` that cannot be read, to a folder outside `pages` | `dist/<path> is neither a regular file nor a folder`, each time: never opened, never followed |
| A named pipe | `dist/pipe.js is neither a regular file nor a folder`. The build did not wait: the open is reached only for a regular file (`embed.rs:229-231`) |
| A file and a folder of the mode 000 whose names start with `.` | The build passes; the table holds the two pages |
| Not built; built | The build passes, with the one page and with the two pages |

Each refusal is the one line that E4 asks for, followed by Cargo's own `error: build script logged errors`, as for every fault of E4.

**The order.** E4 gives no order among the faults of one entry; it asks for “the first fault that it finds”. The names are taken in sorted order, and for one name the order is: UTF-8, the kind, the characters, `api`, then for a folder its content and for a file the open, the number of files, the bytes. So a file that cannot be read and has a refused name is reported by its name (`dist/my file.js has a character …`, `dist/api has the name api …`), a file that cannot be read and is the 257th, or is larger than the limit, is reported as unreadable, and of a file that cannot be read and a link that sorts after it, the file answers. Every line names a fault that is there. No finding.

**Does the open add anything unwanted?**
- *A file opened and not closed:* no. The `File` is a temporary of the statement and is dropped at its end; at most one is open at a time, and at most 257 are opened before the limit of files answers.
- *A link followed out of the folder:* no. The open is reached only for an entry that `symlink_metadata` called a regular file, and every folder on the way was looked at the same way. An entry that is swapped for a link between the look and the open would be followed, and nothing would be read from it. That is no boundary: whoever can write into the source tree during a build can write the page itself.
- *What was opened and what `include_bytes!` reads later:* there is a gap, and it does not matter for a build script. The script and the compiler run as one user in one build; the same gap was there before for the kind and for the size. A file that changes in between is embedded as the compiler finds it, or fails in the compiler as before, and Cargo runs the script again at the next build because `pages` changed.
- One thing I looked at beside the change: a `dist` folder that itself cannot be read is “not built” (`embed.rs:185`; probe `o-dist-000`: the build passes with the one page). That is E2 by its letter, “what `test -f` says”, and the line of section 9 in `scripts/check.sh` refuses such a tree. No finding.

## The visibility in `connection.rs` (point 2)

`Read` and `read_body` went from private to `pub(crate)` (`connection.rs:93`, `:102`), so that the unit test of N5 can call `read_body`. No finding. The module `connection` is private in `lib.rs`, and `lib.rs` did not change (`git diff cac818a HEAD -- crates/pero-dashboard/src/lib.rs` is empty): nothing is reachable from outside the crate that was not before, and the interface of section 5.1 is as it was. Inside the crate, `respond`, `connection` and `Shared` of the same file were `pub(crate)` already. No behaviour changed: the signature was only broken into four lines.

## The test over the sources (point 3)

`command::the_product_sources_hold_one_bind_and_it_is_the_loopback_address`, `src/tests/command.rs:214-288`. It takes the eight product files with `include_str!`, so it reads the sources that were compiled with it.

**What it holds.** In those eight files the text `bind(` occurs once, and it is `TcpListener::bind((Ipv4Addr::LOCALHOST, port))` inside `listen`. `ui` holds `let (listener, port) = listen(args.port).await?;`, calls `listen` once, and hands that listener to the one call of `serve_from`. None of the files holds `UNSPECIFIED`, `Ipv6Addr`, `IpAddr`, `SocketAddr`, `lookup_host`, `ToSocketAddrs`, `UdpSocket`, `TcpSocket`, `from_std`, `0.0.0.0`, `[::` or `connect(`. Together with the older test, which asks the listener of `listen` for its address, this holds C1 for an honest change: whoever makes `ui` listen elsewhere has to write one of these texts. It binds nothing, so it is the same on Linux, where no frozen case fails for a wildcard listener. It fails for a second bind of any address: G11b, and G11e, a second bind of the loopback address in `ui`, which I seeded so that no wildcard listener was needed to see it.

**What it does not hold.** It is a test of texts, not of behaviour.
- A listener that another crate makes: a function of `pero-api`, `hyper-util` or a new dependency that binds for the caller. The texts of the test are searched in this crate only.
- A module that the list does not have (finding 13), and `build.rs`, which is outside the list and runs only at build time.
- A listener from a descriptor (`From<OwnedFd>`), which needs no `bind(` in this crate.
- Anything written to avoid the texts, such as a call through a renamed function.

It is also a detector of change: a comment that holds `bind(`, or a sixth use of the name `TcpListener`, fails it. That is the right side to fail on.

**Case 90 still carries the rest**, and I read it again: the product files are the eight of the list and `build.rs`; the only bind is `serving.rs:86`; the only other use of the listener is `accept` (`serving.rs:152`); the crate has the ten dependencies of section 8 and reaches the socket only through `Client::post`; `build.rs` opens no socket.

## The entry of `docs/open-questions.md` (point 6)

`docs/open-questions.md:699`, the last entry of the section `160-dashboard-ui-command`. It is a question (“the specification does not say how …, whether …, how far …, and what …”) with four numbered assumptions, in the form of the entries above it. The four are the four of finding 9, and its last sentence, that the code reviewer accepted all four, is true.

None needed the designer.
1. `EmbedError` written by hand: forced by E1 (a build script without a dependency) and E6 (one function for the script and the tests). The type is in no public signature and has the form that “Errors” asks for.
2. Dead code allowed in `src/embed.rs` outside tests: a matter of the code, with the reason next to the line, as `pero-platform` does it.
3. E4 read strictly for folders: the stricter of two readings of sentences the designer wrote, in a build script, and it can only refuse more. It differs from the other reading only for a folder without a file in it, which Vite does not write; section 12 of the specification already tells other tasks that nothing at the top is named `api`.
4. A `local_addr()` that fails after the bind is `UiError::Bind`: no new variant, and the message is true.

## Seeded faults (point 4)

My own faults of review 1, byte for byte from `target/cr1-160/faults.py`, and sixteen new ones (`target/cr2-160/faults2.py`), driven by `target/cr2-160/mut.py`. One at a time in one product file: the fault is written, the unit tests of the crate and `dashboard_ui` are built and run, each test binary under an alarm of 300 seconds, the file is restored with `git checkout -- <file>`, and `git status --porcelain` is empty before the next. All five batches ended with a clean tree. The logs are in `target/cr2-160/m/`, the results in `summary-a.txt` to `summary-e.txt`.

**All 60 faults of review 1 ran again**, not only the 13 and the gate faults: the other 21 cost three minutes. For every one of them the frozen cases that fail are exactly those of review 1, and no unit test that failed then passes now.

- **Of the 13 that passed both test sets, 10 fail a unit test now**: O01, O03, H01, B01b, B01c, N02, Z02, Z03, F05, M01. Three still pass both: B03 (finding 11), U01 (it cannot show in a tree with the built pages) and DC1 (no fault of behaviour).
- **Every gate fault fails a unit test now**: the three of the 13 (H01, O01, O03) and the other 26. Of the 26, the three that failed only a frozen case in review 1 do too: G10c, G11b, G12b.
- **The other six that failed only a frozen case fail a unit test now**: T01, P01, U02, A01, A02, F06.
- So of the 60, 57 fail a unit test (38 in review 1), and none passes that was caught before.
- **Of the 16 new faults, 14 fail a unit test.** J01 and F05b pass both test sets (findings 11 and 12).

The two wildcard faults, G11 and G11b, ran against the unit tests of the crate only (E12 too, which is a fault of the build rules that no frozen case can see). There the listener on `0.0.0.0` lives for the two short cases that call `ui`, on a port that the system chose. Their frozen cases did not run again: the frozen tests and that product line are unchanged since review 1, where each of the two failed case 3 and no other case, on macOS, at the watchdog of sixty seconds.

One correction of `notes.md`, “The faults of the review, run again”; no finding. It counts G11b among the 13 and leaves U01 out; G11b failed case 3 in review 1. So 10 of the 13 fail a unit test now, not 11, and G11b is one of the nine that failed only a frozen case. And U02 does show in a built tree: it fails unit case 62 and frozen case 47.

| Fault | What | Review 1 | Unit tests that fail now | Frozen cases that fail now |
| --- | --- | --- | --- | --- |
| G01 | no `Host` check | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key`; `serving::a_request_is_answered_only_after_its_body_was_read` | 11, 13, 17, 24 |
| G02 | of two `Host` headers the first is taken | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 14, 16 |
| G03 | no `Origin` check | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key`; `serving::every_kind_of_answer_waits_for_the_body` | 11, 16, 17, 18, 24, 48 |
| G04 | a target in absolute form passes | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 14 |
| G04b | no look at the leading `/` | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 14 |
| G12 | the key checked before `Host` and `Origin` | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key`; `serving::a_request_is_answered_only_after_its_body_was_read` | 17 |
| G12b | `Origin` checked before `Host` | acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 17 |
| H01 | a `Host` name that ends with `localhost` | **passed both** | `gate::a_host_is_the_loopback_address_or_localhost_with_any_port` | none |
| H02 | a `Host` name that starts with `127.` | unit and acceptance | `gate::a_host_is_the_loopback_address_or_localhost_with_any_port` | 13 |
| H03 | a `Host` name that starts with `localhost` | unit and acceptance | `gate::a_host_is_the_loopback_address_or_localhost_with_any_port` | 13 |
| H04 | a `Host` name that ends with `127.0.0.1` | unit and acceptance | `gate::a_host_is_the_loopback_address_or_localhost_with_any_port` | 13 |
| O01 | the scheme of `Origin` not compared | **passed both** | `gate::an_origin_is_http_and_the_host` | none |
| O03 | the host of `Origin` compared as a suffix | **passed both** | `gate::an_origin_is_http_and_the_host` | none |
| G05 | the session key compared as a prefix (longer path part) | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 6, 7 |
| G05b | the link key compared as a prefix (longer) | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 6 |
| G06 | a key compared as a prefix (shorter) | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key`; `keys::case_69_a_key_matches_only_its_own_bytes` | 6 |
| G07 | keys compared without regard to case | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key`; `keys::case_69_a_key_matches_only_its_own_bytes` | 6 |
| G07c | the last byte of a key not compared | unit | `keys::case_69_a_key_matches_only_its_own_bytes` | none |
| K01 | the link key accepted as the session key | unit and acceptance | `gate::the_checks_answer_in_the_order_host_origin_key` | 6 |
| G08 | the link opens twice | unit and acceptance | `keys::case_71_a_spent_link_is_refused_and_only_the_first_refusal_asks_for_the_record`; `keys::the_record_of_a_spent_link_is_asked_for_once_whatever_the_method`; `serving::a_request_whose_body_breaks_spends_nothing`; `serving::every_kind_of_answer_waits_for_the_body`; `serving::no_record_holds_anything_of_a_request` | 8, 9, 10, 47 |
| G08b | another method than `GET` spends the link | unit and acceptance | `keys::case_71_a_spent_link_is_refused_and_only_the_first_refusal_asks_for_the_record`; `serving::every_kind_of_answer_waits_for_the_body` | 9 |
| G08c | the record of a spent link at every refusal | unit | `keys::case_71_a_spent_link_is_refused_and_only_the_first_refusal_asks_for_the_record`; `keys::the_record_of_a_spent_link_is_asked_for_once_whatever_the_method` | none |
| G08d | a request whose body breaks spends the link | unit and acceptance | `serving::a_request_whose_body_breaks_spends_nothing` | 9 |
| G09 | a command that is not read-only is forwarded | unit and acceptance | `gate::an_api_request_is_routed_without_the_key_and_forwarded_only_when_read_only`; `serving::a_request_is_answered_only_after_its_body_was_read` | 24, 25, 28, 30, 32, 46 |
| F09 | the session key in the target sent to the daemon | new | `gate::an_api_request_is_routed_without_the_key_and_forwarded_only_when_read_only`; `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 15, 24, 25, 27, 28, 29, 30, 31, 32, 34, 40, 41, 42, 45 |
| G10a | the session key in a `debug` record | unit and acceptance | `serving::no_record_holds_anything_of_a_request` | 47 |
| G10b | the target in a record | unit and acceptance | `serving::no_record_holds_anything_of_a_request` | 47 |
| G10c | the link key in a record at the start | acceptance | `command::case_62_a_stop_that_is_complete_at_the_call_ends_ui_after_its_line` | 47 |
| G11 | `listen` binds `UNSPECIFIED` | unit and acceptance | `command::the_listener_is_bound_to_the_loopback_address_only`; `command::the_product_sources_hold_one_bind_and_it_is_the_loopback_address` | not run (see above) |
| G11b | `ui` binds `UNSPECIFIED` itself, beside `listen` | acceptance | `command::the_product_sources_hold_one_bind_and_it_is_the_loopback_address` | not run (see above) |
| G11e | `ui` binds the loopback address itself, beside `listen` (no wildcard listener) | new | `command::the_product_sources_hold_one_bind_and_it_is_the_loopback_address` | none |
| B01a | refusals answered before the body | unit | `serving::a_request_is_answered_only_after_its_body_was_read`; `serving::every_kind_of_answer_waits_for_the_body` | none |
| B01b | an `Origin` refusal answered before the body | **passed both** | `serving::every_kind_of_answer_waits_for_the_body` | none |
| B01c | a page request answered before the body | **passed both** | `serving::every_kind_of_answer_waits_for_the_body` | none |
| B01d | errors of the API answered before the body | unit | `serving::a_request_is_answered_only_after_its_body_was_read`; `serving::every_kind_of_answer_waits_for_the_body` | none |
| B01e | the entry answered before the body | unit and acceptance | `serving::a_request_whose_body_breaks_spends_nothing`; `serving::every_kind_of_answer_waits_for_the_body` | 9 |
| B01f | `POST /<K>` answered before the body | new | `serving::every_kind_of_answer_waits_for_the_body` | none |
| B03 | `respond` keeps every body | **passed both** | **none** | none |
| B03b | `read_body` keeps the bytes whatever `keep` says | new | `serving::a_body_is_kept_only_when_it_is_asked_for` | none |
| B04 | a body read to its end beyond the limit | unit | `serving::a_body_is_kept_only_when_it_is_asked_for`; `serving::a_request_is_answered_only_after_its_body_was_read`; `serving::every_kind_of_answer_waits_for_the_body` | none |
| N01 | no limit of connections | unit | `serving::a_limit_of_no_connection_is_a_limit_of_one`; `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit` | none |
| N02 | the record armed again at every end of a connection | **passed both** | `serving::reaching_the_limit_is_logged_again_only_after_half_of_it_was_free` | none |
| N02b | the record armed again only below half the limit | new | `serving::reaching_the_limit_is_logged_again_only_after_half_of_it_was_free`; `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit` | none |
| N02c | the record never armed again | new | `serving::reaching_the_limit_is_logged_again_only_after_half_of_it_was_free`; `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit` | none |
| N03 | the limit plus one | unit | `serving::a_limit_of_no_connection_is_a_limit_of_one`; `serving::the_source_is_not_asked_for_a_connection_beyond_the_limit` | none |
| T01 | the sleep of the request kept during the forward | acceptance | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 40, 42 |
| T02 | no sleep of the answer | unit and acceptance | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599`; `serving::a_request_is_answered_only_after_its_body_was_read` | 41 |
| T03 | the sleep of the answer set before the forward | new | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 40, 42 |
| A01 | the answer has the request time | acceptance | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 41 |
| A02 | the request has the answer time | acceptance | `serving::a_connection_has_the_request_time_and_a_head_below_the_limit_is_served` | 42 |
| X01 | every error of `accept` logged | unit | `serving::case_63_errors_of_accept_pause_the_server_for_a_second_each_and_are_logged_once` | none |
| X02 | a pause not ended by a connection that ends | unit | `serving::case_63_a_pause_after_an_error_of_accept_ends_when_a_connection_ends` | none |
| X03 | no pause | unit | `serving::case_63_a_pause_after_an_error_of_accept_ends_when_a_connection_ends`; `serving::case_63_errors_of_accept_pause_the_server_for_a_second_each_and_are_logged_once` | none |
| Z02 | the tasks ended and not waited for | **passed both** | `serving::when_the_loop_returns_no_task_of_a_connection_is_left` | none |
| Z02b | the tasks neither ended nor waited for | new | `serving::when_the_loop_returns_no_task_of_a_connection_is_left` | none |
| Z03 | `shutdown` not looked at first | **passed both** | `serving::a_stop_that_is_complete_is_found_before_the_source_is_asked` | none |
| J01 | ended tasks not collected (`join_next` arm removed) | new | **none** | none |
| C01 | the line written in two calls | unit | `command::case_60_a_link_that_cannot_be_written_ends_ui_and_closes_the_listener` | none |
| F05 | the status 600 passed on | **passed both** | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | none |
| F05b | a status from 100 to 199 passed on | new | **none** | none |
| F05c | the status 599 refused | new | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 29 |
| F06 | the cause of a failed forward not in the answer | acceptance | `serving::a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599` | 32 |
| M01 | half the limit of the head | **passed both** | `serving::a_connection_has_the_request_time_and_a_head_below_the_limit_is_served` | none |
| M01b | twice the limit of the head | new | `serving::a_connection_has_the_request_time_and_a_head_below_the_limit_is_served` | 36 |
| P01 | `HEAD` of a page answered like `GET` | acceptance | `serving::every_kind_of_answer_waits_for_the_body` | 9, 23 |
| U01 | no record of unbuilt pages | **passed both** | **none** | none |
| U02 | the record of unbuilt pages when they are built | acceptance | `command::case_62_a_stop_that_is_complete_at_the_call_ends_ui_after_its_line` | 47 |
| E01 | a link below `dist` followed | unit | `embed::case_68_built_pages_that_cannot_be_embedded_are_refused_with_their_path` | none |
| E02 | a link at `dist/index.html` is "not built" | unit | `embed::case_68_built_pages_that_cannot_be_embedded_are_refused_with_their_path` | none |
| E05 | `api` refused at any depth | unit | `embed::case_68_built_pages_that_cannot_be_embedded_are_refused_with_their_path` | none |
| E08 | the table not sorted | unit | `embed::case_67_built_pages_are_the_files_outside_the_dot_parts_in_byte_order` | none |
| E09 | the open of `walk` removed | new | `embed::a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path` | none |
| E10 | the open reports the folder and not the file | new | `embed::a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path` | none |
| E11 | a file in a part that starts with `.` is opened too | new | `embed::a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path` | none |
| E12 | an unreadable folder reported with a wrong path | new | `embed::a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path` | not run (see above) |
| DC1 | the `allow(dead_code)` removed | **passed both** | **none** | none |

Of the 76 faults, 71 fail a unit test and 5 pass both test sets: B03 and J01 (finding 11), F05b (finding 12), U01 and DC1. “Review 1” says which test set caught the fault then; “new” is a fault of this review.

## The new tests (point 5)

**Time.** No new test reads real time, sleeps or starts a thread (grep for `sleep`, `Instant`, `SystemTime`, `std::thread` and `tokio::time` in `src/tests.rs` and `src/tests/`: only the sleeps of the clock). Time is a `ManualClock`: the tests move it and ask it for its pending sleeps and the next deadline. A wait is `until` or `bounded` of `src/tests.rs:79-105`, which give up after 100 000 passes of `yield_now` and read no time. Cases 60 and 62 are inside `bounded` now.

**Load.** A bound in passes is a bound on the work of the test's own thread. Every event that a new test waits for comes from that thread, which also runs the server and the stand-in for the daemon, or from the kernel (a loopback connection, a Unix socket in the temporary folder). No other process has to get the processor in time. In review 1 a give-up took 1.3 seconds on this machine. Run on the clean tree, the unit test binary passed all 38 in each of 147 runs: 30 alone, 5 with `--test-threads=1`, 40 as eight copies at once, 72 as 24 copies at once. `dashboard_ui` under the same treatment is finding 10; its failure is in a frozen case, not in a test of this iteration.

Two places that I read for a hidden dependence, and found none.
- The limit of the head: `hyper` refuses when its buffer holds 16 384 bytes without a whole head, whatever the sizes of the reads (`proto/h1/io.rs:174-244` of hyper 1.13.1), so 16 000 bytes pass and 20 000 do not, however the bytes arrive.
- `a_connection_has_…` sends its head of 20 000 bytes with one `try_write` and does not look at how much was taken (`src/tests/serving.rs:798`). A fresh loopback connection takes that in one write on macOS, and by reading on Linux too. If it ever took fewer than 16 384 bytes, the test would wait for an end that does not come and give up; it could not pass wrongly.

**Each new test holds its statement, not one fault.** The faults that I added from the other side of each statement fail the same tests: the record of N4 armed too late and never (N02b, N02c), `POST /<K>` answered before the body (B01f), `read_body` that keeps always (B03b), twice the limit of the head (M01b), 599 refused (F05c), tasks neither ended nor waited for (Z02b), the answer sleep set before the forward (T03), the session key in the target sent to the daemon (F09), a second bind of the loopback address (G11e), and three faults of the open (E10, E11, E12).

**The mode test leaves nothing behind when it fails halfway.** `src/tests/embed.rs:388-458`. Four seeded faults make it fail at four places: E09 and E10 while the file is locked, E11 while the file in the `.` part is locked, E12 while the folder is locked (`tests/embed.rs:449`). After each run no folder was left in the temporary folder of the system that was not there before, and nothing named `dist/locked` below it. The guard is declared after the folder of the test, so a failure drops it first and the mode is back before the folder removes itself. Under the user id 0 the test fails and says that the case cannot run there; it does not pass.

## What ran

All on this Mac, in the task worktree. Nothing ran as root, no signal was sent, no server was started by hand, no browser, no connection to another host. What my runs did to the ports of the machine is at the top.

- `scripts/check.sh`, once, on the clean tree at `9e0f501`: green, exit code 0. 60 `test result` lines, 2 689 passed, 0 failed, 0 ignored; `dashboard_ui` 49 passed; the unit tests of `pero-dashboard` 38 passed. Vite 8.4.6 wrote `pages/dist/index.html` (0.31 kB) and `pages/dist/assets/index-oqDv7z3f.js` (218.32 kB). `git status --porcelain` was empty afterwards.
- `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning.
- The 76 faults, the seeded change of finding 10 and a run without a change: 78 builds and runs of the unit test target, 75 of `dashboard_ui`. The run without a change: 38 and 49 passed.
- The twenty builds of the probe of the build script.
- The repeated runs on the clean tree. The unit test binary: 147, all green. `dashboard_ui`, the whole target: 469, of which 6 are void (the port error), 461 green and 2 with the failure of case 41. Case 41 alone: 280, green. The group `time_limits::`: 240, green. Measured afterwards with `netstat`: one run of the whole target leaves 264 sockets in `TIME_WAIT` for about thirty seconds, which is how runs with copies at once used up the ports.
- `git diff --exit-code 88c0196 HEAD -- tests/acceptance`: no difference. The branch changes nothing outside the crate, the acceptance crate and the task folder but `Cargo.lock`, `scripts/check.sh` and `docs/open-questions.md`, as in review 1 plus the one entry.

## What did not run

- **Linux.** Nothing of this task has run there; only the linter was run for the Linux target.
- **A browser**, and `pero ui` as a command (162). **A release build.** **The unbuilt state** of this worktree; the probe showed the unbuilt branch of the build script on a scratch package.
- **The frozen cases for the faults G11, G11b and E12**: see the section on the faults.
- **Anything that proves the cause of finding 10.** After the port error I ran no more copies at once, so I did not measure how often case 41 fails with the seeded change of the product; that it then passes in one run says only that the change breaks no test.
- **The status 101** of finding 12 and **the three edges** of finding 14: by reading only.

## What the first run on Linux could break

The frozen expectation most at risk is still **case 41**, now for two reasons: the fact of the system that it rests on, which is unverified there, and the race of finding 10, whose odds on Linux I cannot tell. Then **case 3** and **case 7**, as review 1 says. Of the new unit tests none stands out. The mode test needs a user that is not the user id 0: the hosted runner of GitHub is one, and a job that ran as 0 in a container would fail the test with its message, by design. The forward test binds a Unix socket in the temporary folder, whose path is short there. The test over the sources binds nothing.

## Leftovers and the state of the tree

- The tree is clean. No file differs from `9e0f501` but this review; every seeded fault and the seeded change were restored and confirmed with `git status --porcelain`.
- `crates/pero-dashboard/pages/dist` was written by `scripts/check.sh` alone, never by hand. It is ignored by git.
- No process of mine is left: `pgrep -fl "dashboard_ui|pero_dashboard"` finds nothing. The fault runs left no folder in the temporary folder of the system: its listing before them and after them holds the same `.tmp*` names.
- `target/cr2-160/`, 12 MB, ignored by git, can only be removed with `rm` and stays: `check.log`, `clippy-linux.log`, `probe.log`, `probe-2.log`, the summaries `summary-a.txt` to `summary-e.txt` and `fault-table.md`, the scripts `mut.py`, `faults2.py`, `probe.py`, `load.py` and `load41.py` with `__pycache__/`, the logs of the faults in `m/`, of the repeated runs in `load/` and `load41/` with their `*.out` files, the twenty scratch packages in `probe/`, and a few small files of mine (the outputs of the batches, three saved diffs, five listings of the temporary folder, the parts of this review). In `probe/` every mode is put back; it holds one named pipe, `probe/p-fifo/pages/dist/pipe.js`, and one file of 3 MiB. The build output of the probe was cleared with `cargo clean`.
- `target/cr1-160/` of review 1, 1.6 MB, stays as it was; this review read `faults.py` from it.
