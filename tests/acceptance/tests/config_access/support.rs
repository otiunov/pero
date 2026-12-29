//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code. What this file has in common with the helpers of
//! `config_spaces` (the case folder with `main`, `space`, `config`, `client` and `spaces`, and
//! `env`, `text_of`, `write`, `create_folder`, `loaded`, `space_name`, `space`, `names`,
//! `chain`, `has_control`, `in_file`, `value_error`, `assert_value`, `assert_file` and
//! `unknown_field`) is a copy.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};

use pero_access::{AccessMap, AccessMapError, Authorizer, Grants, Identity, Subject};
use pero_config::{
    AccessSubject, ClientConfig, Config, ConfigError, Environment, Space, Spaces, ValueError,
    ValueOrigin,
};
use pero_contracts::SpaceName;
use pero_contracts::api::AccessLevel;
use tempfile::TempDir;

/// `reader` of the test cases.
pub const READER: AccessLevel = AccessLevel::Reader;
/// `member` of the test cases.
pub const MEMBER: AccessLevel = AccessLevel::Member;
/// The level of an administrator and of an owner of the daemon, in every space of the map.
pub const ADMINISTRATOR: AccessLevel = AccessLevel::Administrator;

/// `ADMINS` of the test cases.
pub const ADMINS: &str = "\
[administrators]
users = [\"carol\"]
groups = [\"ops\", \"Domain Admins\"]
";

/// `TEAM` of the test cases. The last key is written in single quotes, so its backslash is a
/// backslash.
pub const TEAM: &str = "\
[access.users]
alice = \"member\"
\"bob@corp.example\" = \"reader\"

[access.groups]
eng = \"reader\"
'CORP\\data leads' = \"member\"
";

/// `PROD` of the test cases. The paths that it names do not exist, and nothing looks at them.
pub const PROD: &str = "\
apps_root = \"/srv/prod/apps\"
timezone = \"UTC\"
schedules_on = true
secrets_file = \"/etc/pero/secrets/prod.env\"

[vars]
BUCKET = \"prod\"

[pools]
db = 2

[[notify.failed]]
run = \"./page.sh\"
timeout = \"2m\"
";

/// The name of the system space, which has no space file: a name of `more` of `build`.
pub const SYSTEM: &str = "system";

/// `U(x)` of the test cases.
pub fn u(name: &str) -> AccessSubject {
    AccessSubject::User(name.to_owned())
}

/// `G(x)` of the test cases.
pub fn g(name: &str) -> AccessSubject {
    AccessSubject::Group(name.to_owned())
}

/// A set of subjects, as `Config::administrators()` returns it.
pub fn set(subjects: &[AccessSubject]) -> BTreeSet<AccessSubject> {
    subjects.iter().cloned().collect()
}

/// A map of subjects and levels, as `Space::access()` returns it.
pub fn map(entries: &[(AccessSubject, AccessLevel)]) -> BTreeMap<AccessSubject, AccessLevel> {
    entries.iter().cloned().collect()
}

/// `TEAM_ACCESS` of the test cases.
pub fn team_access() -> BTreeMap<AccessSubject, AccessLevel> {
    map(&[
        (u("alice"), MEMBER),
        (u("bob@corp.example"), READER),
        (g("eng"), READER),
        (g("CORP\\data leads"), MEMBER),
    ])
}

/// `{U(carol), G(ops), G(Domain Admins)}`: the administrators that `ADMINS` names.
pub fn admins() -> BTreeSet<AccessSubject> {
    set(&[u("carol"), g("ops"), g("Domain Admins")])
}

/// `Empty` of the test cases.
pub fn empty() -> ValueError {
    ValueError::Empty
}

/// `Control(x)` of the test cases.
pub fn control(value: &str) -> ValueError {
    ValueError::ControlCharacter {
        value: value.to_owned(),
    }
}

/// `Twice(x)` of the test cases.
pub fn twice(value: &str) -> ValueError {
    ValueError::NamedTwice {
        value: value.to_owned(),
    }
}

/// `NoLevel(x)` of the test cases.
pub fn no_level(value: &str) -> ValueError {
    ValueError::NotAnAccessLevel {
        value: value.to_owned(),
    }
}

/// `AdminLevel` of the test cases.
pub fn admin_level() -> ValueError {
    ValueError::AdministratorLevel
}

/// The text of a file from its lines: every line is followed by a line feed. The tests give
/// the lines as raw strings, so that a quote and a backslash of the file are written as
/// themselves.
pub fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// `env([…])` of the test cases: `Environment::new` with pairs of `&str`.
pub fn env(pairs: &[(&str, &str)]) -> Environment {
    Environment::new(pairs.iter().copied())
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

/// A case folder of the test cases: a temporary folder `t` with the file `<t>/pero.toml`.
/// It is removed, with everything in it, when the value is dropped.
pub struct CaseFolder {
    dir: TempDir,
    t: String,
}

/// “A case folder”: a new temporary folder with the file `pero.toml`, whose text is empty,
/// and the empty folder `spaces`.
pub fn case_folder() -> CaseFolder {
    let dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let t = text_of(dir.path()).to_owned();
    let case = CaseFolder { dir, t };
    write(&case.path("pero.toml"), "");
    create_folder(&case.path("spaces"));
    case
}

impl CaseFolder {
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
        let folder = self.path("spaces.d");
        create_folder(&folder);
        write(&folder.join(format!("{x}.toml")), text);
    }

    /// `folder(x)` of the test cases: creates the empty folder `<t>/spaces/x`.
    pub fn folder(&self, x: &str) {
        create_folder(&self.path("spaces").join(x));
    }

    /// `env(ROOTS)` of the test cases.
    pub fn roots(&self) -> Environment {
        self.roots_and(&[])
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

    /// “Both loads” of the test cases: `config(pairs…)` and `client(pairs…)`, each with its
    /// name and without its value.
    pub fn both_loads(
        &self,
        pairs: &[(&str, &str)],
    ) -> [(&'static str, Result<(), ConfigError>); 2] {
        [
            ("config()", self.config(pairs).map(drop)),
            ("client()", self.client(pairs).map(drop)),
        ]
    }

    /// The value of `config()`, which must succeed.
    pub fn loaded_config(&self) -> Config {
        loaded("config()", self.config(&[]))
    }

    /// `spaces()` of the test cases: `Spaces::load(&c)`, where `c` is the value of
    /// `config()`, which must succeed.
    pub fn spaces(&self) -> Result<Spaces, ConfigError> {
        Spaces::load(&self.loaded_config())
    }

    /// The value of `spaces()`, which must succeed.
    pub fn loaded_spaces(&self) -> Spaces {
        loaded("spaces()", self.spaces())
    }
}

/// A result that “loads”: the value of an `Ok`; an error fails the test.
pub fn loaded<T>(what: &str, result: Result<T, ConfigError>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{what}: expected the load to succeed, got {error:?}"),
    }
}

/// The error of a result that must be one; an `Ok` fails the test.
pub fn refused<T: Debug>(what: &str, result: Result<T, ConfigError>) -> ConfigError {
    match result {
        Err(error) => error,
        Ok(value) => panic!("{what}: expected an error, got {value:?}"),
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

/// The names of `all()`, in its order.
pub fn names(spaces: &Spaces) -> Vec<&str> {
    spaces
        .all()
        .iter()
        .map(|space| space.name().as_str())
        .collect()
}

/// `access()` of the space `x`, which must exist.
pub fn access_of<'a>(spaces: &'a Spaces, x: &str) -> &'a BTreeMap<AccessSubject, AccessLevel> {
    space(spaces, x).access()
}

/// “The chain” of the test cases: the `Display` text of the error followed, for every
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

/// How much of a place a row of the test cases fixes for a `ConfigError::File`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// `File(MF:2:9)`: the line and the column.
    Place(usize, usize),
    /// `File(MF:2)`: the line only.
    Line(usize),
    /// `File(MF)`: the variant and the file only.
    Anywhere,
}

/// `File(place, start)` of the test cases: the result is `ConfigError::File` for this file,
/// with as much of the place as the row fixes, and with a message that starts with `start`
/// when one is given. Nothing else of the place or of the message is compared.
pub fn assert_file<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
    file: &str,
    at: At,
    start: Option<&str>,
) {
    match result {
        Err(ConfigError::File {
            file: found_file,
            line,
            column,
            message,
        }) => {
            assert_eq!(found_file, file, "{what}: the file");
            match at {
                At::Place(expected_line, expected_column) => assert_eq!(
                    (line, column),
                    (expected_line, expected_column),
                    "{what}: the line and the column; the message is {message:?}"
                ),
                At::Line(expected_line) => assert_eq!(
                    line, expected_line,
                    "{what}: the line; the message is {message:?}"
                ),
                At::Anywhere => {}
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

/// One subject of the configuration as a subject of 140, of the same kind and name.
fn subject(subject: &AccessSubject) -> Subject {
    match subject {
        AccessSubject::User(name) => Subject::user(name.as_str()),
        AccessSubject::Group(name) => Subject::group(name.as_str()),
    }
}

/// `build(c, s, more…)` of the test cases: what 300 does, as section 10 of the
/// specification writes it. The administrators are those of the `Config`; the spaces are
/// every space of `s.all()` with the entries of its `access()`, and every name of `more`
/// with no entry; the result is that of `AccessMap::new`.
pub fn build(config: &Config, spaces: &Spaces, more: &[&str]) -> Result<AccessMap, AccessMapError> {
    let administrators = config.administrators().iter().map(subject).collect();
    let mut grants: BTreeMap<SpaceName, Grants> = spaces
        .all()
        .iter()
        .map(|space| {
            let levels = space
                .access()
                .iter()
                .map(|(who, level)| (subject(who), *level))
                .collect();
            (space.name().clone(), levels)
        })
        .collect();
    for name in more {
        grants.insert(space_name(name), Grants::new());
    }
    AccessMap::new(administrators, grants)
}

/// The value of `build(c, s, more…)`, which must be `Ok`.
pub fn built_map(config: &Config, spaces: &Spaces, more: &[&str]) -> AccessMap {
    match build(config, spaces, more) {
        Ok(map) => map,
        Err(error) => panic!(
            "AccessMap::new refuses the data of a successful load: {error:?}; the administrators \
             are {:?}",
            config.administrators()
        ),
    }
}

/// `none` of the test cases: a list of no groups.
pub fn none() -> Vec<String> {
    Vec::new()
}

/// `levels(i)` of the test cases: `check(&i, None, AccessLevel::Reader)` of the built map,
/// which must succeed, as the map of its `levels()`.
pub fn levels(map: &AccessMap, identity: &Identity) -> BTreeMap<SpaceName, AccessLevel> {
    match map.check(identity, None, AccessLevel::Reader) {
        Ok(scope) => scope.levels().clone(),
        Err(error) => panic!("the check of {identity:?} in every space fails: {error:?}"),
    }
}

/// Levels by the names of their spaces, to compare with `levels(i)`.
pub fn levels_in(entries: &[(&str, AccessLevel)]) -> BTreeMap<SpaceName, AccessLevel> {
    entries
        .iter()
        .map(|(name, level)| (space_name(name), *level))
        .collect()
}
