# 026-platform-open-swap-answer: test cases

> **Work in progress, not ready for review.** Design iteration 1 was paused by the person on
> 2026-12-30 before this file was finished. The cases below are the plan; the coverage table
> and the cases for the statements M and P of the specification are not written, because those
> statements are not written. See `notes.md`, section "Work in progress (paused)".

The numbers continue those of `tasks/135-config-secrets-open/test-cases.md`, whose last case
is 43. Kinds as in 135: A an acceptance test in `tests/acceptance/tests/platform_open/`, U a
unit test of `pero-platform`, R the reviewer's reading, C a command, I the check of the pull
request on Linux.

"The swap" is the convention of 135 with the changes of this task: a case is
`rounds_of_a_case()` rounds (20 on Linux, 2 on macOS), each in a temporary folder of its own
with its own watchdog of 60 s that only ends a failing test; a round ends by its floors (at
least 20 000 calls, the floor of moves of the case, and (a) and (b) both seen), by the first
answer that is not allowed, or when the swapper has ended.

| No | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 24 (changed) | A | `t/x` regular, 0600, ten bytes `x`; `t/y` regular, 0640, twenty bytes `y`; `t/p` a symbolic link to one of them | The swap with `Follow`: the swapper renames a new symbolic link to `y`, then to `x`, over `t/p`; floor 3 000 moves | Every answer is (a) `Ok(0600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0640, me, 20)` whose file gives twenty bytes `y`; on Linux also (c) `NotRegular { path: t/p, kind: Folder }`, which need not come. Every round ends by its floors | S1, S5; 135: V4, C1, O2, O3, K5 |
| 25 (changed) | A | `t/x` regular, 0600, ten bytes `x`; `t/q` a named pipe; `t/p` a symbolic link to one of them | The swap with `Follow`, links to `q` and to `x` in turn; floor 3 000 moves | Every answer is (a) the file, or (b) `NotRegular { path: t/p, kind: NamedPipe }`; on Linux also (c) as in 24. The reader of every round ends | S2, S5; 135: N1, O6, K5 |
| 43 (changed in rounds only) | A | As in 135 | As in 135, `rounds_of_a_case()` rounds | As in 135, on both systems | S3, S5 |
| 44 (new) | A | `t/x` regular, 0600, ten bytes `x`; `t/y` regular, 0640, twenty bytes `y`; `t/p` a hard link of one of them | The swap with `Follow`: the swapper renames a new hard link of `y`, then of `x`, over `t/p`; floor 1 000 moves | Every answer is (a) or (b) of case 24, on both systems; no error. Every round ends by its floors | S4, S5; 135: V4, C1 |
| 45 | R | The diff between main and the task branch | Read `crates/pero-platform/src/open.rs` | Only the documentation comment of `open_regular` differs; it holds the text of section 5 of the specification | F1, F2 |
| 46 | R | The same diff | Read `tests/acceptance/` | The three files of `platform_open` differ exactly by the lines the specification lists; no other file under `tests/acceptance/` differs; no `cfg(target_os)`, no `unsafe`, no sleep, no read of the time | S5, S7 |
| 47 | R | The same diff | Read `tasks/135-config-secrets-open/spec.md` and `test-cases.md` | They hold exactly the new texts of section 8 with their marks, and no other line differs | M (not yet written) |
| 48 | C | The task branch on macOS | `cargo test -p pero-acceptance --test platform_open`, 20 times, output to a file | 28 passed every time; four lines `platform_open: case N: 2 of 2 rounds passed; …` every time | S5, S6 |
| 49 | I | The pull request of the task | The check on Linux | `platform_open`: 28 passed; four lines with `20 of 20 rounds passed`; the lines are copied into `notes.md` with the number of times (c) came in the cases 24 and 25 | S1 to S6, P (not yet written) |

Kinds so far: 4 A (three changed, one new), 0 U, 3 R, 1 C, 1 I. Draft decision, to confirm on
resume: no new unit test; what the function answers when the system calls a handle or a path a
folder is pinned by the unit test of case 28 and the acceptance cases 12 (b) and 16 of 135.

Not a test case but evidence of the design, recorded in `notes.md`: the changed cases were run
against wrong shapes of the function in a scratch workspace and fail them.
