Verdict: approved

# 013-contracts-api: code review 1

Reviewed: the whole change of the branch `task/013-contracts-api` at c875da3, as the local diff against main (`git diff origin/main...HEAD`; the merge base is b67fbc8, and main is at d9aaac2 with 014, which the branch does not hold and which is not part of this review). That is the nine files and `mod.rs` in `crates/pero-contracts/src/api/`, the one line of the root `Cargo.toml` and the two insertions of `CLAUDE.md`. Compared with `spec.md` and `test-cases.md` of design iteration 2, with `docs/concept.md` (“API and MCP”, “Investigation commands”, “Run folder”, “State files”, “Rerun from a step”, “Parameters, context and variables”, “Access”), with `CLAUDE.md` (“Design rules”, “Code rules”, “Technical decisions”) and with rules K1 to K4 of the 010 specification.

Findings: P0 none, P1 none, P2 none, P3 five (findings 1 to 5, for the backlog). This is iteration 1, so there is no earlier finding to close.

The code does what sections 5 and 6 say, statement by statement, and nothing in it is written for a test instead of the specification. The frozen acceptance tests are unchanged and pass. Of 169 mutants the tests catch 159; the ten that pass are listed in the section “Mutants”, and nine of them are finding 5.

## Checks

Every command ran in the task worktree with a time limit of 10 minutes; the output is in `target/code-review-1/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh` (`check.log`) | Exit 0, “all checks passed”. 501 tests in 32 test binaries, none failed: among them the 143 unit tests of `pero-contracts` (12 of them in `api::tests`) and the 85 tests of `contracts_api` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | Exit 0 |
| `cargo build --workspace --locked` (`build.log`) | Exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-contracts --no-deps --locked --offline` (`doc.log`) | Exit 0: no broken link in the documentation comments |
| `git diff --exit-code 6d4a04b347981e50a8453614d95191bb28b4dea6 HEAD -- tests/acceptance/` | Prints nothing, exit 0. Against main the branch changes no file under `tests/acceptance/` but the 16 of `tests/contracts_api/` |
| `git diff --exit-code 6d4a04b HEAD -- Cargo.lock` | Prints nothing, exit 0 |

## Sections 5 and 6, statement by statement

Each group was read in the code against its statements; “tests” names the acceptance cases that also check it.

| Statements | Where | What the code does | Result |
| --- | --- | --- | --- |
| P1 to P5, the protocol and `route` | `command.rs` | The five constants have the values of P1. `command_path` is the prefix and the name, unchanged. `route` looks at the target first, byte for byte (`strip_prefix` and an exact comparison of the name), and only then at the method, which must equal `POST` exactly. The two messages show the first 64 characters of the target and the first 16 of the method in the `{:?}` form and go through `ApiError::new` | Holds. Cases 3 to 7 |
| C1 to C7, the table of commands | `command.rs`, `requests.rs`, `log.rs` | The seven `impl Command` blocks have the names, answers, read-only flags and levels of the table of section 5.2. `space()` is `Some(&self.space)` for six requests and `self.space.as_ref()` for the list request. `CommandInfo::of` is a `const fn` that takes the three constants and two function pointers to one generic function that calls `schemars::schema_for!`. `COMMANDS` holds the seven entries in the order of the table | Holds. Cases 8 to 14 |
| E1 to E5, the error format | `error.rs` | Eleven codes, in the order of the table, with its texts and statuses. `ApiError::new` keeps the first 512 characters of a message, counted as characters and not as bytes. `ApiError` and `ErrorBody` are plain data with strict reading; `Display` writes the message alone | Holds. Cases 15 to 19 |
| R1 to R8, reading a request | `codec.rs` | The order is the length, the object check, `serde_json::from_slice`, `validate`. Only a body of zero bytes is read as `{}`. The first byte that is not one of the four white space bytes must be `{`. Every message of this function is built with `ApiError::new`; the error of `validate` is returned as it is | Holds. Cases 20 to 30 |
| N1 to N7, answers | `codec.rs`, `error.rs` | `encode_error` writes `ErrorBody` with the status of the code. `encode_response` writes the answer with 200 and, when the writer fails, the code `internal` with a message that starts as N3 says. `decode_response` reads the answer only with the status 200 and an `ErrorBody` with every other status; the body decides | Holds. Cases 31 to 37 |
| W1, W2, who calls | `access.rs` | `Caller::Local { uid }` with the derives of section 5 and no JSON form. Three levels in rising order with the three texts | Holds. Cases 38, 39 |
| H1 to H3, the backend | `backend.rs` | `Handle<C>` with one `async fn` and no attribute; `RunBackend` with the seven bounds and the blanket implementation. No `Send` bound anywhere | Holds. Cases 40 to 43 |
| V1 to V7, the run views | `run.rs` | `list_order` compares the run ids in reverse, then the space, then the workflow. `RunSummary::new` takes the six members of the state and the four of the context and compares nothing; `cancel_requested` is “any request of the kind cancel”. `RunDetail::new` puts the states into a map by key (so the later of two wins), writes one view for every step of the workflow in its order, then the remaining states in the order of the keys with empty `needs`. Members that may be absent are `Option` with `default` and `skip_serializing_if`; every list, set and map has no `serde` attribute, which is the required form | Holds. Cases 44 to 56 |
| Q1 to Q9, the run requests | `requests.rs`, `log.rs` | `params` is the one member in the optional form; a private reader refuses a name that occurs twice and, being a map reader, `null`. `limit` and `max_bytes` are `Option<NonZeroU32>`, `attempt` is `Option<u32>`, `active` is `Option<bool>`. The two `validate` functions have the rules, the order and the exact messages of Q6 and Q7. Every request has `deny_unknown_fields` | Holds. Cases 57 to 67 |
| L1 to L7, the log answer and `LogBudget` | `log.rs` | The four limits have the values of L1. `log_entry_bytes` is the prefix, the text and 1 for a line, and 43 plus the two digit counts for a note, with saturating arithmetic. `LogBudget::new` takes the default for `None` and the smaller of the number and the maximum otherwise. `take` refuses after a refusal, takes below the entry limit when the entry is the first one or fits the bytes, and changes no number when it refuses | Holds. Cases 68 to 77 |
| K1 to K6, schemas | The derives; `requests.rs`, `log.rs` | Every schema is derived. The seven `schemars` attributes are the three kinds of D19 (`maximum` four times, `minLength` once, `dependentRequired` twice). A probe printed the schemas of the start, list and log requests and of `ErrorBody`: closed objects, a description on every member, the bounds at the members | Holds. Cases 78 to 82 |
| G1 to G3 | The whole folder | No function can panic: slices are taken with `get`, numbers are added with `saturating_add`, and the two writers have a fallback. No input or output, no clock, no environment variable, no Tokio | Holds. Cases 30, 69, 83, 84 |
| X1 to X6 | The diff | See the next two sections | Holds |

Points that no acceptance case fixes were checked with a probe in the scratch copy (`target/code-review-1/probe.log`). A workflow that lists a step id twice gives two views with the state of that key: item 1 of V5 asks for one view for every step of `workflow.steps`, and the developer’s notes name this choice. An empty body and `{}` give the same message for a start request (R3). `18446744073709551616` as a parameter value is read and written back as `1.8446744073709552e+19` (the last clause of Q4, which no case checks: finding 21 of design review 2). `params` as a list or as `null` is refused. An answer with characters after the object, and an answer with the status 204 and no body, give `ResponseError::Malformed`. The message of N3 goes on with the text of the `serde_json` error (`codec.rs`, line 60); N3 fixes only its start.

Behaviour that the specification does not ask for: none. The fixed body that `encode_error` would return if `serde_json` failed on an `ErrorBody` is reached by no input; it is there because the code may not `unwrap`, and it reads as an `ErrorBody` with the code `internal`.

## The two changes outside the folder

- **Root `Cargo.toml`.** `git diff origin/main...HEAD -- Cargo.toml` removes one line and adds one: the line of `serde_json`, now `serde_json = { version = "1.0.157", default-features = false, features = ["std", "float_roundtrip"] }`, which is the line of section 3 character for character. `Cargo.lock` is unchanged.
- **`CLAUDE.md`.** `git diff origin/main...HEAD -- CLAUDE.md` changes lines 107 and 108, the items “Serialization” and “Contracts” of “Technical decisions”, and nothing else. The comparison was made by a script and not by eye: it takes `CLAUDE.md` of the merge base, inserts the two block quotes of section 3 of `spec.md` after “with `serde_json`.” and after “so that files come out in a stable order.”, each with one space before and one after, and compares the result with `CLAUDE.md` of the branch. The two files are equal byte for byte. Each anchor occurs once in the file, the first insertion is one sentence and the second has eight, and neither holds a character outside ASCII.

Rules K1 to K4 of 010: nothing outside `src/api/` is touched in the crate, `src/lib.rs` and the manifest of the crate are as on main, and nothing of `api` is re-exported from the crate root. The edit of the root manifest is the one that section 3 of this specification makes, as a contracts task.

## The reviewer cases, the unit case and the command cases

| Case | Kind | What I did | Result |
| --- | --- | --- | --- |
| 2 | R | Read `mod.rs`: eight `mod` lines without `pub` and `#[cfg(test)] mod tests`, then eight `pub use` lines. Case 1 imports all 46 names from `pero_contracts::api` and compiles. `git diff origin/main...HEAD -- crates/pero-contracts/src/lib.rs` is empty | Holds |
| 85 | R | Searched the nine files outside `tests.rs` for `unwrap`, `expect`, `panic`, `todo!`, `unimplemented!`, `unreachable!`, `println`, `eprintln`, `dbg!`, `unsafe`, `tokio`, `std::fs`, `std::env`, `std::time`, `std::net`, `std::io`, `std::process`: the only hits are four `unwrap_or`. Read every function for a hidden panic (indexing, arithmetic, slicing). Looked for `non_exhaustive` and for `allow(`: none in the folder | Holds |
| 86 | R | Listed every `pub struct` with the attribute lines above it: the 17 structs with a JSON form have `deny_unknown_fields`; `CommandInfo` and `LogBudget` have no JSON form. The seven request types derive `JsonSchema`. Listed every `schemars(` attribute: seven, all `extend`, of the three kinds of D19. `COMMANDS` has the seven commands | Holds |
| 87 | R | A script took every documentation comment of the code blocks of section 5 (152 items) and compared it with the comment of the same item in the code. All 39 comments of the seven request types and their members are word for word those of section 5. Of the other items, two are reworded (`COMMANDS` and `ErrorCode`, finding 4) and eight have a further paragraph after the sentence of section 5 (`route`, `decode_request`, `encode_response`, `decode_response`, `RunSummary::new`, `RunDetail::new`, `log_entry_bytes`, `LogBudget::take`); every one says what its statements say. The module documentation has the protocol of section 5.1, what the server does with a request (S1 to S6), the order of the checks of a backend (B1 to B6, B8) and the table of the eleven codes. Everything is in English | Holds, with finding 4 |
| 88 | U | `api::tests::case_88_a_float_reads_back_as_written` reads the body of the case with `decode_request::<RunStartRequest>` and compares what `serde_json::to_string` writes with the body. In the scratch copy, with the feature taken out of the root manifest and the crate built alone (`cargo test -p pero-contracts --lib -- case_88_`), the test fails with `{"a":902233.914176318,"b":0.102}`: exactly what the case says | It shows what the case asks |
| 89 | C | `cargo test -p pero-contracts --lib --locked -- case_88_` lists `test api::tests::case_88_a_float_reads_back_as_written ... ok`, one passed. `cargo tree -p pero-contracts -e features -i serde_json --locked` holds `serde_json feature "float_roundtrip"` | Holds |
| 92 | C | `scripts/check.sh` | Exit 0, “all checks passed” |
| 93 | C | The two diffs of the section above | Holds |
| 94 | C | `git diff --name-only origin/main...HEAD`: `CLAUDE.md`, `Cargo.toml`, `docs/open-questions.md`, ten files under `crates/pero-contracts/src/api/`, 16 under `tests/acceptance/tests/contracts_api/`, five under `tasks/013-contracts-api/` | Holds |

A note on case 88 for whoever runs it later: in a build of the whole workspace, as `scripts/check.sh` makes it, `jsonschema` turns `float_roundtrip` on whatever the workspace list says, so there the unit test cannot fail. Only the build of the crate alone (case 89) and case 90, which reads the manifest, guard the line.

## The frozen acceptance tests

The 16 files are byte for byte those of commit 6d4a04b. The example texts of section 8 of the specification are in `support.rs` as they stand in the specification (20 of 20 blocks, compared by a script). All 85 tests pass.

They are met honestly. The code has no branch, constant or message that exists for a test input: every constant in it is one that a statement names (64 and 16 characters in P4 and P5, 43 bytes in L2, the limits of P1, Q6 and L1), and every message is built from the request, not matched against one. No test was changed, skipped or made easier by the developer.

## Mutants

A copy of the sources lies in `target/code-review-1/mw/`. One change at a time was made there, never in the worktree, and `cargo test -p pero-contracts -p pero-acceptance --lib --test contracts_api` was run on it: the 143 unit tests of the crate and the 85 acceptance tests. 169 mutants: 159 are caught, each by at least one acceptance test, and 10 are not.

The ten that no test catches:

| Mutant | What it shows | Where it goes |
| --- | --- | --- |
| R33, R34 | No step state of section 8 has `reused_from` or `retry_at`, so a view that drops them passes | Finding 5 |
| R30 | Every test builds the views from the one context of section 8, whose `run_attempt` is 1 | Finding 5 |
| R15 | No test writes a summary without `ended_at` and looks at the text | Finding 5 |
| R08 | Case 46 has a resume request followed by a cancel request, and not the other order | Finding 5 |
| R02 | The six addresses of section 8 sort the same way by space and then workflow as by workflow and then space | Finding 5 |
| C13 | Case 3 has no name with white space at its ends | Finding 5 |
| L29 | Case 64 has no search that is only white space | Finding 5 |
| D18 | Case 22 looks for the word `space` in the message of an empty body and does not compare it with the message for `{}` | Finding 5 |
| X03 | Case 91 looks only for the text `float_roundtrip` in `CLAUDE.md`. That is how `test-cases.md` defines it: the word for word comparison is case 93, a command case, which this review made by script | No finding |

All mutants, by file. In the column “Statement”, V5.1 to V5.3 are items 1 to 3 of statement V5. “1 unit test” means that one unit test of `api::tests` failed as well, and so on.

| Mutant | File | Statement | What the mutant does | Caught by |
| --- | --- | --- | --- | --- |
| C01 | command.rs | P4 | route shows 65 characters of the target | case 6 |
| C02 | command.rs | P5 | route shows 17 characters of the method | case 7; 1 unit test |
| C03 | command.rs | P5 | the method is compared without case | case 7 |
| C04 | command.rs | P4 | the target is trimmed | case 5 |
| C05 | command.rs | P4 | a query is cut off the target | case 5 |
| C06 | command.rs | C6/P4 | command() folds the case | cases 5, 13 |
| C07 | command.rs | C4 | run_list and run_show swapped in COMMANDS | case 11; 1 unit test |
| C08 | command.rs | C3 | response_schema gives the request schema | cases 10, 11; 1 unit test |
| C09 | command.rs | P1/R2 | MAX_REQUEST_BYTES one larger | cases 1, 20, 21, 27; 1 unit test |
| C10 | command.rs | P4 | the method is checked before the target | case 5; 1 unit test |
| C11 | command.rs | P4 | a trailing slash is dropped | case 5 |
| C12 | command.rs | P4 | first_chars counts bytes | cases 6, 7; 1 unit test |
| C13 | command.rs | P2 | command_path trims the name | **not caught** |
| C14 | command.rs | C3 | CommandInfo::of inverts read_only | cases 10, 11; 1 unit test |
| C15 | command.rs | P1 | STATUS_OK is 201 | cases 1, 32, 33, 34, 35, 36, 42, 43; 1 unit test |
| C16 | command.rs | C5/P3 | command() does not find the last entry of the table | cases 4, 12, 43; 1 unit test |
| D01 | codec.rs | R2 | a body of exactly the limit is too large | case 21; 1 unit test |
| D02 | codec.rs | R3 | an empty body is not read as {} | cases 22, 30, 43; 1 unit test |
| D03 | codec.rs | R4 | a body that is not an object goes to serde_json | cases 23, 27; 1 unit test |
| D04 | codec.rs | R4 | a byte order mark is passed over | case 23; 1 unit test |
| D05 | codec.rs | R6 | validate is not called | cases 26, 27, 42, 62, 64, 81; 1 unit test |
| D06 | codec.rs | R1 | too_large only after the object check | cases 20, 27; 1 unit test |
| D07 | codec.rs | R6 | the error of validate is wrapped again | cases 26, 27, 42, 62, 64; 1 unit test |
| D08 | codec.rs | R8 | the message of a refused request is not cut | case 29; 1 unit test |
| D09 | codec.rs | N3 | the message of N3 has another start | case 33 |
| D10 | codec.rs | N4/N5 | every 2xx status is read as a success | case 35 |
| D11 | codec.rs | N4 | status 200 with an error body gives the error | case 34; 1 unit test |
| D12 | codec.rs | N5 | the status is compared with the code | case 35 |
| D13 | codec.rs | R4 | a body of white space is read as {} | case 23; 1 unit test |
| D14 | codec.rs | N3 | N3 answers bad_request | case 33 |
| D15 | codec.rs | N1 | encode_error always answers 500 | cases 31, 36, 42, 43; 1 unit test |
| D16 | codec.rs | N5 | another status with the body of a success gives the answer | case 35 |
| D17 | codec.rs | R2 | another too_large message | case 20; 1 unit test |
| D18 | codec.rs | R3 | an empty body is read as an object with a space in it | **not caught** |
| E01 | error.rs | E1 | unknown_command has the status 400 | cases 5, 6, 15, 31, 36, 43; 1 unit test |
| E02 | error.rs | E1 | invalid has the status 400 | cases 15, 31, 36; 1 unit test |
| E03 | error.rs | E3 | ApiError::new cuts by bytes | cases 17, 84; 1 unit test |
| E04 | error.rs | E3 | ApiError::new keeps 513 characters | cases 6, 17, 29, 84; 3 unit tests |
| E05 | error.rs | E4 | ApiError takes unknown members | cases 18, 35, 82 |
| E06 | error.rs | E4 | ErrorBody takes unknown members | cases 18, 82 |
| E07 | error.rs | E1 | ALL has the last two codes swapped | case 15 |
| E08 | error.rs | E4 | ApiError writes message before code | cases 18, 19, 31; 1 unit test |
| E09 | error.rs | N7 | Malformed does not write the serde_json error | case 37; 1 unit test |
| E10 | error.rs | E1 | as_str of one code differs from its JSON text | case 15; 1 unit test |
| E11 | error.rs | N7 | Api writes more than the message | case 37 |
| E12 | error.rs | P1 | MAX_MESSAGE_CHARS is 511 | cases 1, 6, 17, 29, 84 |
| E13 | error.rs | E3 | ApiError writes the code before the message | cases 17, 37; 1 unit test |
| A01 | access.rs | W1 | Member orders below Reader | case 38; 1 unit test |
| A02 | access.rs | W1 | as_str of administrator is admin | case 38; 1 unit test |
| R01 | run.rs | V1 | list_order is oldest first | case 44 |
| R02 | run.rs | V1 | list_order compares the workflow before the space | **not caught** |
| R03 | run.rs | V1 | list_order ignores the workflow | case 44 |
| R04 | run.rs | V2 | the summary takes started_at from the context | case 46 |
| R05 | run.rs | V2 | the summary takes the space from the context | case 46 |
| R06 | run.rs | V2 | the summary takes the run id from the context | case 46 |
| R07 | run.rs | V2 | cancel_requested is true for any request | case 46; 1 unit test |
| R08 | run.rs | V2 | cancel_requested looks only at the last request | **not caught** |
| R09 | run.rs | V5.3 | of two states with one key the first is used | case 51; 1 unit test |
| R10 | run.rs | V5.2 | the other states are ordered by the text of the key | cases 48, 50, 53; 1 unit test |
| R11 | run.rs | V5.2 | a state of a step that the workflow lacks is dropped | cases 48, 50, 53; 1 unit test |
| R12 | run.rs | V5.1 | a step without a state has no needs | cases 48, 49, 53 |
| R13 | run.rs | V5.1 | a step with a state has no needs | cases 48, 51, 53; 1 unit test |
| R14 | run.rs | V4 | the detail has no requests | cases 48, 53 |
| R15 | run.rs | V6 | ended_at is written as null | **not caught** |
| R16 | run.rs | V6 | not_run is written as null | cases 49, 53, 55 |
| R17 | run.rs | V6 | invocation is written as null | cases 49, 53 |
| R18 | run.rs | V6 | needs may be missing | cases 54, 82 |
| R19 | run.rs | V6 | attempts may be missing | cases 54, 82 |
| R20 | run.rs | V6 | params of the detail may be missing | cases 54, 82 |
| R21 | run.rs | V6 | overridden may be missing | cases 54, 82 |
| R22 | run.rs | V6 | vars may be missing | cases 54, 82 |
| R23 | run.rs | V6 | requests may be missing | cases 54, 82 |
| R24 | run.rs | V6 | steps may be missing | cases 54, 82 |
| R25 | run.rs | V6 | empty vars are left out | case 56 |
| R26 | run.rs | V6/K6 | RunRef takes unknown members | case 82 |
| R27 | run.rs | V6/K6 | RunSummary takes unknown members | cases 54, 82 |
| R28 | run.rs | V6/K6 | StepView takes unknown members | cases 54, 82 |
| R29 | run.rs | V6/K6 | RunDetail takes unknown members | cases 54, 82 |
| R30 | run.rs | V4 | run_attempt is always 1 | **not caught** |
| R31 | run.rs | V5.1 | a step without a state is not_run | cases 48, 49, 50, 53; 1 unit test |
| R32 | run.rs | V3 | run_ref names the space as the workflow | case 47 |
| R33 | run.rs | V5.1 | the view of a state loses reused_from | **not caught** |
| R34 | run.rs | V5.1 | the view of a state loses retry_at | **not caught** |
| R35 | run.rs | V2 | the summary takes run_attempt as the workflow version | cases 32, 34, 45, 48, 53, 54 |
| R36 | run.rs | V2 | a run without an end gets its start as the end | case 84 |
| R37 | run.rs | V5.1 | the view of a state loses not_run | cases 48, 51, 53 |
| Q01 | requests.rs | Q4 | a parameter that occurs twice is read | case 59; 1 unit test |
| Q02 | requests.rs | Q2 | empty params are written | cases 57, 58; 1 unit test |
| Q03 | requests.rs | Q3 | params null is read as empty | case 58; 1 unit test |
| Q04 | requests.rs | C1 | run_start needs reader | case 8 |
| Q05 | requests.rs | C1 | run_cancel needs administrator | case 8 |
| Q06 | requests.rs | C1 | run_list is not read-only | case 8 |
| Q07 | requests.rs | C1 | run_rerun is read-only | case 8 |
| Q08 | requests.rs | C2 | run_list names no space | case 9 |
| Q09 | requests.rs | Q6 | run_list validate checks nothing | cases 27, 61, 62, 81; 1 unit test |
| Q10 | requests.rs | Q6 | effective_limit has no maximum | case 63 |
| Q11 | requests.rs | Q6 | active_only is true for Some(false) | case 63 |
| Q12 | requests.rs | K2 | limit of run_list has no maximum in the schema | case 79; 1 unit test |
| Q13 | requests.rs | K3 | run_list has no dependentRequired | cases 79, 80; 1 unit test |
| Q14 | requests.rs | Q6 | the default list limit is 51 | cases 1, 63 |
| Q15 | requests.rs | Q6 | another message of run_list validate | cases 27, 61, 62; 1 unit test |
| Q16 | requests.rs | V6 | next of the list answer is written as null | cases 53, 56; 1 unit test |
| Q17 | requests.rs | V6 | runs may be missing | cases 54, 82 |
| Q18 | requests.rs | Q2 | space of run_list is written as null | cases 57, 58 |
| Q19 | requests.rs | Q2 | workflow of run_list is written as null | cases 57, 58 |
| Q20 | requests.rs | Q2 | active of run_list is written as null | cases 57, 58 |
| Q21 | requests.rs | Q2 | limit of run_list is written as null | cases 57, 58 |
| Q22 | requests.rs | Q2 | after of run_list is written as null | cases 57, 58 |
| Q23 | requests.rs | Q6 | effective_limit without a limit is the maximum | case 63 |
| Q24 | requests.rs | Q4 | a parameter that is null is passed over | case 59 |
| Q25 | requests.rs | Q6 | MAX_RUN_LIST_LIMIT one larger | cases 1, 63 |
| Q26 | requests.rs | C1 | run_show needs member | case 8; 1 unit test |
| Q27 | requests.rs | C1 | run_show is not read-only | case 8 |
| Q28 | requests.rs | C1 | run_resume needs reader | case 8 |
| Q29 | requests.rs | C2 | run_start names no space | case 9 |
| Q30 | requests.rs | Q9/V6 | RunStartRequest takes unknown members | cases 24, 66, 78, 80 |
| Q31 | requests.rs | Q9/V6 | RunRerunRequest takes unknown members | cases 66, 78, 80 |
| Q32 | requests.rs | Q9/V6 | RunResumeRequest takes unknown members | cases 66, 78, 80 |
| Q33 | requests.rs | Q9/V6 | RunCancelRequest takes unknown members | cases 66, 78, 80 |
| Q34 | requests.rs | Q9/V6 | RunResponse takes unknown members | cases 34, 82 |
| Q35 | requests.rs | Q9/V6 | RunListRequest takes unknown members | cases 27, 29, 66, 78, 80 |
| Q36 | requests.rs | Q9/V6 | RunListResponse takes unknown members | cases 54, 82 |
| Q37 | requests.rs | Q9/V6 | RunShowRequest takes unknown members | cases 66, 78, 80 |
| L01 | log.rs | Q7 | run_log validate checks the search first | case 64 |
| L02 | log.rs | Q7 | an empty search is read | case 64 |
| L03 | log.rs | Q7 | after without attempt is read | cases 64, 81 |
| L04 | log.rs | L2 | a note counts one byte more | cases 68, 69, 77; 1 unit test |
| L05 | log.rs | L2 | a line is counted in characters | case 68 |
| L06 | log.rs | L3 | the entry limit has no maximum | cases 70, 77; 1 unit test |
| L07 | log.rs | L3 | the byte limit has no maximum | cases 70, 76; 1 unit test |
| L08 | log.rs | L4 | an entry that fills the bytes exactly is refused | case 72; 1 unit test |
| L09 | log.rs | L5 | the first entry is refused when it is too large | case 73; 1 unit test |
| L10 | log.rs | L4 | a budget takes again after a refusal | case 74; 1 unit test |
| L11 | log.rs | L4 | one entry more than the limit | cases 71, 77 |
| L12 | log.rs | L6 | LogItem writes the entry first | cases 53, 75 |
| L13 | log.rs | V6 | entries may be missing | cases 54, 82 |
| L14 | log.rs | K2 | search has no minLength | cases 79, 80; 1 unit test |
| L15 | log.rs | K3 | run_log has no dependentRequired | cases 79, 80; 1 unit test |
| L16 | log.rs | L1 | the default entry limit is 201 | cases 1, 70 |
| L17 | log.rs | L2 | the number 0 has no digit | case 69; 1 unit test |
| L18 | log.rs | L2 | a line longer than an entry holds is counted as the longest | case 69; 1 unit test |
| L19 | log.rs | L4 | a refusal still counts the bytes | cases 71, 72, 73, 74, 76, 77; 1 unit test |
| L20 | log.rs | L1 | MAX_LOG_BYTES one larger | cases 1, 70 |
| L21 | log.rs | C1 | run_log needs member | case 8 |
| L22 | log.rs | L3 | no entry limit means the maximum | case 70; 1 unit test |
| L23 | log.rs | L3 | LogBudget::of ignores max_bytes | case 70 |
| L24 | log.rs | L4 | bytes never exceeds max_bytes | case 73; 1 unit test |
| L25 | log.rs | C2 | run_log names no space | case 9 |
| L26 | log.rs | L2 | a line is counted without its line feed | cases 68, 69, 71, 72, 73, 74, 76, 77; 2 unit tests |
| L27 | log.rs | L3 | no byte limit means the maximum | case 70; 1 unit test |
| L28 | log.rs | L2 | the digits of bytes are counted twice | cases 68, 77; 1 unit test |
| L29 | log.rs | Q7 | a search of white space is refused | **not caught** |
| L30 | log.rs | Q2 | attempt of run_log is written as null | case 57 |
| L31 | log.rs | Q2 | after of run_log is written as null | case 57 |
| L32 | log.rs | Q2 | search of run_log is written as null | case 57 |
| L33 | log.rs | Q2 | limit of run_log is written as null | case 57 |
| L34 | log.rs | Q2 | max_bytes of run_log is written as null | case 57 |
| L40 | log.rs | K2 | attempt of run_log has no maximum in the schema | case 79; 1 unit test |
| L41 | log.rs | K2 | limit of run_log has no maximum in the schema | case 79 |
| L42 | log.rs | K2 | max_bytes of run_log has no maximum in the schema | case 79; 1 unit test |
| L50 | log.rs | Q9/V6 | RunLogRequest takes unknown members | cases 66, 78, 80 |
| L51 | log.rs | Q9/V6 | LogItem takes unknown members | cases 54, 75, 82 |
| L52 | log.rs | Q9/V6 | RunLogResponse takes unknown members | cases 54, 82 |
| L60 | log.rs | L1 | MAX_LOG_LIMIT one larger | cases 1, 70, 77 |
| L61 | log.rs | L1 | DEFAULT_LOG_BYTES one larger | cases 1, 70 |
| L62 | log.rs | C1 | run_log is not read-only | case 8 |
| X01 | outside the folder | X2/X3 | serde_json without float_roundtrip | case 90 |
| X02 | outside the folder | X4 | CLAUDE.md without the first insertion | case 91 |
| X03 | outside the folder | X4 | CLAUDE.md without the last sentence of the second insertion | **not caught** |

## Findings

### 1. P3: a unit test fixes the number of commands

- Where: `crates/pero-contracts/src/api/tests.rs`, lines 109 to 122, the test `the_table_holds_the_seven_run_commands_in_order`.
- Reference: statement C4 (“No statement says how many entries `COMMANDS` has or which names the later entries have: 016 appends to it”); finding 7 of design review 1, which took the same freeze out of the specification.

The test compares the names of the whole of `COMMANDS` with the seven names, so it fails as soon as 016 appends its first command. It should look at the first seven entries, as acceptance case 11 does.

### 2. P3: the request prefix is written in two functions

- Where: `crates/pero-contracts/src/api/codec.rs`, lines 15 to 20 (`not_valid`), and `crates/pero-contracts/src/api/requests.rs`, lines 19 to 24 (`rule_broken`).
- Reference: section 6 of the specification, which defines “the request prefix”; statements R4 to R6, Q6 and Q7.

Both functions build `the request of NAME is not valid: ` with the same `format!` and the same code. The text is part of the contract, so one function should own it, and the other two modules should call that one.

### 3. P3: `RunDetail::new` copies states that it owns

- Where: `crates/pero-contracts/src/api/run.rs`, lines 209 to 217; the copy is on line 213.
- Reference: section 5.7 (the function takes `steps: Vec<StepState>` by value); `CLAUDE.md`, “Design rules”, the lightness budget.

Every state of a step of the workflow is cloned out of the map (`step_state.clone()`), with its attempts and the environment map of its invocation, and the original is then dropped. Only a step id that the workflow lists a second time needs a copy; the first use can take the state out of the map. One `run_show` pays this once per step, so it is small.

### 4. P3: two comments point to a table that their reader does not have

- Where: `crates/pero-contracts/src/api/error.rs`, lines 11 and 12 (`ErrorCode`), and `crates/pero-contracts/src/api/command.rs`, lines 88 and 89 (`COMMANDS`).
- Reference: statement X6; decision D19 (a documentation comment becomes the `description` of the published schema).

Section 5 says “the table below” in both places. The comment of `ErrorCode` now says “The table of the module documentation”, and it is also the `description` of `ErrorCode` in the published schema of `ErrorBody`, where an agent has no module documentation. The comment of `COMMANDS` says “the table of the specification”, which a reader of the generated documentation does not have; the module documentation names the commands in a paragraph and could hold that table.

### 5. P3: nine mutants pass the tests

- Where: `tests/acceptance/tests/contracts_api/views.rs` (lines 34 to 43, 106, 173, 194, 322), `protocol.rs` (line 34), `requests.rs` (line 249), `decode.rs` (line 66); the inputs and the table of addresses in section 8 of the specification.
- Reference: statements V5, item 1 (R33, R34), V4 (R30), V6 (R15), V2 (R08), V1 (R02), P2 (C13), Q7 (L29) and R3 (D18); `CLAUDE.md`, “Tests” (the acceptance tests are frozen, and a change goes through specification review).

The code is right in all nine places; the tests would not notice if it stopped being so. The level is P3 and not P2 for three reasons: each place is one member that is copied or one comparison, and it reads straight off its statement; none of the nine would lose data or let a caller see what it may not; and the gaps come from the examples of section 8, which the frozen tests follow, so they are not a flaw of the developer’s work. What each gap needs:

- A step state with `reused_from` and one with `retry_at` among the inputs of section 8, or in a case of their own. Of the nine this lets the most through: a `run_show` answer that no longer says which run a reused step points to.
- A second context with `run_attempt` other than 1, and with it a trigger, an actor and a workflow version other than those of `CTX`.
- A summary of a run that has not ended, written and compared as text.
- A state with a cancel request followed by a resume request.
- A seventh address in the table of section 8 that tells the two orders apart, for example the run `2026-12-10T03-00-02Z_k7f2` in the space `b` with the workflow `a`.
- `command_path(" x ")`; a log request with the search `" "`; the message of an empty body compared with the message of `{}`.

The frozen tests are not the developer’s to change. Until the acceptance test author adds these cases through specification review, unit tests in `api/tests.rs` can close the same gaps.

## Not findings, for the record

- Finding 6 of design review 1 stands as it was recorded in assumption A3: `ApiError` is a struct of a code and a message, as section 5.3 specifies, and not an error enum. The code follows the specification.
- A message of `decode_request` repeats a part of the request, because it holds the text of the `serde_json` error. No request of the run group carries a secret value: parameters are recorded in the run context in the clear.
- The descriptions in the schemas hold a line feed where the documentation comment wraps (`probe.log`). That is how `schemars` writes a comment of more than one line; no statement asks for another form.

## Scratch files

- `target/code-review-1/` in the worktree, about 2.6 MB: the logs of the checks, `mutants.jsonl` and `mutant-table.md`, `probe.log`, and the scratch copy of the sources in `mw/`. The build output of the scratch copy, 2.2 GB, was removed with `cargo clean --manifest-path target/code-review-1/mw/Cargo.toml`. The folder lies inside the ignored `target/` folder, and `cargo clean` at the root of the worktree removes it.
- `/private/tmp/claude-502/s/192299795534/scratchpad/cr1/` in the system temp directory: six Python scripts of this review, the probe test `probe_cr1.rs` and a `__pycache__` folder. Only `rm` can delete them, so they stay; the path is recorded in `notes.md`.
- The tracked files of the worktree are as committed: nothing but this file and one section of `notes.md` was written.
