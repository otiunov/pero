# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Pero is a lightweight workflow orchestrator in Rust, an alternative to Apache Airflow: one daemon, state in files, declarative YAML workflows, steps as CLI commands. Agents are first-class users, through MCP. The goal that outranks every feature is low resource use and few moving parts.

## Source of truth

- `docs/concept.md` holds the architecture, the decisions, the YAML format draft and the build plan. The agent process is described only in this file. Read the sections your task touches before you start. Do not edit it.
- If the concept does not define something, do not invent it silently. Write the question to `docs/open-questions.md`, take the simplest decision that does not contradict the concept, and record it there as an assumption.
- If code and concept disagree, the concept wins. Report the difference as a finding.

* `docs/later.md` describes the second and third waves. Build nothing from it. Read it only when a design decision must stay compatible with a later feature. Do not edit it.

## Scope

Build the first version only: the daemon; YAML workflows; steps through the wrapper; timeouts; retries; the schedule with intervals; run folders; the API with CLI and MCP on the Unix socket; limits and pools; hooks; notifications on failure and recovery; secrets; workflow parameters; rerun from a step; pause and resume; the investigation commands (show a run, and step logs with tail, search and following); the audit record of who started and who changed a workflow; the preflight check (pero check) with the gate on reload; pero apply; spaces with sources and inheritance; delete-only cleanup (`pero prune`); installation as a service (`pero install`); the read-only dashboard (`pero ui`); the state store interface with the file implementation; the authentication and authorization interfaces with the local-user implementation.

Do not build second and third wave features: branching with `when`, start and poll steps, the Parquet archive, measurements and `advise`, tokens and the runner level and the draft level with approval, the network port and TLS, catch-up, the workflow editor, run for a period, `run_after`, containers, backup, the heartbeat, the stalled notification, duration statistics, comparing two runs, the chat in the dashboard, the coordinator, S3 storage, workflows kept on S3, Postgres. Validation rejects the YAML fields of these features.

If the concept describes a feature that the stage list does not place, treat it as undecided: record it in `docs/open-questions.md` and do not build it until a task on the board covers it.

## Repository layout

- `docs/concept.md`: the concept, read-only for agents.
- `docs/kickoff.md`: the prompt the person pastes to start the main session. It addresses the main session only; role sessions do not act on it.
- `docs/open-questions.md`: open questions and assumptions.
- `tasks/board.md`: the task board, written only by the main session. It lives on a separate branch named board, not on main.
- `tasks/<id>/`: `spec.md`, `test-cases.md`, `design-review-N.md`, `code-review-N.md`, `integration-N.md`, `notes.md`.
- `tests/acceptance/`: acceptance tests, a workspace member crate of its own, because Cargo builds no `tests/` folder at the root of a workspace that has no root package. Developers do not edit them.
- `scripts/check.sh`: build, formatting, linter and tests in one command.
- `.claude/agents/`: the six role definitions.
- `.claude/settings.json`: the permission allowlist for the commands the loop runs, and the setting that keeps the co-author line out of commit messages.
- `.worktrees/<id>/`: the git worktree of one task, created by the main session inside the main checkout and ignored by git. Role sessions work only there.
- Crates: one Rust workspace, one crate per part of the “Build plan for the first version” table, in `crates/`:

  | Crate | Part |
  | --- | --- |
  | `pero-contracts` | Contracts |
  | `pero-platform` | Platform module, which is not a part of the build plan: the differences between Linux and macOS, and the clocks |
  | `pero-workflow` | Workflow |
  | `pero-state` | State store |
  | `pero-wrapper` | Wrapper |
  | `pero-api` | API, CLI, MCP |
  | `pero-dashboard` | Dashboard |
  | `pero-config` | Config and spaces |
  | `pero-access` | Access |
  | `pero-engine` | Run engine |
  | `pero-scheduler` | Scheduler |
  | `pero-preflight` | Preflight and apply |
  | `pero-ops` | Operations |
  | `pero` | Assembly: the one binary |

- Dashboard: React, built with Vite and Bun into static files that are embedded in the binary. The project lives in `crates/pero-dashboard/ui/`; `bun run check` there runs the Biome linter, the type check and the build.
- `rust-toolchain.toml` pins the Rust version, so the linter gives the same result locally and in CI.

## Commands

- `scripts/check.sh` must pass before every code review and before merge.
- `cargo build --workspace`
- `cargo test --workspace`
- `cargo test -p <crate> <test_name>` runs a single test; add `-- --nocapture` to see its output.
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`

## Design rules

These hold everywhere. A change that breaks one is a P1 finding at least.

- Only the daemon knows the file layout. The CLI, the dashboard and MCP are thin clients of one API: HTTP with JSON over a Unix socket.
- The configuration names three roots: spaces, apps and data. The daemon writes only into the data root.
- A space is a logical unit with one or more sources. A source is a repository clone whose workflows live in its pero/ folder. The folder is the source of truth: the daemon reads it and knows nothing about git. Workflow names are unique within a space. In a folder-managed space the API does not change workflow files. In an API-managed space only the daemon writes them, on behalf of the caller, and it increments the version; such a space keeps its workflow files in the data root.
- Settings: an environment variable with the `PERO_DAEMON_` prefix overrides the TOML file, and the file overrides the built-in default. The file is optional. Space settings live in one small file per space next to the main file, never in the repository. The order is: built-in default, main file, parent space, the space’s own file.
- All state access goes through the state store interface, which already includes “take the run if nobody owns it”.
- Identity and permission checks go through the authentication and authorization interfaces. In the first version the identity is the operating system user on the socket, and the daemon configuration maps identities to spaces with a level: reader, member or administrator. The daemon acts only within the spaces the caller has access to.
- Every state file has exactly one writer: the daemon writes run state and step state, the wrapper writes the step result. Writes go through a temporary file and a rename. No locks.
- Workflow YAML and state files carry a format version. The workflow version is not a YAML field: the daemon keeps it in the data root and increments it whenever it accepts a workflow with a new content hash. Validation rejects unknown fields. A workflow version that fails the preflight check is never accepted: the daemon keeps the last valid version. It stores a copy of every accepted workflow in the data root, and runs start from that copy, never directly from the space folder.
- Logic lives in tasks, not in the orchestrator. No templates, expressions or functions in YAML. Values reach a step as environment variables with the `PERO_` prefix.
- A step is a command run through sh, in a working directory relative to the apps root, or to the workflow’s own source when it starts with ./, with an explicitly built environment. It inherits nothing else from the daemon. A space’s own apps root is searched first, then the main apps root. For an applied workflow the source root is the clone path that pero apply sent. The resolved path is recorded in the step state. The orchestrator does not create environments or install dependencies.
- Every step runs through the wrapper, in its own process group. Stopping sends a termination signal, waits 1 minute by default, then kills the whole group.
- Steps survive a daemon restart. The service setup must not kill them (`KillMode=process` under systemd). The liveness check compares the PID and the process start time.
- No file system event subscriptions. The operating system reports a finished child. Workflow file changes are found by the reload command and a periodic check of file dates.
- After a restart the daemon reads only the active run markers, never the whole history.
- Everything inside is UTC: run ids, state files, intervals. A run id starts with the UTC start time and has no colons, for example `2026-12-25T03-00-00Z_k7f2`. A scheduled run covers the interval that has just ended.
- Hooks run every time. Notifications are a separate `notify` block that fires on a state change. Only notifications have a space default; hooks exist only in the workflow.
- A pause stops the schedule only. The paused state is stored in the data root, not in the YAML.
- Secret values never appear in YAML, state files, logs or the archive. The wrapper masks them in logs.
- The daemon does not know about other daemons or a coordinator. There is no cluster mode.
- Linux and macOS only. Keep platform differences in one small module.
- Lightness budget, checked by tests: an idle daemon with 100 workflows uses at most 30 MB of memory and close to zero CPU, and starts in under one second. One binary, no database, no extra services, and a new dependency only when it clearly earns its place.

## Code rules

- Outside tests there is no `unwrap`, `expect` or `panic`. Errors in library crates are typed.
- `unsafe` is forbidden. The only exception is the platform module, with a written reason next to the code.
- Time never comes straight from the system. Code takes it from a clock that tests replace, and tests never wait for real time.
- Tests do not use the network and work in temporary folders.
- Code, comments and documents are in English.
- Technical decisions shared by the whole workspace are taken once, in the contracts step, and recorded in this file: for example whether to use an async runtime and which one. A single crate does not decide such things for itself. The lightness budget is the first criterion.

### Technical decisions

Taken once, in task 010-contracts-foundation; the reasons are in `tasks/010-contracts-foundation/spec.md`. A task does not reopen them. Changing one is a contracts task.

- **Dependencies.** The shared crates and their versions are listed once, in `[workspace.dependencies]` of the root `Cargo.toml`, with default features off. A crate refers to them with `workspace = true`, turns on only the features it uses, and lists a dependency in the task that first uses it, because Cargo warns about unused ones. A crate that is not in the list needs a reason in a task specification.
- **Async runtime.** Tokio on one thread. The binary builds one `tokio::runtime::LocalRuntime`, and every mode of the binary runs on it: the daemon, the wrapper and the client commands. The features `rt-multi-thread` and `full` are never turned on. Tasks are started with `tokio::task::spawn_local`, so futures and the state shared inside a process need not be `Send`, and no interface between crates asks its caller for a `Send` future. The clock is itself `Send + Sync` and its sleeps are `Send`, because the logger and blocking threads hold it too; that asks nothing of the code that awaits a sleep. Work that blocks for long, such as reading a large log, goes to `tokio::task::spawn_blocking`; reading and writing small state files is done in place. Async tests use `#[tokio::test(flavor = "local")]`.
- **Interfaces that wait.** A trait whose methods wait uses `async fn` and is used through generics. The compiler lint `async_fn_in_trait`, which warns that such a trait cannot promise `Send` futures, is allowed for the whole workspace in the root `Cargo.toml`: everything runs on one thread, so no `Send` bound is wanted, and a crate does not add an `allow` of its own. Where a trait object is needed, the method returns a boxed future, as `pero_contracts::Clock` does. The `async-trait` crate is not used.
- **Serialization.** `serde`. Workflows are YAML, read with `serde-saphyr`; Pero never writes YAML, it copies workflow files byte for byte. State files, API bodies and the files Pero hands to steps are JSON, with `serde_json`. `serde_json` is built with its feature `float_roundtrip` in every build of the workspace, so a number with a fraction reads back as the value that was written. Configuration is TOML, with `toml`. A type that is read from a file or a request rejects unknown fields with `#[serde(deny_unknown_fields)]`.
- **Contracts.** `pero-contracts` holds data types and interfaces only: it does no input or output and does not depend on Tokio. Field names are `snake_case`, enum values are lower-case `snake_case` strings, a field that may be absent is an `Option` that is left out when empty, and maps are `BTreeMap`, so that files come out in a stable order. A field that is a list, a set or a map is the exception to the rule for an absent field: it is never wrapped in an `Option`. It has one of two forms, and the specification that defines its type says which. In the optional form the field reads as empty when it is missing and is left out when it is empty. In the required form it is always written, also when it is empty, and reading fails when it is missing. `null` is an error in both forms, while for an `Option` it reads as absent. The optional form is for what a person or an agent may leave out of a workflow file or of an API request. The required form is for a field that such a document must name, such as `steps` of a workflow, and for every list, set and map in a type that only Pero writes, as the types defined for the state files and for the API answers are. A type keeps the forms of its fields wherever it is used, so a workflow type inside an API answer is written as in a workflow file. Workflow YAML and state files carry their format version in a field named `format`. Where a value has a base type (`Timestamp`, `Duration`, `Interval`, `RunId`, `WorkflowName`, `StepId`, `SpaceName`, `ContentHash`, `FormatVersion`), a contract uses that type and not a bare string or number.
- **JSON Schema.** The schemas Pero publishes, for the workflow format and for the inputs of API and MCP commands, are generated from the contract types with `schemars` and are never written by hand. A document is checked against a JSON Schema that a user wrote, which is the result check of a step, with `jsonschema`, with its default features off so that it never opens a network connection.
- **HTTP.** `hyper` 1 with HTTP/1 only, `hyper-util` for the Tokio adapters and `http-body-util` for bodies. The same three serve the Unix socket, the clients (the CLI, `pero mcp`, `pero ui`) and the local port of `pero ui`. No web framework and no HTTP client library: a route is matched by hand on the method and the path segments.
- **Time.** `jiff` for calendar and time zone arithmetic, with the zone rules of the system’s zoneinfo database. Cron expressions are parsed and evaluated by `croner` on top of `jiff`. In contracts and between crates a moment is a `pero_contracts::Timestamp` (UTC, milliseconds, written `2026-12-25T03:00:00.000Z`) and a configured length of time is a `pero_contracts::Duration` (whole seconds, written `30s`, `10m`, `3h`, `1d`).
- **Clock.** `pero_contracts::Clock` gives the time (`now`) and waits (`sleep_until`, `sleep`). The binary creates one clock at start with `pero_platform::clock_from_env()` and passes it down as `pero_contracts::SharedClock`. Code receives the clock when it is constructed; there is no global clock. A function that only needs the current time takes a `Timestamp` argument and not a clock. Reading the system time, sleeping and timers outside the clock are rejected by `clippy.toml` (`disallowed-methods`). The only places that allow them, each with a written reason, are the clocks in `pero-platform`, the watchdog of the acceptance test harness and the lightness budget tests.
- **Tests and time.** A test never sleeps to let time pass and never depends on how long something takes. In-process tests use `pero_contracts::ManualClock`. A test that starts a real `pero` process sets the environment variable `PERO_TEST_CLOCK` to the path of a file that holds one timestamp in the text form of `Timestamp`. A `pero` process started with that variable takes its time only from the file, the test moves time by replacing the file, and the daemon passes the variable to the wrapper but never to a step. A test may wait for an event of a real process (it exits, it answers, a state that the test polls for appears), with a watchdog that only ends a failing test. The lightness budget tests are the one exception: they measure real start time and real idle CPU.
- **Errors.** `thiserror`. Every library crate returns its own error enums, named `…Error`, with the failing value in the fields and the cause kept as `#[source]`. Public signatures have no `anyhow`, no `Box<dyn Error>` and no `String` as an error. Error enums are not `#[non_exhaustive]`: the workspace is compiled together, and a new variant should break every `match` that has to handle it. A message starts in lower case, has no full stop at the end, names the offending value and never holds a secret value. `todo!`, `unimplemented!` and `unreachable!` count as panics and are denied by lint, in tests too; a test uses `panic!`.
- **Commands.** `clap` with derive. A crate that owns a command exposes the `clap` arguments type of that command and an async function that runs it; only the `pero` crate defines the top-level command and parses the arguments. Exit codes: 0 success, 1 failure, 2 wrong usage; a command that needs more defines them in its specification.
- **Output and log.** Library crates never print: `println!`, `eprintln!` and `dbg!` are denied by lint. A command writes its output to a writer it is given, which keeps the standard output of `pero mcp` clean for the protocol and lets tests capture the output. The daemon’s log goes through the `log` facade; the `pero` binary installs the one logger, which writes lines to standard error with the time taken from the clock.
- **Hashing.** SHA-256 with `sha2`, through `pero_contracts::ContentHash::of`, over the exact bytes of the file.
- **Randomness.** `getrandom`, for the suffix of a run id and for the one-time key of `pero ui`. The caller passes the random value in, as in `RunId::new(start, entropy)`, so that tests can fix it.
- **Paths.** Pero works only with UTF-8 paths. A path in a contract type is a `String`, and the configuration rejects a root that is not UTF-8.
- **Platform module.** The crate `pero-platform`. It is the only crate that contains `unsafe` (each use under `#[allow(unsafe_code)]` with a `// SAFETY:` comment), the only one that uses `cfg(target_os)`, and the only one that calls the operating system beyond what `std` and Tokio offer. Other crates ask it which system they run on and get a value, so both branches are compiled and tested on Linux and on macOS.
- **One binary and the wrapper.** The wrapper is the same executable: the daemon starts `pero wrapper`, an internal command hidden from help, using the path of its own executable, which it reads once at start with `std::env::current_exe()`. The crate `pero-wrapper` owns both ends, the function the daemon calls to start a step and the function the command runs, and what passes between them is private to that crate. Nothing secret is passed in arguments, because the process list shows them.

## Process

Sessions share no memory. The main session works from `tasks/board.md`. A role session starts by reading its task folder and ends by writing its result there; the main session tells it the task id and the step.

| Step | Role | Model | Effort |
| --- | --- | --- | --- |
| 1. Design: decisions, specification, test cases | Designer | Fable | xhigh |
| 2. Design review | Design reviewer | Fable | xhigh |
| 2a. Acceptance tests, from the approved specification | Acceptance test author | Fable | high |
| 3. Development | Developer | Fable | medium |
| 4. Code review | Code reviewer | Fable | xhigh |
| 5. Integration tests | Integration tester | Opus | high |
| 6. Merge into main | Main session |  |  |

What each role leaves behind, in the task folder `tasks/<id>/` unless stated otherwise. N is the iteration number.

| Role | Writes | Starts with a verdict line |
| --- | --- | --- |
| Designer | `spec.md` and `test-cases.md` | No |
| Design reviewer | `design-review-N.md` | Yes |
| Acceptance test author | The tests in `tests/acceptance/`, and a list of them in `notes.md` | No |
| Developer | The code in the task’s crate, what was done in `notes.md`, and, when the task is published, the pull request | No |
| Code reviewer | `code-review-N.md` | Yes |
| Integration tester | `integration-N.md`, with the output of everything that failed | Yes |

A verdict line is the first line of the file and is exactly `Verdict: approved` or `Verdict: changes requested`. The findings follow, each with its level and a reference to the specification or the concept. The main session moves the task by the verdict line alone and does not interpret the rest.

### Roles and the loop

- Stay in your role. A developer does not change a test to make it pass. A reviewer and the integration tester record findings and fix nothing.
- Each role file in `.claude/agents/` sets the model and the effort from the table above.
- Work inside the crate your task owns. If you need a change elsewhere, record it as a task.
- Contracts are changed only by the contracts owner session, through a separate task. Other crates read them.
- Every task has its own git worktree, branch and pull request. All role sessions of a task work in that worktree, on its local branch. A developer session opens the pull request when the task is published, as described in “Push once per task”. Never switch branches in the main checkout.
- A person oversees the loop and does not take part in each iteration. Do not wait for them: block the task, write down why, and take the next one that does not depend on it. A person reviews the blocked tasks when convenient.
- No real secrets in the repository or in tests.

### Findings and limits

- Finding levels: P0 does not work, loses data or breaks security. P1 contradicts the specification or the concept. P2 is a significant flaw in quality, reliability or tests. P3 is minor and goes to the backlog. Every finding carries a level and a reference to the specification or the concept.
- Code review loops with development until all P0, P1 and P2 findings are closed.
- No more than 3 design review iterations per task. If the design is still not approved, the task is blocked.
- No more than 5 code review iterations per task.
- If only P2 findings remain after 5 code review iterations, they are recorded as separate tasks and the task is closed.
- If P0 or P1 findings remain after 5 iterations, the task goes back to design once, with the list of findings. If they remain again after the second pass, the task is blocked with a short note on what does not converge.

### Tests

- Acceptance tests for a task are written by the acceptance test author right after the design is approved and before development, from the approved specification and without reading the implementation code. They are frozen: a change goes through specification review.
- The freeze is checked, not assumed. When step 2a ends, the main session records on the board the head commit of the task branch and the files under `tests/acceptance/` that the task added or changed. Before merge it runs `git diff --exit-code <commit> HEAD -- <files>` and confirms that the branch changes no other file under `tests/acceptance/` compared with main. Either difference sends the task back to development, and the round counts toward the same 5 iterations. A change that went through specification review is made by the acceptance test author, and the main session then records the new commit.
- A failed integration test is a P0 or P1 finding. The task goes back to development and through code review again, and that round counts toward the same 5 iterations.
- A test that fails and then passes on a rerun without code changes is flaky, not a finding. It is rerun once, and the flakiness is recorded as a separate task.
- If a failure comes from already merged code of another task, a separate top-priority fix task is opened and the current task waits for it.
- Integration from day one: first an end-to-end skeleton of the daemon, one step and one command. It must build and pass after every task.
- `scripts/check.sh` also runs in GitHub Actions on every pull request and on every push to main, on Linux. That job, `check (ubuntu-latest)`, is the only required check on main.
- macOS is covered locally: the loop runs on a Mac, so every local run of `scripts/check.sh` is a macOS run. A second workflow, `check-macos`, runs the check on macOS once a night and on request. It is a signal and gates nothing, because GitHub often has no macOS runner free. A night run that got no runner is ignored. One that ran and failed is a red main: it gets a top-priority fix task.

### Push once per task

Organization policy asks a person to approve every `git push`, and no project setting can change that. So a task is pushed once, after it has passed everything locally.

While a task is in work:

- All role sessions of a task work in that task’s worktree, on its local branch. Commits stay local: nobody pushes and nobody opens a pull request.
- The code reviewer reviews the local diff between main and the task branch. The integration tester runs the tests in the task’s worktree.
- A task is ready when code review is approved, the integration tests pass and `scripts/check.sh` is green locally.

Publishing a ready task:

- The main session never runs `git push` itself, so that a waiting approval never blocks it. It starts a developer session for the task with one job, to publish:
  1. Update the task branch with the latest main, locally, and run `scripts/check.sh`.
  2. If the update merged cleanly and the check is green, push the branch once, without force, and open the pull request with gh. The person approves the push.
  3. Wait for the GitHub Actions check on Linux and report the result.
- Publish one task at a time: start the next publish only after the previous pull request is merged or sent back.
- On a green report the main session merges, cleans up and closes the task.
- A conflict, a red local check or a red check on GitHub is a P0 or P1 finding. The task goes back to development and through code review again, locally, as with a failed integration test. A fix after the push is a new commit and one more push without force; never rewrite a pushed branch.

Other rules:

- While a push waits for approval, do not retry it and do not wait idle. A task that waits to be published does not count toward the limit of 3 running tasks: the main session starts the next task that does not depend on unmerged work.
- Never push for any other reason, and never try to publish commits in any other way.
- The board branch stays local. Push it only when the person asks.
- A task that already has an open pull request keeps it: commit its fixes locally and push once, when it is ready.
- The main session gives these rules to every role session it starts.

### Merge

- Only the main session merges, one pull request at a time, after the integration tests pass, `scripts/check.sh` is green and the frozen acceptance tests are unchanged, as described in “Tests”.
- Before merging, the branch is updated with the latest main, and the check runs again if main has changed. The developer session that publishes the task does this locally, before the push. After merging, the branch and the worktree are deleted and the task is closed on the board.
- main stays fully protected: nothing reaches it except pull requests with a green check, the initial setup included.
- Task folders travel with the task branch and reach main through the task’s pull request.

### Main session and the board

- The main session writes no task code, except the initial setup of the workspace, the check command and CI.
- Only the main session writes the board. The board lives on its own branch, board. That branch holds only `tasks/board.md` and the report, and is never merged anywhere. The main session keeps it checked out in its own worktree and commits there directly. The branch stays local and is pushed only when the person asks.
- The board records what is in progress, at which step, at which iteration, which tasks are blocked, and for each task the commit and the files of its frozen acceptance tests.
- A restarted main session continues from the existing board.

* At most 3 tasks run at the same time. A task fits one pull request that a reviewer can read in one session.
* If `scripts/check.sh` is red on main itself, no new task starts until one top-priority fix task has made main green again.
* If three tasks in a row are blocked for the same reason, the loop stops. The main session writes what does not converge to `tasks/report.md` and waits for the person.

## Cleanup

Organization policy asks a person to approve every `rm` command, and no project setting can change that. So no session in this loop runs `rm`. Use the command made for each job:

- A task worktree: `git worktree remove <path>`. If git refuses because the worktree is not clean, do not force it.
- A task branch: remove its worktree first, then `git branch -d <branch>`. Use `-D` only for a branch whose pull request is already merged.
- Build output: `cargo clean`.
- A tracked file that a change removes: `git rm <file>`, so the deletion is part of the reviewed diff.
- Scratch files: write them under `target/` or the system temp directory, never into the source tree. Tests create their own temporary directories and remove them themselves.

Never reword a deletion, wrap it in another command or put it into a script to get past a permission rule.

If something can only be deleted with `rm`, or a deletion is refused, leave it in place, record the path in `tasks/<id>/notes.md` and continue. The main session lists such leftovers in `tasks/report.md`, and the person deletes them by hand.

Worktrees and branches are removed only by the main session. The main session gives these rules to every role session it starts.
