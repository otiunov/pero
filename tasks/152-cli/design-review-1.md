Verdict: approved

# 152-cli: design review 1

Reviewed: `tasks/152-cli/spec.md` and `tasks/152-cli/test-cases.md` of design iteration 1 (commit `7e8b89a`), with `tasks/152-cli/notes.md`, the section `## 152-cli` of `docs/open-questions.md` and the four markers of D18. Read against `CLAUDE.md`, the concept (“API and MCP”, “Investigation commands”, “Spaces and sources”, “Pausing a workflow”, “Agents working at the same time”, “Secrets”, “Implementation stages”), the merged code of `crates/pero-api` and `crates/pero`, the types of `pero_contracts::api`, the harness in `tests/acceptance/src/`, and the notes that 013, 016, 020, 021, 023, 024, 030, 130, 134, 150, 151, 154, 155, 156, 158, 159, 220 and 221 hand to 152.

No P0, P1 or P2 finding is open. Ten P3 findings go to the backlog. Two rows of the proposed split change: 171 loses its dependency on 163, and 172 gains one on 166.

## Findings

**P3-1. Nobody is told that the daemon must name the version text of the client.** `spec.md`, 5.1 (`VERSION`), V3 and section 13; 016, B35 (“A client and a daemon of the same build have the same version text”). `VERSION` is `env!("CARGO_PKG_VERSION")` of `pero-api`, and its comment says that a daemon of the same build names the same text. The stub does (`DEFAULT_VERSION`); the daemon of 300 is not told. A daemon that named another text for the same build, a text with a commit in it for example, would make every answer that does not read end with “so the daemon has to be restarted”. Resolve: one sentence for 300 in section 13, that `daemon_status` of the daemon names `pero_api::cli::VERSION`. A second sentence is worth having: while the version of the workspace stays `0.1.0`, builds of different days carry one text, so the check says nothing in development; that is correct and not a fault.

**P3-2. `Unreadable` and `OtherVersion` keep their cause in a field and not as `#[source]`.** `spec.md`, 5.2; `CLAUDE.md`, “Errors” (“the cause kept as `#[source]`”). The reason is written (013, N7 puts the text of the cause into the `Display` of `Malformed` and into its source), the cause stays typed and is in the text once, and the merged `pero_workflow::FileError::Read` has the same form with the same kind of written reason. So I read `Unreadable` as inside the decision, and `OtherVersion` as one step beyond it, because its text has words of its own. It does not block. Resolve: the small contracts task that section 13 and the entry for the person in `docs/open-questions.md` describe; once the cause stands in one place of `Malformed`, both variants can keep it as `#[source]`. Case 41 (“holds the text of the `serde_json` error once”) fails on that day and says so.

**P3-3. V5 has no acceptance case for the second request of a reload.** `spec.md`, V5 and RL5; `test-cases.md`, cases 38, 46 and 61. V5 names two requests by name, the `daemon_status` of `pero status` and that of RL5. The first has case 46. The second is asked only with `internal` (case 38) and read by the reviewer (case 61); the seeded fault 67 does not show a path that misses the check there. Resolve with one case that follows from V5 and RL5 as they stand: `canned` with `daemon_reload` → 200 `NONE` and `daemon_status` → 200 `OTHER`; `reload` gives `Err(CliError::OtherVersion { .. })`, nothing written, `L` of it is the text of the `decode_response` error of `daemon_status` for `OTHER` followed by `TAIL`, and the requests are `daemon_reload`, `daemon_status`, `daemon_status`. The acceptance test author may write it from the statements.

**P3-4. E1 names `Transport`, and no case of a command reaches it.** `spec.md`, E1; `test-cases.md`, case 13. Only `Connect` has a case. `Transport` is held by the client cases of 150 and passes through a command unchanged; a case of a command would need a listener that accepts and closes, which `Canned` is not. Backlog, or one line in the reading case 59.

**P3-5. Case 7 compares two defaults of the stub as literals.** `test-cases.md`, case 7 and “What an acceptance case may check”; 154. Lines 1 and 2 are formatted from `DEFAULT_VERSION` and `DEFAULT_STEPS`, while the row of the space holds `UTC` and `on` as literals: `DEFAULT_TIMEZONE` and the default of the seed for schedules. Both are defaults of a fixture and not behaviour that a daemon may have otherwise, and my run confirms them, so nothing is wrong today; a change of the default in 154 would fail a frozen case of 152 without a fault of the CLI. Resolve: format the cell from `DEFAULT_TIMEZONE`, or say in the case that the two values are the defaults of the seed.

**P3-6. “A cell is never empty” is stated and nothing makes it so.** `spec.md`, 5.4 and 5.5. `version` and `timezone` of `DaemonStatus` are plain strings. An empty `version` gives the line `daemon version ` with a space at its end, and an empty `timezone` a blank cell. No daemon gives either. Resolve: say what stands for an empty text, `-` as for the parent for example, or say that the rule assumes texts that are not empty.

**P3-7. Two corners of 5.7 have no case.** `spec.md`, 5.7, part 4. An entry with a version and without a workflow has the tail `version <n>` alone by the rule; no case shows it, and no daemon gives it. Case 39 (b) prints `not managed through its folder` for a folder-managed space in which the caller is a reader; `test-cases.md` says itself that no daemon gives that answer. Backlog.

**P3-8. “Side by side” has a price that section 11 does not name.** `spec.md`, sections 11 and 13; `CLAUDE.md`, “Push once per task”. The slices 167 to 171 do not depend on one another, and that is right. Each of them adds a module line and public names to `crates/pero-api/src/cli/mod.rs` and a module line to the tests, and by section 13 some add a variant to `CliError`: neighbouring lines of one file. The second and every later publish meets the earlier ones there, and `CLAUDE.md` counts a conflict at the update with main as a finding that sends the task back to development. This is for the main session and not a flaw of the specification: order the publishes, and have a later slice take main in before its code review.

**P3-9. The note for 166 about the error line covers commands that have frozen cases.** `spec.md`, D9 and section 13 (“for every command of the binary”). Frozen cases of 020 and 233 look at the error line of `pero daemon`, `pero run`, `pero prune` and `pero wrapper`. The chains of the configuration errors are held to one line by cases of their own (130, case 52; 132, case 63), so `safe_text` should change nothing there, but I did not read every frozen line, and the design of 166 has to before it takes the note as written. The note binds nothing in this task.

**P3-10. D17 and case 64 cite 027, section 12, which is not on main.** `spec.md`, D17 and section 7; `test-cases.md`, case 64. 027 is in work on its own branch. The rule that the cases of 152 keep, that the binary is started only through `Sandbox::pero`, is written out in section 7 and holds whether 027 merges or not, so nothing is missing; a reader of this branch cannot follow the reference. No change asked.

## Rulings on the nine points

### 1. The split

152 itself fits one pull request: five argument types, five functions of which four are new, four error variants, one client function and the text rules, in `crates/pero-api` alone, with an acceptance target of 52 cases of which most are a body and one comparison.

| Row | Ruling | Depends on | One pull request |
| --- | --- | --- | --- |
| `166-cli-wire` (crate `pero`) | Confirm | 152 | Yes: four variants, the arms of `reads_config`, the error line through `safe_text`, and the process cases |
| `167-cli-run-changes` | Confirm | 152 | Yes; the conversion of a parameter is its largest part |
| `168-cli-runs` | Confirm | 152 | Yes |
| `169-cli-logs` | Confirm | 152 | Yes |
| `170-cli-workflows` | Confirm | 152 | Yes: five commands, of which three are one request and one line |
| `171-cli-check-apply` | Change | 152 alone | Yes |
| `172-cli-wire-rest` (crate `pero`) | Change | 166, and each of 167 to 171 that it wires | As one task it is at the limit: fourteen variants, each with its process cases. Cut it as the slices merge, into two or three tasks |
| `153-mcp` | Confirm | 152 alone | Not judged here |

- **171, the change.** Drop “and on 163 while the board has that task open”. Design review 1 of 221 wrote the row of 163 with the words “152 and 153 do not wait for it: 156 F2 already forbids their acceptance cases to rest on a shown statement”, and design review 2 of 221 kept it. The reason holds for the slice that took the apply over: 163 changes two `[shown]` statements of the stub, the cases of 171 may not rest on them, and the two tasks share no file (`crates/pero-api/src/stub/` and `crates/pero-api/src/cli/`). The design of 171 reads section 9 of the specification of 221.
- **172, the change.** Add 166. Both tasks write `crates/pero/src/main.rs`, and the form of an arm and of the error line is set by 166. A cut of 172 depends on 166 and on the slice that it wires.
- **169 and the harness.** The command of 169 is not in the binary before 172, so its cases follow a log in the test process with a `ManualClock`, and 169 needs no change of the harness. The way to act while a `pero` process runs is needed by the cut of 172 that wires `pero logs`. It is a change of `tests/acceptance/src/` and so a task of its own, proposed by that design and ruled by its review.
- **166.** Its design checks the frozen error lines first (P3-9). Start it right after 152 merges: until then four public functions have no caller in the product.
- **What no row covers.** (a) The variant for `pero mcp` in the binary: the design of 153 proposes it, as 160 did with 162. (b) The change of the harness for a followed log as a process, above. (c) The contracts task for the doubled text of `Malformed` (P3-2): it is an entry for the person and no row needs it. (d) The sentence for 300 about the version text (P3-1). The configuration of the clients is 300 and has its row.

### 2. Whether the slice works without 166

Yes. Every behaviour statement of section 6 is held in the test process, through `Served` with the stub engine or with `Canned`, and `pero run --json` through the binary, which has `RunArgs` already. No statement of this task needs a variant of the binary.

What reaches a user only with 166, each named in 5.9, 11 or 13 and none left between the two tasks: the four commands themselves; the exit code 1 of a rejected reload at the level of the process, with its entries on standard output; the code 2 and the help of the four; the arms of `reads_config` and `--config`; and the second half of D9, the error line through `safe_text`. Until 166 a message of the daemon that held a control character reaches the terminal in the error line of `pero run`, as it does today; 152 makes that no worse.

### 3. The `clap` development dependency

It is within “Dependencies” of `CLAUDE.md`. `clap` is in `[workspace.dependencies]`; the line is `clap = { workspace = true }`, the form that `pero-api`, `pero-ops` and `pero` use; it is listed by the task that first uses it in that crate; it is not a crate outside the list, so it needs no further reason; it adds nothing to the build, because the same features are built for three product crates; and a development dependency of the test crate does not touch the lightness budget. Accepted. The fallback of section 7 is not used. The wrapper `Line<A>` stays in `support.rs` of the target.

### 4. The markers in three merged specifications

They are what ruling 4 of design review 1 of 159 asked. There are four, at the four places of its finding F1: `tasks/151-api-runs/spec.md`, section 7, the row “013, B7”, and section 12, the note for 152 and 153; `tasks/154-api-stub/spec.md`, section 7, the row “013, B7”; `tasks/158-api-stub-run-log/spec.md`, section 7, the row “013, B7”. Each begins “(Text of 159:” and says that the stub answers `internal` in one case, ID3 of 159. Two carry one more sentence inside the parenthesis, “A test of a client names the constant and not its value.” and “It still answers none for a log.”; both are true of the merged code. The diff has added words only: no sentence that stood there, no statement and no test case changed, and no `test-cases.md` of those tasks is touched.

### 5. The assumptions

The concept names the API commands and says that the CLI only translates requests to it. It names no command line beyond `pero check`, `pero apply`, `pero prune`, `pero install`, `pero ui` and `pero mcp`, no output and no exit code. So it decides almost none of A1 to A14; each is recorded in `docs/open-questions.md`, and none contradicts it.

- **A1, `--json` is the answer of the API command.** Not decided by the concept. It is the simplest machine output there is: the answer types are contracts, and the concept already says that the API “can be called with curl”. Accepted.
- **A2, the exit codes 0, 1 and 2.** Not decided by the concept; decided by `CLAUDE.md`, “Commands”, which asks a command that needs more to define them. No command of this slice needs more. The entry for the person says what a script cannot tell apart. Accepted.
- **A6, “no space was reloaded” ends with 0.** Not decided by the concept. 016 calls that answer a success (B21, B38) and asks the CLI to say so; nothing was rejected, and the code 1 is kept for a rejected entry (016 and 023). Accepted. That a failed second request fails the command although the reload took effect is stated, and a second reload is harmless (016, B41).
- **A3, the error line is the message of the daemon.** Not decided by the concept. 013 makes the message the sentence for a person, and 020 (A11) fixed the line as `pero: ` and the chain. Simplest. Accepted.
- **A8, the check of the version through `daemon_status`.** Not decided by the concept. It is what 016 asks of 152, word for word, “and that the daemon has to be restarted” included. Accepted, with P3-1.
- **A10, no option for the socket.** Decided by `CLAUDE.md`, “Settings”: a setting comes from the file and from `PERO_DAEMON_SOCKET`. An option would be a fourth source. Accepted.
- **A9, the names, `pero unpause` among them.** Not decided. The concept uses one word for two commands: “pause and resume the schedule” and, for a run that needs attention, “resume”. A flat CLI has to rename one of them, and the reason given for renaming the schedule is sound. The name is fixed by the specification of 170 and not here; the entry for the person stays. Accepted as a start.
- **A4, A5, A7, the texts.** Not decided. The unsafe set is that of 220, checked over every code point. The text for a person is declared to be no interface, so a later task may change it. Accepted.
- **A11, the client halves and the root of the clone.** The concept decides that `pero apply` sends “the path of the clone it was run from” and that workflows live in `pero/` “at the root of the clone”; 016 leaves to 152 how the CLI finds it. The folder above `pero` agrees with both and with 134 (D5, D6), and the CLI learns nothing of git. One thing for the design of 171: for a file that is not directly in a folder named `pero` the assumption sends no root, while the words of the concept would also allow the current directory; 171 records its choice.
- **A12, the follow.** The concept decides the poll (“every one or two seconds”, no streaming connection); 2 seconds by the clock is inside it. The rest is for 169, with the entry for the person on retries.
- **A13, A14.** Points 1 and 3.

### 6. The command list of the concept

Every command of the table in “API and MCP” that is not marked for the second wave has one command in section 4 and one slice. Workflows: list (`workflows`), show (`workflow`), preflight check (`check`), apply and delete (`apply`, `delete`), pause and resume the schedule (`pause`, `unpause`). Runs: start with parameters (`run --param`), rerun from a step (`rerun --from`), resume, cancel, list (`runs`), show (`show`), step logs with tail, search and following (`logs --tail --search --follow`). Daemon: load and pools (`status`), reload files (`reload`), secret names (`secrets`), space variables (`vars`). These are the nineteen commands of `pero_contracts::api::COMMANDS`.

- **Nothing of a later wave:** no command or option for a draft, a period, statistics, a comparison of runs, `advise`, a token or an address.
- **Nothing invented:** `pero schema` is `workflow_schema` of 016. Every option stands for a member of a request type: `--from` for `from_step`, `--attempt` and `--search` for the members of those names, `--tail` for the `limit` of the log request, `--active` and `--limit` for those of `run_list`, `--source-root` and `--base-version` for those of a check and an apply. The concept names the last (“an option passes it when wanted”). `--follow` is the poll that the concept describes.
- **The audit record** has no command of its own and needs none: who started a run is in `run_show`, and who changed a workflow is in `workflow_show` and in the answer of an apply. 168, 170 and 171 print them.
- **Not covered by a row:** the list under point 1. `pero daemon`, `pero wrapper`, `pero prune`, `pero install`, `pero ui` and `pero mcp` belong to other tasks, as section 1 says.

### 7. The design rules

- **Thin client.** G1 and D4: a command gets a `Client`, reads no file and no environment variable and knows no layout. The second request of RL5 is an API request. `pero check` and `pero apply` of 171 read the one file that the person names, which is what the concept describes.
- **Printing.** Every function writes to the writer it is given, once (G2); the reading case 59 and the lint hold that no macro prints.
- **Time.** No command of this slice takes a clock or waits (E3). The follow of section 11 waits only through `clock.sleep`, and its test waits for `pending_sleeps()`, which is an event.
- **Secrets.** `pero secrets` prints the members of `SecretNamesResponse`, which holds a set of `SecretName` and no value; no answer of this slice can hold a secret value, and `--json` prints the same answer. The values that `pero vars` prints are the variables of a space, which the concept does not treat as secret. A name of a base type cannot hold an unsafe character, so printing it without `S` is right.

### 8. The test cases

- **Coverage.** Every statement of section 6 has a case, with the two gaps of P3-3 and P3-4.
- **The public interface.** Every case can be written from it: the functions of 5.1, `CliError`, `Client`, `Served`, `Sandbox::pero`, `within`, `http_request`, the seed of the stub and a `Dispatch` of the target. Every helper that the conventions name exists in the merged code.
- **Behaviour that only the stub has.** None. The cases against the stub compare an error with `msg`, the message that the same server gives to the same request; the findings they compare are texts that the case seeded (155, F3); cases 47 and 48 compare neither the status, nor the interval, nor a second start. Case 7 is P3-5.
- **The bodies.** All that are meant to read do, and in the order and form of the contract types.

What I checked by my own means, with an implementation of 5.4 to 5.7 that I wrote from the specification alone and that read its expected texts out of `test-cases.md` itself:

- The 8 fenced texts (cases 7, 8, 9, 11, 20, 23, 24, 26) are byte for byte what the rules give, and the `--json` texts of the cases 10, 11, 17, 19, 20, 21, 25 and 26 are `J` of the answer.
- The 6 fenced bodies read as their contract types, with the entries of a reload in the order of `DaemonReloadResponse::new`. For the five whose `--json` text a case compares (8, 11, 20, 23, 26), writing the value again gives the body character for character. Of the 16 different bodies that stand in a line, 9 answers read as their types and are written again as the same text, 1 reads as a request, and the 6 that are meant not to read do not.
- The lines of the cases 15, 16, 19, 27 to 34, 37 and 39, with the answers of the stub taken from its handlers.
- The error lines of the cases 40 to 46 and 51: the cause stands once in `M` and twice in the chain of today (013, N7 is real); `L` of `Unreadable` is `M`; `L` of `OtherVersion` is `M` and `TAIL`, and the message and `TAIL`; each of the eleven codes gives its message and nothing else.
- The stub: a seed without a user is accepted and answers `unauthenticated` (case 12); `ghost` is `not_found` and a reader is `forbidden`, never `unknown_command` or `bad_request` (cases 18, 35, 36, 49); `run_list` lists the run that `run_start` created (cases 47, 48). These are the two things that the designer read and did not run.
- The arguments of the cases 1 to 6, with `clap` 4.6 and the wrapper as the conventions write it.
- The unsafe set of 5.4 against the set of 220 over every code point: 76 characters, all below U+10000, so four digits are enough for `J`.

In all, 46 of the 52 acceptance cases had an expected text, a body or an answer checked, and none differs. Not among them: the cases 13, 14, 22, 38, 50 and 52.

### 9. Later compatibility

Read in `docs/later.md` only for tokens, the network port and the editor. Nothing closes a door.

- **Tokens and the port.** A command gets a `Client` and has no option for the socket, so a later address and token are added where the binary builds the client. With clients on other machines the sentence “the daemon has to be restarted” will want other words; it is a text for a person and no interface (D5).
- **`--json`.** It prints the answer of the API, so a member that a later contract adds appears without a change of the CLI. An error is not JSON today; writing it as JSON under `--json` later adds to standard error and breaks no script that reads the code.
- **Exit codes.** `CLAUDE.md` lets a command define more. Giving a failure a code of its own later changes 1 into another code that is not 0; the entry for the person names it.
- **The draft and runner levels.** `pero status` prints the level as the contract names it; a new level widens a column.

## For the roles that follow

- **Acceptance test author.** The `clap` line is accepted (point 3). The case of P3-3 follows from V5 and RL5 and may be written. The texts for a person are compared byte for byte, and where `test-cases.md` and the rule of 5.4 differ the rule holds; I found no difference.
- **Developer.** G2 means one `write_all` for each command, also for `pero run`, which writes its line in one piece from now on.

## What I ran

- A scratch crate under `target/dr1-152/proto/`, built offline against `crates/pero-api`, `crates/pero-contracts` and `crates/pero-platform` of this worktree: seven tests, all pass (`target/dr1-152/run-2.txt`). The first run failed in one assertion of my own test, which looked for a seeded message as a code span of its own; the design was not at fault.
- `git diff` of the design commit for the three merged specifications, word by word.
- Searches of the merged code and of the frozen acceptance targets for what the design relies on: the texts of `ClientError`, the `CommandError` of the binary, every use of `RunArgs` and `CliError` (only `crates/pero-api` and `crates/pero/src/main.rs`), and the frozen cases that start `pero run`.

## What I did not verify

- Nothing ran over a socket: `Served`, a `Canned` dispatch, the record of requests and the count of writes are read, not run.
- The binary was not started: the cases 47 to 52 as processes, their exit codes and their standard error are read against `crates/pero/src/main.rs`.
- `Client::daemon_version` does not exist yet; V1 is read against `pero_contracts::api::daemon_version`.
- That the acceptance crate builds with the `clap` line.
- The unit, reading, command and fault cases 53 to 67.
- `scripts/check.sh` was not run: the design changes no code.
- 027 was read from its branch, not from main.

## Left under `target/`

All ignored by git, none in the source tree:

- `target/dr1-152/proto/Cargo.toml`, `target/dr1-152/proto/Cargo.lock`, `target/dr1-152/proto/src/lib.rs`, `target/dr1-152/proto/src/tests.rs`
- `target/dr1-152/run-1.txt`, `target/dr1-152/run-2.txt`
- `target/dr1-152/027-spec.txt`, the specification of 027 as its branch has it

The build folder `target/dr1-152/build/` was cleared with `cargo clean` and is gone.
