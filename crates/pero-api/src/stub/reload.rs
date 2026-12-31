//! `daemon_reload` of the stub: the four steps of the contract over the folders that the seed
//! states.
//!
//! Layer 1 of a file is the code of the daemon, through the one call of the module `check`.
//! Everything else is a model over the seed: a folder is the value that a test stated, the
//! rest of layer 2 is the check of the stub without probes, and a space whose folder the seed
//! does not state is answered as one that the reload cannot read. What the stub only shows,
//! and a later task may change, is the wording of the three findings that it writes itself,
//! the path that it gives a folder that is not stated, what a file gets whose workflow has no
//! next version, and what a removal keeps.

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::api::{
    ApiError, Caller, CheckFinding, CheckLayer, DaemonReloadRequest, DaemonReloadResponse, Handle,
    ReloadOutcome, ReloadedFile,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::Workflow;
use pero_contracts::{ContentHash, FormatVersion, SpaceName, Timestamp, WorkflowName};

use super::check::layer_1;
use super::folder::{Entry, lies_below, root_of};
use super::{SPACES_ROOT, State, Stub, WorkflowKey};

/// One change of the state that a reload has decided on. The reload decides on every change
/// of every space first and makes them afterwards, so nothing of it can stop half way.
enum Change {
    /// Step 3 (c): a new accepted version, with its text and what the text reads as.
    Put(Box<(AcceptedWorkflow, String, Workflow)>),
    /// Step 3 (b): the record takes this `source_file` and this `source_root`.
    Follow {
        key: WorkflowKey,
        file: String,
        root: Option<String>,
    },
    /// Step 4: the workflow is removed.
    Remove(WorkflowKey),
}

/// A file that names a workflow: it passed layer 1.
struct Named<'a> {
    path: &'a str,
    bytes: &'a [u8],
    hash: ContentHash,
    definition: Workflow,
}

/// What a reload does in one space: its entries, the entries of the files and the paths
/// before the `removed` ones, and its changes.
#[derive(Default)]
struct Plan {
    entries: Vec<ReloadedFile>,
    changes: Vec<Change>,
}

/// One finding of the layer `file` without a step for every message, in their order: the
/// findings of an unreadable path and of a space that cannot be read.
fn unread(messages: &[String]) -> Vec<CheckFinding> {
    messages
        .iter()
        .map(|message| CheckFinding {
            layer: CheckLayer::File,
            step: None,
            message: message.clone(),
        })
        .collect()
}

/// A finding of the layer `environment` without a step.
fn environment(message: String) -> CheckFinding {
    CheckFinding {
        layer: CheckLayer::Environment,
        step: None,
        message,
    }
}

/// The one entry of a space that the reload cannot read.
fn cannot_read(space: &SpaceName, folder: String, findings: Vec<CheckFinding>) -> Plan {
    Plan {
        entries: vec![ReloadedFile {
            space: space.clone(),
            file: Some(folder),
            workflow: None,
            outcome: ReloadOutcome::Rejected,
            version: None,
            findings,
        }],
        changes: Vec::new(),
    }
}

impl State {
    /// What a reload does in one folder-managed space, at this time and for this caller.
    /// Nothing changes here.
    fn reload(&self, space: &SpaceName, now: Timestamp, caller: &Actor) -> Plan {
        let stated = self
            .seed
            .spaces
            .get(space)
            .and_then(|seeded| seeded.folder.as_ref());
        let Some(folder) = stated else {
            let message = format!("the seed of the stub states no folder for the space {space}");
            let finding = CheckFinding {
                layer: CheckLayer::File,
                step: None,
                message,
            };
            return cannot_read(space, format!("{SPACES_ROOT}/{space}"), vec![finding]);
        };
        if let Some(messages) = folder.unread() {
            return cannot_read(space, folder.path().to_owned(), unread(messages));
        }

        // The records of the space now, and what the reload makes of them: the version and
        // the `source_file` of every workflow that exists after it.
        let records: BTreeMap<&WorkflowName, &AcceptedWorkflow> = self
            .seed
            .workflows
            .iter()
            .filter(|((owner, _), _)| owner == space)
            .map(|((_, workflow), seeded)| (workflow, &seeded.record))
            .collect();
        let mut after: BTreeMap<WorkflowName, (u32, Option<String>)> = records
            .iter()
            .map(|(workflow, record)| {
                let kept = (record.version, record.source_file.clone());
                ((*workflow).clone(), kept)
            })
            .collect();

        let mut plan = Plan::default();
        // The findings of every path that fails layer 1 or cannot be read, and those of every
        // file that names a workflow and is rejected. Together they are the rejected paths.
        let mut unnamed: BTreeMap<&str, Vec<CheckFinding>> = BTreeMap::new();
        let mut refused: Vec<(&str, WorkflowName, Vec<CheckFinding>)> = Vec::new();

        // Step 1: layer 1 of every file. The files that name a workflow, in the order of
        // their paths.
        let mut named: BTreeMap<WorkflowName, Vec<Named<'_>>> = BTreeMap::new();
        for (path, entry) in folder.entries() {
            match entry {
                Entry::Unreadable(messages) => {
                    unnamed.insert(path, unread(messages));
                }
                Entry::Workflow(bytes) => match layer_1(bytes) {
                    Err(findings) => {
                        unnamed.insert(path, findings);
                    }
                    Ok((hash, definition)) => {
                        let file = Named {
                            path,
                            bytes,
                            hash,
                            definition,
                        };
                        named
                            .entry(file.definition.name.clone())
                            .or_default()
                            .push(file);
                    }
                },
            }
        }

        for (workflow, files) in &named {
            // Step 2: several files name the workflow, and each lists the others.
            let [file] = files.as_slice() else {
                for file in files {
                    let findings = files
                        .iter()
                        .filter(|other| other.path != file.path)
                        .map(|other| {
                            environment(format!(
                                "the workflow {workflow} is also defined in {}",
                                other.path
                            ))
                        })
                        .collect();
                    refused.push((file.path, workflow.clone(), findings));
                }
                continue;
            };

            // Step 3: the one file that names the workflow.
            let record = records.get(workflow).copied();
            let root = root_of(file.path);
            let same_bytes = record.is_some_and(|record| record.hash == file.hash);
            if same_bytes
                && record.is_some_and(|record| {
                    record.source_file.as_deref() == Some(file.path)
                        && record.source_root.as_deref() == root
                })
            {
                // (a) Unchanged: nothing is checked.
                continue;
            }
            let (findings, _) = self.layer_2(space, &file.definition, root);
            if !findings.is_empty() {
                refused.push((file.path, workflow.clone(), findings));
                continue;
            }
            let key = (space.clone(), workflow.clone());
            if let Some(record) = record.filter(|_| same_bytes) {
                // (b) The same bytes at another place: the record follows the file.
                after.insert(
                    workflow.clone(),
                    (record.version, Some(file.path.to_owned())),
                );
                plan.changes.push(Change::Follow {
                    key,
                    file: file.path.to_owned(),
                    root: root.map(str::to_owned),
                });
                continue;
            }
            // (c) New or changed: one more than the accepted version, or than the last one of
            // a name that was removed, and 1 for a name that the space never had.
            let last = record
                .map(|record| record.version)
                .or_else(|| self.seed.removed.get(&key).copied());
            let Some(version) = last.unwrap_or(0).checked_add(1) else {
                let message = format!(
                    "the workflow {workflow} of the space {space} has the version {}, and there is no next one",
                    u32::MAX
                );
                refused.push((file.path, workflow.clone(), vec![environment(message)]));
                continue;
            };
            let record = AcceptedWorkflow {
                format: FormatVersion::V1,
                space: space.clone(),
                workflow: workflow.clone(),
                version,
                hash: file.hash,
                accepted_at: now,
                accepted_by: caller.clone(),
                through: AcceptedThrough::Reload,
                source_root: root.map(str::to_owned),
                source_file: Some(file.path.to_owned()),
            };
            // A file that passed layer 1 is UTF-8, so this is the text of its bytes.
            let yaml = String::from_utf8_lossy(file.bytes).into_owned();
            after.insert(workflow.clone(), (version, Some(file.path.to_owned())));
            plan.entries.push(ReloadedFile {
                space: space.clone(),
                file: Some(file.path.to_owned()),
                workflow: Some(workflow.clone()),
                outcome: ReloadOutcome::Accepted,
                version: Some(version),
                findings: Vec::new(),
            });
            let put = (record, yaml, file.definition.clone());
            plan.changes.push(Change::Put(Box::new(put)));
        }

        // Step 4: a workflow that no file names goes, unless the file of its record is a
        // rejected path or lies below one. The check of the folder gave every record a
        // `source_file`; a record without one is left alone.
        let rejected: BTreeSet<&str> = unnamed
            .keys()
            .copied()
            .chain(refused.iter().map(|(path, _, _)| *path))
            .collect();
        let mut removed = Vec::new();
        for (workflow, record) in &records {
            let Some(file) = record.source_file.as_deref() else {
                continue;
            };
            let kept = named.contains_key(*workflow)
                || rejected
                    .iter()
                    .any(|path| *path == file || lies_below(file, path));
            if !kept {
                after.remove(*workflow);
                removed.push(ReloadedFile {
                    space: space.clone(),
                    file: Some(file.to_owned()),
                    workflow: Some((*workflow).clone()),
                    outcome: ReloadOutcome::Removed,
                    version: Some(record.version),
                    findings: Vec::new(),
                });
                let key = (space.clone(), (*workflow).clone());
                plan.changes.push(Change::Remove(key));
            }
        }

        // The entries of the rejected paths, which speak of the records after the reload.
        for (path, workflow, findings) in refused {
            let version = after.get(&workflow).map(|(version, _)| *version);
            plan.entries.push(ReloadedFile {
                space: space.clone(),
                file: Some(path.to_owned()),
                workflow: Some(workflow),
                outcome: ReloadOutcome::Rejected,
                version,
                findings,
            });
        }
        for (path, findings) in unnamed {
            // The workflow whose record has this path as its file, when exactly one has.
            let mut read_here = after
                .iter()
                .filter(|(_, (_, file))| file.as_deref() == Some(path));
            let (workflow, version) = match (read_here.next(), read_here.next()) {
                (Some((workflow, (version, _))), None) => (Some(workflow.clone()), Some(*version)),
                _ => (None, None),
            };
            plan.entries.push(ReloadedFile {
                space: space.clone(),
                file: Some(path.to_owned()),
                workflow,
                outcome: ReloadOutcome::Rejected,
                version,
                findings,
            });
        }
        plan.entries.extend(removed);
        plan
    }

    /// Makes one change that a reload decided on.
    fn change(&mut self, change: Change) {
        match change {
            Change::Put(put) => {
                let (record, yaml, definition) = *put;
                self.put(record, yaml, definition);
            }
            Change::Follow { key, file, root } => {
                if let Some(seeded) = self.seed.workflows.get_mut(&key) {
                    seeded.record.source_file = Some(file);
                    seeded.record.source_root = root;
                }
            }
            Change::Remove(key) => self.remove(&key),
        }
    }
}

impl Handle<DaemonReloadRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: DaemonReloadRequest,
    ) -> Result<DaemonReloadResponse, ApiError> {
        // The scope is the space of the request, or every space in which the caller is a
        // member at least.
        let admitted = self.admit(caller, &request).await?;
        // The time of the command, read once, whatever the reload finds.
        let now = self.inner.clock.now();
        let actor = admitted.identity.actor();
        let mut state = self.state();
        let mut files = Vec::new();
        let mut changes = Vec::new();
        // An API-managed space is neither read nor listed.
        for space in admitted.scope.levels().keys() {
            if state.folder_managed(space) {
                let plan = state.reload(space, now, &actor);
                files.extend(plan.entries);
                changes.extend(plan.changes);
            }
        }
        let response = DaemonReloadResponse::new(files);
        for change in changes {
            state.change(change);
        }
        Ok(response)
    }
}
