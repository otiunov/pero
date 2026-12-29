//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fmt::Debug;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use pero_config::{
    ClientConfig, Config, ConfigError, Environment, IgnoredFolder, IgnoredReason, Pool, PoolOwner,
    Space, Spaces, ValueError, ValueOrigin,
};
use pero_contracts::api::ManagedBy;
use pero_contracts::workflow::{EnvNameError, Hook, PoolName, SecretName, VarName};
use pero_contracts::{Duration, NameError, SpaceName};
use tempfile::TempDir;

/// `HOME` of the test cases.
pub const HOME: (&str, &str) = ("HOME", "/home/alice");

/// `MAIN` of the test cases: the text of section 5.1 of the specification, every line ended
/// by a line feed.
pub const MAIN: &str = "\
timezone = \"Europe/Berlin\"
schedules_on = false

[vars]
REGION = \"eu\"
BUCKET = \"main\"

[pools]
db = 4
net = 8

[[notify.failed]]
workdir = \"hooks\"
run = \"./slack.sh failed\"
timeout = \"1m\"
secrets = [\"SLACK_TOKEN\"]

[[notify.recovered]]
run = \"echo recovered\"
timeout = \"30s\"
";

/// `PROD` of the test cases: the first space file of section 5.2 of the specification,
/// without its first line.
pub const PROD: &str = "\
apps_root = \"/srv/prod/apps\"
timezone = \"America/New_York\"
schedules_on = true

[vars]
BUCKET = \"prod\"
TEAM = \"data\"

[pools]
db = 2
browsers = 2

[[notify.failed]]
run = \"./page.sh\"
timeout = \"2m\"
";

/// `DEV` of the test cases: the second space file of section 5.2 of the specification,
/// without its first line.
pub const DEV: &str = "\
managed_by = \"api\"
parent = \"prod\"

[vars]
BUCKET = \"test\"

[pools]
browsers = 1
";

/// The two zones of the test cases that every time zone database has.
pub const ZONES: [&str; 2] = ["Europe/Berlin", "America/New_York"];

/// Fails the test with a message that names the cause when the machine has no time zone
/// database with the two zones of the test cases (design review 1, finding 9). A test that
/// gives one of them to `Spaces::load` calls this first: without the database such a load is
/// refused with `UnknownTimeZone`, which says nothing about the code under test.
pub fn require_the_zone_database() {
    for zone in ZONES {
        if let Err(error) = jiff::tz::TimeZone::get(zone) {
            panic!(
                "the time zone database of this machine does not have the zone {zone} ({error}): \
                 the acceptance tests of 131-config-spaces need it, on Linux from the package tzdata"
            );
        }
    }
}

/// `env([…])` of the test cases: `Environment::new` with pairs of `&str`.
pub fn env(pairs: &[(&str, &str)]) -> Environment {
    Environment::new(pairs.iter().copied())
}

/// `env([…])` with one more pair, whose value need not be a `&str`: bytes that are not valid
/// UTF-8.
pub fn env_and(pairs: &[(&str, &str)], name: &str, value: impl Into<OsString>) -> Environment {
    let mut all: Vec<(OsString, OsString)> = pairs
        .iter()
        .map(|(name, value)| (OsString::from(name), OsString::from(value)))
        .collect();
    all.push((OsString::from(name), value.into()));
    Environment::new(all)
}

/// The text made of these bytes, which need not be valid UTF-8.
pub fn os(bytes: &[u8]) -> OsString {
    OsString::from_vec(bytes.to_vec())
}

/// A path as the text that a load is expected to keep.
pub fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
}

/// Writes a file of a test; panics when that fails.
pub fn write(path: &Path, content: impl AsRef<[u8]>) {
    if let Err(error) = fs::write(path, content) {
        panic!("cannot write {}: {error}", path.display());
    }
}

/// Creates a folder of a test and the folders above it; panics when that fails.
pub fn create_folder(path: &Path) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// Creates a symbolic link `link` that leads to `target`; panics when that fails.
pub fn link(target: &Path, link: &Path) {
    if let Err(error) = std::os::unix::fs::symlink(target, link) {
        panic!(
            "cannot create the link {} to {}: {error}",
            link.display(),
            target.display()
        );
    }
}

/// A case folder of the test cases: a temporary folder `t` with the file `<t>/pero.toml`.
/// It is removed, with everything in it, when the value is dropped.
pub struct CaseFolder {
    dir: TempDir,
    t: String,
}

/// “A case folder”: a new temporary folder with the file `pero.toml`, whose text is empty,
/// and the empty folder `spaces`.
pub fn case_folder() -> CaseFolder {
    let case = bare_case_folder();
    create_folder(&case.path("spaces"));
    case
}

/// “A bare case folder”: as `case_folder`, without the folder `spaces`.
pub fn bare_case_folder() -> CaseFolder {
    let dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let t = text_of(dir.path()).to_owned();
    let case = CaseFolder { dir, t };
    write(&case.path("pero.toml"), "");
    case
}

impl CaseFolder {
    /// `t` of the test cases: the path of the temporary folder, as a text.
    pub fn t(&self) -> &str {
        &self.t
    }

    /// The path of the temporary folder.
    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    /// The path `<t>/<below>`.
    pub fn path(&self, below: &str) -> PathBuf {
        self.dir.path().join(below)
    }

    /// The text `<t>/<below>`: what a load is expected to return for that path.
    pub fn text(&self, below: &str) -> String {
        format!("{}/{below}", self.t)
    }

    /// `MF` of the test cases: the text `<t>/pero.toml`.
    pub fn mf(&self) -> String {
        self.text("pero.toml")
    }

    /// `SF(x)` of the test cases: the text `<t>/spaces.d/x.toml`.
    pub fn sf(&self, x: &str) -> String {
        format!("{}/spaces.d/{x}.toml", self.t)
    }

    /// `main(text)` of the test cases: replaces the text of `MF`.
    pub fn main(&self, text: impl AsRef<[u8]>) {
        write(&self.path("pero.toml"), text);
    }

    /// `space(x, text)` of the test cases: writes `text` to `SF(x)` and creates the folder
    /// `<t>/spaces.d` first when it is not there.
    pub fn space(&self, x: &str, text: impl AsRef<[u8]>) {
        self.entry(&format!("{x}.toml"), text);
    }

    /// `entry(name, bytes)` of the test cases: writes a file of that name into
    /// `<t>/spaces.d`, which is created first when it is not there.
    pub fn entry(&self, name: &str, bytes: impl AsRef<[u8]>) {
        let folder = self.path("spaces.d");
        create_folder(&folder);
        write(&folder.join(name), bytes);
    }

    /// `folders(a, b, …)` of the test cases: creates folders of these names in `<t>/spaces`.
    pub fn folders(&self, names: &[&str]) {
        for name in names {
            create_folder(&self.path("spaces").join(name));
        }
    }

    /// `env(ROOTS followed by the pairs)`: a pair with the name of a pair of `ROOTS` takes
    /// its place, because the last pair of a name is the one that counts (130 E1).
    pub fn roots_and(&self, pairs: &[(&str, &str)]) -> Environment {
        let spaces_root = self.text("spaces");
        let mut all = vec![
            ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
            ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
            ("PERO_DAEMON_DATA_ROOT", "/x/data"),
            ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
        ];
        all.extend_from_slice(pairs);
        env(&all)
    }

    /// `config(pairs…)` of the test cases: `Config::load(Some(MF), &env(ROOTS and the pairs))`.
    pub fn config(&self, pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        Config::load(Some(Path::new(&self.mf())), &self.roots_and(pairs))
    }

    /// `client(pairs…)` of the test cases: as `config`, with `ClientConfig::load`.
    pub fn client(&self, pairs: &[(&str, &str)]) -> Result<ClientConfig, ConfigError> {
        ClientConfig::load(Some(Path::new(&self.mf())), &self.roots_and(pairs))
    }

    /// The value of `config(pairs…)`, which must succeed.
    pub fn loaded_config(&self, pairs: &[(&str, &str)]) -> Config {
        match self.config(pairs) {
            Ok(config) => config,
            Err(error) => {
                panic!("the main file of the case must load, and Config::load returned {error:?}")
            }
        }
    }

    /// `spaces(pairs…)` of the test cases: `Spaces::load(&c)`, where `c` is the value of
    /// `config(pairs…)`, which must succeed.
    pub fn spaces(&self, pairs: &[(&str, &str)]) -> Result<Spaces, ConfigError> {
        Spaces::load(&self.loaded_config(pairs))
    }

    /// `Ignored(name, reason)` of the test cases.
    pub fn ignored(&self, name: &str, reason: IgnoredReason) -> IgnoredFolder {
        IgnoredFolder {
            path: format!("{}/spaces/{name}", self.t),
            reason,
        }
    }
}

/// A result that “loads”: the value of an `Ok`; an error fails the test.
pub fn loaded<T>(what: &str, result: Result<T, ConfigError>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{what}: expected the load to succeed, got {error:?}"),
    }
}

/// A space name of a test.
pub fn space_name(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// “The space `x`” of the test cases: `get` with that name, which must be `Some`.
pub fn space<'a>(spaces: &'a Spaces, name: &str) -> &'a Space {
    match spaces.get(&space_name(name)) {
        Some(space) => space,
        None => panic!(
            "there is no space {name}; the spaces are {:?}",
            names(spaces)
        ),
    }
}

/// “The names” of the test cases: the names of `all()`, in its order.
pub fn names(spaces: &Spaces) -> Vec<&str> {
    spaces
        .all()
        .iter()
        .map(|space| space.name().as_str())
        .collect()
}

/// The parent of a space, as a text.
pub fn parent_of(space: &Space) -> Option<&str> {
    space.parent().map(SpaceName::as_str)
}

/// `secs(n)` of the test cases.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// `hook(run, n)` of the test cases.
pub fn hook(run: &str, seconds: u64) -> Hook {
    Hook {
        workdir: None,
        run: run.to_owned(),
        timeout: Some(secs(seconds)),
        secrets: vec![],
    }
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// `SLACK` of the test cases: the command of `notify.failed` of `MAIN`.
pub fn slack() -> Hook {
    Hook {
        workdir: Some("hooks".to_owned()),
        run: "./slack.sh failed".to_owned(),
        timeout: Some(secs(60)),
        secrets: vec![secret("SLACK_TOKEN")],
    }
}

/// `daemon(n)` of the test cases.
pub fn daemon(limit: u32) -> Pool {
    Pool {
        owner: PoolOwner::Daemon,
        limit,
    }
}

/// `of(x, n)` of the test cases.
pub fn of(space: &str, limit: u32) -> Pool {
    Pool {
        owner: PoolOwner::Space(space_name(space)),
        limit,
    }
}

/// Variables as `Config::vars()` and `Space::vars()` return them.
pub fn vars(entries: &[(&str, &str)]) -> BTreeMap<VarName, String> {
    entries
        .iter()
        .map(|(name, value)| match VarName::new(*name) {
            Ok(name) => (name, (*value).to_owned()),
            Err(error) => panic!("the test names a variable that cannot exist: {error}"),
        })
        .collect()
}

/// A pool name of a test.
fn pool_name(name: &str) -> PoolName {
    match PoolName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a pool that cannot exist: {error}"),
    }
}

/// Pools as `Config::pools()` returns them: each with its limit.
pub fn limits(entries: &[(&str, u32)]) -> BTreeMap<PoolName, u32> {
    entries
        .iter()
        .map(|(name, limit)| (pool_name(name), *limit))
        .collect()
}

/// Pools as `Space::pools()` returns them: each as the space sees it.
pub fn pools(entries: &[(&str, Pool)]) -> BTreeMap<PoolName, Pool> {
    entries
        .iter()
        .map(|(name, pool)| (pool_name(name), pool.clone()))
        .collect()
}

/// What the twelve methods of a `Space` return, to compare all of them at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceValues {
    pub name: String,
    pub file: Option<String>,
    pub managed_by: ManagedBy,
    pub parent: Option<String>,
    pub folder: Option<String>,
    pub apps_roots: Vec<String>,
    pub timezone: String,
    pub schedules_on: bool,
    pub vars: BTreeMap<VarName, String>,
    pub pools: BTreeMap<PoolName, Pool>,
    pub notify_failed: Vec<Hook>,
    pub notify_recovered: Vec<Hook>,
}

/// The values of a space.
pub fn values(space: &Space) -> SpaceValues {
    SpaceValues {
        name: space.name().as_str().to_owned(),
        file: space.file().map(str::to_owned),
        managed_by: space.managed_by(),
        parent: parent_of(space).map(str::to_owned),
        folder: space.folder().map(str::to_owned),
        apps_roots: space.apps_roots().to_vec(),
        timezone: space.timezone().to_owned(),
        schedules_on: space.schedules_on(),
        vars: space.vars().clone(),
        pools: space.pools().clone(),
        notify_failed: space.notify_failed().to_vec(),
        notify_recovered: space.notify_recovered().to_vec(),
    }
}

/// “The chain” of the specification: the `Display` text of the error followed, for every
/// source in turn, by `: ` and the `Display` text of the source.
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

/// The place `<file>:<line>:<column>` of the test cases.
pub fn in_file(file: &str, line: usize, column: usize) -> ValueOrigin {
    ValueOrigin::File {
        file: file.to_owned(),
        line,
        column,
    }
}

/// The place `var NAME` of the test cases.
pub fn in_variable(variable: &'static str) -> ValueOrigin {
    ValueOrigin::Variable { variable }
}

/// The parts of a `ConfigError::Value`; any other result fails the test.
pub fn value_error<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
) -> (&'static str, ValueOrigin, ValueError) {
    match result {
        Err(ConfigError::Value {
            setting,
            origin,
            source,
        }) => (setting, origin, source),
        other => panic!("{what}: expected ConfigError::Value, got {other:?}"),
    }
}

/// `Value(setting, place, source)` of the test cases: the result is that error, with these
/// three parts.
pub fn assert_value<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
    setting: &str,
    place: ValueOrigin,
    source: ValueError,
) {
    let found = value_error(what, result);
    assert_eq!(
        (found.0, &found.1, &found.2),
        (setting, &place, &source),
        "{what}"
    );
}

/// `File(place, start)` of the test cases: the result is `ConfigError::File` for this file
/// and this line, with this column when one is given, and with a message that starts with
/// `start` when one is given. Nothing else of the message is compared.
pub fn assert_file<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
    file: &str,
    line: usize,
    column: Option<usize>,
    start: Option<&str>,
) {
    match result {
        Err(ConfigError::File {
            file: found_file,
            line: found_line,
            column: found_column,
            message,
        }) => {
            assert_eq!(found_file, file, "{what}: the file");
            assert_eq!(
                found_line, line,
                "{what}: the line; the message is {message:?}"
            );
            if let Some(column) = column {
                assert_eq!(
                    found_column, column,
                    "{what}: the column; the message is {message:?}"
                );
            }
            if let Some(start) = start {
                assert!(
                    message.starts_with(start),
                    "{what}: the message {message:?} does not start with {start:?}"
                );
            }
        }
        other => panic!("{what}: expected ConfigError::File, got {other:?}"),
    }
}

/// The start of the message for a key that is no key: `unknown field`, a space and the key
/// between two grave accents.
pub fn unknown_field(key: &str) -> String {
    format!("unknown field `{key}`")
}

/// The start of the message for a key that is missing: `missing field`, a space and the key
/// between two grave accents.
pub fn missing_field(key: &str) -> String {
    format!("missing field `{key}`")
}

/// The error of `SpaceName::new` for a text with a character that the name rule refuses.
pub fn bad_space_name(value: &str, character: char, position: usize) -> NameError {
    NameError::InvalidCharacter {
        what: "space name",
        value: value.to_owned(),
        character,
        position,
    }
}

/// The error of `PoolName::new` for a text with a character that the name rule refuses.
pub fn bad_pool_name(value: &str, character: char, position: usize) -> NameError {
    NameError::InvalidCharacter {
        what: "pool name",
        value: value.to_owned(),
        character,
        position,
    }
}

/// The error of `VarName::new` for a text with a character that its rule refuses.
pub fn bad_var_name(value: &str, character: char, position: usize) -> EnvNameError {
    EnvNameError::InvalidCharacter {
        what: "variable name",
        value: value.to_owned(),
        character,
        position,
    }
}

/// The error of `SecretName::new` for a text with a character that its rule refuses.
pub fn bad_secret_name(value: &str, character: char, position: usize) -> EnvNameError {
    EnvNameError::InvalidCharacter {
        what: "secret name",
        value: value.to_owned(),
        character,
        position,
    }
}

/// The four values that are no path of 130 V2, each with its fault: the cases 37 and 38.
/// The last is written into the file as `/a\tb`, with the escape of TOML, and the value
/// holds the tab.
pub fn faulty_paths() -> [(&'static str, ValueError); 4] {
    [
        ("", ValueError::Empty),
        (
            "rel/x",
            ValueError::NotAbsolute {
                value: "rel/x".to_owned(),
            },
        ),
        (
            "/a/../b",
            ValueError::ParentComponent {
                value: "/a/../b".to_owned(),
            },
        ),
        (
            "/a\\tb",
            ValueError::ControlCharacter {
                value: "/a\tb".to_owned(),
            },
        ),
    ]
}

/// Every path below a folder, relative to it, sorted: files, folders and links, at any
/// depth. A link is listed and not followed.
pub fn tree(folder: &Path) -> Vec<String> {
    fn walk(root: &Path, folder: &Path, found: &mut Vec<String>) {
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list {}: {error}", folder.display()),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => panic!("cannot list {}: {error}", folder.display()),
            };
            let path = entry.path();
            let relative = match path.strip_prefix(root) {
                Ok(relative) => text_of(relative).to_owned(),
                Err(error) => panic!("{} is not below its root: {error}", path.display()),
            };
            found.push(relative);
            let is_folder = match entry.file_type() {
                Ok(kind) => kind.is_dir(),
                Err(error) => panic!("cannot ask about {}: {error}", path.display()),
            };
            if is_folder {
                walk(root, &path, found);
            }
        }
    }

    let mut found = Vec::new();
    walk(folder, folder, &mut found);
    found.sort();
    found
}
