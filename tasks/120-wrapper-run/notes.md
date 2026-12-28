# 120-wrapper-run: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 120-wrapper-run` of `docs/open-questions.md` (assumptions A1 to A13; A4 and A5 carry a question for the person).

### The prototype

A throwaway program, `target/proto-120/` (ignored by git), with path dependencies on `pero-contracts` and `pero-platform`. It ran on macOS only, with the toolchain of the repository, built offline. Every signal went through `pero_platform::send_signal`, for the process group or the process of a `/bin/sh` child that the program had started itself with `process_group(0)` and had not collected; a type asserted “not collected” before every send. Every child ended by itself within five seconds. No `pero` process was started.

What it showed:

| Part | What ran | Result |
| --- | --- | --- |
| `observe` | 300 children `exit 3`, a SIGCHLD listener made before each spawn | At every notification `process_start` already returned `Ok(None)` and `try_wait` collected at once. A kill for a group that holds only the ended, held leader: `NoSuchProcess`, 300 of 300 |
| `sweep` | A shell that notes the termination signal and lives on, with a child that ignores it; a shell that dies of it, with such a child | After the kill of the group the end of the shell was seen without collecting; for a moment `try_wait` still said “not ended”. A second kill for the group, with the leader ended and held, killed the child that had outlived the shell; a third answered `NoSuchProcess` |
| `loops` | Each of the two 100 times, with the collect loop of S8 | First: “ended” was visible at once after the kill in 13 rounds, and in those the collect needed one more notification; no round hung; every shell `signaled 9`. Second: every sweep answered `Sent`, every shell `signaled 15`, no process was left |
| `misc` | Small facts | `yes` in a pipe dies of SIGPIPE (status 141): the dispositions of a step are the defaults. `/bin/sh -c 'sleep 2'` replaces itself with `sleep` on macOS; a compound command keeps the shell. Standard input of `/dev/null` reads as ended; `/dev/fd/1 -ef /dev/null` holds |
| `scenarios` | Sections 5.5 and 5.6 as one function on a `ManualClock`, with the commands of `test-cases.md` (with `sleep 5` in place of `sleep 30`); a stop request was an event inside the process | The expected values of acceptance cases 5 and 9 to 17 and of unit cases 32 to 35, 38 and 39 came out as written: for example `[Terminate→Group, Kill→Group]` with `signaled 15` for SLEEP; `exited 7` with `stop` for TRAP; the four signals, `signaled 9` and `ended_at = T0 + 70 s` for STUBBORN; the child of LEFTOVER gone at once and no `survived.txt`; `survived.txt` written for BACKGROUND; `requested` when a request and the deadline came together; no `stop` when the shell had ended at the look; the end of the grace at `T0 + 610 s` after a jump of the clock to `T0 + 600 s` |

| `stop-signal` | The program started itself as a stand-in wrapper, in a new process group, and held it; the stand-in read its input, installed its listener for SIGTERM and ran the same function. The request was `Terminate` for the process of the held stand-in | Sent at once, 60 rounds: the stand-in died of signal 15 every time, with no result and no `started.txt`, which is outcome (ii) of acceptance case 20. Sent when the command was ready, 20 rounds: the stand-in exited with 0 and reported `signaled 15` with `requested`, as cases 17 and 18 expect. Sent after the listener existed and before the shell was started, 20 rounds: the same result, so the listener keeps a request that comes before the first look (R5), which is outcome (i) of case 20. In all 20 ready rounds the stand-in led its own group, the step was in another, and neither was the group of the program |

The plain commands GATE, STDIN and WHO and the SIGPIPE check were also run once under `/bin/sh` with the environment `PATH=/usr/bin:/bin`, without any signal.

Not run: anything on Linux; a real `pero wrapper` on the clock file; the `Stopper` with its held flag; acceptance case 19 and the cases through a daemon. Section 13 of the specification lists what is unverified.

### Leftovers

- `target/proto-120/` in this worktree: the sources of the prototype, a copy of `Cargo.lock`, its build output and its scratch folders. It is under the ignored `target/`, is not part of any commit, and `cargo clean` in the worktree removes it.
- No process: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "proto-120"` found nothing at the end of the session.
