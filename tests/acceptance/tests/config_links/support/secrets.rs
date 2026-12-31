//! The helpers of case 30 for a secrets file. They are a copy of those of `config_open`: the
//! case folder with its main file and its space file, the provider, one poll of `fetch`, and
//! the questions about its answer.
//!
//! No value is a real secret: the one value of the case is plainly made up, `made-up-one`.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_config::{
    Config, EnvFileSecrets, Environment, SecretProvider, SecretValue, SecretsError, Spaces,
};
use pero_contracts::SpaceName;
use pero_contracts::workflow::SecretName;

use super::{Folder, chain, dir, file};

/// The bytes of the secrets file of the case: the name `A` with a value that is plainly made
/// up, and a line feed.
pub const OWN: &[u8] = b"A=made-up-one\n";

/// The value of `A` in [`OWN`].
pub const VALUE: &str = "made-up-one";

/// The answer of `fetch`.
pub type Fetched = Result<BTreeMap<SecretName, SecretValue>, SecretsError>;

/// “A case folder as `config_open` has it”: a new temporary folder with the file `pero.toml`,
/// whose text is empty, and the empty folder `spaces`.
pub fn case_folder() -> Folder {
    let folder = Folder::bare();
    file(&folder.at("pero.toml"), b"");
    dir(&folder.at("spaces"));
    folder
}

/// Writes the file `<t>/spaces.d/<x>.toml` with the one line `secrets_file = '<p>'`.
pub fn named(folder: &Folder, x: &str, p: &str) {
    assert!(
        !p.contains('\''),
        "the secrets path {p:?} holds a single quote and cannot stand between two"
    );
    file(
        &folder.at(&format!("spaces.d/{x}.toml")),
        format!("secrets_file = '{p}'\n").as_bytes(),
    );
}

/// The provider of a round: `EnvFileSecrets::new(&s)`, with `s` from `Spaces::load(&c)` and
/// `c` from `Config::load(Some("<t>/pero.toml"), &Environment::new(ROOTS))`. Both must
/// succeed.
pub fn provider(folder: &Folder) -> EnvFileSecrets {
    let main = folder.at("pero.toml");
    let spaces_root = folder.at("spaces");
    // `ROOTS` of the test case. Nothing looks at the three paths below `/x`.
    let roots = [
        ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
        ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
        ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
    ];
    let config = match Config::load(
        Some(Path::new(&main)),
        &Environment::new(roots.iter().copied()),
    ) {
        Ok(config) => config,
        Err(error) => panic!(
            "the main file {main:?} of the case must load, and Config::load returned {error:?}: \
             {}",
            chain(&error)
        ),
    };
    match Spaces::load(&config) {
        Ok(spaces) => EnvFileSecrets::new(&spaces),
        Err(error) => panic!(
            "the spaces of the case must load, and Spaces::load returned {error:?}: {}",
            chain(&error)
        ),
    }
}

/// A space name of a test.
pub fn space_name(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// `fetch` of the provider for a space and its names, polled once with a context made of
/// `std::task::Waker::noop()`. There is no runtime. `None` when the future is pending.
pub fn fetch_once(
    provider: &EnvFileSecrets,
    space: &SpaceName,
    names: &[SecretName],
) -> Option<Fetched> {
    let mut future = pin!(provider.fetch(space, names));
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(answer) => Some(answer),
        Poll::Pending => None,
    }
}

/// The answer of a `fetch` with the values exposed, so that a message can show them: every
/// value of a test is plainly made up, and `Debug` of a `SecretValue` shows none.
pub fn exposed(answer: &Fetched) -> Result<BTreeMap<String, String>, &SecretsError> {
    match answer {
        Ok(found) => Ok(found
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.expose().to_owned()))
            .collect()),
        Err(error) => Err(error),
    }
}

/// Whether an answer is `Ok` with the one key `A` whose `expose()` is `value`.
pub fn is_value(answer: &Fetched, value: &str) -> bool {
    match answer {
        Ok(found) => {
            found.len() == 1
                && found
                    .iter()
                    .all(|(name, found)| name.as_str() == "A" && found.expose() == value)
        }
        Err(_) => false,
    }
}

/// Whether an answer is `SecretsError::ForeignOwner` with the space `x`, the file `p`, the
/// owner `o` and the daemon `d`.
pub fn is_foreign_owner(answer: &Fetched, x: &str, p: &str, o: u32, d: u32) -> bool {
    matches!(
        answer,
        Err(SecretsError::ForeignOwner { space, file, owner, daemon })
            if space.as_str() == x && file == p && *owner == o && *daemon == d
    )
}

/// Whether an answer is `SecretsError::OpenToOthers` with the space `x`, the file `p` and the
/// mode `m`.
pub fn is_open_to_others(answer: &Fetched, x: &str, p: &str, m: u32) -> bool {
    matches!(
        answer,
        Err(SecretsError::OpenToOthers { space, file, mode })
            if space.as_str() == x && file == p && *mode == m
    )
}

/// `o` and `m` of case 30: the owner of `/bin/sh` and its mode `& 0o7777`, asked with
/// `std::fs::metadata`, which follows links. The case fails unless the path names a regular
/// file with a permission for others.
pub fn owner_and_mode_of_sh() -> (u32, u32) {
    let about = match fs::metadata("/bin/sh") {
        Ok(about) => about,
        Err(error) => panic!("case 30 cannot run: cannot ask about /bin/sh: {error}"),
    };
    let mode = about.mode() & 0o7777;
    assert!(
        about.is_file() && mode & 0o007 != 0,
        "case 30 cannot run: /bin/sh must name a regular file with a permission for others, and \
         it names an entry of the mode {mode:04o} that is{} a regular file",
        if about.is_file() { "" } else { " not" }
    );
    (about.uid(), mode)
}
