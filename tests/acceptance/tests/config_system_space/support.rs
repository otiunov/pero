//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code, so nothing here comes from the helpers of another target.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use pero_config::{
    Config, Environment, Pool, PoolOwner, SYSTEM_SPACE, Space, Spaces, SystemSpaceError,
    SystemValues,
};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName};
use pero_contracts::{Duration, SpaceName};
use tempfile::TempDir;

// ---------------------------------------------------------------------------------------------
// Texts of the test cases
// ---------------------------------------------------------------------------------------------

/// `MAIN` of the test cases: a main file that sets every value of the daemon that a space
/// sees.
pub const MAIN: &str = r#"timezone = "Europe/Berlin"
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
"#;

/// The space file of `team` in `BASE`. Nothing is at the path of its secrets file, and no
/// test reads it.
pub const TEAM: &str = r#"secrets_file = "/s/team.env"

[vars]
A = "t"

[pools]
db = 2

[access.users]
alice = "member"

[access.groups]
eng = "reader"
"#;

/// The zone of `MAIN`.
pub const BERLIN: &str = "Europe/Berlin";

/// Fails the test with a message that names the cause when the time zone database of the
/// machine does not have the zone of `MAIN` (specification, T3). A test that gives that zone
/// to a load or to an addition and expects it to exist calls this first: without the
/// database such a call is refused with `UnknownTimeZone`, which says nothing about the code
/// under test.
pub fn require_the_zone_database() {
    if let Err(error) = jiff::tz::TimeZone::get(BERLIN) {
        panic!(
            "the time zone database of this machine does not have the zone {BERLIN} ({error}): \
             the acceptance tests of 142-config-system-space need it, on Linux from the package \
             tzdata"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// A space name of a test.
pub fn space_name(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// `SYS`: the space name `system`, built from the constant of the crate.
pub fn sys() -> SpaceName {
    space_name(SYSTEM_SPACE)
}

/// A variable name of a test.
pub fn var(name: &str) -> VarName {
    match VarName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a variable that cannot exist: {error}"),
    }
}

/// A secret name of a test. No test gives a secret a value.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// A pool name of a test.
pub fn pool_name(name: &str) -> PoolName {
    match PoolName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a pool that cannot exist: {error}"),
    }
}

/// Variables as `Space::vars()` returns them.
pub fn var_map(entries: &[(&str, &str)]) -> BTreeMap<VarName, String> {
    entries
        .iter()
        .map(|(name, value)| (var(name), (*value).to_owned()))
        .collect()
}

/// Pools of the daemon as `Space::pools()` returns them: each with the owner `Daemon` and
/// its limit.
pub fn daemon_pools(entries: &[(&str, u32)]) -> BTreeMap<PoolName, Pool> {
    entries
        .iter()
        .map(|(name, limit)| {
            let pool = Pool {
                owner: PoolOwner::Daemon,
                limit: *limit,
            };
            (pool_name(name), pool)
        })
        .collect()
}

/// `HOOK(run)`: the command with this `run`, the `timeout` 1 minute, no `workdir` and no
/// secret.
pub fn hook(run: &str) -> Hook {
    Hook {
        workdir: None,
        run: run.to_owned(),
        timeout: Some(Duration::from_secs(60)),
        secrets: Vec::new(),
    }
}

/// `NONE`: `SystemValues::default()`.
pub fn none() -> SystemValues {
    SystemValues::default()
}

/// Pairs of texts as the `vars` of a `SystemValues`.
pub fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// `VARS(pairs)`: `NONE` with these pairs as `vars`.
pub fn vars(of: &[(&str, &str)]) -> SystemValues {
    SystemValues {
        vars: pairs(of),
        ..none()
    }
}

/// `FAILED(commands)`: `NONE` with these commands as `notify_failed`.
pub fn failed(commands: &[Hook]) -> SystemValues {
    SystemValues {
        notify_failed: commands.to_vec(),
        ..none()
    }
}

/// `RECOVERED(commands)`: `NONE` with these commands as `notify_recovered`.
pub fn recovered(commands: &[Hook]) -> SystemValues {
    SystemValues {
        notify_recovered: commands.to_vec(),
        ..none()
    }
}

/// The recovered command of `VALUES`: `tell ok` in `./w`, with the `timeout` 1 second and
/// the one secret `CHAT_TOKEN`.
pub fn tell_ok() -> Hook {
    Hook {
        workdir: Some("./w".to_owned()),
        run: "tell ok".to_owned(),
        timeout: Some(Duration::from_secs(1)),
        secrets: vec![secret("CHAT_TOKEN")],
    }
}

/// `VALUES`: the example of an addition.
pub fn values() -> SystemValues {
    SystemValues {
        vars: pairs(&[
            ("PERO_EXE", "/opt/pero/bin/pero"),
            ("B", ""),
            ("A", " x $y 'z' "),
        ]),
        notify_failed: vec![hook("tell failed"), hook("a\nb")],
        notify_recovered: vec![tell_ok()],
    }
}

/// The `vars()` of the system space that was added with `VALUES`.
pub fn vars_of_values() -> BTreeMap<VarName, String> {
    var_map(&[
        ("A", " x $y 'z' "),
        ("B", ""),
        ("PERO_EXE", "/opt/pero/bin/pero"),
    ])
}

// ---------------------------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------------------------

/// Creates a folder with the folders above it.
pub fn make_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path:?}: {error}");
    }
}

/// Writes a file with these bytes.
pub fn write_file(path: &str, bytes: impl AsRef<[u8]>) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path:?}: {error}");
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// A path as text.
pub fn text_of(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text.to_owned(),
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

// ---------------------------------------------------------------------------------------------
// A case: `TMP`, `T`, `CFG` and `LOAD`
// ---------------------------------------------------------------------------------------------

/// A case of the test cases: the temporary folder `TMP` with the folders `T/conf`,
/// `T/conf/spaces.d` and `T/spaces` and the main file `T/conf/pero.toml`, which is empty.
/// Nothing is at `T/apps` and at `T/data`. The folder is removed when the value is dropped.
pub struct Case {
    t: String,
    _guard: TempDir,
}

impl Case {
    /// A new case.
    pub fn new() -> Case {
        let guard = match tempfile::tempdir() {
            Ok(guard) => guard,
            Err(error) => panic!("cannot create a temporary folder: {error}"),
        };
        let case = Case {
            t: text_of(guard.path()),
            _guard: guard,
        };
        make_folder(&case.at("conf/spaces.d"));
        make_folder(&case.at("spaces"));
        case.main("");
        case
    }

    /// `T/<rest>`.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.t)
    }

    /// The path of the main file, `T/conf/pero.toml`.
    pub fn main_file(&self) -> String {
        self.at("conf/pero.toml")
    }

    /// Replaces the text of the main file.
    pub fn main(&self, text: &str) {
        write_file(&self.main_file(), text);
    }

    /// Writes the space file `T/conf/spaces.d/<name>.toml`.
    pub fn space_file(&self, name: &str, text: &str) {
        write_file(&self.at(&format!("conf/spaces.d/{name}.toml")), text);
    }

    /// Creates folders of these names in `T/spaces`.
    pub fn folders(&self, names: &[&str]) {
        for name in names {
            make_folder(&self.at(&format!("spaces/{name}")));
        }
    }

    /// The pairs of `CFG(more)`: the three roots below `T`, and `more`. A pair of `more`
    /// takes the place of a pair with the same name, so no name comes twice.
    fn daemon_pairs(&self, more: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut all = vec![
            ("PERO_DAEMON_SPACES_ROOT".to_owned(), self.at("spaces")),
            ("PERO_DAEMON_APPS_ROOT".to_owned(), self.at("apps")),
            ("PERO_DAEMON_DATA_ROOT".to_owned(), self.at("data")),
        ];
        for (name, value) in more {
            all.retain(|(known, _)| known != name);
            all.push(((*name).to_owned(), (*value).to_owned()));
        }
        all
    }

    /// `CFG(more)`: `Config::load` of the main file as it is at this moment, which must be
    /// `Ok`.
    pub fn cfg(&self, more: &[(&str, &str)]) -> Config {
        let environment = Environment::new(self.daemon_pairs(more));
        match Config::load(Some(Path::new(&self.main_file())), &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the test is refused: {error:?}"),
        }
    }

    /// The configuration of case 7: `Config::load(None, …)` with the three roots of `CFG`.
    pub fn cfg_without_a_main_file(&self) -> Config {
        let environment = Environment::new(self.daemon_pairs(&[]));
        match Config::load(None, &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the test is refused: {error:?}"),
        }
    }
}

/// `LOAD(c)`: `Spaces::load(&c)`, which must be `Ok`.
pub fn load(config: &Config) -> Spaces {
    match Spaces::load(config) {
        Ok(spaces) => spaces,
        Err(error) => panic!("the spaces of the test are refused: {error:?}"),
    }
}

/// `BASE` of the test cases.
pub struct Base {
    pub case: Case,
    /// `C`: `CFG([])`.
    pub c: Config,
    /// `S`: `LOAD(C)`, with the spaces `ops`, `team` and `zeta`.
    pub s: Spaces,
}

/// `BASE`, behind the zone helper: `MAIN` as the main file, the folders `T/spaces/ops` and
/// `T/spaces/zeta`, and the space file of `team`.
pub fn base() -> Base {
    require_the_zone_database();
    let case = Case::new();
    case.main(MAIN);
    case.folders(&["ops", "zeta"]);
    case.space_file("team", TEAM);
    let c = case.cfg(&[]);
    let s = load(&c);
    assert_eq!(names(&s), ["ops", "team", "zeta"], "the spaces of BASE");
    Base { case, c, s }
}

// ---------------------------------------------------------------------------------------------
// The call and its answers
// ---------------------------------------------------------------------------------------------

/// `ADDED(s, c, v)`: a clone of `s` on which `add_system(&SYS, &c, &v)` returned `Ok(())`.
#[track_caller]
pub fn added(spaces: &Spaces, config: &Config, values: &SystemValues) -> Spaces {
    let mut clone = spaces.clone();
    match clone.add_system(&sys(), config, values) {
        Ok(()) => clone,
        Err(error) => panic!("expected the addition to succeed, got {error:?}"),
    }
}

/// `REFUSED(s, name, c, v)`: calls `add_system(&name, &c, &v)` on a clone of `s`, fails the
/// test on an `Ok`, asserts that the clone is equal to `s` (the statement A5) and returns
/// the error.
#[track_caller]
pub fn refused(
    spaces: &Spaces,
    name: &SpaceName,
    config: &Config,
    values: &SystemValues,
) -> SystemSpaceError {
    refused_and_left(spaces, name, config, values).0
}

/// `REFUSED(s, name, c, v)` with the clone that the call was made on, for a case that looks
/// at what the refused call left behind.
#[track_caller]
pub fn refused_and_left(
    spaces: &Spaces,
    name: &SpaceName,
    config: &Config,
    values: &SystemValues,
) -> (SystemSpaceError, Spaces) {
    let mut clone = spaces.clone();
    match clone.add_system(name, config, values) {
        Ok(()) => panic!(
            "expected the addition under the name {name} to be refused, and it returned Ok; the \
             spaces are now {:?}",
            names(&clone)
        ),
        Err(error) => {
            assert_eq!(
                &clone, spaces,
                "a refused call changed the spaces; the error is {error:?}"
            );
            (error, clone)
        }
    }
}

/// The space of this name, which must be there.
#[track_caller]
pub fn space<'a>(spaces: &'a Spaces, name: &str) -> &'a Space {
    match spaces.get(&space_name(name)) {
        Some(space) => space,
        None => panic!(
            "there is no space {name}; the spaces are {:?}",
            names(spaces)
        ),
    }
}

/// “The system space” of a case: `get(&SYS)`, which must be `Some`.
#[track_caller]
pub fn system(spaces: &Spaces) -> &Space {
    match spaces.get(&sys()) {
        Some(space) => space,
        None => panic!(
            "there is no system space; the spaces are {:?}",
            names(spaces)
        ),
    }
}

/// The names of `all()`, in its order.
pub fn names(spaces: &Spaces) -> Vec<&str> {
    spaces
        .all()
        .iter()
        .map(|space| space.name().as_str())
        .collect()
}

/// `CHAIN(e)`: the message of `e` and of every source behind it, joined by a colon and a
/// space.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// Whether a text holds a control character: a character for which `char::is_control` is
/// true.
pub fn has_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

/// What the statement C9 asks of a message or a chain: it starts in lower case, does not end
/// with a full stop and is one line without a control character.
#[track_caller]
pub fn assert_one_plain_line(text: &str) {
    assert!(
        text.chars().next().is_some_and(char::is_lowercase),
        "{text:?} does not start in lower case"
    );
    assert!(!text.ends_with('.'), "{text:?} ends with a full stop");
    assert!(!has_control(text), "{text:?} holds a control character");
}
