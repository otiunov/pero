# 166-cli-wire: test cases

Written from `spec.md` of this folder. The statement numbers (CM, HP, WU, CF, EL, SO, RD, PH, WK) are those of its section 6.

## Kinds

| Kind | What | Who | Where |
| --- | --- | --- | --- |
| A | Acceptance: starts the real `pero` binary through the harness | Acceptance test author | `tests/acceptance/tests/cli_wire/` |
| U | Unit | Cases 28 to 30: acceptance test author, in `tests/acceptance/src/piped.rs`. Cases 31 to 37: developer, in `crates/pero/src/tests.rs` | |
| R | Reading | Code reviewer | The diff |
| C | Command | Named in the case | The task worktree, or a scratch copy under `target/` for a seeded fault |

Cases 1 to 27 are acceptance tests, 28 to 37 unit tests, 38 to 43 and 51 reading cases and 44 to 50 command cases. Case 51 was added in design 2 (design review 1, P3-1) and stands with the reading cases; it got the next free number, so that no other case changed its number.

## Rules for every acceptance case

- Every `pero` process is started through the harness: `Sandbox::pero`, `Sandbox::run`, `Sandbox::start_daemon`, `run_piped` or `run_closed_stdout`, with a command that `Sandbox::command` built. No file of the target names the executable or builds a `Command` of its own on it (WK5).
- No case starts `pero prune`, and no argument list of a case has `prune` as its first argument that does not begin with `-`.
- Time comes from the clock file of the sandbox (`PERO_TEST_CLOCK`). No case moves it, no case sleeps and none measures time. The only waits are those of the harness (`Sandbox::run`, `Served`, `Daemon`, `wait_for`, `run_piped`, `run_closed_stdout`), whose watchdog only ends a failing test.
- No network. The only sockets are Unix sockets at `sb.socket()`, in the temporary folder of the sandbox.
- No case lets the order of two events decide its result where nothing but a pause orders them. A thread of a case that stands in for the daemon reads a request whole, the head up to the empty line and then as many bytes of body as the `content-length` of the head names, before it answers or closes the connection. The client of `hyper` looks for the end of a connection before it writes its request, so a thread that closed first would sometimes be given no request (design review 1, P2-1). Case 14 is the only case with such a thread; every other server is `Served` or a `pero daemon` process, which read a request whole before they answer.
- No process is left behind: a daemon is ended by its case with `terminate`, a `Served` with `stop`, and a thread of a case is joined before the case ends.
- No case depends on the user that runs it, and none is skipped or ignored. Every case runs on Linux and on macOS.
- A text that only the model of the stub engine gives is not compared with a literal: a message of an error of the stub is `on.msg(name, body)`, the message that the same server gives to the same request (152, the rule of its target).
- Every name of a secret is made up, and no case has a value of a secret.

## Conventions

- `sb` is a `Sandbox::new()`. `socket` is the text of `sb.socket()`.
- `stub(seed)` and `canned(c)` serve the stub engine or a `Canned` on the socket of a new sandbox with `Served`, as in the target of 152; `on` is what they return, with `on.sb`, `on.msg`, `on.post` and `on.assert_requests`. A `Canned` answers a command with the status and the body that the case gives, answers every other command with an error `internal`, and records every request.
- `out = sb.pero(args)` is the exit code, the standard output and the standard error of `pero` with these arguments.
- `LINE(x)`: `out.stderr` is exactly `pero: `, `x` and one line feed.
- `STARTS(x)`: `out.stderr` starts with `pero: ` and `x`, and is one line in the sense of `ONE LINE`.
- `ONE LINE`: `out.stderr` ends with a line feed, holds exactly one line feed, and holds no other unsafe character (152, section 5.4), checked by the target's own `is_unsafe`.
- `QUIET`: `out.stdout` is empty.
- `NO_CLOCK(args)`: the command of `sb.command(args)` with `PERO_TEST_CLOCK` set to a path of the sandbox at which nothing is, run with `sb.run`.
- The names below are those of these test cases. In `tests/acceptance/tests/cli/support.rs`, the helpers of 152 that the target copies (specification, section 5.5), some of them are constants and some are functions; each entry says which.
- `ME` is a seed with the user of the test under the name `tester`; `TEAM` is `ME` with the space `team`, managed through its folder, in which `tester` is a member. In that file they are the functions `me_seed()` and `team_seed()`.
- `ONE`, `NONE` and `OTHER` are the constants of those names in that file: a status with the one space `team`; a reload without entries; a body that names the version `9.9.9-other` and does not read as a status. `TAIL` and `SAME` are what its functions `tail()` and `same()` give: the end of the line of another version, and a status that names `pero_api::cli::VERSION`.
- `E1` is the constant of that file with the workflow text that names `report-eu`. `UNSAFE_VARS` is the body `{"space":"team","vars":{"BANNER":"line one\nline two\u001b[0m","EDGE":"a\u009bb\u2028c\u202ed","PLAIN":"a=b \\ c"}}`, which case 20 of 152 sends; it is a private constant of `tests/acceptance/tests/cli/secrets_vars.rs` and not of `support.rs`, and the target writes its own.
- `unread::<C>(status, body)` is the text of the error that `decode_response::<C>(status, body)` gives. The function `unread` of that file returns two texts, that one and the text of its `serde_json` cause, and it fails the case when the body reads; these test cases mean the first text wherever they write `unread`.
- `S(x)` is `pero_api::cli::safe_text(x)`.
- In a body that a case sends, a character is written as JSON writes it: `\u001b` is the one character U+001B. In a text that a case expects, every character stands for itself: `\u{1b}` is six characters, the first a backslash, and `\n` is two.
- `SHOWS(sb, args, name, body)`: the case sends `POST` of the command `name` with `body` to `sb.socket()` with `http_request` and looks at the answer.
  - *The side of RD2*, when the status is 200: `out = sb.pero(args and "--json")`; the code is 0; `out.stderr` is empty; `out.stdout` is one line, and read as JSON it equals the body of the answer read as JSON. For a row of `daemon_reload` the case asserts first that the answer has no rejected entry, and otherwise fails and says that it cannot judge: RD2 excepts such an answer, which ends with the code 1 (CM5). No row of this task meets it.
  - *The side of RD1*, otherwise: the body reads as an `ErrorBody` whose code is neither `unknown_command` nor `bad_request` (else the case fails and says that it cannot judge); `out = sb.pero(args)`; the code is 1; `QUIET`; `LINE(S(message))`.
  - It returns which side it took.
  - Every row names a request that any daemon answers the same twice, a read or a change of something that is not there, because the request is sent twice, by the case and by `pero`, and the two answers are compared (specification, AD10).

## Acceptance cases

### The help and the wrong usages

Cases 1 to 5 run on `on = canned(Canned::new())`, start every process with `NO_CLOCK`, and end with `on.assert_requests(&[])`: no request was sent (HP5, WU2).

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 1 | As above | `pero --help` | Code 0; standard error empty. For each row of the table of the help lines in section 5.3 (`status`, `reload`, `secrets`, `vars`, `run`): a line of the standard output whose first word is the name and whose rest, trimmed, is the line of the table. The first words `daemon`, `status`, `reload`, `secrets`, `vars`, `run`, `prune` stand on lines in this order. The output holds `--config <FILE>` and does not hold `wrapper`. No line ends with `and prints its run id` | HP1, HP3, HP4, HP5, CM1, CM6 |
| 2 | As above | For each of the four: `pero <command> --help`, `pero <command> -h`, `pero help <command>`. Then `pero run --help`, `pero run -h` and `pero help run` | Each of the four: code 0; standard error empty; the first line of the standard output is the help line of the command; one line is its full usage (section 5.3); one line holds `--json` and `Print the answer of the daemon as one line of JSON, for a script`; no `wrapper`. For `reload` one line holds `[SPACE]` and `Only this space. Without it: every space in which you are a member`. Each of the three of `run`: code 0; standard error empty; the first line of the standard output is the help line of `run` of section 5.3; no line ends with `and prints its run id`; no `wrapper` | HP2, HP3, HP4, HP5 |
| 3 | As above | Each of: `status extra`; `status --json=yes`; `status --json --json`; `status --frob`; `reload team archive`; `reload Team`; `secrets`; `secrets Team`; `secrets team archive`; `vars`; `vars ""`; `vars --json`; `vars team --frob` | Each: code 2; `QUIET`; the first line of the standard error starts with `error: `; one line starts with `Usage: pero ` and the name of the command; no line starts with `pero: ` | WU1, WU2, CM2 |
| 4 | As above | `reload Team`; `secrets Team`; `vars ""` | Code 2. The standard error holds `'Team'`, or `''` for the empty text, and as a line the full usage of the command: `Usage: pero reload [OPTIONS] [SPACE]`, `Usage: pero secrets [OPTIONS] <SPACE>`, `Usage: pero vars [OPTIONS] <SPACE>` | WU3 |
| 5 | As above | `--config a status --config b`; `--config a reload team --config=b`; `--config=a secrets team --config b`; `vars --config a team --config b` | Each: code 2; `QUIET`; one line is `TWICE` (section 5.3); one line is the full usage of the command | CF3, WU1 |

### The four against a server of the test

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 6 | `canned` with `daemon_status` answered 200 and `ONE` | (a) `pero status`; (b) `pero status --json` | (a) Code 0; standard error empty; standard output is the five lines `daemon version 0.9.0-test`, `steps: limit 8, running 0, waiting 0`, an empty line, `SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE  SCHEDULES`, `team   member  folder      -       UTC       on`, each with a line feed. (b) Code 0; standard error empty; standard output is `ONE` and a line feed | CM3, CM4, SO1 |
| 7 | (a) to (c): `stub` of `TEAM` with the secrets `REPORT_KEY` and `API_TOKEN`, seeded in this order. (d), (e): `stub(TEAM)` | (a) `secrets team`; (b) `secrets team --json`; (c) `secrets --json team`; (d) `secrets team`; (e) `secrets team --json` | All: code 0, standard error empty. (a) `API_TOKEN` and `REPORT_KEY`, one on a line. (b), (c) the line `{"space":"team","secrets":["API_TOKEN","REPORT_KEY"]}`. (d) nothing. (e) the line `{"space":"team","secrets":[]}` | CM2, CM3, CM4, SO1 |
| 8 | (a), (b): `stub` of `TEAM` with the variables `NIGHTLY_BUCKET` = `nightly-exports` and `REGION` = `eu`. (c): `stub(TEAM)`. (d): `canned` with `space_vars` answered 200 and `UNSAFE_VARS` | (a) `vars team`; (b) `vars team --json`; (c) `vars team`, then `vars team --json`; (d) `vars team` | All: code 0, standard error empty. (a) the lines `NIGHTLY_BUCKET=nightly-exports` and `REGION=eu`. (b) the line `{"space":"team","vars":{"NIGHTLY_BUCKET":"nightly-exports","REGION":"eu"}}`. (c) nothing, then the line `{"space":"team","vars":{}}`. (d) the three lines `BANNER=line one\nline two\u{1b}[0m`, `EDGE=a\u{9b}b\u{2028}c\u{202e}d`, `PLAIN=a=b \ c`, and the output holds no unsafe character but its three line feeds | CM3, CM4, SO1 |
| 9 | `stub` of `TEAM` whose folder `/srv/pero/spaces/team` holds the file `/srv/pero/spaces/team/portal/pero/report-eu.yaml` with the text `E1` of 152 | `pero reload`, twice | First: code 0; standard error empty; the lines `accepted  team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, version 1` and `1 accepted, 0 rejected, 0 removed`. Second: code 0; standard error empty; the line `nothing changed: every workflow file of the reloaded spaces is accepted as it is` | CM3, CM4, SO1 |
| 10 | `stub` of `TEAM` whose folder has the unreadable path `/srv/pero/spaces/team/vendor` with the finding `cannot read /srv/pero/spaces/team/vendor: permission denied` | (a) `pero reload team`; (b) `pero reload --json` | Both: code 1; `LINE(the reload has rejected entries: 1 of 1)`. (a) standard output is the lines `rejected  team  /srv/pero/spaces/team/vendor`, four spaces and the finding, `0 accepted, 1 rejected, 0 removed`. (b) standard output is one line that reads as a `DaemonReloadResponse` with one entry: the space `team`, that file, the outcome `rejected`, and the one finding with that message | CM5, CM4, SO1 |
| 11 | `canned` with `daemon_status` answered 200 and `ONE`, `daemon_reload` 200 and `NONE`, `secret_names` 200 and `{"space":"team","secrets":[]}`, `space_vars` 200 and `{"space":"team","vars":{}}` | `status`; `secrets team`; `vars --json team`; `reload`; `reload team --json`, in this order | Each: code 0. The requests that the server got, in order and read as JSON: `daemon_status` `{}`; `secret_names` `{"space":"team"}`; `space_vars` `{"space":"team"}`; `daemon_reload` `{}`; `daemon_status` `{}`; `daemon_reload` `{"space":"team"}` | CM3, CM2 |

### Failures

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 12 | `sb`, and nothing at its socket | `status`; `reload`; `reload team`; `secrets team`; `vars team --json` | Each: code 1; `QUIET`; `STARTS(cannot connect to the daemon on the socket <socket>: )` | CM4, EL2, EL3 |
| 13 | `canned` with `daemon_status` answered by the error `forbidden` with the message `the caller may not ask the daemon` | (a) `status`; (b) `status --json` | Both: code 1; `QUIET`; `LINE(the caller may not ask the daemon)`. The server got two requests, both `daemon_status`: no question about the version follows | CM4, EL2 |
| 14 | `sb`. The case binds a `std::os::unix::net::UnixListener` at `sb.socket()`. A thread of the case waits with `wait_for` for one connection and sets it to blocking, because on macOS a connection inherits the mode of its listener. It reads one whole request from it: the head up to the empty line, then as many bytes of body as the `content-length` of the head names. Only then does it close the connection, without having written a byte, and it returns what it read. It closes nothing and writes nothing before the request is whole (the rule above; design review 1, P2-1); a connection that ends before that gives what was read until then, and the case then fails on what it expects of it | `pero status`; then the thread is joined | Code 1; `QUIET`; `STARTS(the daemon on the socket <socket> did not answer the request /v1/daemon_status: )`. What the thread read starts with `POST /v1/daemon_status HTTP/1.1` and a carriage return and line feed. After the end of the process no second connection waits at the listener | CM4, EL2, EL3 |
| 15 | (a) `canned` with `daemon_status` 200 and `OTHER`. (b) `canned` with `secret_names` 200 and `{"space":"team","secrets":[],"added_later":true}`, and `daemon_status` 200 and `SAME`. (c) `canned` with `space_vars` 200 and `{"space":"team","vars":{},"added_later":true}`, and nothing for `daemon_status` | (a) `status`; (b) `secrets team`; (c) `vars team` | All: code 1; `QUIET`. (a) `LINE(unread::<DaemonStatusRequest>(200, OTHER) and TAIL)`; two requests, both `daemon_status`. (b) `LINE(unread::<SecretNamesRequest>(200, that body))`, without a word about a version; the requests `secret_names`, then `daemon_status`. (c) `LINE(unread::<SpaceVarsRequest>(200, that body))`; the requests `space_vars`, then `daemon_status` | CM4, EL2 |

### The error line

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 16 | `V` is the body `{"version":"9.9\u001b[31m\u202e\n","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}`. (a) `canned` with `daemon_status` 200 and `V`. (b) `canned` with `run_start` 200 and `{"added_later":true}`, and `daemon_status` 200 and `V` | (a) `status`; (b) `run demo hello` | Both: code 1; `QUIET`; `ONE LINE`. With `T` the text `: the daemon has the version 9.9\u{1b}[31m\u{202e}\n and this pero has the version `, `pero_api::cli::VERSION` and `, so the daemon has to be restarted`: (a) `LINE(unread::<DaemonStatusRequest>(200, V) and T)`; (b) `LINE(unread::<RunStartRequest>(200, {"added_later":true}) and T)` | EL1, EL2, EL3 |
| 17 | `B` is the body `{"space":"team","secrets":[],"bad\u001b[2J\u202ename\nx":true}`. `canned` with `secret_names` 200 and `B`, and `daemon_status` 200 and `SAME`. The case asserts first that `unread::<SecretNamesRequest>(200, B)` holds the character U+001B | `secrets team` | Code 1; `QUIET`; `ONE LINE`; `LINE(S(unread::<SecretNamesRequest>(200, B)))`; the standard error holds the text `bad\u{1b}[2J\u{202e}name\nx` between two back quotes | EL1, EL2, EL3 |
| 18 | `M` is the message made of `no space te`, U+001B, `[2Jam`, U+000A, `second \ line`, U+202E, U+009B, U+2028. (a) `canned` with `space_vars` answered by the error `not_found` with `M`. (b) `canned` with `run_start` answered by the error `not_found` with `M` | (a) `vars team`; (b) `run team hello` | Both: code 1; `QUIET`; `ONE LINE`; `LINE(no space te\u{1b}[2Jam\nsecond \ line\u{202e}\u{9b}\u{2028})`: the backslash in front of ` line` is one backslash | EL1, EL2, EL3 |
| 19 | `sb`. `P` is the path of the folder above `sb.spaces_root()`, a slash, and the name made of `clock`, U+001B, `[31m`, U+202E, U+000A, `missing`; nothing is at that path. The case asserts that `P` without that name holds no unsafe character | For each of `daemon`, `run demo hello`, `status`: the command of `sb.command` with `PERO_TEST_CLOCK` set to `P`, run with `sb.run` | Each: code 1; `QUIET`; `STARTS(cannot read the test clock file <the folder>/clock\u{1b}[31m\u{202e}\nmissing: )`. `sb.data_root()` does not exist afterwards | EL2, EL1, EL3 |
| 20 | `canned` with `secret_names` answered by the error `forbidden` with the message `the space \ "team" 'x' é 日本` | `secrets team` | Code 1; `QUIET`; `LINE(the space \ "team" 'x' é 日本)`: the same characters, nothing added | EL4, EL1 |

### A daemon process, and the same comparison against the stub

The four rows of `SHOWS` in both cases: `["status"]` with `daemon_status` and `{}`; `["reload", "ghost"]` with `daemon_reload` and `{"space":"ghost"}`; `["secrets", "ghost"]` with `secret_names` and `{"space":"ghost"}`; `["vars", "ghost"]` with `space_vars` and `{"space":"ghost"}`.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 21 | `sb` with `daemon = sb.start_daemon()`: a real `pero daemon` process of the build, on an empty spaces root | `SHOWS` for each of the four rows; then `end = daemon.terminate()` | Every `SHOWS` holds, whichever side it takes. `end.code` is 0, and no line of `end.stderr` starts with `pero: `. The case asserts no side and compares no text of the skeleton; on main every row takes the side of RD1 | RD1, RD2, RD3, CM3, CM4 |
| 22 | `stub` of `TEAM` with the secret `API_TOKEN` and the variable `REGION` = `eu` | `SHOWS` for each of the four rows, and for `["secrets", "team"]` with `secret_names` and `{"space":"team"}`, and `["vars", "team"]` with `space_vars` and `{"space":"team"}` | Every `SHOWS` holds. `status`, `secrets team` and `vars team` take the side of RD2, and the three rows of `ghost` the side of RD1: the case asserts the side of each, so both sides are seen to run | RD1, RD2 |

### A pipe

`LONG` is the body `{"space":"team","vars":{…}}` with the 4 000 variables `V0000` to `V3999` in the order of their names, each with a value of 250 letters `x`, written without a space: about one megabyte. `TEXT` is the 4 000 lines `V<number>=` and the 250 letters, 1 028 000 bytes. The case asserts that `LONG` reads as the answer of `space_vars`.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 23 | `canned` with `space_vars` 200 and `LONG` | `out = run_piped(on.sb.command(&["vars", "team"]))` | Code 0; standard error empty; `out.stdout` is `TEXT`, byte for byte | SO1, SO2, PH2 |
| 24 | As 23 | (a) `run_piped` of `vars team --json`; (b) `on.sb.pero(&["vars", "team"])` | (a) Code 0; standard error empty; the standard output is `LONG` and a line feed. (b) Code 0; the standard output, taken into a file, is `TEXT` too | SO1, SO2 |
| 25 | The server of case 10 | `run_piped` of `reload team` | Code 1; the standard output is the three lines of case 10 (a); `LINE(the reload has rejected entries: 1 of 1)` | CM5, SO1 |
| 26 | (a) The server of case 23. (b), (c): `stub` of `TEAM` with the variable `REGION` = `eu`. (d) The server of case 10 | `run_closed_stdout` of (a) `vars team`; (b) `vars team`; (c) `status`; (d) `reload team` | Each: the code is 1, so no signal ended the process; `out.stdout` is empty; `STARTS(cannot write the output: )` | SO3, PH3 |
| 27 | `stub(TEAM)` | `run_closed_stdout` of (a) `secrets team`; (b) `vars team`; (c) `secrets ghost` | (a), (b) Code 0; standard error empty. (c) Code 1; `LINE(on.msg("secret_names", {"space":"ghost"}))` | SO4 |

## Unit cases of the harness file

In `tests/acceptance/src/piped.rs`, by the acceptance test author. They start `/bin/sh` and never `pero`.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 28 | The command `/bin/sh -c` with a script that writes 300 000 letters `x` to its standard output, then the text of its variable `MARK` and of its first argument, writes `e` and a line feed to its standard error, and exits with 3; the command has the variable `MARK` = `m` and the argument `a` | `run_piped` | Code 3; the standard output is the 300 000 letters followed by `m` and `a` as the script wrote them; the standard error is `e` and a line feed | PH1, PH2, PH5 |
| 29 | (a) `/bin/sh -c 'echo e >&2; exit 4'`. (b) `/bin/sh -c 'echo x; echo after >&2'` | `run_closed_stdout` of each | (a) Code 4; standard output empty; standard error `e` and a line feed. (b) The code is `None`: the write met no reader and the signal ended the shell; the standard error is empty | PH3 |
| 30 | A command whose program is `pero` and whose one argument is `prune` | `run_piped` of it; `run_closed_stdout` of it | Each panics with a message that starts with `the harness starts pero prune only through PruneSandbox: `. Nothing is started | PH1 |

## Unit cases of the binary

In `crates/pero/src/tests.rs`, by the developer, with the helpers that the file has (`parsed`, `answer`, `wrong_usage`, `has_line`). None reads a variable of its process, starts a process or opens a socket (WK4).

| # | Action | Expected | Statements |
| --- | --- | --- | --- |
| 31 | `parse` of `pero status`; `pero status --json`; `pero reload`; `pero reload team --json`; `pero secrets team`; `pero secrets --json team`; `pero vars team` | `Commands::Status`, `Reload`, `Secrets`, `Vars` with the space and the flag of the arguments: `json` false without the flag and true with it; the space of `reload` is `None` without one; `Cli::config` is `None` | CM1, CM2 |
| 32 | `parse` of each command line of case 3 | An error with the exit code 2 that is meant for standard error, with a line that starts with `Usage: pero ` and the name of the command. For `reload Team`, `secrets Team` and `vars ""` the full usage of section 5.3 is a line. For `status extra`, `reload team archive`, `secrets` and `vars team --frob` the text is the one that `Cli::try_parse_from` gives, and so it is for `status --help` and `help vars`, which have the code 0 and are meant for standard output | WU1, WU3, WU4 |
| 33 | `reads_config` of the command of `pero status`, `pero reload`, `pero secrets team`, `pero vars team`. `parse` of `--config a` in front of each of these four command lines, and behind each | `false` four times. Eight wrong usages: each has the line `COMMAND(name)` with the name of its command and the full usage of that command as a line | CF1, CF2 |
| 34 | `parse` of the four command lines of case 5 | Each is a wrong usage with the line `TWICE` and the full usage of its command | CF3 |
| 35 | The text of `pero --help`; of `pero <command> --help` and `pero help <command>` for the four; of `pero run --help` | Code 0, meant for standard output. The first holds each name with its help line of section 5.3. The others hold their full usage, `--json`, and their help line as the first line. None holds `wrapper`. The line of `run` is the one of section 5.3 | HP1, HP2, HP3, HP4 |
| 36 | `error_line` of: (a) the error of the existing test of `chain`, a data root `/x/data` that cannot be created because of `no such folder`; (b) a `CliError::OtherVersion` whose `daemon` is `9.9`, U+001B, `[31m`; (c) a `CliError` that holds an `ApiError` with the message `a`, U+000A, `b \ c`, U+202E; (d) the error of a cleanup whose data root is `/d`, U+001B, and belongs to the user 501 while the cleanup runs as 502 | (a) `pero: cannot create the data root /x/data: no such folder` and a line feed: the line of before. (b) The line ends with `the daemon has the version 9.9\u{1b}[31m and this pero has the version `, the version and `, so the daemon has to be restarted`, and a line feed. (c) `pero: a\nb \ c\u{202e}` and a line feed. (d) `pero: the data root /d\u{1b} belongs to the user 501, and the cleanup runs as the user 502: run it as the user of the daemon` and a line feed. Every line ends with a line feed, which is its only unsafe character | EL1, EL3, EL4 |
| 37 | The names of the commands of `Cli::command()`, in their order, and which of them are hidden | Exactly `daemon`, `status`, `reload`, `secrets`, `vars`, `run`, `prune`, `wrapper`; only `wrapper` is hidden. The expected list stands in the test one name to a line, as the lines of one text literal, which the formatter does not repack: every later wiring task adds its names there, each on a line of its own (specification, AD9) | CM6, CM1 |

## Reading cases

By the code reviewer, on the diff between main and the task branch.

| # | What is read | Expected | Statements |
| --- | --- | --- | --- |
| 38 | `main` and `error_line` in `crates/pero/src/main.rs` | `main` writes `error_line(&error)` with one call and exits with 1; `error_line` is `pero: `, `safe_text` of `chain`, a line feed. The text `"pero: ` stands once in the file. No other code of the crate writes to standard error but the logger | EL1, EL2, EL6 |
| 39 | The arms of `command` and of `reads_config` | Each of the four arms calls the function of its own name with the client and the locked standard output and ends with `?`. The client of all five client commands comes from one function; `settings::client(` stands once in `main.rs`. `reads_config` names every variant, has no wildcard arm, and answers `false` for the four | CM3, CM7, CF1 |
| 40 | The enum `Commands` and the module documentation of `main.rs` | The variants, their order and their doc comments are those of section 5.1. The documentation names the four commands and the one place of the error line | CM6, HP1, HP3, WK3 |
| 41 | The list of changed files, `crates/pero/Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml` | The developer changed only the files of WK1. No dependency changed. `crates/pero/src/prune.rs` is untouched; no `.rs` file below `crates/pero` holds `use pero_ops` or `CARGO_BIN_EXE`; the crate has no library target | WK1, WK2 |
| 42 | `git grep -n -E 'pero_exe\|get_program\|get_envs\|current_exe' -- tests/acceptance/tests/cli_wire`, and every `Command::new` of the target and of `piped.rs` | The search finds nothing. The target builds no `Command` of its own; `piped.rs` builds commands only in its unit tests, on `/bin/sh` and, for the refusal of case 30, on the name `pero`, which is never started | WK5 |
| 43 | The unit tests that the task adds to `crates/pero/src/tests.rs` | None reads `std::env`, starts a process, binds or connects a socket, or calls `command` with a client command | WK4 |
| 51 | `tests/acceptance/src/piped.rs` and the diff of `tests/acceptance/src/lib.rs`, against PH1 to PH6 | Standard input is `/dev/null`, standard output the writing end of a new pipe, standard error a temporary file of the harness; the start goes through `HeldChild::spawn` (PH1). The command is dropped after the start and before the first wait, so the harness holds no writing end: without that no reader meets the end (PH1). The reading end is read to its end by a thread, and both waits go through `wait_for` (PH2). `run_closed_stdout` closes the reading end before the start and reads nothing (PH3). On the watchdog path the child is ended and collected before the panic goes on; no case can reach that path without waiting for the watchdog, so only this reading holds it (PH4). Neither function touches an argument, a variable or the working folder of the command; neither sends a signal but the one of PH4; neither sleeps but through `wait_for` (PH5). The module comment says how the rule of `lib.rs` is kept. `git diff main -- tests/acceptance/src/lib.rs` shows the two added lines of section 5.4 and nothing else (PH6) | PH1, PH2, PH3, PH4, PH5, PH6 |

## Command cases

| # | Who | Command | Expected | Statements |
| --- | --- | --- | --- | --- |
| 44 | Acceptance test author, developer, integration tester | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first; then the targets `skeleton`, `api_server`, `cli` and `ops_wire_prune`; then `git diff --exit-code main -- tests/acceptance/tests/skeleton tests/acceptance/tests/api_server tests/acceptance/tests/cli tests/acceptance/tests/ops_wire_prune` | Case 67 passes. The four targets pass with the product change: 42, 48, 54 and 47 tests. The diff is empty: no frozen file of them changed. On a branch that has main `d9a292e` or a later one, the target `ops_system_space` of 231 is run as a fifth and passes too, with 41 tests, as it did in design review 1 (specification, section 3) | EL4, WK2 |
| 45 | Acceptance test author | The whole acceptance crate before the change of the harness and after it, compared by the names of the tests | Every test that was there has the same result. The new names are the 27 of the target and the 3 of `piped.rs`. The unit cases 28 to 30 pass at once, because they need nothing of the product. The author runs the target before development and lists in `notes.md` which of the cases 1 to 27 fail there and why | PH6 |
| 46 | Developer, code reviewer, integration tester | `scripts/check.sh`, after case 67 alone | Green | WK1 |
| 47 | Code reviewer, in a scratch copy | `error_line` without `safe_text`; then the target `cli_wire` and the unit tests of `pero` | The cases 16, 17, 18, 19 and 36 fail, and case 20 passes | EL1 |
| 48 | Code reviewer, in a scratch copy | The arm of `Reload` drops the error of its function and returns `Ok` | The cases 10 and 25 fail | CM4, CM5 |
| 49 | Code reviewer, in a scratch copy | `reads_config` answers `true` for `Status` | Unit case 33 fails, and no acceptance case fails: the refusal is held by the unit case alone, as D9 says | CF1 |
| 50 | Code reviewer, in a scratch copy | `run_closed_stdout` without closing the reading end | Unit case 29 (b) and case 26 fail | PH3 |
