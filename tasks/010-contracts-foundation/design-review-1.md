Verdict: changes requested

# 010-contracts-foundation: design review 1

Reviewed at commit 438cbbb: `spec.md`, `test-cases.md` and the entries under `## 010-contracts-foundation` in `docs/open-questions.md`.

No P0 and no P1 finding. Two P2 findings are open, both in the text that this task writes into the root files, and both are one-line fixes. The base types, their behaviour statements and the test cases are exact enough to write the tests from, and every expected value I recomputed is right.

## What was checked on the pinned toolchain

In a scratch workspace outside the repository, with Rust 1.101.0, the root `Cargo.toml` tables of section 3.2 and the `clippy.toml` of section 3.3:

- The whole `[workspace.dependencies]` list resolves and builds with the listed features: 119 crates on macOS (the specification says about 115). The resolved Tokio features hold no `rt-multi-thread`; there is no TLS and no HTTP client in the tree.
- `tokio::runtime::LocalRuntime`, `spawn_local` with a `!Send` value and `#[tokio::test(flavor = "local")]` compile on stable Tokio 1.55.
- Cargo 1.101 warns about every unused entry of `[workspace.dependencies]` and about a crate's own unused dependencies; `unused_workspace_dependencies = "allow"` silences the first and leaves the second on (D24, A15).
- All twelve paths of `disallowed-methods` are valid and fire, in test code too. `unreachable!` is rejected in a test, `println!` and `panic!` are allowed there, and a build script may print.
- The signatures of section 5 that take `self` by value (`as_unix_millis`, `as_secs`, `is_zero`, `is_empty`, `to_std`) and the `Clock` trait with its `Arc` implementation pass clippy with the workspace lints.
- `schemars` 1.2: a hand-written `json_schema` gives a root with `$schema`, `title` and the given keywords; `inline_schema()` inlines a type into the properties of another; a derived struct is referenced through `$defs`.
- `serde-saphyr` 3.2 and `serde_json`, with stand-in types written as G2 describes: the behaviour that cases 6 to 8, 16, 17 and 52 rely on, including the typed message inside the serde error.
- `jiff` 1.1: `Timestamp::MAX` is 9999-12-30T22:00:00.999999999Z, `Timestamp::new(1, 999_999)` is 1000 ms, 9998-12-31T23:59:59.999Z is 253 370 764 799 999 ms, and the civil years 0000 and 9999 exist.
- `croner` 5.1.2 has `Seconds::Disallowed` and `FixedTimeRule::All`, documented as “a repeated hour runs once, on its first pass, and times in a gap run once at its end”.
- Recomputed by hand: the timestamps of T7, the suffixes of R2 (`k7f2`, `41z3`), the two SHA-256 values of H2.

Not checked again: the memory and start-time numbers of section 2. The budget tests of 301 will check them.

## Findings

### P2

**1. The decided interface style does not pass the decided lints.**
Specification: section 2, D2; section 3.1, “Interfaces that wait”; section 3.2, `[workspace.lints.rust]`. Rule: `CLAUDE.md`, “Commands” (`scripts/check.sh` must pass) and “Code rules”, last bullet (a single crate does not decide such things for itself).
An `async fn` in a public trait triggers the compiler lint `async_fn_in_trait`, which warns by default, and `scripts/check.sh` runs clippy with `-D warnings`. On 1.101.0 a public trait with one `async fn` fails with “use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified”. So the interfaces of 013, 110, 132 and 140 cannot be written as D2 says unless each crate adds its own `allow`. Resolve it once: add `async_fn_in_trait = "allow"` to `[workspace.lints.rust]` in section 3.2, with the reason (one thread, no `Send` bound is wanted), name it in the “Interfaces that wait” bullet, and add the key to case 76. I checked that this line makes the same trait pass.

**2. The “Clock” bullet contradicts the “Tests and time” bullet.**
Specification: section 3.1, “Clock”, last sentence, against “Tests and time”, last sentence, and A2. Rule: `CLAUDE.md`, “Design rules”, the lightness budget is checked by tests.
The “Clock” bullet says that the only places allowed to use the forbidden calls are the clocks in `pero-platform` and the watchdog of the acceptance test harness. The next bullet says that the lightness budget tests measure real start time and real idle CPU, which needs `Instant::now` and a real wait; both are on the list and are rejected in test code. The block also says that a task does not reopen these decisions, so 301 could not write its tests without a contracts task. Resolve it by naming the lightness budget tests as the third place in the “Clock” bullet.

### P3, for the backlog

**3. `SystemTime::elapsed` is not on the list.** Section 3.3, D13; `CLAUDE.md`, “Code rules” (time from the clock). `std::time::UNIX_EPOCH.elapsed()` reads the system time and passes clippy with the list as written. The same method on a file date, `metadata.modified()?.elapsed()`, is the natural way to write the file-date check (222) and the retention rules (230). Add `std::time::SystemTime::elapsed`.

**4. Three reviewer cases start from “the pull request”.** Test cases 2, 79 and 85; the push-once rule from the person. Under the push-once rule from the person there is no pull request at code review: the reviewer reads the local diff between main and the task branch. Reword the starting state. The specification itself tells no role to push or to open a pull request.

**5. The scratch folder of case 84 has no place.** Test case 84; the cleanup rule from the person. “A new folder outside the repository” should say: under the system temp directory or under `target/`; it is left in place, and its build output is removed with `cargo clean`. Neither file tells a role to delete anything with `rm`.

**6. Two frozen tests pin files that later tasks are told to change.** Test cases 75 and 78; section 9, note for 300; `CLAUDE.md`, “Tests” (frozen tests). Case 75 requires all nineteen keys of `[workspace.dependencies]` for good, while the note for 300 says to drop the entries that are then reported as unused. Case 78 fails on any later change of the headings in `CLAUDE.md`. Either make both reviewer cases (R), or say in the note for 300 that the change goes through a test change review.

**7. The YAML behaviour of plain scalars is tested but not stated.** G2, G3; test cases 8, 17 and 52; concept, “Workflow definition” (what validation rejects). Case 52 expects `timeout: 30` to reach the duration check as the text `30`. That holds with `serde-saphyr` 3.2 when the type asks for a string, and it also means that `name: true` and `name: 30` are read as the names `true` and `30`, while `null`, `~` and an empty value are rejected. State this in G2 so that it is a decision and not an accident of the implementation.

**8. “Exactly these keywords” in G5.** G5; section 5.4; test cases 9, 18, 28, 33, 46, 53, 58; concept, “API and MCP” (agents read the schemas). A derived schema with a documentation comment, such as the one on `Interval` in section 5.4, gains a `description`, and the tests check presence only. Decide whether descriptions are allowed in published schemas (agents read them through MCP) and word G5 to match. Inlining is tested for `Timestamp` only (case 58); the other types and “`Interval` is not inlined” have no case.

**9. Edges of the manual clock.** M5, M7, M8; section 5, first paragraph; `CLAUDE.md`, “Code rules” (the clock that tests replace). M5 does not say whether a sleep is woken a second time when the time goes back and forward again without a poll in between. M7 does not say whether a sleep that becomes pending again through `set` wakes `wait_for_pending`. “Every type is `Send + Sync`” is not true for `Sleep`, which is `Send` only, as M8 says.

**10. Small gaps in coverage.** Test cases 1, 2, 60, 80, 85; `CLAUDE.md`, “Tests” (acceptance tests come from the specification). K4 (“exactly these names”) and section 7 (“does not depend on Tokio”) have no case. M3 has no case for a `set` through one clone that wakes a sleep created through another. Case 80 reads manifests only; `cargo tree -e features -i tokio` as a command case would check the resolved features too.

**11. The unused dependency rule is checked once, by hand.** Section 3.1, “Dependencies”; W2; test case 83; `CLAUDE.md`, “Design rules” (a new dependency only when it earns its place). `unused_dependencies = "deny"` under `[workspace.lints.cargo]` makes the build fail on a crate's unused dependency (checked on 1.101), so `scripts/check.sh` would enforce the rule from then on. Optional.

**12. Small points in section 3.2.** Section 2, the decision table; section 3.2, notes; `CLAUDE.md`, “Design rules” (lightness budget). `bytes` and `tempfile` are in the list without a row in the decision table. The note on Tokio features reads as a closed list and has no `io-std`, which 153 will probably want for standard input and output; say that any feature but `rt-multi-thread` and `full` may be used.

**13. Notes missing in section 9.** D14, D21; concept, “Process tracking” and “Cleanup and retention”. For 120: the daemon reads its executable path once, so after the binary is replaced on disk an old daemon starts a new wrapper; what passes between them needs a version check, or the wrapper task says why not. For 230 and 231: the prune workflow runs `pero` as a step, and a step never gets `PERO_TEST_CLOCK`, so prune must take its time from the daemon or the test sets the variable in the command. The “Needed by” column of 014 leaves out 110 (atomic write) and 200 (host name); both get it through 020.

**14. Time arithmetic is in whole seconds only.** Section 5.4, T8; concept, “Reliability” (delays). A wait shorter than a second needs `from_unix_millis(as_unix_millis() + n)` and a `Result`. Nothing in the first version needs it; a `checked_add_millis` can wait for the first task that does.

**15. Assumptions worth the person's attention.** Section 10; `docs/open-questions.md`; concept, “Reliability” and “Spaces and sources”. None contradicts the concept; all are recorded. A4: timeouts follow the wall clock, so after a suspended laptop wakes or the clock is stepped forward, every running step whose deadline falls inside the jump times out at once. A7: no dots in names, so a personal space cannot be named after a user such as `first.last`. A3: the sentence “the name starts with neither … a prefix that steps receive” is loose, because steps receive the `PERO_` prefix; what holds is that `PERO_TEST_CLOCK` collides with no `PERO_PARAM_`, `PERO_VAR_` or fixed step variable.

## The decisions against the lightness budget and the design rules

- **Runtime and interfaces (D1, D2).** Sound. One thread with `LocalRuntime` fits “one daemon, few moving parts”, needs no locks around state, and gets the finished child from the operating system as “Process tracking” asks. Finding 1 is the only gap.
- **Serialization and schemas (D3 to D7).** Sound. `jsonschema` is the heaviest part and earns its place: the concept asks for a result check against a schema file, the crate is not on the idle path, and with default features off it brings no network code. Generating the published schemas from the types keeps one source of truth.
- **HTTP (D8).** Sound: `hyper` with HTTP/1 only and hand-matched routes serves the socket, the clients and the local port of `pero ui` with nothing else.
- **Time, cron and the clock (D9 to D14).** Sound. Zone rules from the system, no system time zone, own strict text forms, one clock that the linter enforces. The test clock in the product binary is acceptable: as A3 argues, whoever can set the daemon's environment can already replace its configuration, and it keeps real-process tests free of real time; the warning at start is rightly a note for 020. Finding 2 is the only gap.
- **Errors, commands, log, hash, randomness, paths, exit codes (D15 to D19, D22, D23).** Sound and within the rules.
- **One binary and the wrapper (D21).** Follows from “one binary”. See finding 13 for the upgrade window.
- **Nothing from the second or third wave is built.** The choices stay compatible with it: `RunId` parses an id given from outside, `sha2` serves the token hashes, the interfaces without `Send` bounds do not stand in the way of a Postgres store on the same runtime.

## The split: 014-platform

The split is sound, and so are its dependencies.

- The question was left to this task by 000-setup. A crate of its own is the right answer: every part that touches the operating system needs it, and `pero-contracts` must stay free of input, output, Tokio and `unsafe`.
- It depends on 010 only (it needs `Clock`, `Timestamp` and `Duration`), so it can run next to 011 to 013, which own another crate.
- 020 needs it for `clock_from_env()` and the harness; 120, 140, 150, 212 and 232 need it directly, as the board already says; 110 and 200 get it through 020.
- The crate holds more than platform differences: the two clocks and the atomic write are the same on both systems. That is acceptable, because the state store and the wrapper both write state files and the build plan lets the wrapper depend on contracts only. Its designer should keep it small, as the design rule asks, and split it if two platforms with `unsafe` calls do not fit one pull request.
- Two things have no owner yet and the main session should name one: the row for `pero-platform` in the crate table of `CLAUDE.md`, and the entries in the root `Cargo.toml` for the crate and for the system crates it chooses.
- `CLAUDE.md` will name `pero_platform::clock_from_env()` before 014 is designed. 014 keeps that name; whether it can fail is its decision.

## Other checks

- The task stays inside `crates/pero-contracts` except for the root files that the board line gives it, and it fits one pull request.
- It agrees with what 000-setup merged: the insertion point in `CLAUDE.md` stays valid after 001-cleanup-rules, which appends its section at the end of the file.
- Assumptions A1 to A15 and the open cron question are recorded in `docs/open-questions.md`.
