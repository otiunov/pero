//! The secret provider: the interface that every user of secrets calls, the type of one
//! value, and the implementation that reads one env file for a space.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Read;

use pero_contracts::SpaceName;
use pero_contracts::workflow::SecretName;

use crate::error::SecretsError;
use crate::links::{self, Refused};
use crate::secret_text::{self, Definitions};
use crate::settings::MAX_FILE_BYTES;
use crate::spaces::Spaces;

/// The permission bits of the group and of the others. A secrets file has none of them.
const BITS_OF_OTHERS: u32 = 0o077;

/// The value of one secret. `expose` is the only way to its text.
///
/// It cannot be printed, copied, compared or written with `serde`: its `Debug` form shows no
/// value, and it has no `Display`, no `Clone`, no `PartialEq` and no conversion into a text.
/// So every place that reads a value can be found by searching for `expose`. A value is not
/// cleared from memory when it is dropped.
pub struct SecretValue {
    value: String,
}

impl SecretValue {
    /// Holds the text as it is given. Nothing is checked and nothing is changed.
    pub fn new(value: impl Into<String>) -> SecretValue {
        SecretValue {
            value: value.into(),
        }
    }

    /// The value itself.
    ///
    /// The text may go into the environment of the step that named the secret and into the
    /// mask of the wrapper, and nowhere else: not into a message, a log record, a state file
    /// or an answer of the API.
    pub fn expose(&self) -> &str {
        &self.value
    }
}

/// Writes exactly `SecretValue(..)`, also in the alternate form, whatever the value is.
impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretValue(..)")
    }
}

/// Where the daemon gets the secrets of a space.
///
/// A space offers its own secrets and those that it inherits from its parent; a name that
/// both define has the value of the space itself. That inheritance is a part of what the
/// trait promises, whatever store an implementation reads. The trait is used through
/// generics, and its futures have no `Send` bound.
pub trait SecretProvider {
    /// The names of the secrets that a step of the space may name: those of the space and
    /// those that it inherits from its parent. No value is read out for this.
    async fn names(&self, space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError>;

    /// The values of these names for one step of the space. The answer has one entry for
    /// every name that was asked for and no other entry. When a name is defined nowhere the
    /// call fails and gives no value at all. A call without names answers with an empty map
    /// and looks at nothing, not even at whether the space exists.
    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError>;
}

/// The secret provider that reads one env file for a space: the file that the space file
/// names with `secrets_file`.
///
/// A secrets file has lines of `NAME=value`, with an optional `export` in front; a line may
/// also be blank or a comment that starts with `#`. A value is written bare, in single quotes
/// or in double quotes, where `\\` and `\"` are the only escapes. Nothing is expanded. The
/// file is read strictly: the first refused line fails the whole file. Only its owner may
/// have a permission on it, as with the mode `0600`.
///
/// A secrets file must belong to the user that the daemon runs as. The kind, the owner, the
/// mode and the bytes are those of one opened file, whatever is done to the path during a
/// call. The symbolic links of the path are read by the crate and never followed by the
/// system: when a link is replaced by a rename during a call, the call answers for the old
/// target or for the new one, never for a third file, and when the old target is removed
/// right after, the path is walked a second time, once. A link or a file that is removed
/// and not replaced is gone, and the call says so. A path is followed through at most 40
/// links, and a path that ends in a link of another user, in a folder that every user may
/// write and that has the sticky bit, is not read. Access lists and the folders above the
/// file are not looked at: the folder of a secrets file must be writable only by the user of
/// the daemon or an administrator.
///
/// The provider holds, for every space, the name, the path of its secrets file and its
/// parent, as the [`Spaces`] had them when it was built, and nothing of any file. Every call
/// reads the files that it needs anew, so a secret is rotated by replacing the file, without
/// a restart. `fetch` reads the file of the parent only when the own file does not define
/// every asked name.
///
/// A file is read in place, on the thread of the caller, and every future is ready at its
/// first poll, also outside a runtime. A call never waits for another process: a named pipe
/// is refused without being opened, and one that comes under the name during the call is
/// opened without waiting. One wait without an end is left: a file that the system calls
/// regular on a volume that hangs holds the caller for as long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvFileSecrets {
    spaces: BTreeMap<SpaceName, Known>,
}

/// What the provider keeps of one space.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Known {
    /// The path of the secrets file, as the space file has it.
    secrets_file: Option<String>,
    /// The parent that the space file names.
    parent: Option<SpaceName>,
}

impl EnvFileSecrets {
    /// The provider for these spaces. It reads nothing and asks nothing of the file system.
    pub fn new(spaces: &Spaces) -> EnvFileSecrets {
        EnvFileSecrets {
            spaces: spaces
                .all()
                .iter()
                .map(|space| {
                    let known = Known {
                        secrets_file: space.secrets_file().map(str::to_owned),
                        parent: space.parent().cloned(),
                    };
                    (space.name().clone(), known)
                })
                .collect(),
        }
    }

    /// What is kept of the space, or the error of a space that the provider does not know.
    fn known(&self, space: &SpaceName) -> Result<&Known, SecretsError> {
        self.spaces
            .get(space)
            .ok_or_else(|| SecretsError::UnknownSpace {
                space: space.clone(),
            })
    }

    /// The parent of a space with the path of its secrets file, when the space has a parent
    /// whose space file names one.
    fn file_of_parent<'a>(&'a self, known: &'a Known) -> Option<(&'a SpaceName, &'a str)> {
        let parent = known.parent.as_ref()?;
        let file = self.spaces.get(parent)?.secrets_file.as_deref()?;
        Some((parent, file))
    }
}

impl SecretProvider for EnvFileSecrets {
    async fn names(&self, space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        let known = self.known(space)?;
        let mut names = BTreeSet::new();
        let own = known.secrets_file.as_deref().map(|file| (space, file));
        for (owner, file) in own.into_iter().chain(self.file_of_parent(known)) {
            names.extend(read(owner, file)?.names().cloned());
        }
        Ok(names)
    }

    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        if names.is_empty() {
            return Ok(BTreeMap::new());
        }
        let known = self.known(space)?;
        let asked: BTreeSet<&SecretName> = names.iter().collect();

        let mut own = match known.secrets_file.as_deref() {
            Some(file) => read(space, file)?,
            None => Definitions::default(),
        };
        let mut inherited = match self.file_of_parent(known) {
            Some((parent, file)) if !asked.iter().all(|name| own.defines(name)) => {
                read(parent, file)?
            }
            _ => Definitions::default(),
        };

        let missing: Vec<SecretName> = asked
            .iter()
            .filter(|name| !own.defines(name) && !inherited.defines(name))
            .map(|name| (*name).clone())
            .collect();
        if !missing.is_empty() {
            return Err(SecretsError::NotDefined {
                space: space.clone(),
                names: missing,
            });
        }
        Ok(asked
            .into_iter()
            .filter_map(|name| {
                let value = own.take(name).or_else(|| inherited.take(name))?;
                Some((name.clone(), SecretValue::new(value)))
            })
            .collect())
    }
}

/// Reads the secrets file `file`, which the space file of `space` names.
///
/// The file is opened through the walk of the links of its path, which the system follows
/// nowhere: a look refuses anything but a regular file without opening it, and the open does
/// not wait. Then the owner of the opened file is compared with the user of the daemon, its
/// mode is checked, and it is read once, with a bound. The kind, the owner, the mode and the
/// bytes are those of that one file. What was read is dropped when the function returns,
/// except the definitions that it gives back.
fn read(space: &SpaceName, file: &str) -> Result<Definitions, SecretsError> {
    let space = || space.clone();
    let file_name = || file.to_owned();
    let read_error = |source| SecretsError::Read {
        space: space(),
        file: file_name(),
        source,
    };

    let opened = links::open_file(file).map_err(|refused| not_opened(space(), file, refused))?;
    let daemon = pero_platform::current_uid();
    if opened.owner() != daemon {
        return Err(SecretsError::ForeignOwner {
            space: space(),
            file: file_name(),
            owner: opened.owner(),
            daemon,
        });
    }
    let mode = opened.mode();
    if mode & BITS_OF_OTHERS != 0 {
        return Err(SecretsError::OpenToOthers {
            space: space(),
            file: file_name(),
            mode,
        });
    }

    let mut bytes = Vec::new();
    opened
        .into_file()
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if u64::try_from(bytes.len()).map_or(true, |length| length > MAX_FILE_BYTES) {
        return Err(SecretsError::FileTooLarge {
            space: space(),
            file: file_name(),
        });
    }
    // The error of the standard library is not kept: only the place of the first byte that
    // is not valid is taken from it.
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) => {
            let valid = bytes.get(..error.valid_up_to()).unwrap_or_default();
            return Err(SecretsError::NotUtf8 {
                space: space(),
                file: file_name(),
                line: secret_text::line_of_invalid_byte(valid),
            });
        }
    };
    secret_text::read(text).map_err(|fault| SecretsError::Line {
        space: space(),
        file: file_name(),
        line: fault.line,
        source: fault.why,
    })
}

/// The error of a read for a file that could not be opened, with the path as the space file
/// has it.
fn not_opened(space: SpaceName, file: &str, refused: Refused) -> SecretsError {
    let file = file.to_owned();
    match refused {
        Refused::Io(source) => SecretsError::Read {
            space,
            file,
            source,
        },
        Refused::NotAFile => SecretsError::NotAFile { space, file },
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::future::Future;
    use std::io::ErrorKind;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use tempfile::TempDir;

    use super::*;
    use crate::environment::Environment;
    use crate::error::SecretLineError;
    use crate::load::Config;

    /// One poll without a runtime: every future of the provider is ready at once.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future is not ready at its first poll"),
        }
    }

    /// The twelve permission bits of a mode.
    const PERMISSION_BITS: u32 = 0o7777;

    fn space(text: &str) -> SpaceName {
        SpaceName::new(text).unwrap()
    }

    fn secret(text: &str) -> SecretName {
        SecretName::new(text).unwrap()
    }

    /// A temporary folder with the space files `prod` and `dev`, a child of `prod`, each
    /// naming a secrets file in `<t>/secrets`, and the space `lone` without one. Every value
    /// is made up.
    struct Family {
        dir: TempDir,
    }

    impl Family {
        fn new() -> Family {
            let dir = tempfile::tempdir().unwrap();
            let family = Family { dir };
            let t = family.t();
            for folder in ["spaces", "spaces.d", "secrets"] {
                fs::create_dir(format!("{t}/{folder}")).unwrap();
            }
            fs::write(format!("{t}/pero.toml"), "").unwrap();
            fs::write(
                format!("{t}/spaces.d/prod.toml"),
                format!("secrets_file = '{t}/secrets/prod.env'\n"),
            )
            .unwrap();
            fs::write(
                format!("{t}/spaces.d/dev.toml"),
                format!("secrets_file = '{t}/secrets/dev.env'\nparent = \"prod\"\n"),
            )
            .unwrap();
            fs::write(format!("{t}/spaces.d/lone.toml"), "").unwrap();
            family.secrets("prod", b"TOKEN=made-up-prod\nSHARED='made-up shared'\n");
            family.secrets("dev", b"TOKEN=made-up-dev\nOWN=made-up-own\n");
            family
        }

        fn t(&self) -> String {
            self.dir.path().to_str().unwrap().to_owned()
        }

        fn file(&self, x: &str) -> String {
            format!("{}/secrets/{x}.env", self.t())
        }

        /// Writes the secrets file of `x` with the mode `0600`, whatever the mode mask is.
        fn secrets(&self, x: &str, bytes: &[u8]) {
            let file = self.file(x);
            if Path::new(&file).exists() {
                self.mode(x, 0o600);
            }
            fs::write(&file, bytes).unwrap();
            self.mode(x, 0o600);
        }

        /// Sets the mode of the secrets file of `x` and reads it back: on a volume that
        /// ignores modes the test fails here and says why.
        fn mode(&self, x: &str, mode: u32) {
            assert!(
                self.keeps_mode(x, mode),
                "the mode {mode:o} was set on {} and is not there when read back: \
                 the volume of the temporary folder does not keep modes",
                self.file(x)
            );
        }

        /// Sets the mode of the secrets file of `x` and says whether the system kept all of
        /// its twelve bits. A system may refuse or drop one of the three bits above `0o777`.
        fn keeps_mode(&self, x: &str, mode: u32) -> bool {
            let file = self.file(x);
            fs::set_permissions(&file, Permissions::from_mode(mode)).is_ok()
                && fs::metadata(&file).unwrap().permissions().mode() & PERMISSION_BITS == mode
        }

        fn provider(&self) -> EnvFileSecrets {
            let t = self.t();
            let env = Environment::new([
                ("PERO_DAEMON_SPACES_ROOT", format!("{t}/spaces")),
                ("PERO_DAEMON_APPS_ROOT", "/x/apps".to_owned()),
                ("PERO_DAEMON_DATA_ROOT", "/x/data".to_owned()),
                ("PERO_DAEMON_SOCKET", "/x/pero.sock".to_owned()),
            ]);
            let main_file = format!("{t}/pero.toml");
            let config = Config::load(Some(Path::new(&main_file)), &env).unwrap();
            EnvFileSecrets::new(&Spaces::load(&config).unwrap())
        }

        fn names(&self, x: &str) -> Result<Vec<String>, SecretsError> {
            ready(self.provider().names(&space(x)))
                .map(|names| names.into_iter().map(SecretName::into_string).collect())
        }

        /// The answer of `fetch` as pairs of a name and a value.
        fn fetch(&self, x: &str, names: &[&str]) -> Result<Vec<(String, String)>, SecretsError> {
            let names: Vec<SecretName> = names.iter().map(|name| secret(name)).collect();
            ready(self.provider().fetch(&space(x), &names)).map(|values| {
                values
                    .into_iter()
                    .map(|(name, value)| (name.into_string(), value.expose().to_owned()))
                    .collect()
            })
        }
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn a_value_keeps_its_text_and_its_debug_form_shows_none_of_it() {
        let value = SecretValue::new("made-up-value-1");
        assert_eq!(value.expose(), "made-up-value-1");
        assert_eq!(format!("{value:?}"), "SecretValue(..)");
        assert_eq!(format!("{value:#?}"), "SecretValue(..)");
        assert_eq!(SecretValue::new(String::from(" a\nb ")).expose(), " a\nb ");
    }

    #[test]
    fn a_space_offers_its_own_names_and_those_of_its_parent() {
        let family = Family::new();
        assert_eq!(family.names("prod").unwrap(), ["SHARED", "TOKEN"]);
        assert_eq!(family.names("dev").unwrap(), ["OWN", "SHARED", "TOKEN"]);
        assert!(family.names("lone").unwrap().is_empty());
        assert!(matches!(
            family.names("nope"),
            Err(SecretsError::UnknownSpace { space }) if space.as_str() == "nope"
        ));
    }

    #[test]
    fn fetch_gives_the_own_value_first_and_only_the_asked_names() {
        let family = Family::new();
        assert_eq!(
            family.fetch("dev", &["TOKEN", "SHARED", "TOKEN"]).unwrap(),
            pairs(&[("SHARED", "made-up shared"), ("TOKEN", "made-up-dev")])
        );
        assert_eq!(
            family.fetch("prod", &["TOKEN"]).unwrap(),
            pairs(&[("TOKEN", "made-up-prod")])
        );
        assert!(family.fetch("nope", &[]).unwrap().is_empty());
        match family.fetch("prod", &["ZED", "OWN", "TOKEN", "ZED"]) {
            Err(SecretsError::NotDefined { space, names }) => {
                assert_eq!(space.as_str(), "prod");
                assert_eq!(names, [secret("OWN"), secret("ZED")]);
            }
            other => panic!("unexpected result: {other:?}"),
        }
        assert!(matches!(
            family.fetch("nope", &["TOKEN"]),
            Err(SecretsError::UnknownSpace { .. })
        ));
    }

    #[test]
    fn the_file_of_the_parent_is_read_only_when_a_name_needs_it() {
        let family = Family::new();
        family.secrets("prod", b"no equals sign\n");
        assert_eq!(
            family.fetch("dev", &["OWN"]).unwrap(),
            pairs(&[("OWN", "made-up-own")])
        );
        for result in [
            family.fetch("dev", &["SHARED"]),
            family.fetch("dev", &["NOWHERE"]),
        ] {
            match result {
                Err(SecretsError::Line {
                    space,
                    file,
                    line,
                    source,
                }) => {
                    assert_eq!(space.as_str(), "prod");
                    assert_eq!(file, family.file("prod"));
                    assert_eq!((line, source), (1, SecretLineError::NoEquals));
                }
                other => panic!("unexpected result: {other:?}"),
            }
        }
    }

    // D6 and P3 of the specification: `names` needs the file of the parent too.
    #[test]
    fn names_of_a_child_fail_when_the_file_of_the_parent_is_not_there() {
        let family = Family::new();
        // Renamed inside the temporary folder of the test.
        fs::rename(family.file("prod"), family.file("away")).unwrap();
        match family.names("dev") {
            Err(SecretsError::Read {
                space,
                file,
                source,
            }) => {
                assert_eq!(space.as_str(), "prod");
                assert_eq!(file, family.file("prod"));
                assert_eq!(source.kind(), ErrorKind::NotFound);
            }
            other => panic!("unexpected result: {other:?}"),
        }
        // The own file alone still answers for the names that it defines.
        assert_eq!(
            family.fetch("dev", &["OWN"]).unwrap(),
            pairs(&[("OWN", "made-up-own")])
        );
    }

    // F2, step 3: a file is refused for a bit of `0o077` only, and the error holds all twelve
    // permission bits. A row whose mode the system does not keep is left out.
    #[test]
    fn the_three_bits_above_the_nine_are_reported_and_refuse_nothing() {
        let family = Family::new();
        if family.keeps_mode("prod", 0o4640) {
            assert!(matches!(
                family.names("prod"),
                Err(SecretsError::OpenToOthers { mode: 0o4640, .. })
            ));
        }
        for mode in [0o4600, 0o2600, 0o1600] {
            if family.keeps_mode("prod", mode) {
                assert_eq!(
                    family.names("prod").unwrap(),
                    ["SHARED", "TOKEN"],
                    "mode {mode:o}"
                );
            }
        }
        family.mode("prod", 0o600);
    }

    #[test]
    fn a_file_is_refused_by_its_kind_then_its_mode_then_its_size_then_its_bytes() {
        let family = Family::new();
        let limit = usize::try_from(MAX_FILE_BYTES).unwrap();

        // The mode is looked at before the content, and the error holds its twelve bits.
        family.secrets("prod", &vec![0xff; limit + 1]);
        family.mode("prod", 0o640);
        assert!(matches!(
            family.names("prod"),
            Err(SecretsError::OpenToOthers { mode: 0o640, .. })
        ));
        // The size before the encoding.
        family.mode("prod", 0o600);
        assert!(matches!(
            family.names("prod"),
            Err(SecretsError::FileTooLarge { .. })
        ));
        // The encoding of the whole file before the fault of its first line.
        family.secrets("prod", b"bad line\nA=\xff\n");
        assert!(matches!(
            family.names("prod"),
            Err(SecretsError::NotUtf8 { line: 2, .. })
        ));
        // Exactly the limit is read.
        let mut bytes = b"A=made-up-1\n".to_vec();
        bytes.resize(limit, b'#');
        family.secrets("prod", &bytes);
        assert_eq!(family.names("prod").unwrap(), ["A"]);
        family.mode("prod", 0o400);
        assert_eq!(family.names("prod").unwrap(), ["A"]);

        // A file that is not there, and a folder in its place, which is not opened.
        fs::rename(family.file("prod"), family.file("away")).unwrap();
        assert!(matches!(
            family.names("prod"),
            Err(SecretsError::Read { source, .. }) if source.kind() == ErrorKind::NotFound
        ));
        fs::create_dir(family.file("prod")).unwrap();
        assert!(matches!(
            family.names("prod"),
            Err(SecretsError::NotAFile { space, file })
                if space.as_str() == "prod" && file == family.file("prod")
        ));
    }

    // Case 46 of task 136: a refusal of the open keeps the path as it was given, and an
    // error is the source of `Read` with its kind and its text unchanged.
    #[test]
    fn a_refusal_of_the_open_becomes_an_error_with_the_path_as_given() {
        match not_opened(space("prod"), "/e/cur/prod.env", Refused::NotAFile) {
            SecretsError::NotAFile { space, file } => {
                assert_eq!((space.as_str(), file.as_str()), ("prod", "/e/cur/prod.env"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
        let built = [
            (ErrorKind::NotFound, "a text of the test"),
            (ErrorKind::Other, "more than 40 symbolic links on the path"),
            (
                ErrorKind::Other,
                "a symbolic link took the place of a part of the path while it was read",
            ),
            (
                ErrorKind::PermissionDenied,
                "the symbolic link /tmp/l is not followed: it belongs to the user with the id 1002, and every user may write the folder that holds it",
            ),
            (
                ErrorKind::PermissionDenied,
                "the symbolic link /tmp/l may not be read by the user of the daemon",
            ),
        ];
        for (kind, text) in built {
            let refused = Refused::Io(std::io::Error::new(kind, text));
            match not_opened(space("prod"), "/e/cur/prod.env", refused) {
                SecretsError::Read {
                    space,
                    file,
                    source,
                } => {
                    assert_eq!((space.as_str(), file.as_str()), ("prod", "/e/cur/prod.env"));
                    assert_eq!(source.kind(), kind);
                    assert_eq!(source.to_string(), text);
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }
    }

    // S1, step 2, of task 136: a file of another owner is refused before its mode is looked
    // at, with both user ids. `/bin/sh` belongs to the user 0 and others may read it.
    #[test]
    fn a_file_of_another_owner_is_refused_before_its_mode() {
        use std::os::unix::fs::MetadataExt;
        let family = Family::new();
        let about = fs::metadata("/bin/sh").unwrap();
        let me = pero_platform::current_uid();
        fs::remove_file(family.file("prod")).unwrap();
        std::os::unix::fs::symlink("/bin/sh", family.file("prod")).unwrap();
        match family.names("prod") {
            Err(SecretsError::ForeignOwner {
                space,
                file,
                owner,
                daemon,
            }) => {
                assert_ne!(about.uid(), me);
                assert_eq!(space.as_str(), "prod");
                assert_eq!(file, family.file("prod"));
                assert_eq!((owner, daemon), (about.uid(), me));
            }
            // The user of the tests owns `/bin/sh`: the mode decides then.
            Err(SecretsError::OpenToOthers { .. }) => assert_eq!(about.uid(), me),
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn a_provider_keeps_nothing_of_a_file_between_two_calls() {
        let family = Family::new();
        let provider = family.provider();
        let token = [secret("TOKEN")];
        let first = ready(provider.fetch(&space("prod"), &token)).unwrap();
        family.secrets("prod", b"TOKEN=made-up-rotated\n");
        let second = ready(provider.fetch(&space("prod"), &token)).unwrap();
        assert_eq!(first[&token[0]].expose(), "made-up-prod");
        assert_eq!(second[&token[0]].expose(), "made-up-rotated");
        assert_eq!(provider, family.provider());
        assert_eq!(provider, provider.clone());
    }

    #[test]
    fn the_messages_of_not_defined_have_a_singular_and_a_plural() {
        let error = |names: &[&str]| SecretsError::NotDefined {
            space: space("archive"),
            names: names.iter().map(|name| secret(name)).collect(),
        };
        assert_eq!(
            error(&["PORTAL_TOKEN"]).to_string(),
            "the secret PORTAL_TOKEN is not defined in the space archive"
        );
        assert_eq!(
            error(&["PORTAL_TOKEN", "S3_KEY"]).to_string(),
            "the secrets PORTAL_TOKEN, S3_KEY are not defined in the space archive"
        );
    }
}
