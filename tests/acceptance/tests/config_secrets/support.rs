//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code. What this file has in common with the helpers of
//! `config_spaces` (the case folder with `main`, `space`, `config` and `spaces`, and `env`,
//! `text_of`, `write`, `create_folder`, `link`, `loaded`, `space_name`, `space`, `secret`,
//! `chain`, `has_control`, `in_file`, `assert_value`, `assert_file` and `unknown_field`) and
//! with those of `state_runs` (`ready`) is a copy.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_config::{
    ClientConfig, Config, ConfigError, EnvFileSecrets, Environment, SecretLineError,
    SecretProvider, SecretValue, SecretsError, Space, Spaces, ValueError, ValueOrigin,
};
use pero_contracts::SpaceName;
use pero_contracts::workflow::SecretName;
use tempfile::TempDir;

/// `PROD_ENV` of the test cases: the secrets file of the space `prod` of the family.
pub const PROD_ENV: &str = "\
# made-up values
PORTAL_TOKEN=made-up-portal
S3_KEY='made-up s3'
SLACK_TOKEN=made-up-slack
";

/// `DEV_ENV` of the test cases: the secrets file of the space `dev` of the family.
pub const DEV_ENV: &str = "\
S3_KEY=made-up-test-s3
DEV_ONLY=made-up-dev
";

/// The answer of `names`.
pub type Names = Result<BTreeSet<SecretName>, SecretsError>;

/// The answer of `fetch`.
pub type Fetched = Result<BTreeMap<SecretName, SecretValue>, SecretsError>;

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

/// Renames an entry of a test; panics when that fails.
pub fn rename(from: &Path, to: &Path) {
    if let Err(error) = fs::rename(from, to) {
        panic!(
            "cannot rename {} to {}: {error}",
            from.display(),
            to.display()
        );
    }
}

/// The twelve permission bits of what a path names, with links followed.
pub fn mode_of(path: &Path) -> u32 {
    match fs::metadata(path) {
        Ok(metadata) => metadata.permissions().mode() & 0o7777,
        Err(error) => panic!("cannot ask about {}: {error}", path.display()),
    }
}

/// Sets the mode of what a path names and reads it back.
///
/// Every secrets file of a test, and every folder whose mode a test relies on, gets its mode
/// here, so no test depends on the mode mask of its process. A volume that does not keep the
/// modes of its files would make nearly every test of this target fail with
/// `SecretsError::OpenToOthers`, which says nothing about the code under test; this fails
/// first, with a message that names the cause (design review 1, finding 9 (b)).
pub fn set_mode(path: &Path, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!(
            "cannot set the mode of {} to {mode:04o}: {error}",
            path.display()
        );
    }
    let found = mode_of(path);
    if found != mode {
        panic!(
            "the mode of {} was set to {mode:04o} and reads back as {found:04o}: the volume of \
             the temporary folder does not keep the modes of its files. The acceptance tests of \
             132-config-secrets need a temporary folder on a volume that keeps them: point \
             TMPDIR to a folder on a local volume",
            path.display()
        );
    }
}

/// Puts the mode of an entry back when it is dropped, also when the test fails in between,
/// so that the temporary folder can always be removed.
pub struct ModeGuard {
    path: PathBuf,
    back: u32,
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.back));
    }
}

/// Sets the mode of an entry to `mode` until the returned guard is dropped, which sets it to
/// `back`.
pub fn mode_until_dropped(path: &Path, mode: u32, back: u32) -> ModeGuard {
    let guard = ModeGuard {
        path: path.to_owned(),
        back,
    };
    set_mode(path, mode);
    guard
}

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready (P8). There is no runtime.
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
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

/// “The family” of the test cases: `prod` with a secrets file, its child `dev` with one of
/// its own, its child `bare` without one, and `lone`, which has no parent and no file.
pub fn family() -> CaseFolder {
    let case = case_folder();
    case.keyed("prod", "");
    case.keyed("dev", "parent = \"prod\"\n");
    case.space("bare", "parent = \"prod\"\n");
    case.space("lone", "");
    case.secrets("prod", PROD_ENV);
    case.secrets("dev", DEV_ENV);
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

    /// The text `<t>/<below>`.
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

    /// `EF(x)` of the test cases: the text `<t>/secrets/x.env`.
    pub fn ef(&self, x: &str) -> String {
        format!("{}/secrets/{x}.env", self.t)
    }

    /// The path of `EF(x)`.
    pub fn ef_path(&self, x: &str) -> PathBuf {
        self.path(&format!("secrets/{x}.env"))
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

    /// `keyed(x, more)` of the test cases: `space(x, text)` where the text is the line
    /// `secrets_file = '<EF(x)>'`, with the path in single quotes, a line feed, and `more`.
    pub fn keyed(&self, x: &str, more: &str) {
        self.space(x, format!("secrets_file = '{}'\n{more}", self.ef(x)));
    }

    /// A space file of `x` that names this path, in single quotes, as its secrets file.
    pub fn names_file(&self, x: &str, file: &str, more: &str) {
        self.space(x, format!("secrets_file = '{file}'\n{more}"));
    }

    /// `secrets(x, bytes)` of the test cases: creates `<t>/secrets` when it is not there,
    /// writes `bytes` to `EF(x)` and then sets the mode of the file to `0600`; when the file
    /// exists already, it sets the mode to `0600` before it writes. The mode is read back.
    pub fn secrets(&self, x: &str, bytes: impl AsRef<[u8]>) {
        create_folder(&self.path("secrets"));
        let path = self.ef_path(x);
        if path.exists() {
            set_mode(&path, 0o600);
        }
        write(&path, bytes);
        set_mode(&path, 0o600);
    }

    /// `mode(x, m)` of the test cases: sets the mode of `EF(x)`, and reads it back.
    pub fn mode(&self, x: &str, mode: u32) {
        set_mode(&self.ef_path(x), mode);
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

    /// `ClientConfig::load(Some(MF), &env(pairs))`, without `ROOTS`.
    pub fn client(&self, pairs: &[(&str, &str)]) -> Result<ClientConfig, ConfigError> {
        ClientConfig::load(Some(Path::new(&self.mf())), &env(pairs))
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

    /// The value of `spaces()`, which must succeed.
    pub fn loaded_spaces(&self) -> Spaces {
        loaded("the spaces of the case", self.spaces(&[]))
    }

    /// `provider()` of the test cases: `EnvFileSecrets::new(&s)`, where `s` is the value of
    /// `spaces()`, which must succeed.
    pub fn provider(&self) -> EnvFileSecrets {
        EnvFileSecrets::new(&self.loaded_spaces())
    }

    /// `names(x)` of the test cases, with a new provider.
    pub fn names(&self, x: &str) -> Names {
        names_of(&self.provider(), x)
    }

    /// `fetch(x, [N, …])` of the test cases, with a new provider.
    pub fn fetch(&self, x: &str, names: &[&str]) -> Fetched {
        fetch_of(&self.provider(), x, names)
    }

    /// `Line(x, n, why)` of the test cases: the result is that error, with the file `EF(x)`.
    pub fn assert_line<T: Debug>(
        &self,
        what: &str,
        result: Result<T, SecretsError>,
        x: &str,
        line: usize,
        why: SecretLineError,
    ) {
        match result {
            Err(SecretsError::Line {
                space,
                file,
                line: found_line,
                source,
            }) => assert_eq!(
                (space.as_str(), file.as_str(), found_line, &source),
                (x, self.ef(x).as_str(), line, &why),
                "{what}"
            ),
            other => panic!("{what}: expected SecretsError::Line with {why:?}, got {other:?}"),
        }
    }

    /// `Read(x, kind)` of the test cases: the result is `SecretsError::Read` with the space
    /// `x`, the file `EF(x)` and a source of that kind. The text of the source is never
    /// compared.
    pub fn assert_read<T: Debug>(
        &self,
        what: &str,
        result: Result<T, SecretsError>,
        x: &str,
        kind: ErrorKind,
    ) {
        assert_read_at(what, result, x, &self.ef(x), Some(kind));
    }

    /// `NotAFile(x)` of the test cases.
    pub fn assert_not_a_file<T: Debug>(
        &self,
        what: &str,
        result: Result<T, SecretsError>,
        x: &str,
    ) {
        assert_not_a_file_at(what, result, x, &self.ef(x));
    }

    /// `FileTooLarge(x)` of the test cases.
    pub fn assert_too_large<T: Debug>(&self, what: &str, result: Result<T, SecretsError>, x: &str) {
        match result {
            Err(SecretsError::FileTooLarge { space, file }) => assert_eq!(
                (space.as_str(), file.as_str()),
                (x, self.ef(x).as_str()),
                "{what}"
            ),
            other => panic!("{what}: expected SecretsError::FileTooLarge, got {other:?}"),
        }
    }

    /// `OpenToOthers(x, m)` of the test cases.
    pub fn assert_open_to_others<T: Debug>(
        &self,
        what: &str,
        result: Result<T, SecretsError>,
        x: &str,
        mode: u32,
    ) {
        match result {
            Err(SecretsError::OpenToOthers {
                space,
                file,
                mode: found_mode,
            }) => {
                assert_eq!(
                    (space.as_str(), file.as_str()),
                    (x, self.ef(x).as_str()),
                    "{what}"
                );
                assert_eq!(
                    found_mode, mode,
                    "{what}: the mode is {found_mode:04o}, expected {mode:04o}"
                );
            }
            other => panic!(
                "{what}: expected SecretsError::OpenToOthers with the mode {mode:04o}, got {other:?}"
            ),
        }
    }

    /// `NotUtf8(x, n)` of the test cases.
    pub fn assert_not_utf8<T: Debug>(
        &self,
        what: &str,
        result: Result<T, SecretsError>,
        x: &str,
        line: usize,
    ) {
        match result {
            Err(SecretsError::NotUtf8 {
                space,
                file,
                line: found_line,
            }) => assert_eq!(
                (space.as_str(), file.as_str(), found_line),
                (x, self.ef(x).as_str(), line),
                "{what}"
            ),
            other => {
                panic!("{what}: expected SecretsError::NotUtf8 at line {line}, got {other:?}")
            }
        }
    }
}

/// `names(x)` of the test cases with this provider: one poll of `names`.
pub fn names_of(provider: &EnvFileSecrets, x: &str) -> Names {
    ready(provider.names(&space_name(x)))
}

/// `fetch(x, [N, …])` of the test cases with this provider: one poll of `fetch`, with the
/// names built by `SecretName::new`.
pub fn fetch_of(provider: &EnvFileSecrets, x: &str, names: &[&str]) -> Fetched {
    let names: Vec<SecretName> = names.iter().map(|name| secret(name)).collect();
    ready(provider.fetch(&space_name(x), &names))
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
        None => panic!("there is no space {name}"),
    }
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// Secret names of a test, as a list.
pub fn secret_list(names: &[&str]) -> Vec<SecretName> {
    names.iter().map(|name| secret(name)).collect()
}

/// Secret names of a test, as `names` answers.
pub fn secret_set(names: &[&str]) -> BTreeSet<SecretName> {
    names.iter().map(|name| secret(name)).collect()
}

/// “The names `A`, `B`” of the test cases: the answer of `names` is `Ok` and holds exactly
/// these.
pub fn assert_names(what: &str, result: Names, expected: &[&str]) {
    match result {
        Ok(found) => assert_eq!(found, secret_set(expected), "{what}"),
        Err(error) => panic!("{what}: expected the names {expected:?}, got {error:?}"),
    }
}

/// The answer of a `fetch` that must be `Ok`: each name with `expose()` of its value.
pub fn exposed(what: &str, result: Fetched) -> BTreeMap<String, String> {
    match result {
        Ok(found) => found
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.expose().to_owned()))
            .collect(),
        Err(error) => panic!("{what}: expected values, got {error:?}"),
    }
}

/// “Gives `A` = `v`, `B` = `w`” of the test cases: the answer of `fetch` is `Ok`, its keys
/// are exactly these names, and `expose()` of each value is that text. With no pair, the
/// answer is an empty map.
pub fn assert_gives(what: &str, result: Fetched, expected: &[(&str, &str)]) {
    let expected: BTreeMap<String, String> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(exposed(what, result), expected, "{what}");
}

/// `SecretsError::Read` with this space and this file, and with a source of this kind when
/// one is given.
pub fn assert_read_at<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    path: &str,
    kind: Option<ErrorKind>,
) {
    match result {
        Err(SecretsError::Read {
            space,
            file,
            source,
        }) => {
            assert_eq!((space.as_str(), file.as_str()), (x, path), "{what}");
            if let Some(kind) = kind {
                assert_eq!(source.kind(), kind, "{what}: the kind of the source");
            }
        }
        other => panic!("{what}: expected SecretsError::Read, got {other:?}"),
    }
}

/// `SecretsError::NotAFile` with this space and this file.
pub fn assert_not_a_file_at<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    path: &str,
) {
    match result {
        Err(SecretsError::NotAFile { space, file }) => {
            assert_eq!((space.as_str(), file.as_str()), (x, path), "{what}");
        }
        other => panic!("{what}: expected SecretsError::NotAFile, got {other:?}"),
    }
}

/// `SecretsError::UnknownSpace` with this name.
pub fn assert_unknown_space<T: Debug>(what: &str, result: Result<T, SecretsError>, x: &str) {
    match result {
        Err(SecretsError::UnknownSpace { space }) => assert_eq!(space.as_str(), x, "{what}"),
        other => panic!("{what}: expected SecretsError::UnknownSpace, got {other:?}"),
    }
}

/// `SecretsError::NotDefined` with this space and exactly these names, in this order.
pub fn assert_not_defined<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    expected: &[&str],
) {
    match result {
        Err(SecretsError::NotDefined { space, names }) => {
            assert_eq!(
                (space.as_str(), &names),
                (x, &secret_list(expected)),
                "{what}"
            );
        }
        other => panic!("{what}: expected SecretsError::NotDefined, got {other:?}"),
    }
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

/// `Value(place, source)` of the test cases: the result is `ConfigError::Value` with the
/// setting `secrets_file`, this place and this source.
pub fn assert_value<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
    place: ValueOrigin,
    source: ValueError,
) {
    let found = value_error(what, result);
    assert_eq!(
        (found.0, &found.1, &found.2),
        ("secrets_file", &place, &source),
        "{what}"
    );
}

/// `File(place, start)` of the test cases: the result is `ConfigError::File` for this file,
/// this line and this column, with a message that starts with `start` when one is given.
/// Nothing else of the message is compared.
pub fn assert_file<T: Debug>(
    what: &str,
    result: Result<T, ConfigError>,
    file: &str,
    line: usize,
    column: usize,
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
                (found_line, found_column),
                (line, column),
                "{what}: the line and the column; the message is {message:?}"
            );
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

/// “The tree” of the test cases: every entry below a folder with its path, relative to the
/// folder, and its mode, sorted: files, folders and links, at any depth. A link is listed
/// with its own mode and is not followed.
pub fn tree(folder: &Path) -> Vec<(String, u32)> {
    fn walk(root: &Path, folder: &Path, found: &mut Vec<(String, u32)>) {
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
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) => panic!("cannot ask about {}: {error}", path.display()),
            };
            found.push((relative, metadata.permissions().mode() & 0o7777));
            if metadata.is_dir() {
                walk(root, &path, found);
            }
        }
    }

    let mut found = Vec::new();
    walk(folder, folder, &mut found);
    found.sort();
    found
}
