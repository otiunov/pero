# 220-preflight-layers: test cases

Design iteration 2. The statement numbers refer to `spec.md`, section 6; “5.2” and “5.3” are sections of it, “D12” is a decision of its section 2, “M10” is a row of the table of F4, and “T2” is a point of its section 13. The cases 1 to 112 keep their numbers from iteration 1; the cases 113 to 117 are new and stand in the groups they belong to, so the numbers of a group are not always in order. `notes.md`, section “Design 2”, lists the cases whose expected texts changed.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/preflight_layers/` from the specification, before development, by a session that does not read the implementation. The folder is one new test target, `preflight_layers`, with a `main.rs` that lists its modules, as `config_sources` is. The tests call `pero-preflight` in process, on temporary folders that they make themselves, without a clock, without a runtime and without the network. None starts `pero`, and none starts a process except `mkfifo` (cases 62 and 80). Case 117 starts one thread and joins it. Of the harness of 020 they use one function, `wait_for`, in the cases 62 and 80.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch, `git diff main...HEAD` in the task worktree.
- **I**: integration test with a running daemon. There is none: nothing calls these functions from the binary before 221, 222 and 300.

Every expected value of kind A below was produced on macOS by the throwaway implementation of design 2, with the cases written as tests that compare the texts and with the helper of “Every answer” as an assertion (`notes.md`, section “Design 2”, says where it lies and what ran). Nothing ran on Linux. What differs by system is kept out of the expected values: the text that the system writes as the cause of an error, which is never compared.

## Conventions for the tests

- **The case folder.** `t` is the path of a new `tempfile::tempdir()`, as a text, used as it is and not made canonical. Five empty folders are made in it: `OWN` is `<t>/own`, `MAIN` is `<t>/main`, `SRC` is `<t>/src`, `BIN` is `<t>/bin` and `BIN2` is `<t>/bin2`. Every case, and every row of a table, starts with a new case folder unless it says “then”. The helper that makes the folder checks that `t` starts with `/` and is made of plain characters only (P2: letters, digits, `_`, `-`, `.`, `/`, `+`), and fails with a line that says so otherwise: `t` stands in a command text (case 60) and in every `path`, where a blank, a colon or another character would change the answer.
- **Writing.** Paths are relative to `t`. `dir(p)` creates the folder with the folders above it. `file(p)` writes a file with the one byte `x` and the mode `0o644`, creating the folders above it; `prog(p)` does the same with the mode `0o755`. `mode(p, m)` sets the mode with `std::fs::set_permissions`. `link(p, target)` creates a symbolic link at `p` with `std::os::unix::fs::symlink`; the target is written out in full. `pipe(p)` runs the command `mkfifo` with that path through `std::process::Command` and checks that it succeeded; nothing ever opens the pipe.
- **Modes are given back.** A case that takes a permission away from a folder calls the function under test, keeps the result, sets the mode `0o755` again and only then checks the result, so that the temporary folder can always be removed.
- **The environment.** `ENV` is the `CheckEnvironment` with `space` the name `archive`, `vars` and `pools` empty maps, `secrets` `Ok` of an empty set, `apps_roots` the list of `OWN` and `MAIN`, `path` the text `<t>/bin:<t>/bin2`, `notify_failed` and `notify_recovered` empty, and `source_root` `Some(SRC)`. A case names the fields that it sets otherwise. “The secrets `A`, `B`” means that `secrets` is `Ok` of the set of these names. `hook(run)`, `hook(run, workdir)` and `hook(run, workdir, [secrets])` stand for a `Hook` with these members and the `timeout` 30s.
- **Workflows.** `Y(text)` is `pero_workflow::check_bytes(text.as_bytes()).result`, which must be `Ok`. `BASE` is the text below, and `W` is `Y(BASE)`. “`W` with `run` = …” is `W` after the test has set that field of `steps[0]`; the fields that cases set are `run`, `workdir`, `probe`, `secrets`, `pool` and `check`. So a text reaches the function exactly as the case gives it, without the quoting of YAML.

  ```yaml
  format: 1
  name: w
  steps:
    - id: a
      timeout: 1m
      run: tool
  ```

- **Calling.** `check(w)` is `check_environment(&w, &ENV)`.
- **Expected findings.** “Findings: …” lists the `Display` texts of `findings`, in their order, with `<t>` for the case folder; “no finding” means that the list is empty. Every finding of every answer of `check_environment` must have the layer `CheckLayer::Environment` (F1).
- **Expected commands.** “Commands: a → `<t>/own`; b → -” lists `commands` in their order, each as the `Display` text of `step` and the `workdir`, with `-` for `None`. A case that gives findings and no commands says nothing about the commands, and the other way round.
- **Short forms.** `NOPATH(word)` is `a: run starts with the program "{word}", which is in no folder of the PATH that the configuration gives to steps`, with the word in double quotes, and `HINT(word)` is that text followed by `; to run the file of that name in the working directory, write ./ in front of it`. With another key or the field `probe` a case writes the text out.
- **Causes.** `<cause>` in an expected text stands for what the system wrote, which is not compared: the test checks that the message starts with the text before `<cause>`, ends with the text after it when there is one, and is longer than the two together.
- **Every answer.** A helper checks for every answer of every case what F4 and F5 say: no message has more than 303 characters; none holds a character that `B` replaces, which are those for which `char::is_control` is true, U+2028 to U+202E and U+2066 to U+2069; each starts with a lower-case letter; and none ends with a full stop unless it ends with `...`. The last of the four checks is left out for the answers of two cases, which say so: the third pair of case 75 and case 113. Their expected texts end with a path that ends with a full stop, and a message that ends with a value ends as the value ends (F5).
- **Waiting.** In the cases 62 and 80 the call under test runs in a new thread, which sends the result through a `std::sync::mpsc` channel; the test waits with `pero_acceptance::wait_for`, each poll being one `try_recv`. A function that opened the pipe would wait for a writer that never comes, and the watchdog of `wait_for` then ends the test as a failure.
- **A case that does not run.** The cases 31, 47 and 64 need a user whom permissions stop. Each first makes a folder of the mode `0o000` in a temporary folder of its own and tries to list it; when the listing succeeds (the user id 0), it gives the mode back, writes one line directly to `std::io::stderr()`, of the form `preflight_layers: case 31 did not run: the user is not stopped by permissions`, and ends as passed. The verdict of these three cases comes from a run as an ordinary user, which every local run of `scripts/check.sh` and the run in CI are.
- **Tables.** Inside a table a vertical bar of a text is written `\|`: the text holds the bar alone. Every other backslash is a character of the text, as in `no\pe`.
- **Texts.** What cannot be seen is written with these names: `<LF>` a line feed, `<CR>` a carriage return, `<TAB>` a tab, `<SP>` a space, `<NUL>` U+0000, `<ESC>` U+001B, `<FF>` U+000C, `<VT>` U+000B, `<NBSP>` U+00A0, `<RLO>` U+202E, `<LRI>` U+2066, `<PDI>` U+2069, and `�` the character U+FFFD. Every other character is itself.
- **The process.** No test reads or changes the environment or the current directory of its process, and none reads a clock or waits for time to pass. The programs that the tests write are never started.
- **Paths outside the case folder.** Three cases name paths that the test did not make: `/bin/sh`, which exists on Linux and on macOS as a program, `/usr`, a folder, and `/nonexistent-220/tool`, at which nothing is. Nothing is written there.

## The public items

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Name from the crate root: `check_environment`, `check_file`, `CheckEnvironment`, `EnvironmentCheck`, `FileReport`, `MAX_FINDINGS`, `MESSAGE_CHARS` | All are found there. `MAX_FINDINGS` is a `usize` and equals 100. `MESSAGE_CHARS` is a `usize` and equals 300 | 5.2 | A |
| 2 | Nothing | Compile-time checks with generic functions and function pointers | `CheckEnvironment<'static>` is `Debug + Clone + Copy + Send + Sync`. `EnvironmentCheck` and `FileReport` are `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`. These coercions compile: `check_environment` to `for<'a, 'b, 'c> fn(&'a Workflow, &'b CheckEnvironment<'c>) -> EnvironmentCheck`; `check_file` to `for<'a, 'b, 'c> fn(&'a [u8], &'b CheckEnvironment<'c>) -> FileReport`; `EnvironmentCheck::passed` to `fn(&EnvironmentCheck) -> bool`. A `CheckEnvironment` is built as a struct literal of its nine fields, and `CheckEnvironment { source_root: None, ..ENV }` compiles and leaves `ENV` usable | 5.2, D2 | A |
| 3 | A configuration that the test writes and loads with `Config::load` and `Spaces::load`, as the tests of 131 do: the setting `path` is `/opt/x:/bin`; the space `archive` has a space file with one variable, one pool, an apps root of its own and one default command for each of the two notifications. `names` is a set with the name `TOKEN` | `CheckEnvironment::of(&config, space, Ok(&names), Some("/src"))` | `space` is `space.name()`, `vars` is `space.vars()`, `pools` is `space.pools()`, `apps_roots` is `space.apps_roots()`, with two roots, `path` is `/opt/x:/bin`, `notify_failed` and `notify_recovered` are those of the space, each with one command; `secrets` is `Ok` of the same set and `source_root` is `Some("/src")`. With `Err(&error)` and `None` as the last two arguments, the two fields are those | V1 | A |
| 4 | `prog(bin/tool)` | `check(W).passed()`; then the same with `run` = `nope` | `true`; then `false` | 5.2 | A |
| 117 | The configuration and the space of case 3. `names` is the value `Err(SecretsError::UnknownSpace { space: archive })` of the type `Result<BTreeSet<SecretName>, SecretsError>`. `FILES` is a list of two pairs of a source root and bytes: `<t>/a` with the bytes of `BASE`, and `<t>/b` with the bytes of `format: 1`, `name: w` and `steps: []` | In place: `base` is `CheckEnvironment::of(&config, space, names.as_ref(), None)`, and for each pair `check_file(bytes, &CheckEnvironment { source_root: Some(root), ..base })`. Then the same inside a closure that is given to `std::thread::spawn`: the closure owns a clone of the `Config`, a clone of the `Space`, `names` itself and a clone of `FILES`, builds `base` inside and returns the `Vec<FileReport>`; the test joins the thread | The closure compiles, so it is `Send + 'static` and returns a value that is, which is what `tokio::task::spawn_blocking` asks of it. The two lists are equal and have two entries; the first has a `workflow` and the second has none | 5.2, T2 | A |

## A workflow that passes

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | `prog(bin/tool)` | `check(W)` | No finding. Commands: a → `<t>/own` | W1, P5, K2 | A |
| 6 | The text `FULL` below. `prog(bin2/uv)`, `dir(main/tasks/portal)`, `file(main/tasks/portal/schemas/fetch.schema.json)`, `prog(src/loader/load.sh)`, `prog(own/quarantine_files.sh)`, `prog(main/hooks/notify_slack.sh)`. `vars` holds `PORTAL_API_URL`, `pools` holds `db`, the secrets `PORTAL_TOKEN`, `SLACK_WEBHOOK` | `check(Y(FULL))` | No finding. Commands: fetch → `<t>/main/tasks/portal`; load → `<t>/src/loader`; on_failure.0 → `<t>/own`; notify_failed.0 → `<t>/main/hooks` | N1, N2, N4, W1, P4, P5, S3, K1 | A |

`FULL`:

```yaml
format: 1
name: portal-export
vars: [PORTAL_API_URL]
defaults:
  timeout: 10m
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    pool: db
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json
  - id: load
    needs: [fetch]
    workdir: ./loader
    run: ./load.sh
on_failure:
  - run: ./quarantine_files.sh
notify:
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
```

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | The scene of section 9 of the specification, built under `t`: `<t>/apps-archive` and `<t>/apps` are the apps roots, `<t>/tools` is the `path`, `<t>/portal` is the source root, the secret is `SLACK_WEBHOOK`, and the files and folders are those that the section names, with `<t>` in the place of `/srv/pero` and of `/home/bob` and `<t>/tools` in the place of `/opt/tools/bin` | `check_file` with the bytes of its workflow | The six findings of the section, in its order, with the same replacements; its four commands; `layers` is `[File, Environment]`; `workflow` is `Some`; `refusal()` has the message of the section | Section 9, F2, R3 | A |

## The commands and their keys

`LISTS` is the text below; `LISTS-R` is the same text with the line `  mode: replace` after `notify:`.

```yaml
format: 1
name: w
steps:
  - id: z
    timeout: 1m
    run: tool
  - id: a
    timeout: 1m
    run: tool
on_success:
  - run: tool
    timeout: 1m
always:
  - run: tool
    timeout: 1m
  - run: nope
    timeout: 1m
notify:
  failed:
    - run: tool
      timeout: 1m
```

In the cases 8 to 10: `prog(bin/tool)`, `prog(main/hooks/notify.sh)`; `notify_failed` is `hook("./notify.sh", "hooks", [SLACK])` and `hook("nope")`; `notify_recovered` is `hook("./gone.sh", "./x")`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 8 | As above | `check(Y(LISTS))` | Commands: z → `<t>/own`; a → `<t>/own`; on_success.0 → `<t>/own`; always.0 → `<t>/own`; always.1 → `<t>/own`; notify_failed.0 → `<t>/own`; notify_failed.1 → `<t>/main/hooks`; notify_failed.2 → `<t>/own`; notify_recovered.0 → -. Findings: `always.1: run starts with the program "nope", which is in no folder of the PATH that the configuration gives to steps`; `notify_failed.1: the secret SLACK is not defined in the space archive`; `notify_failed.2: run starts with the program "nope", which is in no folder of the PATH that the configuration gives to steps`; `notify_recovered.0: the working directory "./x" is not found: nothing is at <t>/src/x` | K1, K2, K3, F2, D7 | A |
| 9 | As above | `check(Y(LISTS-R))` | Commands: z, a, on_success.0, always.0, always.1 and notify_failed.0, each → `<t>/own`, and no other. Findings: the one of `always.1` and no other | K1 (replace) | A |
| 10 | As above | `check(W)` | Commands: a → `<t>/own`; notify_failed.0 → `<t>/main/hooks`; notify_failed.1 → `<t>/own`; notify_recovered.0 → -. Findings: those of case 8 without the one of `always.1`, with the keys `notify_failed.0`, `notify_failed.1` and `notify_recovered.0` | K1 (no `notify` block) | A |
| 11 | As above | `check` of `Y` of `BASE` followed by the two lines `notify:` and `  mode: replace` | No finding. Commands: a → `<t>/own` | K1 (replace with no command of its own) | A |
| 12 | `prog(bin/tool)`; `notify_failed` is `hook("tool")` and `hook("nope")`; `notify_recovered` is `hook("nope2")` | `check` of `Y` of `BASE` followed by `notify:`, `  mode: extend`, `  recovered:`, `    - run: nope3` and `      timeout: 1m` | Commands: a, notify_failed.0, notify_failed.1, notify_recovered.0, notify_recovered.1, each → `<t>/own`. Findings, each `run starts with the program "…", which is in no folder of the PATH that the configuration gives to steps` with the word in the quotes: `notify_failed.1` with `nope`; `notify_recovered.0` with `nope3`; `notify_recovered.1` with `nope2` | K1 (own commands first) | A |
| 13 | `prog(bin/tool)`, `prog(src/hooks/notify.sh)`; `notify_failed` is `hook("./notify.sh", "./hooks")` | `check(W)`; then with `source_root` `None` | No finding; commands: a → `<t>/own`; notify_failed.0 → `<t>/src/hooks`. Then: `notify_failed.0: the working directory "./hooks" is relative to the source of the workflow, and the workflow has no source root`; notify_failed.0 → - | K3, W1 | A |

## Names

`NAMES` is the text below.

```yaml
format: 1
name: w
vars: [B_URL, A_URL]
steps:
  - id: a
    timeout: 1m
    run: tool
    secrets: [TOKEN, OTHER]
    pool: db
  - id: b
    timeout: 1m
    run: tool
    secrets: [TOKEN]
on_failure:
  - run: tool
    timeout: 1m
    secrets: [HOOK_KEY]
```

In the cases 14 to 19, `prog(bin/tool)`. `READ` is `SecretsError::Read { space: archive, file: "/etc/pero/spaces.d/archive.env", source }` with the cause `std::io::Error::new(PermissionDenied, "made up")`. `LINE` is `SecretsError::Line { space: archive, file: "/etc/pero/spaces.d/archive.env", line: 3, source: SecretLineError::NoEquals }`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 14 | `ENV` | `check(Y(NAMES))` | Findings: `the space archive has no variable B_URL`; `the space archive has no variable A_URL`; `a: the secret TOKEN is not defined in the space archive`; `a: the secret OTHER is not defined in the space archive`; `a: the space archive has no pool db`; `b: the secret TOKEN is not defined in the space archive`; `on_failure.0: the secret HOOK_KEY is not defined in the space archive`. The first two have no `step` | N1, N2, N4, F2, M1, M2, M4 | A |
| 15 | `vars` holds `A_URL`, `pools` holds `db`, the secret `TOKEN` | `check(Y(NAMES))` | Findings: `the space archive has no variable B_URL`; `a: the secret OTHER is not defined in the space archive`; `on_failure.0: the secret HOOK_KEY is not defined in the space archive` | N1, N2, N4 | A |
| 16 | `vars` holds `A_URL`, `pools` holds `db`, `secrets` is `Err(&READ)` | `check(Y(NAMES))` | Findings: `cannot read the secrets file /etc/pero/spaces.d/archive.env of the space archive: made up`, without a `step`; `the space archive has no variable B_URL`. No finding about a secret | N3 (1), F2, M3 | A |
| 17 | `secrets` is `Err(&READ)` | `check(W)` | No finding | N3 (2) | A |
| 18 | `vars` holds `A_URL` and `B_URL`, `pools` holds `db`; `secrets` is `Err` of `SecretsError::UnknownSpace { space: archive }`; then `Err(&LINE)` | `check(Y(NAMES))` for each | One finding each, without a `step`: `there is no space archive`; then `the secrets file /etc/pero/spaces.d/archive.env of the space archive is not valid at line 3: the line is not a comment and has no '='` | N3, M3 (the chain) | A |
| 19 | `secrets` is `Err(&LINE)`; `notify_recovered` is `hook("./notify.sh", "./hooks", [SLACK])` | `check(W)`; then `check` of `Y` of `BASE` followed by `notify:` and `  mode: replace` | First: the message of `LINE` as in case 18, without a `step`, and `notify_recovered.0: the working directory "./hooks" is not found: nothing is at <t>/src/hooks`. Then: no finding | N3 (a default command counts; in the mode `replace` it does not), K1 | A |
| 20 | `prog(bin/tool)`; `notify_recovered` is `hook("tool", none, [SLACK, SLACK])` | `check(W)`; then with the secret `SLACK` | Findings: `notify_recovered.0: the secret SLACK is not defined in the space archive`, twice. Then no finding | N2 (every entry) | A |
| 21 | `prog(bin/tool)`. The workflow is `Y` of `BASE` with the line `vars: [A_URL]` after `name: w` and the line `    pool: db` at its end | `check` with `vars` holding `A_URL` with the value `hunter2-value` and `pools` holding `db` as `Pool { owner: PoolOwner::Space(archive), limit: 9 }`; then with the empty value and `Pool { owner: PoolOwner::Daemon, limit: 1 }`; then with neither | The first two answers are equal and have no finding. The third has `the space archive has no variable A_URL` and `a: the space archive has no pool db`; no message of it holds `hunter2` | V3, F6 | A |

## Working directories

In the cases 22 to 36: `prog(bin/tool)`, `dir(own/a)`, `dir(main/a)`, `dir(main/b)`, `dir(src/loader)`, `file(main/f)`. The action is `check` of `W` with `workdir` set as the row says, absent when it says “none”.

| # | `workdir` | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 22 | none | No finding. a → `<t>/own` | W1, W2 | A |
| 23 | `a` | No finding. a → `<t>/own/a` | W1, W2 | A |
| 24 | `b` | No finding. a → `<t>/main/b` | W1, W2 | A |
| 25 | `c` | `a: the working directory "c" is not found: nothing is at <t>/own/c, <t>/main/c`. a → - | W1, M5 | A |
| 26 | `./loader` | No finding. a → `<t>/src/loader` | W1, W2 | A |
| 27 | `./gone` | `a: the working directory "./gone" is not found: nothing is at <t>/src/gone`. a → - | W1, M5 | A |
| 28 | `.` | No finding. a → `<t>/src` | W1, W2 | A |
| 29 | `/etc` | `a: the working directory "/etc" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./`. a → - | W1, W2 | A |
| 30 | `a/../b`; then the empty text; then `a<TAB>b`; then `f` | `a: the working directory "a/../b" holds the path component ".."`; then `a: the working directory is empty: leave it out to run in the apps root itself`; then `a: the working directory "a\tb" holds a control character`; then `a: the working directory "f" leads to <t>/main/f, which is not a folder`. a → - in all four | W1, W2 | A |
| 31 | `locked`, after `dir(main/locked)` and `mode(main/locked, 0o000)`. Does not run as the user id 0 | `a: cannot enter the folder <t>/main/locked, where the working directory "locked" leads: <cause>`. a → - | W1, M5 (a chain with a cause) | A |
| 32 | `./loader`, with `source_root` `None` | `a: the working directory "./loader" is relative to the source of the workflow, and the workflow has no source root`. a → - | W1, 016 B27 | A |
| 33 | `a`, with `apps_roots` empty | `a: the working directory "a" is not found: there is no apps root to look in`. a → - | W1, V2 | A |
| 34 | none, with `apps_roots` the list of `<t>/gone1` and `<t>/gone2` | `a: the working directory of a command that names none is not found: nothing is at <t>/gone1, <t>/gone2`. a → - | W1, V2 | A |
| 35 | `l`, after `link(main/l, <t>/main/b)` | No finding. a → `<t>/main/l` | W2 (links) | A |
| 36 | Each of: none, `a`, `c`, `./gone`, `/etc`, `f` | For each, the test calls `resolve_workdir` with the same three arguments itself: `commands[0].workdir` is its `Ok`, or `None` with one finding whose message is the chain of its error | W1, W3 | A |

## Which texts name a program

In the cases 37 to 41, `BIN` and `BIN2` are empty, so a program word of a text without `/` gives the finding `NOPATH(word)`, and a text that names no program gives no finding. The action is `check` of `W` with `run` set to the text.

| # | Texts | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 37 | `nope`; `nope --x`; `nope<LF>`; `nope<TAB>arg`; `<LF><LF><SP><TAB><SP>nope`; `nope ; echo`; `nope \| cat`; `nope a<LF>other b<LF>` | `NOPATH(nope)` for each | P2, P3 | A |
| 38 | `2 >x`; `g++ x`; `a.b-c_d+e`; `env A=1 nope`; `sh -c true`; `Echo hi`; `EXEC nope`; `echo2`; `exec.sh` | `NOPATH` of `2`, `g++`, `a.b-c_d+e`, `env`, `sh`, `Echo`, `EXEC`, `echo2`, `exec.sh`. The test process itself has a `sh` in its own `PATH`: it is not used | P2, P3, 5.3 (exact words), G3, D14 | A |
| 39 | `A=1 nope`; `nope=1`; `"nope" x`; `'nope' x`; `$TOOL x`; `nope$X y`; `nope;echo`; `nope\|cat`; `nope&&tool`; `nope>out`; `nope () { :; }; nope`; `nope() { :; }; nope`; `nope<TAB>(`; `# c<LF>nope`; `(nope)`; `{ nope; }`; `! nope`; `~/bin/nope`; `nope*`; `no\pe`; `: nope`; `a:b` | No finding for each | P3 (1 to 3) | A |
| 40 | `-x`; `+x`; `-x nope`; `..`; `../x/run`; `x/../run`; `nope<CR>`; `nope<CR><LF>other`; `népe`; `<NBSP>nope`; `<FF>nope`; `nope<VT>x`; `to<NUL>ol`; the empty text; `<SP><SP>` | No finding for each | P2, P3 (2, 4, 5), G1 | A |
| 41 | Every one of the 78 words of section 5.3, written out in the test: the word alone, and the word followed by ` x` | No finding for each of the 156 texts | P3 (6), 5.3 | A |
| 42 | `./echo`; then `bin/exec x` | `a: run starts with the program "./echo", and nothing is at <t>/own/echo`; then `a: run starts with the program "bin/exec", and nothing is at <t>/own/bin/exec` | P3 (6: the whole word only), P4 | A |

## A program word without a slash

The action is `check` of `W` with `run` set to the word, and with the `workdir` that the row names.

| # | Start | Word | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | `prog(bin2/tool)` | `tool` | No finding | P5 (a later entry) | A |
| 44 | `file(bin/second)`, `prog(bin2/second)`; `file(bin/third)`; `file(bin/x)`, `file(bin2/x)` | `second`; then `third`; then `x` | No finding; then `a: run starts with the program "third", which has no execute permission: <t>/bin/third`; then the same text with `x` and `<t>/bin/x` | P5, P6 (1), M8 | A |
| 45 | `dir(bin/fourth)`; `link(bin/linked, <t>/own/run.sh)` with `prog(own/run.sh)`; `link(bin/dangling, <t>/nowhere)` | `fourth`; then `linked`; then `dangling` | `NOPATH(fourth)`; then no finding; then `NOPATH(dangling)` | P5 (2), D13 (links) | A |
| 46 | A file `bin/m`, written once; then only its mode is set, with `mode`, to `0o100`, `0o010`, `0o001`, `0o111`, `0o644` and `0o000` in turn. The file is not written again, which would fail after a mode without the write permission | `m` | No finding for the first four; `a: run starts with the program "m", which has no execute permission: <t>/bin/m` for the last two | P5 (1), P6 (1) | A |
| 47 | `prog(bin3/hidden)`, `mode(bin3, 0o000)`, `prog(bin/tool)`; `path` is `<t>/bin3:<t>/bin`. Does not run as the user id 0 | `hidden`; then `tool` | `NOPATH(hidden)`; then no finding | P5 (2: a failed question) | A |
| 48 | `prog(bin/tool)`, `file(main/f)`; `path` is `<t>/gone:<t>/main/f:<t>/bin`; then `path` is `<t>/bin/` | `tool` | No finding for both | P5 (2), 5.1 (J) | A |
| 49 | `prog(own/app/run.sh)`, `file(own/app/plain.sh)`, `dir(own/app/sub)`; `workdir` is `app` | `run.sh`; then `plain.sh`; then `sub` | `HINT(run.sh)`; then `NOPATH(plain.sh)`, because the file has no execute permission; then `NOPATH(sub)` | P6 (2), M10, M11 | A |
| 50 | `prog(own/app/run.sh)`, `prog(own/app/sub/run.sh)`; `workdir` is `app`; `path` is in turn `:<t>/bin`, `<t>/bin::<t>/bin2`, the empty text, `sub`, and `::` | `run.sh` | No finding for each of the five | P5 (entries that are empty or not absolute), V2 | A |
| 51 | As case 50, without a `workdir`; `path` is `sub` | `run.sh` | `NOPATH(run.sh)` | P5 (the folder of the command) | A |
| 52 | `prog(own/app/run.sh)`; `path` is `<t>/bin`. The workflow has three steps, `a` with the `workdir` `app`, `b` without one, `c` with `app`, each with the `timeout` 1m and `run: run.sh` | `check` | Findings: `HINT(run.sh)` for `a`; `b: run starts with the program "run.sh", which is in no folder of the PATH that the configuration gives to steps`; the text of `a` with the key `c` | P6 (2: the folder of each command) | A |
| 53 | `prog(own/app/sub/run.sh)`; `path` is `sub`. Two steps, `a` with the `workdir` `app` and `b` without one, each with `run: run.sh` | `check` | One finding: the text of `NOPATH(run.sh)` with the key `b` | P5 (the place depends on the folder) | A |
| 54 | The secret `PATH`; `W` with `secrets` = `[PATH]` | `nope`; then `./gone`; then `nope` with no secret defined | No finding; then `a: run starts with the program "./gone", and nothing is at <t>/own/gone`; then `a: the secret PATH is not defined in the space archive` and no other | P5 (first sentence), D14 | A |

## A program word with a slash

In the cases 55 to 64: `prog(own/app/run.sh)`, `file(own/app/plain.sh)`, `dir(own/app/sub)`, `prog(own/app/sub/run.sh)`; the `workdir` is `app`, so the resolved folder is `<t>/own/app`. The action is `check` of `W` with `run` set to the text.

| # | Text | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 55 | `./run.sh`; `sub/run.sh --go`; `.//sub/./run.sh` | No finding for each | P4 (5), 5.1 (rest) | A |
| 56 | `./gone.sh`; then `.//sub/./gone.sh` | `a: run starts with the program "./gone.sh", and nothing is at <t>/own/app/gone.sh`; then `a: run starts with the program ".//sub/./gone.sh", and nothing is at <t>/own/app/sub/gone.sh` | P4 (1), M6 | A |
| 57 | `./plain.sh` | `a: run starts with the program "./plain.sh", which has no execute permission: <t>/own/app/plain.sh` | P4 (4), M8 | A |
| 58 | `./sub`; then `sub/`; then `./` | `a: run starts with the program "./sub", which is not a regular file: <t>/own/app/sub`; then the same with the word `sub/`; then `a: run starts with the program "./", which is not a regular file: <t>/own/app` | P4 (3), M7 | A |
| 59 | `./plain.sh/x` | `a: run starts with the program "./plain.sh/x", which the daemon cannot look at: <cause>: <t>/own/app/plain.sh/x`. The system answers “not a directory” here, which is not the kind `NotFound` | P4 (2), M9 | A |
| 60 | `/nonexistent-220/tool x`; then `/bin/sh -c true`; then `/usr`; then `<t>/own/app/sub/run.sh --go` | `a: run starts with the program "/nonexistent-220/tool", and nothing is at /nonexistent-220/tool`; then no finding; then `a: run starts with the program "/usr", which is not a regular file: /usr`; then no finding | P4 (a word that starts with `/`) | A |
| 61 | `./l.sh`, `./d.sh` and `./out.sh`, after `link(own/app/l.sh, <t>/own/app/run.sh)`, `link(own/app/d.sh, <t>/nowhere)` and `link(own/app/out.sh, /bin/sh)` | No finding; then `a: run starts with the program "./d.sh", and nothing is at <t>/own/app/d.sh`; then no finding | P4, D13 (links) | A |
| 62 | `./pipe`, after `pipe(own/app/pipe)`. The call is waited for as “Waiting” says | `a: run starts with the program "./pipe", which is not a regular file: <t>/own/app/pipe`, and the call returns | P4 (3), G2 | A |
| 63 | Without a `workdir`: `./quarantine.sh`, after `prog(main/quarantine.sh)`; then after `prog(own/quarantine.sh)` as well | `a: run starts with the program "./quarantine.sh", and nothing is at <t>/own/quarantine.sh`; then no finding | P4, W2 (an absent working directory is the first root that exists) | A |
| 64 | `locked/run.sh`, after `prog(own/app/locked/run.sh)` and `mode(own/app/locked, 0o000)`. Does not run as the user id 0 | `a: run starts with the program "locked/run.sh", which the daemon cannot look at: <cause>: <t>/own/app/locked/run.sh` | P4 (2), M9 | A |

## The probe, and what is never run

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 65 | `ENV` | `check` of `W` with `run` = `nope` and `probe` = `nope2 --check` | Findings: `NOPATH(nope)`; `a: probe starts with the program "nope2", which is in no folder of the PATH that the configuration gives to steps` | P1, P7, F2 | A |
| 66 | `prog(bin/tool)`, `dir(main/app)`; `workdir` is `app` | `check` of `W` with `probe` set in turn to `./check.sh`, `<SP><SP><SP>`, `exec nope`, `$X` and `nope --check` | `a: probe starts with the program "./check.sh", and nothing is at <t>/main/app/check.sh`; no finding for the next three; `a: probe starts with the program "nope", which is in no folder of the PATH that the configuration gives to steps` | P1, P3, P7 | A |
| 67 | A file `bin/marker` with the mode `0o755` and the two lines `#!/bin/sh` and `touch <t>/ran` | `check` of `W` with `run` = `marker` and `probe` = `marker --check`; then `check_file` with the bytes of the same workflow written as YAML | No finding in both, and nothing is at `<t>/ran` afterwards | P8, G2, D5 | A |
| 68 | `ENV` | `check` of `W` with `workdir` = `gone`, `run` = `nope`, `probe` = `nope2` and `check` = the file the empty text and the schema `schemas/out.json` | Findings: `a: the working directory "gone" is not found: nothing is at <t>/own/gone, <t>/main/gone`; `a: check.file is empty: it names a file, relative to the output folder of the step`. Commands: a → - | P1, S4, S1, D18 | A |

## The result check

In the cases 69 to 80: `prog(bin/tool)`, `file(main/app/schemas/out.json)`; the `workdir` is `app`, so the resolved folder is `<t>/main/app`. The action is `check` of `W` with `check` set to the two texts. `OUT` is `the output folder of the step` and `WD` is `the working directory of the step`.

| # | `file` and `schema` | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 69 | `result.json` and `schemas/out.json`; then `./result.json` and `./schemas//out.json` | No finding for both | S2, S3 (4) | A |
| 70 | `result.json` and `schemas/gone.json` | `a: check.schema "schemas/gone.json" names no file: nothing is at <t>/main/app/schemas/gone.json` | S3 (1), M16 | A |
| 71 | `result.json` and `schemas`; then `result.json` and `.` | `a: check.schema "schemas" names something that is not a regular file: <t>/main/app/schemas`; then `a: check.schema "." names something that is not a regular file: <t>/main/app` | S3 (3), M17 | A |
| 72 | `result.json` and `schemas/out.json/x` | `a: check.schema "schemas/out.json/x" names a path that the daemon cannot look at: <cause>: <t>/main/app/schemas/out.json/x` | S3 (2), M18 | A |
| 73 | The empty text and `schemas/out.json`; then the empty text for both | `a: check.file is empty: it names a file, relative to the output folder of the step`; then that finding followed by `a: check.schema is empty: it names a file, relative to the working directory of the step` | S1 (1), M12 | A |
| 74 | `/etc/passwd` for both | `a: check.file "/etc/passwd" is an absolute path: it is relative to the output folder of the step`; `a: check.schema "/etc/passwd" is an absolute path: it is relative to the working directory of the step` | S1 (3), M14 | A |
| 75 | `../x` for both; then `..` and `a/../b`; then `..x` and `x..`; then `...` and `schemas/out.json` | `a: check.file "../x" holds the path component ".."` and the same for `check.schema`; then `a: check.file ".." holds the path component ".."` and `a: check.schema "a/../b" holds the path component ".."`; then the one finding `a: check.schema "x.." names no file: nothing is at <t>/main/app/x..`, for whose answer the last check of “Every answer” is left out; then no finding | S1 (4), M15, F5 | A |
| 76 | `a<LF>b` and `a<ESC>b`; then `/a<LF>/../b` and `/../x`; then `a<LF>/../b` and `../<ESC>` | `a: check.file "a\nb" holds a control character` and `a: check.schema "a\u{1b}b" holds a control character`; then `a: check.file "/a\n/../b" holds a control character` and `a: check.schema "/../x" is an absolute path: it is relative to the working directory of the step`; then `a: check.file "a\n/../b" holds a control character` and `a: check.schema "../\u{1b}" holds a control character` | S1 (2, and the order of the rules), M13 | A |
| 77 | `r.json` and `/etc/hosts`; then `r.json` and `/` followed by 100 letters `k`; then `r.json` and `/` followed by 63 letters `k`; then `r.json` and `/` followed by 40 characters `"` | One finding each, `a: check.schema Q is an absolute path: it is relative to the working directory of the step`, where Q is: `"/etc/hosts"`; then `"/` + 63 `k` + `"...`; then `"/` + 63 `k` + `"`; then `"/` + 31 times `\"` + `"...`. The first shows that a schema that S1 refuses is not looked for | S1, S3, 5.1 (Q) | A |
| 78 | `result.json` and `schemas/out.json`, after `mode(main/app/schemas/out.json, 0o000)`; then after `dir(main/app/result.json)` | No finding for both | S3 (4: the mode is not looked at), S2 | A |
| 79 | `r.json` and `schemas/l.json`, then `schemas/d.json`, after `link(main/app/schemas/l.json, <t>/main/app/schemas/out.json)` and `link(main/app/schemas/d.json, <t>/nowhere)` | No finding; then `a: check.schema "schemas/d.json" names no file: nothing is at <t>/main/app/schemas/d.json` | S3, D13 (links) | A |
| 80 | `r.json` and `pipe`, after `pipe(main/app/pipe)`. The call is waited for as “Waiting” says | `a: check.schema "pipe" names something that is not a regular file: <t>/main/app/pipe`, and the call returns | S3 (3), G2 | A |

## Order, the cut and the messages

`STEPS(n)` is `format: 1`, `name: w`, `steps:` and n steps with the ids `s0` to `s{n-1}`, each with `timeout: 1m`, `run: nope` and `pool: p`. Against `ENV` each step gives two findings: `the space archive has no pool p` and `run starts with the program "nope", which is in no folder of the PATH that the configuration gives to steps`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 81 | `dir(main/app)` | `check` of `W` with `workdir` = `app`, `run` = `nope`, `probe` = `nope2`, `secrets` = `[X, Y]`, `pool` = `p` and `check` = the empty text and `gone.json` | Seven findings with the key `a`, in this order: the secret `X`; the secret `Y`; `the space archive has no pool p`; `run starts with the program "nope", …`; `probe starts with the program "nope2", …`; `check.file is empty: …`; `check.schema "gone.json" names no file: nothing is at <t>/main/app/gone.json` | F2 | A |
| 82 | `ENV` | `check(Y(STEPS(50)))` | 100 findings: the two of `s0`, then the two of `s1`, to those of `s49`. None has the message M19 | F3 (at the bound) | A |
| 83 | `ENV` | `check(Y(STEPS(51)))` | 101 findings. The first has no `step` and the message `more than 100 faults were found in the environment, and only the first 100 are listed`. Then the 100 findings of `s0` to `s49`; the last is `s49: run starts with the program "nope", …`. `commands` has 51 entries | F3, K2, M19 | A |
| 84 | `ENV` | `check` of `Y` of `STEPS(60)` with the line `vars: [A, B, C]` after `name: w` | 101 findings: the three of the variables `A`, `B`, `C`; then M19, without a `step`; then 97 findings of the steps, of which the first is `s0: the space archive has no pool p` and the last is `s48: the space archive has no pool p`. `commands` has 60 entries | F3, K2 | A |
| 85 | `ENV` | `check` of `Y` of `BASE` with `run: nope` and a line `vars:` that lists `V0` to `V119` | 101 findings: those of `V0` to `V99`, then M19. No finding has a `step` | F3 (k is `MAX_FINDINGS`) | A |
| 86 | `prog(bin/tool)` | `check` of `Y` of `BASE` with the id of 64 letters `s` in the place of `a` and the line `workdir:` with 200 letters `d`, a `/` and 200 letters `e` | One finding. Its message has exactly 303 characters, starts with `the working directory "ddd` and ends with `...`; its `Display` text has 369 characters. The folder is not made; the file system of the temporary folder must take a name of 200 characters in a question, as APFS, ext4, tmpfs and overlayfs do | F4, 5.1 (B), D19 | A |
| 87 | A folder `<t>/src<LF>x`, made by the test; `source_root` is that path. Two steps: `a` with `workdir: ./` and `run: ./gone`, `b` with `workdir: ./gone` and `run: tool`; `prog(bin/tool)` | `check` | Findings: `a: run starts with the program "./gone", and nothing is at <t>/src�x/gone`; `b: the working directory "./gone" is not found: nothing is at <t>/src�x/gone`. Commands: a → `<t>/src<LF>x`, with the line feed; b → - | F4 (no control character in a message), 5.1 (B) | A |
| 88 | Every case of this file | The helper of “Every answer” | It holds for every answer | F1, F4, F5 | A |
| 89 | The scenes of the cases 8, 14 and 81 | `check` twice for each, with nothing changed in between | The two answers are equal | F7 | A |
| 113 | `prog(bin/tool)` | `check` of `W` with `workdir` = `v1.`; then of `W` with `run` = `./run.` | `a: the working directory "v1." is not found: nothing is at <t>/own/v1., <t>/main/v1.`; then `a: run starts with the program "./run.", and nothing is at <t>/own/run.`. The last check of “Every answer” is left out for these two answers | F5 | A |
| 114 | `WS` is 200 letters `w`, `VS` is 200 letters `v` and `WORD` is 100 letters `w`. `file(own/WS/VS)`, `prog(bin/tool)`. `Q1` is `"./` followed by 62 letters `w` and `"...`; `Q2` is `"` followed by 64 letters `w` and `"...`. The file system of the temporary folder must take a name of 200 characters | `check` of `W` with `run` set in turn to (1) `./WS/VS`, (2) `./WS`, (3) `./WS/VS/x`, (4) `WORD`, and (5) `WORD` after `prog(own/WORD)`; then of `W` with `check` set to `r.json` and the schema (6) `WS`, then (7) `WS/VS/x` | One finding each. (1) The message has exactly 303 characters, starts with `run starts with the program Q1, which has no execute permission: <t>/own/www` and ends with `...`. (2) The `Display` text starts with `a: run starts with the program Q1, which is not a regular file: <t>/own/www`. (3) It starts with `a: run starts with the program Q1, which the daemon cannot look at: `. (4) It is `a: run starts with the program Q2, which is in no folder of the PATH that the configuration gives to steps`. (5) It is the text of (4) followed by `; to run the file of that name in the working directory, write ./ in front of it`. (6) It starts with `a: check.schema Q2 names something that is not a regular file: <t>/own/www`. (7) It starts with `a: check.schema Q2 names a path that the daemon cannot look at: `. So the reason and the hint are whole in every message, and what the cut removes is the end of a path | F4, F5, 5.1 (Q, B), M7 to M11, M17, M18, P6 (2), D19 | A |
| 115 | `prog(bin/tool)` | `check` of `W` with `check` set to `r.json` and the schema `a<RLO>b`; then the schema `a<LRI>b<PDI>c` | `a: check.schema "a\u{202e}b" names no file: nothing is at <t>/own/a�b`; then `a: check.schema "a\u{2066}b\u{2069}c" names no file: nothing is at <t>/own/a�b�c`. `Q` writes the character as an escape and `B` replaces it in the path; S1 does not refuse it, because it is no control character | F4, 5.1 (B, Q), S1 (2) | A |
| 116 | `prog(bin/tool)` | `check` of `Y` of `format: 1`, `name: w`, `steps:` and 101 steps with the ids `s0` to `s100`, each with `timeout: 1m`, `workdir: gone` and `run: tool` | 101 findings. The first has no `step` and the message M19. Then `s0: the working directory "gone" is not found: nothing is at <t>/own/gone, <t>/main/gone` and the same text with the keys `s1` to `s99`. `commands` has 101 entries, and none has a folder. The last entry has the key `s100`, and no finding has that key | K2, F3 | A |

## The report of a file

`B1` is the bytes of `BASE`. `B2` is the bytes of `BASE` with `run: nope`. `B3` is the bytes of `format: 1`, `name: w` and `steps: []`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 90 | `prog(bin/tool)` | `check_file(B1, &ENV)` | `hash` is `ContentHash::of(B1)`. `workflow` is `Some` and equal to `Y(BASE)`. `report.layers` is `[File, Environment]`, `report.findings` is empty, `report.commands` is a → `<t>/own`. `report.passed()` is `true` and `report.refusal()` is `None` | R1, R3, R4 | A |
| 91 | `ENV` | `check_file(B2, &ENV)` | `workflow` is `Some`. `layers` is `[File, Environment]`. One finding, with the layer `Environment`: `NOPATH(nope)`. One command. The message of `refusal()` is `the workflow file fails the preflight check, finding 1 of 1: a: run starts with the program "nope", which is in no folder of the PATH that the configuration gives to steps`. `findings` and `commands` are equal to those of `check_environment` for the workflow of the answer | R3 | A |
| 92 | `ENV`; then the environment with `apps_roots` the list of `<t>/gone1`, `path` the text `<t>/gone2` and `secrets` `Err(&READ)` | `check_file(B3, …)` for both | The two answers are equal. `hash` is `ContentHash::of(B3)`, `workflow` is `None`, `layers` is `[File]`, `findings` is equal to `pero_workflow::check_bytes(B3).findings()`, which is one finding with the layer `File` and the message `the workflow has no steps`, and `commands` is empty | R1, R2 | A |
| 93 | `ENV` | `check_file` with the one byte `0xFF`; then with no byte | `workflow` is `None`, `layers` is `[File]`, `commands` is empty, and `findings` is equal to `check_bytes(…).findings()` of the same bytes, for both | R2 | A |
| 94 | `ENV` | `check_file` with the bytes of `BASE` without the line `timeout: 1m` and with `run: nope` | `layers` is `[File]`; every finding has the layer `File`; none names the program `nope` | R2 (016 B25: a layer only when the layers before it found nothing) | A |
| 95 | `prog(bin/tool)` | `check_file` with the bytes of `BASE` followed by the line `    probe: tool --check` | `layers` is `[File, Environment]`, without `Probe`; no finding | R4 | A |
| 96 | The scene of case 86 | `check_file` with its bytes | The message of `refusal()` has at most 512 characters | R5 | A |

## General rules

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 97 | `prog(bin/tool)` | `check` of `W` with `steps` emptied; then of `W` with its step pushed a second time; then of `W` with 1,500 copies of its step; then of `W` with `run` the empty text; then of `W` with `workdir` = `a<NUL>b`, `run` = `to<NUL>ol` and `probe` = `<SP><SP><SP>` | No panic. No finding and no command; then no finding and a → `<t>/own` twice; then no finding and 1,500 commands; then no finding; then the one finding `a: the working directory "a\0b" holds a control character` and a → - | G1, K1 | A |
| 98 | `prog(bin/tool)` | `check(W)` with `apps_roots` the list of the one text `relative`; then, for `W` with `workdir` = `./x`, with `source_root` `Some("src")` and with `Some("")` | `a: the root "relative" is not an absolute path`; then `a: the root "src" is not an absolute path`; then `a: the root "" is not an absolute path`. a → - in all three | V2, G1 | A |
| 99 | `ENV` with `apps_roots` the list of the one text `/` and `path` the text `/bin`. Three steps: `a` with `run: bin/sh`, `b` with `workdir: bin` and `run: ./sh`, `c` with `run: sh` | `check` | No finding. Commands: a → `/`; b → `/bin`; c → `/` | 5.1 (J with a folder that ends with `/`) | A |
| 100 | The scene of case 6, and that of case 8 | Before and after `check` and `check_file`, the test lists every entry under `t` with its kind, its size, its mode and its modification time | The two lists are equal | G2 | A |
| 101 | The diff | Read the code of the crate outside its tests | It names no `std::process`, no `std::env`, no `std::net`, no `std::thread`, no `File`, `OpenOptions`, `read`, `read_to_string`, `read_dir`, `read_link`, `canonicalize`, `write`, `create_dir`, `remove_`, `rename` or `set_permissions` of `std::fs`, no `static` that is not a constant list of texts, no `async`, and no `log`, `println!` or `eprintln!`. The only calls into the file system are `std::fs::metadata` and `pero_config::resolve_workdir` | G2, G3, G4, W3, P8, S2 | R |
| 102 | The task worktree | `grep -rnE "std::(process\|env\|net\|thread)\|async fn\|tokio\|read_dir\|File::\|OpenOptions" crates/pero-preflight/src` | No line outside a test module | G2, G3 | C |
| 103 | The diff | Read the documentation at the head of `crates/pero-preflight/src/lib.rs` | It says what a report without findings means, that only the first word of a command is looked at, and that nothing of this layer runs a command | G5 | R |
| 104 | The diff | Read the lookups | For one command the questions are those of section 15 of the specification and no more; nothing that a call learned is kept after it | G3, section 15 | R |
| 105 | The task worktree | `cargo tree -p pero-preflight -e normal --depth 1` | The output is the line of the crate and exactly three more, those of `pero-config`, `pero-contracts` and `pero-workflow`. What these three depend on is not looked at | X1 | C |
| 106 | The task worktree | `scripts/check.sh` | It passes | X2 | C |

## Unit tests

| # | What | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 107 | `B` of: a text of 300 characters; one of 301; one of 300 characters of three bytes each and one more; a text with a line feed, U+007F, U+0085, U+2028, U+2029, U+202A, U+202E, U+2066 and U+2069; a text with U+200B, U+2027, U+202F, U+2065 and U+206A | Unchanged; the first 300 and `...`; the first 300 and `...`, cut between two characters; each of the nine replaced by U+FFFD and nothing else changed; unchanged | 5.1 (B), F4 | U |
| 108 | `Q` of: `a"b\c`; 64 letters; 65 letters; 400 characters U+2028 | `"a\"b\\c"`; the 64 in quotes; the first 64 in quotes and `...`; eight escapes in quotes and `...`, as 100, M3 | 5.1 (Q) | U |
| 109 | `rest` and `J`: `./a//b/.`, `.`, `./`, the empty text, `a/../b`; `J("/x", "")`, `J("/x", "y")`, `J("/x/", "y")`, `J("/", "y")` | `a/b`, empty, empty, empty, `a/../b`; `/x`, `/x/y`, `/x/y`, `/y` | 5.1 | U |
| 110 | The chain of an error with two causes below it | The three texts joined by a colon and a blank, in their order | 5.1, M3, M5 | U |
| 111 | The list of the shell words in the code | It holds the 78 words of section 5.3, each once, and no other | 5.3 | U |
| 112 | The first word of a text, as a function of the text alone: the texts of the cases 37 to 41 | The program word that the case names, or none | P2, P3 | U |

## Which statement is checked where

| Statement | Cases |
| --- | --- |
| V1, V2, V3 | 3; 33, 34, 50, 98; 21 |
| K1, K2, K3 | 8 to 12, 19, 97; 8, 83, 84, 116; 8, 13 |
| N1, N2, N3, N4 | 14, 15, 85; 14, 15, 20; 16 to 19; 14, 15 |
| W1, W2, W3 | 22 to 36; 22 to 35, 63; 36, 101 |
| P1, P2, P3 | 65, 66, 68; 37 to 40, 112; 37 to 42 |
| P4 | 42, 55 to 64, 114 |
| P5, P6 | 43 to 54; 44, 46, 49, 52, 114 |
| P7, P8 | 65, 66; 67, 101 |
| S1, S2, S3, S4 | 73 to 77, 115; 69, 78, 101; 69 to 72, 78 to 80, 114; 68 |
| F1 to F7 | 88; 14, 16, 81; 82 to 85, 116; 86 to 88, 114, 115; 75, 88, 113, 114; 21; 89 |
| R1 to R5 | 90, 92; 92 to 94; 90, 91; 95; 96 |
| G1 to G5 | 40, 97, 98; 62, 67, 80, 100 to 102; 38, 101, 102, 104; 101; 103 |
| X1, X2 | 105; 106 |
| Section 9 | 7 |
| 5.2 and T2 of section 13 | 2, 117 |
