# 174-api-answer-cut-flaky: notes

## Design, iteration 1

What the design wrote: `spec.md`, `test-cases.md`, `frozen-change.diff`, this file, and the section `## 174-api-answer-cut-flaky` at the end of `docs/open-questions.md`. No tracked file of a crate and no test was changed. Everything below was run in the worktree of the task or in scratch copies under `target/design1-174/`, which git ignores.

Base: main at `bffecbd`. Systems: macOS 27.3 on arm64 with 12 processors, with other sessions building beside; Linux in a container, ubuntu 26.04, kernel 7.0.12-linuxkit, aarch64, 12 processors. The toolchain is the pinned one on both (rustc 1.101.0 in the container).

### The scratch copies

| Folder | What it is |
| --- | --- |
| `target/design1-174/tree2/` | An export of main with `frozen-change.diff` applied and nothing else. `git apply --check --reverse --directory=target/design1-174/tree2 tasks/174-api-answer-cut-flaky/frozen-change.diff` passes on it. Its build folder was `target/design1-174/build2/` |
| `target/design1-174/tree/` | An export of main with the probes: counters and two switches in the two servers, a file `probe.rs` in each of the two targets, and the changed text of the two cases. Its build folder was `target/design1-174/build/` |
| `target/design1-174/logs/` | The logs of the runs on macOS, and the four empty files that took the output of the containers |
| `target/design1-174/linux/`, `linux2/`, `linux3/`, `linux4/` | The scripts and the logs of the four container runs |

### The probes

**The servers.** In the scratch copies of `crates/pero-api/src/server/connection.rs` and `crates/pero-dashboard/src/connection.rs` the task of a connection remembers the deadline of its answer and how often it has found the sleep of the answer pending. When the connection ends, it adds one to one of five counters of the process:

- `on_time`: ended by itself before the deadline of the answer;
- `late_first_pass`: ended by itself with the clock at or past the deadline, and the sleep of the answer had never been looked at. The pass in which the answer became ready wrote it all. This is M1 of the specification;
- `late_later_pass`: the same, after the sleep had been found pending at least once. A later pass wrote the rest. With the server as it is this is M2, or a later pass that was under way; with the server that looks first only the second is left;
- `failed`: ended with an error;
- `cut`: closed by the sleep of the answer.

Two switches change the server. `never_cut`: a sleep of the answer that has completed does not end the task (the fault F1 and F2 of the specification). `sleep_first`: at the start of every pass, before the connection is polled, a deadline of the answer that the clock has reached closes the connection.

**The loops.** `probe.rs` of each target has a test `probe_old_order` and a test `probe_new_order`. Each runs the body of the case `PROBE_N` times, each round with a server of its own, beside `PROBE_LOAD` threads that spin, and prints how many rounds gave the whole answer, the sizes that `x` read, and the counters. `PROBE_MODE` is `never_cut` or `sleep_first`. The round of the frozen order of case 41 is this, in a file of the target `dashboard_ui`, with `BIG16_BYTES`, `Ui`, `secs`, `t` and `with_daemon_and` of `tests/acceptance/tests/dashboard_ui/support.rs`. It is what the cases 17 and 18 of the test cases need. It is the round that ran, without its lines for the counters of the scratch servers and for the times of its steps; in this shorter form it was not run:

```rust
let limits = UiLimits {
    answer_timeout: secs(20),
    ..UiLimits::default()
};
let (sb, script, daemon, ui) = with_daemon_and(41, limits);
let mut x = ui.raw();
let mut request = ui.head(
    "POST",
    &ui.api_target("daemon_status"),
    "Content-Length: 5\r\n",
);
request.extend_from_slice(b"big16");
x.send(&request);
wait_for("the sleep of the answer, until T(20)", || {
    (ui.clock.next_deadline() == Some(t(20))).then_some(())
});

ui.clock.advance(secs(20));
let bytes = x.rest();

assert_eq!(script.finished(), 1);
if bytes.len() >= BIG16_BYTES {
    whole += 1;
}
let Ui { served, .. } = ui;
assert_eq!(served.stop(), Ok(()));
daemon.stop();
drop(sb);
```

The threads beside it are plain threads, started before the first round, that multiply a number in a loop until a flag stops them; the flag is set and the threads are joined after the last round. The round of the proposed order has `max_connections: 1` in the limits and, in the place of the two lines after the wait, `ui.clock.advance(secs(20)); let g = ui.get(&ui.at("")); let bytes = x.rest();`, with `assert_eq!(g.status, 200)`. For case 51 the rounds have the same form with `serve_with`, `Raw::connect`, `status_request(b"big")`, `get(&sb, b"{}")` and `served.stop()` of the target `api_server`.

`probe_capacity` fills a socket pair and a loopback connection with a writer that pauses; it gave 8 192 bytes for a Unix socket on macOS and 219 264 on Linux, which the cases confirm, and for loopback TCP on macOS 711 456 to 744 328 bytes, which is less than the server gets in (up to 3 852 972): a slow writer under-measures there. The specification uses what `x` read in the proposed order, not this probe.

### Runs on macOS

One command per call. `N` is the number of rounds and `L` the number of spinning threads. The logs are in `target/design1-174/logs/`.

| Log | What | Result |
| --- | --- | --- |
| `case67.log`, `tree2-case67.log`, `scratch-case67.log` | `ops_wire_prune case_67` on the worktree, on `tree2` and on `tree` | 1 passed, each |
| `mac-api-alone-01.log`, `mac-ui-alone-01.log` | The two unchanged targets, alone | 48 passed; 49 passed |
| `mac-capacity.log` | `probe_capacity` | See above |
| `mac-api-old-n300-load0.log` | Case 51, frozen order, N 300, L 0 | Whole 0. Sizes 8 192 (197), 16 384 (102), 24 576 (1) |
| `mac-api-new-n300-load0.log` | Case 51, proposed order, N 300, L 0 | Whole 0. 8 192 in every round |
| `mac-api-old-n500-load24.log` | Case 51, frozen order, N 500, L 24 | Whole 0. Sizes 8 192 (428), 16 384 (72) |
| `mac-api-new-n500-load24.log` | Case 51, proposed order, N 500, L 24 | Whole 0. 8 192 in every round |
| `mac-ui-old-n300-load0.log` | Case 41, frozen order, N 300, L 0 | Whole 0. Sizes 327 212 to 3 183 308 |
| `mac-ui-new-n300-load0.log` | Case 41, proposed order, N 300, L 0 | Whole 0. Sizes 327 212 to 2 928 576 |
| `mac-ui-old-n500-load24.log` | Case 41, frozen order, N 500, L 24 | **Whole 144**, each 16 777 585 bytes: `late_first_pass` 4, `late_later_pass` 140. Cut 356 |
| `mac-ui-new-n500-load24.log` | Case 41, proposed order, N 500, L 24 | Whole 0. Sizes 523 404 to 2 372 768 |
| `mac-ui-new-n200-load24-phases.log` | Case 41, proposed order, N 200, L 24, with the time of each step | Whole 0, at most 2 275 244 bytes. Until the sleep is seen: 274 ms on average, 1 490 ms at the longest. The move and the answer of `g`: 153 ms and 660 ms. The rest of `x`: 0 ms and 4 ms |
| `mac-ui-old-sleepfirst-n500-load24.log` | Case 41, frozen order, server that looks first, N 500, L 24 | Whole 6: `late_first_pass` 5, `late_later_pass` 1. Cut 494 |
| `mac-load-generator-1.log`, `mac-load-generator-2.log` | Case 51, proposed order, N 12 000, L 24, twice; they were the load for the runs of the whole targets below, 302 and 290 seconds | Whole 0. 8 192 in every one of 24 000 rounds |
| `mac-ui-unchanged-load-01.log` to `-12.log` | The unchanged target `dashboard_ui` of the worktree, 12 runs, three at once, beside the first load program | **Run 04 failed**: `time_limits.rs:120:5`, `16777585 bytes`, 48 passed and 1 failed. The other 11 passed |
| `mac-ui-changed-load-01.log` to `-14.log` | The changed target `dashboard_ui` of `tree2`, 14 runs, three at once; 13 of them beside the second load program | 49 passed, each |
| `mac-api-changed-load-01.log` | The changed target `api_server` of `tree2`, once, just after the load had ended | 48 passed |
| `tree2-both-alone-01.log` | The two changed targets of `tree2`, alone | 48 passed; 49 passed |
| `tree2-fmt.log`, `tree2-clippy.log`, `tree2-clippy-2.log` | `cargo fmt --all -- --check`, and `cargo clippy -p pero-acceptance --all-targets --locked --offline -- -D warnings`, on `tree2` | Both ended with 0, before and after the last edit of a comment of case 51 |
| `mac-nevercut-changed-case51.log`, `mac-nevercut-changed-case41.log` | The two changed cases by their names, against the server that never cuts | Case 51 failed after 60.02 s at `tests/acceptance/src/http.rs:42:25`, `… cannot read the header of the answer: Resource temporarily unavailable (os error 35)`. Case 41 failed after 60.06 s at `tests/acceptance/src/ui.rs:366:17`, `the connection of GET /<key>/ on 127.0.0.1:<port> was kept open after 0 bytes` |
| `mac-api-new-sleepfirst-n300-load0.log` | Case 51, proposed order, server that looks first, N 300, L 0 | Whole 0. 8 192 in every round |
| `mac-ui-new-sleepfirst-n200-load0.log` | Case 41, proposed order, server that looks first, N 200, L 0 | Whole 0. Sizes 327 212 to 3 852 972 |
| `mac-smallbody-changed-case51.log`, `mac-smallbody-changed-case41.log` | The two changed cases by their names, with `BIG_BYTES` 4 096 and `BIG16_BYTES` 65 536 in the scratch support files (the fault F4); the constants were put back afterwards | Both failed after 60.0 s at `tests/acceptance/src/wait.rs:26:13`: `the watchdog of 60 seconds has passed while waiting for the sleep of the answer, until T(20)` |

Settings read with `sysctl`, none changed: `net.local.stream.sendspace` and `recvspace` 8 192; `net.inet.tcp.sendspace` and `recvspace` 131 072; `net.inet.tcp.autosndbufmax` and `autorcvbufmax` 4 194 304; `kern.ipc.maxsockbuf` 8 388 608.

### Runs on Linux

Four runs of one container each, one after the other, `pero-linux-design1-174`, image `ubuntu:26.04`, the volumes `pero-linux-cargo` and `pero-linux-target-137`, the source mounted read-only, every cargo command as the user 1001 with `--locked --offline`, under an outer limit of two hours. Each script ran case 67 first on every tree, and cleared its build folders under `/tgt/u174d` with `cargo clean` at its end. Nothing in the scripts sleeps. The trees: W is the worktree as it is, N is `tree2`, S is `tree`.

**Run 1** (`target/design1-174/linux/`, 19 minutes). The counted repeats, as the head of `user.sh` lists them:

- Probes of S: case 51 in the frozen and in the proposed order, 2 000 rounds each beside 0, 12 and 24 threads, and 2 000 rounds each beside three copies of the unchanged target `api_server` (12 runs each); case 41 in both orders, 400 rounds each beside 0, 12 and 24 threads; the server that looks first, 2 000 rounds of case 51 and 400 of case 41 in the frozen order beside 12 threads; the server that never cuts, 5 rounds in the frozen order and 1 in the proposed order for each case, and the two changed cases by their names, once each.
- The targets of W and of N, the same counts for both: `api_server` 30 runs alone and 40 rounds of four at once (160 runs); `dashboard_ui` 60 runs alone and 40 rounds of four at once (160 runs).

Results (`probes.summary.log`, `run.log`, `kernel.log`, the `*.results.log` files):

| What | Result |
| --- | --- |
| Settings read under `/proc/sys`, none changed | `net.core.wmem_default` and `rmem_default` 212 992; `wmem_max` and `rmem_max` 4 194 304; `tcp_wmem` 4 096, 16 384, 4 194 304; `tcp_rmem` 4 096, 131 072, 33 554 432 |
| `probe_capacity` | Unix 219 264; loopback TCP 2 634 240 at the first refusal, 2 729 472 in all |
| Case 51, frozen order, 2 000 rounds each | L 0: whole 8 (all `late_later_pass`). L 12: whole 84 (2 and 82). L 24: whole 0. Beside the three copies: whole 10. Each whole answer 4 194 399 bytes |
| Case 51, proposed order, 2 000 rounds each | Whole 0 in all four; 219 264 bytes in every one of 8 000 rounds |
| Case 41, frozen order, 400 rounds each | L 0: whole 0. L 12: whole 45 (5 and 40). L 24: whole 27 (1 and 26). Each whole answer 16 777 585 bytes |
| Case 41, proposed order, 400 rounds each | Whole 0 in all three; 2 634 240 bytes in every one of 1 200 rounds. The move and the answer of `g`: 0 to 2 ms on average, 49 ms at the longest |
| The server that looks first, frozen order, L 12 | Case 51: whole 3 of 2 000, all `late_first_pass`. Case 41: whole 4 of 400, all `late_first_pass` |
| The server that never cuts | Frozen order: whole 5 of 5, for each case. Proposed order: the loop failed at the watchdog, `http.rs:42:25` after 62.6 s and `ui.rs:366:17` after 61.0 s. The changed case 51 by name: failed, `… cannot read the header of the answer: Resource temporarily unavailable (os error 11)`. The changed case 41 by name: failed, `… was kept open after 0 bytes: Resource temporarily unavailable (os error 11)` |
| Unchanged `api_server` (W) | Alone, 30 runs: no failure of case 51. Four at once, 160 runs: **3 failures of case 51** (runs 28.2, 33.4 and 36.4), each `time_limits.rs:95:5`, `4194399 bytes` |
| Changed `api_server` (N) | 30 runs alone and 160 four at once: no failure of case 51 |
| Unchanged `dashboard_ui` (W) | 60 runs alone and 160 four at once: no failure |
| Changed `dashboard_ui` (N) | 60 runs alone: no failure. 160 four at once: 3 failures, all `stop_and_log::case_44_after_the_stop_the_port_is_gone` at `stop_and_log.rs:32:5` (specification, 8.4); none of case 41 |

**Run 2** (`target/design1-174/linux2/`, 6 minutes), with `curl` installed. The counted repeats, the same for W and for N: case 51 by its exact name, 1 000 runs one at a time and 250 rounds of four at once; case 41 by its exact name, 500 runs one at a time and 125 rounds of four at once; the whole targets `api_server` and `dashboard_ui`, 20 runs alone and 10 rounds of four at once each.

Result: **no failure in any series, for W and for N.** So one case run by its name, alone in its process, does not show the old failure: 0 of 2 000 runs of the frozen case 51 and 0 of 1 000 of the frozen case 41. The case needs other threads beside it, which in a run of the whole target are the other tests.

**Run 3** (`target/design1-174/linux3/`, 8 minutes), with `curl` installed. The counted repeats, the same for W and for N: the whole target `api_server`, 400 rounds of four at once (1 600 runs); the whole target `dashboard_ui`, 400 rounds of four at once (1 600 runs); the whole target `api_server`, 200 runs one at a time.

Results (`run.log`, `failures.summary.log`, the `FAILED-*.log` files):

| Series | Failed runs | Which cases |
| --- | --- | --- |
| Unchanged `api_server`, four at once, 1 600 runs (1 minute 48 seconds) | 9 | **7 of case 51**, each `4194399 bytes`. 2 of `socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts`: `the daemon has ended before it answered a request, with the exit code 1`, and the daemon wrote `cannot listen on the socket …/pero.sock: another process is listening on it` |
| Changed `api_server`, four at once, 1 600 runs | 0 | |
| Unchanged `dashboard_ui`, four at once, 1 600 runs | 4 | **2 of case 41**, each `16777585 bytes`. 1 of `stop_and_log::case_44_…`. 1 of `no_request::case_36_…`: `ui of case 36 returned at its start: Err("cannot listen on 127.0.0.1:0: Address already in use (os error 98)")` |
| Changed `dashboard_ui`, four at once, 1 600 runs | 8 | None of case 41. 3 of `stop_and_log::case_44_…`. 4 of `start::case_3_a_port_that_is_held_gives_the_bind_error_and_no_output`: `the held listener has a connection or failed: Ok(…)`. 1 of `pages::case_21_…`: `cannot listen on 127.0.0.1:0: Address already in use (os error 98)` |
| Unchanged and changed `api_server`, one at a time, 200 runs each | 0 and 0 | |

**Run 4** (`target/design1-174/linux4/`, about 3 minutes), with `curl` installed. It was made to take the order of the series out of a comparison: in the runs 1 and 3 the changed tree always ran after the unchanged one, and it had more failures of other cases of `dashboard_ui`. The counted repeats: the whole target `dashboard_ui`, four at once, in this order: N 200 rounds, W 200 rounds, N 200 rounds, W 200 rounds (800 runs each time, 1 600 runs of each tree).

Results (`run.log`, `failures.summary.log`, the `FAILED-*.log` files):

| Series, in the order in which they ran | Failed runs | Which cases |
| --- | --- | --- |
| Changed `dashboard_ui`, first, 800 runs | 1 | 1 of `stop_and_log::case_44_…` |
| Unchanged `dashboard_ui`, second, 800 runs | 1 | 1 of `stop_and_log::case_45_a_stop_waits_for_nothing`, at `stop_and_log.rs:64:5`: `the port <n> still serves the pages of a stopped ui`, with an answer 200 |
| Changed `dashboard_ui`, third, 800 runs | 3 | 1 of `gate_host_origin::case_14_…`: `cannot listen on 127.0.0.1:0: Address already in use (os error 98)`. 1 of `start::case_3_…`. 1 of `stop_and_log::case_44_…` |
| Unchanged `dashboard_ui`, fourth, 800 runs | 8 | **3 of case 41**, each `time_limits.rs:120:5`, `16777585 bytes`. 3 of `stop_and_log::case_45_…`. 1 of `start::case_3_…`. 1 of `no_request::case_36_…`, port 0 as above |

So the changed tree had no failure of case 41 in its 1 600 runs and the unchanged one had 3; and of the other cases the changed tree had 4 failures and the unchanged one 6, with more in the later series whichever tree it was.

**The four runs together**, for the whole targets on Linux, unchanged and changed: `api_server` one at a time, 250 runs each, no failure of case 51; `api_server` four at once, 1 800 runs each, 10 failures of case 51 and none; `dashboard_ui` one at a time, 80 runs each, no failure; `dashboard_ui` four at once, 3 400 runs each, 5 failures of case 41 and none. The failures of the seven other cases are in the specification, 8.4.

### Things to know about these runs

- **Case 67 on the scratch tree `tree`.** On the worktree and on `tree2` case 67 was the first command of the acceptance crate, and it passed. On `tree` the first probes, which are filtered runs of `api_server` and `dashboard_ui` inside the test process, ran before case 67 was run there; case 67 then passed. No run of this design started the `pero` binary by hand, and neither target starts `pero prune`.
- **`curl` in run 1.** The container of run 1 had no `curl`, which `protocol::case_37_the_api_can_be_called_with_curl` of `api_server` needs. Every whole run of `api_server` there ended with `47 passed; 1 failed`, so the count of failed runs in `run.log` of run 1 says nothing for that target. The failures of case 51 were read from the result lines (`46 passed; 2 failed`) and from the `FAILED-*.log` files. The runs 2, 3 and 4 installed `curl`.
- **The load “beside three copies” in run 1** lasted 7 of the 38 seconds of the probe, because the whole target runs in a tenth of a second on Linux. Those two probes are runs with almost nothing beside them.
- **The tree N in run 1** was copied before the last edit of a comment of case 51. The code of the two cases was the same as in `frozen-change.diff`; three comment lines differed. The runs 2, 3 and 4 copied the final text.
- **Seven other cases failed** in the runs with four copies at once: the cases 44, 45, 3, 36, 21 and 14 of `dashboard_ui` (23 runs of 6 800) and case 03 of `api_server` (2 runs of 3 600). They are described in the specification, 8.4, with causes that were read and not proven, and the rows R5 and R6 of its section 12 are for them. None is case 41 or case 51. Over all the runs the changed tree had more of them in `dashboard_ui` than the unchanged one, 15 against 8; the change touches none of these cases. Run 4, with the two trees in turns, had 4 in the changed tree and 6 in the unchanged one: the counts rise with the place of a series in its container and do not follow the tree. Why a later series has more was not looked into.
- **How the logs were read.** The brief asks that logs are read with the Read tool. Several times this session searched a log with `grep` and once read the end of one with `tail`, and it read the `run.log` of a container a few times while that container ran. Nothing was changed by it.
- **A case by its name shows nothing.** Run 2 was made to measure a recipe for later roles, the one case repeated by its exact name. It does not show the old failure, so the recipe of the specification, 9.1, is the whole target four at once, which run 3 measured.
- **The runs on macOS shared the machine** with three other sessions that were building, and the second container ran while the last probes on macOS ran (the two with the server that looks first, and the two of the fault F4). The rates of the frozen order depend on such load; the results of the proposed order do not.

### Not run

- `scripts/check.sh` as a whole, on either system.
- Anything on Linux on x86-64.
- The fault of case 15 of the test cases (a deadline one second later).

### Refused commands

None. No command of this session was refused by the permission check.

### `~/.pero`

`ls -d ~/.pero` at the start and at the end: no such folder.

### Leftovers

Nothing of this design can be removed without `rm`, so it all stays. Every path but the last is inside the worktree of the task, under the folder `target/`, which git ignores, and goes with the worktree when the main session removes it; the last is in a Docker volume:

- `target/design1-174/tree/` and `target/design1-174/tree2/`: the two scratch copies of the source.
- `target/design1-174/logs/`: the logs of the runs on macOS.
- `target/design1-174/linux/`, `target/design1-174/linux2/`, `target/design1-174/linux3/`, `target/design1-174/linux4/`: the scripts and the logs of the container runs, among them several hundred `FAILED-*.log` files of run 1.
- `target/design1-174/diff-api.diff` and `target/design1-174/diff-ui.diff`: two scratch diffs.
- In the Docker volume `pero-linux-target-137`: the folder `u174d`, and in it what `cargo clean` left of the build folders `w`, `s` and `n`, which each container cleared at its end.

The two build folders on macOS, `target/design1-174/build/` and `target/design1-174/build2/`, are gone: `cargo clean` removed them, 3.7 GiB together. No container of this design is left: each was started with `--rm` and ended by itself.

## Acceptance tests (the change of the frozen cases)

Step 2a, iteration 1, after design review 1 (`Ruling: the change stands`). No test was written anew: the two frozen cases got the text of `frozen-change.diff`, and no other line under `tests/acceptance/` was written.

### The files and the tests

| File | Test | Test case |
| --- | --- | --- |
| `tests/acceptance/tests/api_server/time_limits.rs` (changed, 17 lines added and 3 removed) | `time_limits::case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time` of the target `api_server` | 1 (O1, O3, O4, H1) |
| `tests/acceptance/tests/dashboard_ui/time_limits.rs` (changed, 12 lines added and 5 removed) | `time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time` of the target `dashboard_ui` | 2 (O2, O3, O4, H1) |

No other file under `tests/acceptance/` was added or changed by this task.

### The merges of main

The branch was updated with main twice, each time by a merge, never a rebase, and without a conflict:

| Merge commit | Main that was merged | What main brought |
| --- | --- | --- |
| `2be2b52` | `e30dee5` (211-scheduler-limits) | `crates/pero-scheduler`, the target `scheduler_limits`, a section of `docs/open-questions.md` |
| `619a9b2` | `80a1c1c` (303-daemon-run-queries) | `crates/pero-api` (a new module and its unit tests, one line of `Cargo.lock`), the target `daemon_run_queries`, a section of `docs/open-questions.md` |

Main moved from `e30dee5` to `80a1c1c` while the runs on the first merge were under way. The second merge was made with the change of the two files already in the working tree and not yet committed; main touches neither file. Everything below that counts was run again on the tree of the second merge.

`docs/open-questions.md` after the merges: the sections of 211 and 303 stand where main has them, and the section `## 174-api-answer-cut-flaky` stands whole at the end. Against main `80a1c1c` the file has 15 lines added and none removed, which is the section of 174; against the first merge it has 16 lines added and none removed, which is the section of 303.

### How the diff was applied

- `frozen-change.diff` in the tree is the git blob `c7c2a4fd50fe23d14b48cda24ceb2b5505b4e64f`, the one of `cbf9c61` that the ruling names.
- On the tree of the first merge: `git apply --check tasks/174-api-answer-cut-flaky/frozen-change.diff` ended with 0, `git apply --numstat` printed `17 3 tests/acceptance/tests/api_server/time_limits.rs` and `12 5 tests/acceptance/tests/dashboard_ui/time_limits.rs`, and `git apply` with the same file ended with 0. Nothing was typed by hand.
- `git apply --check --reverse` with the same file ends with 0 on the changed tree, after the first and after the second merge.
- `git diff --numstat 619a9b2 -- tests/acceptance crates`, and the same with `--stat`, names exactly the two files with 17 and 3, and 12 and 5 (29 lines added, 8 removed), and nothing under `crates/`. `git status --short` shows the two files and nothing else, also after the whole check.
- The diff of the two files against the merge was read against the block of the ruling in `design-review-1.md`: the same lines, word for word.

### What ran

macOS 27.3, arm64, in the worktree, every cargo command with `--locked`, one command at a time. Another session worked on the machine at the same time. The logs are in `target/acc-174/`.

On the tree of the second merge `619a9b2` with the change, which is the tree of the commit of this step:

| Log | Test case | Command | Result |
| --- | --- | --- | --- |
| `11-case67.log` | 3 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 46 filtered out |
| `12-list-api-after.log`, `12-list-ui-after.log` | 7 | `cargo test -p pero-acceptance --test api_server --locked -- --list`, and the same for `dashboard_ui` | 48 tests and 49 tests. Each list is byte for byte the list taken before the diff was applied (`02-list-api-before.log`, `02-list-ui-before.log`, on the tree of the first merge; main `80a1c1c` touches neither target) |
| `13-fmt.log` | 8 | `cargo fmt --all -- --check` | Ended with 0, no output |
| `14-clippy.log` | 8 | `cargo clippy -p pero-acceptance --all-targets --locked -- -D warnings` | Ended with 0, no warning |
| `15-api-1.log` to `15-api-3.log` | 5 | `cargo test -p pero-acceptance --test api_server --locked`, three runs, one at a time | 48 passed, 0 failed, each; case 51 is among them |
| `16-ui-1.log` to `16-ui-3.log` | 6 | `cargo test -p pero-acceptance --test dashboard_ui --locked`, three runs, one at a time | 49 passed, 0 failed, each; case 41 is among them |
| `17-check.log` | 10 | `scripts/check.sh`, whole | Ended with 0; the last line is `==> all checks passed`. 113 lines `test result: ok` (99 test programs and 14 documentation test runs), none that is not `ok`; 5 748 tests passed, 0 failed, 0 ignored, 0 filtered out. No line has `FAILED` or `panicked`. `api_server` 48 passed and `dashboard_ui` 49 passed, with case 51 and case 41 |

On the tree of the first merge `2be2b52`, before main moved (the same commands; they are superseded by the table above):

| Log | Command | Result |
| --- | --- | --- |
| `01-case67.log` | Case 67, alone and first | 1 passed |
| `02-list-api-before.log`, `02-list-ui-before.log` | The two lists, before the diff was applied | 48 tests and 49 tests |
| `03-fmt.log`, `05-clippy.log` | The two commands of case 8, with the change | Both ended with 0 |
| `04-list-api-after.log`, `04-list-ui-after.log` | The two lists, with the change | The same as before the change |
| `06-api-1.log` to `06-api-3.log`, `07-ui-1.log` to `07-ui-3.log` | The two targets with the change, three runs each, one at a time | 48 passed and 49 passed, each |
| `08-check.log` | `scripts/check.sh`, whole | Ended with 0. Only its first 590 lines were read: 8 result lines, all `ok`, 393 passed. It was not tallied further, because the tree was replaced |

So the changed target `api_server` ran 8 times and the changed target `dashboard_ui` 8 times in this step, 6 alone and 2 inside a whole check each, with no failure. The 8 runs of `dashboard_ui` were spread over about twenty minutes, at most three within a minute, far below 100.

Nothing was flaky: no test failed in any run of this step, and nothing was rerun because of a failure.

Seen in `17-check.log` and not of this task: four notices of the test harness that a test `has been running for over 60 seconds` (case 25 of `platform_attempt`; cases 26, 27 and 28 of `platform_walk`); each of the four then passed.

### How the log of the whole check was counted

`17-check.log` has 6 613 lines. A helper session of this step read it whole with the Read tool, in 13 pages without a gap, and returned every result line with its line number, its target and its numbers; it used no search command. This session checked that report against the file at the lines 278, 2001 to 2003, 2040 to 2056, 3264 to 3270, 4841 to 4843, 5255 and 6525 to 6614, and against the first eight result lines that it had read itself in `08-check.log`; all agree. That no line has `FAILED` or `panicked` is by that reading of every line, without a search tool, and by the exit code 0 of a script that runs `cargo test --no-fail-fast` under `set -e`.

### The plan of section 9, and what remains

Section 9.2 gives this step one part of row 1, on macOS: the two targets alone, once each, and `scripts/check.sh` once. It is done, above. No run on Linux belongs to this step, and none was made.

What remains, by sections 9 and 10 and the test cases:

- **Code reviewer:** row 1 again (the two targets and `scripts/check.sh`, after case 67); row 2, the loop of the fault F3 on macOS with its control (cases 17 and 18); the seeded faults F1, F2, F4 and F5 (cases 13 to 16); the second half of case 4 and case 9 on `git diff main...HEAD`; the reading cases 23 to 26.
- **Integration tester:** row 1 again; row 3, on macOS, 24 runs of `dashboard_ui` and 12 of `api_server`, four at once (case 19); rows 4 and 5, in a Linux container: the old failure for a scratch copy of main, then the branch, 1 600 runs of `api_server` four at once and 40 runs of each target one at a time (cases 20 to 22).
- **The session that publishes:** row 6, the check of the pull request on Linux on x86-64 (case 12).
- **Main session:** the freeze of the two files at the commit of this step, and case 11 before the merge.

### Not run, and not verified by this step

- Anything on Linux, in a container or on x86-64.
- The old order of the two cases, any loop under load, any seeded fault, any run with copies of a target at once.
- The unchanged targets of main as a comparison: the lists of case 7 are the only thing taken before the change.
- The count of the log of the whole check is a helper's reading, checked at the lines named above and not line by line by this session.

### Where this step left the brief or its rules

- The brief of the step names case 67, the two targets three times each, `cargo fmt` and `scripts/check.sh`. The test cases also give the author case 7 (the two lists before and after) and the second command of case 8 (clippy on the acceptance crate); both were run, as the specification has them.
- The second merge of main was not in the brief of the step; main had moved, and the runs were repeated on the new tree.
- The lists of case 7 were compared with `diff` and `cmp`, and the headings of `docs/open-questions.md` were listed with `grep -n`; the brief asks that the output of long commands is read with the Read tool. The lists and the ends of the logs were also read with it.
- The log of the whole check was read by a helper session and not by this one, as said above.

### Refused commands

None.

### `~/.pero` and processes

`ls -d ~/.pero` at the start and at the end: no such folder. `pgrep -fl "pero "` at the end shows no process of this step. The `pero` binary was never started by hand, and `pero prune` was not started.

### Leftovers

Nothing of this step can be removed without `rm`, so it stays: the folder `target/acc-174/` in the worktree, which git ignores, with 32 files, about 1.1 MiB: the logs named above and six small files that took the standard error of the list commands, which were not read. It goes with the worktree when the main session removes it. This step made no scratch copy, no build folder of its own, no container and no Docker volume.

## Publish

Attempt 1. The head that is pushed is the commit that adds this section; its parent is f0c8d4d, the head that code review 1 and integration 1 approved.

### What was checked before the push

- `git fetch origin`: `origin/main` is still 80a1c1c and is an ancestor of the branch, so main was not merged and nothing was run again. The tree that the integration tester checked differs from f0c8d4d only by `integration-1.md`; that run of `scripts/check.sh` is taken from its report and was not repeated here.
- The tree was clean, and the branch was 7 commits ahead of `origin/main`.
- The freeze: `git diff --exit-code c77f7b2 HEAD` for `tests/acceptance/tests/api_server/time_limits.rs` and `tests/acceptance/tests/dashboard_ui/time_limits.rs` is empty. `git diff --stat origin/main...HEAD` names ten files: those two, `docs/open-questions.md` and seven files of the task folder. No other file under `tests/acceptance/` differs from main.
- No pull request was open in the repository.
- The added lines of `git diff origin/main...HEAD` were searched, without regard to case, for a home folder path of macOS or of Linux, the temporary folders of macOS, the account name, the name of the folder that holds the checkout, the names of organizations, a host name, and the at sign. The only hits are the hunk headers of `frozen-change.diff` and two lines that name the `sysctl` settings of local sockets; none is a machine path, a name or an address.

### Not verified by this step

- No test and no check was run locally by this step.
- Row 6 of section 9.2 of the specification (test case 12), the check of the pull request on Linux on x86-64, runs after the push; its result is in the report of this session to the main session and not in this file.

### Refused commands, `~/.pero`, leftovers

No command was refused up to this commit. `ls -d ~/.pero` at the start: no such folder; `pero` was not started. The folder `target/publish-174/` in the worktree, which git ignores, holds the scratch files of this step (the diff that was searched, the body of the pull request, and later the log of the check); it stays, and goes with the worktree.
