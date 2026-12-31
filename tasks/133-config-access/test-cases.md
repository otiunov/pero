# 133-config-access: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6; “5.3”, “5.4” and “7” are sections of it, “D9” is a decision of its section 2, and “130 F3” is a statement of `tasks/130-config-main/spec.md`.

Task 136-config-open changed one case of this file, 50, which is a command. The old and the new text stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/config_access/` from the specification, before development, by a session that does not read the implementation, and frozen. The folder is one test target, `config_access`, with a `main.rs` that lists its modules, as `config_spaces` is. The tests call `pero-config` in process, through its public items only, on temporary folders that they make themselves and that remove themselves, without a clock, without the network and without waiting. None starts `pero`. The cases 37 to 39 also call the public items of `pero-access`, to show that the data of this task builds the mapping of 140.
- **I**: integration with the real system: one test of the same target, in a module of its own, written and frozen with the tests of kind A, that asks the user database of the machine through `pero_platform`. Its expected values are read at run time, so no name of a real user stands in a frozen file. It is case 42.
- **U**: unit test next to the code, written by the developer.
- **R**: review: a check of the code by the code reviewer, reading the local diff between main and the task branch.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.

The cases by kind: 41 of kind A (1 to 41), 1 of kind I (42), 1 of kind U (43), 4 of kind R (44 to 47) and 8 of kind C (48 to 55).

No case starts a daemon: nothing calls the two methods from the binary before 300. No case needs root, and none depends on who runs it, except case 42, which says what it needs.

Every expected value of the kinds A and I below was produced on macOS by a throwaway implementation of the interface, with the cases written out as tests against its public items (`notes.md` says where it lies and what ran). Nothing ran on Linux. Nothing in the expected values differs by system: no case compares a text that the operating system writes.

## Conventions for the tests

- **The case folder.** `t` is the path of a new `tempfile::tempdir()`, as a text. A *case folder* is such a folder with the file `<t>/pero.toml`, whose text is empty, and the empty folder `<t>/spaces`. Every case, every row of a list of rows, and every part of a case that says “new”, starts with a new case folder. `MF` is the text `<t>/pero.toml`, and `SF(x)` is `<t>/spaces.d/x.toml`.
- **Writing.** `main(text)` replaces the text of `MF`. `space(x, text)` writes `text` to `SF(x)` and creates `<t>/spaces.d` first when it is not there. `folder(x)` creates the empty folder `<t>/spaces/x`. Where a text is written inside the call, as in `main('…')`, the two outer single quotes are not part of the text; a text that holds a single quote is written after the words “with the text”.
- **Texts of files.** A text is written here on one line, with `<LF>` for a line feed. Every other character is itself, a backslash too: `\t` in a text is a backslash and the letter t, which TOML reads as a tab inside a string in double quotes. What cannot be seen has a name: `<TAB>` a tab, `<SP>` a space where it would be hard to see or to count, `<NUL>` U+0000, `<DEL>` U+007F, `<NEL>` U+0085, `<NBSP>` U+00A0, `<BOM>` U+FEFF, and `<COMB>` U+0301, the combining acute accent. `é` is the one character U+00E9. In an expected name the same names stand for the characters themselves.
- **The environment is a value.** `env([…])` stands for `Environment::new([…])`. `ROOTS` is the four pairs `PERO_DAEMON_SPACES_ROOT=<t>/spaces`, `PERO_DAEMON_APPS_ROOT=/x/apps`, `PERO_DAEMON_DATA_ROOT=/x/data` and `PERO_DAEMON_SOCKET=/x/pero.sock`. No test reads or changes the environment or the current directory of its process.
- **Loading.** `config(pairs…)` stands for `Config::load(Some(MF), &env(ROOTS followed by the pairs))`, so a pair with the name of a pair of `ROOTS` takes its place, and `client(pairs…)` for `ClientConfig::load` with the same arguments. `spaces()` stands for `Spaces::load(&c)`, where `c` is the value of `config()`, which must succeed. “Loads” means that the call returns `Ok`. “Both loads” means `config()` and `client()`.
- **Subjects.** `U(x)` is `AccessSubject::User` and `G(x)` is `AccessSubject::Group`, each with the text `x`. A set is written `{U(carol), G(ops)}`, a map `{U(alice): member, G(eng): reader}`, with `reader` for `AccessLevel::Reader` and `member` for `AccessLevel::Member`. Sets and maps are compared with `==` against a value that the test builds.
- **Errors.** `Value(setting, place, source)` stands for `ConfigError::Value` with that `setting`, the origin `ValueOrigin::File` with the file, the line and the column of the place, and a source that equals the `ValueError`; the place `MF:2:19` is the file `MF`, line 2, column 19. `File(place, start)` stands for `ConfigError::File` with the file, the line and the column of the place and a message that starts with `start`; `File(MF:3)` fixes the file and the line only, and `File(MF)` the variant and the file only, as 130 F3 allows. `Empty`, `Control(x)`, `Twice(x)`, `NoLevel(x)` and `AdminLevel` stand for `ValueError::Empty`, `ControlCharacter { value: x }`, `NamedTwice { value: x }`, `NotAnAccessLevel { value: x }` and `AdministratorLevel`. A test names the variant it expects and treats every other result as a failure, with a wildcard arm; it never matches an error enum of the crate exhaustively and never counts the rows of `SETTINGS`.
- **The chain** of an error is built by the test from `Display` and `source()`, with `: ` between the texts.
- **Named texts.** `ADMINS` is `[administrators]<LF>users = ["carol"]<LF>groups = ["ops", "Domain Admins"]<LF>`. `TEAM` is `[access.users]<LF>alice = "member"<LF>"bob@corp.example" = "reader"<LF><LF>[access.groups]<LF>eng = "reader"<LF>'CORP\data leads' = "member"<LF>`, and `TEAM_ACCESS` is `{U(alice): member, U(bob@corp.example): reader, G(eng): reader, G(CORP\data leads): member}`. `PROD` is `apps_root = "/srv/prod/apps"<LF>timezone = "UTC"<LF>schedules_on = true<LF>secrets_file = "/etc/pero/secrets/prod.env"<LF><LF>[vars]<LF>BUCKET = "prod"<LF><LF>[pools]<LF>db = 2<LF><LF>[[notify.failed]]<LF>run = "./page.sh"<LF>timeout = "2m"<LF>`.
- **The mapping of 140.** `build(c, s, more…)` is what 300 does, written in the test: every subject is turned into a `pero_access::Subject` of the same kind and name (`Subject::user`, `Subject::group`); the administrators are those of the `Config` `c`; the spaces are every space of `s.all()` with the entries of its `access()`, and every name of `more` with no entry; the result is that of `AccessMap::new`. Identities are built with `Identity::new(name, groups)` and `Identity::owner(name, groups)`; `none` is a list of no groups. `levels(i)` is `check(&i, None, AccessLevel::Reader)` of the built map, which must succeed, as the map of its `levels()`.
- **Folders in values.** The paths that a value names outside `<t>`, such as `/x/data` and `/etc/pero/secrets/prod.env`, do not exist. Nothing looks at them.
- **Names that stay unknown.** The names that the tests use as no key, no level and no variable are listed in section 10 of the specification, in the note for later tasks of the crate.

## The public items

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Name `AccessSubject` from the crate root. Compile-time checks with generic functions and function pointers | `AccessSubject` is `Debug + Clone + PartialEq + Eq + PartialOrd + Ord + std::hash::Hash + Send + Sync + 'static`. `Config`, `Space`, `Spaces` and `ValueError` are still `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`. These coercions compile: `Config::administrators` to `fn(&Config) -> &BTreeSet<AccessSubject>`; `Space::access` to `fn(&Space) -> &BTreeMap<AccessSubject, AccessLevel>`, with `AccessLevel` of `pero_contracts::api`; `AccessSubject::name` to `fn(&AccessSubject) -> &str`; `AccessSubject::User` and `AccessSubject::Group` to `fn(String) -> AccessSubject` | 5.3 | A |
| 2 | Subjects built by the test | `name()` of `U(alice)`, of `G(Domain Users)` and of a user with the empty text; comparisons; a sort of the list `G(a)`, `U(b)`, `G(B)`, `U(a)`, `U(B)`, `U(é)` and a group with the empty text, written `G()`; `format!("{:?}")` of `U(alice)` and `G(eng)` | The names are `alice`, `Domain Users` and the empty text. `U(eng)` differs from `G(eng)` and from `U(Eng)` and equals `U(eng)`. The sorted list is `U(B)`, `U(a)`, `U(b)`, `U(é)`, `G()`, `G(B)`, `G(a)`. The two texts are `User("alice")` and `Group("eng")` | R4, R5, N5 | A |
| 3 | The three new `ValueError` variants, built by the test | `to_string()` and `source()` of each, with the values of the list “Messages” below | The texts of the list. `source()` of each is `None` | 5.4, G2 | A |

### Messages (case 3)

```text
NotAnAccessLevel { value: admin }
  "admin" is not an access level of a space: expected reader or member
NotAnAccessLevel { value: a<LF>b }
  "a\nb" is not an access level of a space: expected reader or member
AdministratorLevel
  a space does not give the level administrator: the administrators are named in the main file, under the key administrators
NamedTwice { value: carol }
  "carol" is named twice
NamedTwice { value: a"b\c<TAB>d }
  "a\"b\\c\td" is named twice
```

## The main file: what is accepted

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 4 | New case folder | `Config::load(None, &env(ROOTS))`; `config()` with the empty main file; then for each text of the list “Case 4” below: `main(text)`, `config()`, `client()` | Every load succeeds, and `administrators()` is empty each time | M2, M9 | A |
| 5 | For each text of the list “Case 5” below, a new case folder with `main(text)` | `config()`; the subjects of `administrators()` in the order of the set; `client()` | `administrators()` is `{U(carol), G(ops), G(Domain Admins)}`, in the order `U(carol)`, `G(Domain Admins)`, `G(ops)`. The client loads, and its `file()`, `socket()` and `log_level()` equal those of the `Config` | M2, M10, R4, M9, 5.1 | A |
| 6 | New case folder | `main('[administrators]<LF>groups = ["ops"]<LF>')`, `config()`; then `main('[administrators]<LF>users = ["carol", "dave"]<LF>')`, `config()` | `{G(ops)}`; `{U(carol), U(dave)}` | M2 | A |
| 7 | New case folder; `main` with the text `[administrators]<LF>users = [" carol ", "CORP\\dave", "erin@corp.example", "uid:1000", "é", "1001", "Carol", "root", "a\"b", "e<COMB>"]<LF>groups = ['Domain Users', 'a.b', 'x:y', "<NBSP>", " "]<LF>` | `config()` | `administrators()` is the set of these fifteen: the users `<SP>carol<SP>`, `CORP\dave`, `erin@corp.example`, `uid:1000`, `é`, `1001`, `Carol`, `root`, `a"b` and `e<COMB>`; the groups `Domain Users`, `a.b`, `x:y`, `<NBSP>` and a single space. Nothing is trimmed, changed in case or in Unicode form, or looked up | N1, N3, N4 | A |
| 8 | New case folder; `main('[administrators]<LF>users = ["ops"]<LF>groups = ["ops"]<LF>')` | `config()` | `{U(ops), G(ops)}` | N5, M5 | A |
| 9 | New case folder | `main(ADMINS)`, `config()` as `before`; then `main` with the line `path = "/opt/bin:/usr/bin"<LF>` followed by `ADMINS`, `config()` as `after` | `after.path()` is `/opt/bin:/usr/bin`. `after.administrators()` equals `before.administrators()` and is `{U(carol), G(ops), G(Domain Admins)}` | M11 | A |
| 10 | New case folder | Four loads: `first` with `ADMINS`; `second` with `[administrators]<LF>users = ["carol"]<LF>groups = ["ops"]<LF>`; `third` with `[administrators]<LF>groups = ["Domain Admins", "ops"]<LF>users = ["carol"]<LF>`; `fourth` with the empty text. Then, with `BODY` = `max_steps = 4<LF>keep_logs = "30d"<LF>timezone = "UTC"<LF>schedules_on = false<LF><LF>[vars]<LF>A = "b"<LF><LF>[pools]<LF>db = 2<LF>`: `without` with `BODY`, and `with` with `BODY`, a line feed and `ADMINS` | `first != second`, `first == third`, `first != fourth`, and `fourth.administrators()` is empty. `without` and `with` agree in `file()`, `spaces_root()`, `apps_root()`, `data_root()`, `socket()`, `path()`, `max_steps()`, `keep_logs()`, `keep_runs()`, `max_size_mb()`, `log_level()`, `timezone()`, `schedules_on()`, `vars()`, `pools()`, `notify_failed()` and `notify_recovered()`; `with.max_steps()` is 4; and `without != with` | M10, M11, G3 | A |

### Case 4: texts that name nobody

```text
# nothing<LF>
max_steps = 4<LF>[vars]<LF>A = "b"<LF>
[administrators]<LF>
administrators = {}<LF>
[administrators]<LF>users = []<LF>groups = []<LF>
[administrators]<LF>users = []<LF>
administrators = { groups = [] }<LF>
```

### Case 5: the forms of TOML

```text
[administrators]<LF>users = ["carol"]<LF>groups = ["ops", "Domain Admins"]<LF>
administrators = { users = ["carol"], groups = ["ops", "Domain Admins"] }<LF>
administrators.users = ["carol"]<LF>administrators.groups = ["ops", "Domain Admins"]<LF>
[administrators]<LF>groups = [<LF>  "ops",<LF>  'Domain Admins',<LF>]<LF>users = ["carol"]<LF>
max_steps = 4<LF><LF>[vars]<LF>A = "b"<LF><LF>[administrators]<LF>users = ["carol"]<LF>groups = ["ops", "Domain Admins"]<LF><LF>[pools]<LF>db = 2<LF>
```

## The main file: what the reader refuses

In the cases 11 to 14 every row is a new case folder with `main(text)`, and the expected error is that of both loads.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 11 | Each row of the list “Case 11” below | Both loads | The error of the row | M3, M9 | A |
| 12 | Each row of the list “Case 12” below | Both loads | `File` at the place of the row, with a message that starts with `unknown field`, a space and the key of the row between two grave accents | M3, D20 | A |
| 13 | `[administrators]<LF>users = ["a"]<LF>[administrators]<LF>groups = ["b"]<LF>`; and `[administrators]<LF>users = ["a"]<LF>users = ["b"]<LF>` | Both loads | `File(MF:3)` for each | M3 | A |
| 14 | Each row of the list “Case 14” below | Both loads | `File` at the place of the row, with a message that starts with `unknown field`, a space and the key of the row between two grave accents | S1, 130 F2 | A |

### Case 11: values of the wrong type

```text
administrators = "carol"<LF>                              File(MF:1:18)
administrators = ["carol"]<LF>                            File(MF:1:18)
administrators = [["carol"], ["ops"]]<LF>                 File(MF:1:18)
administrators = 1<LF>                                    File(MF:1:18)
administrators = true<LF>                                 File(MF:1:18)
[administrators]<LF>users = "carol"<LF>                   File(MF:2:9)
[administrators]<LF>users = { carol = true }<LF>          File(MF:2:9)
[administrators]<LF>groups = 7<LF>                        File(MF:2:10)
[administrators]<LF>users = ["carol", 7]<LF>              File(MF:2)
[administrators]<LF>users = [{ name = "carol" }]<LF>      File(MF:2)
[administrators]<LF>users = [["carol"]]<LF>               File(MF:2)
[administrators.users]<LF>carol = "x"<LF>                 File(MF)
[[administrators]]<LF>users = ["carol"]<LF>               File(MF)
```

The third row is the one that a reader without the guard against arrays would accept, by the position of the two lists.

### Case 12: unknown keys of the table

```text
[administrators]<LF>users = ["carol"]<LF>tokens = ["x"]<LF>   MF:3:1    tokens
[administrators]<LF>user = ["carol"]<LF>                      MF:2:1    user
[administrators]<LF>Users = ["carol"]<LF>                     MF:2:1    Users
administrators = { group = ["ops"] }<LF>                      MF:1:20   group
[administrators.tokens]<LF>a = 1<LF>                          MF:1:17   tokens
[administrators]<LF>reader = ["carol"]<LF>                    MF:2:1    reader
```

### Case 14: names that are no key of the main file

```text
[access.users]<LF>alice = "member"<LF>                 MF:1:2   access
access = { users = { alice = "member" } }<LF>          MF:1:1   access
admins = ["carol"]<LF>                                 MF:1:1   admins
administrator = ["carol"]<LF>                          MF:1:1   administrator
Administrators = { users = ["carol"] }<LF>             MF:1:1   Administrators
```

## The main file: values that are refused

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | Each row of the list “Case 15” below: a new case folder with `main(text)` | Both loads; the chain of the error of `config()` | Both are `Value(administrators, place, source)` with the place and the source of the row. The chain holds no character for which `char::is_control` is true | M4, N2, M9, G2 | A |
| 16 | Each row of the list “Case 16” below: a new case folder with `main(text)`. Then a new case folder with `main('[administrators]<LF>users = ["carol", "Carol", "carol<SP>"]<LF>groups = ["carol"]<LF>')` | Both loads for the rows; `config()` for the last text | For the rows, both are `Value(administrators, place, Twice(name))`. The last text loads, and `administrators()` has four subjects: another case, one more space and the other kind are not twice | M5, M9, N5 | A |
| 17 | New case folder; the seven parts of the list “Case 17” below, each with `main(text)` | The loads that the part names | The error of the part | M6, M7 | A |
| 18 | New case folder; `main(ADMINS)` | For each of `PERO_DAEMON_ADMINISTRATORS`, `PERO_DAEMON_ACCESS` and `PERO_DAEMON_ADMINISTRATORS_USERS`: `config((V, "carol"))` and `client((V, "carol"))`. Then a walk over `SETTINGS` | Each load is `ConfigError::UnknownVariable` with that variable. No row of `SETTINGS` has the name `administrators` or `access`, and none has the variable `PERO_DAEMON_ADMINISTRATORS` or `PERO_DAEMON_ACCESS` | M8, D12 | A |
| 19 | New case folder | The chain of the error of `config()` after `main('[administrators]<LF>users = ["carol", "dave", "carol"]<LF>')`; of `client()` after `main('[administrators]<LF>groups = [""]<LF>')`; of `config()` after `main('[administrators]<LF>groups = ["a\tb"]<LF>')` | `the setting administrators is not valid in the configuration file <MF>, line 2, column 27: "carol" is named twice`; `the setting administrators is not valid in the configuration file <MF>, line 2, column 11: the value is empty`; `the setting administrators is not valid in the configuration file <MF>, line 2, column 11: "a\tb" holds a control character`, in which `\t` is a backslash and the letter t | 5.4, G2, M4, M5 | A |

### Case 15: names that are refused

```text
[administrators]<LF>users = ["carol", ""]<LF>                          MF:2:19   Empty
[administrators]<LF>groups = [""]<LF>                                  MF:2:11   Empty
[administrators]<LF>groups = ['']<LF>                                  MF:2:11   Empty
[administrators]<LF>groups = ["a\tb"]<LF>                              MF:2:11   Control(a<TAB>b)
[administrators]<LF>groups = ["a<TAB>b"]<LF>                           MF:2:11   Control(a<TAB>b)
[administrators]<LF>users = [<LF>  "ok",<LF>  "a\u0085b",<LF>]<LF>     MF:4:3    Control(a<NEL>b)
[administrators]<LF>users = ["\u007F"]<LF>                             MF:2:10   Control(<DEL>)
[administrators]<LF>users = ["\u0000"]<LF>                             MF:2:10   Control(<NUL>)
[administrators]<LF>users = ["a\nb"]<LF>                               MF:2:10   Control(a<LF>b)
administrators = { users = ["x"], groups = [""] }<LF>                  MF:1:45   Empty
```

### Case 16: a name twice in one list

```text
[administrators]<LF>users = ["carol", "dave", "carol"]<LF>             MF:2:27   carol
[administrators]<LF>users = ["ops"]<LF>groups = ["ops",<LF>  "ops"]<LF>    MF:4:3    ops
[administrators]<LF>users = ["a", 'a']<LF>                             MF:2:15   a
[administrators]<LF>groups = ["x", "y", "x", "y"]<LF>                  MF:2:21   x
```

### Case 17: the order of the checks in the main file

```text
a. [administrators]<LF>groups = [""]<LF>users = ["a", "a"]<LF>
   config(): Value(administrators, MF:3:15, Twice(a)): users before groups, whatever the order of the file
b. [administrators]<LF>users = ["b", "b", ""]<LF>
   config(): Value(administrators, MF:2:15, Twice(b)): the first element that is refused
c. [administrators]<LF>users = ["", ""]<LF>
   config(): Value(administrators, MF:2:10, Empty): the text of a name before its repetition
d. [administrators]<LF>users = [""]<LF>[[notify.failed]]<LF>run = ""<LF>timeout = "1m"<LF>
   both loads: Value(notify, MF:4:7, Empty): notify stands before administrators
e. log_level = "loud"<LF>[administrators]<LF>users = [""]<LF>
   config(): ConfigError::Value with the setting log_level
f. [administrators]<LF>users = [""]<LF>
   config and client with the pairs PERO_DAEMON_ZZZ=1 and PERO_DAEMON_MAX_STEPS=0:
   Value(administrators, MF:2:10, Empty): before an unknown variable and before a refused variable
g. [administrators]<LF>users = [""]<LF>groups = 1<LF>
   config(): File(MF:3:10): a fault of the document before every value
```

## A space file: what is accepted

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | For each text of the list “Case 20” below, a new case folder with `space(team, text)` | `spaces()`; `access()` of `team`, and its keys in the order of the map | `access()` is `TEAM_ACCESS`, and the keys come in the order `U(alice)`, `U(bob@corp.example)`, `G(CORP\data leads)`, `G(eng)` | S2, S8, R4, 5.2 | A |
| 21 | New case folder; `folder(folderonly)`; `space(nokey, 'timezone = "UTC"<LF>')`; `space(empty, "")`; `space(table, "[access]<LF>")`; `space(inline, "access = {}<LF>")`; `space(users, "[access.users]<LF>")`; `space(groups, "access = { groups = {} }<LF>")`; `space(both, "[access.users]<LF>[access.groups]<LF>")` | `spaces()`. Then, in the same folder, `Config::load(None, &env(ROOTS))` and `Spaces::load` of it | Eight spaces, and `access()` of each is empty; `file()` of `folderonly` is `None`. Without a main file there is one space, `folderonly`, whose `access()` is empty, and `administrators()` is empty | S2, S8, D9 | A |
| 22 | New case folder; `space(team, '[access.users]<LF>eng = "member"<LF>[access.groups]<LF>eng = "reader"<LF>')` | `spaces()` | `access()` of `team` is `{U(eng): member, G(eng): reader}` | N5 | A |
| 23 | New case folder; `space(team, text)` with the text of “Case 23” below | `spaces()` | `access()` of `team` is the map of these thirteen entries. Users: `<SP>alice` reader, `first.last` member, `x:y` reader, `1001` reader, `é` member, `e<COMB>` reader, `Alice` reader, `alice` member, `root` reader, `a-b_c` reader. Groups: `Domain Users` reader, `a"b` member, a single space reader | N1, N3, N4 | A |
| 24 | New case folder; `space(team, '[access.groups]<LF>eng = "reader"<LF>[access.users]<LF>alice = "member"<LF>')`; `space(alice-dev, 'managed_by = "api"<LF>parent = "team"<LF>schedules_on = false<LF><LF>[access.users]<LF>alice = "member"<LF>')`; `space(bare, 'parent = "team"<LF>')` | `spaces()` | `access()` of `team` is `{U(alice): member, G(eng): reader}`; of `alice-dev` it is `{U(alice): member}`, without the group of the parent; of `bare` it is empty. `alice-dev` has the parent `team`, no folder, the management mode `Api`, and `schedules_on()` false | S8, D8, D11 | A |
| 25 | New case folder; `space(lone, '[access.users]<LF>alice = "reader"<LF>')` | `spaces()` | One space, `lone`, with `file()` equal to `SF(lone)`, the management mode `Folder`, the folder `<t>/spaces/lone`, and `access()` equal to `{U(alice): reader}` | S9 | A |
| 26 | New case folder | Four loads of the spaces: `without` after `space(prod, PROD)`; `with` after `space(prod, …)` with `PROD`, a line feed and `[access.groups]<LF>eng = "reader"<LF>`; `other` with `PROD`, a line feed and `[access.groups]<LF>eng = "member"<LF>`; `again` with `PROD`, a line feed and `[access]<LF>groups = { eng = "reader" }<LF>` | The space `prod` of `without` and that of `with` agree in `name()`, `file()`, `managed_by()`, `parent()`, `folder()`, `apps_roots()`, `timezone()`, `schedules_on()`, `vars()`, `pools()`, `notify_failed()`, `notify_recovered()` and `secrets_file()`. `access()` is empty in the first and `{G(eng): reader}` in the second, and the two `Space` values are not equal. As `Spaces`: `without != with`, `with != other`, `with == again` | S10 | A |

### Case 20: the forms of TOML

```text
[access.users]<LF>alice = "member"<LF>"bob@corp.example" = "reader"<LF><LF>[access.groups]<LF>eng = "reader"<LF>'CORP\data leads' = "member"<LF>
access = { users = { alice = "member", "bob@corp.example" = "reader" }, groups = { eng = "reader", 'CORP\data leads' = "member" } }<LF>
access.users.alice = "member"<LF>access.users."bob@corp.example" = "reader"<LF>access.groups.eng = "reader"<LF>access.groups.'CORP\data leads' = "member"<LF>
timezone = "UTC"<LF><LF>[access.groups]<LF>"CORP\\data leads" = 'member'<LF>eng = "reader"<LF><LF>[vars]<LF>A = "b"<LF><LF>[access.users]<LF>"bob@corp.example" = "reader"<LF>alice = "member"<LF>
```

### Case 23: names in a space file

```text
[access.users]<LF>" alice" = "reader"<LF>"first.last" = "member"<LF>"x:y" = "reader"<LF>1001 = "reader"<LF>"é" = "member"<LF>"e<COMB>" = "reader"<LF>Alice = "reader"<LF>alice = "member"<LF>root = "reader"<LF>a-b_c = "reader"<LF>[access.groups]<LF>'Domain Users' = "reader"<LF>"a\"b" = "member"<LF>" " = "reader"<LF>
```

## A space file: what the reader refuses

In the cases 27 to 30 every row is a new case folder with `space(team, text)`, and the action is `spaces()`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | Each row of the list “Case 27” below | `spaces()` | The error of the row | S3 | A |
| 28 | Each row of the list “Case 28” below | `spaces()` | `File` at the place of the row, with a message that starts with `unknown field`, a space and the key of the row between two grave accents | S3, D20 | A |
| 29 | Each text of the list “Case 29” below | `spaces()` | `File(SF(team):3)` for each | S3 | A |
| 30 | Each row of the list “Case 30” below. Then a new case folder with `space(system, '[access.users]<LF>alice = "member"<LF>')` | `spaces()` | For the rows, `File` at the place of the row, with a message that starts with `unknown field`, a space and the key of the row between two grave accents. For the last, `ConfigError::ReservedSpace` with the file `SF(system)` | M1, S11 | A |

### Case 27: values of the wrong type

```text
access = "alice"<LF>                                          File(SF(team):1:10)
access = []<LF>                                               File(SF(team):1:10)
access = 1<LF>                                                File(SF(team):1:10)
access = [{ alice = "member" }, { eng = "reader" }]<LF>       File(SF(team):1:10)
[[access]]<LF>users = { alice = "member" }<LF>                File(SF(team))
[access]<LF>users = ["alice"]<LF>                             File(SF(team):2:9)
[access]<LF>users = "alice"<LF>                               File(SF(team):2:9)
[access]<LF>groups = true<LF>                                 File(SF(team):2:10)
access = { users = [["alice", "member"]] }<LF>                File(SF(team):1:20)
[[access.users]]<LF>alice = "member"<LF>                      File(SF(team))
[access.users]<LF>alice = 1<LF>                               File(SF(team):2:9)
[access.users]<LF>alice = true<LF>                            File(SF(team):2:9)
[access.users]<LF>alice = ["member"]<LF>                      File(SF(team):2:9)
[access.users]<LF>alice = { level = "member" }<LF>            File(SF(team):2:9)
[access.users]<LF>first.last = "member"<LF>                   File(SF(team))
[access.users.alice]<LF>level = "member"<LF>                  File(SF(team))
```

The fourth row is the one that a reader without the guard against arrays would accept, by the position of the two tables.

### Case 28: unknown keys of the table

```text
[access]<LF>tokens = { a = "reader" }<LF>          SF(team):2:1    tokens
[access.user]<LF>alice = "member"<LF>              SF(team):1:9    user
[access.Users]<LF>alice = "member"<LF>             SF(team):1:9    Users
[access]<LF>reader = ["alice"]<LF>                 SF(team):2:1    reader
access = { users = {}, group = {} }<LF>            SF(team):1:24   group
[access]<LF>owner = "alice"<LF>                    SF(team):2:1    owner
```

### Case 29: a subject twice in one table

```text
[access.users]<LF>alice = "member"<LF>alice = "reader"<LF>
[access.users]<LF>alice = "member"<LF>"alice" = "member"<LF>
[access.groups]<LF>'eng' = "member"<LF>"eng" = "reader"<LF>
[access.users]<LF>alice = "member"<LF>[access.users]<LF>bob = "reader"<LF>
```

### Case 30: names that are no key of a space file

```text
[administrators]<LF>users = ["carol"]<LF>          SF(team):1:2   administrators
administrators = { users = ["carol"] }<LF>         SF(team):1:1   administrators
owner = "alice"<LF>                                SF(team):1:1   owner
Access = { users = { alice = "member" } }<LF>      SF(team):1:1   Access
users = { alice = "member" }<LF>                   SF(team):1:1   users
```

## A space file: values that are refused

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 31 | Three new case folders, with `space(team, text)` for: `[access.users]<LF>alice = "member"<LF>carol = "administrator"<LF>`; `[access.groups]<LF>ops = 'administrator'<LF>`; `access = { users = { carol = "administrator" } }<LF>` | `spaces()` | `Value(access, place, AdminLevel)` at `SF(team):3:9`, `SF(team):2:7` and `SF(team):1:30` | S5, D6 | A |
| 32 | For each of the thirteen values `admin`, `runner`, `draft_author`, `draft`, `Member`, `READER`, the empty text, `reader<SP>`, `<SP>member`, `owner`, `none`, `read` and `administrators`: a new case folder with `space(team, text)`, where the text is `[access.groups]<LF>eng = "`, the value and `"<LF>`. Then a new case folder with `space(team, '[access.users]<LF>alice = "mem\nber"<LF>')` | `spaces()`; for the last, also the chain of the error | `Value(access, SF(team):2:7, NoLevel(value))` for each value. The last is `Value(access, SF(team):2:9, NoLevel(mem<LF>ber))`, and its chain holds no character for which `char::is_control` is true | S5, D20, G2 | A |
| 33 | Each row of the list “Case 33” below: a new case folder with `space(team, text)` | `spaces()`, and the chain of its error | `Value(access, place, source)` with the place and the source of the row. The chain holds no character for which `char::is_control` is true | S4, N2, G2 | A |
| 34 | The nine parts of the list “Case 34” below | `spaces()` after each | The error of the part | S6, S7 | A |
| 35 | New case folder | The chain of the error of `spaces()` after `space(prod, '[access.users]<LF>alice = "member"<LF>carol = "administrator"<LF>')`; after `space(prod, '[access.groups]<LF>eng = "admin"<LF>')`; after `space(prod, '[access.users]<LF>"" = "member"<LF>')` | `the setting access is not valid in the configuration file <SF(prod)>, line 3, column 9: a space does not give the level administrator: the administrators are named in the main file, under the key administrators`; `the setting access is not valid in the configuration file <SF(prod)>, line 2, column 7: "admin" is not an access level of a space: expected reader or member`; `the setting access is not valid in the configuration file <SF(prod)>, line 2, column 1: the value is empty` | 5.4, G2, S4, S5 | A |
| 36 | New case folder; `space(team, '[access.users]<LF>alice = "nope"<LF>')` | `config()`, `client()`, and `Spaces::load` of the `Config` | The two loads of 130 succeed. `Spaces::load` is `Value(access, SF(team):2:9, NoLevel(nope))` | S12 | A |

### Case 33: names that are refused

```text
[access.users]<LF>"" = "member"<LF>                  SF(team):2:1    Empty
[access.groups]<LF>'' = "reader"<LF>                 SF(team):2:1    Empty
[access.groups]<LF>"a\nb" = "reader"<LF>             SF(team):2:1    Control(a<LF>b)
[access.users]<LF>  "a\u0085" = "reader"<LF>         SF(team):2:3    Control(a<NEL>)
[access.users]<LF>"\u007F" = "reader"<LF>            SF(team):2:1    Control(<DEL>)
[access.users]<LF>"a<TAB>b" = "reader"<LF>           SF(team):2:1    Control(a<TAB>b)
access = { groups = { "" = "reader" } }<LF>          SF(team):1:23   Empty
access.users."" = "member"<LF>                       SF(team):1:14   Empty
```

### Case 34: the order of the checks in a space file

The parts a to g use one case folder and replace `SF(team)`; the parts h and i each start with a new case folder.

```text
a. [access.users]<LF>zed = "x"<LF>"" = "y"<LF>bob = "administrator"<LF>
   Value(access, SF(team):3:1, Empty): the byte order of the names, and the name before the level
b. [access.users]<LF>zed = "x"<LF>bob = "administrator"<LF>Bob = "y"<LF>
   Value(access, SF(team):4:7, NoLevel(y)): Bob stands before bob and before zed
c. [access.groups]<LF>"" = "reader"<LF>[access.users]<LF>alice = "nope"<LF>
   Value(access, SF(team):4:9, NoLevel(nope)): users before groups, whatever the order of the file
d. secrets_file = "rel"<LF>[access.users]<LF>alice = "nope"<LF>
   Value(secrets_file, SF(team):1:16, ValueError::NotAbsolute { value: rel })
e. [access.users]<LF>alice = "nope"<LF>[pools]<LF>db = 0<LF>
   Value(pools, SF(team):4:6, ValueError::NotACount { value: 0 })
f. parent = "nope"<LF>[access.users]<LF>alice = "nope"<LF>
   Value(access, SF(team):3:9, NoLevel(nope)): before the parents
g. <SP><SP>[access.users]<LF><SP><SP><SP><SP>"é"<SP><SP><SP>=<SP><SP><SP>"adm"<LF>
   Value(access, SF(team):2:15, NoLevel(adm)): a column counts characters
h. space(b, 'managed_by = "git"<LF>') and space(a, '[access.users]<LF>alice = "nope"<LF>')
   Value(access, SF(a):2:9, NoLevel(nope)): the files in the byte order of their names
   then space(a, ""):
   Value(managed_by, SF(b):1:14, ValueError::NotAManagementMode { value: git })
i. the file <t>/plain with the text x; space(team, '[access.users]<LF>alice = "nope"<LF>');
   c = config((PERO_DAEMON_SPACES_ROOT, <t>/plain)), which loads; Spaces::load(&c)
   Value(access, SF(team):2:9, NoLevel(nope)): before the listing of the spaces root
   then space(team, "") and Spaces::load(&c) again:
   ConfigError::ReadSpacesRoot with the path <t>/plain: a spaces root that is a regular file
```

## With the mapping of 140

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 37 | New case folder; `main('[administrators]<LF>users = ["carol"]<LF>groups = ["ops"]<LF>')`; `space(team, '[access.users]<LF>alice = "member"<LF><LF>[access.groups]<LF>eng = "reader"<LF>leads = "member"<LF>')`; `space(alice-dev, 'managed_by = "api"<LF>parent = "team"<LF>schedules_on = false<LF><LF>[access.users]<LF>alice = "member"<LF>')`; `space(prod, '[access.groups]<LF>eng = "reader"<LF>')`; `folder(empty)` | `built = build(config(), spaces(), system)`, which must be `Ok`. A map written by hand with `AccessMap::new`: the administrators `Subject::user(carol)` and `Subject::group(ops)`; `team` with user `alice` member, group `eng` reader, group `leads` member; `alice-dev` with user `alice` member; `prod` with group `eng` reader; `system` and `empty` with no entry. `levels(Identity::new("alice", ["eng"]))`; `levels(Identity::new("carol", none))`; `built.names_other_than("carol")` | `built` equals the map written by hand, which is the sample map of the tests of 140. The levels of `alice` are `{alice-dev: member, prod: reader, team: member}`. `carol` has a level in five spaces. `names_other_than("carol")` is true | R2, 7 | A |
| 38 | New case folder; `main` with the text `[administrators]<LF>users = [" carol ", "CORP\\dave", "uid:1000", "root"]<LF>groups = ['Domain Users', " "]<LF>`; `space(team, …)` with the text `[access.users]<LF>" alice" = "reader"<LF>"first.last" = "member"<LF>[access.groups]<LF>'Domain Users' = "reader"<LF>" " = "member"<LF>`; `space(none, "")` | `config()`, `spaces()`; a walk over every subject and level of both; `built = build(config, spaces, system)`; four checks of `built` | Every name is not empty and holds no control character, and every level is `Reader` or `Member`. `built` is `Ok`, with six administrators and three spaces. `Identity::new("CORP\dave", none)` has the level `Administrator` in `system`. `Identity::new("erin", ["Domain Users"])` has the level `Administrator` in `team`. `Identity::new("fred", [" "])`, whose one group is a single space, has a level in three spaces. `Identity::new("first.last", none)` has the level `Member` in `team` | R1, R2 | A |
| 39 | New case folder; `folder(demo)`; `space(team, 'timezone = "UTC"<LF>')` | `built = build(config(), spaces(), system)`; `names_other_than` of it for the empty text and for `etl`; `check` for `Identity::owner("etl", none)` in `demo` with the level `Member`; `levels(Identity::new("bob", ["staff"]))`. Then `space(team, '[access.groups]<LF>staff = "reader"<LF>')` and `build(config(), spaces())`. Then `space(team, "")`, `main('[administrators]<LF>users = ["etl"]<LF>')` and `build(config(), spaces())` | First: `administrators()` is empty and every `access()` is empty; `built` has three spaces; both answers of `names_other_than` are false; the owner has the level `Administrator` in `demo`; `bob` has no level anywhere. Second: one `access()` is not empty, and `names_other_than("")` is true. Third: `administrators()` is not empty, `names_other_than("")` is true and `names_other_than("etl")` is false | R3, D9 | A |

## General

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | New case folder | `space(team, text)` where the text is `[access.users]<LF>` and 5 000 lines `user0000 = "reader"<LF>` to `user4999 = "reader"<LF>`; `spaces()`. Then, with `N` a text of 100 000 letters `n`: `space(team, …)` with `[access.groups]<LF>`, `N` and ` = "member"<LF>`; `spaces()`; and `main(…)` with `[administrators]<LF>users = ["`, `N` and `"]<LF>`; `config()`. Then for each text of the list “Case 40” below: `space(team, text)`, `spaces()` | 5 000 entries. `{G(N): member}`. `{U(N)}`. Each text of the list is `ConfigError::File`, of which only the variant is checked. No call panics | G1 | A |
| 41 | Nothing | For every row of `SETTINGS`: `Config::load(None, &e)` and `ClientConfig::load(None, &e)`, where `e` is `Environment::new` of the one pair of `row.variable` and the text of the one character U+0001 | Each is `ConfigError::Value` whose `setting` equals `row.name` and whose origin equals `ValueOrigin::Variable { variable: row.variable }`. The test walks the rows and does not count them | T1 | A |

### Case 40: documents that are not read

```text
access.users.a.b.c.d = 1<LF>
[access.users]<LF>"" = 1<LF>
access = { users = { a = "reader" }<LF>
[access.users<LF>
[access.users]<LF>a = "reader<LF>b = "member"<LF>
[access.users]<LF><BOM>a = "reader"<LF>
```

The second text has two faults, a level that is no string and an empty name; the fault of the document is the one that is reported (S7).

## The names of the system

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 42 | `me = pero_platform::current_uid()`; `user = pero_platform::user_by_uid(me)`. A name is *usable* when it is not empty and holds no control character. New case folder; `space(byuser, …)` with `[access.users]<LF>`, the name of the user and ` = "member"<LF>`; `space(bygroup, …)` with `[access.groups]<LF>` and one line with ` = "reader"<LF>` for every usable group name of the user; `space(nobody, "")`. Every name is written as a TOML string in double quotes, with `\` in front of every backslash and every double quote | `config()`, `spaces()`; `built = build(config, spaces)`; `levels(Identity::new(user.name, user.groups))` | `access()` of `byuser` is `{U(user.name): member}`, and that of `bygroup` holds `G(name): reader` for every usable group name and nothing else: the names come back byte for byte as the system gave them. The levels are `{byuser: member}`, and also `bygroup: reader` when at least one group name is usable. The case fails, and says why, when `user_by_uid` returns an error or no user for `me`, and when the name of the user is not usable: it never passes without having checked the name of the user. At its end it writes one line directly to `std::io::stderr()`, which a passing test does not hide: `config_access: case 42 ran with the user name and <n> group names; <m> group names were left out` | N3, N4, R2 | I |

The case needs a user database that knows the user of the test. That holds on the Mac of the loop and on the runner of GitHub, the two places where the check runs; on a machine where it does not hold, the case fails and is not skipped.

## Unit tests

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | Inside the crate | A test that goes through every variant of `AccessLevel` with a `match` that has no wildcard arm, and reads the text `as_str()` of each as the level of an entry | `Reader` and `Member` give themselves, and `Administrator` gives `ValueError::AdministratorLevel`. A level that the contracts add later does not compile here until somebody has said whether a space gives it | S5, D20 | U |

Everything else of this task is reached through the public items and is covered by the cases 1 to 41; the developer adds unit tests where a private function has a branch of its own.

## Review

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | The diff | Read the documentation comments | `AccessSubject`, its two variants and `name`, `Config::administrators`, `Space::access` and the three variants with their fields have comments with the meaning of section 5. The documentation of the crate has a paragraph for this task and no sentence that says the access is not built | W6 | R |
| 45 | The diff | Read how the two keys are read | The private types of both keys refuse unknown fields. Both tables go through the wrapper that refuses an array in the place of a table. `administrators` is checked in the code that both loads share, after `notify`; `access` is checked after `secrets_file` and before the parents | 4, M3, S3, M7, M9, S7 | R |
| 46 | The diff | Read what the new code asks of the outside | Nothing asks the system about a user or a group, reads the environment, a clock or a file other than the two that 130 and 131 read, writes a log or prints. The value of `Space::access()` is taken from the own values of the space, with no look at its parent | N4, S8, G3, G4, G5 | R |
| 47 | The diff | Read `SETTINGS`, `ConfigError` and `ClientConfig` | No row and no variant is added, removed or changed. `ClientConfig` has no new method | W7, 5.3, M8 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 48 | The task branch | `scripts/check.sh` | Exit code 0 | W1 | C |
| 49 | The task branch | `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets tests/acceptance/tests/config_sources`; then `cargo test -p pero-acceptance --test config_main --test config_spaces --test config_secrets --test config_sources` | No difference, exit code 0; every test passes | W2 | C |
| 50 | The task branch, updated with main | `git diff --exit-code main...HEAD -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml`; then `cargo tree -p pero-config --edges normal --depth 1` | (Text of 136: this row described the diff of 133 and a tree of five lines: “No difference, exit code 0. Five lines below the crate: `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`”. From 136 on there are six, with `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.) | W3 | C |
| 51 | The task branch, updated with main | `git diff --stat main...HEAD` | Only paths of section 9 of the specification | W4 | C |
| 52 | The task branch | The search of the block “Case 52” below | No line. The search matches text and not code, so a comment that holds one of these words fails the case too. On main the search finds nothing | W5, N4, G5 | C |
| 53 | The task branch, on macOS | `cargo clippy -p pero-config --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`; `cargo clippy -p pero-acceptance --test config_access --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0 for both: the crate, its unit tests and the new acceptance target pass the linter for Linux before the check of the pull request runs there | W1 | C |
| 54 | The task branch | `cargo test -p pero-acceptance --test config_access -- --nocapture` | Every test passes, and the output holds one line that starts with `config_access: case 42 ran with the user name and`: the case of kind I ran on this machine | Case 42 | C |
| 55 | The task branch | `cargo test -p pero-acceptance --test config_access`, ten times in a row | Every run passes: every case has a folder of its own, and none depends on another or on time | G3 | C |

### Case 52: the search

```sh
grep -rnE 'unsafe_code|target_os|pero_access|pero_platform|log::|println!|eprintln!|dbg!|getpw|getgr' crates/pero-config/src
```
