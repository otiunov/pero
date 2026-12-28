# 013-contracts-api: test cases

Design pass 1, iteration 2. No case was added or removed and no number changed; cases 6, 7, 11, 58, 59, 63, 80, 83 and 93 changed with their statements, as `notes.md` lists under “Design, iteration 2”. The statement numbers refer to `spec.md`, section 6; `Ex1` to `Ex12` and the inputs `CTX`, `ST`, `SF`, `SL`, `SA`, `SH` and `WF` are those of its section 8.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/contracts_api/` from the specification.
- **U**: unit test next to the code, in `crates/pero-contracts/src/api/`, **written by the developer**. There is one: case 88, in the section “Unit tests” below. Case 89 checks that it exists and passes in the build that it is about.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.

Every expected value below was checked against a throwaway implementation of the interface.

The rules of section 7 of the specification (S1 to S6, B1 to B20) have no case here: no function of the module can check them. The coverage table names the tasks that owe their tests.

Conventions for the tests:

- All names come from `pero_contracts::api`, unless a case says otherwise. The state types come from `pero_contracts::state`, `Workflow`, `ParamName` and `ParamValue` from `pero_contracts::workflow`, the log types from `pero_contracts::step_log`, and the base types from the crate root.
- A text in double quotes is a Rust string literal and `b"…"` a Rust byte string literal, with their escapes. “600 × `é`” is the character repeated that many times.
- `ctx()`, `st()`, `sf()`, `sl()`, `sa()`, `sh()` and `wf()` read the inputs of section 8 with `serde_json::from_str`. `summary()` is `RunSummary::new(&st(), &ctx())`, and `detail()` is `RunDetail::new(&st(), &ctx(), &wf(), vec![sh(), sa(), sl(), sf()])`.
- `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()`, `rid("…")` for the same with `RunId`, and `pos(n)` for `LogPosition::new(n)`. `T` is `ts("2026-12-10T03:00:03.120Z")`.
- `line(text)` stands for `LogEntry::Line(LogLine { at: T, stream: LogStream::Out, continued: false, text: text.to_string() })`, and `gap(bytes, lines)` for `LogEntry::Gap(LogGap { at: T, bytes, lines })`. So `line("")` takes 30 bytes in a log and `line` of 20 letters 50.
- `decode::<C>(text)` stands for `decode_request::<C>(text.as_bytes())`. “Fails with `code`” means `Err(error)` with `error.code` equal to that code and `error.status()` equal to its status. The message is compared only where a case gives a text; “starts with the request prefix” means the text `the request of <NAME> is not valid: ` of that command.
- “`Ex6` with `member` set to …” and “`Ex6` without `member`” mean: read the text of the example as a `serde_json::Value`, set or remove the member, and write it with `serde_json::to_string`. Where a row says “in the text”, the change is made in the text itself, because a `Value` cannot hold it.
- “Valid against the schema of `C`” means: `jsonschema::validator_for` of the schema that `schemars::schema_for!(C)` gives accepts the `serde_json::Value`.
- `block_on(future)` polls the future once with a `std::task::Context` made from `std::task::Waker::noop()` and returns the value; the test fails when the future is not ready. No test needs an async runtime, a clock or a file, except cases 90 and 91, which read two files of the repository.
- `Probe` is a command that the tests define, to show that the functions are generic. Its request has the members `space: Option<SpaceName>` and `n: u32` and rejects unknown members; `NAME` is `probe`, `READ_ONLY` is true, `LEVEL` is `AccessLevel::Administrator`; `space()` returns its `space`; `validate` returns `Err(ApiError::new(ErrorCode::BadRequest, "seven"))` when `n` is 7. Its `Response` is `ProbeAnswer { fail: bool }`, which rejects unknown members and whose `Serialize` returns an error when `fail` is true. `Plain` is a second command of the tests, with no members, the name `plain` and no `validate` of its own.
- `Stub` is a backend that the tests define. It implements `Handle<C>` for the seven run requests, keeps the names of the commands it was called with in an `Rc<RefCell<Vec<String>>>`, and answers `run_start`, `run_rerun`, `run_resume` and `run_cancel` with `Ok(RunResponse { run: summary() })`, `run_list` with `Ok` of the first value of `Ex8`, `run_show` with `Ok(detail())`, and `run_log` with `Err(ApiError::new(ErrorCode::NotFound, "no log"))`.
- `serve` is the function of section 5.6 of the specification, written in the test.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from `pero_contracts::api`: `API_PREFIX`, `API_METHOD`, `STATUS_OK`, `MAX_REQUEST_BYTES`, `MAX_MESSAGE_CHARS`, `Command`, `CommandInfo`, `COMMANDS`, `command`, `command_path`, `route`, `ErrorCode`, `ApiError`, `ErrorBody`, `decode_request`, `encode_response`, `encode_error`, `decode_response`, `ResponseError`, `Caller`, `AccessLevel`, `Handle`, `RunBackend`, `RunRef`, `RunSummary`, `StepView`, `RunDetail`, `RunStartRequest`, `RunRerunRequest`, `RunResumeRequest`, `RunCancelRequest`, `RunResponse`, `DEFAULT_RUN_LIST_LIMIT`, `MAX_RUN_LIST_LIMIT`, `RunListRequest`, `RunListResponse`, `RunShowRequest`, `DEFAULT_LOG_LIMIT`, `MAX_LOG_LIMIT`, `DEFAULT_LOG_BYTES`, `MAX_LOG_BYTES`, `RunLogRequest`, `LogItem`, `RunLogResponse`, `log_entry_bytes`, `LogBudget`; and reads the constants | It compiles. `API_PREFIX == "/v1/"`, `API_METHOD == "POST"`, `STATUS_OK == 200`, `MAX_REQUEST_BYTES == 1048576`, `MAX_MESSAGE_CHARS == 512`; the run list limits are 50 and 500; the log limits are 200, 1000, 262144 and 1048576 | P1, Q6, L1, section 5 | A |
| 2 | The local diff between main and the task branch | Read `src/api/mod.rs` and the files next to it | Every public name of section 5 is reachable as `pero_contracts::api::<Name>`; submodules are private; the crate root re-exports nothing of `api`; `src/lib.rs` is unchanged | Section 4 | R |

## The protocol

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | None | `command_path("run_start")`, `command_path("")`, `command_path("a b/ü")` | `"/v1/run_start"`, `"/v1/"`, `"/v1/a b/ü"` | P2 | A |
| 4 | The seven names of the table of section 5.2 | For each name: `route("POST", &command_path(name))` | `Ok(info)` with `info.name` equal to the name | P3 | A |
| 5 | The targets `"/v1/nope"`, `"/v1/run_start/"`, `"/v1/run_start?x=1"`, `"/v1/RUN_START"`, `"/v1//run_start"`, `"v1/run_start"`, `"/v2/run_start"`, `"/run_start"`, `"/v1/"`, `"/v1"`, `"/"`, `""`, `"/v1/run%5Fstart"`, `" /v1/run_start"`, `"/v1/run_start "` | For each target: `route("POST", target)` and `route("GET", target)` | Both fail with `ErrorCode::UnknownCommand`, status 404. For `"/v1/nope"` the message is `no command has the path "/v1/nope"`, and for `""` it is `no command has the path ""` | P4 | A |
| 6 | The target `/v1/` followed by 200 × `é`; the target `"/v1/a\nb"`; the target `/v1/` followed by 200 × the character U+10FFFF, `"\u{10ffff}"` as a Rust literal | `route("POST", target)` | All three fail with `UnknownCommand`. The first message is `no command has the path "/v1/`, 60 × `é` and `"`: the first 64 characters of the target. The second message is `no command has the path "/v1/a\nb"` with the two characters `\` and `n` in it, as `{:?}` writes a line feed. The third message is cut by `ApiError::new`: it has exactly 512 characters, the first 512 of a text of 630 characters, which is `no command has the path "/v1/`, 60 times the ten characters `\u{10ffff}` and `"`. So it starts with `no command has the path "/v1/\u{10ffff}`, holds the ten characters 48 times and ends with the three characters `\u{` | P4, E3 | A |
| 7 | The methods `"GET"`, `"PUT"`, `"HEAD"`, `"post"`, `"Post"`, `"POST "`, `""`, 40 × `X`, and 40 × the character U+10FFFF | For each method: `route(method, "/v1/run_show")` | Each fails with `ErrorCode::MethodNotAllowed`, status 405. For `"GET"` the message is `the command run_show is called with POST, not with "GET"`; for `""` it ends with `not with ""`; for 40 × `X` it ends with `not with "` followed by 16 × `X` and `"`. For 40 × U+10FFFF the message is not cut: it has 213 characters and ends with `not with "`, 16 times the ten characters `\u{10ffff}` and `"` | P5 | A |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 8 | The seven request types | Read `NAME`, `READ_ONLY` and `LEVEL` of each. A generic function with the bound `C: Command<Response = R>` is called with each pair of a request type and its answer type | The values of the table of section 5.2: the names `run_start`, `run_rerun`, `run_resume`, `run_cancel`, `run_list`, `run_show`, `run_log`; the first four are not read-only and need `AccessLevel::Member`; the last three are read-only and need `AccessLevel::Reader`. The calls compile with `RunResponse` for the first four and `RunListResponse`, `RunDetail` and `RunLogResponse` for the others | C1 | A |
| 9 | The requests of `Ex3`, `Ex5`, the three of `Ex6`, both of `Ex7` and both of `Ex9` | `space()` of each | `Some` of the space `team` for all but the default `RunListRequest`, which gives `None` | C2 | A |
| 10 | The seven request types, `Probe` and `Plain` | For each type `C`: `CommandInfo::of::<C>()`, in a `const` item for `RunShowRequest` and for `Probe`; call the two schema functions | `name`, `read_only` and `level` equal the three constants of `C`. `(info.request_schema)()` equals `schemars::schema_for!(C)` and `(info.response_schema)()` equals `schemars::schema_for!(C::Response)`, compared after `serde_json::to_value`. For `Probe`: `probe`, true, `Administrator` | C3 | A |
| 11 | `COMMANDS` | Take the first seven entries | They have the names of case 8, in that order. Each equals `CommandInfo::of` of its request type in `name`, `read_only`, `level` and in what the two schema functions return. The test does not look at the entries after the seventh, neither at their number nor at their names | C4 | A |
| 12 | `COMMANDS`, whatever its length | For every entry: check the name; look for another entry with the same name; `command(info.name)`; `route("POST", &command_path(info.name))` | Every name has 1 to 64 characters from `a` to `z`, `0` to `9` and `_` and starts with a letter. No name occurs twice. Both functions return an entry with that name, with the same `read_only` and `level` as the entry of the table | C5 | A |
| 13 | The texts `""`, `"run"`, `"RUN_START"`, `"run_start "`, `" run_start"`, `"/v1/run_start"`, `"probe"` | `command(text)` | `None` for each | C6 | A |
| 14 | The requests of `Ex3`, `Ex4`, `Ex5` and the three of `Ex6`; a `Plain` | `validate()` of each | `Ok(())` for each | C7 | A |

## Errors

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | `ErrorCode::ALL` | For each code: `as_str()`, `to_string()`, writing it, `status()` | `ALL` has eleven codes, in this order with these texts and statuses: `bad_request` 400, `unauthenticated` 401, `forbidden` 403, `not_found` 404, `unknown_command` 404, `method_not_allowed` 405, `conflict` 409, `too_large` 413, `invalid` 422, `internal` 500, `unavailable` 503. `as_str` and `Display` give the text, and writing gives the text in double quotes | E1 | A |
| 16 | The JSON texts of the eleven codes; the texts `"NotFound"`, `"NOT_FOUND"`, `"not-found"`, `"notfound"`, `""`, `404`, `true`, `null`, `["not_found"]` | Read each as an `ErrorCode` | The eleven read as their codes. Every other text is rejected | E2 | A |
| 17 | Messages of 0, 1, 512, 513 and 600 × `é`; the message `the run x is finished` | `ApiError::new(ErrorCode::Conflict, message)` for each; then `status()`, `to_string()` and `std::error::Error::source()` | The code is `Conflict` and `status()` is 409. The messages of 0, 1 and 512 characters are kept. For 513 and 600 the message is 512 × `é`, which is 1024 bytes. `to_string()` of the last error is `the run x is finished`, and `source()` is `None` | E3 | A |
| 18 | The value of `Ex11`: `ErrorBody { error: ApiError::new(ErrorCode::NotFound, "the workflow portal-export does not exist in the space team") }` | Write it; read the text back; read changed copies of the text: with a member `details` in `error`; with a member `x` next to `error`; without `code`; without `message`; with `"message": 5`; with `"code": "nope"`; with `"error": null`; the texts `[]` and `null` | Writing gives exactly the text of `Ex11`, and reading it gives an equal value. Writing the `ApiError` alone gives `{"code":"not_found","message":"the workflow portal-export does not exist in the space team"}`. Every changed copy is rejected | E4 | A |
| 19 | The text `{"code":"invalid","message":"…"}` with a message of 600 × `a`; the same with an empty message; the struct `ApiError { code: ErrorCode::Invalid, message: … }` built from its fields with 600 × `a` | Read the two texts; write the struct | Reading keeps all 600 characters, and the empty message. The struct is written with all 600 characters | E5 | A |

## Reading a request

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | A body of 1 048 577 spaces | `decode_request::<RunStartRequest>(&body)` and the same for `RunListRequest` | Both fail with `ErrorCode::TooLarge`, status 413. The messages are `the request of run_start has 1048577 bytes, more than the 1048576 that a request may have` and the same with `run_list` | R2 | A |
| 21 | A body of 1 048 574 spaces followed by `{}`, which is 1 048 576 bytes | `decode_request::<RunListRequest>(&body)` | `Ok(RunListRequest::default())` | R2 | A |
| 22 | The body `b""` | `decode_request` for `RunListRequest`, for `RunStartRequest` and for `Plain` | `Ok(RunListRequest::default())`; a failure with `BadRequest` whose message starts with the request prefix of `run_start` and contains `space`; `Ok` for `Plain` | R3 | A |
| 23 | The bodies `[]`, `["team","portal-export"]`, `null`, `"x"`, `5`, `true`, one space, `" \t\r\n"`, and the bytes `EF BB BF` followed by `{}` | `decode_request::<RunListRequest>` and `decode_request::<RunStartRequest>` of each | Each fails with `BadRequest`, status 400, and the message is exactly `the request of run_list is not valid: expected a JSON object`, or the same with `run_start` | R4 | A |
| 24 | For `RunStartRequest`: the text `{"space":`; `Ex4` followed by ` x` in the text; `Ex4` with `colour` set to 1; `Ex4` without `workflow`; `{"space":"team","space":"team","workflow":"portal-export"}` in the text; `Ex4` with `space` set to 5; `Ex4` with `space` set to `"Team"`; the bytes `{"space":"` followed by the byte `FF` and `","workflow":"w"}` | `decode_request::<RunStartRequest>` of each | Each fails with `BadRequest`, and the message is exactly the request prefix of `run_start` followed by the `to_string()` of the error that `serde_json::from_slice::<RunStartRequest>` returns for the same body; every one has fewer than 512 characters. For `colour` the message contains `colour`; without `workflow` it contains `workflow`; for `"Team"` it contains the `Display` text of `SpaceName::new("Team").unwrap_err()` | R5 | A |
| 25 | `Ex6` with `run_id` set to `"2026-12-10T03:00:02Z"`, read as a `RunShowRequest`; the first text of `Ex9` with `step` set to `"fetch.0"`; the second text of `Ex9` with `after` set to `"01"`; `Ex3` with `params` set to `{"A": 1}` | `decode_request` of each for its type | Each fails with `BadRequest`. The message contains the `Display` text of the error that the type gives for that text: `"2026-12-10T03:00:02Z".parse::<RunId>()`, `"fetch.0".parse::<StepKey>()`, `"01".parse::<LogPosition>()` and `ParamName::new("A")` | R5 | A |
| 26 | The bodies `{"n":7}` and `{"n":8}` | `decode_request::<Probe>` of each | The first is `Err(ApiError { code: ErrorCode::BadRequest, message: "seven" })`, the error of `validate` unchanged. The second is `Ok` with `n` equal to 8 and no space | R6 | A |
| 27 | Four bodies: 1 048 577 bytes of the letter `x`; `[{"workflow":"w"}]`; `{"workflow":"w"}`; `{"workflow":"w","colour":1}` | `decode_request::<RunListRequest>` of each | In this order: `TooLarge`; `BadRequest` with the message of case 23; `BadRequest` with the message of case 61; `BadRequest` with a message that contains `colour` and does not contain `needs the member` | R1 | A |
| 28 | The text `{ "workflow" : "portal-export" ,\n\t"params" : { } , "space" : "team" }`; the text `\t\r\n {} ` with white space on both sides; `Ex6` with its members in the order `run_id`, `workflow`, `space`, in the text | `decode_request` of the first for `RunStartRequest`, of the second for `RunListRequest`, of the third for `RunShowRequest` | `Ok` with the value of `Ex4`; `Ok(RunListRequest::default())`; `Ok` with the value of `Ex6` | R7 | A |
| 29 | Three bodies for `RunListRequest`: `{"limit":"…"}` with 10 000 × `a` in the string; `{"space":"…"}` with 10 000 × `A`; an object whose one member has a name of 10 000 × `k` | `decode_request::<RunListRequest>` of each | Each fails with `BadRequest`, and each message has exactly 512 characters and starts with the request prefix of `run_list` | R8, E3 | A |
| 30 | The texts of `Ex3`, `Ex5`, the second text of `Ex7` and the second text of `Ex9`, each with its request type; the body `{"limit":` followed by 200 000 × `[` | For each text: `decode_request` of every beginning of it, of every length from 0 to the whole; and of every copy in which one byte is replaced by one of `{`, `"`, `\`, `0`, `,`, the byte `00` and the byte `FF`. Then `decode_request::<RunListRequest>` of the last body | No call panics. Every result is `Ok` or an error with the code `BadRequest`. The whole text gives `Ok`, and the beginning of length 0 gives `BadRequest` for the three types with required members and `Ok` for `RunListRequest`. The last body fails with `BadRequest` | G1, R5 | A |

## Answers

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 31 | The error of `Ex11`; for every code of `ErrorCode::ALL`, `ApiError::new(code, "m")` | `encode_error(&error)` | For `Ex11`: the status 404 and exactly the bytes of the text of `Ex11`. For every code: the status is `code.status()`, and the body reads as an `ErrorBody` whose error equals the given one | N1 | A |
| 32 | `Ok(RunResponse { run: summary() })` and `Err` with the error of `Ex11` | `encode_response::<RunStartRequest>(&result)` of each | For `Ok`: the status 200 and the bytes of `serde_json::to_vec` of the answer, which are the text of `Ex12`. For `Err`: exactly what `encode_error` returns for that error | N2 | A |
| 33 | `Ok(ProbeAnswer { fail: true })` and `Ok(ProbeAnswer { fail: false })` | `encode_response::<Probe>(&result)` of each | For `fail: true`: the status 500, and a body that reads as an `ErrorBody` with the code `Internal` and a message that starts with `the answer of probe could not be written`. For `fail: false`: the status 200 and the body `{"fail":false}` | N3, N2 | A |
| 34 | The text of `Ex12`; `b""`; `Ex12` with `x` set to 1; the text of `Ex11` | `decode_response::<RunStartRequest>(200, body)` of each | The first is `Ok` with `RunResponse { run: summary() }`. Each of the others is `Err(ResponseError::Malformed { command, status, .. })` with `command` equal to `run_start` and `status` equal to 200 | N4 | A |
| 35 | Pairs of a status and a body: 404 with `Ex11`; 404 with `{"error":{"code":"conflict","message":"m"}}`; 409 with `Ex12`; 409 with `b""`; 500 with `{"error":{"code":"nope","message":"m"}}`; 409 with `{"error":{"code":"conflict","message":"m","details":[]}}`; 204 with `b""`; 201 with `Ex12` | `decode_response::<RunStartRequest>(status, body)` of each | The first is `Err(ResponseError::Api(error))` with the error of `Ex11`. The second is `Api` with the code `Conflict` and the message `m`. Each of the others is `Malformed` with `command` equal to `run_start` and `status` equal to the given status | N5 | A |
| 36 | Results: `Ok(RunResponse { run: summary() })` for `RunStartRequest`; `Ok` of each value of `Ex8` for `RunListRequest`; `Ok(detail())` for `RunShowRequest`; `Ok` of the value of `Ex10` for `RunLogRequest`; and for each of the four commands, `Err(ApiError::new(code, "m"))` for every code of `ErrorCode::ALL` | `encode_response::<C>(&result)`, then `decode_response::<C>` of the status and the body | For `Ok(response)`: `Ok` with an equal answer. For `Err(error)`: `Err(ResponseError::Api(e))` with `e` equal to the error | N6 | A |
| 37 | `ResponseError::Api` with the error of `Ex11`; the `Malformed` error of `decode_response::<RunStartRequest>(200, b"{}")`; `ResponseError::from(ApiError::new(ErrorCode::Invalid, "x"))` | `to_string()` and `std::error::Error::source()` of each | The first writes the message of `Ex11`. The second starts with `the answer of run_start with the status 200 is not valid: `, and what follows is the `to_string()` of its `source()`, which is `Some`. The third is `ResponseError::Api` with the code `Invalid` and writes `x` | N7 | A |

## Who calls

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 38 | The three levels | `as_str()`, `to_string()`, writing and reading each; compare them; read `"Reader"`, `"admin"`, `""`, `1` and `null` | The texts are `reader`, `member`, `administrator`, and writing gives them in double quotes. `Reader < Member`, `Member < Administrator`, and the largest of the three is `Administrator`. The five other texts are rejected | W1 | A |
| 39 | `Caller::Local { uid: 501 }`, a clone of it and `Caller::Local { uid: 0 }` | Compare them; put the three into a `HashSet`; format one with `{:?}` | The first two are equal and differ from the third; the set has two members; the text holds `501` | W2 | A |

## The backend

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | A `Stub`; a function `all<B: RunBackend>(backend: &B, caller: &Caller)` that calls `backend.handle(caller, request)` once with each of the seven request types, with no type annotation, and collects the results | `block_on(all(&stub, &Caller::Local { uid: 501 }))` | It compiles without an `impl RunBackend for Stub`. The results are those of the `Stub`: four times `Ok(RunResponse { run: summary() })`, `Ok` with no runs, `Ok(detail())`, and `Err` with the code `NotFound`. The stub recorded the seven names in the order of the calls | H1 | A |
| 41 | The `Stub`, which holds an `Rc<RefCell<…>>` and so is neither `Send` nor `Sync` | Case 40 compiles and passes with it | The trait asks for no `Send` and no `Sync` | H2 | A |
| 42 | A backend that implements only `Handle<Probe>`: it counts its calls in a `Cell` and answers `Ok(ProbeAnswer { fail: false })` | `block_on(serve::<_, Probe>(&backend, &caller, body))` for the bodies `{"n":8}`, `{"n":7}` and `[]` | For `{"n":8}`: the status 200, the body `{"fail":false}`, and one call. For `{"n":7}`: the status 400 and the body of `encode_error` for the error of `validate`; for `[]`: the status 400 and a body with the code `bad_request`. Neither of the last two calls the backend | H3 | A |
| 43 | A `Stub`; a function `dispatch` of the test, generic over `B: RunBackend`, that calls `route`, answers a failure with `encode_error`, and otherwise picks the request type with a `match` on `info.name` and calls `serve` | `block_on(dispatch(&stub, &caller, method, target, body))` for: `POST`, `/v1/run_show` and `Ex6`; `GET`, `/v1/run_show` and `Ex6`; `POST`, `/v1/nope` and `Ex6`; `POST`, `/v1/run_log` and the first text of `Ex9`; `POST`, `/v1/run_list` and `b""`. Then `decode_response` of each answer for the type of the request | The statuses are 200, 405, 404, 404 and 200. `decode_response` gives `Ok(detail())`; `Api` with the code `MethodNotAllowed`; `Api` with the code `UnknownCommand`; `Api` with the code `NotFound` and the message `no log`; `Ok` with no runs. The stub was called three times: `run_show`, `run_log`, `run_list` | P3, P4, P5, N2, N5, H1 | A |

## The run views

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | The six addresses of the table of section 8, in the order of its rows 5, 1, 6, 3, 2, 4 | Write the address of row 3 and read `Ex6` as a `RunRef`. Sort the list with `sort_by(RunRef::list_order)`. For every pair `a`, `b` of the six: `a.list_order(&b)` and `b.list_order(&a)` | Row 3 is written as `{"space":"a","workflow":"v","run_id":"2026-12-10T03-00-02Z_k7f2"}`, and `Ex6` reads as the address of the run of the examples. The sorted list is rows 1 to 6 in order. For every pair, one result is the reverse of the other, and the result is `Equal` exactly when `a == b` | V1 | A |
| 45 | `st()` and `ctx()` | `RunSummary::new(&st(), &ctx())` | The members are: the space `team`, the workflow `portal-export`, the run id of the examples, `RunStatus::Cancelled`, `started_at` equal to `ts("2026-12-10T03:00:02.417Z")`, `ended_at` equal to `Some(ts("2026-12-10T03:07:11Z"))`, `cancel_requested` true, the trigger `Trigger::Schedule` with `scheduled_for` equal to `ts("2026-12-10T03:00:00Z")`, `started_by` equal to `Actor::Daemon`, the interval from `ts("2026-12-09T03:00:00Z")` to `ts("2026-12-10T03:00:00Z")`, and `workflow_version` 7 | V2 | A |
| 46 | Four states made from `st()`: with `requests` empty; with its one request changed to the kind `Resume`; with a `Resume` request followed by a `Cancel` request; and `st()` itself. A context made from `ctx()` with the space `other`, the workflow `else`, the run id `2025-01-01T00-00-00Z_zzzz` and `started_at` equal to `ts("2025-01-01T00:00:00Z")` | `RunSummary::new` of each state with `ctx()`; and of `st()` with the changed context | `cancel_requested` is false, false, true and true. With the changed context the summary still has the space, the workflow, the run id and the `started_at` of the state, and equals `summary()` | V2 | A |
| 47 | `summary()` | `run_ref()` | `RunRef` with the space `team`, the workflow `portal-export` and the run id of the examples; it is written as `Ex6` | V3 | A |
| 48 | The inputs of section 8 | `RunDetail::new(&st(), &ctx(), &wf(), vec![sh(), sa(), sl(), sf()])` | `run` equals `summary()`; `workflow_hash`, `run_attempt`, `params`, `overridden` and `vars` equal those of `ctx()`; `requests` equals those of `st()`. `steps` has five views with the keys `fetch`, `load`, `report`, `archive`, `always.0` in this order, and their `needs` are `[]`, `["fetch"]`, `["load"]`, `[]` and `[]`. `report` has the status `Waiting`, no optional member and no attempts; the other four have the status and the members of their states. The value equals the one read from the text of `Ex2` | V4, V5 | A |
| 49 | The inputs of section 8 | `RunDetail::new(&st(), &ctx(), &wf(), vec![])` | Three views, written as `[{"step":"fetch","needs":[],"status":"waiting","attempts":[]},{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]},{"step":"report","needs":["load"],"status":"waiting","attempts":[]}]` | V5.1 | A |
| 50 | Five states with the status `success` and no attempts, in this order: `notify_failed.0`, `on_failure.10`, `on_failure.2`, `zeta`, `always.0` | `RunDetail::new(&st(), &ctx(), &wf(), states)` | Eight views with the keys `fetch`, `load`, `report`, `zeta`, `on_failure.2`, `on_failure.10`, `always.0`, `notify_failed.0`. The first three are `waiting`; the last five have empty `needs` and the status `success` | V5.1, V5.2 | A |
| 51 | `sl()` and a copy of it with the status `Success` and no `not_run` | `RunDetail::new` with `vec![sl(), copy]`, and with `vec![copy, sl()]` | Three views both times. The view of `load` has the status `Success` and no `not_run` in the first call, and the status `NotRun` with the reason `Cancelled` in the second. Its `needs` is `["fetch"]` both times | V5.3 | A |
| 52 | `sf()` with `run_id` changed to `2025-01-01T00-00-00Z_zzzz` | `RunDetail::new(&st(), &ctx(), &wf(), vec![changed])` | The view of `fetch` has the status `Failed` and the one attempt of `sf()`; no member of the answer holds the changed run id | V5.4 | A |
| 53 | `summary()`, `detail()`, the value of `Ex10`, the two values of `Ex8` and the value of `Ex12` | `serde_json::to_string_pretty` of the first three; `serde_json::to_string` of the last three; read each example text back | The pretty texts are exactly `Ex1`, `Ex2` and `Ex10`, with no line feed at the end. The compact texts are exactly those of `Ex8` and `Ex12`. Reading each text gives a value equal to the one written | V7, L6 | A |
| 54 | `Ex1`, read as a `RunSummary`; the first view of `Ex2` read as a `StepView`; `Ex2` read as a `RunDetail`; the second text of `Ex8` read as a `RunListResponse`; `Ex10` read as a `RunLogResponse` and its first entry as a `LogItem` | For each: add a member `x`; remove each required member of the table of V6, one at a time; set each of `needs`, `attempts`, `params`, `overridden`, `vars`, `requests`, `steps`, `runs` and `entries` to `null`. Then set `ended_at` of `Ex1` to `null`, `next` of `Ex8` to `null` and `retry_at` of the view to `null` | Every copy with an unknown member, without a required member or with a list or a map set to `null` is rejected. The three copies with `null` for an optional member are read, with `None` for that member | V6 | A |
| 55 | The first view of `Ex2`, with `process.start` of its attempt set to `""`, to `"  x  "`, to `"süß:7"`, and to the number `8412345` | Read each as a `StepView` and write it back | The three strings are read and written back as the same string. The number is rejected | V6, decision D21 | A |
| 56 | `detail()` with `params`, `overridden`, `vars`, `requests` and `steps` made empty; `RunListResponse { runs: vec![], next: None }`; `RunLogResponse { attempt: 1, entries: vec![], next: pos(0), more: false, ended: false }` | Write each | The first text ends with `"run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[]}`. The second is `{"runs":[]}`. The third is `{"attempt":1,"entries":[],"next":"0","more":false,"ended":false}` | V6 | A |

## The requests

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 57 | The values that section 8 describes for `Ex3`, `Ex4`, `Ex5`, `Ex6` (as a `RunResumeRequest`, a `RunCancelRequest` and a `RunShowRequest`), `Ex7` (both) and `Ex9` (both) | Write each; read each text with `serde_json::from_str` and with `decode_request` | Writing gives exactly the text of the example. Both ways of reading give a value equal to the one written | Q1, Q2 | A |
| 58 | The text `{"space":null,"workflow":null,"active":null,"limit":null,"after":null}` for `RunListRequest`; the first text of `Ex9` with `attempt`, `after`, `search`, `limit` and `max_bytes` set to `null`; `Ex4` with `params` set to `{}`; `Ex4` with `params` set to `null`; `{"active":null}`, `{"active":false}`, `{"active":true}`, `{"active":"true"}` and `{"active":1}` for `RunListRequest` | `decode_request` of each for its type; write the values that were read | The first is the default request, written as `{}`, and the second the first value of `Ex9`. `params` set to `{}` gives the value of `Ex4`, which is written without `params`. `params` set to `null` fails with `BadRequest`. `{"active":null}` gives the default request, written as `{}`. `{"active":false}` gives a request with `active` equal to `Some(false)`, which is not equal to the default request and is written as `{"active":false}`. `{"active":true}` gives `Some(true)` and is written as `{"active":true}`. `{"active":"true"}` and `{"active":1}` fail with `BadRequest` | Q2, Q3 | A |
| 59 | Bodies made from `Ex4` by adding `params`, in the text: `{"a":1,"a":2}`; `{"a":null}`; `{"a":[1]}`; `{"a":{"b":1}}`; `{"A":1}`; `{"1a":1}`; `{"":1}`; a name of 65 × `a`; `{"a":3,"b":3.0,"c":"x","d":true,"e":-2.5}`; a name of 64 × `a`; `{"a":1e3,"b":1.50,"c":-0}` | `decode_request::<RunStartRequest>` of each; write the three that are read | The first eight fail with `BadRequest`; the message of the first contains `the parameter a occurs twice`. The ninth is read and written back with `"params":{"a":3,"b":3.0,"c":"x","d":true,"e":-2.5}`. The tenth is read. The eleventh is read and written back with `"params":{"a":1000.0,"b":1.5,"c":-0.0}`: a number keeps its value and not its spelling | Q4 | A |
| 60 | For `limit` of a `RunListRequest`, and for `limit` and `max_bytes` of the first text of `Ex9`: the values `0`, `-1`, `4294967296`, `5.0`, `1.5`, `"5"`, `true`, `1`, `4294967295`. For `attempt` of the first text of `Ex9`: `-1`, `4294967296`, `1.5`, `"1"`, `0`, `4294967295` | `decode_request` of each body for its type; the numbers with a fraction are put into the text | For `limit` and `max_bytes`: the first seven fail with `BadRequest`, and `1` and `4294967295` are read. For `attempt`: the first four fail with `BadRequest`, and `0` and `4294967295` are read | Q5 | A |
| 61 | The four `RunListRequest` values with and without the space `team` and with and without the workflow `w` | `validate()` of each | `Ok(())` for three. For the workflow without a space: `Err` with the code `BadRequest` and the message `the request of run_list is not valid: the member workflow needs the member space` | Q6 | A |
| 62 | The texts `{"workflow":"w"}` and `{"workflow":"w","space":null}` | `decode_request::<RunListRequest>` of each | Both fail with `BadRequest` and exactly the message of case 61 | Q6, R6 | A |
| 63 | `RunListRequest` values with `limit` absent, 1, 50, 500, 501 and 4 294 967 295; and three with `active` equal to `None`, `Some(false)` and `Some(true)` | `effective_limit()` of each of the first six; `active_only()` of each of the last three | 50, 1, 50, 500, 500, 500. Then false, false, true | Q6 | A |
| 64 | `RunLogRequest` values made from the first value of `Ex9`: with `after` equal to `pos(0)` and no `attempt`; with `search` equal to the empty text; with both; with `after` equal to `pos(0)` and `attempt` 1; with `search` equal to `x`; with `attempt` 1 alone. The texts: the first text of `Ex9` with `after` set to `"0"`; the same with `attempt` also set to `null`; the first text with `search` set to `""` | `validate()` of each value; `decode_request::<RunLogRequest>` of each text | The first and the third value fail with `BadRequest` and the message `the request of run_log is not valid: the member after needs the member attempt`. The second fails with `the request of run_log is not valid: the member search is empty`. The other three are `Ok(())`. The first two texts fail with the first message and the third text with the second | Q7, R6 | A |
| 65 | The first text of `Ex9` with `step` set to `"on_failure.0"`, to `"notify_recovered.12"`, to `"fetch.0"`, to `"on_failure."` and to `""`. `Ex5` with `from_step` set to `"on_failure.0"` and to `"fetch"` | `decode_request` of each for its type | `"on_failure.0"` reads as `StepKey::Entry` with the list `CommandList::OnFailure` and the index 0, and `"notify_recovered.12"` as an entry with the index 12. `"fetch.0"`, `"on_failure."` and `""` fail with `BadRequest`. In the rerun request `"on_failure.0"` fails with `BadRequest` and `"fetch"` is read | Q8 | A |
| 66 | For each of the seven request types, one example text of it; `Ex4` with `interval` set to `{"start":"2026-12-09T03:00:00Z","end":"2026-12-10T03:00:00Z"}`; `Ex4` with `run_id` set to the run id of the examples; `Ex5` with `params` set to `{}`; `Ex6` with `step` set to `"fetch"`, read as a `RunShowRequest` | Add the member `colour` equal to 1 to each of the seven and `decode_request` it; `decode_request` of the four other texts | Every one fails with `BadRequest`, and the message contains the name of the member that the type does not have: `colour`, `interval`, `run_id`, `params` and `step` | Q9 | A |
| 67 | `Ex3` as a `RunStartRequest`, `Ex5` as a `RunRerunRequest`, `Ex6` as each of its three request types, the second text of `Ex9` as a `RunLogRequest` | For each: remove each required member of the table of Q1, one at a time, and `decode_request` the result | Every copy fails with `BadRequest`, and the message contains the name of the removed member | Q1, R5 | A |

## The log

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 68 | The lines `line("")`, `line("a")`, `line("é")` and `line` of 16 384 × `a`, each also with `continued` true and with the stream `Err`; the notes `gap(1, 1)`, `gap(9, 9)`, `gap(10, 10)`, `gap(1048576, 9000)` and `gap(u64::MAX, u64::MAX)` | For each: `log_entry_bytes(&entry)`, and the number of bytes that `entry.encode` appends to an empty `Vec` | The two numbers are equal for each: 30, 31, 32 and 16 414 for the lines, whatever `continued` and the stream are, and 45, 45, 47, 54 and 83 for the notes | L2 | A |
| 69 | `line` of 20 000 × `a`; `line("a\nb")`; `gap(0, 0)`; `gap(0, 7)` | `log_entry_bytes` of each; `encode` of each | The numbers are 20 030, 33, 45 and 45. `encode` refuses all four | L2, G1 | A |
| 70 | Pairs of limits: none and none; 1 and 1; 1000 and 1 048 576; 1001 and 1 048 577; 4 294 967 295 and 4 294 967 295. The two values of `Ex9` | `LogBudget::new(limit, max_bytes)` for each pair, then the four getters. `LogBudget::of(&request)` for each value of `Ex9` | `limit()` and `max_bytes()` are 200 and 262 144; 1 and 1; 1000 and 1 048 576; 1000 and 1 048 576; 1000 and 1 048 576. `entries()` and `bytes()` are 0 every time. For the first value of `Ex9` the budget equals `LogBudget::new(None, None)`; for the second it has the limits 100 and 65 536 and equals `LogBudget::new` of those two | L3 | A |
| 71 | A budget with the limit 3 and no byte limit given | `take(&line(""))` five times | true, true, true, false, false. `entries()` is 3 and `bytes()` is 90 | L4 | A |
| 72 | A budget with no entry limit given and `max_bytes` 100; `e` is `line` of 20 × `x`, which takes 50 bytes | `take(&e)` three times | true, true, false: the second entry brings `bytes()` to exactly 100 and is taken. `entries()` is 2 and `bytes()` is 100 | L4 | A |
| 73 | A budget with the limit 10 and `max_bytes` 1 | `take(&line(…))` with 100 × `x`, then `take(&line(""))` | true, then false. `entries()` is 1 and `bytes()` is 130, above `max_bytes()` | L4, L5 | A |
| 74 | A budget with the limit 10 and `max_bytes` 130; `e` is `line` of 60 × `x`, which takes 90 bytes | `take(&e)`, `take(&e)`, `take(&line(""))`; read `entries()` and `bytes()` before and after each of the last two calls | true, false, false: the third entry would fit, with 120 bytes of 130, and is refused because a `take` returned false before it. `entries()` stays 1 and `bytes()` stays 90 through both refusals | L4 | A |
| 75 | A `LogItem` with `pos(4096)` and `line("x")`; the texts `{"position":4096,"entry":…}` with the position as a number, `{"position":"4096"}`, the item with a member `x`, and the item whose entry has the member `bytes` | Write the item; read it back; read the four texts | The item is written as `{"position":"4096","entry":{"kind":"line","at":"2026-12-10T03:00:03.120Z","stream":"out","continued":false,"text":"x"}}` and reads back equal. The four other texts are rejected | L6, V6 | A |
| 76 | `w` is a line with `continued` true and a text of 16 384 characters U+0001. A budget with both limits 4 294 967 295 | Offer `w` to the budget until `take` returns false. Build a `RunLogResponse` with `attempt` 4 294 967 295, one `LogItem` with the position `pos(u64::MAX)` for every entry taken, `next` equal to `pos(u64::MAX)`, `more` true and `ended` false; write it | 63 entries are taken and `bytes()` is 1 034 082. The text has more than 6 190 000 bytes and at most `6 × 1034082 + 128`, which is 6 204 620 | L7 | A |
| 77 | Five more answers, built as in case 76 with the largest attempt and positions: 1500 lines with an empty text and `continued` true, offered to a budget with both limits 4 294 967 295; five times `gap(u64::MAX, u64::MAX)` with the limit 5; five times `gap(1, 1)` with the limit 5; no entries; and `line` of the four characters `"`, `\`, U+007F and a tab, then `gap(1, 1)`, then `line` of 100 characters U+001F. And the value of `Ex10`, with a budget that took its two entries | Write each answer and compare its length with `6 × bytes() + 128` of its budget | The budgets took 1000, 5, 5, 0 and 3 entries, with `bytes()` equal to 30 000, 415, 225, 0 and 209. Every text is at most as long as the bound: 180 128, 2618, 1478, 128 and 1382. For `Ex10`, `bytes()` is 109 and the text has 317 bytes, of the 782 that the bound allows | L7 | A |

## Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 78 | `serde_json::to_value(schemars::schema_for!(C))` for each of the seven request types | Read `type`, `additionalProperties`, `description`, the names under `properties`, the `description` of every property, and `required` | `"type"` is `"object"` and `"additionalProperties"` is `false`. The root and every property have a `description` that is a string with at least one character. The names under `properties` are exactly the members of the table of Q1 for that type. `required` holds exactly its required members; for `RunListRequest` it is missing or an empty list | K1 | A |
| 79 | The schemas of `RunListRequest` and of `RunLogRequest` | Read `properties.limit`, and for the second also `properties.max_bytes`, `properties.attempt` and `properties.search`; read `dependentRequired` of both roots | `limit` and `max_bytes` have `"minimum": 1` and `"maximum": 4294967295`; `attempt` has `"minimum": 0` and `"maximum": 4294967295`; `search` has `"minLength": 1`. The roots have `"dependentRequired": {"workflow": ["space"]}` and `"dependentRequired": {"after": ["attempt"]}` | K2, K3 | A |
| 80 | The example texts `Ex3`, `Ex4`, `Ex5`, `Ex6`, both of `Ex7` and both of `Ex9`, each as a `serde_json::Value`; `{"space":null}`; `{"active":null}`. And these: `{"active":"yes"}`; each example with a member `x`; each example with one required member removed; `{"workflow":"w"}`; the first text of `Ex9` with `after` set to `"0"`; `{"limit":0}`; the first text of `Ex9` with `search` set to `""`; `Ex4` with `params` set to `{"Bad-Name":1}`, to `{"a":null}` and to `null`; `Ex4` with `space` set to `"Team"`; the first text of `Ex9` with `step` set to `"fetch.0"` | Check each against the schema of its request type; `Ex6` against the schemas of its three request types; `{"space":null}`, `{"active":null}`, `{"active":"yes"}`, `{"workflow":"w"}` and `{"limit":0}` against the schema of `RunListRequest` | Every example, `{"space":null}` and `{"active":null}` are valid. Every other value is not valid | K4, K5 | A |
| 81 | `{"workflow":"w","space":null}`; the first text of `Ex9` with `after` set to `"0"` and `attempt` set to `null`; `Ex6` with `run_id` set to `"2026-13-40T25-61-61Z_k7f2"`, as a `RunShowRequest`; the second text of `Ex9` with `after` set to `"99999999999999999999"`; `{"limit":5.0}`, written so in the text | Check each against the schema of its request type, and `decode_request` each | Each is valid against the schema, and each fails `decode_request` with `BadRequest`. These are the cases of K5 in which the schema is wider than the reader | K5 | A |
| 82 | The schemas of `RunResponse`, `RunListResponse`, `RunDetail`, `RunLogResponse`, `RunSummary`, `StepView`, `RunRef`, `LogItem`, `ApiError` and `ErrorBody`; the values of `Ex1`, `Ex2`, both of `Ex8`, `Ex10`, `Ex11` and `Ex12`; the schemas of `ErrorCode` and `AccessLevel` | Read `type`, `additionalProperties` and `required` of each root. Check each value against the schema of its type, and once more with a member `x` added at the top. Collect every string under `enum` and `const` in the two enum schemas | Every root has `"type": "object"`, `"additionalProperties": false` and a `required` list that holds exactly the required members of V6, or `code` and `message`, or `error`. Every value is valid, and no value with `x` is. The strings of the schema of `ErrorCode` are the eleven texts of case 15, each once; those of `AccessLevel` are `reader`, `member`, `administrator`, each once | K6 | A |

## General

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 83 | The types of section 5 | Generic functions with these bounds are called with the types: `Send + Sync + 'static` for every struct and enum; `Debug + Clone + PartialEq + Eq` for every type with a JSON form and for `Caller` and `LogBudget`; `Copy` for `ErrorCode`, `AccessLevel` and `CommandInfo`; `Hash` for `ErrorCode`, `AccessLevel`, `Caller` and `RunRef`; `Ord` for `AccessLevel`; `Default` for `RunListRequest`; `std::error::Error` for `ApiError` and `ResponseError`; `Debug` for `ResponseError` and `CommandInfo` | It compiles. `RunListRequest::default()` has `None` for each of its five members: no space, no workflow, no `active`, no limit and no `after` | G2 | A |
| 84 | The texts `""`, 10 000 × `a`, a text with a NUL character, `"\u{202e}/v1/run_list"`; the statuses 0, 199, 200, 201, 404, 599 and 65 535; the bodies `b""`, `b"{"`, the byte `FF`, `Ex11` and `Ex12`; a message of 1 000 000 × `é`; `st()` with the status `Success` and no `ended_at`, with `ctx()`; 1000 step states with the keys `on_failure.0` to `on_failure.999` | `route(text, text)`, `command(text)` and `command_path(text)` for every text; `decode_response::<RunStartRequest>(status, body)` for every status and body; `ApiError::new` with the long message; `RunSummary::new` and `RunDetail::new` with the odd documents; `log_entry_bytes` and `take` for `line` of 1 000 000 × `a` and for `gap(u64::MAX, u64::MAX)` | No call panics. `route` returns `Err` every time. The long message is cut to 512 characters. The detail has 1003 views, the last one with the key `on_failure.999` | G1 | A |
| 85 | The local diff between main and the task branch | Read the code of `src/api/` | The module opens no file and no socket, reads no clock and no environment variable, and does not use Tokio. Outside tests it has no `unwrap`, `expect` or `panic`; `encode_error` and `encode_response` return a value also where the writer could fail. No type is `#[non_exhaustive]`. The crate adds no `allow` for `async_fn_in_trait` | G3, section 5 | R |
| 86 | The same diff | Read the request types and `Command` | Every request type has `#[serde(deny_unknown_fields)]` and derives `JsonSchema`. No schema is written by hand: the only `schemars` attributes are the three kinds that decision D19 names. Every command of the table of section 5.2 is in `COMMANDS` | Decision D19, C4 | R |
| 87 | The same diff | Read the documentation comments of `src/api/` | Every public item has a documentation comment with the meaning that section 5 gives it. For the seven request types and their members the wording is that of section 5. The module documentation describes the protocol of section 5.1 and gives, in short, what the server does with a request, the order of the checks of a backend and the meaning of each error code. Everything is in English | X6 | R |

## Unit tests: kind U, written by the developer

**This case is not an acceptance test. The developer writes it as a unit test in `crates/pero-contracts/src/api/`.** The name of the test function starts with `case_88_`, for example `case_88_a_float_reads_back_as_written`, so that case 89 and the code reviewer find it. It sits next to the code because only a build of `pero-contracts` alone shows what it is about: in the acceptance crate, `jsonschema` turns the feature on whatever the workspace list says.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 88 | The body `{"space":"team","workflow":"w","params":{"a":902233.9141763181,"b":0.10200000000000001}}` | `decode_request::<RunStartRequest>` of it, then `serde_json::to_string` of the request | **What the unit test must show:** in the crate’s own build the text written is exactly the body, with `902233.9141763181` and `0.10200000000000001`. Without the feature `float_roundtrip` the same test fails, with `902233.914176318` and `0.102` | X3 | **U** |
| 89 | The task worktree, after development | `cargo test -p pero-contracts --lib -- case_88_`, and `cargo tree -p pero-contracts -e features -i serde_json` | The first command succeeds, and its output lists one passed test whose name contains `case_88_`, under `api`. The output of the second holds `serde_json feature "float_roundtrip"` | X3, case 88 | C |

## Workspace

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 90 | The root `Cargo.toml`, found from `CARGO_MANIFEST_DIR` of the acceptance crate | Read it with `toml` and take `workspace.dependencies.serde_json` | It is a table with `default-features` equal to `false` and a `features` list that holds `std` and `float_roundtrip` | X2 | A |
| 91 | `CLAUDE.md` at the root of the repository | Read it as text | It holds the text `float_roundtrip` | X4 | A |
| 92 | The task worktree, after development | `scripts/check.sh` | It ends with “all checks passed” and the exit code 0 | X1 | C |
| 93 | The task worktree, after development | `git diff main...HEAD -- Cargo.toml CLAUDE.md` | In `Cargo.toml` one line is removed and one added: the line of `serde_json`, and the new line is the one of section 3. In `CLAUDE.md` two lines are removed and two added, the items “Serialization” and “Contracts” of “Technical decisions”; each new line is the old one with the insertion of section 3 at the place that section names, word for word: the one sentence in “Serialization”, and the passage of eight sentences in “Contracts”, from “A field that is a list, a set or a map” to “is written as in a workflow file.” | X2, X4 | C |
| 94 | The task worktree, after development | `git diff --name-only main...HEAD` | Every path is `Cargo.toml`, `CLAUDE.md` or `docs/open-questions.md`, or lies under `crates/pero-contracts/src/api/`, `tests/acceptance/tests/contracts_api/` or `tasks/013-contracts-api/`. So not `Cargo.lock`, no manifest of a crate and not `crates/pero-contracts/src/lib.rs` | X5 | C |

## Coverage

| Statement | Cases |
| --- | --- |
| Sections 4 and 5 (names, layout, derives) | 1, 2, 83, 85 |
| G1 | 30, 69, 84 |
| G2 | 83 |
| G3 | 85 |
| P1 | 1 |
| P2 | 3 |
| P3 | 4, 43 |
| P4 | 5, 6, 43 |
| P5 | 7, 43 |
| C1 | 8 |
| C2 | 9 |
| C3 | 10 |
| C4 | 11, 86 |
| C5 | 12 |
| C6 | 13 |
| C7 | 14 |
| E1 | 15 |
| E2 | 16 |
| E3 | 6, 17, 29 |
| E4 | 18 |
| E5 | 19 |
| R1 | 27 |
| R2 | 20, 21 |
| R3 | 22 |
| R4 | 23 |
| R5 | 24, 25, 30, 67 |
| R6 | 26, 62, 64 |
| R7 | 28 |
| R8 | 29 |
| N1 | 31 |
| N2 | 32, 33, 43 |
| N3 | 33 |
| N4 | 34 |
| N5 | 35, 43 |
| N6 | 36 |
| N7 | 37 |
| W1 | 38 |
| W2 | 39 |
| H1 | 40, 43 |
| H2 | 41 |
| H3 | 42 |
| V1 | 44 |
| V2 | 45, 46 |
| V3 | 47 |
| V4 | 48 |
| V5 | 48, 49, 50, 51, 52 |
| V6 | 54, 55, 56, 75 |
| V7 | 53 |
| Q1 | 57, 67 |
| Q2 | 57, 58 |
| Q3 | 58 |
| Q4 | 59 |
| Q5 | 60 |
| Q6 | 1, 61, 62, 63 |
| Q7 | 64 |
| Q8 | 65 |
| Q9 | 66 |
| L1 | 1 |
| L2 | 68, 69 |
| L3 | 70 |
| L4 | 71, 72, 73, 74 |
| L5 | 73 |
| L6 | 53, 75 |
| L7 | 76, 77 |
| K1 | 78 |
| K2, K3 | 79 |
| K4 | 80 |
| K5 | 80, 81 |
| K6 | 82 |
| X1 | 92 |
| X2 | 90, 93 |
| X3 | 88 (U), 89 |
| X4 | 91, 93 |
| X5 | 94 |
| X6 | 87 |
| S1 to S6 | No test here: these are rules for the server, which needs a socket. 150 owes the tests, among them the walk over `COMMANDS` that finds an arm for every entry, and 020 for what the skeleton serves. Cases 42 and 43 run the same steps in memory with the functions of this module |
| B1 to B3, B5 | No test here: rules for the access check. 140 owes the tests for the check function, and 150 and 151 for the stub. 300 owes the walk over `COMMANDS` with a caller that has no level and with one whose level is too low. The specification of 020 says what the backend of the skeleton does before 140 exists |
| B4, B6 to B8, the table of the run commands, B9 to B11 | No test here: rules for a backend. 151 owes the tests through its stub, one for every cell of the table; 110, 111, 200, 203, 210 and 211 for what each implements |
| B12 to B20 | No test here: rules for reading a log. 151 owes the tests through its stub and 112 for the file reading, among them the three tests that the note for 112 in section 11 names. The limits are applied with `LogBudget`, which cases 70 to 77 check |
