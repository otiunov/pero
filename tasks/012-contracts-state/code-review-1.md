Verdict: changes requested

# 012-contracts-state: code review 1

Reviewed at commit d92f7f6: the whole change of the branch as the local diff `git diff main...HEAD`, with main at 5e4c55b, which is also the merge base. Read against `spec.md` (statements of section 6, examples of section 7), `test-cases.md`, `docs/concept.md` (“State files”, “Process tracking”, “Parameters, context and variables”, “Rerun from a step”, “Workflow hooks”, “Notifications”, “Access”, “Secrets”), `CLAUDE.md`, and rules K1 to K3 of the merged specification of 010.

One P1 and one P2 finding are open. Four P3 findings are listed for the backlog. `scripts/check.sh` is green.

## What was run

- `scripts/check.sh` in the worktree: exit 0. 86 unit tests in `pero-contracts` (38 of them in `state`), the 50 acceptance tests of `contracts_state`, the 92 of `contracts_foundation`; formatting, the linter and the dashboard checks pass.
- `cargo test -p pero-contracts --locked`: 86 pass.
- The same tests with the `float_roundtrip` feature of `serde_json` forced on from the command line, `--features serde_json/float_roundtrip`: the 86 unit tests pass, and so do the 50 and the 92 acceptance tests (`cargo test -p pero-acceptance` with the same flag). `cargo tree` confirms the feature in those builds.
- `git diff --exit-code 8b3f2f8 HEAD -- tests/acceptance/`: no difference. The branch adds the twelve files of `tests/acceptance/tests/contracts_state/` and changes no other file under `tests/acceptance/`.
- My own probes, a scratch package that uses the crate by path and holds a copy of the private reader of the format version, so that the result of the first pass of `from_json` can be seen on its own. Their output is quoted in the findings.

## Findings

### P1

**1. A newer format is reported for bytes that are not a JSON document.**
`crates/pero-contracts/src/state/file.rs`, lines 59 to 76; the documentation comment in lines 50 to 52 and the comment in lines 66 and 67.
Specification: F7 (the order of the checks: step 1 before step 2, “returns the first failure”) and F8 (“text that is not JSON”, “anything but white space after the document” fail step 1 with `Invalid`).

`from_json` keeps the format version in a slot and, when that version is newer, returns `Unsupported` and drops the error of the first pass. So step 2 answers although step 1 failed. Measured with `ActiveRunMarker::from_json`:

| Input | F7 and F8 say | The code returns |
| --- | --- | --- |
| `{"format":2} x` | `Invalid`: more than white space after the document | `Unsupported` |
| `{"format":2}{"format":1}` | `Invalid`: the same | `Unsupported` |
| `{"format":2` | `Invalid`: text that is not JSON | `Unsupported` |
| `{"format":2,"space":"te` | `Invalid`: the same | `Unsupported` |
| `{"format":2,"x":nope}` | `Invalid`: the same | `Unsupported` |
| `{"format":2,"x":[1,2}` | `Invalid`: the same | `Unsupported` |
| `{"x":nope,"format":2}` | `Invalid` | `Invalid` |
| `{"format":1} x` | `Invalid` | `Invalid` |

The fifth and the seventh row hold the same broken member and differ only in the order of the members.

The sentence of F7, step 2, “the rest of the document is not looked at: it may hold anything”, is about a document that passed step 1: its other members may hold any JSON (design review 2, finding 3 (c)). It does not make bytes after the document, or a document that ends in the middle, a document.

The reason given in `notes.md` (“Development, iteration 1”, “What the reviewer should know”, first bullet) does not hold. Acceptance case 27 does not need this behaviour: for `{"format":2,"x":` + 100 000 `[` + 100 000 `]` + `}` the first pass returns `Ok` with the slot at 2, because `serde_json` skips a value read as `IgnoredAny` without recursion (measured: the copy of the reader returns `Ok`, and `IgnoredAny` alone reads the 100 000 brackets). With format 1 the same input fails in the strict read, with “unknown field `x`”, not in the first pass. So the error of the first pass can be returned before the versions are compared, and case 27 still gives `Unsupported`. No acceptance test has an input with a newer format and a failing first pass: cases 12 and 14 use valid JSON.

No test pins the behaviour either way: `a_newer_format_wins_over_the_rest_of_the_document` (line 278) uses valid JSON only. The fix needs unit tests for a newer format with bytes after the document, with a document that ends early and with a member that is not JSON, each `Invalid`; and the two comments and the note in `notes.md` corrected.

### P2

**2. The one unit test that the test cases give the developer is missing.**
`crates/pero-contracts/src/state/run.rs`, test module from line 162; `crates/pero-contracts/src/state/step.rs`, test module from line 264.
`test-cases.md`, case 25, kind U; specification F13, first sentence; the coverage table lists case 25 for F13.

No unit test reads a document with a key twice inside `params`, `vars` or `env`, and no acceptance test does, because the case is of kind U. So “a key that occurs twice keeps the last value” has no test at all. The behaviour itself is right (measured: `params` holds `a` → 2, `vars` holds `X` → `"2"`, `env` holds `X` → `"2"`).

### P3, for the backlog

**3. Bytes that are not UTF-8 inside a skipped string of a newer document give `Unsupported`.**
`crates/pero-contracts/src/state/file.rs`, line 113.
Specification: F8 (“bytes that are not UTF-8” fail step 1) against F7, step 2 (“the rest of the document is not looked at”). Measured: `{"format":2,"x":"<FF>"}`, with the byte FF inside the string, passes the first pass and gives `Unsupported`; the same byte inside a member name fails the first pass. Unlike finding 1, the first pass itself does not see it, and F7 can be read to allow it. Resolve: check the whole input as UTF-8 before the first pass, or name the case in F15.

**4. The errors of three enums name a private type.**
`crates/pero-contracts/src/state/who.rs`, lines 30 and 66; `crates/pero-contracts/src/state/step.rs`, line 99.
`CLAUDE.md`, “Technical decisions”, “Errors”; specification F9. A value of the wrong JSON type gives, for example, `invalid type: string "alice", expected internally tagged enum ActorRepr`. The text reaches the caller as the source of `ReadError::Invalid`; `TriggerRepr` and `NotRunReasonRepr` appear the same way.

**5. Comments on variants that the specification does not give state rules of the life cycle.**
`crates/pero-contracts/src/state/run.rs`, lines 26 and 28; `crates/pero-contracts/src/state/step.rs`, line 25.
Specification: decision S6 (the engine tasks decide the life cycle) and section 5 (“the comments in the code are the meaning of the members”); concept “Rerun from a step”. `RunStatus::Success` says “every step succeeded”, which a rerun with reused steps does not fit; `StepStatus::Failed` says “has no attempt left”, which a step stopped by a cancel need not fit. The comments become the `description` of the published schemas.

**6. Nothing keeps the public enum and its private copy in step.**
`crates/pero-contracts/src/state/who.rs`, lines 28 to 42 and 64 to 86; `crates/pero-contracts/src/state/step.rs`, lines 97 to 111.
Specification: V5; section 8, first note for the developer. `Actor`, `Trigger` and `NotRunReason` are written from the public enum and read through a second list of variants. A variant or a member added to one list and not to the other compiles, and is then written and never read. Only the unit tests of today’s variants would notice.

## Answers for the main session

- **The behaviour the developer flags.** For deep nesting the code does what F7 and case 27 ask, and it would do so without the special handling: the first pass does not fail there. For a tail that is cut off, for bytes after the document and for a member that is not JSON, it contradicts F7 and F8: finding 1.
- **Case 47, `const` or `enum`.** The code produces neither on a root. Every variant of the seven enums has a documentation comment, so `schemars` writes each schema as a root with a `oneOf` list whose entries each have `"type": "string"` and a `const`. That is the second shape of S4, and the strings are the texts of V1, each once. The looser branch of the test is never reached.
- **Floating-point numbers.** No test passes in one build and fails in the other. On this branch no crate turns on a `serde_json` feature, so the full build and `cargo test -p pero-contracts` use the same features (`std`, `alloc`); with `float_roundtrip` forced on, every unit test and every acceptance test still passes. The only fractions in the unit tests are `1.0` and `1.5`, which must be rejected. The exception of F6 is real: `2.2250738585072011e-308` in `params` reads as `2.2250738585072014e-308` without the feature and as `2.225073858507201e-308` with it.
- **Where the task worked.** Outside `tasks/` and `docs/open-questions.md` the branch changes only `crates/pero-contracts/src/state/**`, the acceptance tests of this task, and one line of `crates/pero-contracts/Cargo.toml`: `serde_json = { workspace = true }` moved to `[dependencies]`, after `serde` and before `sha2`, with no feature. `src/lib.rs`, the base files, the root `Cargo.toml`, `Cargo.lock`, `CLAUDE.md` and `tests/acceptance/Cargo.toml` are unchanged. The developer’s two commits touch only the files of `src/state/`, that line and `notes.md`.
- **The design rules that state files carry.** Each of the nine documents has `format` as its first member, of the type `FormatVersion`. Every moment is a `Timestamp` or an `Interval`, and the run id is a `RunId`; no member holds a local time or an offset. Every struct has `deny_unknown_fields`, and the five enums with a tag reject a member next to the tag, also for a variant without members. No member is a place for a secret value: `vars`, `invocation.env` and `detail` are documented as never holding one, as the specification says.
- **Later waves.** No member for measurements, for start and poll steps, for an owner, a lease or a coordinator, and no token variant. The words `token` and `run_after` occur only as inputs that a unit test expects to be rejected.
- **The P3 findings of design review 2.** None is a finding against the code: the code does what the approved specification says in each of those places.

## The cases of kind R

| Case | Result |
| --- | --- |
| 3 | Holds. The 30 names of section 5 are re-exported from `src/state/mod.rs`, the seven submodules are private, `src/lib.rs` is unchanged, and the module uses only `crate::format`, `crate::hash`, `crate::ids` and `crate::time` |
| 52 | Holds. `to_json` maps a failure of `serde_json` to `WriteError::Json` with `KIND` and the cause. Neither function has `unwrap`, `expect` or `panic`; none occurs outside the test modules of the folder |
| 53 | Holds, with finding 5. The comments of section 5 are in the code as documentation comments. No comment and no name gives a file or a folder of the data root. No member belongs to a later wave |
| 55 | Holds |
| 56 | Holds |

## What else was checked and holds

- `to_json` and `from_json` are provided functions of the trait; the nine implementations give `KIND`, `FORMAT` and `format_version` through one macro, with the texts of F1.
- The derives of section 5: the seven plain enums are `Copy` and `Hash`, `ProcessRef` is `Hash` and not `Copy`, `CommandList` and `StepKey` are `Ord`, and the derived order of `StepKey` is the order of K6.
- `StepKey`: the parser follows K3 and K4, also for `on_failure.0000000000`, `on_failure.04294967295` and a digit outside ASCII; the pattern of the schema is the one of S3.
- No panic and no stack overflow in the strict read: 100 000 levels of lists and of objects inside `started_by`, `trigger`, `vars`, `params`, `exit.code`, `not_run.step`, `event.trigger.scheduled_for`, `requests` and an unknown member each give `Invalid`. A valid `RunContext` with 200 000 parameters is read, written and read back equal.
- A member twice is rejected in a struct and next to a tag; `kind` twice is rejected.
- The unit tests use no time, no network and no files.
- No new dependency; the module does no input or output and does not use Tokio.

## Scratch files

All under `target/review-012/` in this worktree, which git ignores: `check.log`, the output of `scripts/check.sh`, and the package `probe/` (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `tests/probe.rs`, `tests/more.rs`). The build output of that package was removed with `cargo clean` inside the folder. Nothing needs `rm`: `cargo clean` at the root of the worktree removes `target/` with the folder.
