//! The daemon commands: the status of the daemon with its load and the spaces of the caller,
//! reload, secret names and space variables.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use schemars::JsonSchema;
use serde::de::{Deserializer, Error as _, IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Serialize};

use super::access::AccessLevel;
use super::check::CheckFinding;
use super::command::Command;
use crate::ids::{SpaceName, WorkflowName};
use crate::workflow::{PoolName, SecretName, VarName};

/// Who owns the workflow files of a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ManagedBy {
    /// The folder of the space is the source of truth, and it is kept from outside. Through
    /// the API its workflows are read, checked and run, and not changed.
    Folder,
    /// The daemon owns the files: workflows are created, changed and deleted through the API.
    Api,
}

impl ManagedBy {
    /// The text of the mode, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            ManagedBy::Folder => "folder",
            ManagedBy::Api => "api",
        }
    }
}

impl fmt::Display for ManagedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How many steps run and wait under one limit: the global limit of the daemon, or a pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepLoad {
    /// The most steps that run at the same time.
    pub limit: u32,
    /// The steps that are running now.
    pub running: u32,
    /// The steps that are ready to run and wait for a place.
    pub waiting: u32,
}

/// One space that the caller sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceStatus {
    /// The name of the space.
    pub space: SpaceName,
    /// The level of the caller in the space.
    pub level: AccessLevel,
    /// Who owns the workflow files of the space.
    pub managed_by: ManagedBy,
    /// The parent space, from which the space inherits variables, secrets, pools and the time
    /// zone. Absent when the space has none, and when the caller has no level in the parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<SpaceName>,
    /// The time zone of a schedule that names none: the zone that the settings give the
    /// space, its own or an inherited one, and `UTC` when none is set.
    pub timezone: String,
    /// True when schedules are on by default in the space: a workflow that nobody paused or
    /// resumed runs on its schedule. False when such a workflow is paused.
    pub schedules_on: bool,
    /// The pools that a step of the space may name, by name, each with its load: its own
    /// pools and those that it inherits.
    pub pools: BTreeMap<PoolName, StepLoad>,
}

/// Shows the daemon: its version, its load, and the spaces that the caller sees, with the
/// level of the caller and the pools of each.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DaemonStatusRequest {}

impl Command for DaemonStatusRequest {
    type Response = DaemonStatus;
    const NAME: &'static str = "daemon_status";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        None
    }
}

/// The answer of `daemon_status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DaemonStatus {
    /// The version of the binary of the daemon.
    pub version: String,
    /// The global limit on steps and its use, counted over all spaces.
    pub steps: StepLoad,
    /// The spaces that the caller sees, in the order of their names.
    pub spaces: Vec<SpaceStatus>,
}

impl DaemonStatus {
    /// The answer with these spaces, in the order of their names.
    ///
    /// Every entry is kept as it was given, and entries with the same name keep the order
    /// they were given in.
    pub fn new(
        version: impl Into<String>,
        steps: StepLoad,
        mut spaces: Vec<SpaceStatus>,
    ) -> DaemonStatus {
        // A stable sort: equal names keep the order of the argument.
        spaces.sort_by(|a, b| a.space.cmp(&b.space));
        DaemonStatus {
            version: version.into(),
            steps,
            spaces,
        }
    }
}

/// The member `version` of a JSON object, read without the other members.
struct VersionOnly(String);

impl<'de> Deserialize<'de> for VersionOnly {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct VersionVisitor;

        impl<'de> Visitor<'de> for VersionVisitor {
            type Value = VersionOnly;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object with the member version")
            }

            // Only an object is taken: a list is refused, also one that holds a string.
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut version: Option<String> = None;
                while let Some(name) = map.next_key::<String>()? {
                    if name == "version" {
                        if version.is_some() {
                            return Err(A::Error::duplicate_field("version"));
                        }
                        version = Some(map.next_value::<String>()?);
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                version
                    .map(VersionOnly)
                    .ok_or_else(|| A::Error::missing_field("version"))
            }
        }

        deserializer.deserialize_map(VersionVisitor)
    }
}

/// The version that the body of a successful answer of `daemon_status` names, read without
/// the rest of the answer. `None` when the body is not a JSON object with a member `version`
/// that is a string.
///
/// Every other member of the object is passed over, so the version of a daemon of another
/// build can be read. `None` also when the member occurs twice, when anything but white
/// space follows the object, and when the bytes are not UTF-8.
pub fn daemon_version(body: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(body).ok()?;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let VersionOnly(version) = VersionOnly::deserialize(&mut deserializer).ok()?;
    deserializer.end().ok()?;
    Some(version)
}

/// Makes the daemon read the workflow files of folder-managed spaces now, without waiting
/// for its periodic check. The answer lists the files it accepted, rejected or found gone,
/// and every file and folder that it could not read: such a path is listed as rejected, and
/// no workflow that was read from it or from a file below it is removed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DaemonReloadRequest {
    /// Only this space. Without it: every space in which the caller has at least the level
    /// `member`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<SpaceName>,
}

impl Command for DaemonReloadRequest {
    type Response = DaemonReloadResponse;
    const NAME: &'static str = "daemon_reload";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        self.space.as_ref()
    }
}

/// What a reload did with one workflow file, or with one path that it could not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReloadOutcome {
    /// The file is new or changed and passed the check: it is the accepted version now.
    Accepted,
    /// The file failed the check, or another file of the space names the same workflow, or
    /// the daemon could not read what is at the path, which can be a folder. The daemon keeps
    /// the version it had accepted before, if the workflow has one, and removes no workflow
    /// that was read from this path or from a file below it.
    Rejected,
    /// No workflow file of the space names an accepted workflow any more: the workflow was
    /// removed from the space.
    Removed,
}

impl ReloadOutcome {
    /// The text of the outcome, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            ReloadOutcome::Accepted => "accepted",
            ReloadOutcome::Rejected => "rejected",
            ReloadOutcome::Removed => "removed",
        }
    }
}

impl fmt::Display for ReloadOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read, or one workflow that the reload removed and whose record names no file; and what
/// the reload did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReloadedFile {
    /// The space of the file, or of the workflow when the entry has no file.
    pub space: SpaceName,
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. It is absent when the record of that workflow names no file, as the
    /// record of a workflow that was applied through the API does, and present in every
    /// other entry. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The workflow that the entry is about: the one that the file names or, when the file
    /// cannot be read that far, the accepted workflow that was read from this file. Absent
    /// when there is neither, and when more than one accepted workflow was read from it.
    /// With `removed` it is the workflow that was removed, also when the entry has no file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<WorkflowName>,
    /// What the reload did.
    pub outcome: ReloadOutcome,
    /// The version of that workflow: with `accepted` the version that the file got, with
    /// `rejected` the accepted version, which stays, and with `removed` the last accepted
    /// version. Absent when a rejected file is about no accepted workflow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    /// Why the file was rejected. Empty with the other outcomes.
    pub findings: Vec<CheckFinding>,
}

/// The answer of `daemon_reload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DaemonReloadResponse {
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry. A workflow that was removed and whose
    /// record names no file has an entry without a file, before the other entries of its
    /// space.
    pub files: Vec<ReloadedFile>,
}

impl DaemonReloadResponse {
    /// The answer that holds these files, in the order of their spaces and paths.
    ///
    /// The paths are compared as texts, byte by byte, so a path stands before every longer
    /// path that starts with it. An entry without a file stands before every entry of its
    /// space that has one. Entries with the same space and the same file, or with the same
    /// space and no file, keep the order they were given in: a backend gives the entry of a
    /// file before the `removed` entries of the workflows that were read from it.
    pub fn new(mut files: Vec<ReloadedFile>) -> DaemonReloadResponse {
        // A stable sort: equal keys keep the order of the argument. An entry without a file
        // is before every entry with one, because `None` is less than every `Some`.
        files.sort_by(|a, b| a.space.cmp(&b.space).then_with(|| a.file.cmp(&b.file)));
        DaemonReloadResponse { files }
    }
}

/// Lists the names of the secrets that a step of a space may name. The values are never
/// returned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretNamesRequest {
    /// The space.
    pub space: SpaceName,
}

impl Command for SecretNamesRequest {
    type Response = SecretNamesResponse;
    const NAME: &'static str = "secret_names";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// The answer of `secret_names`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SecretNamesResponse {
    /// The space.
    pub space: SpaceName,
    /// The names of the secrets of the space and of those it inherits from its parent.
    pub secrets: BTreeSet<SecretName>,
}

/// Lists the variables of a space: the values that every step of the space receives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceVarsRequest {
    /// The space.
    pub space: SpaceName,
}

impl Command for SpaceVarsRequest {
    type Response = SpaceVarsResponse;
    const NAME: &'static str = "space_vars";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// The answer of `space_vars`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceVarsResponse {
    /// The space.
    pub space: SpaceName,
    /// The value of every variable of the space, by name: its own variables, those of its
    /// parent and those set for all spaces, where the nearer one wins.
    pub vars: BTreeMap<VarName, String>,
}
