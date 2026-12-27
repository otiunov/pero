# 012-contracts-state: test cases

Design pass 1, iteration 2. The statement numbers refer to `spec.md`, section 6; E1 to E9 and C1 to C20 are the examples of its section 7. The case numbers 1 to 56 are those of iteration 1; case 57, in “Values”, is new.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/contracts_state/` from the specification.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.

Every expected value below was checked against a throwaway implementation of the interface.

Conventions for the tests:

- All names come from `pero_contracts::state`; the base types come from the crate root. `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()`, and “version 2” for `FormatVersion::new(2).unwrap()`.
- “The value of E2” is the Rust value that the example describes, built as a struct literal; “the text of E2” is the example as bytes, for E1 to E9 with the one line feed at the end.
- “E2 with …” and “E2 without …” mean: read the text of the example as a `serde_json::Value`, change it as the row says (set a member at the given path, whether the example has it or not, or remove it), write it with `serde_json::to_vec`, and give the bytes to `from_json` of the example’s type. A path such as `requests[0].by` names a member inside. Where a row says “in the text”, the change is made in the text itself, because a `Value` cannot hold it.
- “`Invalid`” means `Err(ReadError::Invalid { kind, .. })` with `kind` equal to the `KIND` of the type, and “`Unsupported`” means `Err(ReadError::Unsupported { kind, source })` with that `kind`. Errors are matched with `matches!`, because `ReadError` has no `PartialEq`.
- “The nine documents” are the nine types of statement F1, each with its own example: E1 `RunContext`, E2 `RunState`, E3 `StepState`, E4 `StepResult`, E5 `ActiveRunMarker`, E6 `LastInterval`, E7 `PausedState`, E8 `AcceptedWorkflow`, E9 `AuditRecord`.
- The tests need no async runtime, no clock and no files.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from `pero_contracts::state`: `StateFile`, `ReadError`, `WriteError`, `Actor`, `Trigger`, `CommandList`, `StepKey`, `StepKeyError`, `RunStatus`, `RunRequestKind`, `RunRequest`, `RunState`, `RunContext`, `ActiveRunMarker`, `StepStatus`, `FailureReason`, `NotRunReason`, `ProcessRef`, `Invocation`, `Attempt`, `StepState`, `Exit`, `StopCause`, `StepResult`, `LastInterval`, `PausedState`, `AcceptedThrough`, `AcceptedWorkflow`, `AuditEvent`, `AuditRecord` | It compiles | Sections 4 and 5 | A |
| 2 | None | Read `KIND` and `FORMAT` of the nine documents; call `format_version()` on the value of each example, and on the value of E5 with `format` set to version 2 | The nine texts of F1; `FormatVersion::V1` nine times; `V1` for every example; a version with `get() == 2` | F1 | A |
| 3 | The local diff between main and the task branch | Read `src/state/mod.rs` and the files next to it | Every public name of section 5 is reachable as `pero_contracts::state::<Name>`; submodules are private; `src/lib.rs` is unchanged and re-exports nothing of `state`; the module uses nothing of `workflow` or `api` | Section 4 | R |

## Writing

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 4 | The values of E1 to E9 | `to_json` of each | `Ok` with exactly the bytes of the example | D2, F2, F3 | A |
| 5 | The values of E1 to E9 and of C1 to C20 | `to_json` of each; look at the bytes as text | Each is valid UTF-8, starts with `{`, a line feed and `  "format": 1,`, ends with `}` and one line feed, holds no carriage return and no tab, and no line ends with a space | F2, F3 | A |
| 6 | The values of C1 to C20 | `serde_json::to_string` of each | Exactly the text of the example | D3, F3, V4 | A |
| 7 | The value of E1, built with `params`, `vars` and `overridden` filled in descending order of the keys; the value of E3, with `env` filled in descending order | `to_json` of each | The bytes of E1 and of E3 | F3 | A |
| 8 | Two values of E1 built separately, and a clone of one | `to_json` of the three | Three equal byte strings | F4 | A |
| 9 | The value of each of the nine examples with `format` set to version 2 | `to_json`; for E5 also print the error and ask for its source | `Err(WriteError::WrongFormat { kind, found: 2, expected: 1 })` with `kind` equal to `KIND`; the text `the active run marker has format version 2, and this version of Pero writes 1`; the source is `None` | F5, F14 | A |
| 10 | The values of E1 to E9 and of C1 to C20 | `from_json(&v.to_json())`; compare `serde_json::from_slice::<serde_json::Value>(&v.to_json())` with `serde_json::to_value(&v)` | A value equal to `v`; the two JSON values are equal | F6 | A |

## Reading: the order of the checks

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 11 | The texts of E1 to E9 and of C1 to C20 | `from_json` of each | `Ok` with the value of the example | D2, D3 | A |
| 12 | For each of the nine documents | `from_json` of `{"format":2}`; of the example with `format` set to 2; of the example with `format` set to 4294967295; of `{"format":3,"x":[1,{"y":null}]}` | `Unsupported` with `source` equal to `FormatVersionError::Unsupported { found, newest: 1 }` and `found` 2, 2, 4294967295 and 3. For `ActiveRunMarker` and `{"format":2}`: the error prints as `the active run marker has a format that this version of Pero does not read`, and `std::error::Error::source` gives an error that prints as `format version 2 is newer than this version of Pero reads (up to 1)` | F7, F14 | A |
| 13 | For each of the nine documents | `from_json` of: no bytes; `{`; `[]`; `[2]`; `"x"`; `5`; `true`; `null`; `{}`; the example without `format`; the example with `format` set to `0`, `-1`, `4294967296`, `1.0`, `"1"` and `null`; the three bytes `FF FE 00`; the bytes `EF BB BF` followed by the text of the example; the text of the example followed by ` x`; the text of the example twice | `Invalid` every time, and `std::error::Error::source` of the error is `Some`. For `ActiveRunMarker` and `{}` the error prints as `the active run marker is not valid` | F7, F8, F14 | A |
| 14 | `ActiveRunMarker` | `from_json` of `[1,"team","portal-export","2026-12-10T03-00-02Z_k7f2"]`; of `{"format":0,"x":1}`; of `{"format":2,"x":1}`; of E5 with the member `extra` set to 1; of that with `format` set to 2 | `Invalid`; `Invalid`; `Unsupported`; `Invalid`; `Unsupported` | F7, F8 | A |
| 15 | The text of E5, of E2 and of E1 | `from_json` of: E5 with the members in the order `run_id`, `workflow`, `space`, `format`, as text; the text of E5 with every line feed replaced by a carriage return and a line feed; the text of E5 with two line feeds and three spaces before it; E2 with `started_at` set to `"2026-12-10T03:00:02.417Z"`, `ended_at` to `"2026-12-10T03:07:11Z"` and `requests[0].at` to `"2026-12-10T03:06:10Z"`; the text `{"vars":{},"overridden":[],"params":{},"run_attempt":1,"interval":{"end":"2026-12-10T03:00:00Z","start":"2026-12-09T03:00:00Z"},"started_at":"2026-12-10T03:00:02.417Z","started_by":{"name":"alice","kind":"user"},"trigger":{"kind":"manual"},"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","workflow_version":7,"workflow":"portal-export","space":"team","run_id":"2026-12-10T03-00-02Z_k7f2","format":1}` | The value of E5 three times; the value of E2; the value of C3 | F11 | A |

## Reading: strictness

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 16 | For each of the nine documents | The example with a new member `extra` set to 1 | `Invalid` | F9 | A |
| 17 | The examples named in the action | E2 with `requests[0].why` set to `"x"`; E2 with `requests[0].by.uid` set to 1; E7 with `changed_by` set to `{"kind":"daemon","name":"x"}`; E1 with `started_by.name` set to `"x"`; E1 with `trigger.note` set to `"x"`; C3 with `trigger` set to `{"kind":"manual","scheduled_for":"2026-12-10T03:00:00Z"}`; E1 with `interval.x` set to 1; E3 with `invocation.user` set to `"x"`; E3 with `attempts[0].x` set to 1; E3 with `attempts[0].process.x` set to 1; C5 with `not_run.x` set to 1; C6 with `not_run` set to `{"kind":"cancelled","step":"fetch"}`; E4 with `exit` set to `{"kind":"signaled","signal":15,"code":1}`; E9 with `event.x` set to 1; C16 with `event.trigger.x` set to 1; C18 with `event.through` set to `"apply"` | `Invalid` every time | F9, V5 | A |
| 18 | For each of the nine documents, and the examples named in the action | The example without one required member of D1, for every required member but `format`. Then, each as its own input: E2 without `requests[0].kind`, without `requests[0].by`, without `requests[0].at`, without `requests[0].by.name`, without `requests[0].by.kind`; E1 without `trigger.scheduled_for`, without `interval.start`, without `interval.end`; C2 without `trigger.based_on`, without `trigger.from_step`; E3 without `invocation.command`, `invocation.workdir`, `invocation.machine`, `attempts[0].number`, `attempts[0].started_at`, `attempts[0].process.pid`, `attempts[0].process.start`; C5 without `not_run.step`; E4 without `exit.signal`; C10 without `exit.code`; C11 without `exit.error`; E9 without `event.version`, `event.hash`, `event.through`; C16 without `event.run_id`, `event.trigger`; C18 without `event.version` | `Invalid` every time | F9, D1 | A |
| 19 | The examples named in the action | Once with the member removed and once with it set to `null`: E2 `ended_at`; E3 `retry_at`, `invocation`, `attempts[0].ended_at`, `attempts[0].exit_code`, `attempts[0].reason`, `attempts[0].process`; E4 `stop`; E8 `source_root`, `source_file`; C5 `not_run`; C7 `reused_from`; C8 `attempts[0].detail`; C20 `attempts[0].signal`. Then E3 with `attempts[0].signal`, `attempts[0].detail`, `not_run` and `reused_from` set to `null` | `Ok` every time; the member is `None` and every other member is that of the example. The last input gives the value of E3 | F10, D1 | A |
| 20 | E2, E3 and E1 | Once with the member removed and once with it set to `null`: E2 `requests`; E3 `attempts`, `invocation.env`; E1 `params`, `overridden`, `vars` | `Invalid` every time | F9 | A |
| 21 | The examples named in the action | E7 with `paused` set to `"yes"`, to `1`, to `null`; E1 with `workflow_version` set to `"7"`, `vars` to `{"X":1}`, `overridden` to `"a"`, `overridden` to `[1]`, `params` to `[]`, `started_by` to `"alice"`, `trigger` to `"manual"`, `interval` to `"2026-12-09"`; E2 with `status` set to `5`, `requests` to `{}`; E3 with `step` set to `5`, `attempts` to `{}`, `invocation.command` to `1`, `attempts[0].process.start` to `8412345`, `attempts[0].process.start` to `null`, `attempts[0].process.pid` to `"4242"`; E4 with `exit` set to `0`, `stop` to `true`; E8 with `source_root` set to `1` | `Invalid` every time | F9, V6, V7 | A |
| 22 | None | Read `ProcessRef` from `{"pid":0,"start":"x"}` and from `{"pid":4294967295,"start":"x"}`, and write the second back; read it from the same text with `pid` as `4294967296`, `-1`, `1.5`, `"1"`. Read `Exit` from `{"kind":"exited","code":N}` with N as `-2147483648`, `2147483647`, `2147483648`, `-2147483649`, `1.5`, `"0"`. `from_json` of E8 with `version` set to `0`, `4294967295`, `-1`, `4294967296`, `1.0`, `"7"`; of E1 with `run_attempt` set to `0`; of E3 with `attempts[0].number` set to `0`, with `attempts[0].exit_code` set to `-1`, with `attempts[0].signal` set to `2147483648` | Two values, with `pid` 0 and 4294967295, and the same text written back; four errors. Two values and four errors. `Ok` with version 0, `Ok` with version 4294967295, then `Invalid` four times; `Ok`; `Ok`; `Ok` with `Some(-1)`; `Invalid` | V6, F9 | A |
| 23 | The examples named in the action | E5 with `run_id` set to `"2026-12-10T03:00:02Z_k7f2"`; E5 with `space` set to `"Team"`; E5 with `workflow` set to `""`; E8 with `hash` set to `"abc"`; E7 with `changed_at` set to `"2026-12-10T09:30:00+00:00"`; E6 with `interval.start` and `interval.end` swapped; E3 with `step` set to `"on_failure.x"`; E3 with `step` set to `"Fetch"`; C2 with `trigger.from_step` set to `"on_failure.0"`; C7 with `reused_from` set to `"x"`; E3 with `retry_at` set to `"tomorrow"` | `Invalid` every time, and the text of the error’s source contains, in this order of inputs: `run id "2026-12-10T03:00:02Z_k7f2" is malformed`; `the space name "Team" has the character 'T' at position 0`; `the workflow name is empty`; `content hash "abc" is malformed`; `timestamp "2026-12-10T09:30:00+00:00" is malformed`; `interval ends at 2026-12-09T03:00:00.000Z, before it starts at 2026-12-10T03:00:00.000Z`; `step key "on_failure.x" is malformed`; `the step id "Fetch" has the character 'F' at position 0`; `the step id "on_failure.0" has the character '.' at position 10`; `run id "x" is malformed`; `timestamp "tomorrow" is malformed` | F9 | A |
| 24 | None | `ActiveRunMarker::from_json` of `{"format":1,"space":"team","space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}`; `PausedState::from_json` of C13 with, in the text, `"name":"alice"` replaced by `"name":"alice","name":"bob"` | `Invalid` twice | F9 | A |
| 25 | None | `RunContext::from_json` of C3 with, in the text, `"params":{}` replaced by `"params":{"a":1,"a":2}` and `"vars":{}` by `"vars":{"X":"1","X":"2"}` | `Ok`; `params` holds `a` → 2 and `vars` holds `X` → `"2"` | F13 | U |
| 26 | C3 with `params` set to `{"s":"eu","i":250,"neg":-3,"f":0.5,"b":true,"n":null,"l":[1,"a",null],"o":{"k":{"a":[true],"z":1}}}` | `from_json`; look at `params`; `to_json` of the result and `from_json` again; `serde_json::to_value` of the result | `Ok`; eight entries, `n` is `serde_json::Value::Null`, `i` is 250, `f` is 0.5; an equal value after the second read; `["params"]` of the JSON value equals the JSON that was set | F12, F6 | A |
| 27 | None | `RunContext::from_json` of C3 with `"params":{}` replaced, in the text, by `"params":{"a":` + 100 000 times `[` + 100 000 times `]` + `}`; `ActiveRunMarker::from_json` of `{"format":2,"x":` + the same brackets + `}`; of `{"format":1,"x":` + the same brackets + `}`; `RunContext::from_json` of C3 with, in the text, `"params":{}` replaced by `"params":{"a":1e400}` | `Invalid`; `Unsupported`; `Invalid`; `Invalid`. No call overflows the stack | F13, F7, P1 | A |
| 28 | The value of C1 with the status `Success`; the value of C4 with `not_run` set to `Cancelled`, `reused_from` to the run of the example and `retry_at` to `ts("2026-12-10T03:01:05Z")`; the value of C9 with `attempts[0].exit_code` set to 0 and `attempts[0].signal` to 9; the value of C14 with `version` 0 | `to_json` of each, then `from_json`; `serde_json::to_string` of the third | `Ok` and an equal value, four times; the text of the third contains `"exit_code":0,"signal":9,"process"` | D4, F3 | A |

## Values

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | Every variant of the seven enums of V1 | `serde_json::to_string`, `as_str()` and `to_string()`; read the written text back | The text of V1, in quotes for the first; the same variant | V1 | A |
| 30 | None | Read `RunStatus` from `"Queued"`, `"QUEUED"`, `"needs attention"`, `"needs-attention"`, `"done"`, `""`, `5`, `true`, `null`, `["queued"]`. Read each of the other six enums from its first text with an upper-case first letter and from `"x"`. Read `"timeout"` as `FailureReason`, as `StopCause` and as `RunStatus` | Ten errors; twelve errors; `FailureReason::Timeout`, `StopCause::Timeout`, an error | V2 | A |
| 31 | None | `is_finished()` of the six run statuses | `false` for `Queued`, `Running`, `NeedsAttention`; `true` for `Success`, `Failed`, `Cancelled` | V3 | A |
| 32 | The thirteen values of the table in V4 | `serde_json::to_string` of each; read the text back | The text of the table; an equal value | V4 | A |
| 33 | None | Read `Actor` from `{"name":"alice","kind":"user"}`; then from `{"kind":"token","name":"x"}`, `{"kind":"Daemon"}`, `{"kind":5}`, `{"kind":null}`, `{"name":"alice"}`, `{}`, `{"kind":"user"}`, `{"kind":"user","name":5}`, `{"kind":"user","name":null}`, `{"kind":"user","name":"alice","uid":1}`, `{"kind":"daemon","name":"x"}`, `"daemon"`, `5`, `null`. Read `Trigger` from `{"from_step":"transform","kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12"}`; then from `{"kind":"manual","scheduled_for":"2026-12-10T03:00:00Z"}`, `{"kind":"schedule"}`, `{"kind":"schedule","scheduled_for":"x"}`, `{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12"}`, `{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"on_failure.0"}`, `{"kind":"run_after"}`. Read `NotRunReason` from `{"kind":"cancelled","step":"a"}`, `{"kind":"step_failed"}`, `{"kind":"skipped"}`. Read `Exit` from `{"kind":"exited","code":0,"signal":9}`, `{"kind":"exited"}`, `{"kind":"exited","code":"0"}`, `{"kind":"killed","signal":9}`. Read `AuditEvent` from `{"kind":"workflow_deleted","version":3,"through":"apply"}`, `{"kind":"workflow_paused"}`, `{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2"}` | `Actor::User` with the name `alice`, then fourteen errors. The `Trigger::Rerun` of V4, then six errors. Three errors. Four errors. Three errors | V5 | A |
| 57 | None | Read `ProcessRef` from `{"pid":4242,"start":S}` with S as each of these six strings: `"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"`; `"macos:1796872320123456"`; `"8412345"`; `""`; `" Boot 7, tick 42: é "`, which has a space at each end; and 1000 times `a` in quotes. Write each value back with `serde_json::to_string`. Then read it with S as `8412345`, `0`, `1.5`, `true`, `null`, `["linux"]` and `{"boot":"x"}`, and read it from `{"pid":4242}`. Then set `attempts[0].process` of the value of E3 to a `ProcessRef` with `pid` 1 and the fifth string as `start`: `to_json`, then `from_json` | Six values with `pid` 4242 and `start` equal to the text between the quotes, with nothing trimmed and nothing changed; each written back is the text it was read from. Eight errors. The bytes hold the line `        "start": " Boot 7, tick 42: é "` (eight spaces before the name), and reading them gives an equal value | V7, F6, F9 | A |

## Step key

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | None | Parse as `StepKey`: `fetch`, `a`, `0`, `on_failure`, `always`, `notify_failed`, and 64 times `a` | Each is `Ok(StepKey::Step(id))` with `id.as_str()` equal to the input; `to_string()` gives the input; `as_step()` is `Some` | K1, K2, K3, K5 | A |
| 35 | None | Parse `on_success.0`, `on_failure.0`, `always.7`, `notify_failed.1`, `notify_recovered.12`, `on_failure.1000000000`, `always.4294967295` | `Ok(StepKey::Entry { list, index })` with `OnSuccess` 0, `OnFailure` 0, `Always` 7, `NotifyFailed` 1, `NotifyRecovered` 12, `OnFailure` 1000000000, `Always` 4294967295; `to_string()` gives the input; `as_step()` is `None` | K1, K2, K4, K5 | A |
| 36 | None | Parse the empty string; `Fetch`; 65 times `a`; `a b`; `-a` | `Err(StepKeyError::Step(e))` with `e` equal to `NameError::Empty { what: "step id" }`; `InvalidCharacter { what: "step id", value: "Fetch", character: 'F', position: 0 }`; `TooLong { what: "step id", value }` with the input; `InvalidCharacter` with `' '` at 1; `InvalidCharacter` with `'-'` at 0 | K3 | A |
| 37 | None | Parse `on_failure.`, `on_failure.01`, `on_failure.00`, `on_failure.4294967296`, `always.9999999999`, `always.0000000001`, `on_failure.-1`, `on_failure.+1`, `on_failure.x`, `on_failure.1.2`, `on_failure. 1`, `on_failure.0` with a space at the end, `fetch.0`, `.0`, `a.b`, `ON_FAILURE.0`, `notify.failed.0`, `on_failure.１` with a full-width digit | Each is `Err(StepKeyError::Malformed { value })` with `value` equal to the input | K4 | A |
| 38 | None | Print the errors of `Fetch` and of `on_failure.x` | `the step id "Fetch" has the character 'F' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit` and `step key "on_failure.x" is malformed: expected a step id, or one of on_success, on_failure, always, notify_failed and notify_recovered followed by a dot and a position, such as on_failure.0` | K8 | A |
| 39 | `id = StepId::new("fetch")` | Compare `StepKey::from(id.clone())` with `StepKey::Step(id)` and with the parsed `fetch`; put the three into a `HashSet`; for every key of cases 34 and 35, parse its `to_string()` | Equal; the set has one element; each parse gives an equal key | K5 | A |
| 40 | The keys `notify_recovered.0`, `on_failure.10`, `on_failure.2`, `zeta`, `always.0`, `alpha`, `on_success.1`, `notify_failed.0`, `always`, `on_failure` | Sort them | `alpha`, `always`, `on_failure`, `zeta`, `on_success.1`, `on_failure.2`, `on_failure.10`, `always.0`, `notify_failed.0`, `notify_recovered.0` | K6 | A |
| 41 | None | `serde_json::to_string` of the keys `fetch` and `on_failure.0`; read `"fetch"` and `"on_failure.0"`; read `"Fetch"`, `"on_failure.x"`, `5`, `true`, `null`, `["fetch"]`, `{"fetch":1}` | `"fetch"` and `"on_failure.0"` with the quotes; the two keys; seven errors, the first with a message that contains the first text of case 38 and the second with one that contains the second | K7 | A |
| 42 | A `BTreeMap<StepKey, u8>` with the ten keys of case 40, in the sorted order, mapped to 0 to 9 | `serde_json::to_string`; read it back; read `{"Fetch":1}` and `{"on_failure.01":1}` as such a map | `{"alpha":0,"always":1,"on_failure":2,"zeta":3,"on_success.1":4,"on_failure.2":5,"on_failure.10":6,"always.0":7,"notify_failed.0":8,"notify_recovered.0":9}`; an equal map; two errors | K7 | A |
| 43 | The inputs: one NUL character; 10 000 times `a`; `é.0`; `on_failure.é`; `on_failure.` followed by 10 000 times `9`; `....`; `on_failure.0.`; `.on_failure.0`; `always.`; `𝟙.𝟘` | Parse each as `StepKey` | Every call returns; every result is `Err` | P1, K3, K4 | A |

## Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | None | `schemars::schema_for!` of each of the nine documents, as a JSON value | `type` is `object`; `additionalProperties` is `false`; `required`, as a set, is the required members of D1; the names in `properties`, as a set, are the required and the optional members of D1; `properties.format` has `type` `integer`, `minimum` 1 and `maximum` 4294967295 | S2 | A |
| 45 | None | `schemars::schema_for!` of `RunRequest`, `Invocation`, `Attempt`, `ProcessRef` | `type` is `object`; `additionalProperties` is `false`; `required` and the names in `properties` are those of D1. `properties.start` of the schema of `ProcessRef` has `type` `string` and none of the members `pattern`, `minLength` and `maxLength` | S2 | A |
| 46 | None | `schemars::schema_for!(StepKey)`; `properties.step` of `schemars::schema_for!(StepState)` and of `schemars::schema_for!(StepResult)` | Each has `type` `string` and `pattern` equal to the regular expression of S3 | S3 | A |
| 47 | None | `schemars::schema_for!` of the seven enums of V1. For each, collect the strings it names: when the root has a `oneOf` list, the strings of `enum` and of `const` of every entry; otherwise the strings of `enum` of the root | The root, or every entry of `oneOf`, has `type` `string` and an `enum` or a `const`. Sorted, the collected strings are the texts of V1, sorted, with none twice | S4 | A |
| 48 | None | `schemars::schema_for!` of `Actor`, `Trigger`, `NotRunReason`, `Exit`, `AuditEvent` | `oneOf` has 2, 3, 2, 3 and 3 entries. Each entry has `type` `object` and `additionalProperties` `false`. `properties.kind.const` of the entries, in order: `daemon`, `user`; `schedule`, `manual`, `rerun`; `step_failed`, `cancelled`; `exited`, `signaled`, `not_started`; `run_started`, `workflow_accepted`, `workflow_deleted`. `required` of an entry, as a set, is `kind` and the members of the variant | S4 | A |
| 49 | None | A generic function with the bound `T: schemars::JsonSchema`, applied to every struct and enum of section 5 except the three error enums | It compiles | S1 | A |

## General

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | For each of the nine documents | `from_json` of: one NUL byte; `}`; `[`; `"`; `nul`; `{"format":`; `{"format":1`; `{"format":1,`; 10 000 times `{`; 100 000 times `[`; and every prefix of the text of the example that is shorter than the text without its final line feed | Every call returns; every result is `Err` | P1, F8 | A |
| 51 | None | Generic functions with the bounds `T: std::fmt::Debug + Clone + PartialEq + Eq + Send + Sync`, applied to every struct and enum of section 5 except the error enums, and `E: std::error::Error + Send + Sync + 'static`, applied to `ReadError`, `WriteError` and `StepKeyError`; a function with the bound `T: Copy + std::hash::Hash`, applied to the seven enums of V1; a function with the bound `T: std::hash::Hash`, applied to `ProcessRef`; a function with the bound `T: Ord + std::hash::Hash`, applied to `StepKey` and `CommandList` | It compiles | P2, section 5 | A |
| 52 | The local diff between main and the task branch | Read the two provided functions of `StateFile` | `to_json` maps a failure of `serde_json` to `WriteError::Json` with the `KIND` and the cause; no value of the nine types reaches it, so it has no test. Neither function uses `unwrap`, `expect` or `panic` | Section 5.1, P1 | R |
| 53 | The local diff between main and the task branch | Read the documentation comments of the types | They say what section 5 says about each member. No comment and no name gives a file name or a folder of the data root. No member belongs to a later wave: no measurement, owner, lease, token, poll or archive member | Sections 1, 5 and 10 | R |

## Workspace

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 54 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | W2 | C |
| 55 | The local diff between main and the task branch | Read the diff of `crates/pero-contracts/Cargo.toml` and of `Cargo.lock` | The line `serde_json = { workspace = true }` moved from `[dev-dependencies]` to `[dependencies]`, after `serde` and before `sha2`; nothing else changed in the manifest; `Cargo.lock` is unchanged | W1, section 3, section 8 | R |
| 56 | The same | `git diff --stat main...HEAD` | Outside `tasks/` and `docs/open-questions.md`, only files under `crates/pero-contracts/src/state/`, the manifest of case 55 and files under `tests/acceptance/tests/contracts_state/` changed | W3, section 9 | R |

## Coverage

| Statements | Cases |
| --- | --- |
| F1 | 2 |
| F2, F3, F4 | 4 to 8 |
| F5 | 9 |
| F6 | 10, 26, 57 |
| F7, F8 | 12, 13, 14, 27, 50 |
| F9 | 16 to 18, 20 to 24, 57 |
| F10 | 19 |
| F11 | 15 |
| F12, F13 | 25, 26, 27 |
| F14 | 9, 12, 13 |
| F15 | None: it says what no test relies on |
| V1 to V6 | 21, 22, 29 to 33 |
| V7 | 21, 57 |
| K1 to K8 | 34 to 43 |
| D1 to D4 | 4, 6, 11, 18, 19, 28, 44, 45 |
| S1 to S4 | 44 to 49 |
| S5 | None: it says what no test checks |
| P1, P2 | 27, 43, 50, 51, 52 |
| W1 to W3 | 54 to 56 |
| Sections 4, 5, 9 | 1, 3, 53, 56 |
