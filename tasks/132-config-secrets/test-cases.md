# 132-config-secrets: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6; “5.3”, “5.4” and “7” are sections of it, “D8” is a decision of its section 2, and “131 S7” is a statement of `tasks/131-config-spaces/spec.md`.

Task 136-config-open changed two cases of this file, 69 and 72, which are a command and a reading of the code. The old and the new text of each stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed, and the frozen target `config_secrets` is as it was.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/config_secrets/` from the specification, before development, by a session that does not read the implementation. The folder is one test target, `config_secrets`, with a `main.rs` that lists its modules, as `config_spaces` is. The tests call `pero-config` in process, on temporary folders that they make themselves, without a clock and without the network. None starts `pero`; of the harness of 020 they use one function, `wait_for`, in case 24.
- **U**: unit test next to the code, written by the developer.
- **I**: integration: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **C**: check of the code, by the code reviewer, reading the local diff between main and the task branch.

No case starts a daemon: nothing calls the provider from the binary before 300.

Every expected value of kind A below was produced on macOS by a throwaway implementation of the interface, with the cases written out as tests (`notes.md` says where it lies and what ran). Nothing ran on Linux. What differs by system is kept out of the expected values: the text that the system writes as the cause of an error, of which only `kind()` is compared, in the cases that say so.

No value in a test is a real secret: every one is plainly made up, such as `made-up-1`.

## Conventions for the tests

- **The case folder.** `t` is the path of a new `tempfile::tempdir()`, as a text. A *case folder* is such a folder with the file `<t>/pero.toml`, whose text is empty, and the empty folder `<t>/spaces`. Every case, and every part of a case that says “new”, starts with a new case folder. `MF` is the text `<t>/pero.toml`, `SF(x)` is `<t>/spaces.d/x.toml`, and `EF(x)` is `<t>/secrets/x.env`.
- **Writing.** `main(text)` replaces the text of `MF`. `space(x, text)` writes `text` to `SF(x)` and creates `<t>/spaces.d` first when it is not there. `keyed(x, more)` stands for `space(x, text)` where the text is the line `secrets_file = '<EF(x)>'`, with the path in single quotes, a line feed, and then `more`. `secrets(x, bytes)` creates `<t>/secrets` when it is not there, writes `bytes` to `EF(x)` and then sets the mode of the file to `0600` with `std::fs::set_permissions`; when the file exists already, it sets the mode to `0600` before it writes. `mode(x, m)` sets the mode of `EF(x)` to `m` in the same way. So no case depends on the mode mask of the process: every secrets file has the mode that the case gave it.
- **The environment is a value.** `env([…])` stands for `Environment::new([…])`. `ROOTS` is the four pairs `PERO_DAEMON_SPACES_ROOT=<t>/spaces`, `PERO_DAEMON_APPS_ROOT=/x/apps`, `PERO_DAEMON_DATA_ROOT=/x/data` and `PERO_DAEMON_SOCKET=/x/pero.sock`. No test reads or changes the environment or the current directory of its process.
- **Loading.** `config(pairs…)` stands for `Config::load(Some(MF), &env(ROOTS followed by the pairs))`, so a pair with the name of a pair of `ROOTS` takes its place. `spaces(pairs…)` stands for `Spaces::load(&c)`, where `c` is the value of `config(pairs…)`, which must succeed. “Loads” means that the call returns `Ok`.
- **The provider.** `provider()` stands for `EnvFileSecrets::new(&s)`, where `s` is the value of `spaces()`, which must succeed. `names(x)` stands for `ready(provider().names(&SpaceName::new("x").unwrap()))` and `fetch(x, [N, …])` for `ready(provider().fetch(&SpaceName::new("x").unwrap(), &[…]))` with the names built by `SecretName::new`. Each of the two builds a new provider, unless a case says “one provider”.
- **Ready.** `ready(future)` polls the future once, with a context made of `std::task::Waker::noop()`, and returns its output; it fails the test when the future is pending. There is no runtime. Every call of the provider in every case goes through `ready`, so every case checks P8.
- **Reading the result.** “Gives `A` = `v`, `B` = `w`” means that the answer of `fetch` is `Ok`, that its keys are exactly these names, and that `expose()` of each value is that text. “The names `A`, `B`” means that the answer of `names` is `Ok` and holds exactly these.
- **Errors.** `Line(x, n, why)` stands for `SecretsError::Line { space: x, file: EF(x), line: n, source: why }`, the source compared with `==`. `Read(x, kind)` stands for `SecretsError::Read` with the space `x`, the file `EF(x)` and a source whose `kind()` is that kind; the text of the source is never compared. `NotAFile(x)`, `FileTooLarge(x)`, `OpenToOthers(x, m)` and `NotUtf8(x, n)` are the variants with the space `x`, the file `EF(x)` and the mode or the line. `Value(place, source)` stands for `ConfigError::Value` with the setting `secrets_file` and that `ValueError` as the source; the place `SF(prod):1:16` is `ValueOrigin::File { file: SF(prod), line: 1, column: 16 }`. `File(place, start)` stands for `ConfigError::File` with the file, the line and the column of the place and a message that starts with `start`. A test names the variant it expects and treats every other result as a failure with a wildcard arm; it never matches an error enum of the crate exhaustively and never counts the rows of `SETTINGS`.
- **Texts of secrets files.** A text is written here with these names for what cannot be seen: `<LF>` a line feed, `<CR>` a carriage return, `<TAB>` a tab, `<SP>` a space at the start or the end of a text, `<BOM>` U+FEFF, `<NUL>` U+0000, `<BEL>` U+0007, `<ESC>` U+001B, `<DEL>` U+007F, `<NEL>` U+0085, `<NBSP>` U+00A0, `<LS>` U+2028, and `<0xFF>` the byte FF. Every other character is itself, a backslash too: `\n` in a text of a secrets file is a backslash and the letter n. A text has no line feed that is not written.
- **A line under test.** In the cases 36 to 47 a *line* is tested as the third line of a file. For an accepted line the file is `# c<LF>GOOD=made-up-0<LF>`, the line, `<LF>LATER=made-up-9<LF>`, and “gives the name `N` with `v`” means: `names(prod)` is `GOOD`, `LATER` and `N`, and `fetch(prod, [N])` gives `N` = `v`. For a refused line the file is the same, and “is `why`” means that both `names(prod)` and `fetch(prod, [GOOD])` are `Line(prod, 3, why)`: the good lines around a refused one give nothing (E12). Where no name is given, the name is `A`. The space file is `keyed(prod, "")`.
- **The family.** `keyed(prod, "")`; `keyed(dev, 'parent = "prod"' and a line feed)`; `space(bare, 'parent = "prod"' and a line feed)`; `space(lone, "")`. `secrets(prod, PROD_ENV)` and `secrets(dev, DEV_ENV)`, where `PROD_ENV` is `# made-up values<LF>PORTAL_TOKEN=made-up-portal<LF>S3_KEY='made-up s3'<LF>SLACK_TOKEN=made-up-slack<LF>` and `DEV_ENV` is `S3_KEY=made-up-test-s3<LF>DEV_ONLY=made-up-dev<LF>`. So `dev` is a child with a file of its own, `bare` a child without one, and `lone` a space without a parent and without a file.
- **The tree** of a case folder is the list of every entry below `<t>`, each with its path and its mode. “The tree is unchanged” compares two such lists.
- **The chain** of an error is built by the test from `Display` and `source()`, with `: ` between the texts.
- **Folders in values.** The paths that a value names outside `<t>`, such as `/x/data`, `/srv/repos/prod` and `/etc/pero/secrets/prod.env`, do not exist. Nothing looks at them.
- **Paths that never end.** No test names `/dev/zero`, `/dev/random` or a terminal. The largest file that a test writes has 1 048 577 bytes. The pipe of case 24 is never opened, by the test or by a correct provider.
- **The user of the tests.** Only case 29 depends on who runs the tests; it says what it does as the user id 0. Every other case holds for every user: the check of the mode does not ask who reads.
- **Names that stay unknown.** As names that are no setting, the tests use `secret_file` and `SECRETS_FILE` in a space file, `secrets_file` in the main file, and the variable `PERO_DAEMON_SECRETS_FILE`.

## The public items

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Name from the crate root: `EnvFileSecrets`, `SecretProvider`, `SecretValue`, `SecretsError`, `SecretLineError`, `MAX_SECRET_BYTES` | All are found there. `MAX_SECRET_BYTES` is a `usize` and equals 32 768 | 5.3 | A |
| 2 | Nothing | Compile-time checks with generic functions and function pointers | `EnvFileSecrets` and `SecretLineError` are `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`. `SecretsError` and `SecretLineError` are `std::error::Error + Send + Sync + 'static`. `SecretValue` is `Debug + Send + Sync + 'static`. These coercions compile: `EnvFileSecrets::new` to `fn(&Spaces) -> EnvFileSecrets`; `SecretValue::new` to `fn(String) -> SecretValue` and to `fn(&'static str) -> SecretValue`; `SecretValue::expose` to `fn(&SecretValue) -> &str`; `Space::secrets_file` to `fn(&Space) -> Option<&str>` | 5.3 | A |
| 3 | A type of the test, `Fixed`, that holds a map from names to texts and implements `SecretProvider`: `names` gives the keys, `fetch` gives `SecretValue::new` of each asked text or `SecretsError::NotDefined`. A generic `async fn count<P: SecretProvider>(p: &P, space: &SpaceName) -> usize` that awaits `names` and then `fetch` of all of them and returns the number of entries. New case folder with `keyed(prod, "")` and `secrets(prod, "A=made-up-1<LF>")` | `ready(count(&fixed, …))` for a `Fixed` with two entries; `ready(count(&provider(), prod))` | 2 and 1. The trait is implemented outside the crate, is used through generics without a `Send` bound, and its futures of both types are ready at the first poll | 5.3, D17, P8 | A |
| 4 | Nothing | For each of the texts: the empty text, `<SP>a b<SP>`, `a<LF>b`, `a<NUL>b`, `dünï`: `SecretValue::new(text)`, once with a `&str` and once with a `String`. Then `format!` of a value made of `made-up-value-1` with `{:?}` and `{:#?}`, of a value made of the empty text, and of `Some(value)` | `expose()` is the text, unchanged. The four formats give `SecretValue(..)`, `SecretValue(..)`, `SecretValue(..)` and `Some(SecretValue(..))` | V1 | A |
| 5 | Nothing | A check at compile time that `SecretValue` implements none of: `std::fmt::Display`, `Clone`, `PartialEq`, `Default`, `serde::Serialize`, `AsRef<str>`, `AsRef<[u8]>`, `std::borrow::Borrow<str>`, `std::ops::Deref`, `Into<String>`. The form of the check is under “The check of case 5” below | The test target compiles. With an implementation of one of them it would not | V2, D15 | A |
| 6 | `SecretsError` values built by the test, with the space `prod`, the file `/etc/pero/secrets/prod.env`, and the fields that the list “Messages” below gives | `to_string()` and `source()` of each | The texts of the list. `source()` is `Some` for `Read` and for `Line` and `None` for the others. For `Read` built with the file `/e/a<LF>b.env`, the message is `cannot read the secrets file /e/a�b.env of the space prod`, where `�` is U+FFFD, and the field `file` still holds the line feed | 5.4, G2 | A |
| 7 | Each of the ten `SecretLineError` variants, built by the test with the name `SLACK_TOKEN` and, for `Duplicate`, the first line 2; and `SecretsError::Line` at line 4 with the source `Empty` | `to_string()` of each; the chain of the `Line` | The ten texts of section 5.4, with `SLACK_TOKEN` and `2` in the places of the fields; `source()` of each is `None`. The chain is `the secrets file /etc/pero/secrets/prod.env of the space prod is not valid at line 4: the value of the secret SLACK_TOKEN is empty` | 5.4, G2 | A |
| 8 | The three new `ValueError` variants, built by the test: the socket one with `/run/pero` and `/run/pero/pero.sock`, the spaces root one with `/srv/spaces/prod/.env` and `/srv/spaces`, the folder one with `/srv/repos/prod/.env` and `/srv/repos/prod` | `to_string()` of each | `"/run/pero" and the socket /run/pero/pero.sock overlap: a secrets file may not be the socket, and neither may lie inside the other`; `"/srv/spaces/prod/.env" and the spaces root /srv/spaces overlap: a secrets file lies outside the spaces root, which is usually a repository`; `"/srv/repos/prod/.env" and the folder /srv/repos/prod of the space overlap: a secrets file lies outside the folder of its space, which is usually a repository` | 5.4 | A |

### Messages (case 6)

```text
UnknownSpace { space: nope }
  there is no space nope
NotAFile
  the secrets file /etc/pero/secrets/prod.env of the space prod is not a regular file
OpenToOthers { mode: 0o644 }
  the secrets file /etc/pero/secrets/prod.env of the space prod has the mode 0644, which lets other users reach it: only its owner may have a permission, as with the mode 0600
OpenToOthers { mode: 0o4060 }
  the secrets file /etc/pero/secrets/prod.env of the space prod has the mode 4060, which lets other users reach it: only its owner may have a permission, as with the mode 0600
FileTooLarge
  the secrets file /etc/pero/secrets/prod.env of the space prod has more than 1048576 bytes
NotUtf8 { line: 3 }
  the secrets file /etc/pero/secrets/prod.env of the space prod is not valid UTF-8 at line 3
NotDefined { space: archive, names: [PORTAL_TOKEN] }
  the secret PORTAL_TOKEN is not defined in the space archive
NotDefined { space: archive, names: [PORTAL_TOKEN, S3_KEY] }
  the secrets PORTAL_TOKEN, S3_KEY are not defined in the space archive
```

### The message of `Escape` (case 7)

The text itself, character by character; between `part of` and `or` stand two backslashes, and after `or` a backslash and a double quote:

```text
the value of the secret SLACK_TOKEN is in double quotes and holds a backslash that is not part of \\ or \": these two are the only escapes, and a value in single quotes takes a backslash as it is
```

### The check of case 5

A type passes when the last line compiles. With an implementation of one of the traits, two implementations of `Ambiguous` fit and the compiler cannot choose (error E0283). Tried both ways with a scratch package (`notes.md`).

```rust
macro_rules! implements_none_of {
    ($type:ty: $($trait:path),+ $(,)?) => {{
        trait Ambiguous<A> {
            fn check() {}
        }
        impl<T: ?Sized> Ambiguous<()> for T {}
        $({
            #[allow(dead_code)]
            struct Implemented;
            impl<T: ?Sized + $trait> Ambiguous<Implemented> for T {}
        })+
        let _ = <$type as Ambiguous<_>>::check;
    }};
}
```

## The key of a space file

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | `space(prod, 'secrets_file = "/etc/pero/secrets//prod.env"')`; `space(dev, 'parent = "prod"')`; `space(api, 'managed_by = "api"' and 'secrets_file = "/s/api.env"')`; the folder `<t>/spaces/other`. Nothing exists at the two paths | `spaces()`; `secrets_file()` of the four spaces; the tree before and after | It loads. `prod` has `Some("/etc/pero/secrets//prod.env")`, as written; `dev` has `None`; `api` has `Some("/s/api.env")`; `other` has `None`. The tree is unchanged | K1, K4, K5 | A |
| 10 | The start of case 9 | `a = spaces()`, `b = spaces()`; then `space(prod, 'secrets_file = "/etc/pero/secrets/prod.env"')` and `c = spaces()`; then `space(prod, "")` and `d = spaces()` | `a == b`; `a != c`; `a != d`, and the space `prod` of `a` is not equal to that of `c` or of `d` | K5 | A |
| 11 | `space(prod, line)` for each line: `secrets_file = ""`; `secrets_file = "/a\tb"` (the backslash in the file, as TOML has it, so the value holds a tab); `secrets_file = "secrets/prod.env"`; `secrets_file = "~/prod.env"`; `secrets_file = "/e/../prod.env"` | `spaces()` | `Value(SF(prod):1:16, source)` with, in this order: `Empty`; `ControlCharacter` with the value that holds the tab; `NotAbsolute` with `secrets/prod.env`; `NotAbsolute` with `~/prod.env`; `ParentComponent` with `/e/../prod.env` | K2 | A |
| 12 | `space(prod, line)` for each line: `secrets_file = 5`; `secrets_file = ["/a"]`; `secrets_file = true` | `spaces()` | `ConfigError::File` with the file `SF(prod)`, line 1, column 16 | K1 | A |
| 13 | (a) `main('secrets_file = "/e/all.env"')`. (b) New, the main file empty. (c) New, `main` as in (a) | (a) `config()`. (b) `config(("PERO_DAEMON_SECRETS_FILE", "/e/all.env"))`. (c) `ClientConfig::load(Some(MF), &env([("HOME", "/home/alice")]))` | (a) and (c): `File(MF:1:1, start)`, the start being `unknown field`, a space and the key `secrets_file` between two grave accents. (b): `ConfigError::UnknownVariable` with `PERO_DAEMON_SECRETS_FILE` | K1, D1 | A |
| 14 | `space(prod, line)` for each of `secret_file = "/e/x.env"` and `SECRETS_FILE = "/e/x.env"` | `spaces()` | `File(SF(prod):1:1, start)`, the start being `unknown field`, a space and the key between two grave accents | K1 | A |
| 15 | `space(prod, 'secrets_file = "<v>"')` for each `v` | `spaces()`; the data root is `/x/data` | For `/x/data`, `/x/data/`, `/x/data/secrets/prod.env`, `/x`, `/` and `/x//data/./prod.env`: `Value(SF(prod):1:16, OverlapsDataRoot { value: v, data_root: "/x/data" })`. For `/x/data2/prod.env`, `/x/dat`, `/y/x/data/prod.env`, `/x/apps/prod.env` and `/x/secrets.env`: it loads | K2 | A |
| 16 | The same, with the pair `PERO_DAEMON_SOCKET=/run/pero/pero.sock` | `spaces(that pair)` | For `/run/pero/pero.sock`, `/run/pero/pero.sock/prod.env`, `/run/pero` and `/run`: `Value(SF(prod):1:16, SecretsFileOverlapsSocket { value: v, socket: "/run/pero/pero.sock" })`. For `/run/pero/prod.env`, `/run/pero2` and `/run/pero/pero.sock2`: it loads | K2 | A |
| 17 | `space(prod, line)` with the value in single quotes, for each `v` built from `t` | `spaces()`; the spaces root is `<t>/spaces` | For `<t>/spaces`, `<t>/spaces/prod/.env`, `<t>/spaces/secrets.env`, `<t>` and `<t>//spaces/./x.env`: `Value(SF(prod):1:16, SecretsFileInSpacesRoot { value: v, spaces_root: "<t>/spaces" })`. For `<t>/spaces2/prod.env`, `<t>/secrets/prod.env` and `<t>/spaces.d/prod.env`: it loads | K2 | A |
| 18 | (a) `space(prod, 'folder = "/srv/repos/prod"' and then 'secrets_file = "<v>"')` for each `v`. (b) The two lines in the other order | `spaces()` | (a) For `/srv/repos/prod`, `/srv/repos/prod/.env`, `/srv/repos/prod/conf/secrets.env`, `/srv/repos` and `/srv`: `Value(SF(prod):2:16, SecretsFileInFolder { value: v, folder: "/srv/repos/prod" })`. (b) For `/srv/repos/prod2/.env`, `/srv/repos/other/.env` and `/srv/secrets/prod.env`: it loads | K2 | A |
| 19 | `space(prod, 'apps_root = "/srv/prod/apps"' and 'secrets_file = "/srv/prod/apps/.env"')`; `space(dev, 'folder = "/srv/repos/dev"' and 'secrets_file = "/x/apps/dev.env"')`; `space(other, 'secrets_file = "/srv/repos/dev/.env"')` | `spaces()` | It loads: the apps root of the space, the apps root of the daemon and the folder of another space are not compared | K3 | A |
| 20 | `space(prod, text)` with `secrets_file = "rel"` as the first line and, in turn, as the second: (a) `folder = "/x/data/f"`; (b) `apps_root = "/x/pero.sock"`; (c) `managed_by = "api"` and a third line `folder = "/srv/x"`; (d) `timezone = "Mars/Olympus"`; (e) the table `[vars]` with `bad = "x"`. (f) The one line `secrets_file = "/x/data/../s.env"`. (g) `folder = "/all/repo"` and `secrets_file = "/all"`, loaded four times with the pairs for the data root, the socket and the spaces root given below. (h) `parent = "nope"` and `secrets_file = "rel"` | `spaces()`; for (g) `spaces(pairs)` with: 1. `/all/data`, `/all/pero.sock`, `/all/spaces`; 2. `/other/data`, `/all/pero.sock`, `/all/spaces`; 3. `/other/data`, `/other/pero.sock`, `/all/spaces`; 4. `/other/data`, `/other/pero.sock`, `/other/spaces` | (a) to (e): `ConfigError::Value` whose setting is `folder`, `apps_root`, `folder`, `timezone` and `vars`: the faults of 131 S7 come first. (f): the source is `ParentComponent`, not an overlap. (g): the source is, in turn, `OverlapsDataRoot`, `SecretsFileOverlapsSocket`, `SecretsFileInSpacesRoot` and `SecretsFileInFolder`. (h): the setting is `secrets_file` and the source `NotAbsolute`: the parents are looked at later | K2, K4 | A |

## Reading a secrets file

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | `keyed(prod, "")`; no secrets file | `names(prod)`; `fetch(prod, [A])`; `fetch(prod, [])`; the chain of the first error; the tree before and after | The first two are `Read(prod, NotFound)`. The third gives an empty map. The chain starts with `cannot read the secrets file <EF(prod)> of the space prod: `. The tree is unchanged | F2, D6, P4, F5 | A |
| 22 | `keyed(prod, "")`; `EF(prod)` is a folder | `names(prod)`; `fetch(prod, [A])` | Both are `NotAFile(prod)` | F2 | A |
| 23 | (a) `keyed(prod, "")`; `EF(prod)` is a symbolic link to `/dev/null`. (b) New: `space(prod, …)` names `<t>/s`, which is a Unix socket, made with `std::os::unix::net::UnixListener::bind`, held until the end of the test, its mode set to `0600` | `names(prod)` | Both are `SecretsError::NotAFile` with the space `prod` and the path that the space file names | F2, F3 | A |
| 24 | `keyed(prod, "")`; `EF(prod)` is a named pipe: the test runs the command `mkfifo` with that path, through `std::process::Command`, checks that it succeeded, and sets the mode to `0600`. Nothing opens the pipe during the whole test | One provider. A new thread calls `ready(names(prod))` and `ready(fetch(prod, [A]))` with it and sends the two results through a `std::sync::mpsc` channel; the test waits with `pero_acceptance::wait_for`, each poll being one `try_recv` | The results arrive, and both are `NotAFile(prod)`. A provider that opened the pipe would wait for a writer that never comes; the watchdog of `wait_for` then ends the test as a failure | F2, P8, G1 | A |
| 25 | `keyed(prod, "")`; the folder `<t>/secrets`. (a) `EF(prod)` is a symbolic link to `<t>/nowhere`, where nothing exists. (b) New: the file `<t>/real.env` with `A=made-up-1<LF>` and the mode `0600`, and `EF(prod)` a symbolic link to it. (c) The same, then the mode of `<t>/real.env` set to `0640` | `names(prod)` | (a) `Read(prod, NotFound)`. (b) The name `A`. (c) `OpenToOthers(prod, 0o640)`: the mode is that of the file, and `file` is the path of the link | F3 | A |
| 26 | `space(prod, …)` names `<t>/pero.toml/prod.env`: a path through a regular file | `names(prod)` | `SecretsError::Read` with the space `prod` and that path. The kind of the source is not compared | F2 | A |
| 27 | `keyed(prod, "")`; `secrets(prod, "A=made-up-1<LF>")`; then `mode(prod, m)` for each of `0o600`, `0o400`, `0o700`, `0o500` | `names(prod)`; `fetch(prod, [A])` | The name `A`; `A` = `made-up-1` | F2, D8 | A |
| 28 | The same file; one provider for the whole case; `mode(prod, m)` for each of `0o640`, `0o604`, `0o660`, `0o644`, `0o666`, `0o610`, `0o601`, `0o620`, `0o602`, `0o777`; at the end `mode(prod, 0o600)` | For each mode: `names(prod)`, `fetch(prod, [A])` and `fetch(prod, [])`. At the end: `names(prod)` | For each mode the first two are `OpenToOthers(prod, m)` with exactly that mode, and the third gives an empty map. At the end the name `A`: the same provider answers again | F2, F1, D8 | A |
| 29 | The same file; `mode(prod, m)` for each of `0o000` and `0o200`; at the end `mode(prod, 0o600)`. **As the user id 0** a file of these modes can be read: for each mode the test first calls `std::fs::read(EF(prod))` itself, and when that succeeds it sets the mode back and ends without a check | `names(prod)`; `fetch(prod, [A])` | Both are `Read(prod, PermissionDenied)` | F2 | A |
| 30 | (a) `keyed(prod, "")`; `secrets(prod, "this line is broken<LF>")`; `mode(prod, 0o644)`. (b) Then `mode(prod, 0o600)`. (c) Then `secrets(prod, bytes)` with 1 048 577 bytes, the first `<0xFF>` and the others `#`, and `mode(prod, 0o604)`. (d) New: `keyed(prod, "")`, `EF(prod)` a folder with the mode `0o755` | `names(prod)` | (a) `OpenToOthers(prod, 0o644)`: the mode is looked at before the content. (b) `Line(prod, 1, NoEquals)`. (c) `OpenToOthers(prod, 0o604)`. (d) `NotAFile(prod)`: the kind is looked at before the mode | F2 | A |
| 31 | `keyed(prod, "")`. (a) `secrets(prod, bytes)`: `A=made-up-1<LF>` followed by `#` up to 1 048 577 bytes. (b) The same up to 1 048 576 bytes. (c) 1 048 577 bytes, the first `#` and the others `<0xFF>` | `names(prod)`; in (a) also `fetch(prod, [A])` | (a) Both are `FileTooLarge(prod)`. (b) The name `A`. (c) `FileTooLarge(prod)`: the size comes before the encoding | F2 | A |
| 32 | `keyed(prod, "")`; `secrets(prod, bytes)` for each: (a) `A=made-up-<0xFF><LF>`; (b) `# c<LF>A=made-up-1<LF>B=made<0xFF>up<LF>`; (c) `A=made-up-1<LF><LF><LF><0xFF>`; (d) `A=made-up-1<CR><LF># ` and the bytes C3 28 and `<CR><LF>`; (e) the bytes FF FE 41 00 3D 00; (f) `bad line<LF>A=<0xFF><LF>` | `names(prod)`; in (a) also `fetch(prod, [A])` | `NotUtf8(prod, n)` with `n`: (a) 1, for both calls; (b) 3; (c) 4; (d) 2; (e) 1; (f) 2: the encoding of the whole file comes before the fault of line 1 | F2 | A |

## The text of a secrets file

In every case of this part the space file is `keyed(prod, "")`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | `secrets(prod, text)` for each: the empty text; `<LF>`; `<LF><LF><LF>`; `# only a comment` without a line feed; `# a<LF><TAB><SP># b<LF><SP><SP><SP><LF><TAB><LF>`; `<BOM>`; `<BOM># c<LF>`; `<CR><LF><CR><LF>`; `#A=made-up-1<LF>`; `<SP><SP>#A=made-up-1<LF>` | `names(prod)` | `Ok` with no name, for each | E1, E2 | A |
| 34 | `secrets(prod, text)` for each: `A=made-up-1<LF>B=made-up-2<LF>`; the same without the last `<LF>`; `A=made-up-1<CR><LF>B=made-up-2<CR><LF>`; `A=made-up-1<CR><LF>B=made-up-2`; `A=made-up-1<CR><LF>B=made-up-2<CR>`; `<BOM>A=made-up-1<LF>B=made-up-2<LF>`; `<LF><LF>A=made-up-1<LF><LF># c<LF>B=made-up-2<LF><LF>`; `A=made-up-1<LF><CR><LF>B='made-up-2'<CR><LF>`; `# a comment with <NUL> and <BEL> in it<LF>A=made-up-1<LF>B=made-up-2<LF>` | `fetch(prod, [A, B])` | `A` = `made-up-1`, `B` = `made-up-2`, for each | E1, E2 | A |
| 35 | `secrets(prod, text)` for each: (a) `A=made-up-1<LF><BOM>B=made-up-2<LF>`; (b) `<BOM><BOM>A=made-up-1<LF>`; (c) `A=made<CR>up<LF>`; (d) `A=made-up-1<CR><CR><LF>`; (e) `A=made-up-1<CR>B=made-up-2<LF>`; (f) `<CR>A=made-up-1<LF>`; (g) `A=made<NUL>up<LF>` | `names(prod)` | (a) `Line(prod, 2, NotAName)`; (b) `Line(prod, 1, NotAName)`; (c), (d), (e) and (g) `Line(prod, 1, ControlCharacter { name: A })`; (f) `Line(prod, 1, NotAName)` | E1, E4, E10 | A |
| 36 | Each line of the list “Bare” | As “A line under test” says | Each gives the name and the value of the list | E3, E6, E7, E11 | A |
| 37 | Each line of the list “Single quotes” | The same | Each gives `A` with the value of the list | E6, E8 | A |
| 38 | Each line of the list “Double quotes” | The same | Each gives `A` with the value of the list | E6, E9 | A |
| 39 | Each line of the list “Export and names” | The same | Each gives the name of the list with the value `x` | E3, E4, D13 | A |
| 40 | Each line of the list “No equals sign” | The same | Each is `NoEquals` | E3, E13 | A |
| 41 | Each line of the list “No name” | The same | Each is `NotAName` | E4, E13 | A |
| 42 | Each line of the list “Space” | The same | Each is `Space { name: A }` | E7 | A |
| 43 | Each line of the list “Unclosed” | The same | Each is `Unclosed { name: A }` | E8, E9 | A |
| 44 | Each line of the list “After the quote” | The same | Each is `AfterQuote { name: A }` | E8, E9 | A |
| 45 | Each line of the list “Escape” | The same | Each is `Escape { name: A }` | E9 | A |
| 46 | Each line of the list “Control character” | The same | Each is `ControlCharacter { name: A }` | E10 | A |
| 47 | Each line of the list “Empty” | The same | Each is `Empty { name: A }` | E10 | A |
| 48 | `V` is the letter `v` 32 768 times, `W` the same 32 769 times, `U` the letter `ü` 16 384 times, and `B` a backslash 65 536 times. `secrets(prod, text)` for each: (a) `A=V<LF>`, `A='V'<LF>`, `A="V"<LF>`, `A=<SP><SP>V<SP><SP><LF>`; (b) `A=W<LF>`, `A='W'<LF>`, `A="W"<LF>`; (c) `A=U<LF>`; (d) `A=Uü<LF>`; (e) `A="B"<LF>` | (a), (c), (e): `fetch(prod, [A])`. (b), (d): `names(prod)` and `fetch(prod, [A])` | (a) A value of 32 768 bytes. (b) `Line(prod, 1, TooLong { name: A })`. (c) The value `U`, which has 32 768 bytes. (d) `Line(prod, 1, TooLong { name: A })`: bytes count, not characters. (e) A value of 32 768 backslashes: an escape counts as what it stands for | E10 | A |
| 49 | `secrets(prod, text)` for each: (a) `A=made-up-1<LF>B=made-up-2<LF><LF>A=made-up-1<LF>`; (b) `# c<LF>A=made-up-1<LF>export A='made-up-3'<LF>A=x<LF>`; (c) `A=made-up-1<LF>A=<LF>`; (d) `A=made-up-1<LF>A=made up<LF>` | `names(prod)` | (a) `Line(prod, 4, Duplicate { name: A, first_line: 1 })`; (b) `Line(prod, 3, Duplicate { name: A, first_line: 2 })`; (c) and (d) `Line(prod, 2, Duplicate { name: A, first_line: 1 })`: the name is looked at before the value | E5 | A |
| 50 | `secrets(prod, text)` for each: (a) `A=made-up-1<LF>B=<LF>C=made up<LF>`; (b) `A=made-up-1<LF>C=made up<LF>B=<LF>`; (c) `A="made\nup" x<LF>`; (d) `A="made up" \n<LF>`; (e) `A=made up<BEL><LF>`; (f) `A='`, the letter `v` 32 768 times, `<BEL>'<LF>`; (g) `a b<LF>`; (h) `a b=<LF>` | `names(prod)` | (a) `Line(prod, 2, Empty { name: B })`; (b) `Line(prod, 2, Space { name: C })`; (c) `Line(prod, 1, Escape { name: A })`; (d) `Line(prod, 1, AfterQuote { name: A })`; (e) `Line(prod, 1, Space { name: A })`; (f) `Line(prod, 1, ControlCharacter { name: A })`; (g) `Line(prod, 1, NoEquals)`; (h) `Line(prod, 1, NotAName)` | E9, E10, E12 | A |

### The lists of the cases 36 to 47

Each row is one line of a secrets file; for an accepted line the value follows after `  =>  `. The notation is that of “Texts of secrets files”.

Bare (case 36):

```text
A=made-up-1                       =>  made-up-1
<SP><SP>A=made-up-1               =>  made-up-1
<TAB><SP>A=made-up-1              =>  made-up-1
A=made-up-1<SP><SP><TAB>          =>  made-up-1
A=<SP><TAB><SP>made-up-1          =>  made-up-1
A1_B=x                            =>  x            (the name is A1_B)
A=a=b==                           =>  a=b==
A==                               =>  =
A=a#b                             =>  a#b
A=#made-up                        =>  #made-up
A=~/made-up                       =>  ~/made-up
A=$HOME/${USER}/$(id)/`id`        =>  $HOME/${USER}/$(id)/`id`
A=a\nb\\c\                        =>  a\nb\\c\
A=it's"made"up                    =>  it's"made"up
A=made'                           =>  made'
A={"k":"it's"}                    =>  {"k":"it's"}
A=dünï-<NBSP>-<LS>-✓              =>  dünï-<NBSP>-<LS>-✓
```

Single quotes (case 37):

```text
A='made up 1'                     =>  made up 1
A='<SP>made up<SP>'               =>  <SP>made up<SP>
A='a"b\n$X # c'                   =>  a"b\n$X # c
A=<SP>'x'<SP><TAB>                =>  x
A='"'                             =>  "
export A='x'                      =>  x
```

Double quotes (case 38):

```text
A="made up 1"                     =>  made up 1
A="<SP>made up<SP>"               =>  <SP>made up<SP>
A="it's $X `y` # c"               =>  it's $X `y` # c
A="a\"b\\c"                       =>  a"b\c
A="\\"                            =>  \
A="\""                            =>  "
A="'"                             =>  '
```

Export and names (case 39); the value is `x` or `made-up-1`, as the line has it:

```text
export A=made-up-1                         the name A
export<SP><TAB><SP><SP>A=made-up-1         the name A
<SP><SP>export A=made-up-1                 the name A
NNNN…N=x  (the letter N 64 times)          the name of 64 letters N
EXPORT=x                                   the name EXPORT
PATH=x                                     the name PATH
PERO_RUN_ID=x                              the name PERO_RUN_ID
```

No equals sign (case 40):

```text
made-up-value-1
A
export A
export
export<SP>
A: made-up-1
-----BEGIN MADE UP KEY-----
; a comment of another format
```

No name (case 41):

```text
=made-up-1
a=made-up-1
Token=made-up-1
1A=made-up-1
_A=made-up-1
A B=made-up-1
A =made-up-1
A<TAB>=made-up-1
A-B=made-up-1
A.B=made-up-1
Ä=made-up-1
'A'=made-up-1
"A"=made-up-1
export=made-up-1
exportA=made-up-1
export export A=made-up-1
EXPORT A=made-up-1
export =made-up-1
set A=made-up-1
declare -x A=made-up-1
made-up-value-1==
NNNN…N=x  (the letter N 65 times)
```

Space (case 42):

```text
A=made up 1
A=made-up-1 # a comment
A=made<TAB>up
A=a 'b'
```

Unclosed (case 43):

```text
A='made-up-1
A="made-up-1
A='
A="
A="made-up-1'
A='made-up-1"
A="made-up-1\"
A="-----BEGIN MADE UP KEY-----
```

After the quote (case 44):

```text
A='made'up'
A='made-up-1' # a comment
A="made-up-1" # a comment
A="made"up"
A='made''up'
A=''x
A="""
```

Escape (case 45):

```text
A="line1\nline2"
A="made\tup"
A="made\$up"
A="made\'up"
A="made-up\
A="made\u0041"
A="a\nb
```

Control character (case 46):

```text
A=made<BEL>up
A='made<TAB>up'
A="made<TAB>up"
A=made<NEL>up
A=made<DEL>up
A=<ESC>[0m
```

Empty (case 47):

```text
A=
A=<SP><SP><SP><TAB>
A=''
A=""
export A=
```

## The provider

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 51 | The family | `names` of `prod`, `dev`, `bare`, `lone`, `nope` and `system` | `prod`: `PORTAL_TOKEN`, `S3_KEY`, `SLACK_TOKEN`. `dev`: these three and `DEV_ONLY`. `bare`: the three of `prod`. `lone`: no name. `nope` and `system`: `SecretsError::UnknownSpace` with that name | P2, P3, P5, P6 | A |
| 52 | The family | `fetch(prod, [PORTAL_TOKEN])`; `fetch(prod, [S3_KEY, PORTAL_TOKEN])`; `fetch(dev, [S3_KEY])`; `fetch(dev, [PORTAL_TOKEN, S3_KEY, DEV_ONLY])`; `fetch(bare, [S3_KEY])`; `fetch(prod, [S3_KEY, S3_KEY, S3_KEY])`; `fetch` with an empty list for `prod`, `lone` and `nope` | `PORTAL_TOKEN` = `made-up-portal`. `PORTAL_TOKEN` = `made-up-portal` and `S3_KEY` = `made-up s3`. `S3_KEY` = `made-up-test-s3`: the own value. `DEV_ONLY` = `made-up-dev`, `PORTAL_TOKEN` = `made-up-portal`, `S3_KEY` = `made-up-test-s3`. `S3_KEY` = `made-up s3`: inherited. `S3_KEY` = `made-up s3`, one entry. An empty map for each of the three, `nope` too | P4, P5, D19, D20 | A |
| 53 | The family | `fetch(prod, [DEV_ONLY])`; `fetch(prod, [ZED, PORTAL_TOKEN, ABSENT, ZED])`; `fetch(dev, [DEV_ONLY, NOWHERE])`; `fetch(bare, [DEV_ONLY])`; `fetch(lone, [PORTAL_TOKEN])`; `fetch(prod, [PORTAL_TOKEN_])`; `fetch(nope, [A])`; the chain of the third | `SecretsError::NotDefined` with: `prod` and `[DEV_ONLY]`, so a child gives nothing to its parent; `prod` and `[ABSENT, ZED]`, each once and in the order of the names; `dev` and `[NOWHERE]`; `bare` and `[DEV_ONLY]`, so a child gives nothing to another child; `lone` and `[PORTAL_TOKEN]`; `prod` and `[PORTAL_TOKEN_]`. Then `UnknownSpace` with `nope`. The chain is `the secret NOWHERE is not defined in the space dev` | P4, P6, D21 | A |
| 54 | The family; then `secrets(prod, "this line is broken<LF>")`. Part (b): the family; then `EF(prod)` renamed to `<t>/secrets/prod.env.away` | (a) `fetch(dev, [S3_KEY, DEV_ONLY])`; `fetch(dev, [S3_KEY, PORTAL_TOKEN])`; `fetch(dev, [NOWHERE])`; `fetch(bare, [S3_KEY])`; `names(dev)`; `names(bare)`. (b) `fetch(dev, [DEV_ONLY])`; `fetch(dev, [PORTAL_TOKEN])` | (a) The first gives the two own values: the file of the parent is not read. Each of the other five is `Line(prod, 1, NoEquals)`: the space of the error is `prod` and the file `EF(prod)`, also for a call about `dev` or `bare`, and a name that is defined nowhere gives the fault of the file and not `NotDefined`. (b) `DEV_ONLY` = `made-up-dev`; then `Read(prod, NotFound)` | P3, P4, D19, 5.4 | A |
| 55 | The family; then `secrets(dev, "S3_KEY=<LF>")`. At the end also `secrets(prod, "broken<LF>")` | `fetch(dev, [PORTAL_TOKEN])`; `names(dev)`; `fetch(dev, [])`; `names(prod)`; `names(bare)`. At the end: `names(dev)` | The first two are `Line(dev, 1, Empty { name: S3_KEY })`, although only the parent defines the asked name: the own file is read whole. An empty map. Three names each for `prod` and `bare`: the fault of a child does not reach them. At the end `Line(dev, 1, Empty { name: S3_KEY })`: the own file is read first | P3, P4, P6 | A |
| 56 | The family; one provider for the whole case, built before the first call; the tree taken after the first call | (1) `fetch(prod, [PORTAL_TOKEN])`, kept as `first`. (2) The test writes `PORTAL_TOKEN=made-up-rotated<LF>NEW_ONE=made-up-new<LF>` to `<t>/secrets/prod.env.next`, sets its mode to `0600` and renames it to `EF(prod)`. (3) `fetch(prod, [PORTAL_TOKEN])`; `names(prod)`; `names(dev)`. (4) `EF(prod)` renamed to `<t>/secrets/prod.env.away`; `fetch(prod, [PORTAL_TOKEN])`; `names(prod)`. (5) Renamed back; `fetch(prod, [PORTAL_TOKEN])`. The tree at the end | (1) `made-up-portal`. (3) `made-up-rotated`, while `first` still holds `made-up-portal`; the names `NEW_ONE`, `PORTAL_TOKEN`; for `dev` the names `DEV_ONLY`, `NEW_ONE`, `PORTAL_TOKEN`, `S3_KEY`. (4) Both `Read(prod, NotFound)`. (5) `made-up-rotated`. The tree at the end equals the tree after step (1): the provider created, changed and removed nothing, the modes included | F1, F5, D5 | A |
| 57 | `keyed(prod, "")`; no secrets file | `p = provider()`; then `secrets(prod, "A=made-up-1<LF>")`; `ready(p.names(prod))`. Then `q = provider()`; then `keyed(lone, "")` and `r = provider()` | The name `A`: the provider read nothing when it was built. `p == p.clone()`, `p == q`, `p != r` | P1, F1 | A |
| 58 | The family; `main(text)` with the default notification `[[notify.failed]]`, `workdir = "hooks"`, `run = "./slack.sh failed"`, `timeout = "1m"`, `secrets = ["SLACK_TOKEN"]`. At the end also `secrets(dev, "SLACK_TOKEN=made-up-dev-slack<LF>")` | `s = spaces()`; one provider of `s`; for each of `prod`, `dev`, `bare`, `lone`: `hook` is the first of `notify_failed()` of the space, and the call is `fetch` with `name()` of the space and `&hook.secrets`. At the end: `fetch(dev, [SLACK_TOKEN])` | `prod`, `dev` and `bare`: `SLACK_TOKEN` = `made-up-slack`. `lone`: `NotDefined` with `lone` and `[SLACK_TOKEN]`. At the end `made-up-dev-slack` | P9, D22 | A |
| 59 | `secrets(shared, "A=made-up-1<LF>")`; `space(one, …)` names `EF(shared)`; `space(two, …)` names `EF(shared)` and has `parent = "one"` | `names(one)`; `names(two)`; `fetch(two, [A])` | The name `A` twice; `A` = `made-up-1` | K3, P2 | A |
| 60 | The family | For each of `prod`, `dev`, `bare`, `lone`: `n = names(x)`; `fetch` of all of `n`; `fetch` of each name of `n` alone | The first answer has exactly the keys `n`; each of the others has one entry | P7 | A |
| 61 | `keyed(prod, "")`; `keyed(dev, 'parent = "prod"')`; `secrets(prod, text)` with the four lines of section 5.2 of the specification, each ended by a line feed; `secrets(dev, "S3_KEY=made-up-test-key<LF>")` | The calls of the first table of section 7; and `fetch(prod, [SLACK_TOKEN])` | The answers of that table. `SLACK_TOKEN` = `made-up "quoted" value with a \ in it`. The chain of the `NotDefined` is `the secret DB_PASSWORD is not defined in the space dev` | 7, 5.2 | A |

## No value leaves the crate

`C` is the text `canary-made-up-7f3a9c`. It stands for a value; it is made up.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 62 | The test target installs one logger for the whole process, once, with `log::set_logger` and the level `Trace`; it keeps the target and the text of every record. `keyed(prod, "")`; `keyed(dev, 'parent = "prod"')`; `secrets(dev, "OWN=C<LF>")`. Then `secrets(prod, bytes)` for each text of the list “Canary” | For each text: `{:?}` and `{:#?}` of the provider; `names(prod)`; `names(dev)`; `fetch(prod, [A])`; `fetch(dev, [A, OWN])`; `fetch(prod, [NOWHERE])`. Of every error: `Display`, `{:?}`, `{:#?}`, the chain, and `Display` and `{:?}` of its source when it has one. Of every `Ok`: `{:?}` and `{:#?}`. After the list: `mode(prod, 0o644)` and the texts of the error of `names(prod)`; `mode(prod, 0o600)`; `{:?}` and `{:#?}` of `spaces()`; and of the answer of `fetch(prod, [A])`, `{:?}` and `{:#?}` of the map, of `get` of the name and of the list of its values | The last `fetch` gives `A` = `C`, so the file was read. No text that was collected holds `C`, and none holds `7f3a9c`. Among the errors there is at least one of each of: `FileTooLarge`, `NotUtf8`, `OpenToOthers`, `NotDefined`, and `Line` with each of the ten variants of `SecretLineError`. No record of the log holds `canary`, and no record has a target that starts with `pero_config` | V3, V4, D14, E13 | A |
| 63 | `keyed(prod, "")`; for each of these one error: `secrets(prod, text)` and `names(prod)` for `x<LF>`, `a=x<LF>`, `A=<LF>`, `A=a b<LF>`, `A='x<LF>`, `A='x' y<LF>`, `A="\n"<LF>`, `A=<BEL><LF>`, `A=x<LF>A=y<LF>` and `<0xFF>`; `secrets(prod, "A=x<LF>")` with `mode(prod, 0o644)` and `names(prod)`; with the mode `0600`, `fetch(prod, [B, C])`; `names(nope)`; the file renamed away and `names(prod)`; a folder at `EF(prod)` and `names(prod)` | The chain of each of the fifteen errors | Each chain has no character for which `char::is_control` is true, starts with a lower-case letter and does not end with a full stop | G2 | A |
| 64 | `keyed(prod, "")`; `secrets(prod, bytes)` for each text of the list “Any bytes” | `names(prod)`; `fetch(prod, [A])` | Every call returns, with `Ok` or with an error. None panics | G1 | A |

### Canary (case 62)

`V` is the letter `v` 32 768 times, and `H` the character `#` 1 048 577 times.

```text
C<LF>
C=x<LF>
C==<LF>
export C<LF>
aC=C<LF>
A C<LF>
A=C C<LF>
A=C # C<LF>
A='C<LF>
A="C<LF>
A='C' C<LF>
A="C\nC"<LF>
A=C<BEL><LF>
A='C<TAB>'<LF>
A=C<LF>A=C<LF>
A=C<LF>B=<LF>
B=<LF>A=C<LF>
A=VC<LF>
A=C<0xFF><LF>
<0xFF>A=C<LF>
A=C<LF>H
-----BEGIN C-----<LF>C==<LF>-----END-----<LF>
A=C<LF>
```

### Any bytes (case 64)

```text
<NUL><NUL><NUL>
=
==
=<LF>=<LF>
'
A='
A="\
A="\"
A="\ü"
A='ü
A=ü'
ü=ü
<BOM>
<BOM><BOM>
the bytes EF BB
export
export<TAB>
export export
<CR>
<CR><CR><LF><CR>
<LF> 100 000 times
= 100 000 times
A= and then " 100 000 times
A= and then a backslash 100 001 times
<0xFF> ten times
A= and then the characters U+D7FF, U+E000 and U+10FFFF
N 100 000 times
```

## Unit tests, integration and checks of the code

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 65 | The function that reads the text of a secrets file, as the developer shapes it | Texts of the cases 33 to 50, without a file | The names and values, or the line and the `SecretLineError`, of those cases | E1 to E13 | U |
| 66 | The step that finds the line of `NotUtf8` | Bytes whose first invalid byte is the first byte, follows three line feeds, and stands in a last line without a line feed | The lines 1, 4, and the number of the last line | F2 | U |
| 67 | The task worktree | `scripts/check.sh` | It passes | W1 | I |
| 68 | The task worktree | `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces`; `cargo test -p pero-acceptance --test config_main --test config_spaces` | The diff shows nothing; the tests pass | W2 | I |
| 69 | The task worktree | `git diff --exit-code main -- crates/pero-config/Cargo.toml`; `git diff main -- Cargo.lock tests/acceptance/Cargo.toml`; `cargo tree -p pero-config -e normal` | (Text of 136: this row described the diff of 132 and a dependency tree without `pero-platform`: “The first shows nothing. The second shows one added line in each file: `log` among the dev-dependencies of the acceptance crate, and `log` in the dependency list of the package `pero-acceptance`. The tree names none of `log`, `tokio` and `pero-platform`”. From 136 on the crate depends on `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.) | W3, V4, D23 | I |
| 70 | The task worktree | `git diff --name-only main...HEAD` | Only files that section 9 of the specification lists | W4 | I |
| 71 | The task worktree | A search of every file below `crates/pero-config/src` for the texts `unsafe_code` and `target_os`, and of every line there that is no comment line for `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var` and `env::remove_var` | No hit | W5 | I |
| 72 | The diff | Read how a secrets file is read | (Text of 136: this row described a look at the path and then an open of the path: “One question about what the path names, with links followed; then one open and one read of at most `MAX_FILE_BYTES + 1` bytes. Nothing else is asked of the file system. Nothing is written, created, removed or locked. Nothing reads the environment, the user, the current directory or the time”. The read is described by 136, X1 to X14 and S1, and read by case 50 of `tasks/136-config-open/test-cases.md`; a reviewer holds the code against that case and not against this row.) | F2, F5, G3 | C |
| 73 | The diff | Read what holds a value | The provider has no field, no `static` and no cache that holds a text, a name or a value of a file. `names` builds no `SecretValue`. `fetch` builds one for each asked name only. Nothing that was read outlives the call but the answer | F1, V5 | C |
| 74 | The diff | Read how every error is built | No error, no message and no `format!` takes a text of a line other than a name that `SecretName::new` accepted. `EnvNameError` is nowhere a source. `expose` is called nowhere outside tests | D14, E13, V3 | C |
| 75 | The diff | Search for `log::`, `println!`, `eprintln!`, `dbg!` | None in the crate | V4 | C |
| 76 | The diff | Read the documentation comments | Every public item has one with the meaning of section 5. That of `SecretValue::expose` says where the text may go. The documentation of the crate says what this task built | W6 | C |
| 77 | The diff | Read `Spaces::load` | Nothing asks the file system about a secrets file: the value of the key is checked as a text only | K4 | C |

## Coverage

| Statement | Cases |
| --- | --- |
| K1 | 9, 12, 13, 14 |
| K2 | 11, 15, 16, 17, 18, 20 |
| K3 | 19, 59 |
| K4 | 9, 20, 77 |
| K5 | 9, 10 |
| F1 | 28, 56, 57, 73 |
| F2 | 21 to 32, 66, 72 |
| F3 | 23, 25 |
| F4 | 72 |
| F5 | 21, 56, 72 |
| E1 | 33, 34, 35 |
| E2 | 33, 34 |
| E3 | 36, 39, 40 |
| E4 | 35, 39, 41 |
| E5 | 49 |
| E6 | 36, 37, 38 |
| E7 | 36, 42 |
| E8 | 37, 43, 44 |
| E9 | 38, 43, 44, 45, 50 |
| E10 | 35, 46, 47, 48, 50 |
| E11 | 36, 37, 38 |
| E12 | 40 to 47, 50 |
| E13 | 40, 41, 62, 74 |
| P1 | 57 |
| P2 | 51, 59 |
| P3 | 51, 54, 55 |
| P4 | 21, 52, 53, 54, 55 |
| P5 | 51, 52 |
| P6 | 51, 53, 55 |
| P7 | 60 |
| P8 | 3, 24, and every case that calls the provider |
| P9 | 58 |
| V1 | 4 |
| V2 | 5 |
| V3 | 62, 74 |
| V4 | 62, 69, 75 |
| V5 | 73 |
| G1 | 24, 64 |
| G2 | 6, 7, 63 |
| G3 | 72 |
| W1 | 67 |
| W2 | 68 |
| W3 | 69 |
| W4 | 70 |
| W5 | 71 |
| W6 | 76 |
| 5.3 | 1, 2, 3 |
| 5.4 | 6, 7, 8, 54 |
| 7 | 61 |

The count by kind: 64 of kind A (1 to 64), 2 of kind U (65 and 66), 5 of kind I (67 to 71) and 6 of kind C (72 to 77).
