# Pero task board

Written only by the main session. This file lives on the `board` branch, which is never merged. A restarted main session continues from here.

## Loop state

- Check on main: green at 7c05490 on both platforms (run 52147248380, third attempt of the macOS job).
- Running now (at most 3): 010-contracts-foundation, 001-cleanup-rules.
- Tasks blocked in a row for the same reason: 0.
- Required check on main: set on 2026-12-27 in the repository ruleset “PR rule”: `check (ubuntu-latest)` and `check (macos-latest)`, and the branch must be up to date with main before merge.

## Conventions

- Task id: the number and slug in the table. Task folder: `tasks/<id>/` on the task branch. Branch: `task/<id>`. Worktree: `.worktrees/<id>` inside the main checkout (ignored by git). The board worktree is `.worktrees/board`.
- Worktrees are created by the main session with `git worktree add`, from the latest main. `isolation: worktree` in role files is not used: in Claude Code 2.1.352 it creates a new worktree per launch from the default branch, so role sessions of one task could not share a branch.
- Role sessions: the six role files are in `.claude/agents/`. A session that was already running when they were merged does not see them as agent types (2.1.352 did not load the new folder); it then starts a general-purpose agent with the role’s model and effort from the Process table and tells it to follow the role file. A restarted main session uses the role names directly.
- Cleanup (rule from the person, 2026-12-27): no session runs `rm`. Worktrees are removed with `git worktree remove` without force, branches with `git branch -d` (`-D` only after the pull request is merged), build output with `cargo clean`, tracked files with `git rm`. Scratch files go under `target/` or the system temp directory. What cannot be removed this way stays in place and is listed under “Leftovers”. Every role prompt carries these rules until they are in `CLAUDE.md` on main.
- Steps: `design`, `design-review`, `acceptance`, `development`, `code-review`, `integration`, `merge`, `closed`, `blocked`, `waiting` (dependencies not closed).
- Iterations: `D` counts design review iterations (limit 3), `C` counts code review iterations including rounds caused by integration or the freeze check (limit 5), `P` is the design pass (1, or 2 after a return to design).
- Tasks that own the same crate run one at a time, in id order, so their files do not overlap.
- A task starts only when every task it depends on is closed.
- A designer may split a task: it lists the new tasks under a "Split" heading in `spec.md`, and the main session adds them here with their dependencies.
- An acceptance test defect found in development (a test that contradicts the approved specification) goes to the design reviewer for a short review, then to the acceptance test author for the change, and the new commit is recorded in "Frozen acceptance tests".

## Tasks

Crate names are in `CLAUDE.md` on main once task 000 is merged.

| Id | Part (crate) | Scope | Depends on | Step | D | C | P | Pull request |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 000-setup | Setup (main session) | Workspace with the crates, licenses, quality tools, `scripts/check.sh`, CI, role files, open questions file | Nothing | closed | - | - | - | #2 |
| 001-cleanup-rules | Setup (main session) | The “Cleanup” section in `CLAUDE.md` and a pointer in every role file; the macOS runner note in the open questions | 000 | merge | - | - | - | #3 |
| 010-contracts-foundation | Contracts | Workspace-wide technical decisions recorded in `CLAUDE.md` (async runtime, serialization, HTTP stack, time library, clock, errors, platform module); base types: format version, ids and names, time and duration types, the clock; module skeleton for 011 to 013 | 000 | design-review | 1 | 0 | 1 | - |
| 011-contracts-workflow | Contracts | Workflow YAML types for every first-version field, with unknown and later-wave fields rejected; the workflow schema | 010 | waiting | 0 | 0 | 1 | - |
| 012-contracts-state | Contracts | State file types: run state, step state with attempts, step result, run context, active run marker, last interval, paused state, accepted workflow record, audit record | 010 | waiting | 0 | 0 | 1 | - |
| 013-contracts-api | Contracts | API requests and responses for the workflow, run and daemon command groups; the error format; the interface between the API server and the engine side | 011, 012 | waiting | 0 | 0 | 1 | - |
| 014-platform | Platform (new crate `pero-platform`) | Proposed by the 010 design, pending its review: the system clock, the test clock read from a file, signals, process liveness, user lookup, atomic file write; the only place `unsafe` is allowed. Needs a row in the crate table of `CLAUDE.md` and a workspace dependency entry | 010 | waiting | 0 | 0 | 1 | - |
| 020-skeleton | Assembly | End-to-end skeleton: the daemon on the socket, one step, one CLI command, one passing end-to-end test, the acceptance test harness | 013, 014 | waiting | 0 | 0 | 1 | - |
| 100-workflow-parse | Workflow | YAML parsing into the contract types, format version, unknown fields and later-wave fields rejected with clear errors | 020 | waiting | 0 | 0 | 1 | - |
| 101-workflow-validate | Workflow | Layer 1 validation: step ids, dependencies and cycles, required timeout, parameter defaults against types, content hash | 100 | waiting | 0 | 0 | 1 | - |
| 102-workflow-cron | Workflow | Cron expression and time zone: validation, fire times and intervals, the summer and winter time rules | 101 | waiting | 0 | 0 | 1 | - |
| 110-state-runs | State store | The state store interface and the file implementation for runs: run folder, YAML copy, context file, run and step state with attempts, atomic writes, active run markers, “take the run if nobody owns it” | 020 | waiting | 0 | 0 | 1 | - |
| 111-state-workflows | State store | Accepted workflow copy with version and hash, paused state, last scheduled interval, audit records, run history listing | 110 | waiting | 0 | 0 | 1 | - |
| 112-state-logs | State store | Reading step logs: tail, search, following from a position, one file per attempt | 111 | waiting | 0 | 0 | 1 | - |
| 120-wrapper-run | Wrapper | Runs a command through sh in its own process group with an explicit environment, writes the result file, enforces the timeout with the termination signal, the wait and the group kill; process liveness by PID and start time | 020, 014 | waiting | 0 | 0 | 1 | - |
| 121-wrapper-logs | Wrapper | Log capture into one file per attempt with timestamps and stream markers, secret masking, the size cap with head and tail | 120 | waiting | 0 | 0 | 1 | - |
| 130-config-main | Config and spaces | Main TOML file, built-in defaults, `PERO_DAEMON_` overrides, the three roots, socket path, global limit, retention rules, PATH, log level | 020 | waiting | 0 | 0 | 1 | - |
| 131-config-spaces | Config and spaces | Space files, space discovery and explicit paths, sources, management mode, parent and one-level inheritance, variables, pools, time zone, default notifications, schedule default, apps root override and search order | 130 | waiting | 0 | 0 | 1 | - |
| 132-config-secrets | Config and spaces | Secret provider interface with the env-file implementation, inheritance from the parent, names without values | 131 | waiting | 0 | 0 | 1 | - |
| 140-access | Access | Authentication and authorization interfaces, the local-user implementation on the socket, the mapping of identities and groups to spaces and levels, the one check function | 020, 014 | waiting | 0 | 0 | 1 | - |
| 150-api-server | API, CLI, MCP | HTTP with JSON on the Unix socket, routing, identity on every request, the error format, the stub engine, the workflow and daemon command groups | 020, 014 | waiting | 0 | 0 | 1 | - |
| 151-api-runs | API, CLI, MCP | Run command group: start with parameters, rerun from a step, resume, cancel, list, show a run, step logs with tail, search and following | 150 | waiting | 0 | 0 | 1 | - |
| 152-cli | API, CLI, MCP | CLI commands as a thin client of the socket, for people and for scripts | 151 | waiting | 0 | 0 | 1 | - |
| 153-mcp | API, CLI, MCP | The `pero mcp` bridge over standard input and output | 152 | waiting | 0 | 0 | 1 | - |
| 160-dashboard-ui-command | Dashboard | `pero ui`: serves the embedded pages on localhost only, forwards API requests to the socket, prints the link with a one-time key; the embedding of the built pages | 020 | waiting | 0 | 0 | 1 | - |
| 161-dashboard-pages | Dashboard | Read-only React pages for workflows, runs, a run with its steps, and logs; first against a stub API | 160 | waiting | 0 | 0 | 1 | - |
| 200-engine-core | Run engine | Executes one run: step order from dependencies, steps through the wrapper, the explicit environment with parameters, variables, secrets and the context file, working directory resolution, state transitions, “not run” after a failure, cancel | 101, 112, 121, 132 | waiting | 0 | 0 | 1 | - |
| 201-engine-retries-check | Run engine | Retries with delay and multiplier, failure reasons, the result check against a file and a schema | 200 | waiting | 0 | 0 | 1 | - |
| 202-engine-hooks-notify | Run engine | The three hooks; notifications on failed and recovered with silencing, space defaults extended or replaced | 201 | waiting | 0 | 0 | 1 | - |
| 203-engine-rerun-attention | Run engine | Rerun from a step with reused steps; lost steps, `safe_to_restart`, the needs attention status with resume | 202 | waiting | 0 | 0 | 1 | - |
| 210-scheduler-schedule | Scheduler | Schedule from fire times, intervals, the last interval file, the most recent missed run at startup, the interval of a manual run, pause, `enabled` and the space default | 102, 200 | waiting | 0 | 0 | 1 | - |
| 211-scheduler-limits | Scheduler | Global limit, pools shared with the parent space, parallel runs of one workflow with skip or a queue of one | 210 | waiting | 0 | 0 | 1 | - |
| 212-scheduler-recovery | Scheduler | Recovery after a restart from the active run markers: finished, still alive, lost | 211, 203, 014 | waiting | 0 | 0 | 1 | - |
| 220-preflight-layers | Preflight and apply | Layers 2 and 3 of `pero check`: secrets, variables, pools, working directories, programs in PATH, schema files, probes | 101, 112, 121, 132, 140 | waiting | 0 | 0 | 1 | - |
| 221-apply-versions | Preflight and apply | `pero apply`: layers 1 and 2, the version and hash, the accepted copy, the optional base version, the source root, the audit record, delete in an API-managed space | 220 | waiting | 0 | 0 | 1 | - |
| 222-reload-gate | Preflight and apply | The reload command and the periodic check of file dates, the gate that keeps the last valid version and sends the space’s default failed notification | 221 | waiting | 0 | 0 | 1 | - |
| 230-ops-prune | Operations | `pero prune` with the retention rules, never touching active runs, visible in history, trimming the macOS daemon log | 112, 130 | waiting | 0 | 0 | 1 | - |
| 231-ops-system-space | Operations | The built-in system space with the embedded prune workflow, created at first start and never overwritten | 230, 131 | waiting | 0 | 0 | 1 | - |
| 232-ops-install | Operations | `pero install`: the systemd unit with `KillMode=process`, the launchd setup, the installing user’s PATH written into the configuration | 231, 014 | waiting | 0 | 0 | 1 | - |
| 300-assembly | Assembly | Joins the parts into one binary and replaces the stubs; the daemon’s own log on standard error | 153, 161, 203, 212, 222, 232 | waiting | 0 | 0 | 1 | - |
| 301-failure-and-budget-tests | Assembly | Failure tests (stopping the daemon mid-step, steps surviving a restart), example workflows, the lightness budget tests | 300 | waiting | 0 | 0 | 1 | - |
| 302-readme | Assembly | Install and run instructions in the README | 301 | waiting | 0 | 0 | 1 | - |

## Frozen acceptance tests

Recorded when step 2a ends. Checked before merge with `git diff --exit-code <commit> HEAD -- <files>`.

| Task | Commit | Files under `tests/acceptance/` |
| --- | --- | --- |

## For the person

- macOS runners (not blocking now: the third attempt got a runner and passed). Both CI jobs are required on main. On 2026-12-27 GitHub could not give the `macos-latest` job a runner twice in a row (“The job was not acquired by Runner of type hosted even after multiple attempts”, with a notice about capacity on macOS arm64 runners). If this lasts, no pull request can merge. The main session keeps retrying and does not loosen the protection. Options for a person: wait; move the macOS job to another runner label such as an Intel one, which changes the name of the required check; or use a self-hosted macOS runner. To be copied to `docs/open-questions.md` with the next pull request that can merge.

## Blocked tasks

None.

## Leftovers

Files and folders that could not be removed without `rm`. They go into `tasks/report.md` for the person.

- `/private/tmp/claude-502/s/192299795534/scratchpad/` (the main session’s scratch folder in the system temp directory, about 600 KB after `cargo clean`): the folders `proto`, `wscopy`, `lintprobe` and `info`, the files `all.txt`, `ck.out`, `js.txt`, `lm.out`, `nt.out` and `ruleset.json`, and the socket file `p.sock`. All but `ruleset.json` come from the 010 design session, which ran before the rule. Nothing is in the source tree. The system clears this folder on a reboot or routine cleanup.
- For the record: before the rule arrived, the 010 design session ran `rm` three times, only on its own paths in that scratch folder (`p.sock`, `wscopy`, `lintprobe`), and the main session removed the 000-setup worktree with `--force`.

## Follow-up tasks

Flaky tests, P2 findings left after 5 iterations and P3 backlog items are added here before they become rows in the table.

None.

## Log

- 2026-12-27: board created. The task list is the first split of the build plan; designers may split further.
- 2026-12-27: 000-setup merged as pull request #2 (7c05490). The check is required on main. 010-contracts-foundation started: design, iteration 1.
- 2026-12-27: the macOS job of the run on main (52147248380) was cancelled by GitHub, “The job was not acquired by Runner of type hosted even after multiple attempts”. Not a code failure; rerun requested. Both jobs are required for merge, so a shortage of macOS runners delays merges.
- 2026-12-27: the rerun of the macOS job on main was cancelled the same way. Third attempt requested. Recorded under “For the person”.
- 2026-12-27: the third attempt of the macOS job on main passed. Main is green on both platforms.
- 2026-12-27: 010 design written (438cbbb), design review iteration 1 started. The design proposes 014-platform; added as a row, with 020, 120, 140, 150, 212 and 232 depending on it.
- 2026-12-27: the person gave the cleanup rule, no `rm`. 001-cleanup-rules opened as pull request #3.
- 2026-12-27: the 010 designer listed its scratch files; their build output (1.5 GB) was removed with `cargo clean`, the rest is under “Leftovers”.
