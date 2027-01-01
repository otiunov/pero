# 142-config-system-space: test cases

Design iteration 1. The statements are those of `spec.md`, sections 5 and 9.

## Kinds

| Kind | Cases | Count | Who writes them |
| --- | --- | --- | --- |
| Acceptance, in the test process, `pero-config` and the contracts alone | 1 to 27 | 27 | The acceptance test author, target `config_system_space` |
| Acceptance, in the test process: the system space as the secret provider, the access map (`pero-access`) and the preflight check (`pero-preflight`, with the values of `pero-ops`) see it; no process started | 28 to 35 | 8 | The same target |
| Acceptance with a real process: the engine in the test process and a real `pero wrapper` for the step | 36, 37 | 2 | The same target |
| Unit | 38 to 40 | 3 | The developer, in `pero-config` |
| Reading | 41 to 46 | 6 | The code reviewer |
| Command | 47 to 51 | 5 | The developer, the code reviewer and the integration tester |

51 cases, 37 of them acceptance cases. The acceptance cases are written from section 4 of the specification, the public interface of the merged crates and the harness. Every case can fail: what would make it fail is said where it is not plain.

The prototype of the design held the substance of the cases 3 to 37 (specification, section 13); it had no case in the form of 1 and 2.

## Frozen tests

No frozen test changes, and there is no `frozen-change.diff`. The eight frozen targets of `pero-config` stay unchanged and green: `config_main`, `config_spaces`, `config_secrets`, `config_access`, `config_sources`, `config_open`, `config_links` and `config_link_premise` (case 48).

These frozen cases pin the refusal of the name `system`. Each is about `Spaces::load`, which this task does not change, so each holds as it is written:

| Target and test | What it pins | Statement |
| --- | --- | --- |
| `config_spaces`, `files_folder::case_30_a_space_file_for_the_built_in_space_is_refused_without_being_opened` | `system.toml` is `ConfigError::ReservedSpace` and is not opened | N2 |
| `config_spaces`, `file_values::case_43_the_space_files_are_read_in_the_byte_order_of_their_names` | The same, in the order of the files | N2 |
| `config_spaces`, `general::case_71_the_chain_of_every_error_and_the_text_of_an_ignored_folder_are_one_line` | The chain of that error | N2 |
| `config_access`, `access::case_30_administrators_and_the_other_spellings_are_no_keys_of_a_space_file` | `system.toml` with an `access` table is refused for its name | N2 |
| `config_spaces`, `spaces_root::case_49_a_folder_that_cannot_be_a_space_is_ignored_and_listed_with_its_reason` and `spaces_root::case_50_a_folder_named_system_makes_no_space` | A folder `system` is ignored with `Reserved`, and a load returns no space of that name | N1, N3 |
| `config_spaces`, `file_values::case_36_a_parent_is_a_space_name_other_than_system_and_the_name_of_the_space_itself` | `parent = "system"` is `ValueError::SystemParent` | N4 |
| `config_spaces`, `surface::case_01_the_crate_root_exports_the_spaces_and_the_constants_have_their_values` and `surface::case_03_every_new_error_and_every_ignored_folder_prints_the_text_of_the_specification` | `SYSTEM_SPACE` and the three texts | N6 |
| `config_secrets`, `provider::case_51_a_space_offers_the_names_of_its_own_file_and_of_the_file_of_its_parent` | A provider of loaded spaces answers `UnknownSpace` for `system` | N1, X1 |
| `config_access`, `mapping::case_37` to `case_39` | The map of 133 with the system space added by hand | X2 |

## Conventions

- `TMP` is a `tempfile::TempDir` of the test and `T` its path as text. A case starts with the folders `T/conf`, `T/conf/spaces.d` and `T/spaces`, and with the main file `T/conf/pero.toml`, which is empty unless the case names its text. Nothing is at `T/apps` and at `T/data` unless the case says so.
- `CFG(more)` is `Config::load(Some(T/conf/pero.toml), &Environment::new(pairs))`, where the pairs are `PERO_DAEMON_SPACES_ROOT` = `T/spaces`, `PERO_DAEMON_APPS_ROOT` = `T/apps`, `PERO_DAEMON_DATA_ROOT` = `T/data`, and `more`; a pair of `more` takes the place of a pair with the same name, so no name comes twice. It must be `Ok`. It reads the main file as it is at that moment.
- `LOAD(c)` is `Spaces::load(&c)`, which must be `Ok`.
- `SYS` is the `SpaceName` `system`, built from `pero_config::SYSTEM_SPACE`. A test builds a name with a helper that fails the test on an error.
- `NONE` is `SystemValues::default()`. `VARS(pairs)` is `NONE` with these pairs as `vars`. `FAILED(commands)` is `NONE` with these commands as `notify_failed`, and `RECOVERED(commands)` the same for `notify_recovered`.
- `HOOK(run)` is the `Hook` with this `run`, the `timeout` 1 minute, no `workdir` and no secret.
- `ADDED(s, c, v)` is a clone of `s` on which `add_system(&SYS, &c, &v)` returned `Ok(())`; the test fails on an `Err`. “The system space” of a case is `get(&SYS)` of that value, which must be `Some`.
- `REFUSED(s, name, c, v)` calls `add_system(&name, &c, &v)` on a clone of `s`, fails the test on an `Ok`, asserts that the clone is equal to `s` (A5), and returns the error. Every case that expects an error goes through it, so every such case holds A5.
- `CHAIN(e)` is the message of `e` and of every source behind it, joined by a colon and a space.
- A case that gives a zone other than `UTC` to a load or an addition and expects it to exist calls a helper first that fails with a message of its own when `jiff::tz::TimeZone::get` does not find `Europe/Berlin` (T3).

`MAIN`, a main file that sets every value of the daemon that a space sees:

```toml
timezone = "Europe/Berlin"
schedules_on = false

[vars]
REGION = "eu"

[pools]
db = 4
net = 8

[[notify.failed]]
run = "tell main"
timeout = "1m"

[[notify.recovered]]
run = "tell back"
timeout = "2m"

[administrators]
users = ["carol"]
groups = ["ops-admins"]
```

`BASE` is a case with `MAIN` as its main file, the folders `T/spaces/ops` and `T/spaces/zeta`, and the space file `T/conf/spaces.d/team.toml` with this text:

```toml
secrets_file = "/s/team.env"

[vars]
A = "t"

[pools]
db = 2

[access.users]
alice = "member"

[access.groups]
eng = "reader"
```

In `BASE`, `C` is `CFG([])` and `S` is `LOAD(C)`; `S` holds the spaces `ops`, `team` and `zeta`. No case reads the secrets file of `team`.

`VALUES`, the example of an addition:

- `vars`: `("PERO_EXE", "/opt/pero/bin/pero")`, `("B", "")`, `("A", " x $y 'z' ")`, in this order;
- `notify_failed`: `HOOK("tell failed")`, then `HOOK` of the two lines `a` and `b`, joined by a line feed;
- `notify_recovered`: one `Hook` with `run` equal to `tell ok`, `workdir` equal to `./w`, the `timeout` 1 second and the one secret `CHAT_TOKEN`.

For the cases 33 to 37:

- `FIX` is a fixture on a `pero_acceptance::Sandbox`, as the fixture of the target `ops_system_space` is. `R` is the parent folder of the apps root of the sandbox. The test creates the apps root; the folder `R/conf/spaces.d`; the folder `R/bin` with one file `tell`, which holds the line `#!/bin/sh` and has the mode `0o755`; and the folder `R/tools` with the program `P` = `R/tools/program`, which holds `RECORD` and has the mode `0o755`. The main file `R/conf/pero.toml` holds `MAIN2`. The space file `R/conf/spaces.d/team.toml` holds the two `access` tables of `BASE` and nothing else.
- `RECORD` is the shell script that writes the number of its arguments and each argument on a line of its own to `P.args`, its environment to `P.env` and the output of `pwd -P` to `P.cwd`, and ends with the code 0.
- `FC` is `Config::load` of that main file with `PERO_DAEMON_SPACES_ROOT`, `PERO_DAEMON_APPS_ROOT` and `PERO_DAEMON_DATA_ROOT` equal to the three roots of the sandbox, `PERO_DAEMON_PATH` equal to `R/bin`, a colon and `pero_acceptance::STEP_PATH`, and `PERO_DAEMON_KEEP_RUNS` equal to `90d`. `FS` is `LOAD(FC)`.
- `DVALUES` is what the daemon passes (specification, section 6): `vars` equal to the `pairs` of `pero_ops::system_vars(&FC, P)`, which must be `Ok`; `notify_failed` equal to the `commands` of `pero_ops::system_notify(FC.notify_failed())`; `notify_recovered` equal to the `commands` of `pero_ops::system_notify(FC.notify_recovered())`.
- `TEXT` is `pero_ops::PRUNE_WORKFLOW_YAML`, and `PRUNE` the `WorkflowName` built from `pero_ops::PRUNE_WORKFLOW_NAME`.

`MAIN2`:

```toml
[vars]
REGION = "eu"
PRUNE_EXTRA = "x"

[pools]
db = 4

[[notify.failed]]
run = "tell failed"
timeout = "1m"

[[notify.failed]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN"]

[[notify.recovered]]
run = "tell back"
timeout = "2m"

[administrators]
users = ["carol"]
groups = ["ops-admins"]
```

## Acceptance cases in the test process, `pero-config` alone

### The surface

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 1 | Nothing | Name the items from the crate root: `SystemValues`, `SystemSpaceError`, `SystemCommandError`. Coerce `Spaces::add_system` to `fn(&mut Spaces, &SpaceName, &Config, &SystemValues) -> Result<(), SystemSpaceError>`. Ask the compiler for `Debug + Clone + Default + PartialEq + Eq` of `SystemValues` and for `Debug + Clone + PartialEq + Eq + std::error::Error + Send + Sync + 'static` of the two error types. Build a `SystemValues` by naming its three public fields | It compiles. `SystemValues::default()` has three empty members and is equal to the value built from three empty lists | L1, section 4 |
| 2 | One value of every variant of the two error types, built by hand: `NotSystem` with the name `ops`; `AlreadyAdded`; `UnknownTimeZone` with `Mars/Olympus`; `VarKey` with the place 1 and the error of `VarName::new("bad")`; `VarTwice` with `A`, 0 and 2; `VarValue` with `B`, 1 and the value `x`, a tab, `y`; `Command` with `NotifyFailed`, the place 0 and each of the five `SystemCommandError` values, the third with the text `a`, a line feed, `b`; and `Command` with `NotifyRecovered`, the place 3 and `NoTimeout` | `to_string()` of each, and `CHAIN` of those with a source | Each text is the text of section 4 with the values in it: `the built-in space has the name system, and not ops`; `the spaces already hold the built-in space system`; `the setting timezone names the time zone "Mars/Olympus", which is not in the time zone database of the system`; `the key of the variable at place 1 of the system space is not a variable name`; `the variable A of the system space is given twice, at the places 0 and 2`; `the value "x\ty" of the variable B of the system space, at place 1, holds a control character`, where `\t` is a backslash and a `t`; `the default notification command at place 0 of the list notify_failed of the system space is not valid`, and with the place 3 and `notify_recovered`; `the command is empty`; `the working directory is empty`; `the working directory "a\nb" holds a control character`, where `\n` is a backslash and an `n`; `the command has no timeout`; `the timeout is zero`. The chain of the `VarKey` value starts with its text, a colon and a space, and goes on with the text of the error of `VarName::new("bad")`. Every text and every chain starts in lower case, does not end with a full stop and holds no control character | C9 |

### The addition and the values

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 3 | `BASE`; the zone helper | `add_system(&SYS, &C, &VALUES)` on a clone of `S` | `Ok(())`. `all()` has four spaces, with the names `ops`, `system`, `team`, `zeta` in this order. For the system space: `name()` is `SYS`; `file()`, `parent()`, `folder()` and `secrets_file()` are `None`; `managed_by()` is `ManagedBy::Api`; `access()` is empty; `apps_roots()` is `[T/apps]`; `timezone()` is `Europe/Berlin`; `schedules_on()` is `true`; `vars()` is the map with exactly `A` = ` x $y 'z' `, `B` = the empty text and `PERO_EXE` = `/opt/pero/bin/pero`; `pools()` is the map with exactly `db` = `Pool { owner: PoolOwner::Daemon, limit: 4 }` and `net` = `Pool { owner: PoolOwner::Daemon, limit: 8 }`; `notify_failed()` is equal to `VALUES.notify_failed` and `notify_recovered()` to `VALUES.notify_recovered` | A1, A2, V1 to V7 |
| 4 | A case with the folders `a`, `sys`, `syste`, `system-2`, `system_x`, `systems` and `t` in `T/spaces`; `c` = `CFG([])` | `ADDED(LOAD(c), c, NONE)` | The names of `all()` are `a`, `sys`, `syste`, `system`, `system-2`, `system_x`, `systems`, `t`, in this order. For each of the eight names, `get` returns the space of that name. A value that is put at the end, or at the place of a name that only begins alike, fails here | A2 |
| 5 | `BASE`; the zone helper | `ADDED(S, C, VALUES)` | For each of `ops`, `team` and `zeta`, `get` of the new value is equal to `get` of `S`. `files_folder()` and `ignored()` are equal to those of `S`. The new value is not equal to `S` | A3, A4 |
| 6 | (a) An empty main file; `c` = `CFG([("PERO_DAEMON_SCHEDULES_ON", "false")])`. (b) `BASE`, whose main file sets `schedules_on = false`; the zone helper | `ADDED(LOAD(c), c, NONE)`, and `ADDED(S, C, NONE)` | In both, `schedules_on()` of the system space is `true`. In (a) `c.schedules_on()` is `false`, `timezone()` is `UTC`, and `vars()`, `pools()`, `notify_failed()` and `notify_recovered()` are empty. In (b) the space `ops` has `schedules_on()` equal to `false`: the setting reaches every space but this one | V6, V8 |
| 7 | No main file: `c` is `Config::load(None, …)` with the three roots of `CFG`; nothing in `T/spaces` | `ADDED(LOAD(c), c, NONE)` | `LOAD(c)` has no space and `files_folder()` equal to `None`. Afterwards `all()` has one space, the system space, and `files_folder()` is still `None` | A1, A2, A3 |
| 8 | An empty main file; `c` = `CFG([])`; `s` = `LOAD(c)` | `ADDED(s, c, VARS(p))` for `p` = five pairs: `A` with the empty text; `B` with two spaces, `two`, two spaces, `spaces` and one space; `C_1` with the text made of `$HOME`, a space, `"q"`, a space, `'r'`, a space, one backslash, a space and `*`; `D` with `/a/b c`; and `E` with `ü→`. And once more with the five pairs in the opposite order | `vars()` holds exactly the five entries, each value byte for byte. The two results are equal | V2 |
| 9 | `BASE`; the zone helper | (a) `ADDED(S, C, VARS([("X", "1")]))`. (b) `ADDED(S, C, VARS([("REGION", "other")]))` | (a) `vars()` holds `X` alone: no `REGION` of the main file and no `A` of `team`. (b) `vars()` holds `REGION` = `other` alone. In both, `vars()` of `ops` still holds `REGION` = `eu` | V2, V8 |
| 10 | An empty main file; `c` = `CFG([])` | `ADDED(LOAD(c), c, v)` where `v.notify_failed` is `HOOK("one")`, `HOOK("two")`, `HOOK("one")` and `v.notify_recovered` is the recovered command of `VALUES` | `notify_failed()` has the three commands in this order, each equal to the one passed; `notify_recovered()` has the one command, with its `workdir`, its `timeout` of 1 second and its secret. A result with the two lists exchanged fails here | V7 |
| 11 | `BASE`; the zone helper | (a) `ADDED(S, C, NONE)`. (b) `ADDED(S, C, FAILED([HOOK("mine")]))` | (a) Both lists of the system space are empty, while `notify_failed()` of `ops` holds the command `tell main`. (b) `notify_failed()` holds `mine` alone, and `notify_recovered()` is empty | V7, V8 |
| 12 | `BASE`; the zone helper | `ADDED(S, C, NONE)` | `pools()` of the system space is equal to `pools()` of `zeta`, a space without a space file, and for `db` not equal to the entry of `team`, whose owner is `PoolOwner::Space` of `team` and whose limit is 2 | V5 |
| 13 | `BASE`; the zone helper. Then the main file is replaced by `[pools]` with `q = 1`, and `c2` = `CFG([("PERO_DAEMON_APPS_ROOT", "/elsewhere/apps")])`. `S` is the value loaded before the replacement | `ADDED(S, c2, NONE)` | For the system space: `apps_roots()` is `[/elsewhere/apps]`, `timezone()` is `UTC`, and `pools()` holds `q` alone, with the owner `Daemon` and the limit 1. For `ops`: `apps_roots()` is `[T/apps]`, `timezone()` is `Europe/Berlin` and `pools()` holds `db` and `net` | V3, V4, V5, V9 |
| 14 | `BASE`; the zone helper | `a` = `ADDED(S, C, VALUES)`; `b` = `ADDED(LOAD(C), C, VALUES)`; `d` = `ADDED(S, C, v)`, where `v` is `VALUES` without its last pair | `a` is equal to `b` and to a clone of `a`. `a` is not equal to `d` and not to `S`. The clone of `a` holds the system space | A4 |
| 15 | `BASE`; the zone helper | `ADDED(S, C, VALUES)`, then `LOAD(C)` again | The second load is equal to `S` and holds no system space | A7, N1 |
| 16 | `BASE`; the zone helper; `a` = `ADDED(S, C, VALUES)`; `m` = `CFG([("PERO_DAEMON_TIMEZONE", "Mars/Olympus")])` | `REFUSED(a, SYS, C, VALUES)`; `REFUSED(a, SYS, C, NONE)`; `REFUSED(a, SYS, m, VARS([("bad", "x")]))` | Each is `AlreadyAdded`. The system space of `a` still has the values of `VALUES` | A6, C1, C3 |

### The refusals

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 17 | `BASE`; the zone helper; `m` as in case 16; `a` = `ADDED(S, C, NONE)` | `REFUSED(S, n, C, NONE)` for `n` = `ops`, `sys`, `systems` and `system-2`; `REFUSED(S, ops, m, VARS([("bad", "x")]))`; `REFUSED(a, ops, C, NONE)` | Each is `NotSystem` with the name that was passed. `S` has no space `sys`, `systems` or `system-2` afterwards, and `ops` is unchanged | C1, C2, A5, N5 |
| 18 | `BASE`; the zone helper | `REFUSED(S, SYS, c, v)` for `c` = `CFG([("PERO_DAEMON_TIMEZONE", z)])` with `z` = `Mars/Olympus` and `Etc/Unknown`, each with `v` = `NONE` and with `v` = `VARS([("bad", "x")])` | Each is `UnknownTimeZone` with `value` equal to `z`: the zone is asked in front of the variables | C1, C4, A5 |
| 19 | (a) An empty main file; `c` = `CFG([])`, whose zone is `UTC`. (b) The zone helper; `c` = `CFG([("PERO_DAEMON_TIMEZONE", "Europe/Berlin")])` | `ADDED(LOAD(c), c, NONE)` | `Ok` in both; `timezone()` is `UTC` in (a) and `Europe/Berlin` in (b). Case (a) calls no helper: it holds on a machine without a time zone database | C4, V4 |
| 20 | An empty main file; `c` = `CFG([])`; `s` = `LOAD(c)` | `REFUSED(s, SYS, c, VARS([("OK", "1"), (k, "v")]))` for `k` = the empty text, `region`, `1A`, `A-B`, `A B`, `Ä`, `A` followed by a line feed and `B`, and `A` repeated 65 times | Each is `VarKey` with `place` equal to 1 and `source` equal to the error that `VarName::new(k)` returns. `CHAIN` of each is one line without a control character. A key of 64 times `A` in the same place is `Ok` | C5, C9 |
| 21 | As case 20 | `REFUSED` with `VARS` of: (a) `("A", "1")`, `("B", "2")`, `("A", "3")`; (b) `("A", "1")`, `("A", "1")`; (c) `("A", "1")`, `("A", "2")`, `("A", "3")` | `VarTwice` with the key `A` and: (a) `first` 0, `place` 2; (b) `first` 0, `place` 1, although the two values are equal; (c) `first` 0, `place` 1 | C6 |
| 22 | As case 20 | `REFUSED` with `VARS([("A", "1"), ("B", x)])` for `x` = `a`, a tab, `b`; `a`, a line feed, `b`; a carriage return; the character U+0000; U+007F; U+0085. Then `ADDED` with `VARS([("A", ""), ("B", " "), ("C", "ü")])` | Each refusal is `VarValue` with the key `B`, the place 1 and `value` equal to `x`, and its text holds no control character. The last call is `Ok` | C7, C9 |
| 23 | As case 20 | `REFUSED` with `VARS` of: (a) `("A", "1")`, `("A", x)`, where `x` is `a`, a line feed, `b`; (b) `("A", x)`, `("bad", "")`; (c) `("bad", x)`, `("A", "1")`, `("A", "2")` | (a) `VarTwice` with the place 1: whether the key is new is asked in front of the value. (b) `VarValue` with the place 0: the pairs go in their order, and a later key is not looked at first. (c) `VarKey` with the place 0 | C1, C5 to C7 |
| 24 | As case 20. `E1` is `HOOK("")`; `E2` is `HOOK("x")` with `workdir` equal to `Some` of the empty text; `E3` is `HOOK("x")` with `workdir` equal to `a`, a line feed, `b`; `E4` is `HOOK("x")` with no `timeout`; `E5` is `HOOK("x")` with a `timeout` of zero | For each `Ei`: `REFUSED(s, SYS, c, FAILED([HOOK("ok"), Ei]))` and `REFUSED(s, SYS, c, RECOVERED([Ei]))` | The first is `Command` with `list` equal to `CommandList::NotifyFailed`, `place` 1 and the source, the second `Command` with `CommandList::NotifyRecovered`, `place` 0 and the same source: `EmptyRun`, `EmptyWorkdir`, `WorkdirControlCharacter` with the text, `NoTimeout`, `ZeroTimeout` | C8 |
| 25 | As case 20 | `REFUSED` with: (a) `FAILED` of one command with an empty `run`, an empty `workdir` and no `timeout`; (b) `FAILED` of one command with `run` equal to `x`, an empty `workdir` and no `timeout`; (c) `FAILED` of one command with `run` equal to `x`, the `workdir` `a`, a line feed, `b`, and a `timeout` of zero; (d) values with `notify_failed` = `[E5]` and `notify_recovered` = `[E1]`; (e) `FAILED([HOOK("ok"), E4, E1])`; (f) values with `vars` = `[("bad", "")]` and `notify_failed` = `[E1]` | (a) `EmptyRun`. (b) `EmptyWorkdir`. (c) `WorkdirControlCharacter`. (d) `Command` with `NotifyFailed`, the place 0 and `ZeroTimeout`: the list `failed` goes first. (e) `Command` with the place 1 and `NoTimeout`. (f) `VarKey` with the place 0: the variables go in front of the commands | C1, C8 |
| 26 | As case 20 | `ADDED(s, c, v)` where `v.notify_failed` holds: a command whose `run` is `a`, a line feed, a tab, `b`; a command with the `workdir` `./x y`; a command with the `workdir` `/abs`; a command with the secrets `B_TOKEN`, `A_TOKEN`, `B_TOKEN`; and a command with a `timeout` of 1 second | `Ok`. `notify_failed()` is equal to `v.notify_failed`, the secrets in the order and the number in which they were passed | C8, V7 |

### The reserved name

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 27 | A case with the folders `system` and `ops` in `T/spaces`; `c` = `CFG([])`; `s` = `LOAD(c)` | `ADDED(s, c, NONE)` | Before: `s.ignored()` has one entry, with the path `T/spaces/system` and the reason `IgnoredReason::Reserved`, and `s.get(&SYS)` is `None`. Afterwards `ignored()` is equal to `s.ignored()`, `all()` holds `ops` and `system`, and `folder()` of the system space is `None`, while `folder()` of `ops` is `T/spaces/ops` | N3, A3 |

N1, N2, N4 and N6 are held by the frozen cases of the table above and by case 48.

## Acceptance cases in the test process, with the merged parts

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 28 | `BASE`; the zone helper; `a` = `ADDED(S, C, VALUES)`; `p` = `EnvFileSecrets::new(&a)` | `p.names(&SYS)`; `p.fetch(&SYS, &[])`; `p.fetch(&SYS, &[CHAT_TOKEN])`; `p.fetch(&SYS, &[B_TOKEN, A_TOKEN, B_TOKEN])` | `Ok` of an empty set; `Ok` of an empty map; `SecretsError::NotDefined` with `space` equal to `SYS` and `names` equal to `[CHAT_TOKEN]`; `NotDefined` with `SYS` and the names `A_TOKEN`, `B_TOKEN`, in this order. Nothing exists at `/s`, and no call fails for it | X1 |
| 29 | `BASE`; the zone helper; `early` = `EnvFileSecrets::new(&S)`, built in front of the addition; then `a` = `ADDED(S, C, VALUES)` | `early.names(&SYS)` | `SecretsError::UnknownSpace` with `SYS`: a provider is built after the addition | X1 |
| 30 | `BASE`; the zone helper; `a` = `ADDED(S, C, VALUES)`. `MAP(x)` is the conversion of 133, section 10, without its last line: the administrators of `C` as subjects, and for every space of `x.all()` its name with the entries of its `access()` | `m` = `MAP(a)`. `h` = the map of the same administrators and of the grants of `MAP(S)` with one entry more, `SYS` with `Grants::new()`. Then, for each of `Identity::new("carol", [])`, `Identity::new("dave", ["ops-admins"])` and `Identity::owner("pero", [])`: `m.check(&i, None, Reader)` and `m.check(&i, Some(&SYS), needed)` for `needed` = `Reader`, `Member` and `Administrator` | `m` is equal to `h`, holds four spaces and has no grant for `SYS`. Every check is `Ok`; the scope of the first lists `SYS` with the level `Administrator`, and the scope of each of the others has that level for `SYS` | X2 |
| 31 | As case 30 | For each of `Identity::new("alice", [])`, who is a member of `team`, `Identity::new("bob", ["eng"])`, who is a reader of `team`, and `Identity::new("mallory", [])`: `m.check(&i, None, Reader)` and `m.check(&i, Some(&SYS), Reader)` | The first is `Ok` with a scope that does not list `SYS`; for `alice` it lists `team` with `Member`. The second is `AuthorizationError::NotVisible` with `space` equal to `SYS` | X2 |
| 32 | `BASE`; the zone helper | `MAP(S).check(&Identity::new("carol", []), Some(&SYS), Reader)`, on the map of the spaces in front of the addition | `NotVisible` with `SYS`: an access map is built after the addition | X2 |
| 33 | `FIX`; `a` = `ADDED(FS, FC, DVALUES)` | `TargetSpace::of(&FC, space)` for the system space | Equal to the `TargetSpace` with: `name` `SYS`; `managed_by` `Api`; `vars` exactly `PERO_EXE` = `P`, `PRUNE_DATA_ROOT` = the data root of the sandbox, `PRUNE_KEEP_RUNS` = `90d` and `REGION` = `eu`; `pools` exactly `db` with the owner `Daemon` and the limit 4; `apps_roots` the apps root of the sandbox alone; `path` equal to `FC.path()`; `notify_failed` equal to `[HOOK("tell failed")]`; `notify_recovered` the one command `tell back` with the `timeout` 2 minutes | X3 |
| 34 | As case 33; `names` = `EnvFileSecrets::new(&a).names(&SYS)` | `check_file(TEXT.as_bytes(), &CheckEnvironment::of(&FC, space, names.as_ref(), None)).report` | No finding. The layers are `file` and `environment`. Three commands, in this order: the step `prune`, the entry 0 of `notify_failed` and the entry 0 of `notify_recovered`, each with the apps root as its working directory. So the command `tell chat`, which names a secret, is not a command of the space, and `PRUNE_EXTRA` is no variable of it. The report of `TargetSpace::of(&FC, space).environment(names.as_ref(), None)` is equal | X4 |
| 35 | `FIX`; `b` = `ADDED(FS, FC, NONE)`; `names` as in case 34, for `b` | The same `check_file` for the system space of `b` | Exactly two findings, both of the layer `environment` and for no step; one names `PERO_EXE` and the other `PRUNE_DATA_ROOT`. One command, the step `prune`. A space that took `REGION` or a command from the main file would give another list | X4, V8 |

## Acceptance cases with a real process

The engine runs in the test process, on `#[tokio::test(flavor = "local")]`. Its clock is a `ManualClock` at `pero_acceptance::t0()`, which no case moves. Its launcher is `pero_acceptance::launcher` of the sandbox, its settings are `EngineSettings::new(STEP_PATH, "testhost")`, and its store is a `FileStore` on the data root of the sandbox. A run is started with `RunStart::manual(SYS, PRUNE, a user, the day that ends at t0(), 7)`. Every wait goes through `pero_acceptance::within`.

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 36 | `FIX`; `a` = `ADDED(FS, FC, DVALUES)`; `ensure_built_in(&store, &SYS, &PRUNE, TEXT, t0(), check)` with the check of case 34 answered `Created` with the version 1. An engine with `FS`, the spaces in front of the addition, and `EnvFileSecrets::new(&FS)` | `start_run` | `StartRunError::UnknownSpace` with `SYS`. No file `P.args` exists: nothing was started | X5 |
| 37 | As case 36, with an engine that has `a` and `EnvFileSecrets::new(&a)` | `start_run`, then `end()` | The run ends `success`. `P.args` holds the three lines `2`, `prune`, `--step`. Among the lines of `P.env`, those whose name begins with `PERO_VAR_` are exactly `PERO_VAR_PERO_EXE` = `P`, `PERO_VAR_PRUNE_DATA_ROOT` = the data root of the sandbox, `PERO_VAR_PRUNE_KEEP_RUNS` = `90d` and `PERO_VAR_REGION` = `eu`. The folder of `P.cwd`, with links resolved, is the apps root of the sandbox, with links resolved | X5, V2, V3 |

## Unit cases

| # | What | Statement |
| --- | --- | --- |
| 38 | The place of the system space in a list that is empty, in one whose names all come in front of `system`, and in one whose names all come behind it | A2 |
| 39 | A thousand pairs with different keys pass; with one more pair that repeats the first key, the answer is `VarTwice` with `first` 0 and `place` 1 000 | C5, C6 |
| 40 | A loop over texts as keys, values, `run` and `workdir`, among them the empty text, a text of 10 000 characters, texts with a control character, texts that are not ASCII: every call returns `Ok` or an `Err`, and none panics | C10 |

## Reading cases

| # | What the code reviewer reads | Statement |
| --- | --- | --- |
| 41 | `add_system` and every function that only it calls: no `std::fs`, no question about a path, no environment, no clock, no randomness, no `log` record, no print, no `unsafe`, no `cfg(target_os)`, no `unwrap`, no `expect`, no panic and no indexing that can panic; at most one call of `jiff`, for a zone text other than `UTC` | L2, C10 |
| 42 | `git diff main -- crates/pero-config`: three files, `src/spaces.rs`, `src/lib.rs` and the new `src/system.rs`. In `src/spaces.rs`, `Spaces::load` and every function that it calls are unchanged, except for the visibility of one. No merged error type has a new variant or member | L3, L4, N1 |
| 43 | The public items that the diff adds are those of section 4 and no other: no public constructor of `Space`, no public field, no call that removes or replaces a space | L1, N5 |
| 44 | The comments of `Spaces`, of `Space::managed_by` and of `add_system`, and the new paragraph of the crate documentation, say what L5 lists, and no sentence of the crate documentation still says that every space has a space file or a folder | L5 |
| 45 | The values of the new `Space`: each member is set from the origin that the table of 5.2 names, and `schedules_on` is the literal `true` | V1 to V9 |
| 46 | `git diff --stat main -- tests/acceptance`: only new files below `tests/acceptance/tests/config_system_space/`. No file of that target builds a `Command` or names a path of the binary | T4, T6 |

## Command cases

| # | Command | Expected | Statement |
| --- | --- | --- | --- |
| 47 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, and then `scripts/check.sh` | Both pass | T7 |
| 48 | `cargo test -p pero-acceptance --test config_main --test config_spaces --test config_secrets --test config_access`, then the same for `config_sources`, `config_open`, `config_links` and `config_link_premise`; and `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets tests/acceptance/tests/config_access tests/acceptance/tests/config_sources tests/acceptance/tests/config_open tests/acceptance/tests/config_links tests/acceptance/tests/config_link_premise` | Every test passes, and the diff is empty | N1, N2, N4, N6, T6 |
| 49 | `cargo test -p pero-config` and `cargo clippy -p pero-config --all-targets -- -D warnings` | Both pass | L1, L2 |
| 50 | `cargo test -p pero-acceptance --test config_system_space`, three times in a row, by the integration tester | Every test passes each time; the cases 36 and 37 do not differ between the runs | X5, T4, T5 |
| 51 | `git diff --exit-code main -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml` | Empty | L3 |
