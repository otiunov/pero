# 010-contracts-foundation: specification

Design pass 1, iteration 2. What changed since iteration 1, finding by finding, is in `notes.md`.

## 1. Scope

Board line: “Workspace-wide technical decisions recorded in `CLAUDE.md` (async runtime, serialization, HTTP stack, time library, clock, errors, platform module); base types: format version, ids and names, time and duration types, the clock; module skeleton for 011 to 013.”

This task delivers three things.

1. The technical decisions that more than one crate would otherwise take for itself, written into the “Code rules” section of `CLAUDE.md`, with the shared dependencies in the root `Cargo.toml` and the lints that enforce the decisions.
2. The base types of `pero-contracts`: the format version, the names and the run id, the content hash, the time types, the clock interface with the clock that tests use.
3. The module skeleton of `pero-contracts`, so that 011, 012 and 013 each work only in their own folder.

Out of scope:

- The workflow types and the workflow schema (011), the state file types (012), the API types and the interface between the API server and the engine side (013).
- The platform module itself, with the system clock and the test clock for real processes. Section 9 lists it as a new task.
- Any code outside `crates/pero-contracts`. No other crate gets a dependency in this task.
- The acceptance test harness for a real daemon (020), the logger (300), the cron dialect and its daylight saving options (102), the YAML parser options (100).

## 2. Decisions

`CLAUDE.md`, “Code rules”, last bullet, gives this task the decisions: they are taken once, the lightness budget is the first criterion. Versions and release dates were read with `cargo info`, `cargo tree` and the crates.io API on 2026-12-27, with the pinned toolchain 1.101.0. The measurements come from a throwaway prototype outside the repository (release build, macOS on Apple silicon): a `LocalRuntime`, a `hyper` server on a Unix socket, 100 workflows parsed from YAML.

| Measured | Result |
| --- | --- |
| Idle memory of the prototype, runtime, server and command-line parser only | 3.4 MB |
| The same with `jsonschema`, `jiff`, `croner`, `sha2` and `schemars` linked in | 3.8 MB idle, 6.8 MB after one schema check, one zone load and one cron parse |
| Time from process start to the first answer on the socket | 7 to 12 ms |
| Crates in the whole decided set | about 115, of which `jsonschema` brings about 38 that nothing else uses |

The budget is 30 MB and one second (concept, “Goal”), so the set leaves more than 20 MB for the daemon’s own state.

| # | Decision | Choice | Reason | Follows from |
| --- | --- | --- | --- | --- |
| D1 | Async runtime | Tokio 1.55, one thread: `tokio::runtime::LocalRuntime`, tasks with `spawn_local`, never `rt-multi-thread` | The daemon waits for sockets, children and timers at once; one thread does all three without locks and without a thread per step. Tokio reports a finished child from the operating system, with no polling. `LocalRuntime` is stable in 1.55 and lets state stay `!Send`, so interfaces need no `Send` bounds. Measured cost: see the table. The alternative was threads with blocking calls: the usual small server for that, `tiny_http`, had its last release in October 2022, and every wait for “child or deadline” needs a thread of its own. | Concept “Process tracking” (the operating system reports a finished child), “Goal” (budget) |
| D2 | Interfaces that wait | `async fn` in traits with generics, with the compiler lint `async_fn_in_trait` allowed for the whole workspace; a boxed future where a trait object is needed; no `async-trait` | No extra dependency and no hidden allocation; the clock is the one interface that needs a trait object. The lint warns on every `async fn` in a public trait, because such a trait cannot promise `Send` futures, and `scripts/check.sh` turns warnings into errors. On one thread no `Send` bound is wanted (D1), so the lint is allowed once, in the root `Cargo.toml`, and no crate adds an `allow` of its own. | `CLAUDE.md` “Design rules”, lightness budget; “Commands” (`scripts/check.sh` must pass); “Code rules”, last bullet |
| D3 | YAML | `serde-saphyr` 3.2, feature `deserialize` only | The only maintained choice: last release 2026-12-25. `serde_yaml` and `serde_yml` are deprecated, `serde_norway` last released in December 2024 and `serde_yaml_ng` in May 2024. It reports line and column, rejects duplicate keys and several documents by default, and has a parsing budget. Pero only reads YAML. | Concept “Workflow definition” |
| D4 | JSON, TOML | `serde_json` 1.0, `toml` 1.2 | The standard maintained crates; both small (5 and 7 crates). | Concept “Layout on disk and configuration”, “API and MCP” |
| D5 | State files are JSON | JSON for run state, step state, step result, the context file | A step reads the context file in any language; the API already speaks JSON, so one format serves both. The concept lists the exact format as open. | Concept “Open questions”, “Parameters, context and variables”. Assumption A12 |
| D6 | Published schemas | Generated from the contract types with `schemars` 1.2 | One source of truth: the types that parse a document also describe it. MCP needs an input schema for every tool, and hand-written schemas for some twenty commands would drift. | Concept “Build plan” (contracts hold schemas), “API and MCP” |
| D7 | Checking a document against a user’s schema | `jsonschema` 0.67, default features off | The result check of a step needs a full JSON Schema validator. `jsonschema` is maintained (last release 2026-12-20); `boon` is as large (58 crates) and last released in January 2025. Default features off removes the HTTP client and TLS. It is the heaviest dependency; it costs nothing while idle. | Concept “Reliability” (result check) |
| D8 | HTTP | `hyper` 1.13 with HTTP/1 only, `hyper-util` for the Tokio adapters, `http-body-util`; no framework, no client library | The API is some twenty routes on a Unix socket; a framework adds crates and no value. The same crates give the client side, so the CLI, `pero mcp` and `pero ui` need nothing else. `hyper-util` holds the adapter that would otherwise need `unsafe`. | Concept “API and MCP” (HTTP with JSON, callable with curl) |
| D9 | Time library | `jiff` 1.1, zone rules from the system zoneinfo | One crate with time zones built in (2 crates). It names gaps and repeated hours explicitly, which the concept’s daylight saving rules need. The system database follows the operating system’s updates without a new Pero build. | Concept “Time zones”. Assumption A11 |
| D10 | Cron | `croner` 5.1 on `jiff` | One more crate, last release 2026-12-23. With five fields and its `FixedTimeRule::All` option a job in a gap fires once at the first valid moment and a job in a repeated hour fires only the first time, which is the concept’s rule (checked for Europe/Warsaw, March and October 2027). Writing our own would repeat tested code. The dialect and the options are fixed by 102. | Concept “Time zones”, “Preflight check” layer 1 |
| D11 | Time types in contracts | Our own `Timestamp` (UTC, milliseconds), `Duration` (whole seconds) and `Interval` | Contracts need exact, strict text forms that do not change with a library. Milliseconds keep the order of events within one second and the length of short steps. The range ends with the year 9998 so that every value fits `jiff::Timestamp`, whose range ends on 9999-12-30, and the conversion cannot fail. | Concept “Time zones” (everything is UTC), the YAML draft (`10m`, `30s`, `3h`). Assumptions A5, A6, A10 |
| D12 | Clock | `Clock` trait in `pero-contracts`: `now`, `sleep_until`, `sleep`; passed in as `Arc<dyn Clock>`; one time source | Time and waiting come from one place, so a test controls both. Passing it in keeps code free of globals. | `CLAUDE.md` “Code rules” (time from a clock that tests replace). Assumption A4 |
| D13 | Enforcing the clock | `clippy.toml` `disallowed-methods` forbids reading system time, sleeping and Tokio timers. Three named places allow them, each with a written reason: the clocks in `pero-platform`, the watchdog of the acceptance test harness, the lightness budget tests | A rule that the linter checks does not depend on review. Checked on the pinned toolchain: it also fires in tests, and `allow-invalid` keeps it quiet in crates without Tokio or `jiff`. The lightness budget tests are named because they measure real start time and real idle CPU, which needs the forbidden calls; without the name task 301 could not write them. | `CLAUDE.md` “Code rules”; “Design rules” (the budget is checked by tests) |
| D14 | Tests with a real process | `PERO_TEST_CLOCK` names a file with one timestamp; every `pero` process takes its time from it | A file needs no connection, works for the daemon, for wrappers that outlive it and for commands, and the test moves time with one rename. | `CLAUDE.md` “Code rules” (tests never wait for real time). Assumptions A2, A3 |
| D15 | Errors | `thiserror` 2.0, typed enums, no `anyhow` | `CLAUDE.md` asks for typed errors in library crates; `thiserror` only generates the `Display` and `Error` code. | `CLAUDE.md` “Code rules” |
| D16 | Command line | `clap` 4.6 with derive, without colour | Some twenty commands need consistent help, which agents read too. Cost: 11 crates, and the code runs only at start. Each crate exposes its command; the `pero` crate assembles them. | Concept “API and MCP” (command table), build plan “Assembly” |
| D17 | Log and output | `log` 0.4 facade, one logger in the binary; library crates never print | `log` has no dependencies; a logger that writes lines to standard error is some forty lines. A stray `println!` would break the protocol of `pero mcp` on standard output. | Concept “The daemon’s own log”, “API and MCP” |
| D18 | Content hash | SHA-256 with `sha2` 0.11, text form `sha256:` and 64 hexadecimal digits | A stable, collision-resistant hash for “is this file new” and for the audit record; the later token hashes can use the same crate. | Concept “Workflow version”. Assumption A9 |
| D19 | Randomness | `getrandom` 0.4; the caller passes the value in | The one-time key of `pero ui` must come from the operating system; the same source serves the run id suffix. 3 crates. | Concept “Run folder”, “Access to spaces” (one-time key) |
| D20 | Platform module | A new crate, `pero-platform` | Every part needs it (wrapper, access, API, scheduler, operations), so it cannot live in one part’s crate; in `pero-contracts` it would put system calls and `unsafe` into the crate that holds only data types. | `CLAUDE.md` “Design rules” (one small module), “Code rules” (`unsafe`). Assumption A1 |
| D21 | The wrapper in one binary | The daemon starts `pero wrapper`, a hidden command of the same executable | One binary (concept “Architecture”); re-running the same file needs no second artifact and no `fork` without `exec`. | Concept “Process tracking”, `CLAUDE.md` “Design rules” (one binary) |
| D22 | Paths | UTF-8 only; `String` in contract types | State files and API answers are JSON, which cannot hold other bytes. | Concept “Spaces and sources” (the resolved path is shown). Assumption A13 |
| D23 | Exit codes | 0 success, 1 failure, 2 wrong usage | The usual convention; 2 is what `clap` already returns. | Assumption A14 |
| D24 | Unused workspace dependencies | Cargo’s `unused_workspace_dependencies` lint is allowed until assembly | Cargo 1.101 warns about every entry of `[workspace.dependencies]` that no crate uses yet. The list is decided here once and the crates start to use it task by task. | Assumption A15 |

Not decided here, because one crate decides each for itself: how `pero mcp` speaks the protocol (153), how the dashboard files are embedded (160), the release profile (300), which crates the platform module uses to call the operating system (section 9).

## 3. Changes outside the crate

### 3.1 `CLAUDE.md`

Insert the following block at the end of the “Code rules” section, after its last bullet and before the `## Process` heading, with one empty line before and after. Change nothing else in the file.

```markdown
### Technical decisions

Taken once, in task 010-contracts-foundation; the reasons are in `tasks/010-contracts-foundation/spec.md`. A task does not reopen them. Changing one is a contracts task.

- **Dependencies.** The shared crates and their versions are listed once, in `[workspace.dependencies]` of the root `Cargo.toml`, with default features off. A crate refers to them with `workspace = true`, turns on only the features it uses, and lists a dependency in the task that first uses it, because Cargo warns about unused ones. A crate that is not in the list needs a reason in a task specification.
- **Async runtime.** Tokio on one thread. The binary builds one `tokio::runtime::LocalRuntime`, and every mode of the binary runs on it: the daemon, the wrapper and the client commands. The features `rt-multi-thread` and `full` are never turned on. Tasks are started with `tokio::task::spawn_local`, so futures and the state shared inside a process need not be `Send`, and no interface between crates asks its caller for a `Send` future. The clock is itself `Send + Sync` and its sleeps are `Send`, because the logger and blocking threads hold it too; that asks nothing of the code that awaits a sleep. Work that blocks for long, such as reading a large log, goes to `tokio::task::spawn_blocking`; reading and writing small state files is done in place. Async tests use `#[tokio::test(flavor = "local")]`.
- **Interfaces that wait.** A trait whose methods wait uses `async fn` and is used through generics. The compiler lint `async_fn_in_trait`, which warns that such a trait cannot promise `Send` futures, is allowed for the whole workspace in the root `Cargo.toml`: everything runs on one thread, so no `Send` bound is wanted, and a crate does not add an `allow` of its own. Where a trait object is needed, the method returns a boxed future, as `pero_contracts::Clock` does. The `async-trait` crate is not used.
- **Serialization.** `serde`. Workflows are YAML, read with `serde-saphyr`; Pero never writes YAML, it copies workflow files byte for byte. State files, API bodies and the files Pero hands to steps are JSON, with `serde_json`. Configuration is TOML, with `toml`. A type that is read from a file or a request rejects unknown fields with `#[serde(deny_unknown_fields)]`.
- **Contracts.** `pero-contracts` holds data types and interfaces only: it does no input or output and does not depend on Tokio. Field names are `snake_case`, enum values are lower-case `snake_case` strings, a field that may be absent is an `Option` that is left out when empty, and maps are `BTreeMap`, so that files come out in a stable order. Workflow YAML and state files carry their format version in a field named `format`. Where a value has a base type (`Timestamp`, `Duration`, `Interval`, `RunId`, `WorkflowName`, `StepId`, `SpaceName`, `ContentHash`, `FormatVersion`), a contract uses that type and not a bare string or number.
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
```

### 3.2 Root `Cargo.toml`

Keep `[workspace]` and `[workspace.package]` as they are. Add `[workspace.dependencies]` after `[workspace.package]`, add `async_fn_in_trait` to `[workspace.lints.rust]`, replace `[workspace.lints.clippy]` and add `[workspace.lints.cargo]`, so that the file ends as follows.

```toml
# Shared dependencies, decided once for the workspace: see "Technical decisions" in CLAUDE.md.
# Default features are off; a crate turns on only the features it uses.
[workspace.dependencies]
pero-access = { path = "crates/pero-access" }
pero-api = { path = "crates/pero-api" }
pero-config = { path = "crates/pero-config" }
pero-contracts = { path = "crates/pero-contracts" }
pero-dashboard = { path = "crates/pero-dashboard" }
pero-engine = { path = "crates/pero-engine" }
pero-ops = { path = "crates/pero-ops" }
pero-preflight = { path = "crates/pero-preflight" }
pero-scheduler = { path = "crates/pero-scheduler" }
pero-state = { path = "crates/pero-state" }
pero-workflow = { path = "crates/pero-workflow" }
pero-wrapper = { path = "crates/pero-wrapper" }

bytes = { version = "1.12", default-features = false, features = ["std"] }
clap = { version = "4.6", default-features = false, features = ["std", "derive", "help", "usage", "error-context", "suggestions"] }
croner = { version = "5.1", default-features = false, features = ["std", "jiff"] }
getrandom = { version = "0.4", default-features = false, features = ["std"] }
http-body-util = { version = "0.1.5", default-features = false }
hyper = { version = "1.13", default-features = false, features = ["http1"] }
hyper-util = { version = "0.1.22", default-features = false, features = ["tokio"] }
jiff = { version = "1.1", default-features = false, features = ["std", "tzdb-zoneinfo"] }
jsonschema = { version = "0.67", default-features = false }
log = { version = "0.4.35", default-features = false, features = ["std"] }
schemars = { version = "1.2", default-features = false, features = ["std", "derive"] }
serde = { version = "1.0.230", default-features = false, features = ["std", "derive"] }
serde-saphyr = { version = "3.2", default-features = false, features = ["deserialize"] }
serde_json = { version = "1.0.157", default-features = false, features = ["std"] }
sha2 = { version = "0.11", default-features = false }
tempfile = { version = "3.27", default-features = false }
thiserror = { version = "2.0.24", default-features = false, features = ["std"] }
tokio = { version = "1.55", default-features = false }
toml = { version = "1.2", default-features = false, features = ["std", "serde", "parse", "display"] }

[workspace.lints.rust]
# The platform module is the only exception and allows it with a written reason.
unsafe_code = "deny"
# Interfaces that wait are traits with `async fn`, used through generics on one thread, so the
# `Send` bound that this lint asks about is not wanted: see "Technical decisions" in CLAUDE.md.
async_fn_in_trait = "allow"

[workspace.lints.clippy]
# Tests are exempt through clippy.toml.
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
# These are panics too. clippy.toml has no test exemption for them: a test uses panic!.
todo = "deny"
unimplemented = "deny"
unreachable = "deny"
# Library crates never print: output goes to a writer, the log goes through `log`.
print_stdout = "deny"
print_stderr = "deny"
dbg_macro = "deny"
# Time comes from the clock: the list of forbidden calls is in clippy.toml.
disallowed_methods = "deny"

[workspace.lints.cargo]
# [workspace.dependencies] is the decided set for the whole workspace, and the crates
# start to use it task by task. Task 300-assembly removes this line.
unused_workspace_dependencies = "allow"
```

Notes on the list:

- Tokio has no features at the workspace level. A crate turns on what it uses from `rt`, `net`, `time`, `process`, `signal`, `io-util`, `sync`, `macros`, `fs`; never `rt-multi-thread` and never `full`. `hyper` gets `server` or `client` in the crate that needs it. `clap` gets `env` in the crate that reads `PERO_CONFIG`.
- The whole list was resolved and built with the pinned toolchain. Entries that no crate uses yet do not enter `Cargo.lock`.
- `async_fn_in_trait` is a compiler lint that warns by default on an `async fn` in a public trait, and `scripts/check.sh` runs clippy with `-D warnings`. Without the line the interfaces of 013, 110, 132 and 140 could not be written as decision D2 says, unless each crate added an `allow` of its own. Checked on the pinned toolchain in both directions, in a workspace with these lint tables: a public trait with one `async fn` passes `cargo clippy --workspace --all-targets -- -D warnings` with the line and fails without it.

### 3.3 `clippy.toml`

Replace the file with the following.

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-print-in-tests = true
allow-dbg-in-tests = true

# Time comes from the clock (pero_contracts::Clock): see "Technical decisions" in CLAUDE.md.
# `allow-invalid` keeps clippy quiet in crates that do not depend on tokio or jiff.
disallowed-methods = [
    { path = "std::time::SystemTime::now", reason = "take the time from the clock" },
    { path = "std::time::Instant::now", reason = "take the time from the clock" },
    { path = "std::thread::sleep", reason = "wait with the clock" },
    { path = "tokio::time::Instant::now", reason = "take the time from the clock", allow-invalid = true },
    { path = "tokio::time::sleep", reason = "wait with the clock", allow-invalid = true },
    { path = "tokio::time::sleep_until", reason = "wait with the clock", allow-invalid = true },
    { path = "tokio::time::timeout", reason = "wait with the clock", allow-invalid = true },
    { path = "tokio::time::timeout_at", reason = "wait with the clock", allow-invalid = true },
    { path = "tokio::time::interval", reason = "wait with the clock", allow-invalid = true },
    { path = "tokio::time::interval_at", reason = "wait with the clock", allow-invalid = true },
    { path = "jiff::Timestamp::now", reason = "take the time from the clock", allow-invalid = true },
    { path = "jiff::ZonedDateTime::now", reason = "take the time from the clock", allow-invalid = true },
]
```

The lint applies to test code too. That is intended: a test has no reason to read the system time.

## 4. The crate: layout and ownership

Task 010 owns `crates/pero-contracts`. After this task the crate has these files.

| File | Holds | Owner after this task |
| --- | --- | --- |
| `Cargo.toml` | The manifest, section 7 | 010; see the rule below |
| `src/lib.rs` | Crate documentation, the module list, the re-exports of the base types | 010; later contract tasks do not edit it |
| `src/format.rs` | `FormatVersion` | 010 |
| `src/ids.rs` | `WorkflowName`, `StepId`, `SpaceName`, `RunId`, `check_name` | 010 |
| `src/hash.rs` | `ContentHash` | 010 |
| `src/time.rs` | `Timestamp`, `Duration`, `Interval` | 010 |
| `src/clock.rs` | `Clock`, `SharedClock`, `Sleep`, `ManualClock` | 010 |
| `src/workflow/mod.rs` | A documentation comment only | 011 owns `src/workflow/**` |
| `src/state/mod.rs` | A documentation comment only | 012 owns `src/state/**` |
| `src/api/mod.rs` | A documentation comment only | 013 owns `src/api/**` |

Rules for the tasks that follow, which the crate documentation in `src/lib.rs` repeats in short:

- K1. 011, 012 and 013 add and change files only inside their own folder. Their types are reached by path, for example `pero_contracts::workflow::Workflow`; they add no re-export to `src/lib.rs`.
- K2. They do not edit the base files. A type that two of them need and that is missing from the base goes into the folder of the task that needs it first.
- K3. They do not edit `Cargo.toml`, with one exception: a task that needs `serde_json` outside tests moves the line `serde_json = { workspace = true }` from `[dev-dependencies]` to `[dependencies]`, in alphabetical order, and changes nothing else. Two tasks that make this same edit merge without a conflict.
- K4. `src/lib.rs` declares the modules in this order and re-exports exactly these names:

```rust
pub mod api;
pub mod clock;
pub mod format;
pub mod hash;
pub mod ids;
pub mod state;
pub mod time;
pub mod workflow;

pub use clock::{Clock, ManualClock, SharedClock, Sleep};
pub use format::{FormatVersion, FormatVersionError};
pub use hash::{ContentHash, ContentHashError};
pub use ids::{NameError, RunId, RunIdError, SpaceName, StepId, WorkflowName, check_name};
pub use time::{Duration, DurationError, Interval, IntervalError, Timestamp, TimestampError};
```

- K5. Each of the three placeholder files holds one documentation comment that names the owning task, for example `//! Workflow YAML types and the workflow schema. Owned by task 011-contracts-workflow.`, and nothing else.

## 5. Interface

Everything below is public. Derives are listed in full. `const` is part of the signature where shown; tests do not rely on it. Every type is `Send + Sync`.

### 5.1 `format.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormatVersion(/* private */);

impl FormatVersion {
    /// The first version of every format.
    pub const V1: FormatVersion;
    pub const fn new(number: u32) -> Result<FormatVersion, FormatVersionError>;
    pub const fn get(self) -> u32;
    pub const fn check_supported(self, newest: FormatVersion) -> Result<(), FormatVersionError>;
}

impl std::fmt::Display for FormatVersion;
impl serde::Serialize for FormatVersion;
impl<'de> serde::Deserialize<'de> for FormatVersion;
impl schemars::JsonSchema for FormatVersion;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FormatVersionError {
    #[error("format version 0 is not valid: versions start at 1")]
    Zero,
    #[error("format version {found} is newer than this version of Pero reads (up to {newest})")]
    Unsupported { found: u32, newest: u32 },
}
```

### 5.2 `ids.rs`

```rust
/// The longest name, in characters.
pub const MAX_NAME_LEN: usize = 64;

/// Checks the name rule. `what` names the kind of name in messages, for example "workflow name".
pub fn check_name(what: &'static str, value: &str) -> Result<(), NameError>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("the {what} is empty")]
    Empty { what: &'static str },
    #[error("the {what} {value:?} is longer than 64 characters")]
    TooLong { what: &'static str, value: String },
    #[error("the {what} {value:?} has the character {character:?} at position {position}: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit")]
    InvalidCharacter { what: &'static str, value: String, character: char, position: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowName(/* private */);

impl WorkflowName {
    pub fn new(value: impl Into<String>) -> Result<WorkflowName, NameError>;
    pub fn as_str(&self) -> &str;
    pub fn into_string(self) -> String;
}

impl std::str::FromStr for WorkflowName { type Err = NameError; }
impl std::fmt::Display for WorkflowName;
impl AsRef<str> for WorkflowName;
impl std::borrow::Borrow<str> for WorkflowName;
impl serde::Serialize for WorkflowName;
impl<'de> serde::Deserialize<'de> for WorkflowName;
impl schemars::JsonSchema for WorkflowName;
```

`StepId` and `SpaceName` have exactly the same derives, methods and trait implementations as `WorkflowName`, with their own name in every signature. `MAX_NAME_LEN` is reached as `pero_contracts::ids::MAX_NAME_LEN`.

```rust
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(/* private */);

impl RunId {
    /// The id of a run that starts at `start`, with a suffix taken from `entropy`.
    pub fn new(start: Timestamp, entropy: u32) -> RunId;
    /// The start time, to the second.
    pub fn start(&self) -> Timestamp;
    /// The four characters after the underscore.
    pub fn suffix(&self) -> &str;
    pub fn as_str(&self) -> &str;
}

impl std::str::FromStr for RunId { type Err = RunIdError; }
impl std::fmt::Display for RunId;
impl AsRef<str> for RunId;
impl std::borrow::Borrow<str> for RunId;
impl serde::Serialize for RunId;
impl<'de> serde::Deserialize<'de> for RunId;
impl schemars::JsonSchema for RunId;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunIdError {
    #[error("run id {value:?} is malformed: expected the form 2026-12-25T03-00-00Z_k7f2")]
    Malformed { value: String },
    #[error("run id {value:?} names a start time that does not exist or is out of range")]
    InvalidTime { value: String },
}
```

### 5.3 `hash.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentHash(/* private */);

impl ContentHash {
    /// The hash of exactly these bytes.
    pub fn of(bytes: &[u8]) -> ContentHash;
}

impl std::str::FromStr for ContentHash { type Err = ContentHashError; }
impl std::fmt::Display for ContentHash;
impl serde::Serialize for ContentHash;
impl<'de> serde::Deserialize<'de> for ContentHash;
impl schemars::JsonSchema for ContentHash;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContentHashError {
    #[error("content hash {value:?} is malformed: expected sha256: followed by 64 lower-case hexadecimal digits")]
    Malformed { value: String },
}
```

### 5.4 `time.rs`

```rust
/// A moment in UTC, to the millisecond.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(/* private */);

impl Timestamp {
    /// 1970-01-01T00:00:00.000Z, the earliest value.
    pub const UNIX_EPOCH: Timestamp;
    /// 9998-12-31T23:59:59.999Z, the latest value.
    pub const MAX: Timestamp;
    pub const fn from_unix_millis(millis: i64) -> Result<Timestamp, TimestampError>;
    pub const fn as_unix_millis(self) -> i64;
    pub fn checked_add(self, duration: Duration) -> Option<Timestamp>;
    pub fn checked_sub(self, duration: Duration) -> Option<Timestamp>;
    pub fn saturating_add(self, duration: Duration) -> Timestamp;
    pub fn saturating_sub(self, duration: Duration) -> Timestamp;
    /// `self` minus `earlier`, in milliseconds; negative when `self` is the earlier one.
    pub const fn millis_since(self, earlier: Timestamp) -> i64;
    pub const fn truncated_to_seconds(self) -> Timestamp;
}

impl std::fmt::Debug for Timestamp;
impl std::fmt::Display for Timestamp;
impl std::str::FromStr for Timestamp { type Err = TimestampError; }
impl serde::Serialize for Timestamp;
impl<'de> serde::Deserialize<'de> for Timestamp;
impl schemars::JsonSchema for Timestamp;
impl From<Timestamp> for jiff::Timestamp;
impl TryFrom<jiff::Timestamp> for Timestamp { type Error = TimestampError; }

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TimestampError {
    #[error("timestamp {value:?} is malformed: expected the form 2026-12-25T03:00:00Z or 2026-12-25T03:00:00.000Z")]
    Malformed { value: String },
    #[error("timestamp {value:?} names a date or a time of day that does not exist")]
    InvalidDate { value: String },
    #[error("timestamp {value:?} is out of range: 1970-01-01T00:00:00Z to 9998-12-31T23:59:59.999Z")]
    OutOfRange { value: String },
    #[error("{millis} milliseconds since 1970 is out of range for a timestamp")]
    MillisOutOfRange { millis: i64 },
}

/// A configured length of time, in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Duration(/* private */);

impl Duration {
    pub const ZERO: Duration;
    pub const fn from_secs(secs: u64) -> Duration;
    pub const fn as_secs(self) -> u64;
    pub const fn is_zero(self) -> bool;
    pub const fn to_std(self) -> std::time::Duration;
}

impl std::fmt::Display for Duration;
impl std::str::FromStr for Duration { type Err = DurationError; }
impl From<Duration> for std::time::Duration;
impl serde::Serialize for Duration;
impl<'de> serde::Deserialize<'de> for Duration;
impl schemars::JsonSchema for Duration;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DurationError {
    #[error("duration {value:?} is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d")]
    Malformed { value: String },
    #[error("duration {value:?} is too large")]
    TooLarge { value: String },
}

/// The time from `start` up to, but not including, `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Interval { /* private */ }

impl Interval {
    pub fn new(start: Timestamp, end: Timestamp) -> Result<Interval, IntervalError>;
    pub const fn start(self) -> Timestamp;
    pub const fn end(self) -> Timestamp;
    pub fn is_empty(self) -> bool;
    pub fn contains(self, moment: Timestamp) -> bool;
}

impl serde::Serialize for Interval;
impl<'de> serde::Deserialize<'de> for Interval;
impl schemars::JsonSchema for Interval;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IntervalError {
    #[error("interval ends at {end}, before it starts at {start}")]
    EndBeforeStart { start: Timestamp, end: Timestamp },
}
```

### 5.5 `clock.rs`

```rust
/// The future that a clock returns for a wait.
pub type Sleep = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>;

/// The one source of time and of waiting.
pub trait Clock: Send + Sync + 'static {
    /// The current time.
    fn now(&self) -> Timestamp;
    /// Completes once `now()` has reached `deadline`.
    fn sleep_until(&self, deadline: Timestamp) -> Sleep;
    /// Completes once `duration` has passed, counted from the call.
    fn sleep(&self, duration: Duration) -> Sleep {
        self.sleep_until(self.now().saturating_add(duration))
    }
}

/// How code holds the clock.
pub type SharedClock = std::sync::Arc<dyn Clock>;

impl<C: Clock + ?Sized> Clock for std::sync::Arc<C>;

/// The clock for tests: time moves only when the test moves it.
#[derive(Debug, Clone)]
pub struct ManualClock { /* private */ }

impl ManualClock {
    pub fn new(start: Timestamp) -> ManualClock;
    pub fn set(&self, now: Timestamp);
    pub fn advance(&self, by: Duration);
    pub fn pending_sleeps(&self) -> usize;
    pub fn next_deadline(&self) -> Option<Timestamp>;
    pub async fn wait_for_pending(&self, count: usize);
}

impl Clock for ManualClock;
```

`Clock` is `Send + Sync` and `Sleep` is `Send` for two holders that are not on the runtime thread: the logger, because the `log` facade requires a `Send + Sync` logger and the logger takes the time from the clock, and work moved to `spawn_blocking`. This is a guarantee of the clock, not a demand on its callers: a task started with `spawn_local` awaits a `Sleep` without being `Send` itself.

## 6. Behaviour

### General

- G1. `Display` writes the canonical text of a value. For the types with `FromStr` (`WorkflowName`, `StepId`, `SpaceName`, `RunId`, `ContentHash`, `Timestamp`, `Duration`), parsing the `Display` text of a value gives back an equal value.
- G2. `WorkflowName`, `StepId`, `SpaceName`, `RunId`, `ContentHash`, `Timestamp` and `Duration` serialize as one string, equal to their `Display` text. They deserialize only from a string, with the same checks as `FromStr`. When a check fails, deserialization fails and the message of the serde error contains the `Display` text of the typed error. A number, a boolean, null, a list or a map is rejected, in JSON.
- G3. `WorkflowName`, `StepId`, `SpaceName` and `RunId` work as map keys: a `BTreeMap` with such keys serializes to a JSON object and reads back equal, a key that breaks the rule fails the read, and `map.get("fetch")` finds an entry by `&str`. The same map reads from a YAML mapping with `serde_saphyr::from_str`.
- G4. No public function of the crate panics, for any input: not for the empty string, not for text with characters of several bytes, not for very long text, not for the largest numbers.
- G5. `schemars::schema_for!(T)` gives a schema whose root holds, next to `$schema` and `title`, exactly these keywords and values:

| Type | Keywords |
| --- | --- |
| `WorkflowName`, `StepId`, `SpaceName` | `"type": "string"`, `"pattern": "^[a-z0-9][a-z0-9_-]{0,63}$"` |
| `RunId` | `"type": "string"`, `"pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}-[0-9]{2}-[0-9]{2}Z_[a-z0-9]{4}$"` |
| `ContentHash` | `"type": "string"`, `"pattern": "^sha256:[0-9a-f]{64}$"` |
| `Timestamp` | `"type": "string"`, `"format": "date-time"`, `"pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]{3})?Z$"` (the pattern as a JSON string; the regular expression has one backslash) |
| `Duration` | `"type": "string"`, `"pattern": "^[0-9]+[smhd]$"` |
| `FormatVersion` | `"type": "integer"`, `"minimum": 1`, `"maximum": 4294967295` |
| `Interval` | `"type": "object"`, `"properties"` with `start` and `end`, each holding the three keywords of `Timestamp`, `"required"` with `start` and `end` in any order, `"additionalProperties": false` |

  The `title` is the type name. All of these except `Interval` are inlined where another schema uses them (`inline_schema()` returns `true`).

### Format version

- F1. `FormatVersion::new(0)` is `Err(FormatVersionError::Zero)`. `FormatVersion::new(n)` for `n` from 1 to `u32::MAX` is `Ok`, and `get()` returns `n`.
- F2. `FormatVersion::V1.get()` is 1.
- F3. `v.check_supported(newest)` is `Ok(())` when `v <= newest`, otherwise `Err(FormatVersionError::Unsupported { found: v.get(), newest: newest.get() })`.
- F4. Versions order by their number. `Display` writes the number in decimal, without sign or padding.
- F5. A format version serializes as a JSON integer. It deserializes from an integer from 1 to `u32::MAX`. It rejects 0, with a message that contains the text of `FormatVersionError::Zero`; it rejects a negative number, a number with a fraction such as `1.0`, a number above `u32::MAX`, and a string such as `"1"`. From YAML, the plain scalar `1` is read.

### Names

- N1. The name rule: 1 to 64 characters; every character is one of `a` to `z`, `0` to `9`, `-`, `_`; the first character is a letter or a digit. As a regular expression: `^[a-z0-9][a-z0-9_-]{0,63}$`.
- N2. `check_name(what, value)` checks in this order and returns the first failure: the empty string gives `NameError::Empty { what }`; more than 64 characters, counted as Unicode scalar values, gives `NameError::TooLong { what, value }`; otherwise the first character that breaks the rule gives `NameError::InvalidCharacter { what, value, character, position }`, where `position` counts characters from 0. A `-` or `_` in first place is reported at position 0. `value` in an error is the whole input.
- N3. `WorkflowName::new`, `StepId::new` and `SpaceName::new`, and their `FromStr`, apply `check_name` with `what` equal to `"workflow name"`, `"step id"` and `"space name"`. On success the value holds exactly the input text.
- N4. `as_str`, `as_ref`, `borrow`, `Display` and `into_string` give exactly that text. Names order and compare as their text does.

### Run id

- R1. The text of a run id has exactly 25 ASCII characters: `YYYY-MM-DDTHH-MM-SSZ`, an underscore, and a suffix of four characters from `a` to `z` and `0` to `9`. Example: `2026-12-25T03-00-00Z_k7f2`.
- R2. `RunId::new(start, entropy)` builds the text from `start` cut to the whole second, in UTC, and from the suffix that is `entropy % 1_679_616` written in base 36 with the digits `0` to `9` then `a` to `z`, most significant digit first, padded with `0` to four characters. So entropy 0 gives `0000`, 35 gives `000z`, 36 gives `0010`, 942_734 gives `k7f2`, 1_679_615 gives `zzzz`, 1_679_616 gives `0000` and `u32::MAX` gives `41z3`. `new` cannot fail.
- R3. `FromStr` first checks the shape of R1: any other length, any other character at a place, upper-case letters, a colon in the time, a missing `Z` or underscore give `RunIdError::Malformed { value }`. Then it checks the time: a date or a time of day that does not exist (month 13, 30 February, hour 24, second 60) or a time outside the range of `Timestamp` gives `RunIdError::InvalidTime { value }`.
- R4. `start()` returns the start time to the second, as a `Timestamp` with zero milliseconds. `suffix()` returns the four characters. `as_str()`, `as_ref()`, `borrow()` and `Display` give the whole text.
- R5. Run ids order as their text does. So an id with an earlier start sorts before one with a later start, and two ids of the same second sort by suffix.

### Content hash

- H1. `ContentHash::of(bytes)` is the SHA-256 digest of exactly `bytes`. Equal bytes give equal hashes; `of(b"abc")` and `of(b"abc\n")` differ.
- H2. `Display` writes `sha256:` and the 64 lower-case hexadecimal digits of the digest. `of(b"abc")` is `sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`; `of(b"")` is `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- H3. `FromStr` accepts exactly that form. Anything else gives `ContentHashError::Malformed { value }`: a missing or different prefix, fewer or more than 64 digits, an upper-case digit, any other character, surrounding spaces.

### Timestamp

- T1. A timestamp is a whole number of milliseconds since 1970-01-01T00:00:00Z, from 0 (`UNIX_EPOCH`) to 253_370_764_799_999 (`MAX`, 9998-12-31T23:59:59.999Z). Timestamps order by that number.
- T2. `from_unix_millis(m)` is `Ok` for `m` in that range and `Err(TimestampError::MillisOutOfRange { millis: m })` outside it. `as_unix_millis()` returns the number.
- T3. `Display` writes `YYYY-MM-DDTHH:MM:SS.mmmZ`, always 24 characters, always with three digits of milliseconds. 1_798_167_600_000 is `2026-12-25T03:00:00.000Z`.
- T4. `FromStr` accepts exactly two shapes, in ASCII: `YYYY-MM-DDTHH:MM:SSZ` (20 characters) and `YYYY-MM-DDTHH:MM:SS.mmmZ` (24 characters), with digits in every digit place, an upper-case `T` and an upper-case `Z`. Any other text gives `TimestampError::Malformed { value }`: an offset such as `+00:00`, a lower-case `t` or `z`, a space, a missing `Z`, missing seconds, one, two or more than three digits of fraction, the empty string, surrounding spaces, digits that are not ASCII.
- T5. For text of an accepted shape, a date or a time of day that does not exist gives `TimestampError::InvalidDate { value }`: month 00 or 13, day 00, 30 February, 29 February in a year that is not a leap year, hour 24, minute 60, second 60. The calendar is the Gregorian one for every four-digit year.
- T6. For text of an accepted shape with a real date, a time outside the range of T1 gives `TimestampError::OutOfRange { value }`: `1969-12-31T23:59:59Z`, `0000-01-01T00:00:00Z`, `9999-01-01T00:00:00Z`. The checks run in the order T4, T5, T6.
- T7. `2026-12-25T03:00:00Z` parses to 1_798_167_600_000, `2026-12-25T03:00:00.123Z` to 1_798_167_600_123, `2024-02-29T12:00:00Z` to 1_709_208_000_000, `1970-01-01T00:00:00Z` to 0 and `9998-12-31T23:59:59.999Z` to `MAX`.
- T8. `checked_add(d)` returns the timestamp `d` later, or `None` when the result would pass `MAX`, also for the largest `Duration`. `checked_sub(d)` returns the timestamp `d` earlier, or `None` when the result would be before `UNIX_EPOCH`. `saturating_add` returns `MAX` and `saturating_sub` returns `UNIX_EPOCH` in those cases.
- T9. `a.millis_since(b)` is `a.as_unix_millis() - b.as_unix_millis()`. `truncated_to_seconds()` sets the milliseconds to zero.
- T10. `jiff::Timestamp::from(t)` is the same moment. `Timestamp::try_from(j)` is the same moment with anything below a millisecond cut off towards the past; a `jiff` value outside the range of T1 gives `TimestampError::MillisOutOfRange` with the millisecond value.
- T11. `Debug` writes something that contains the `Display` text.

### Duration

- D1. A duration is a whole number of seconds from 0 to `u64::MAX`. `from_secs`, `as_secs`, `is_zero` and `to_std` do what their names say; `ZERO` and `Default` are zero seconds. Durations order by length.
- D2. `FromStr` accepts one or more ASCII digits followed by exactly one unit: `s` seconds, `m` minutes (60 seconds), `h` hours (3600), `d` days (86 400). Leading zeros are allowed: `010m` is ten minutes. `0s`, `0m`, `0h` and `0d` are zero.
- D3. Any other text gives `DurationError::Malformed { value }`: the empty string, a number without a unit, a unit without a number, an unknown or upper-case unit, `ms`, two units such as `1h30m`, a fraction, a sign, a space anywhere, digits that are not ASCII.
- D4. Text of the accepted shape whose length is more than `u64::MAX` seconds gives `DurationError::TooLarge { value }`, both when the number does not fit and when the multiplication does not: `18446744073709551616s`, `18446744073709551615m`. `18446744073709551615s` is accepted.
- D5. `Display` writes zero as `0s`, and any other length with the largest of the units d, h, m, s that divides it exactly: 86 400 seconds is `1d`, 129 600 is `36h`, 7200 is `2h`, 5400 is `90m`, 90 is `90s`, 60 is `1m`. So `60s` parses and prints as `1m`; the value is the same.

### Interval

- I1. `Interval::new(start, end)` is `Ok` when `start <= end` and `Err(IntervalError::EndBeforeStart { start, end })` otherwise. `start()` and `end()` return the two values.
- I2. `is_empty()` is true exactly when `start == end`. `contains(m)` is true exactly when `start <= m && m < end`; so the start belongs to the interval, the end does not, and an empty interval contains nothing.
- I3. An interval serializes as a map with exactly two fields, `start` and `end`, each a timestamp string: `{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"}`.
- I4. Deserialization rejects a missing field, an unknown field, and an end before the start; in the last case the message contains the text of `IntervalError::EndBeforeStart`.

### Clock

- C1. `sleep_until(deadline)` returns a future that completes once `now() >= deadline`. If that already holds when it is polled first, it completes at that poll.
- C2. `sleep(duration)` is `sleep_until(now().saturating_add(duration))`, with `now()` read when `sleep` is called, not when the future is polled.
- C3. `Arc<C>` implements `Clock` for every clock `C`, sized or not, and passes every call to `C`. So `Arc<ManualClock>` and `SharedClock` are clocks, and a `ManualClock` converts to a `SharedClock` with `Arc::new(clock.clone())`.

### Manual clock

A sleep is the future that `sleep_until` or `sleep` of a `ManualClock` returned. It is *alive* from its creation until it completes or is dropped. It is *pending* while it is alive and its deadline is later than `now()`.

- M1. `ManualClock::new(start).now()` is `start`. Time does not move by itself.
- M2. `set(t)` makes `now()` return `t`, also when `t` is earlier than before. `advance(d)` is `set(now().saturating_add(d))`.
- M3. Clones share one time and one set of sleeps: a `set` through one clone is seen by `now()` of every clone and wakes sleeps created through any of them.
- M4. Polling a sleep returns `Ready` when `now() >= deadline` at that moment, and `Pending` otherwise.
- M5. When `set` or `advance` moves the time to or past the deadline of an alive sleep that was polled before, the waker of its last poll is woken before the call returns. A sleep whose deadline is still later is not woken.
- M6. `pending_sleeps()` is the number of pending sleeps, and `next_deadline()` is the earliest of their deadlines, or `None` when there is none. A sleep counts from the moment it is created, before its first poll. A sleep created with a deadline that is not later than `now()` never counts. A sleep stops counting when the time reaches its deadline, when it completes and when it is dropped.
- M7. `wait_for_pending(n)` completes once `pending_sleeps() >= n`; at once if that already holds, and always at once for `n == 0`. While it waits, creating a sleep wakes it.
- M8. `ManualClock` is `Clone`, `Send` and `Sync`, and its sleeps are `Send`.

### Workspace

- W1. The root `Cargo.toml`, `clippy.toml` and the “Code rules” section of `CLAUDE.md` hold the text of section 3.
- W2. `scripts/check.sh` passes, and Cargo prints no warning about an unused dependency or an unused workspace dependency.
- W3. No `Cargo.toml` in the workspace turns on the Tokio features `rt-multi-thread` or `full`.
- W4. No Rust file under `crates/<name>/src`, for any crate except `pero-platform`, contains the text `unsafe_code` or the text `target_os`.

## 7. Dependencies of the crate

`crates/pero-contracts/Cargo.toml` gets these sections; the existing ones stay.

```toml
[dependencies]
jiff = { workspace = true }
schemars = { workspace = true }
serde = { workspace = true }
sha2 = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
serde-saphyr = { workspace = true }
serde_json = { workspace = true }
```

| Dependency | Used for | Reason |
| --- | --- | --- |
| `serde` | Reading and writing every base type | Decision D4 |
| `schemars` | The `JsonSchema` implementations of the base types, which 011 and 013 build on | Decision D6 |
| `thiserror` | The error enums | Decision D15 |
| `jiff` | The calendar arithmetic behind `Timestamp`, and the conversions to and from `jiff::Timestamp` that the workflow and scheduler crates use | Decision D9; it avoids a second, hand-written calendar |
| `sha2` | `ContentHash::of` | Decision D18; one place computes the hash, so the algorithm cannot differ between crates |
| `serde_json`, `serde-saphyr` (tests only) | Unit tests of reading and writing | They show that the base types read from the two formats that carry them |

The crate does not depend on Tokio: `ManualClock` is written with `std` only, and the system clock lives in `pero-platform`. The five normal dependencies resolve to 30 crates, all of them part of the decided set.

## 8. Files this task may touch

- `crates/pero-contracts/**`
- The “Code rules” section of `CLAUDE.md`, only as section 3.1 says
- `[workspace.dependencies]` and the lint tables of the root `Cargo.toml`, only as section 3.2 says
- `clippy.toml`, `Cargo.lock`
- `docs/open-questions.md`, `tasks/010-contracts-foundation/**`

The acceptance test author adds to `tests/acceptance/Cargo.toml`, under `[dev-dependencies]` and each with `workspace = true`: `pero-contracts`, `jiff`, `schemars`, `serde`, `serde_json`, `serde-saphyr`, `toml`. Under `[dependencies]` Cargo would report them as unused. These names resolve once the developer has applied section 3.2, so the acceptance crate does not build before that. The tests need no async runtime: a future is polled by hand with a `std::task::Waker` built from a type that implements `std::task::Wake`.

## 9. Split

This task stays one pull request. The decisions create one new task and leave notes for existing ones.

New task:

| Id suggestion | Scope | Depends on | Needed by |
| --- | --- | --- | --- |
| `014-platform` | The new crate `crates/pero-platform`, the platform module: the system clock; the file clock for `PERO_TEST_CLOCK` and `clock_from_env()`; which system the process runs on, as a value; signals to a process group; the start time of a process and whether it is alive; the user and the groups of a user id; the host name; writing a file through a temporary file and a rename. Its specification names the crates it uses to call the operating system. Outside its crate it owns the two changes listed below this table. | 010 | 020, for `clock_from_env()` and the harness; 120, 140, 150, 212 and 232 directly; 110 (the atomic write) and 200 (the host name), which already depend on 020 and need no new dependency on the board |

Decided by the main session after design review 1: task 014 itself owns the changes that its new crate needs outside `crates/pero-platform`. Task 010 makes neither of them.

- The row for `pero-platform` in the crate table of “Repository layout” in `CLAUDE.md`.
- Its entries in `[workspace.dependencies]` of the root `Cargo.toml`: `pero-platform = { path = "crates/pero-platform" }`, and one entry for each system crate it chooses, with default features off and with the reason in its specification.

014 changes nothing else in these two files. The `members` list of the workspace needs no change, because `crates/*` already covers the new folder. `CLAUDE.md` names `pero_platform::clock_from_env()` from task 010 on, before 014 is designed: 014 keeps that name, and whether the function can fail is its decision.

Notes for existing tasks:

- 011, 012, 013: rules K1 to K3 of section 4. If 012 needs a type that 011 defines, for example the value of a workflow parameter, the main session orders the two tasks, or 012 keeps that value as plain JSON; the base does not provide it.
- 020: the harness side of `PERO_TEST_CLOCK` (writing the file, replacing it with a rename), the one watchdog helper that may use real time, the exact shape of “arguments type plus run function” for commands, and a warning in the daemon’s log at start when it runs on the test clock.
- 100: `serde-saphyr` 3.2 with default options treats duplicate keys and a second document as errors and reads `yes` and `no` as booleans when the field is a boolean. The parser options are that task’s decision.
- 102: `croner` needs `Seconds::Disallowed` for five fields, and `FixedTimeRule::All` gives the concept’s rule for every expression; the default treats interval expressions differently.
- 300: remove the `unused_workspace_dependencies` line from the root `Cargo.toml` and drop what is then reported; the release profile.
- 301: the lightness budget tests are one of the three places that the “Clock” rule lets read the system time and wait. The calls sit under an `allow` of `clippy::disallowed_methods` that covers as little code as possible, with the reason written next to it.

## 10. Assumptions

Each is recorded in `docs/open-questions.md` under `## 010-contracts-foundation`.

- A1. The platform module is a fourteenth crate, `pero-platform`, although the build plan has no part for it.
- A2. “Tests never wait for real time” means: a test never sleeps to let time pass and never depends on a length of time; it may wait for an event of a real process, under a watchdog. The lightness budget tests measure real time.
- A3. The product binary carries the test clock, switched on only by `PERO_TEST_CLOCK`.
- A4. There is one time source. Timeouts follow the same UTC clock as the schedule, so a step of the system clock moves pending deadlines.
- A5. A timestamp has millisecond precision, the range 1970 to 9998, and the two text shapes of T4; nothing but `Z` is accepted as the zone.
- A6. A duration is a whole number with one unit, `s`, `m`, `h` or `d`. `d` is an addition to the units the YAML draft shows. Zero is a valid duration.
- A7. Workflow names, step ids and space names follow one rule: lower-case letters, digits, `-` and `_`, at most 64 characters.
- A8. The suffix of a run id is exactly four characters from `a` to `z` and `0` to `9`; the start time is cut to the second.
- A9. The content hash is SHA-256 over the raw bytes of the file, written `sha256:` and 64 digits.
- A10. An interval may be empty: `start <= end`.
- A11. Time zone rules come from the system’s zoneinfo database and are not built into the binary.
- A12. State files are JSON, and the format version field is named `format`, in YAML too.
- A13. Pero works only with UTF-8 paths.
- A14. Exit codes are 0, 1 and 2.
- A15. Cargo’s `unused_workspace_dependencies` lint is switched off until assembly.
