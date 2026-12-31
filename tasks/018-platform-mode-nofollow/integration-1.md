Verdict: approved

# Integration 1 of 018-platform-mode-nofollow

Tested: the local branch `task/018-platform-mode-nofollow` at `2afe459` (code review 2 approved), in its worktree, without merging main. Nothing was fixed; no tracked file but this one was written. No command failed, no test failed, and no test was rerun. There are no findings.

## Where it ran

- **Mac:** macOS 27.3.1 (Darwin 27.3.0, build 26C91), arm64, user id 502. `TMPDIR` is `/var/folders/mz/…/T/`.
- **The temporary folders of the tests, before the runs:** `df -Y "$TMPDIR" /tmp` named `apfs` for both, `/dev/disk3s5` mounted on `/System/Volumes/Data`. So the bound of case 46 for APFS applies.
- **Linux:** one container, `pero-linux-it1-018-run1`, `docker run --rm`, `ubuntu:26.04` (linux/arm64), kernel 7.0.12-linuxkit, aarch64, 12 processors, Rust 1.101.0. The tests ran as the ordinary user `pero` (uid 1001), umask 022, 1 024 open files, under a time limit inside the container (`timeout 7200`, and a limit on every command). Packages: `ca-certificates build-essential util-linux curl tzdata python3`. Mounts: the worktree read-only at `/src`, `target/it1-018/out` at `/out`, `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (`/e/it1-018`, ext4, `/dev/vda1`), `pero-linux-target-018` at `/tgt` (build in `/tgt/it1`), `--tmpfs /t:exec,mode=1777`. No `--privileged`, no `--cap-add`, no host network. Script: `target/it1-018/out/linux-run1.sh`, output `target/it1-018/out/run1.log`. The SHA-256 values it printed for `mode.rs`, `sys/linux.rs`, `sys/macos.rs` and `sys/proc_fd.rs` are the ones the developer recorded for the commit (`36fed893…`, `c872194f…`, `a94b182f…`, `a5451ea5…`).

Logs: `target/it1-018/logs/` (Mac) and `target/it1-018/out/` (container) in the task worktree. Git ignores both.

## The command cases (kind C)

| # | Command | Result |
| --- | --- | --- |
| 43 | `scripts/check.sh`, limit 30 minutes | **Pass.** Exit 0, `==> all checks passed`. 72 lines `test result: ok.`, 0 `FAILED`, 3 512 tests passed in total. `logs/check.log` |
| 44 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | **Pass.** Exit 0, no warning, no error. `logs/clippy-linux.log` |
| 45 | `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members tests/acceptance/tests/platform_open`, then `cargo test -p pero-acceptance --test platform --test platform_group_members --test platform_open` | **Pass**, with a note. The branch changes none of these files: the same diff against the merge base (`main...HEAD`) prints nothing, exit 0. The two-dot form prints a hunk of `Cargo.lock` (`pero-config` and `pero-ops` in the dependencies of `pero`). That hunk comes from main, which moved on after the branch was made (`1249a80`, 233). It is not a change of this task, and the publish step's merge of main removes it. The three targets pass: 64, 15 and 30 tests. `logs/case45-targets.log` |
| 46 | `cargo test -p pero-acceptance --test platform_mode -- --nocapture`, 20 times in a row, Mac, ordinary user | **Pass.** 20 of 20 runs exit 0 with `27 passed; 0 failed`. Every output has exactly one line each for `case 23:`, `case 24:` and `case 50:`, all `2 of 2 rounds passed`. **The bound holds:** the lines of cases 23 and 24 end with `0 times not found` in all 20 runs. Case 50 shows 106 to 148, which is at least 2. No output has a `did not check`, `did not run` or `a round failed` line, and none has `panicked`. Script `case46.sh`; logs `logs/c46-1.log` to `c46-20.log`, raw lines in `logs/c46-summary.txt`, table in `logs/c46-table.txt` and below |
| 47 | The command of case 46, four copies at once, Mac | **Pass.** All four exit 0 with `27 passed`. Each finished in 7.7 to 7.8 s, against about 2.1 s alone, so they ran at the same time; cargo blocked on its lock only at the start. The lines of case 46 hold: `2 of 2` in all 12 lines, `0 times not found` for cases 23 and 24, and 45 to 57 for case 50. Script `case47.sh`; logs `logs/c47-1.log` to `c47-4.log` and `logs/c47-summary.txt` |
| 48 | In the container: `cargo test -p pero-platform` and `cargo test -p pero-acceptance --test platform_mode -- --nocapture`, on ext4 and on tmpfs | **Pass** on both. `pero-platform`: 79 passed, 0 failed, on each. `platform_mode`: 27 passed on each. All six swap lines show `20 of 20 rounds passed`, `400000 calls returned` and `0 times not found` |

### Case 46 on the Mac, the 20 runs

Each cell gives rounds | calls | moves | Ok | refusal | not found.

| Run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| 1 | 2 of 2 \| 234663 \| 2012 \| 5281 \| 229382 \| 0 | 2 of 2 \| 170139 \| 2016 \| 25721 \| 144418 \| 0 | 2 of 2 \| 61266 \| 2018 \| 39784 \| 21367 \| 115 |
| 2 | 2 of 2 \| 223781 \| 2016 \| 5044 \| 218737 \| 0 | 2 of 2 \| 161904 \| 2010 \| 25186 \| 136718 \| 0 | 2 of 2 \| 58986 \| 2014 \| 38498 \| 20354 \| 134 |
| 3 | 2 of 2 \| 223807 \| 2016 \| 5117 \| 218690 \| 0 | 2 of 2 \| 163466 \| 2013 \| 25323 \| 138143 \| 0 | 2 of 2 \| 60374 \| 2012 \| 39293 \| 20954 \| 127 |
| 4 | 2 of 2 \| 228730 \| 2004 \| 5105 \| 223625 \| 0 | 2 of 2 \| 164644 \| 2010 \| 25642 \| 139002 \| 0 | 2 of 2 \| 60271 \| 2008 \| 39155 \| 20976 \| 140 |
| 5 | 2 of 2 \| 241027 \| 2010 \| 5132 \| 235895 \| 0 | 2 of 2 \| 170694 \| 2006 \| 26251 \| 144443 \| 0 | 2 of 2 \| 61821 \| 2015 \| 40101 \| 21597 \| 123 |
| 6 | 2 of 2 \| 222385 \| 2013 \| 5228 \| 217157 \| 0 | 2 of 2 \| 160768 \| 2013 \| 25344 \| 135424 \| 0 | 2 of 2 \| 58824 \| 2007 \| 38282 \| 20412 \| 130 |
| 7 | 2 of 2 \| 233898 \| 2012 \| 5273 \| 228625 \| 0 | 2 of 2 \| 166796 \| 2007 \| 25761 \| 141035 \| 0 | 2 of 2 \| 60399 \| 2008 \| 38986 \| 21307 \| 106 |
| 8 | 2 of 2 \| 229183 \| 2005 \| 5195 \| 223988 \| 0 | 2 of 2 \| 167589 \| 2009 \| 26069 \| 141520 \| 0 | 2 of 2 \| 60658 \| 2005 \| 39149 \| 21361 \| 148 |
| 9 | 2 of 2 \| 221137 \| 2011 \| 4965 \| 216172 \| 0 | 2 of 2 \| 165329 \| 2009 \| 25707 \| 139622 \| 0 | 2 of 2 \| 59784 \| 2017 \| 38373 \| 21269 \| 142 |
| 10 | 2 of 2 \| 225126 \| 2016 \| 5143 \| 219983 \| 0 | 2 of 2 \| 164421 \| 2007 \| 25787 \| 138634 \| 0 | 2 of 2 \| 59933 \| 2008 \| 38779 \| 21022 \| 132 |
| 11 | 2 of 2 \| 218320 \| 2004 \| 5190 \| 213130 \| 0 | 2 of 2 \| 157713 \| 2009 \| 25077 \| 132636 \| 0 | 2 of 2 \| 59455 \| 2008 \| 38479 \| 20866 \| 110 |
| 12 | 2 of 2 \| 225981 \| 2010 \| 5047 \| 220934 \| 0 | 2 of 2 \| 168888 \| 2011 \| 26066 \| 142822 \| 0 | 2 of 2 \| 60879 \| 2010 \| 39352 \| 21408 \| 119 |
| 13 | 2 of 2 \| 215802 \| 2010 \| 5035 \| 210767 \| 0 | 2 of 2 \| 167290 \| 2006 \| 24958 \| 142332 \| 0 | 2 of 2 \| 60112 \| 2008 \| 38351 \| 21628 \| 133 |
| 14 | 2 of 2 \| 228166 \| 2012 \| 5251 \| 222915 \| 0 | 2 of 2 \| 169873 \| 2011 \| 26435 \| 143438 \| 0 | 2 of 2 \| 60795 \| 2008 \| 38815 \| 21850 \| 130 |
| 15 | 2 of 2 \| 226465 \| 2016 \| 5311 \| 221154 \| 0 | 2 of 2 \| 165526 \| 2008 \| 25329 \| 140197 \| 0 | 2 of 2 \| 60811 \| 2004 \| 38606 \| 22078 \| 127 |
| 16 | 2 of 2 \| 216151 \| 2007 \| 5143 \| 211008 \| 0 | 2 of 2 \| 162058 \| 2005 \| 25128 \| 136930 \| 0 | 2 of 2 \| 59001 \| 2004 \| 37354 \| 21506 \| 141 |
| 17 | 2 of 2 \| 221772 \| 2012 \| 5215 \| 216557 \| 0 | 2 of 2 \| 164636 \| 2007 \| 25397 \| 139239 \| 0 | 2 of 2 \| 58715 \| 2016 \| 37748 \| 20836 \| 131 |
| 18 | 2 of 2 \| 218103 \| 2009 \| 5138 \| 212965 \| 0 | 2 of 2 \| 159283 \| 2008 \| 24764 \| 134519 \| 0 | 2 of 2 \| 58798 \| 2008 \| 37660 \| 21026 \| 112 |
| 19 | 2 of 2 \| 218668 \| 2010 \| 4971 \| 213697 \| 0 | 2 of 2 \| 158834 \| 2005 \| 24845 \| 133989 \| 0 | 2 of 2 \| 60571 \| 2014 \| 38437 \| 22014 \| 120 |
| 20 | 2 of 2 \| 226185 \| 2020 \| 5279 \| 220906 \| 0 | 2 of 2 \| 168298 \| 2009 \| 25444 \| 142854 \| 0 | 2 of 2 \| 58954 \| 2010 \| 37485 \| 21349 \| 120 |

The same three lines in the target's run inside `scripts/check.sh` (a 21st run on the Mac) read: case 23 `233049 calls, 0 times not found`; case 24 `164862 calls, 0 times not found`; case 50 `70003 calls, 120 times not found`. All are `2 of 2`.

### Linux, per file system

| Where | `cargo test -p pero-platform` | `platform_mode` | Swap lines (Ok; refusal), all `20 of 20`, `400000 calls`, `0 times not found` |
| --- | --- | --- | --- |
| ext4, `/e/it1-018` (case 48) | 79 passed, 0 failed | 27 passed | 23: 202 750; 197 250. 24: 186 224; 213 776. 50: 156 967; 243 033 |
| tmpfs, `/t` (case 48) | 79 passed, 0 failed | 27 passed | 23: 209 882; 190 118. 24: 236 857; 163 143. 50: 131 428; 268 572 |
| ext4, case 46 repeated in the container: 20 runs in a row | - | 20 of 20 runs, 27 passed each | All 60 lines `20 of 20 rounds passed; … 400000 calls returned, …, 0 times not found`. Exactly one line per case per run. No `did not check`, `did not run`, `a round failed` or `panicked` (`out/acc46-ext4-1.log` to `-20.log`) |
| ext4, `cargo test --workspace --locked --no-fail-fast` | - | - | Exit 0. 72 lines `test result: ok.`, 0 `FAILED`, 3 506 passed. That is the Mac's 3 512 less the six `sys::macos` unit tests that Linux does not compile. `out/workspace-ext4.log` |

The unit tests of `proc_fd` take their folder below `/tmp`, which is the container's overlay in both rows. After the run `/e/it1-018` and `/t` were empty.

## The whole check and the skeleton

| Command | Exit | `test result: ok.` lines | Passed |
| --- | --- | --- | --- |
| `scripts/check.sh` (Mac) | 0 | 72 (0 failed) | 3 512 |
| `cargo test -p pero-acceptance --test skeleton --locked` (Mac) | 0 | 1 | 43 |
| `cargo clippy … --target x86_64-unknown-linux-gnu -- -D warnings` (Mac) | 0 | - | - |
| `cargo test --workspace --locked` (container, ext4) | 0 | 72 (0 failed) | 3 506 |

Lines from other targets that say `did not run` appeared in the check: `config_sources: case 26 did not run`, about non-UTF-8 names on APFS, and a `pero-config` unit test. In the container a `pero-config` unit test of the stamp printed one too. These come from other tasks' tests and are expected on these systems. None comes from `platform_mode`.

## The frozen acceptance tests

- `git diff --stat ce6e17d HEAD -- tests/acceptance` prints nothing: the 11 files of `tests/acceptance/tests/platform_mode/` are as frozen.
- `git diff main...HEAD --stat` shows no change under `tests/acceptance/` other than those 11 files, all listed in `notes.md`.

## Findings

None. No test failed, so nothing is flaky and nothing comes from merged code.

Information for the publish step, not a finding. Since the merge base `b72afad`, main has changed `docs/open-questions.md` (16 lines added) and `Cargo.lock`. This branch also adds a section to `docs/open-questions.md`, so the merge of main may need a trivial resolution there. Main has not changed `crates/pero-platform` or any `platform*` acceptance target.

## What did not run

As the main session expected: the user id 0, a second user, x86_64 for real (only linted), and a macOS volume that is not APFS. No disk image was made or attached. Overlayfs was not used as `TMPDIR` for the acceptance cases. Case 49 (the pull request check) is for the publish step.

## Leftovers

Nothing was removed with `rm`. No deletion ran in a script. `cargo clean` was not run, and no process was sent a signal.

- `target/it1-018/` in the task worktree, ignored by git: `case46.sh`, `case47.sh`, `logs/`, and `out/`, which holds `linux-run1.sh`, `run1.log` and the container's logs.
- `target/debug/` grew with this step's builds. `scripts/check.sh` rewrote the dashboard's build output (`crates/pero-dashboard/pages/dist`, ignored).
- Docker volume `pero-linux-target-018`: the folder `/tgt/it1`, the Linux build output.
- Docker volume `pero-linux-ext4`: the folder `/e/it1-018`, empty.
- No container of this step is left (`--rm`, ended by itself), and no process of this step is left.
