//! The spaces of the daemon: the space files next to the main file, the folders of the spaces
//! root, the parents, and the values that the settings give every space.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pero_contracts::SpaceName;
use pero_contracts::api::{AccessLevel, ManagedBy};
use pero_contracts::workflow::{Hook, PoolName, VarName};
use serde::Deserialize;
use toml::Spanned;

use crate::access::{self, AccessSubject, RawAccess};
use crate::error::{ConfigError, ValueError, ValueOrigin, one_line};
use crate::file;
use crate::load::{Config, overlap};
use crate::settings::{DEFAULT_TIMEZONE, SPACE_FILE_SUFFIX, SPACE_FILES_FOLDER, SYSTEM_SPACE};
use crate::tables::{self, RawNotify, RawPools, RawVars, Source, TableOnly, Tables};
use crate::value;

/// The key `managed_by` of a space file.
const MANAGED_BY: &str = "managed_by";
/// The key `parent` of a space file.
const PARENT: &str = "parent";
/// The key `folder` of a space file.
const FOLDER: &str = "folder";
/// The key `apps_root` of a space file.
const APPS_ROOT: &str = "apps_root";
/// The key `timezone` of a space file.
const TIMEZONE: &str = "timezone";
/// The key `secrets_file` of a space file.
const SECRETS_FILE: &str = "secrets_file";

/// The spaces of the daemon, each with its values.
///
/// A space exists when it has a space file or a folder in the spaces root. The spaces are
/// read once, when the daemon starts: a change of a space file, of the folders of the spaces
/// root or of the main file takes effect at the next start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spaces {
    files_folder: Option<String>,
    spaces: Vec<Space>,
    ignored: Vec<IgnoredFolder>,
}

impl Spaces {
    /// Reads the space files next to the main file of `config` and the spaces root.
    ///
    /// The first failure of these steps is reported: the time zone of the daemon does not
    /// exist; the folder of the space files cannot be listed; a space file, in the byte order
    /// of the names, has a name that is no space name, cannot be read, is no valid document
    /// or holds a value that is refused; the spaces root cannot be listed; a parent names no
    /// space or has a parent itself. A folder of the spaces root that cannot be a space fails
    /// nothing: it is listed in `ignored()`.
    pub fn load(config: &Config) -> Result<Spaces, ConfigError> {
        if !zone_exists(config.timezone()) {
            return Err(ConfigError::UnknownTimeZone {
                value: config.timezone().to_owned(),
            });
        }

        let files_folder = config.file().map(files_folder);
        let mut drafts: BTreeMap<String, Draft> = BTreeMap::new();
        if let Some(folder) = &files_folder {
            for entry in space_files(folder)? {
                let name = entry.space_name()?;
                let text = file::read(&entry.path)?;
                let own = own_values(&name, &entry.path, &text, config)?;
                drafts.insert(
                    name.as_str().to_owned(),
                    Draft {
                        name,
                        file: Some(entry.path),
                        own,
                    },
                );
            }
        }

        let root = config.spaces_root().trim_end_matches('/');
        let mut ignored = Vec::new();
        for (name, kind) in root_entries(config.spaces_root())? {
            match kind {
                EntryKind::Unreadable => ignored.push(IgnoredFolder {
                    path: entry_path(root, &name.to_string_lossy()),
                    reason: IgnoredReason::Unreadable,
                }),
                EntryKind::Other => {}
                EntryKind::Folder => match root_folder(root, &name, &drafts) {
                    Ok(name) => {
                        drafts
                            .entry(name.as_str().to_owned())
                            .or_insert_with(|| Draft {
                                name,
                                file: None,
                                own: Own::default(),
                            });
                    }
                    Err(folder) => ignored.push(folder),
                },
            }
        }
        ignored.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));

        check_parents(&drafts)?;

        let spaces = drafts
            .values()
            .map(|draft| space(draft, &drafts, root, config))
            .collect();
        Ok(Spaces {
            files_folder,
            spaces,
            ignored,
        })
    }

    /// The folder of the space files; `None` when `config` had no main file. The folder
    /// need not exist.
    pub fn files_folder(&self) -> Option<&str> {
        self.files_folder.as_deref()
    }

    /// Every space, in the byte order of the names.
    pub fn all(&self) -> &[Space] {
        &self.spaces
    }

    /// The space of this name.
    pub fn get(&self, name: &SpaceName) -> Option<&Space> {
        self.spaces
            .binary_search_by(|space| space.name.as_str().cmp(name.as_str()))
            .ok()
            .and_then(|index| self.spaces.get(index))
    }

    /// What was found in the spaces root and is no space, in the byte order of the paths.
    /// The daemon writes each to its log.
    pub fn ignored(&self) -> &[IgnoredFolder] {
        &self.ignored
    }
}

/// One space with the values that the settings give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    name: SpaceName,
    file: Option<String>,
    managed_by: ManagedBy,
    parent: Option<SpaceName>,
    folder: Option<String>,
    apps_roots: Vec<String>,
    timezone: String,
    schedules_on: bool,
    vars: BTreeMap<VarName, String>,
    pools: BTreeMap<PoolName, Pool>,
    notify_failed: Vec<Hook>,
    notify_recovered: Vec<Hook>,
    secrets_file: Option<String>,
    access: BTreeMap<AccessSubject, AccessLevel>,
}

impl Space {
    /// The name of the space.
    pub fn name(&self) -> &SpaceName {
        &self.name
    }

    /// The path of the space file; `None` for a space that has none.
    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// Who owns the workflow files: the value of the space file, and the folder mode without
    /// one.
    pub fn managed_by(&self) -> ManagedBy {
        self.managed_by
    }

    /// The parent space that the space file names; `None` without one.
    pub fn parent(&self) -> Option<&SpaceName> {
        self.parent.as_ref()
    }

    /// The folder that holds the sources of a folder-managed space; `None` for an
    /// API-managed space. The folder need not exist.
    pub fn folder(&self) -> Option<&str> {
        self.folder.as_deref()
    }

    /// The apps roots, in the order in which an application is looked for. Never empty.
    pub fn apps_roots(&self) -> &[String] {
        &self.apps_roots
    }

    /// The time zone of a schedule that names none.
    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    /// Whether schedules are on by default.
    pub fn schedules_on(&self) -> bool {
        self.schedules_on
    }

    /// Every variable that a step of the space receives, with its value.
    pub fn vars(&self) -> &BTreeMap<VarName, String> {
        &self.vars
    }

    /// Every pool that a step of the space may name.
    pub fn pools(&self) -> &BTreeMap<PoolName, Pool> {
        &self.pools
    }

    /// The default notification commands for a failure, in their order.
    pub fn notify_failed(&self) -> &[Hook] {
        &self.notify_failed
    }

    /// The default notification commands for a recovery, in their order.
    pub fn notify_recovered(&self) -> &[Hook] {
        &self.notify_recovered
    }

    /// The secrets file that the space file names, as it is written; `None` without one.
    /// It is the own value: a child does not get the path of its parent. The file is not
    /// looked at when the spaces are read, so it need not exist.
    pub fn secrets_file(&self) -> Option<&str> {
        self.secrets_file.as_deref()
    }

    /// The setting `access`: the level that the space's own file gives each subject, which
    /// is `Reader` or `Member` and never `Administrator`. Empty without the key and for a
    /// space without a space file. It is the own value of the space: nothing comes from
    /// its parent or from the main file.
    pub fn access(&self) -> &BTreeMap<AccessSubject, AccessLevel> {
        &self.access
    }
}

/// A pool as one space sees it. Two spaces see the same pool exactly when the owner and the
/// name are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pool {
    /// Whose pool it is.
    pub owner: PoolOwner,
    /// The most steps that hold a place in the pool at the same time, from 1.
    pub limit: u32,
}

/// Who defines a pool.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PoolOwner {
    /// The main file: a pool of the daemon.
    Daemon,
    /// The space file of this space.
    Space(SpaceName),
}

/// An entry of the spaces root that is no space.
///
/// Its text is `{path} in the spaces root is ignored: {reason}`, with every control character
/// of the path replaced by U+FFFD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredFolder {
    /// The path of the entry: the spaces root, a `/` and the name of the entry, with every
    /// sequence that is not UTF-8 replaced by U+FFFD.
    pub path: String,
    /// Why it is no space.
    pub reason: IgnoredReason,
}

impl fmt::Display for IgnoredFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} in the spaces root is ignored: {}",
            one_line(&self.path),
            self.reason
        )
    }
}

/// Why an entry of the spaces root is no space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgnoredReason {
    /// The system does not say what the entry names. Writes `it cannot be read`.
    Unreadable,
    /// A folder whose name is no space name. Writes `its name is not the name of a space`.
    InvalidName,
    /// A folder named `system`. Writes `the name system belongs to the built-in space`.
    Reserved,
    /// A folder with the name of an API-managed space. Writes `the space of this name is
    /// managed through the API and keeps its workflow files in the data root`.
    ApiManaged,
    /// A folder with the name of a space whose file names another folder. Writes `the space
    /// of this name has another folder, set in its space file`.
    ExplicitFolder,
}

impl fmt::Display for IgnoredReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IgnoredReason::Unreadable => "it cannot be read",
            IgnoredReason::InvalidName => "its name is not the name of a space",
            IgnoredReason::Reserved => "the name system belongs to the built-in space",
            IgnoredReason::ApiManaged => {
                "the space of this name is managed through the API and keeps its workflow files in the data root"
            }
            IgnoredReason::ExplicitFolder => {
                "the space of this name has another folder, set in its space file"
            }
        })
    }
}

/// A space file as the TOML reader gives it: every key is optional, and a value keeps its
/// place in the text. The values are not checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceFileSettings {
    managed_by: Option<Spanned<String>>,
    parent: Option<Spanned<String>>,
    folder: Option<Spanned<String>>,
    apps_root: Option<Spanned<String>>,
    timezone: Option<Spanned<String>>,
    schedules_on: Option<bool>,
    vars: Option<RawVars>,
    pools: Option<RawPools>,
    notify: Option<TableOnly<RawNotify>>,
    secrets_file: Option<Spanned<String>>,
    access: Option<TableOnly<RawAccess>>,
}

/// The parent that a space file names, with the place of the value in the file.
#[derive(Debug)]
struct Parent {
    name: SpaceName,
    line: usize,
    column: usize,
}

/// The own values of a space: what its space file names. A space without a file has none.
#[derive(Debug, Default)]
struct Own {
    managed_by: Option<ManagedBy>,
    parent: Option<Parent>,
    folder: Option<String>,
    apps_root: Option<String>,
    timezone: Option<String>,
    schedules_on: Option<bool>,
    tables: Tables,
    secrets_file: Option<String>,
    access: BTreeMap<AccessSubject, AccessLevel>,
}

/// A space before the parents are checked and the values are put together.
#[derive(Debug)]
struct Draft {
    name: SpaceName,
    file: Option<String>,
    own: Own,
}

/// Whether a zone exists: its text is `UTC`, which is never looked up, or the time zone
/// database of the system has it under a name.
fn zone_exists(zone: &str) -> bool {
    zone == DEFAULT_TIMEZONE
        || jiff::tz::TimeZone::get(zone).is_ok_and(|found| found.iana_name().is_some())
}

/// The folder of the space files for the text of the path of the main file: the text up to
/// and including its last `/`, followed by `spaces.d`. Nothing is resolved.
fn files_folder(main_file: &str) -> String {
    let folder = match main_file.rfind('/') {
        Some(slash) => main_file.get(..=slash).unwrap_or_default(),
        None => "",
    };
    format!("{folder}{SPACE_FILES_FOLDER}")
}

/// An entry of the folder of the space files that is a space file.
#[derive(Debug, PartialEq, Eq)]
struct SpaceFileEntry {
    /// The name of the entry without `.toml`.
    name: String,
    /// The folder, a `/` and the name of the entry.
    path: String,
}

impl SpaceFileEntry {
    /// The entry of this name, when the name is that of a space file: it does not start with
    /// `.` and ends with `.toml`. The name is read with every sequence that is not UTF-8
    /// replaced by U+FFFD.
    fn of(folder: &str, entry: &OsStr) -> Option<SpaceFileEntry> {
        let entry = entry.to_string_lossy();
        if entry.starts_with('.') {
            return None;
        }
        let name = entry.strip_suffix(SPACE_FILE_SUFFIX)?;
        Some(SpaceFileEntry {
            name: name.to_owned(),
            path: format!("{folder}/{entry}"),
        })
    }

    /// The space of the file. The file is not opened for this.
    fn space_name(&self) -> Result<SpaceName, ConfigError> {
        let name =
            SpaceName::new(self.name.as_str()).map_err(|source| ConfigError::SpaceFileName {
                file: self.path.clone(),
                source,
            })?;
        if name.as_str() == SYSTEM_SPACE {
            return Err(ConfigError::ReservedSpace {
                file: self.path.clone(),
            });
        }
        Ok(name)
    }
}

/// The space files of the folder, in the byte order of their names. A folder that does not
/// exist has none.
fn space_files(folder: &str) -> Result<Vec<SpaceFileEntry>, ConfigError> {
    let failed = |source| ConfigError::ReadSpaceFiles {
        folder: folder.to_owned(),
        source,
    };
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(failed)?;
        files.extend(SpaceFileEntry::of(folder, &entry.file_name()));
    }
    files.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    Ok(files)
}

/// The own values of the space `name` from the text of its space file, checked in the order
/// of the specification: the mode, the parent, the folder, the apps root, the time zone, the
/// three tables, then the paths against the mode, the data root and the socket, then the
/// secrets file, and last the access. Only the text of the path of the secrets file is
/// checked: nothing is asked about the file. Nothing is asked about a name of the access.
fn own_values(
    name: &SpaceName,
    file: &str,
    text: &str,
    config: &Config,
) -> Result<Own, ConfigError> {
    let raw: SpaceFileSettings = file::parse(file, text)?;
    let source = Source { file, text };
    let path = |value: &String| value::check_path(value).map(|()| value.clone());

    let managed_by = source.optional(MANAGED_BY, &raw.managed_by, |value| mode(value))?;
    let parent = source.optional(PARENT, &raw.parent, |value| {
        let parent = SpaceName::new(value.as_str())?;
        if parent.as_str() == SYSTEM_SPACE {
            return Err(ValueError::SystemParent);
        }
        if parent == *name {
            return Err(ValueError::OwnParent {
                value: value.clone(),
            });
        }
        Ok(parent)
    })?;
    let parent = match (parent, &raw.parent) {
        (Some(name), Some(value)) => {
            let (line, column) = file::place(text, value.span().start);
            Some(Parent { name, line, column })
        }
        _ => None,
    };
    let folder = source.optional(FOLDER, &raw.folder, path)?;
    let apps_root = source.optional(APPS_ROOT, &raw.apps_root, path)?;
    let timezone = source.optional(TIMEZONE, &raw.timezone, |value| {
        value::check_text(value)?;
        if !zone_exists(value) {
            return Err(ValueError::UnknownTimeZone {
                value: value.clone(),
            });
        }
        Ok(value.clone())
    })?;
    let tables = tables::tables(
        source,
        raw.vars.as_ref(),
        raw.pools.as_ref(),
        raw.notify.as_ref(),
    )?;

    if let (Some(ManagedBy::Api), Some(folder)) = (managed_by, &raw.folder) {
        return Err(source.refuse(FOLDER, folder.span().start, ValueError::FolderOfApiSpace));
    }
    let paths = [(FOLDER, &raw.folder), (APPS_ROOT, &raw.apps_root)];
    for (setting, value) in paths {
        source.optional(setting, value, |value| {
            if overlap(value, config.data_root()) {
                return Err(ValueError::OverlapsDataRoot {
                    value: value.clone(),
                    data_root: config.data_root().to_owned(),
                });
            }
            Ok(())
        })?;
    }
    for (setting, value) in paths {
        source.optional(setting, value, |value| {
            if overlap(value, config.socket()) {
                return Err(ValueError::OverlapsSocket {
                    value: value.clone(),
                    socket: config.socket().to_owned(),
                });
            }
            Ok(())
        })?;
    }

    let secrets_file = source.optional(SECRETS_FILE, &raw.secrets_file, |value| {
        let folder = raw.folder.as_ref().map(|folder| folder.get_ref().as_str());
        secrets_file(value, folder, config)
    })?;
    let access = access::access(source, raw.access.as_ref())?;

    Ok(Own {
        managed_by,
        parent,
        folder,
        apps_root,
        timezone,
        schedules_on: raw.schedules_on,
        tables,
        secrets_file,
        access,
    })
}

/// The value of `secrets_file`, checked as a text: a path, which overlaps neither the data
/// root, the socket, the spaces root nor the folder that the same space file names.
fn secrets_file(value: &str, folder: Option<&str>, config: &Config) -> Result<String, ValueError> {
    value::check_path(value)?;
    if overlap(value, config.data_root()) {
        return Err(ValueError::OverlapsDataRoot {
            value: value.to_owned(),
            data_root: config.data_root().to_owned(),
        });
    }
    if overlap(value, config.socket()) {
        return Err(ValueError::SecretsFileOverlapsSocket {
            value: value.to_owned(),
            socket: config.socket().to_owned(),
        });
    }
    if overlap(value, config.spaces_root()) {
        return Err(ValueError::SecretsFileInSpacesRoot {
            value: value.to_owned(),
            spaces_root: config.spaces_root().to_owned(),
        });
    }
    match folder {
        Some(folder) if overlap(value, folder) => Err(ValueError::SecretsFileInFolder {
            value: value.to_owned(),
            folder: folder.to_owned(),
        }),
        _ => Ok(value.to_owned()),
    }
}

/// A mode: exactly the text `folder` or the text `api`.
fn mode(value: &str) -> Result<ManagedBy, ValueError> {
    match value {
        "folder" => Ok(ManagedBy::Folder),
        "api" => Ok(ManagedBy::Api),
        _ => Err(ValueError::NotAManagementMode {
            value: value.to_owned(),
        }),
    }
}

/// What an entry of the spaces root names, with links followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    /// A folder, or a link to one.
    Folder,
    /// Anything else. It is passed over.
    Other,
    /// The system does not say.
    Unreadable,
}

/// The entries of the spaces root whose names do not start with `.`, each with what it
/// names. A spaces root that does not exist has none.
fn root_entries(spaces_root: &str) -> Result<Vec<(OsString, EntryKind)>, ConfigError> {
    let failed = |source| ConfigError::ReadSpacesRoot {
        path: spaces_root.to_owned(),
        source,
    };
    let entries = match fs::read_dir(spaces_root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(error)),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name();
        if name.as_encoded_bytes().starts_with(b".") {
            continue;
        }
        // One question, with links followed. A named pipe is asked about and never opened.
        let kind = match fs::metadata(entry.path()) {
            Ok(kind) if kind.is_dir() => EntryKind::Folder,
            Ok(_) => EntryKind::Other,
            Err(_) => EntryKind::Unreadable,
        };
        found.push((name, kind));
    }
    Ok(found)
}

/// The path of an entry of the spaces root: the root without the `/` characters at its end,
/// a `/` and the name.
fn entry_path(root: &str, name: &str) -> String {
    format!("{root}/{name}")
}

/// The space that a folder of the spaces root is the folder of, or why it is ignored. `root`
/// is the spaces root without the `/` characters at its end, and `drafts` holds the spaces
/// that have a space file.
fn root_folder(
    root: &str,
    entry: &OsStr,
    drafts: &BTreeMap<String, Draft>,
) -> Result<SpaceName, IgnoredFolder> {
    let entry = entry.to_string_lossy();
    let path = entry_path(root, &entry);
    let reason = match SpaceName::new(&*entry) {
        Err(_) => IgnoredReason::InvalidName,
        Ok(name) if name.as_str() == SYSTEM_SPACE => IgnoredReason::Reserved,
        Ok(name) => match drafts.get(name.as_str()).map(|draft| &draft.own) {
            Some(own) if own.managed_by == Some(ManagedBy::Api) => IgnoredReason::ApiManaged,
            Some(Own {
                folder: Some(folder),
                ..
            }) if !same_components(folder, &path) => IgnoredReason::ExplicitFolder,
            _ => return Ok(name),
        },
    };
    Err(IgnoredFolder { path, reason })
}

/// Whether two paths have the same components, as texts: a `/` at the end, a repeated `/`
/// and a `.` do not count.
fn same_components(a: &str, b: &str) -> bool {
    Path::new(a).components().eq(Path::new(b).components())
}

/// Checks the parents: for the spaces that name one, in the byte order of their names, that
/// the parent is a space and then that it has no parent itself.
fn check_parents(drafts: &BTreeMap<String, Draft>) -> Result<(), ConfigError> {
    for draft in drafts.values() {
        let (Some(parent), Some(file)) = (&draft.own.parent, &draft.file) else {
            continue;
        };
        let refuse = |source| ConfigError::Value {
            setting: PARENT,
            origin: ValueOrigin::File {
                file: file.clone(),
                line: parent.line,
                column: parent.column,
            },
            source,
        };
        let Some(found) = drafts.get(parent.name.as_str()) else {
            return Err(refuse(ValueError::UnknownSpace {
                value: parent.name.as_str().to_owned(),
            }));
        };
        if let Some(grandparent) = &found.own.parent {
            return Err(refuse(ValueError::ParentHasParent {
                value: parent.name.as_str().to_owned(),
                parent: grandparent.name.as_str().to_owned(),
            }));
        }
    }
    Ok(())
}

/// One space with its values, in the order of the concept: the daemon, the parent, the space.
fn space(draft: &Draft, drafts: &BTreeMap<String, Draft>, root: &str, config: &Config) -> Space {
    let own = &draft.own;
    let parent = own.parent.as_ref().map(|parent| &parent.name);
    // The own values of the parent; a parent has no parent, so this is one level.
    let above = parent
        .and_then(|parent| drafts.get(parent.as_str()))
        .map(|parent| (&parent.name, &parent.own));
    let managed_by = own.managed_by.unwrap_or(ManagedBy::Folder);

    let folder = match managed_by {
        ManagedBy::Api => None,
        ManagedBy::Folder => Some(
            own.folder
                .clone()
                .unwrap_or_else(|| entry_path(root, draft.name.as_str())),
        ),
    };
    let apps_roots = own
        .apps_root
        .iter()
        .cloned()
        .chain([config.apps_root().to_owned()])
        .collect();
    let timezone = own
        .timezone
        .as_deref()
        .or(above.and_then(|(_, above)| above.timezone.as_deref()))
        .unwrap_or(config.timezone())
        .to_owned();

    let mut vars = config.vars().clone();
    let mut pools: BTreeMap<PoolName, Pool> = config
        .pools()
        .iter()
        .map(|(name, limit)| (name.clone(), pool(PoolOwner::Daemon, *limit)))
        .collect();
    for (owner, values) in above.into_iter().chain([(&draft.name, own)]) {
        vars.extend(values.tables.vars.clone());
        pools.extend(
            values
                .tables
                .pools
                .iter()
                .map(|(name, limit)| (name.clone(), pool(PoolOwner::Space(owner.clone()), *limit))),
        );
    }

    Space {
        name: draft.name.clone(),
        file: draft.file.clone(),
        managed_by,
        parent: parent.cloned(),
        folder,
        apps_roots,
        timezone,
        schedules_on: own.schedules_on.unwrap_or(config.schedules_on()),
        vars,
        pools,
        notify_failed: match &own.tables.failed {
            Some(commands) => commands.clone(),
            None => config.notify_failed().to_vec(),
        },
        notify_recovered: match &own.tables.recovered {
            Some(commands) => commands.clone(),
            None => config.notify_recovered().to_vec(),
        },
        secrets_file: own.secrets_file.clone(),
        // The own value alone: access is not inherited, so `above` is not looked at.
        access: own.access.clone(),
    }
}

/// A pool with its owner and its limit.
fn pool(owner: PoolOwner, limit: u32) -> Pool {
    Pool { owner, limit }
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStringExt;

    use pero_contracts::NameError;

    use super::*;
    use crate::environment::Environment;

    // Test case 26.
    #[test]
    fn the_folder_of_the_space_files_is_found_from_the_text_of_the_path() {
        for (main_file, folder) in [
            ("pero.toml", "spaces.d"),
            ("a/pero.toml", "a/spaces.d"),
            ("conf//pero.toml", "conf//spaces.d"),
            ("/pero.toml", "/spaces.d"),
            ("/etc/pero/pero.toml", "/etc/pero/spaces.d"),
        ] {
            assert_eq!(files_folder(main_file), folder, "{main_file}");
        }
    }

    // Test case 73.
    #[test]
    fn a_name_that_is_not_utf8_is_read_with_the_replacement_character() {
        let entry = OsString::from_vec(b"pr\xffd.toml".to_vec());
        let file = SpaceFileEntry::of("/e/spaces.d", &entry).unwrap();
        assert_eq!(file.path, "/e/spaces.d/pr\u{fffd}d.toml");
        match file.space_name() {
            Err(ConfigError::SpaceFileName { file, source }) => {
                assert_eq!(file, "/e/spaces.d/pr\u{fffd}d.toml");
                assert_eq!(
                    source,
                    NameError::InvalidCharacter {
                        what: "space name",
                        value: "pr\u{fffd}d".to_owned(),
                        character: '\u{fffd}',
                        position: 2,
                    }
                );
            }
            other => panic!("unexpected result: {other:?}"),
        }

        let folder = OsString::from_vec(b"x\xff".to_vec());
        assert_eq!(
            root_folder("/s", &folder, &BTreeMap::new()),
            Err(IgnoredFolder {
                path: "/s/x\u{fffd}".to_owned(),
                reason: IgnoredReason::InvalidName,
            })
        );
    }

    // Test case 73, on the file system: skipped where such a name cannot be created.
    #[test]
    fn a_folder_with_a_name_that_is_not_utf8_is_ignored_where_it_can_be_created() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().to_str().unwrap();
        let name = OsString::from_vec(b"x\xff".to_vec());
        if fs::create_dir(folder.path().join(&name)).is_err() {
            return;
        }
        let env = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", root),
            ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
            ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ]);
        let spaces = Spaces::load(&Config::load(None, &env).unwrap()).unwrap();
        assert!(spaces.all().is_empty());
        assert_eq!(
            spaces.ignored(),
            [IgnoredFolder {
                path: format!("{root}/x\u{fffd}"),
                reason: IgnoredReason::InvalidName,
            }]
        );
    }

    #[test]
    fn an_entry_is_a_space_file_by_its_name_alone() {
        let of = |name: &str| SpaceFileEntry::of("d", OsStr::new(name));
        for passed_over in [
            "README",
            "prod.toml.bak",
            "prod.TOML",
            ".prod.toml",
            ".toml",
            "toml",
        ] {
            assert_eq!(of(passed_over), None, "{passed_over}");
        }
        assert_eq!(
            of("prod.toml"),
            Some(SpaceFileEntry {
                name: "prod".to_owned(),
                path: "d/prod.toml".to_owned(),
            })
        );
        assert!(matches!(
            of("system.toml").unwrap().space_name(),
            Err(ConfigError::ReservedSpace { file }) if file == "d/system.toml"
        ));
    }

    #[test]
    fn utc_exists_without_a_lookup_and_a_zone_without_a_name_does_not() {
        assert!(zone_exists("UTC"));
        for unknown in ["Mars/Olympus", "+02:00", "Etc/Unknown", "", "a\nb"] {
            assert!(!zone_exists(unknown), "{unknown:?}");
        }
    }

    #[test]
    fn two_paths_are_one_folder_by_their_components() {
        assert!(same_components("/s/prod/", "/s/prod"));
        assert!(same_components("/s/./prod", "/s//prod"));
        assert!(!same_components("/s/Prod", "/s/prod"));
        assert!(!same_components("/s", "/s/prod"));
    }

    #[test]
    fn a_space_file_and_a_folder_give_one_space_with_the_values_of_both() {
        let folder = tempfile::tempdir().unwrap();
        let t = folder.path().to_str().unwrap();
        fs::create_dir_all(format!("{t}/spaces.d")).unwrap();
        fs::create_dir_all(format!("{t}/spaces/prod")).unwrap();
        fs::create_dir_all(format!("{t}/spaces/dev")).unwrap();
        fs::write(format!("{t}/pero.toml"), "[pools]\ndb = 4\nnet = 8\n").unwrap();
        fs::write(
            format!("{t}/spaces.d/prod.toml"),
            "schedules_on = false\n[pools]\ndb = 2\n[vars]\nA = \"p\"\n",
        )
        .unwrap();
        fs::write(
            format!("{t}/spaces.d/dev.toml"),
            "managed_by = \"api\"\nparent = \"prod\"\n",
        )
        .unwrap();
        let env = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", format!("{t}/spaces/")),
            ("PERO_DAEMON_APPS_ROOT", "/x/apps".to_owned()),
            ("PERO_DAEMON_DATA_ROOT", "/x/data".to_owned()),
        ]);
        let main_file = format!("{t}/pero.toml");
        let config = Config::load(Some(Path::new(&main_file)), &env).unwrap();
        let spaces = Spaces::load(&config).unwrap();

        let names: Vec<&str> = spaces.all().iter().map(|s| s.name().as_str()).collect();
        assert_eq!(names, ["dev", "prod"]);
        assert_eq!(
            spaces.ignored(),
            [IgnoredFolder {
                path: format!("{t}/spaces/dev"),
                reason: IgnoredReason::ApiManaged,
            }]
        );
        let prod_name = SpaceName::new("prod").unwrap();
        let dev = spaces.get(&SpaceName::new("dev").unwrap()).unwrap();
        let prod = spaces.get(&prod_name).unwrap();
        assert_eq!(dev.folder(), None);
        assert_eq!(dev.parent(), Some(&prod_name));
        assert!(dev.schedules_on());
        assert!(!prod.schedules_on());
        assert_eq!(dev.vars(), prod.vars());
        assert_eq!(dev.pools(), prod.pools());
        let owners: Vec<&PoolOwner> = prod.pools().values().map(|pool| &pool.owner).collect();
        assert_eq!(owners, [&PoolOwner::Space(prod_name), &PoolOwner::Daemon]);
        assert_eq!(prod.folder(), Some(format!("{t}/spaces/prod").as_str()));
        assert_eq!(prod.apps_roots(), ["/x/apps"]);
        assert_eq!(spaces.get(&SpaceName::new("pro").unwrap()), None);
    }

    // S8: the access of a space is its own value. A subject that the space and its parent
    // both name keeps, in each of the two, the level that the file of that space gives it:
    // the higher of the two levels reaches neither the child nor the parent, and a subject
    // that only one of them names stays with that one.
    #[test]
    fn a_subject_that_a_space_and_its_parent_name_keeps_the_level_of_each_file() {
        let folder = tempfile::tempdir().unwrap();
        let t = folder.path().to_str().unwrap();
        fs::create_dir_all(format!("{t}/spaces.d")).unwrap();
        fs::create_dir_all(format!("{t}/spaces/only-folder")).unwrap();
        fs::write(
            format!("{t}/pero.toml"),
            "[administrators]\nusers = [\"alice\"]\ngroups = [\"eng\"]\n",
        )
        .unwrap();
        fs::write(
            format!("{t}/spaces.d/team.toml"),
            "[access.users]\nalice = \"member\"\nbob = \"reader\"\n[access.groups]\neng = \"reader\"\nleads = \"member\"\n",
        )
        .unwrap();
        fs::write(
            format!("{t}/spaces.d/low.toml"),
            "parent = \"team\"\n[access.users]\nalice = \"reader\"\n[access.groups]\neng = \"member\"\n",
        )
        .unwrap();
        fs::write(
            format!("{t}/spaces.d/high.toml"),
            "parent = \"team\"\n[access.users]\nbob = \"member\"\ndana = \"member\"\n",
        )
        .unwrap();
        fs::write(format!("{t}/spaces.d/bare.toml"), "parent = \"team\"\n").unwrap();
        let env = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", format!("{t}/spaces").as_str()),
            ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
            ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ]);
        let main_file = format!("{t}/pero.toml");
        let config = Config::load(Some(Path::new(&main_file)), &env).unwrap();
        let spaces = Spaces::load(&config).unwrap();

        let user = |name: &str| AccessSubject::User(name.to_owned());
        let group = |name: &str| AccessSubject::Group(name.to_owned());
        let access = |name: &str| {
            spaces
                .get(&SpaceName::new(name).unwrap())
                .unwrap()
                .access()
                .clone()
        };
        assert_eq!(
            access("team"),
            BTreeMap::from([
                (user("alice"), AccessLevel::Member),
                (user("bob"), AccessLevel::Reader),
                (group("eng"), AccessLevel::Reader),
                (group("leads"), AccessLevel::Member),
            ])
        );
        assert_eq!(
            access("low"),
            BTreeMap::from([
                (user("alice"), AccessLevel::Reader),
                (group("eng"), AccessLevel::Member),
            ])
        );
        assert_eq!(
            access("high"),
            BTreeMap::from([
                (user("bob"), AccessLevel::Member),
                (user("dana"), AccessLevel::Member),
            ])
        );
        // Nothing comes from the parent, from the main file or from a folder.
        assert_eq!(access("bare"), BTreeMap::new());
        assert_eq!(access("only-folder"), BTreeMap::new());
    }
}
