# 130-config-main: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6; “5.4” and “5.5” are sections of it.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/config_main/` from the specification. The folder is one test target, `config_main`, with a `main.rs` that lists its modules, as `platform` is. The tests call `pero-config` in process. None starts `pero`, so none needs the harness of 020.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch, `git diff main...HEAD` in the task worktree. There is no pull request at that step.

Every expected value of kind A below was produced on macOS by a throwaway implementation of the interface, with the cases written out as tests. Nothing ran on Linux; the crate has no code that differs by system. The one text that the system writes, the cause of a read error, is never compared.

## Conventions for the tests

- **The environment is a value.** `env([…])` stands for `Environment::new([…])` with pairs of `&str`. No test reads the environment of its process, and no test changes the environment or the current directory of its process: tests run in parallel. Case 18 reads the current directory, to build a relative path.
- `HOME` is the pair `("HOME", "/home/alice")`.
- `FIVE` is the five pairs that a sandbox of 020 sets, in this order: `PERO_DAEMON_SPACES_ROOT=/x/spaces`, `PERO_DAEMON_APPS_ROOT=/x/apps`, `PERO_DAEMON_DATA_ROOT=/x/data`, `PERO_DAEMON_SOCKET=/x/pero.sock`, `PERO_DAEMON_PATH=/usr/bin:/bin`. `FIVE[..n]` is its first n pairs.
- `FULL` is the text of section 5.2 of the specification, every line ended by a line feed.
- **Files.** `file(text)` writes `text` to `pero.toml` in a new `tempfile::tempdir()` and gives its path. `load(text, pairs)` stands for `Config::load(Some(&file(text)), &env(pairs))`. A test text is written here with the line feeds as `\n` when it has more than one line; a text of one line ends with a line feed too.
- **Paths in values.** The folders that the values name, such as `/x/spaces` and `/srv/pero`, do not exist. Nothing looks at them.
- **Not UTF-8.** `BAD` is `OsString::from_vec(vec![b'/', 0xff])`, with `std::os::unix::ffi::OsStringExt`.
- **Errors.** “The chain” is the chain of the specification, built by the test from `Display` and `source()`. A test names the variant it expects and treats every other result as a failure with a wildcard arm; it never matches an error enum of the crate exhaustively, so a variant that 131 or 132 adds breaks no frozen test. For the same reason a test reads `SETTINGS[..10]` and never asserts that the table has ten rows.
- **Names that stay unknown.** As names that are no setting the tests use only those that the note for 131 in section 10 of the specification lists.
- **Durations.** `secs(n)` stands for `pero_contracts::Duration::from_secs(n)`.
- **The column of a value.** In a text of the form `<setting> = <value>` the value starts at the column that is the length of the setting plus 4.
- Root files are found from `env!("CARGO_MANIFEST_DIR")` of the acceptance crate, two folders up.

## The crate

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from the crate root `Config`, `ClientConfig`, `Environment`, `ConfigError`, `ValueError`, `ValueOrigin`, `PathOrigin`, `LogLevel`, `LogLevelError`, `SettingInfo`, `SETTINGS`, `CONFIG_ENV`, `ENV_PREFIX`, `HOME_ENV`, `HOME_FOLDER`, `DEFAULT_PATH`, `DEFAULT_MAX_STEPS`, `DEFAULT_LOG_LEVEL`; it reads the seven constants | It compiles. The constants are `"PERO_CONFIG"`, `"PERO_DAEMON_"`, `"HOME"`, `".pero"`, `"/usr/local/bin:/usr/bin:/bin"`, `8` and `LogLevel::Info` | T2, 5.4 | A |
| 2 | None | A function with the bound `T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static` is called for `Config`, `ClientConfig`, `Environment`, `LogLevel`, `SettingInfo`, `ValueError`, `LogLevelError`, `ValueOrigin`, `PathOrigin`. One with `E: std::error::Error + Send + Sync + 'static` is called for `ConfigError`, `ValueError`, `LogLevelError`. One with `T: Copy + Ord + Hash` for `LogLevel`, one with `T: Copy` for `SettingInfo` and `PathOrigin`, one with `T: Default` for `Environment`. `Config::load` and `ClientConfig::load` are assigned to `fn(Option<&Path>, &Environment) -> Result<_, ConfigError>` | It compiles | 5.4, 5.5 | A |
| 3 | The file text `/e/pero.toml`; a cause `std::io::Error::other("cause")` | Build every variant of section 5.5 by hand and print it: `FilePathNotUtf8` with `PathOrigin::Option` and with `PathOrigin::Variable` and the path `/e/\u{fffd}.toml`; `Read`; `FileNotUtf8`; `File` with line 3, column 1 and the message ``unknown field `sockt` ``; `UnknownVariable` with `PERO_DAEMON_SOCKT`; `Value` for `data_root` with `ValueOrigin::File` at line 2, column 13 and `NotAbsolute { value: "data" }`; the same with `ValueOrigin::Variable { variable: "PERO_DAEMON_DATA_ROOT" }`; `NoHome` with `socket` and `PERO_DAEMON_SOCKET`; `Overlap` with `/srv/pero`, `spaces_root`, `/srv/pero/spaces`; every variant of `ValueError`, with the values `/x\ny` (a line feed), `dü "q"`, `+8`, `DurationError::Malformed { value: "1w" }`, `0d` and `LogLevelError::Unknown { value: "loud" }` | The texts, in that order: `the path of the configuration file, given by the option --config, is not valid UTF-8: /e/\u{fffd}.toml` and the same with `the environment variable PERO_CONFIG`, with the character U+FFFD itself; `cannot read the configuration file /e/pero.toml`, with the chain `…: cause`; `the configuration file /e/pero.toml is not valid UTF-8`; ``the configuration file /e/pero.toml is not valid at line 3, column 1: unknown field `sockt` ``; `the environment variable PERO_DAEMON_SOCKT names no setting`; `the setting data_root is not valid in the configuration file /e/pero.toml, line 2, column 13`, with the chain `…: "data" is not an absolute path`; `the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT`; `the setting socket is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set socket in the configuration file or with the environment variable PERO_DAEMON_SOCKET`; `the data root /srv/pero and the folder /srv/pero/spaces of the setting spaces_root overlap: neither may be the other or lie inside it`. For `ValueError`: `the value is not valid UTF-8`; `the value is empty`; `"/x\ny" holds a control character`, with a backslash and the letter n; `"dü \"q\"" is not an absolute path`; `"+8" is not a whole number from 1 to 4294967295`; `duration "1w" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d`, equal to the text of the `DurationError`; `the duration "0d" is zero: leave the setting out for no rule`; `"loud" is not a log level: expected error, warn, info, debug or trace`. `source()` is `Some` for `Read` and `Value` and `None` for every other variant of `ConfigError`, and `None` for `ValueError::Duration` and `ValueError::LogLevel`. `ValueError::from` of a `DurationError` and of a `LogLevelError` give the variants `Duration` and `LogLevel`. The two origins print `the configuration file /e/pero.toml, line 2, column 13` and `the environment variable PERO_DAEMON_PATH`; `PathOrigin` prints `the option --config` and `the environment variable PERO_CONFIG` | 5.5, G5 | A |
| 4 | None | Read `SETTINGS` | Its first ten rows are, in order, the names `spaces_root`, `apps_root`, `data_root`, `socket`, `path`, `max_steps`, `keep_logs`, `keep_runs`, `max_size_mb`, `log_level`, each with the variable of section 5.1. For every row of the whole table, `variable` is `PERO_DAEMON_` followed by `name` in upper case, and no name comes twice | T1 | A |

## Defaults and the home folder

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | None | `Config::load(None, &env([HOME]))` | `file()` is `None`; the roots are `/home/alice/.pero/spaces`, `/home/alice/.pero/apps`, `/home/alice/.pero/data`; `socket()` is `/home/alice/.pero/data/pero.sock`; `path()` is `/usr/local/bin:/usr/bin:/bin`; `max_steps()` is 8; `keep_logs()`, `keep_runs()`, `max_size_mb()` and `max_size_bytes()` are `None`; `log_level()` is `LogLevel::Info` | R1, R2, R6 | A |
| 6 | None | `Config::load(None, …)` with `HOME` equal to `/home/alice/`, to `/home/alice//`, to `/` and to `/h/../x y` | The first two give a `Config` equal to that of case 5. With `/` the roots are `/.pero/spaces`, `/.pero/apps`, `/.pero/data` and the socket is `/.pero/data/pero.sock`. With the last the data root is `/h/../x y/.pero/data` | R2 | A |
| 7 | None | `Config::load(None, …)` with `Environment::default()`; with `HOME` equal to `alice`, to `./x`, to `/a\nb` with a line feed, and to the empty text; with `HOME` equal to `BAD` | Each fails with `ConfigError::NoHome { setting: "spaces_root", variable: "PERO_DAEMON_SPACES_ROOT" }`. The text of the first is `the setting spaces_root is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set spaces_root in the configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT`. The first also holds in a test process that has a `HOME` of its own, which a load must not read | R2, R3, E3 | A |
| 8 | None | `Config::load(None, &env(FIVE[..n]))` for n from 0 to 3; then n = 3 with the pair `HOME=relative` added | `NoHome` for `spaces_root`, then for `apps_root`, then for `data_root`, each with its variable. With n = 3 the load succeeds, also with the unusable `HOME`, and `socket()` is `/x/data/pero.sock` | R3, R4 | A |
| 9 | The spaces root `/q/s` and the apps root `/q/a` in variables | `Config::load(None, …)` with `PERO_DAEMON_DATA_ROOT` equal to `/srv/pero/`, to `/srv/pero//` and to `/a/./b`. Then `ClientConfig::load(None, &env([("PERO_DAEMON_DATA_ROOT", "/")]))` | The sockets are `/srv/pero/pero.sock`, `/srv/pero/pero.sock` and `/a/./b/pero.sock`, and `data_root()` is the text as given. The client’s socket is `/pero.sock` | R2, R5, C2 | A |
| 10 | None | `Config::load(None, &env(FIVE))`; `ClientConfig::load(None, &env([FIVE[3]]))`; `ClientConfig::load(None, &env(FIVE))` | The five settings have the values of `FIVE`; `max_steps()` is 8, the three retention rules are `None`, the level is `Info`, `file()` is `None`. Both client loads give the socket `/x/pero.sock`, the level `Info` and no file. None of the three needs a `HOME` | R1, R4, C2 | A |

## The main file

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 11 | `f = file(FULL)` | `Config::load(Some(&f), &Environment::default())` | `file()` is the path of `f` as a text; the roots are `/srv/pero/spaces`, `/srv/pero/apps`, `/var/lib/pero`; the socket is `/run/pero/pero.sock`; `path()` is `/home/etl/.local/bin:/usr/local/bin:/usr/bin:/bin`; `max_steps()` is 16; `keep_logs()` is `Some(secs(2_592_000))`; `keep_runs()` is `Some(secs(7_776_000))`; `max_size_mb()` is `Some(20480)`; `max_size_bytes()` is `Some(21_474_836_480)`; the level is `Warn` | R1, R5, R6 | A |
| 12 | Files with the texts: empty; two line feeds; `# only a comment\n\n  # another\n` | `Config::load(Some(&f), &env([HOME]))` for each | Each succeeds with the values of case 5, except that `file()` is the path of the file | F1 | A |
| 13 | None | `load("max_steps = 2", [HOME])` | `max_steps()` is 2, the data root is `/home/alice/.pero/data`, the level is `Info` | R1 | A |
| 14 | The ten pairs `PERO_DAEMON_SPACES_ROOT=/e/spaces`, `PERO_DAEMON_APPS_ROOT=/e/apps`, `PERO_DAEMON_DATA_ROOT=/e/data`, `PERO_DAEMON_SOCKET=/e/pero.sock`, `PERO_DAEMON_PATH=/e/bin`, `PERO_DAEMON_MAX_STEPS=3`, `PERO_DAEMON_KEEP_LOGS=7d`, `PERO_DAEMON_KEEP_RUNS=36h`, `PERO_DAEMON_MAX_SIZE_MB=512`, `PERO_DAEMON_LOG_LEVEL=trace` | `load(FULL, [pair])` for each pair alone, and `load(FULL, pairs)` with all ten | With one pair, the setting of that pair has the value of the pair and the nine others have the values of case 11. With all ten: `/e/spaces`, `/e/apps`, `/e/data`, `/e/pero.sock`, `/e/bin`, 3, `Some(secs(604_800))`, `Some(secs(129_600))`, `Some(512)`, `Trace` | R1 | A |
| 15 | None | `load(FULL, [("PERO_DAEMON_SOCKET", ""), ("PERO_DAEMON_MAX_STEPS", "")])`; `Config::load(None, &env([HOME, ("PERO_DAEMON_SOCKET", ""), ("PERO_DAEMON_LOG_LEVEL", "")]))` | The first gives the socket `/run/pero/pero.sock` and 16 steps, as the file says. The second gives the socket `/home/alice/.pero/data/pero.sock` and the level `Info` | E1, R1 | A |

## Which file

`a` is a file with `max_steps = 2`, `b` one with `max_steps = 3`, `broken` one with `= = =`, all in one temporary folder; `missing` is a path in that folder at which nothing exists.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 16 | `a`, `b`, `broken`, `missing` | `Config::load(None, &env([HOME, ("PERO_CONFIG", a)]))`. `Config::load(Some(a), …)` with `HOME` and `PERO_CONFIG` equal to `b`, to `broken`, to `missing`, and to `BAD`. `Config::load(None, &env([HOME, ("PERO_CONFIG", "")]))` | The first gives 2 steps and `file()` equal to the path of `a`. The four with the option give 2 steps and the path of `a`: the variable is not looked at. The last gives 8 steps and no file | P1, E1 | A |
| 17 | A temporary folder that holds `pero.toml` and `.pero/pero.toml`, both with `max_steps = 3` | `Config::load(None, …)` with `HOME` equal to the folder | 8 steps and `file()` is `None`: the files are not read | P4 | A |
| 18 | `a`; `rel` is `../` repeated once for every component of `std::env::current_dir()`, followed by the path of `a` without its first `/` | `Config::load(Some(Path::new(&rel)), &env([HOME]))`; `Config::load(None, &env([HOME, ("PERO_CONFIG", &rel)]))` | Both give 2 steps, and `file()` is exactly `rel` | P3, R6 | A |
| 19 | `missing`; the temporary folder itself; a file `bad.toml` with the bytes `66 ff 0a` | `Config::load` with `missing`, given by the option and given by `PERO_CONFIG`; with the folder; with `bad.toml`. Each with `HOME` | `missing`: `ConfigError::Read` whose `file` is the path and whose source has the kind `NotFound`; the text is `cannot read the configuration file <path>`. The folder: `ConfigError::Read`. `bad.toml`: `ConfigError::FileNotUtf8` with the path, and the text `the configuration file <path> is not valid UTF-8` | P5 | A |
| 20 | `odd` is the path made of the bytes `/tmp/\xffpero.toml` | `Config::load(Some(odd), &env(FIVE))`; `Config::load(None, …)` with `PERO_CONFIG` equal to `odd` | `ConfigError::FilePathNotUtf8` with `PathOrigin::Option` and the path `/tmp/\u{fffd}pero.toml`, and with `PathOrigin::Variable`. The texts are `the path of the configuration file, given by the option --config, is not valid UTF-8: /tmp/\u{fffd}pero.toml` and the same with `the environment variable PERO_CONFIG` | P2 | A |

## Faults of the main file

Every case loads with `[HOME]`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | `f = file("# c\n\nsockt = \"/x\"\n")` | `Config::load(Some(&f), …)` | `ConfigError::File` with the path of `f`, line 3, column 1 and a message that contains ``unknown field `sockt` ``. Its text starts with ``the configuration file <path> is not valid at line 3, column 1: unknown field `sockt` ``. `source()` is `None` | F2, F3 | A |
| 22 | The texts `port = 8080`; `max_steps = 2\ntls = "/x"\n`; `[tokens]\na = "b"\n`; `heartbeat = "http://x"`; `Socket = "/x"`; `max-steps = 2`; two spaces and then `"log level" = "info"` | `load` of each | `ConfigError::File` with a message that contains `unknown field` and the key between grave accents: `port`, `tls`, `tokens`, `heartbeat`, `Socket`, `max-steps`, `log level`. The places: line 1 column 1; line 2 column 1; line 1 column 2; line 1 column 1; line 1 column 1; line 1 column 1; line 1 column 3 | F2, F3 | A |
| 23 | The texts `socket = 5`; `path = ["/a"]`; `max_steps = "8"`; `max_steps = 8.0`; `max_steps = true`; `keep_logs = 30`; `log_level = 1`; `max_size_mb = "1"`; `spaces_root = { a = 1 }`; `keep_runs = 1979-05-27`. Also `[socket]\nx = 1\n` | `load` of each | `ConfigError::File` at line 1 and the column of the value: 10, 8, 13, 13, 13, 13, 13, 15, 15, 13. The last text gives `ConfigError::File`; its place is not checked | F2, F3, F4 | A |
| 24 | The texts `spaces_root = ` with nothing after it; `socket = "/a"\nsocket = "/b"\n`; `max_steps = 2\nsocket = /x\n`; `max_steps = 2\n\n= 1\n`; `max_steps = 2\nsocket = "/x\n`, whose string is not closed; `max_steps 2` | `load` of each | `ConfigError::File` with the line 1, 2, 2, 3, 2, 1. The column is not checked | F2, F3 | A |
| 25 | The text `"a\nb\u0000c" = 1`, in which the key is a TOML string with the two escapes written out | `load` | `ConfigError::File` whose message holds no control character and contains ``unknown field `a b c` `` | F3 | A |
| 26 | The text `max_steps = 99999999999999999999` | `load` | An error that is `ConfigError::File` or `ConfigError::Value` | F4 | A |

## Values in the main file

Every case loads with `[HOME]`, except case 28.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | `f = file("spaces_root = \"/x\"\n  data_root = \"data\"\n")`. Then, for each of `spaces_root`, `apps_root`, `data_root`, `socket`, the texts `<setting> = <literal>` with the TOML literals `"data"`, `"~/pero"`, `'./x'`, `""`, `"/x\ny"`, `"\u0000"`, `"x\ty"`, `"/a\u007Fb"`, `"/a\u0085b"`, the escapes written out | `Config::load(Some(&f), …)`; `load` of each text | The file `f`: `ConfigError::Value` with `data_root`, `ValueOrigin::File` with the path of `f`, line 2, column 15, and `ValueError::NotAbsolute { value: "data" }`; its text is `the setting data_root is not valid in the configuration file <path>, line 2, column 15` and its chain goes on with `: "data" is not an absolute path`. The texts: `ConfigError::Value` with the setting, the origin at line 1 and the column of the value, and in the order of the literals `NotAbsolute` with `data`, with `~/pero` and with `./x`; `Empty`; `ControlCharacter` with the value that holds the line feed, with the value that is one NUL, with `x`, a tab and `y` (the control character is reported before the missing `/`), with the value that holds U+007F and with the one that holds U+0085 | V1, V2 | A |
| 28 | The text `spaces_root = "/x//y/../z/"\napps_root = "/ with space "\ndata_root = "/dünï"\nsocket = "/"\npath = "bin:./x::"\n` | `load(text, [])` | The five values are exactly those texts: `/x//y/../z/`, `/ with space `, `/dünï`, `/`, `bin:./x::` | V2, V3, R5 | A |
| 29 | The texts `path = " "`; `path = ""`; `path = "/a\tb"`, the escape written out | `load` of each | The first gives a `path()` of one space. The second is `ConfigError::Value` for `path` with `Empty`, the third with `ControlCharacter` and the value with the tab | V3 | A |
| 30 | For each of `max_steps` and `max_size_mb`, the texts `<setting> = <n>` with n equal to `1`, `4294967295`, `+7`, `0x10`, `1_000`, `0`, `-3`, `4294967296` | `load` of each | The first five give 1, 4 294 967 295, 7, 16 and 1000. The last three are `ConfigError::Value` with the setting, the origin at line 1 and the column of the value, and `NotACount` with the value `0`, `-3` and `4294967296` | V4, F4 | A |
| 31 | For each of `keep_logs` and `keep_runs`, the texts `<setting> = "<t>"` | `load` with t equal to `30d`, `36h`, `90m`, `45s`, `1s`; to `0d`, `0s`, `000m`; to `30 days`, `1w`, the empty text, `1.5h`, `30`, `d`, and `30d` after a space; to `99999999999999999999d` | The first five give `Some(secs(…))` with 2 592 000, 129 600, 5400, 45 and 1. The next three are `ValueError::ZeroDuration` with the text. The next seven are `ValueError::Duration(DurationError::Malformed { value })` with the text. The last is `ValueError::Duration(DurationError::TooLarge { value })`. For `keep_logs = "0d"` the chain ends with `line 1, column 13: the duration "0d" is zero: leave the setting out for no rule`, and for `keep_logs = "30 days"` with `line 1, column 13: duration "30 days" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d` | V5 | A |
| 32 | The texts `log_level = "<t>"` | `load` with t equal to `error`, `warn`, `info`, `debug`, `trace`; to `INFO`, `warning`, `off`, the empty text, `info` after a space, `Info` | The first five give the five levels. The others are `ConfigError::Value` for `log_level` with `ValueError::LogLevel(LogLevelError::Unknown { value })` with the text | V6 | A |

## Variables

Every case has no main file and has `HOME`, unless it says otherwise.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | None | `Config::load(None, …)` with `PERO_DAEMON_SOCKT=/x`. With each of `PERO_DAEMON_PORT`, `PERO_DAEMON_`, `PERO_DAEMON_socket`, `PERO_DAEMON_SOCKET_`, `PERO_DAEMON_TLS_CERT`, `PERO_DAEMON_HEARTBEAT` set to `1`. With `PERO_DAEMON_ZZZ`, `PERO_DAEMON_PORT` and `PERO_DAEMON_SOCKT` together, given in that order. With a variable whose name is the bytes `PERO_DAEMON_\xff` | `ConfigError::UnknownVariable` with the name; for the first the text is `the environment variable PERO_DAEMON_SOCKT names no setting`. With the three together the name is `PERO_DAEMON_PORT`. For the last the name is `PERO_DAEMON_\u{fffd}` | E2 | A |
| 34 | None | `Config::load(None, …)` with `HOME` and `PERO_DAEMON_SOCKT` set to the empty text, `PERO_SOCKET=x`, `pero_daemon_socket=x`, `XPERO_DAEMON_SOCKET=x`, `PERO_TEST_CLOCK=/c`, `PERO_ACCEPTANCE_CANARY=1`, `PATH=/nope`, `PERO_DAEMON=x` | A `Config` equal to that of case 5 | E1, E2 | A |
| 35 | None | For each of the first four settings, its variable set to `data`, to `/x\ny` with a line feed, to `~/x`, and to `BAD`. Then `PERO_DAEMON_PATH` set to `/a`, a tab and `b`, and to `bin` | `ConfigError::Value` with the setting, `ValueOrigin::Variable` with its variable, and `NotAbsolute`, `ControlCharacter`, `NotAbsolute` with the value, and `NotUtf8`. For `PERO_DAEMON_DATA_ROOT=data` the text is `the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT` and the chain goes on with `: "data" is not an absolute path`. The `path` with the tab is `ControlCharacter`; `bin` is accepted and `path()` is `bin` | V1, V2, V3, V7 | A |
| 36 | None | `PERO_DAEMON_MAX_STEPS`, and then `PERO_DAEMON_MAX_SIZE_MB`, set to `8`, `008`, `4294967295`, `1`; to `0`, `000`, `+8`, `-1`, `8` before a space, `8` after a space, `1_000`, `0x10`, `8.0`, `eight`, `4294967296`, `99999999999999999999`, and the one character U+0663 | The first four give 8, 8, 4 294 967 295 and 1. The others are `ConfigError::Value` with `NotACount` and the text as given. For `PERO_DAEMON_MAX_STEPS=+8` the chain is `the setting max_steps is not valid in the environment variable PERO_DAEMON_MAX_STEPS: "+8" is not a whole number from 1 to 4294967295` | V4 | A |
| 37 | None | `PERO_DAEMON_KEEP_LOGS`, and then `PERO_DAEMON_KEEP_RUNS`, set to `36h`, to `0s`, to `1w`. `PERO_DAEMON_LOG_LEVEL` set to `debug` and to `loud` | `Some(secs(129_600))`; `ZeroDuration` with `0s`; `Duration(DurationError::Malformed)` with `1w`. The level `Debug`; for `loud` the chain is `the setting log_level is not valid in the environment variable PERO_DAEMON_LOG_LEVEL: "loud" is not a log level: expected error, warn, info, debug or trace` | V5, V6 | A |
| 38 | `a` is built from `HOME=/h`, `PERO_DAEMON_SOCKET=/s`, `PERO_CONFIG=/c`, `OTHER_NAME=dropped-value`, and `PERO_DAEMON_PATH` with the empty text. `b` is built from `PERO_CONFIG=/c`, `PERO_DAEMON_SOCKET=/first`, `PERO_DAEMON_SOCKET=/s`, `HOME=/h`, `OTHER=x`, and a pair whose name is the bytes `X\xff` | Compare; print `a` with `{:?}`. Build one from no pairs; one from `PERO_DAEMON_SOCKET=/s` followed by `PERO_DAEMON_SOCKET` with the empty text; one from `PERO_DAEMON_FOO=1` | `a == b`. The `Debug` text of `a` contains neither `OTHER_NAME` nor `dropped-value`. The one from no pairs and the one whose socket was emptied equal `Environment::default()`; the one with `PERO_DAEMON_FOO` does not | E1 | A |

## The order of the checks

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 39 | None | (a) `load("socket = \"rel\"\nsockt = 1\n", [("PERO_DAEMON_SOCKT", "x")])`. (b) `load("socket = \"rel\"\nspaces_root = \"rel\"\n", [HOME])`. (c) `load("log_level = \"x\"\nmax_steps = 0\n", [HOME])`. (d) `load("socket = \"rel\"", [("PERO_DAEMON_SOCKT", "x")])`. (e) `load("socket = \"rel\"", [HOME, ("PERO_DAEMON_SOCKET", "/ok")])`. (f) `Config::load(None, …)` with `PERO_DAEMON_SOCKT=x` and `PERO_DAEMON_SOCKET=rel`. (g) with `PERO_DAEMON_LOG_LEVEL=x` and `PERO_DAEMON_APPS_ROOT=rel`. (h) with `PERO_DAEMON_LOG_LEVEL=x` alone, without `HOME`. (i) with `PERO_DAEMON_SPACES_ROOT=/a` and `PERO_DAEMON_DATA_ROOT=/a`, without `HOME`. (j) with `HOME`, the spaces root `/a`, the apps root `/a/b` and the data root `/a`. (k) `Config::load(Some(missing), &env([("PERO_DAEMON_SOCKT", "x")]))` | (a) `File`. (b) `Value` for `spaces_root` with an origin in the file: table order, not the order of the file. (c) `Value` for `max_steps` in the file. (d) `Value` for `socket` in the file. (e) `Value` for `socket` in the file, although a variable overrides it. (f) `UnknownVariable`. (g) `Value` for `apps_root` with the origin of a variable. (h) `Value` for `log_level`. (i) `NoHome` for `apps_root`. (j) `Overlap` for `spaces_root`. (k) `Read` | G1, V1 | A |

## The roots

`at(data, spaces, apps)` stands for `Config::load(None, …)` with the three roots in their variables and `PERO_DAEMON_SOCKET=/s`, without `HOME`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | None | `at("/srv/pero", "/srv/pero/spaces", "/apps")`; `at("/srv/pero", "/srv/pero", "/apps")`; `at("/srv/pero/spaces/data", "/srv/pero/spaces", "/apps")`; `at("/srv/pero", "/spaces", "/srv/pero/apps")`; `at("/srv/pero/", "/spaces", "/srv//pero/.")`; `at("/srv/apps/data", "/spaces", "/srv/apps")`; `at("/srv/pero", "/srv/pero/spaces", "/srv/pero/apps")`; `at("/", "/spaces", "/apps")`; `at("/data", "/", "/apps")`. Then `Config::load(None, …)` with `HOME` and `PERO_DAEMON_DATA_ROOT=/home/alice/.pero`, and with `HOME` and `PERO_DAEMON_SPACES_ROOT=/home/alice/.pero/data/spaces` | Each is `ConfigError::Overlap`. The setting is, in order: `spaces_root`, `spaces_root`, `spaces_root`, `apps_root`, `apps_root`, `apps_root`, `spaces_root`, `spaces_root`, `spaces_root`, `spaces_root`, `spaces_root`. The first has `data_root` `/srv/pero` and `path` `/srv/pero/spaces`, and the text `the data root /srv/pero and the folder /srv/pero/spaces of the setting spaces_root overlap: neither may be the other or lie inside it`. The fifth has `data_root` `/srv/pero/` and `path` `/srv//pero/.`, as they were given | O1 | A |
| 41 | None | `at("/srv/pero/data2", "/srv/pero/data", "/srv/pero/dat")`; `at("/srv/pero/data", "/srv/pero/spaces", "/srv/pero/spaces")`; `at("/srv/pero/data", "/srv/pero/spaces", "/srv/pero/spaces/apps")`; `at("/srv/pero/data", "/srv/pero/apps/spaces", "/srv/pero/apps")`. The roots `/d`, `/s`, `/a` with the socket `/d/pero.sock`, and with the socket `/s` | Each succeeds | O1, O2 | A |
| 42 | A temporary folder `t` with a folder `real` and a symbolic link `link` to it | `at("/srv/pero/data", "/srv/pero/data/../spaces", "/apps")`; `at("/srv/x/../pero", "/srv/pero/spaces", "/apps")`; `at("<t>/link/data", "<t>/real", "/q/apps")` | The first is `Overlap` for `spaces_root`. The second and the third succeed, and the third returns both roots as they were given: the texts are compared and no link is followed | O1 | A |
| 43 | The pairs `PERO_DAEMON_DATA_ROOT=/a`, `PERO_DAEMON_SPACES_ROOT=/a`, `PERO_DAEMON_APPS_ROOT=/q`, `PERO_DAEMON_SOCKET=/s` | `Config::load(None, …)` and `ClientConfig::load(None, …)` | The first is `Overlap` for `spaces_root`. The second succeeds with the socket `/s` | O3 | A |

## The client

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | `f = file("socket = \"/f/pero.sock\"\nlog_level = \"warn\"\n")` | `ClientConfig::load(Some(&f), &Environment::default())`; the same with `PERO_DAEMON_SOCKET=/e/pero.sock` and `PERO_DAEMON_LOG_LEVEL=error`; `ClientConfig::load(None, &env([("PERO_CONFIG", f)]))`; `ClientConfig::load(None, &env([HOME]))` | `/f/pero.sock`, `Warn` and the path of `f`. Then `/e/pero.sock` and `Error`. Then `/f/pero.sock`. Then `/home/alice/.pero/data/pero.sock`, `Info` and no file | C2, R1, R6 | A |
| 45 | `d = file("data_root = \"/fd\"")` | `ClientConfig::load(None, …)` with `Environment::default()`; with `HOME=rel` and `PERO_DAEMON_SOCKET=/s`; with `PERO_DAEMON_DATA_ROOT=/d` alone; with `HOME` and `PERO_DAEMON_DATA_ROOT=/d/`. `ClientConfig::load(Some(&d), …)` with `Environment::default()`, and with `PERO_DAEMON_DATA_ROOT=/ed`. `Config::load(Some(&d), &env([HOME]))` | `ConfigError::NoHome { setting: "socket", variable: "PERO_DAEMON_SOCKET" }`. Then success with `/s`. Then the sockets `/d/pero.sock`, `/d/pero.sock`, `/fd/pero.sock`, `/ed/pero.sock`. The `Config` has the socket `/fd/pero.sock` | C2, R4 | A |
| 46 | Files with `spaces_root = "rel"` and with `sockt = 1`; a path `missing` | Call both loads with the same arguments: `FIVE` with each of the two files; `FIVE` with `missing`; `FIVE` and no file with one more pair, `PERO_DAEMON_MAX_STEPS=abc`, `PERO_DAEMON_SOCKT=x` or `PERO_DAEMON_KEEP_LOGS=0d`; and `FIVE` in which the data root is `rel` | Both loads fail, and the `{:?}` texts of their two errors are equal. The variants are `Value`, `File`, `Read`, `Value`, `UnknownVariable`, `Value`, `Value` | C1, V1 | A |
| 47 | None | Both loads with `file(FULL)` and no pairs; with `file(FULL)`, `PERO_DAEMON_SOCKET=/e/s` and `PERO_DAEMON_LOG_LEVEL=trace`; with an empty file and `HOME` | Both succeed, and `file()`, `socket()` and `log_level()` of the two are equal | C3 | A |

## General

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 48 | A temporary folder `t` with `pero.toml` holding `max_steps = 2`; the environment is `HOME=<t>` | Load twice; replace the file by one with `max_steps = 5`; load again | The first two results are equal, with 2 steps. The third has 5 steps | G3 | A |
| 49 | The folder of case 48 after its three loads, and after a `ClientConfig::load` with the same arguments | List the folder. Then `Config::load(None, …)` with the roots `/nonexistent/s`, `/nonexistent/a`, `/nonexistent/d` and the socket `/nonexistent/p.sock` | The folder holds `pero.toml` and nothing else: no `.pero` was created. The load succeeds and returns the four paths | G2 | A |
| 50 | `HOME` | `PERO_DAEMON_MAX_SIZE_MB` set to `1`, `20480` and `4294967295` | `max_size_bytes()` is `Some(1_048_576)`, `Some(21_474_836_480)` and `Some(4_503_599_626_321_920)` | R5 | A |
| 51 | None | For each of the five levels: `as_str()`, `to_string()` and the parse of that text. Compare neighbours. Parse `Info` | The texts are `error`, `warn`, `info`, `debug`, `trace`, and each parses back to its level. `Error < Warn < Info < Debug < Trace`. `Info` gives `Err(LogLevelError::Unknown { value: "Info" })` | L1, L2 | A |
| 52 | The failing loads, with `HOME` unless the row says otherwise: the path `odd` of case 20; `missing`; `bad.toml` of case 19; a folder; the texts `sockt = 1`, `"a\nb" = 1`, `socket = "/x` with the string not closed, `socket = "/a"\nsocket = "/b"\n`, `max_steps = "8"`, `socket = "/x\ny"`, `data_root = "data"`, `max_steps = 0`, `keep_logs = "0d"`, `keep_runs = "1w"`, `log_level = "loud\u0007"`, the escapes written out; the variables `PERO_DAEMON_SOCKT=x`, `PERO_DAEMON_SOCKET` with a line feed in `/x\ny`, `PERO_DAEMON_PATH` with a NUL between `a` and `b`, `PERO_DAEMON_MAX_STEPS` equal to `1` and a line feed, `PERO_DAEMON_KEEP_LOGS` equal to `1`, a tab and `d`, `PERO_DAEMON_LOG_LEVEL` with a carriage return in the middle of `info`, `PERO_DAEMON_SOCKET=BAD`; `Environment::default()`; `PERO_DAEMON_DATA_ROOT=/home/alice/.pero` | Build the chain of each error | Each of the 24 loads fails. No chain holds a control character, every chain starts with a lower-case letter, and none ends with a full stop | G5 | A |
| 53 | The texts: a byte order mark and then `max_steps = 2`; `max_steps = 2\r\nlog_level = "x"\r\n`; `[`; one NUL; `a = [[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]`; `x = '''`; the one character U+2028; `max_steps = 1e5`; `max_steps = +inf`; `[[socket]]`; `socket.a = 1`; `"" = 1`. Also `path = "<200 000 times the letter a>"` | Both loads of each text, with `HOME` | Every call returns, with a value or an error; nothing panics. The second text gives `ConfigError::Value` with an origin at line 2, column 13. The long text is accepted, and `path()` has 200 000 characters | G4, F3 | A |
| 54 | `line` is the TOML text `path = "/a b/\"q\"\\:/usr/bin"`, in which the string holds two escaped quotes and one escaped backslash, ended by a line feed. `existing` is `# my settings\nmax_steps = 4\nkeep_runs = "90d"\n` | `load(line, [HOME])`; `load("path = '/opt/x y:/usr/bin'", [HOME])`; `load(line + existing, [HOME])`; `load("path = \"/a\"\npath = \"/b\"\n", [HOME])` | `path()` is `/a b/"q"\:/usr/bin`, with one backslash, and the steps are 8. Then `path()` is `/opt/x y:/usr/bin`. Then the same `path()` as the first, 4 steps and `keep_runs()` equal to `Some(secs(7_776_000))`. The last, a file that already had a `path`, is `ConfigError::File` at line 2 | I1, I2, F2 | A |
| 55 | The files below `crates/pero-config/src`, found from the root of the workspace | Read every file with the ending `.rs`, in every folder below it, line by line | At least one file is found. No line contains one of the texts `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var`, `env::remove_var`, `target_os`, except a line whose first characters after the white space are `//` | W4, E3 | A |

## Unit tests: kind U, written by the developer

The crate is a library whose whole behaviour is reached through its public interface, so the cases above are acceptance tests. The developer adds unit tests for what is private.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 56 | The function that turns a byte offset of a text into a line and a column | Call it for the offset 0; for an offset on the second line after a line with the two-byte character `ü`; for an offset after `ü` on the same line; for a text with `\r\n` line ends; for the length of the text | Line 1, column 1; the column on the second line counts from 1 again; after `ü` the column is one more than before it, not two; with `\r\n` the line numbers are those of the line feeds; the offset at the end gives a place and no panic | F3 | U |
| 57 | The checks of the five kinds of value, as functions on a text | Call each with the values of cases 27 to 32 and 35 to 37 that a variable cannot carry or that are cheaper to try here: a text with every control character from U+0000 to U+001F, U+007F and U+0080 to U+009F in turn; `u32::MAX` and `u32::MAX + 1` as texts and as integers; `i64::MIN` and `i64::MAX` as integers | Every control character is refused as `ControlCharacter`; the limits of a count are exact; `i64::MIN` is `NotACount` with the value `-9223372036854775808` | V2, V3, V4 | U |
| 58 | The function that joins the socket name to a data root, and the one that reads the home folder | Data roots `/d`, `/d/`, `/d//`, `/`; `HOME` equal to `/`, `//`, `/h/` | `/d/pero.sock` three times and `/pero.sock`; the home folders give the default data roots `/.pero/data`, `/.pero/data` and `/h/.pero/data` | R2 | U |

## Commands: kind C

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 59 | The task worktree, with the acceptance tests of step 2a | `scripts/check.sh` | It exits with 0 | W1 | C |
| 60 | The task worktree | `git diff --name-only main...HEAD` | Every path is one that section 9 of the specification lists | W3 | C |
| 61 | The task worktree | `git diff main...HEAD -- Cargo.lock` | The only changes are lines in the dependency lists of the packages `pero-config` and `pero-acceptance`; no `[[package]]` entry is added | W2 | C |
| 62 | The task worktree, built | `cargo tree -p pero-config -e normal --depth 1` | The direct dependencies are `pero-contracts`, `serde`, `thiserror` and `toml`, or fewer | W2 | C |

## Review: kind R

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | The diff | Read `crates/pero-config/src/lib.rs` | No module is public. The names exported from the crate root are exactly those of sections 5.4 and 5.5. The type that the main file is read into is private and has `#[serde(deny_unknown_fields)]`. The crate documentation says what this task built and that 131 owns the spaces and 132 the secrets | Section 4, F2, 5.4 | R |
| 64 | The diff | Read the code of the two loads | A load opens at most one file, the main file, and reads it once, with one call; it calls nothing that asks about a file or a folder, such as `exists`, `metadata` or `canonicalize`; it writes nothing; it keeps nothing in a `static`. Nothing reads the environment, the user or the current directory of the process. The functions are not `async`, and the crate does not name Tokio | E3, G2, G3 | R |
| 65 | The diff | Read the public items | Every public item has a documentation comment with the meaning that section 5 gives it. No error enum is `#[non_exhaustive]`. No message holds the text of the TOML reader’s drawing: `ConfigError::File` is built from `message()` and the place, not from the `Display` of the reader’s error | W5, 5.5, F3 | R |
| 66 | The diff | Read the code outside the tests | No `unwrap`, `expect`, `panic!` or indexing that can fail on the bytes of a file, a path or a variable; no printing | G4 | R |
| 67 | The diff | Read `crates/pero-config/Cargo.toml` | The dependencies are those of section 8, each with `workspace = true`, and none that the code does not use | W2 | R |

## Coverage

| Statement | Cases |
| --- | --- |
| E1 | 15, 16, 34, 38 |
| E2 | 33, 34 |
| E3 | 7, 55, 64 |
| P1 | 16 |
| P2 | 20 |
| P3 | 18 |
| P4 | 17 |
| P5 | 19 |
| F1 | 12 |
| F2 | 21, 22, 23, 24, 54, 63 |
| F3 | 21, 22, 23, 24, 25, 53, 56, 65 |
| F4 | 23, 26, 30 |
| V1 | 27, 35, 39, 46 |
| V2 | 27, 28, 35, 57 |
| V3 | 28, 29, 35, 57 |
| V4 | 30, 36, 57 |
| V5 | 31, 37 |
| V6 | 32, 37 |
| V7 | 35 |
| R1 | 5, 10, 11, 13, 14, 15, 44 |
| R2 | 5, 6, 7, 9, 58 |
| R3 | 7, 8 |
| R4 | 8, 10, 45 |
| R5 | 9, 11, 28, 50 |
| R6 | 5, 11, 18, 44 |
| O1 | 40, 41, 42 |
| O2 | 41 |
| O3 | 43 |
| C1 | 46 |
| C2 | 9, 10, 44, 45 |
| C3 | 47 |
| G1 | 39 |
| G2 | 49, 64 |
| G3 | 48, 64 |
| G4 | 53, 66 |
| G5 | 3, 52 |
| L1, L2 | 51 |
| T1 | 4 |
| T2 | 1 |
| I1, I2 | 54 |
| W1 | 59 |
| W2 | 61, 62, 67 |
| W3 | 60 |
| W4 | 55 |
| W5 | 65 |
| Sections 5.4 and 5.5 | 1, 2, 3, 63, 65 |

Two things that no automated test can check, and who checks them: that no file at a usual place in the current directory or in `/etc/pero` is read (P4; case 17 covers the home folder, case 64 the rest), and that nothing is kept between two loads beyond what case 48 sees (G3; case 64).
