//! The checks of the data root: nothing is touched before they have passed.
//!
//! The checks only look. They compare the data root with the root of the file system and
//! with the home folder by what the folders are, the device number and the file number that
//! the system reports, and not by how they are spelled: one folder can have several names
//! that no resolution of links brings together.
//!
//! Every look is made once, in the order of the checks, before the store is built and before
//! a line is written. The checks say what the folders were at that moment; nothing holds the
//! data root afterwards.

use std::ffi::OsString;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use super::error::RootError;

/// What the system answers for a path, following links: what the checks need of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The device number.
    pub(crate) device: u64,
    /// The file number.
    pub(crate) file: u64,
    /// The user id of the owner.
    pub(crate) owner: u32,
    /// Whether a folder is there.
    pub(crate) folder: bool,
}

impl Seen {
    /// Whether two answers name one entry: the same device number and file number.
    fn is(&self, other: &Seen) -> bool {
        self.device == other.device && self.file == other.file
    }
}

/// The two kinds of looks that the checks make: a path in, the answer of the system out.
pub(crate) trait Looks {
    /// What is at the path, following links.
    fn metadata(&self, path: &Path) -> io::Result<Seen>;
    /// The canonical path of the path.
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf>;
}

/// The looks of the standard library, which only read.
pub(crate) struct SystemLooks;

impl Looks for SystemLooks {
    fn metadata(&self, path: &Path) -> io::Result<Seen> {
        let metadata = std::fs::metadata(path)?;
        Ok(Seen {
            device: metadata.dev(),
            file: metadata.ino(),
            owner: metadata.uid(),
            folder: metadata.is_dir(),
        })
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(path)
    }
}

/// The rules of the configuration for a path, in its order: not empty, no control character,
/// absolute, no `..` among the parts that the `/` characters separate.
pub(crate) fn check_text(path: &str) -> Result<(), RootError> {
    if path.is_empty() {
        return Err(RootError::Empty);
    }
    if path.chars().any(char::is_control) {
        return Err(RootError::ControlCharacter {
            path: path.to_owned(),
        });
    }
    if !path.starts_with('/') {
        return Err(RootError::NotAbsolute {
            path: path.to_owned(),
        });
    }
    if path.split('/').any(|part| part == "..") {
        return Err(RootError::ParentComponent {
            path: path.to_owned(),
        });
    }
    Ok(())
}

/// The home folder of the checks: the text of the context when it is not empty and begins
/// with `/`. Anything else is no home folder.
fn home_text(home: Option<&str>) -> Option<&str> {
    home.filter(|home| home.starts_with('/'))
}

/// The looks that were made, each path once: a path that comes up again gets the answer it
/// got before.
struct Looked<'a, L: Looks> {
    looks: &'a L,
    seen: Vec<(PathBuf, Seen)>,
}

impl<L: Looks> Looked<'_, L> {
    fn metadata(&mut self, path: &Path) -> io::Result<Seen> {
        if let Some((_, seen)) = self.seen.iter().find(|(known, _)| known == path) {
            return Ok(*seen);
        }
        let seen = self.looks.metadata(path)?;
        self.seen.push((path.to_owned(), seen));
        Ok(seen)
    }
}

/// A refused look, with the path that was looked at.
fn inspect(path: &Path, source: io::Error) -> RootError {
    RootError::Inspect {
        path: path.to_string_lossy().into_owned(),
        source,
    }
}

/// Every check of the data root, in the order of the specification: the text, the root of
/// the file system as a text, the home folder as a text, what is at the path, the root of the
/// file system by what it is, the home folder upward and downward, and the owner.
///
/// `path` is the text of the settings, `home` the home folder as the context names it and
/// `user` the user of the context. Nothing is changed, and nothing below the data root is
/// opened or listed.
pub(crate) fn check<L: Looks>(
    path: &str,
    home: Option<&str>,
    user: u32,
    looks: &L,
) -> Result<(), RootError> {
    // The text.
    check_text(path)?;
    let root_path = Path::new(path);

    // The root of the file system, as a text.
    if root_path
        .components()
        .all(|component| component == Component::RootDir)
    {
        return Err(RootError::FileSystemRoot {
            path: path.to_owned(),
        });
    }

    // The home folder or a folder above it, as texts.
    let home = home_text(home);
    let home_folder = |home: &str| RootError::HomeFolder {
        path: path.to_owned(),
        home: home.to_owned(),
    };
    if let Some(home) = home
        && Path::new(home).starts_with(root_path)
    {
        return Err(home_folder(home));
    }

    // What is at the path. The identity and the owner of the data root are those of this
    // one answer.
    let mut looked = Looked {
        looks,
        seen: Vec::new(),
    };
    let root = match looked.metadata(root_path) {
        Ok(seen) => seen,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(RootError::Missing {
                path: path.to_owned(),
            });
        }
        Err(error) => return Err(inspect(root_path, error)),
    };
    if !root.folder {
        return Err(RootError::NotAFolder {
            path: path.to_owned(),
        });
    }

    // The root of the file system, by what it is.
    let top = Path::new("/");
    let top_seen = looked.metadata(top).map_err(|error| inspect(top, error))?;
    if top_seen.is(&root) {
        return Err(RootError::FileSystemRoot {
            path: path.to_owned(),
        });
    }

    if let Some(home) = home {
        check_home(path, home, &root, &mut looked).map_err(|refusal| match refusal {
            HomeRefusal::IsHome => home_folder(home),
            HomeRefusal::Other(error) => error,
        })?;
    }

    // The owner.
    if root.owner != user {
        return Err(RootError::NotOwner {
            path: path.to_owned(),
            owner: root.owner,
            user,
        });
    }
    Ok(())
}

/// Why the checks of the home folder refuse.
enum HomeRefusal {
    /// The data root is the home folder, a folder above it, or a folder below which the home
    /// folder lies under its own names.
    IsHome,
    /// A look was refused.
    Other(RootError),
}

/// The home folder against the data root, by what the folders are: upward, the canonical
/// home folder and every folder above it; downward, the data root joined with every tail of
/// that canonical path.
fn check_home<L: Looks>(
    path: &str,
    home: &str,
    root: &Seen,
    looked: &mut Looked<'_, L>,
) -> Result<(), HomeRefusal> {
    let home_path = Path::new(home);
    let canonical = match looked.looks.canonicalize(home_path) {
        Ok(canonical) => canonical,
        // A home folder that does not exist is no folder that could be harmed.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(HomeRefusal::Other(inspect(home_path, error))),
    };

    // Upward: the canonical home folder and every folder above it, as far as `/`.
    let mut home_seen = None;
    for folder in canonical.ancestors() {
        let seen = looked
            .metadata(folder)
            .map_err(|error| HomeRefusal::Other(inspect(folder, error)))?;
        if seen.is(root) {
            return Err(HomeRefusal::IsHome);
        }
        home_seen.get_or_insert(seen);
    }
    let Some(home_seen) = home_seen else {
        return Ok(());
    };

    // Downward: the data root joined with every tail of the canonical path, from the
    // shortest.
    let parts: Vec<_> = canonical
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    for first in (0..parts.len()).rev() {
        let mut below = OsString::from(path);
        for part in &parts[first..] {
            below.push("/");
            below.push(part);
        }
        let below = PathBuf::from(below);
        match looked.metadata(&below) {
            Ok(seen) if seen.is(&home_seen) => return Err(HomeRefusal::IsHome),
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) => {}
            Err(error) => return Err(HomeRefusal::Other(inspect(&below, error))),
        }
    }
    Ok(())
}
