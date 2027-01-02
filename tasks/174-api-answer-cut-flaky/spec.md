# 174-api-answer-cut-flaky: specification

Design iteration 1. Part: Assembly, the acceptance harness (crate `pero-acceptance`). Depends on 150 and 160, both merged. Base: main at `bffecbd`.

The task changes two frozen test cases and no code of the product. The numbers in this document are from runs of the design; `notes.md` lists every run, its command and its log.

## 1. Scope

The row of the board: case 51 of the target `api_server` (`time_limits::case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time`) failed once on Linux, at `tests/acceptance/tests/api_server/time_limits.rs:95` with `4194399 bytes`. Its twin, case 41 of the target `dashboard_ui` (same name, `tests/acceptance/tests/dashboard_ui/time_limits.rs:120`, `16777585 bytes`), failed once in a whole check on macOS, after two failures in 463 runs in the code review 2 of 160. Each time the answer arrived whole where the case expects it cut, and the case passed on the rerun. The design finds the cause for both, says whose fault it is, and closes the class.

In scope:

- The cause of the two failures, reproduced on macOS and on Linux (section 3), and the fact of the system that the two cases rest on, measured (section 4).
- One change of each of the two frozen cases, given as `frozen-change.diff`, for the design review to rule on (section 6).
- Every other test of the acceptance crate that moves a clock while the product runs beside it, or that leaves a connection or a pipe unread, with a verdict (section 8).
- How the fix is shown, in runs (section 9), and who does what in a task without a developer (section 10).
- Texts for the board (section 12).

Out of scope:

- Any change under `crates/`. The product is right under the reading of T4 that section 13 records as A1. What a stricter reading would ask of the product is a row of section 12, for the person to decide; the two cases of this task hold under both readings.
- The library of the harness, `tests/acceptance/src/`, and the support files of the two targets. Nothing in them changes.
- The sizes of the two answers, 4 MiB and 16 MiB (D4).
- The documents of 150 and of 160 (D7).
- The failures of other cases that the runs of this design met when four copies of a target ran at once on Linux: six cases of `dashboard_ui`, in three ways, and case 03 of `api_server`. They have causes of their own. Section 8.4 lists them, and section 12 has the rows for them.

## 2. What is there today

### 2.1 The rule that the two cases hold

The concept says nothing about a time limit of an answer. The rule is T4, with the same words in `tasks/150-api-server/spec.md` and in `tasks/160-dashboard-ui-command/spec.md`:

> T4. When the answer of a connection is ready, […] the server reads the clock once: `r`. Until the connection has ended, it holds one sleep, `sleep_until(r + limits.answer_timeout)`. When the sleep completes first, the connection is closed, whatever part of the answer was written.

Two more statements are used below. N6 of 150: at most `limits.max_connections` connections are open; while that many are open the server accepts none, further connections wait in the queue of the socket, and the server accepts again when an open one is no longer open. N4 of 160 says the same of `pero ui` and its listener. R4 of 150: the server does not limit the size of an answer; T4 limits how long a client may take to read it.

### 2.2 The product

`crates/pero-api/src/server/connection.rs`, lines 79 to 89, and `crates/pero-dashboard/src/connection.rs`, lines 71 to 81, are the same code. Every connection has one task, and everything runs on one thread. A *pass* is one poll of that task by the runtime.

1. In a pass the task first polls the connection of `hyper`. `hyper` reads what has arrived and writes the answer for as long as the socket takes bytes (`poll_flush` in `proto/h1/io.rs` of hyper 1.13.1). Tokio ends the turn of a task after 128 operations on its sockets.
2. Only when the connection has to wait does the task look at the sleep of the limit. A sleep that has completed ends the task, and dropping the connection closes it.

The comment at those lines gives the reason for the order: polling the connection first makes the request whole or the answer ready, so the sleep that is then looked at is the right one.

### 2.3 The two cases, as they are frozen

Both do the same, case 51 over the Unix socket with an answer of 4 194 304 bytes of body, case 41 over the loopback port of `pero ui` with one of 16 777 216 bytes:

1. Start the server in the test process, on a thread of its own, with `answer_timeout` 20 seconds and a `ManualClock`.
2. Connect `x`, send a request whose answer is large, and read nothing.
3. Wait until the clock shows a sleep until T(20): the answer is ready.
4. `clock.advance(secs(20))`, and in the next statement `x.rest()`, which reads until the connection ends.
5. Expect fewer bytes than the body has; then one more request, which must be answered.

### 2.4 The failures on record

| Case | Where | What |
| --- | --- | --- |
| 51 | Linux in a container (ubuntu 26.04, aarch64), inside a whole-workspace run | `time_limits.rs:95`, `4194399 bytes`: the whole answer, 95 bytes of head and 4 194 304 of body. The rerun passed 48 of 48. Never seen on macOS |
| 41 | macOS, twice in 463 runs of the whole target with several copies at once (160, code review 2, finding 10), and once in a whole check | `time_limits.rs:120`, `16777585 bytes`: the whole answer. Passed alone on the rerun, 49 of 49 |

## 3. The cause

### 3.1 In short

The cause is the same for both cases, and it is in the cases: **the test reads `x` in the statement after it has moved the clock.** Moving a `ManualClock` does not make the server act. It wakes the thread of the server, and not even that when the thread is in the middle of a pass. From that statement on two threads run at once: the test, which empties the socket, and the server, which has not yet looked at its clock. Whatever the test reads makes room, the pass of the server writes into the room (2.2, step 1), and when the test stays ahead for the whole rest of the answer, that one pass writes all of it. The connection then ends by itself, the sleep is never looked at again, the test has read the whole answer, and the case fails.

Usually the server is back at the socket before the test has emptied it: the write has to wait, the sleep is looked at, and the answer is cut. Load changes who is ahead. That is why both failures on record are from runs with other work beside them.

There are two ways into it. The counters of a scratch copy of the two servers tell them apart (section 3.3):

- **M1, a pass that is under way.** The clock moves while a pass of the connection is still writing: the pass in which the answer became ready, or a later one that the socket woke. No server on one thread can see the clock move inside a pass.
- **M2, the pass after the move.** The pass begins after the clock has moved, woken by the sleep or by the socket. It polls the connection first, and the reader, who is already reading, takes everything it writes.

The code review 2 of 160 (finding 10) read this cause from the code and said that no run proved it. The runs of section 3.3 prove it.

### 3.2 Why case 51 shows on Linux and case 41 on macOS

One write moves as many bytes as the socket takes at that moment, and one pass has at most 128 writes.

- A Unix socket on macOS takes 8 192 bytes. A pass can move at most 128 × 8 192 = 1 048 576 bytes, a quarter of the body of case 51, and then the sleep is looked at. So on macOS case 51 cannot fail this way. In 800 rounds of the frozen order the most that `x` read was 24 576 bytes.
- A Unix socket on Linux takes 219 264 bytes. The body of case 51 is 20 such writes. Seen: 102 whole answers in 8 000 rounds.
- A loopback TCP connection takes hundreds of kilobytes to megabytes per write on both systems, so the 16 MiB of case 41 fit into one pass on both. Seen on both.

### 3.3 What was reproduced

*A round* is the body of the case, run in a loop inside one test of a scratch copy (`notes.md`, “The probes”). *Whole* counts the rounds in which `x` read the whole answer, which is a failure of the case. *Threads* are threads that spin beside the loop in the same process.

macOS 27.3, arm64, 12 processors, other sessions building beside:

| Case | Order | Rounds | Beside | Whole | What `x` read otherwise |
| --- | --- | --- | --- | --- | --- |
| 51 | frozen | 300 | nothing | 0 | 8 192 (197), 16 384 (102), 24 576 (1) |
| 51 | frozen | 500 | 24 threads | 0 | 8 192 (428), 16 384 (72) |
| 51 | proposed | 24 800 | nothing, and 24 threads | 0 | exactly 8 192 in every round |
| 41 | frozen | 300 | nothing | 0 | 327 212 to 3 183 308 |
| 41 | frozen | 500 | 24 threads | **144** | 50 more rounds between 4 and 16 MiB |
| 41 | proposed | 300 | nothing | 0 | 327 212 to 2 928 576 |
| 41 | proposed | 700 | 24 threads | 0 | 523 404 to 2 372 768 |

Linux in a container: ubuntu 26.04, kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0:

| Case | Order | Rounds | Beside | Whole | What `x` read otherwise |
| --- | --- | --- | --- | --- | --- |
| 51 | frozen | 2 000 | nothing | **8** | 219 264 (1 939), the rest up to 2.8 MiB |
| 51 | frozen | 2 000 | 12 threads | **84** | 438 528 (1 844), 219 264 (46) |
| 51 | frozen | 2 000 | 24 threads | 0 | 438 528 (1 958), at most 1 315 584 |
| 51 | frozen | 2 000 | three copies of the target, which were over after 7 of the 38 seconds | **10** | 219 264 (1 908) |
| 51 | proposed | 8 000 | the same four | 0 | exactly 219 264 in every round |
| 41 | frozen | 400 | nothing | 0 | 2 634 240 (390); two rounds of 8.3 and 12.6 MiB |
| 41 | frozen | 400 | 12 threads | **45** | mostly 5.1 to 5.4 MiB |
| 41 | frozen | 400 | 24 threads | **27** | mostly 5.1 to 5.4 MiB |
| 41 | proposed | 1 200 | the same three | 0 | exactly 2 634 240 in every round |

Every whole answer had the number of bytes of the record: 4 194 399 for case 51, 16 777 585 for case 41.

The frozen targets themselves, as the check runs them: unchanged from the worktree, and with the change of section 6 from a scratch copy. The counts are the same for both. The last column counts failures of case 51 in `api_server` and of case 41 in `dashboard_ui`, and of no other case:

| Target | Where | Runs of each | Failures of the case, unchanged | With the change |
| --- | --- | --- | --- | --- |
| `dashboard_ui` | macOS, three at once beside a load program | 12, and 13 with the change | **1**: `time_limits.rs:120:5`, `16777585 bytes`, 48 passed and 1 failed | 0 |
| `api_server` | Linux, one at a time | 250 | 0 | 0 |
| `api_server` | Linux, four at once | 1 800 | **10**, each `time_limits.rs:95:5`, `4194399 bytes` | 0 |
| `dashboard_ui` | Linux, one at a time | 80 | 0 | 0 |
| `dashboard_ui` | Linux, four at once | 3 400 | **5**, each `time_limits.rs:120:5`, `16777585 bytes` | 0 |
| The one case by its exact name, alone in its process | Linux, one at a time and four at once | 2 000 of case 51, 1 000 of case 41 | 0 | 0 |

These are the two failures of the board, each with its message and its number, and each also on the system on which the board recorded it. The last row says where the failure does not show: a case that runs alone in its process has no other thread beside it. In a run of the whole target the other tests are those threads, and copies of the target at once add to them. The review of 160 saw the same: 0 of 520 runs of case 41 alone or with its group.

The runs with copies at once on Linux also met failures of other cases, which have causes of their own; section 8.4 lists them. And in the first of the four container runs, which holds 190 of the runs of `api_server` of each tree, every run also failed case 37 of that target, which calls `curl`: that container had none (`notes.md`).

**M1 and M2.** The scratch servers count how a connection whose answer was ready has ended: closed by the sleep, or ended by itself with the clock at or past the deadline, and in that case whether the sleep had ever been looked at before. A second scratch server looks at the clock before it polls the connection, which makes M2 impossible and leaves M1:

| Case, system, load | Whole with the server as it is | Whole with the server that looks first |
| --- | --- | --- |
| 41, macOS, 24 threads, 500 rounds | 144 (4 in the first pass, 140 in a later one) | 6 (5 in the first pass, 1 in a later one that was under way) |
| 51, Linux, 12 threads, 2 000 rounds | 84 (2 and 82) | 3 (all in the first pass) |
| 41, Linux, 12 threads, 400 rounds | 45 (5 and 40) | 4 (all in the first pass) |

So most whole answers come by M2 and a few by M1, and a change of the product alone makes the failure rarer and does not end it. The proposed order was also run against the server that looks first, on macOS with nothing beside: 300 rounds of case 51 and 200 of case 41, no whole answer.

**Only reasoned, not run:** that case 51 cannot fail on macOS (3.2: the bound of 128 writes is read from Tokio, the 800 rounds agree with it); what happens on Linux on x86-64, which is what GitHub runs (section 14).

### 3.4 What it is not

- **Not the amount a socket takes without a reader.** That amount is far below the two bodies on both systems (section 4), and in the proposed order, where nobody reads while the server decides, `x` reads exactly that amount and never more: 8 192 bytes in 24 800 rounds on macOS and 219 264 in 8 000 on Linux for case 51, 2 634 240 in 1 200 rounds on Linux for case 41.
- **Not a sleep that is armed late.** The case waits until the clock shows the sleep, and the server holds it from the moment the answer is ready.
- **Not a connection that outlives its limit.** In every run the connection of `x` ended in the pass in which the server first came to the socket after the clock had moved: closed by the sleep, or ended with its answer written.

### 3.5 Whose fault

The two cases. Each reads at the one moment at which the outcome depends on which of two threads runs first, which `CLAUDE.md`, “Tests and time”, forbids: a test “never depends on how long something takes”. The fix is in the cases (section 6).

The product is not at fault, with one reservation that is for the person. Read to the letter, T4 says that a connection whose sleep completes first is closed, and in M2 the sleep has completed, the pass writes on, and the connection ends with its whole answer. Read as A1 reads it (section 13), T4 is met: the server closes the connection at the first look at its sleep after the time has passed, and it looks at the end of every pass. The design takes A1, for three reasons:

- With a real clock nothing can be seen of the difference. The connection ends in the pass that the sleep woke, either way: closed, or complete. No client can hold a connection beyond that pass, because a pass ends after 128 writes at the latest and then the sleep is looked at. No slot of N6 is held longer.
- What the client gets in M2 is the answer it asked for, a moment after its time, in place of a cut answer.
- The letter cannot be met in M1 by any server on one thread, so the cases have to change under either reading.

If the person takes the letter, the deviation is minor (P3): it loses no data, holds no connection and no slot longer, and shows only where a test moves a clock by twenty seconds and reads in the same instant. The row for it is in section 12. It is not a limit that does not hold.

## 4. The fact of the system that the two cases rest on

**P.** A connection whose peer reads nothing takes fewer bytes than the body of the answer: a Unix stream socket fewer than 4 194 304 (case 51), a loopback TCP connection fewer than 16 777 216 (case 41).

The cases rested on P before this task, and case 41 said so. After the change P is the only thing of the system that they rest on, and both say so in a comment (D5). No case of this rule can do without P: an answer that the system takes whole is written and done, and nothing is left to cut (A2). What the change takes away is the other dependence, on who runs first. And P is a bound with a wide margin, not an amount: the cases assert no number of the table below (H6).

| Socket | System | Without a reader it takes | Margin to the body | Settings read |
| --- | --- | --- | --- | --- |
| Unix stream | macOS 27.3 | 8 192 bytes, in every one of 25 100 rounds | 512 times | `net.local.stream.sendspace` and `recvspace` 8 192 |
| Unix stream | Linux 7.0.12, aarch64 | 219 264 bytes, in every one of 8 000 rounds | 19 times | `net.core.wmem_default` 212 992, `wmem_max` 4 194 304 |
| Loopback TCP | macOS 27.3 | 327 212 to 3 852 972 bytes, in 1 200 rounds; it varies, because the system grows the buffers while the server writes | 4 times at the least | `net.inet.tcp.sendspace` and `recvspace` 131 072, `autosndbufmax` and `autorcvbufmax` 4 194 304, `kern.ipc.maxsockbuf` 8 388 608 |
| Loopback TCP | Linux 7.0.12, aarch64 | 2 634 240 bytes, in every one of 1 200 rounds | 6 times | `tcp_wmem` 4 096, 16 384, 4 194 304; `tcp_rmem` 4 096, 131 072, 33 554 432 |

The numbers are what `x` read in the proposed order, where nobody reads while the server writes, so they are what the server got into the connection. The rounds are those of section 3.3 and, on macOS, the 500 rounds against the server that looks first; the largest number for the loopback connection on macOS, 3 852 972 bytes, is from those. The task 160 had measured 637 988 bytes for the loopback connection on macOS with a slow writer; with the server as the writer it is up to six times that.

What bounds the numbers. The server sets no buffer size, so a Unix socket takes what the defaults give: 8 192 on macOS, `wmem_default` on Linux. For TCP on macOS the sum of the two automatic maxima, 8 MiB, is half the body. For TCP on Linux the send side grows to `tcp_wmem` at most, 4 MiB, and the receive side grows only when its application reads, which the client of the case does not.

Where P does not hold, a machine whose defaults were raised to megabytes, the case fails and cannot pass: the server writes the whole answer, the connection ends, and either the first wait of the case never sees the sleep, or the case reads the whole answer and fails on its assertion (H4).

The runner of GitHub, Linux on x86-64, was not measured (section 14). The defaults above are those of the kernel, not of the processor, and the check of the pull request is the first run there.

## 5. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | The fault is in the two cases, and the fix is in the two cases: a change of frozen tests through this specification review | Section 3; `CLAUDE.md`, “Tests and time” and “Tests” |
| D2 | No change of the product in this task. T4 is read as A1 reads it. The stricter reading is a row for the person (section 12) | T4 of 150 and 160; section 3.5; `CLAUDE.md`, “Work inside the crate your task owns”; `pero-api` has 303 in development and 168 waiting |
| D3 | The form of the fix: the server of the case gets a limit of one open connection, and after the clock has moved the case asks for a second request, `g`, and takes its answer *before* it reads `x`. `g` is accepted only when the connection of `x` is no longer open, so its answer is the sign that the server has acted, and until then nobody reads `x` | N6 of 150, N4 of 160. The frozen case 35 of `dashboard_ui` uses the limit of one connection in the same way; finding 10 of the code review 2 of 160 proposed this form |
| D4 | The sizes stay: 4 MiB and 16 MiB. The margins of section 4 are 4 times at the least, and 2 times by the settings of the systems | Section 4. A larger body would not have helped: the cause was not the size |
| D5 | Both cases name P in a comment, say that they fail where P does not hold, and point to section 4. Case 41 did so before; its sentence about Linux, “unverified until the first run there”, is replaced, because it is measured now | `CLAUDE.md`, “Tests and time”; section 4 |
| D6 | Nothing else under `tests/acceptance/` changes: no name of a test, no count, no support file, no line of the library | `CLAUDE.md`, “Tests”: the freeze |
| D7 | The documents of 150 and 160 are not amended. Section 6 takes the place of row 51 of `tasks/150-api-server/test-cases.md` and of row 41 of `tasks/160-dashboard-ui-command/test-cases.md`; what row 87 of 160 leaves open for case 41 on Linux is answered by section 4 | Assumption A4; 027 did the same (its A4) |
| D8 | The task has no step 3. The acceptance test author applies the diff; the code reviewer seeds the faults; the integration tester makes the runs | Assumption A3; section 10; the precedent of 027 |
| D9 | The fix counts as shown by the runs of section 9 | Assumption A5 |
| D10 | No dependency is added or changed | `CLAUDE.md`, “Dependencies” |

Forms of the fix that were looked at and not taken:

- **A larger answer, or a stated bound on what arrives.** It does not touch the cause. In the frozen order the server can write any amount while the test reads.
- **A client that takes a known amount.** The same.
- **The clock as the sign.** After `advance` the deadline of the sleep is no longer in the future, so `next_deadline()` and `pending_sleeps()` change at the move, whether the server has acted or not.
- **A log record as the sign.** The server logs `closed a connection that was beyond its time limit` at the level `debug`. The target `api_server` has no reader of the log in the test process, and the text is not in the tables of records of 150 and 160.
- **A hook in the harness or in the product** that tells a test how many connections are open. It would be new code in a frozen library or in the product, where N6 already says the same through a second request.
- **The product, alone or as well** (section 12, row R4): the task of a connection looks at its sleep before it polls the connection. Finding 10 of 160 names it as a second part that a task could take together with the first. Alone it does not close the cases: by the runs of 3.3 it leaves 3 to 6 whole answers where there were 45 to 144. As well, it is not needed by the cases, which pass with it and without it; whether T4 asks for it is A1, for the person; and it is a change of `pero-api`, which 303 has in development, so a task of the first priority would wait for another.

## 6. The change of the frozen files

The change is `tasks/174-api-answer-cut-flaky/frozen-change.diff`, a unified diff against main `bffecbd`. It is the only change of the task under `tests/acceptance/`. `git apply --numstat` counts 17 lines added and 3 removed in `tests/acceptance/tests/api_server/time_limits.rs`, and 12 added and 5 removed in `tests/acceptance/tests/dashboard_ui/time_limits.rs`. The text below is what the diff does; if the two differ, the diff is what the review rules on.

### 6.1 Case 51, `tests/acceptance/tests/api_server/time_limits.rs`

Old, lines 77 to 98 of main:

```rust
#[test]
fn case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = Limits {
        answer_timeout: secs(20),
        ..Limits::default()
    };
    let (sb, clock, script, _served) = serve_with(limits);
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"big"));
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20).
    wait_for("the sleep of the answer, until T(20)", || {
        (clock.next_deadline() == Some(t(20))).then_some(())
    });

    clock.advance(secs(20));
    let bytes = x.rest();

    // The answer was cut: its body alone has `BIG_BYTES` bytes.
    assert!(bytes.len() < BIG_BYTES, "{} bytes", bytes.len());
    assert_eq!(script.finished(), 1);
    assert_ok_empty(&get(&sb, b"{}"));
}
```

New:

```rust
#[test]
fn case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = Limits {
        max_connections: 1,
        answer_timeout: secs(20),
        ..Limits::default()
    };
    let (sb, clock, script, _served) = serve_with(limits);
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"big"));
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20). The case
    // rests on one fact of the system: a Unix socket whose peer reads nothing takes less than
    // the 4 MiB of the answer. Where that does not hold, the connection ends: this wait does
    // not end, or the whole answer is read below, and the case fails; it cannot pass. The
    // fact was measured on macOS and on Linux (174-api-answer-cut-flaky, section 4).
    wait_for("the sleep of the answer, until T(20)", || {
        (clock.next_deadline() == Some(t(20))).then_some(())
    });
    // The answer is ready, so the call of the script has returned.
    let finished = script.finished();

    clock.advance(secs(20));
    // Still nothing is read of `x`: a test that reads here lets the server write on before
    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
    // section 3). The limit is one open connection, so the request of `g` is accepted only
    // when the connection of `x` is no longer open (N6): the answer of `g` shows that the
    // server has closed the connection of `x`, and what `x` then reads is what the socket
    // took while nobody read.
    let g = get(&sb, b"{}");
    let bytes = x.rest();

    assert_eq!(finished, 1);
    assert_ok_empty(&g);
    // The answer was cut: its body alone has `BIG_BYTES` bytes.
    assert!(bytes.len() < BIG_BYTES, "{} bytes", bytes.len());
}
```

What changes, line by line:

- `max_connections: 1` in the limits.
- The comment of the first wait names P.
- `finished` is read before the clock moves. On main it was read after `x.rest()` and before the second request. The second request is a call of the script too, and it now comes first, so the count after it would be 2. At the place where it is read now, the answer of `x` is ready, which is what the count says.
- The second request, `get(&sb, b"{}")`, moves in front of `x.rest()` and gets the name `g`, with the comment that says why.
- The three assertions are the three of main, in the order of the steps.

### 6.2 Case 41, `tests/acceptance/tests/dashboard_ui/time_limits.rs`

Old, lines 90 to 123 of main:

```rust
#[test]
fn case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = UiLimits {
        answer_timeout: secs(20),
        ..UiLimits::default()
    };
    let (_sb, script, _daemon, ui) = with_daemon_and(41, limits);
    let mut x = ui.raw();
    let mut request = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Content-Length: 5\r\n",
    );
    request.extend_from_slice(b"big16");
    x.send(&request);
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20); the
    // sleep of the request, until T(30), is gone by then. The case rests on one fact of the
    // system: a loopback connection without a reader takes less than the 16 MiB of the
    // answer. Where that does not hold, the connection ends, this wait does not end and the
    // case fails; it cannot pass. On Linux the fact is unverified until the first run there
    // (case 87 of the test cases).
    wait_for("the sleep of the answer, until T(20)", || {
        (ui.clock.next_deadline() == Some(t(20))).then_some(())
    });

    ui.clock.advance(secs(20));
    let bytes = x.rest();
    let g = ui.get(&ui.at(""));

    // The answer was cut: its body alone has `BIG16_BYTES` bytes.
    assert!(bytes.len() < BIG16_BYTES, "{} bytes", bytes.len());
    assert_eq!(script.finished(), 1);
    assert_eq!(g.status, 200, "{}", described(&g));
}
```

New:

```rust
#[test]
fn case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = UiLimits {
        max_connections: 1,
        answer_timeout: secs(20),
        ..UiLimits::default()
    };
    let (_sb, script, _daemon, ui) = with_daemon_and(41, limits);
    let mut x = ui.raw();
    let mut request = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Content-Length: 5\r\n",
    );
    request.extend_from_slice(b"big16");
    x.send(&request);
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20); the
    // sleep of the request, until T(30), is gone by then. The case rests on one fact of the
    // system: a loopback connection without a reader takes less than the 16 MiB of the
    // answer. Where that does not hold, the connection ends: this wait does not end, or the
    // whole answer is read below, and the case fails; it cannot pass. The fact was measured
    // on macOS and on Linux (174-api-answer-cut-flaky, section 4).
    wait_for("the sleep of the answer, until T(20)", || {
        (ui.clock.next_deadline() == Some(t(20))).then_some(())
    });

    ui.clock.advance(secs(20));
    // Still nothing is read of `x`: a test that reads here lets the server write on before
    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
    // section 3). The limit is one open connection, so `g` is accepted only when the
    // connection of `x` has ended (N4): the answer of `g` shows that the server has closed
    // the connection of `x`, and what `x` then reads is what the connection took while
    // nobody read.
    let g = ui.get(&ui.at(""));
    let bytes = x.rest();

    assert_eq!(g.status, 200, "{}", described(&g));
    // The answer was cut: its body alone has `BIG16_BYTES` bytes.
    assert!(bytes.len() < BIG16_BYTES, "{} bytes", bytes.len());
    assert_eq!(script.finished(), 1);
}
```

What changes, line by line:

- `max_connections: 1` in the limits.
- Three lines of the comment of the first wait: the second way in which the case fails where P does not hold, and the measurement in the place of the sentence about Linux.
- `g` moves in front of `x.rest()`, with the comment that says why.
- The assertion on `g` moves in front of the other two. `script.finished()` stays where it was: `g` asks for a page, which `pero ui` answers itself, so the script is not called for it.

### 6.3 What the change adds to the log of the test process

With a limit of one connection, `pero ui` of case 41 logs `the limit of 1 open connections is reached, further connections wait` at the level `warn`. The cases 35 and 43 of the target log the same record today. No case of the target forbids or counts it: every use of the helper `logged` looks for one record by its whole text, which is the record of the limit of 2 in case 42 and records of other kinds in `stop_and_log.rs` and `added.rs`. The target `api_server` installs no logger in the test process, so nothing there reads the record of case 51.

## 7. Statements

The interface of this task is the text of the two cases. No public item of any crate is added or changed: no type, no function, no file format, no error type, no exit code.

### The two cases after the change

- O1. Case 51 does this, in this order, and nothing else: it serves the script with `Limits { max_connections: 1, answer_timeout: secs(20), ..Limits::default() }`; connects `x` and sends the request with the body `big`; waits until `clock.next_deadline()` is `Some(t(20))`; reads `script.finished()`; calls `clock.advance(secs(20))`; makes the request `get(&sb, b"{}")` and takes its answer, `g`; reads `x` to its end with `x.rest()`; then asserts that the count of finished calls was 1, that `g` is 200 with the body `{}`, and that `x` gave fewer than `BIG_BYTES` bytes.
- O2. Case 41 does this, in this order, and nothing else: it starts `pero ui` with a daemon behind it and `UiLimits { max_connections: 1, answer_timeout: secs(20), ..UiLimits::default() }`; connects `x` and sends the `POST` of `daemon_status` with the body `big16`; waits until `ui.clock.next_deadline()` is `Some(t(20))`; calls `ui.clock.advance(secs(20))`; makes the request `ui.get(&ui.at(""))` and takes its answer, `g`; reads `x` to its end with `x.rest()`; then asserts that `g` has the status 200, that `x` gave fewer than `BIG16_BYTES` bytes, and that `script.finished()` is 1.
- O3. Between the move of the clock and the return of the request of `g`, the case makes no read from `x` and no write to it. Before the move it makes no read from `x` either, as on main.
- O4. The case does not sleep, reads no time of the system and uses no connection but those it used on main: the Unix socket of its sandbox in case 51, the loopback port of its `pero ui` in case 41.

### What the cases hold

- H1. With a server that meets T4 and N6 (N4 for `pero ui`), on a system where P holds, the case passes in every order in which the thread of the test and the thread of the server run. The reason: until `g` is answered nobody reads `x`, so every pass of its connection ends with a write that waits, and the pass in which the server first finds the clock moved closes the connection; only then is `g` accepted (N6, N4); and `x` then reads what the connection took while nobody read, which by P is less than the body.
- H2. With a server that never closes a connection because of its answer time, the case fails. The connection of `x` stays open, `g` is never accepted, its read ends at the watchdog of the harness after 60 seconds, and the case panics there: in `http_request` of `tests/acceptance/src/http.rs` for case 51, in the request helper of `tests/acceptance/src/ui.rs` for case 41.
- H3. With a server whose sleep of the answer has another deadline than `r + limits.answer_timeout`, the case fails at its first wait, at the watchdog. This is as on main.
- H4. On a system where P does not hold, the case fails: the server writes the whole answer and the connection ends, so either the first wait does not see the sleep and ends at the watchdog, or `x` gives the whole answer and the last assertion of O1 (the second of O2) fails. It cannot pass.
- H5. With the order of main, `x.rest()` before `g`, whole answers arrive: in a loop of the case under the loads of section 3.3 the count of whole answers is not zero on Linux for both cases and on macOS for case 41. The order is the fault and the order is the fix.
- H6. The case asserts no number of section 4. What `x` gives is what its connection took while nobody read; the case asks only that it is less than the body.

### What does not change

- K1. Compared with main, the branch changes exactly two files under `tests/acceptance/`: `tests/api_server/time_limits.rs` with 17 lines added and 3 removed, and `tests/dashboard_ui/time_limits.rs` with 12 added and 5 removed. Applied in reverse, `frozen-change.diff` gives the files of main.
- K2. The names of the tests of the two targets are those of main: 48 tests in `api_server`, 49 in `dashboard_ui`. Every one passes.
- K3. The branch changes no file under `crates/` or `scripts/`, no `Cargo.toml` and not `Cargo.lock`.
- K4. `BIG_BYTES`, `BIG16_BYTES`, the two `support.rs` files and every file under `tests/acceptance/src/` are those of main.
- K5. `cargo fmt --all -- --check`, `cargo clippy -p pero-acceptance --all-targets -- -D warnings` and `scripts/check.sh` pass.

### The work

- W1. The acceptance test author applies `frozen-change.diff` and writes no other line under `tests/acceptance/`.
- W2. On every tree, the first command of the acceptance crate is `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, and it passes. Nobody starts the `pero` binary by hand.
- W3. A probe and a seeded fault live in a scratch copy under `target/`, with a build folder of its own, never in the tree of the worktree.
- W4. The runs of section 9 are made, with the counts that it names, and their numbers are in the report of the role that made them.

## 8. Other tests of the same kind

Two kinds were looked for on main `bffecbd`, in every target that runs the product on another thread or in another process:

- **R, the race of this task:** after a move of the clock, or another signal that the product acts on, the test reads from or writes to the very connection, pipe or file whose fate the signal decides, and asserts something that depends on who runs first.
- **B, a buffer of the system:** the test leaves a connection or a pipe unread and rests on how much it takes.

How it was read: the designer read the two `time_limits.rs` files, `stop.rs` and `daemon_limits.rs` of `api_server`, `forward.rs` and `stop_and_log.rs` of `dashboard_ui`, and the clock moves of the engine targets with a real wrapper. A helper session of the designer read the rest and reported; the designer checked its findings in the two targets. The verdicts are by reading. What ran under load are the two whole targets `api_server` and `dashboard_ui` (3.3), and nothing else.

**Verdict: no other test has the fault R. No passing test rests on B.** Failures of other kinds turned up in the runs with copies of a target at once (8.4).

### 8.1 `api_server`

| Case, file | Kind | Verdict |
| --- | --- | --- |
| 46, `time_limits.rs` | R | Safe. `advance(secs(29))` stays inside the limit, so the server does nothing at the move, and `pending_sleeps()` counts deadlines after now, which is 1 in any order. After `advance(secs(30))` the connection of `d` has no answer to write: `d.rest()` can only read the end |
| 47, `time_limits.rs` | R | Safe. It waits for `started == 1`, which is set inside `dispatch`, after the sleep of the request is dropped |
| 53, `time_limits.rs` | R | Safe. At the move no connection holds a sleep. The answers are small and ready at T(30), so their limit is T(50), which the clock never reaches. The third connection is used only after the wait for its deadline |
| 33, 34, 35, 36, `daemon_limits.rs` | R | Safe. 33 stays inside the limit. 34 reads connections that have nothing to send, or moves the clock inside the probe of its wait. 35 and 36 read to the end connections that can only end |
| 40, 41, 42, 43, 55, `stop.rs` | R | Safe. The stop is begun before the request is made, and Z2 of 150 makes the order certain: `serve` finds the stop before the task of a later connection runs. 42 and 43 wait for the server to have stopped before they read |
| 44, `commands.rs` | R | Safe for a right product. A product that drops a command when its client goes could still pass when it notices late: a gap in what the case catches, not flakiness |
| 31 (c, d), `protocol.rs` | B | Safe. A head of 20 000 or 100 000 bytes is written before anything is read; Linux takes it, macOS makes the write wait until the daemon closes. The case accepts nothing, the refusal 431, or a reset |
| 50 (c, d), 57, `commands.rs` | B | Safe. Bodies of 1 MiB: the server reads the body first (Q3) |
| 12, `socket_file.rs` | R | Safe. It waits for the end of the daemon before it reads |

### 8.2 `dashboard_ui`

| Case, file | Kind | Verdict |
| --- | --- | --- |
| 38, 39, 40, `time_limits.rs` | R | Safe, as 46 and 47 above. In 40 the count of sleeps is read before the move, and the move touches no sleep |
| 42, 43, `time_limits.rs` | R | Safe, as 53 above. The `warn` record that 42 looks for is written when the limit is reached, before the moves |
| 35, `forward.rs` | R | Safe. It waits for the closed connection to the daemon, and the request that follows is served whether the slot is freed early or late |
| 45, `stop_and_log.rs` | R | Safe. It waits for the end before it reads |
| 9, `gate_key.rs` | R | Safe for a right product; a product that spends the key on a partial request could pass: a gap only |
| 36 (c), `no_request.rs` | B | Safe. A head of 20 KB before anything is read; every answer that is not 200 is accepted |
| 7, `gate_key.rs`; 28, `forward.rs` | B | Safe. Bodies of 1 MiB + 1, which the product reads first |

### 8.3 The other targets

| Target | Kind | Verdict |
| --- | --- | --- |
| `mcp_wire`: 14a, 14b, 15, `ends.rs`; 12, `talks.rs` | R, B | Safe. The signal of 14 ends the process in any order, and its only output was read before. In 15 the reading end is closed before the start, so the first write fails whatever a pipe takes. Long outputs are read by a thread that is started before the process |
| `cli_wire`: 23 to 27, `pipe.rs`; 14, `failures.rs` | B | Safe, for the same two reasons. The stand-in servers read the whole request before they close or hold |
| `mcp`: 62, 63, `no_answer.rs` | R | Safe. The steps of 63 run inside the reader of the test, one after the other: there is no second thread to race |
| `wrapper_logs`, `wrapper_log_cap`, `wrapper_links` | B | Safe. Their comments say that no command writes more to one stream than an empty pipe takes without a reader, 65 536 bytes. That rule protects only how a broken wrapper fails: with a wrapper that reads nothing, the command still ends and the test fails on an assertion in place of a watchdog. No passing result rests on it, because the wrapper reads both pipes at all times (121: O3, J4). The number for Linux is an open point of 121 (its U4) and stays one |
| `wrapper_logs`: 054, 063 to 068; `wrapper_run`: 06, 07, 11, 13, 14, 19, 20; `wrapper_grace_group`: 2, 3, 4 | R | Safe. Each waits for the line or the file that shows the wrapper has acted before it moves the clock again, moves the clock inside the probe of its wait, or accepts both outcomes by design (066, 14, 2) |
| `engine_adopt_real`, `engine_cancel_real`, `engine_retries_real`, `engine_core_real`, `ops_system_space` | R | Safe. They wait for the pending sleep before the move, or move the clock inside the poll. Case 65 of `engine_cancel_real` sets the clock right after the cancel; both outcomes, signal 15 and signal 9, are accepted |
| `engine_hooks_real`, `engine_notice_real`, `engine_rerun_real`, `engine_resume_real` | R | Safe. The clocks are set between two runs, when no process of the product runs |
| The targets that run the product on the thread of the test (`engine_*` without `_real`, `scheduler_schedule`, `access`, `api_stub*`, `apply_versions`, `skeleton`, `ops_wire_prune`) | R | Safe by their form: the clock is set before a call on the same thread, or between two calls. Not read line by line |
| `platform_group_members`, `chain.rs` | B | Safe. Three bytes are written, and a thread reads the output |

Not covered: the test targets of tasks that were not merged at `bffecbd` (`daemon_run_queries` of 303, `cli_runs` of 168, and those of the tasks in design). Row R3 of section 12 gives them the rule.

### 8.4 Found by the way: other failures when copies of a target run at once

The runs on Linux with four copies of a whole target at once met failures of seven other cases, in four ways. None is of the kind R or B, and none is a failure of case 51 or case 41. The files of these cases are the same in the unchanged and in the changed tree. Counted over the runs four at once of each tree, 3 400 of `dashboard_ui` and 1 800 of `api_server`:

| Way, and the cases | Failures, unchanged and changed | Message | Cause, by reading; not proven |
| --- | --- | --- | --- |
| 1. `dashboard_ui`: `stop_and_log::case_44_after_the_stop_the_port_is_gone` (1 and 8) and `stop_and_log::case_45_a_stop_waits_for_nothing` (4 and 0) | 5 and 8 | `stop_and_log.rs:32:5` and `stop_and_log.rs:64:5`: `the port <n> still serves the pages of a stopped ui`, with an answer 200 | The helper `assert_port_gone` allows for another program on the port and asks it for the page with the session key of the stopped `ui`, expecting anything but 200. The keys of a case come from the number of the case, so another copy of the target gives the same case the same keys. When that copy binds the port that this copy has just given up, it answers 200 |
| 2. `dashboard_ui`: `start::case_3_a_port_that_is_held_gives_the_bind_error_and_no_output` | 1 and 5 | `start.rs:122:18`: `the held listener has a connection or failed: Ok(…)` | The other side of the first. The case holds a listener and expects no connection to it. A check of another copy, such as that of its case 44, connects to a port that it has just given up and that this copy now holds |
| 3. `dashboard_ui`: `no_request::case_36_…` (2 and 0), `pages::case_21_…` (0 and 1) and `gate_host_origin::case_14_…` (0 and 1) | 2 and 2 | `support.rs:130:13`: `ui of case <n> returned at its start: Err("cannot listen on 127.0.0.1:0: Address already in use (os error 98)")` | `pero ui` asks the system for any free port. Tokio binds with the option that lets an address be used again, and with it Linux can give the same port to two sockets that ask at the same moment; the second cannot listen. Any case that starts `pero ui` can meet it |
| 4. `api_server`: `socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts` | 2 and 0 | `tests/acceptance/src/daemon.rs:67:17`: `the daemon has ended before it answered a request, with the exit code 1`, and the line of the daemon, `cannot listen on the socket …: another process is listening on it` | The case binds a listener and drops it, so that a socket file stays that nobody listens on. If another thread of the test process starts a child between the bind and the drop, the child holds a copy of the listener until it has replaced its program, and the daemon of the case, which connects to see whether somebody listens, is answered |

That is 23 failures in the 6 800 runs of `dashboard_ui` and 2 in the 3 600 of `api_server`.

What follows from them:

- **The first way needs a second copy of the target:** only the same case in another copy has its keys. One run of `dashboard_ui`, as the check makes it, cannot fail this way. It is a hazard for whoever runs copies of the target at once as load, which reviews do.
- **The other three may not need one.** In each, the other party can be another thread of the same test process: a check of another case that connects to a port it has just given up (the second), another `pero ui` that asks for a port at the same moment (the third), a child that another case starts (the fourth). Copies at once then add load and chances, and no more. If the causes are the ones above, a single run of the target can fail in these ways, seldom. None did in the runs one at a time on Linux, 160 of `dashboard_ui` and 500 of `api_server`. They are flaky tests of their own, for tasks of their own (rows R5 and R6 of section 12).
- **None was seen on macOS:** not in the 26 runs of this design with up to three copies at once, and the review of 160 reports none from its 463 runs.
- **The change does not cause them.** It touches no port, no key and no line of these cases. Over all the runs the changed tree has more of them in `dashboard_ui`, 15 against 8, but in the first and the third container run the changed tree always ran after the unchanged one. The fourth run took the order out: four series of 800 runs in turns, the changed tree first. They had 1, 1, 3 and 5 such failures: 4 in the changed tree and 6 in the unchanged one. So the counts rise with the place of a series in its container and do not follow the tree. Why a later series has more was not looked into.

Section 9 therefore counts only failures of case 51 and case 41, and runs `dashboard_ui` one at a time on Linux. The rows R5 and R6 of section 12 record the hazards.

## 9. How the fix is shown

### 9.1 The old failure first

The design reproduced both failures of the board (3.3). Two recipes show the old failure dependably. A later role repeats them, so that its runs of the changed cases are compared with something:

| # | The old failure | Recipe | The design counted |
| --- | --- | --- | --- |
| a | Case 51 | On Linux, the whole target `api_server` of a scratch copy of main `bffecbd`, 400 rounds of four at once (1 600 runs): `cargo test -p pero-acceptance --test api_server --locked --offline` | 7 failures of case 51 in 1 600 runs, and 3 in 160 in an earlier run, each `time_limits.rs:95:5`, `4194399 bytes`. The 1 600 runs took under two minutes |
| b | Case 41 | On macOS, the loop of the fault F3 (9.3): the body of case 41 in the order of main, 500 rounds beside 24 spinning threads, as one test of a scratch copy | 144 whole answers in 500 rounds. On Linux, 45 in 400 rounds beside 12 threads |

What does not show it, so that nobody counts on it: a case run by its exact name (0 of 2 000 runs of case 51 and 0 of 1 000 of case 41, on Linux), the whole target `api_server` one at a time on Linux (0 of 250), and the whole target `dashboard_ui` four at once on Linux, which shows the failure of case 41 too seldom (5 of 3 400) and meets the failures of 8.4 about as often.

### 9.2 What the changed cases must pass

No run below may fail in case 51 or in case 41. A failure of another case in these runs is reported by its name and is not counted against this task; section 8.4 names those that the design met, and `CLAUDE.md`, “Tests”, says what becomes of a flaky test.

| # | Who | Where | Runs | Expected |
| --- | --- | --- | --- | --- |
| 1 | Acceptance test author, code reviewer, integration tester | macOS | The two targets alone, once each. `scripts/check.sh`, once each: a whole-workspace run is where both failures of the board happened | 48 and 49 passed; green |
| 2 | Code reviewer | macOS | Recipe b of 9.1, and then the same loop with the order of the branch, 500 rounds beside 24 threads | Whole answers in the order of main. None in the order of the branch |
| 3 | Integration tester | macOS | `cargo test -p pero-acceptance --test dashboard_ui --locked`, 24 runs, four at once. The same for `api_server`, 12 runs, four at once | No failure of case 41 or case 51 |
| 4 | Integration tester, before row 5 | Linux in a container, as an ordinary user, with `curl` installed for case 37 of `api_server` | Recipe a of 9.1, for a scratch copy of main | At least one failure of case 51 with `4194399 bytes`. If none comes, the report says so and goes on: it is no finding, and the numbers of the design stand |
| 5 | Integration tester | The same container | Recipe a for the branch: 400 rounds of four at once. Then the two whole targets of the branch, 40 runs each, one at a time | No failure of case 51 in the 1 600 runs. No failure of case 51 or case 41 in the runs one at a time; the design saw 48 and 49 passed in every such run |
| 6 | The developer session that publishes | GitHub, Linux on x86-64 | The check of the pull request | Green, and its log shows the two targets with every case passed. It is the first run of the changed cases on that system |

The design made these runs itself, with these results. Row 2: 144 whole answers of 500 in the order of main, and none of 700 in the order of the branch; on Linux, none of 1 200. Row 4: 10 failures of case 51 in 1 800 runs, in three container runs (7 of 1 600, 3 of 160, 0 of 40). Row 5: no failure of case 51 in 1 800 runs four at once; one at a time, 250 runs of `api_server` and 80 of `dashboard_ui`, all passed. Beyond the rows, the changed `dashboard_ui` ran 3 400 times four at once on Linux without a failure of case 41, where the unchanged one had 5. Of row 3 it made 14 runs of the changed `dashboard_ui` with up to three at once and one of `api_server`, all passed. It did not run `scripts/check.sh`.

On Linux `dashboard_ui` is run one at a time, because copies of it at once meet the failures of 8.4; its case 41 is compared by the loop of row 2.

### 9.3 The seeded faults

The code reviewer makes them in a scratch copy (W3) and takes nothing of them into the tree:

| # | Fault | Expected |
| --- | --- | --- |
| F1 | In `crates/pero-api/src/server/connection.rs`: a sleep of the answer that has completed does not end the task (the task returns `Poll::Pending` there) | Case 51 fails after 60 seconds, in `http_request`: `the request POST /v1/daemon_status on the socket … failed: cannot read the header of the answer: …` |
| F2 | The same in `crates/pero-dashboard/src/connection.rs` | Case 41 fails after 60 seconds, in the request helper of `ui.rs`: `the connection of GET /<S>/ on 127.0.0.1:<port> was kept open after 0 bytes: …` |
| F3 | The order of main in a copy of case 41, `x.rest()` in the statement after the move of the clock, as one test that runs the body of the case 500 times beside 24 threads that spin, on macOS. `notes.md`, “The probes”, has the form of the loop. Its control is the same loop with the body of the case as the branch has it | Whole answers in the order of main: the design counted 144 of 500. None in the order of the branch |
| F4 | A body that the system takes whole, which stands for a system where P does not hold: in a copy of the support file of the target, `BIG_BYTES` is 4 096 in `api_server/support.rs`, and `BIG16_BYTES` is 65 536 in `dashboard_ui/support.rs` | The case fails: at its first wait, after 60 seconds, with `the watchdog of 60 seconds has passed while waiting for the sleep of the answer, until T(20)`, or at its assertion on the bytes of `x` |
| F5 | The deadline of the sleep of the answer is one second later than `r + limits.answer_timeout`, in each of the two files of F1 and F2 | Each case fails at its first wait, after 60 seconds, with the watchdog message of F4 |

The design ran F4 on macOS: both changed cases failed at the first wait, after 60.0 seconds. It did not run F5: the first wait of the two cases is that of main.

The design ran F1 and F2 against the two changed cases, by their names, on macOS and on Linux. All four runs failed as the table says, after 60.0 to 60.1 seconds; the last words of the message are the error of the system for a read that timed out, `os error 35` on macOS and `os error 11` on Linux. With the same two servers the frozen order read the whole answer in 5 rounds of 5 for each case on Linux, so a server that never cuts fails the cases of main too, at their assertion.

### 9.4 What the change costs in time

The request of `g` is one more exchange. On Linux it took 2 ms at the most on average and 49 ms at the longest, under every load. On macOS beside 24 spinning threads it took 153 ms on average and 660 ms at the longest, which is what any exchange takes there under that load: the step before it, which is unchanged, took 274 ms on average. The watchdog is 60 seconds.

## 10. The process of this task

The task has no product code, so it has no step 3. The files it changes are the acceptance test author’s to change (`CLAUDE.md`, “Tests”). This is the route of 027.

| Step | Role | What it does here |
| --- | --- | --- |
| 1 | Designer | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md`, the section of `docs/open-questions.md` |
| 2 | Design reviewer | Reads `spec.md` and `test-cases.md`, and reads `frozen-change.diff` against the two files of main. This is the specification review that `CLAUDE.md` asks for a change of frozen tests; an approved design approves the change of section 6 and no other. It rules by name on five things: the cause and whose fault it is (section 3); the reading of T4 (A1); the new text of the two cases (section 6); the runs that show the fix (section 9); the texts for the board (section 12) |
| 2a | Acceptance test author | Applies `frozen-change.diff` and writes no other line under `tests/acceptance/` (W1). Runs the cases 3 to 8 and 10 of the test cases. Lists the two tests and the results in `notes.md`. The author reads the harness and the two servers as far as the cases need: there is no implementation to keep away from |
| — | Main session | Records the freeze (below) |
| 3 | — | None |
| 4 | Code reviewer | Reviews `git diff main...HEAD`: the lines under `tests/acceptance/` against `frozen-change.diff`, and that nothing else changed (cases 4 and 9). Seeds the faults of 9.3 in a scratch copy (cases 13 to 18). Reads the cases 23 to 26. Runs the two targets and `scripts/check.sh`, after case 67 (cases 3, 5, 6 and 10). Writes `code-review-N.md` with a verdict line |
| 5 | Integration tester | The runs of 9.2, rows 1 and 3 to 5, on macOS and in a Linux container (cases 3, 5, 6, 10 and 19 to 22). Writes `integration-N.md` with a verdict line |
| Publish | A developer session with the one job to publish | As in `CLAUDE.md`, “Push once per task”. It changes no file. It reports the check on Linux, which is row 6 of 9.2 (case 12) |
| 6 | Main session | Checks the freeze and merges |

**Findings after step 2a.** A finding of the code reviewer or of the integration tester that stays inside this specification goes to the acceptance test author, and the round counts toward the five iterations of code review. A finding that needs another line under `tests/acceptance/` than `frozen-change.diff` has is a change of a frozen file: the author writes the line into `notes.md` as a diff, the design reviewer rules on it in a `test-change-N.md`, and the author applies what was approved. That does not use up the one return to design.

**The freeze.** When step 2a ends, and again after every later change by the author, the main session records on the board the head commit of the branch and the two files: `tests/acceptance/tests/api_server/time_limits.rs`, frozen by 150, and `tests/acceptance/tests/dashboard_ui/time_limits.rs`, frozen by 160. Before the merge it runs `git diff --exit-code <commit> HEAD --` with the two files and confirms that the branch changes no other file under `tests/acceptance/` compared with main. From the merge on, this record is the freeze of the two files; the records of 150 and 160 keep their other files. No task in work changes either file.

## 11. Files, the crate, dependencies, split

- **Crate:** `pero-acceptance`, the acceptance harness. The task owns nothing in a product crate. `pero-api` and `pero-dashboard` are not touched, so the task does not wait for 303 or 168 and they do not wait for it.
- **Files the task may touch:** `tests/acceptance/tests/api_server/time_limits.rs` and `tests/acceptance/tests/dashboard_ui/time_limits.rs`, by the diff and by nothing else; the folder `tasks/174-api-answer-cut-flaky/`; the section `## 174-api-answer-cut-flaky` of `docs/open-questions.md`.
- **Changes needed elsewhere:** none for this task. Section 12 has one possible task of the product, for the person.
- **Dependencies:** none added, none changed.
- **Split:** none. The task is one pull request of two test files, 29 lines added and 8 removed, and its task folder.

## 12. Rows for the board

Texts for the main session, for the design review to confirm. None has the character that divides the cells of a row or a straight quotation mark.

**R1, added to the row of 300-assembly:**

> From 174: the answer time limit of the API server and of pero ui (T4 of 150 and of 160) is read as A1 of 174 records it: the connection is closed at the first look of its task after the time has passed, and a pass that is under way, or that the completed sleep has just woken, may first write what the socket takes. A case of the assembled binary that expects an answer cut moves the clock and then reads nothing of that connection until a second request, on a server with a limit of one open connection, has been answered; case 51 of `api_server` is the form. If the person rules for the letter of T4, the change of the product is the row of R4 and 300 changes nothing for it.

**R2, added to the row of 301-failure-and-budget-tests:**

> From 174: a failure test that moves the clock of a real daemon, or stops it, reads no connection, log or pipe whose fate that step decides before it has seen a sign that the daemon acted: an answer that can only come afterwards, a state that it polls for, the end of a process. A test that rests on how much a socket or a pipe takes while nobody reads says so, names the measured number and fails where it does not hold. Measured by 174 without a reader: a Unix stream socket takes 8 192 bytes on macOS and 219 264 on Linux (aarch64, wmem_default 212 992); a loopback TCP connection takes 0.3 to 3.7 MiB on macOS and 2 634 240 bytes on Linux (tcp_wmem up to 4 194 304).

**R3, for the brief of every designer, design reviewer and acceptance test author, and for the rows of the tasks whose acceptance tests were frozen but not merged at bffecbd (303 and 168 among them):**

> From 174, for every test that runs the product on another thread or in another process: after the test has moved the clock, or given any other signal that the product acts on, it reads nothing from and writes nothing to the connection, the pipe or the file whose fate that signal decides, until it has seen a sign that the product has acted. Moving a manual clock only wakes the product; it does not wait for it. A sign is an answer that can only come afterwards, a state that the test polls for, or the end of a process. The design names the sign for each such case and the design review checks it. The sweep of 174 for this fault covered main at bffecbd only; a target that was frozen later is read for it by its own code review.

**R4, a new row, backlog, only if the person rules against A1 of 174:**

> `1NN-api-limit-before-poll`, API and Dashboard (crates `pero-api` and `pero-dashboard`). The task of a connection looks at the sleep of its time limit before it polls the connection, and again after it as now, so that a limit that has passed closes the connection before another byte is read or written: T4 of 150 and of 160 to the letter, for a pass that begins after the time. It cannot close a pass that is under way when the time passes. One unit test in each crate holds it: a peer that has read what was there, the clock moved past the answer time, and the peer gets no further byte. Measured by 174 in a scratch copy: with this change the frozen order of the two cases let 3 to 6 whole answers through where it let 45 to 144 through without it; the changed cases of 174 pass with it and without it. Not in work at the same time as another task of `pero-api`. Depends on 174.

**R5, a note for the briefs of code reviewers and integration testers, and a new row, backlog:**

> The note, from 174: on Linux, copies of the target `dashboard_ui` that run at once disturb each other through loopback ports, and a failure in such a run is not by itself a finding against the task under review. Seen by 174 with four copies at once, in 23 of 6 800 runs: cases 44 and 45 of `stop_and_log`, the port still serves the pages of a stopped ui; case 3 of `start`, the held listener has a connection; cases 36, 21 and 14, cannot listen on 127.0.0.1:0, address already in use. Whoever needs load on Linux runs the target one at a time beside other work, and names the case of every failure.

> The row: `1NN-dashboard-ui-copies-at-once`, acceptance harness (crate `pero-acceptance`), and Dashboard if the design finds a fault of the product. Three ways in which cases of `dashboard_ui` fail on Linux when something else takes loopback ports at the same moment, found by 174 (its specification, 8.4), with causes that are read and not proven. One: the keys of a case are the same in every copy of the target, so the check of case 44 or of case 45 is answered 200 by the same case in another copy. Two: a check that connects to a port that its case has given up reaches the held listener of case 3. Three: `pero ui` fails to listen on port 0 with address already in use, four times in 6 800 runs, which a person who starts two at once may meet as well. The design finds which of them a single run of the target can meet, and whether the third is a fault of the product. Backlog. A change of frozen cases of 160 goes through specification review.

**R6, a new row, a flaky test:**

> `1NN-api-stale-socket-flaky`, acceptance harness (crate `pero-acceptance`). Case 03 of `api_server` (`socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts`) failed in 2 of 3 600 runs of the whole target with four copies at once on Linux (174, its third container run), at `tests/acceptance/src/daemon.rs:67`: the daemon has ended before it answered a request, and its line says that it cannot listen on the socket because another process is listening on it. It did not fail in 500 runs one at a time. The cause is read and not proven: the case binds a listener and drops it; a child that another thread of the test process starts in between holds a copy of the listener until it has replaced its program, and the daemon of the case finds somebody listening. Every copy has a sandbox of its own, so a single run could fail this way too. The design reproduces it first. One form of a fix: the case waits until a connection to the socket is refused before it starts the daemon. The main session sets the priority: it was not seen in a single run.

## 13. Assumptions, and what is for the person

The concept does not speak of the answer time of the API, of a flaky test’s closing, or of a task without a developer. Each entry is also in `docs/open-questions.md`, under `## 174-api-answer-cut-flaky`.

- **A1, for the person. What T4 promises at the moment the time passes.** T4 is met when the server closes the connection at the first look at its sleep after the sleep has completed, and it looks at the end of every pass of the task of the connection. A pass that is under way when the time passes, or that the completed sleep has just woken, may first write what the socket takes; when that completes the answer, the connection ends with its whole answer. The connection never lives beyond that pass. The other reading is the letter: a limit that has passed closes the connection before another byte is written. It costs the task of row R4 in two crates, it cannot hold for a pass that is under way, and the cases of this task hold under both.
- **A2. What T4 promises when the system has taken the whole answer.** Nothing more. The limit bounds how long the server holds the connection of an answer, not how long a client takes to read bytes that its system already holds: once the whole answer is written, the connection has ended for the server and its sleep is dropped, as T4 says (“until the connection has ended”). The two cases fail on a system that takes their whole answer (H4); that is a limit of the cases, not a fault of the product.
- **A3. The process.** A task of the harness alone has no developer: the acceptance test author applies the diff of the approved specification, the code reviewer reviews it and seeds the faults, a finding that needs another line goes through a specification review of that line, and the main session records the two files as the freeze (section 10). `CLAUDE.md` names the developer as the one who answers a code review; 027 went this way before.
- **A4. The documents of 150 and 160** are not amended (D7).
- **A5. When a flaky test counts as closed.** `CLAUDE.md` says how a flaky test is recorded and not when its task is done. This task is done when the old failure was reproduced first (9.1), the runs of 9.2 have no failure of the two cases, and the faults of 9.3 fail as stated.

For the person: A1, and whether the rule of R3 should stand in `CLAUDE.md`, “Tests and time”, and not only in the briefs.

## 14. Not verified

- **Linux on x86-64**, which GitHub runs. Nothing of this design ran there, and the settings of its kernel were not read. The cause does not depend on the processor, and the proposed order does not depend on who runs first; the first run is the check of the pull request (9.2, row 6).
- **`scripts/check.sh` as a whole** did not run in this design, on either system. On the scratch tree with the change, `cargo fmt --all -- --check` and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` passed on macOS.
- **That case 51 cannot fail on macOS** in the frozen order is reasoned from the 128 operations of Tokio (tokio 1.55.1) and agrees with 800 rounds; it was not forced.
- **The internals of `hyper` and Tokio** are read, not instrumented: the loop of `poll_flush`, and the budget.
- **Section 8** is by reading. What ran under load are the two whole targets on Linux, four at once: 1 800 runs of each tree of `api_server` and 3 400 of `dashboard_ui`. No case of the two targets failed but the two of this task and the seven of 8.4. No other target was run under load to look for a failure.
- **The causes of the failures of 8.4** are by reading of the cases, their helpers and the logs. None was reproduced on purpose. That the change does not cause them rests on one container run with the two trees in turns (8.4); why a later series of a container has more of them was not looked into.
- **The seeded fault of a later deadline** (case 15 of the test cases) was not run: the first wait of the two cases is that of main.
- **A client that is not the harness**: a browser or `curl` with a slow reader was not put in front of either server.
