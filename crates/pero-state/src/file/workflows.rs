//! What the file store keeps per workflow: the folder `workflows/<space>/<workflow>` with the
//! record, the accepted copy, the tombstone, the paused state, the last interval and the
//! audit trail.
//!
//! The order of the file operations of an accept and of a removal is the behaviour: what a
//! death of the daemon leaves at each point rests on it. Every removal names one file, whose
//! path the layout builds from a checked space name, a checked workflow name and a number.

#[cfg(test)]
mod tests;

use pero_contracts::state::{
    AcceptedWorkflow, Actor, AuditEvent, AuditRecord, LastInterval, PausedState, ReadError,
    StateFile, WriteError,
};
use pero_contracts::{ContentHash, SpaceName, Timestamp, WorkflowName};

use crate::error::{ChangeWorkflowError, ReadWorkflowError, StorageError, WriteWorkflowError};
use crate::workflow_store::{
    Acceptance, AcceptedCopy, AuditTrail, NewVersion, Removal, WorkflowStore,
};

use super::FileStore;
use super::io::Kind;
use super::layout;

/// A document that is kept for one workflow of one space and names both.
trait Kept: StateFile {
    /// The space and the workflow that the document names.
    fn place(&self) -> (&SpaceName, &WorkflowName);
}

impl Kept for AcceptedWorkflow {
    fn place(&self) -> (&SpaceName, &WorkflowName) {
        (&self.space, &self.workflow)
    }
}

impl Kept for PausedState {
    fn place(&self) -> (&SpaceName, &WorkflowName) {
        (&self.space, &self.workflow)
    }
}

impl Kept for LastInterval {
    fn place(&self) -> (&SpaceName, &WorkflowName) {
        (&self.space, &self.workflow)
    }
}

impl Kept for AuditRecord {
    fn place(&self) -> (&SpaceName, &WorkflowName) {
        (&self.space, &self.workflow)
    }
}

/// What a change found at the path of a record or of a tombstone.
enum Found {
    /// Nothing is at the path.
    Absent,
    /// A record of the workflow.
    Whole(AcceptedWorkflow),
    /// The file is there and is no document at all (DM1).
    Damaged(ReadError),
}

impl FileStore {
    /// Reads one document of a workflow. `None` when nothing is at the path; an error when
    /// the file is not a whole document of its kind or names another place.
    fn read_kept<T: Kept>(
        &self,
        path: String,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<T>, ReadWorkflowError> {
        let Some(bytes) = self.io.read(&path)? else {
            return Ok(None);
        };
        let document = match T::from_json(&bytes) {
            Ok(document) => document,
            Err(source) => return Err(ReadWorkflowError::Document { path, source }),
        };
        if document.place() != (space, workflow) {
            return Err(ReadWorkflowError::Misplaced {
                path,
                kind: T::KIND,
            });
        }
        Ok(Some(document))
    }

    /// `accepted_workflow` (RD2).
    fn read_accepted(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        let record_path = self.layout.accepted_record(space, workflow);
        let Some(record) = self.read_kept::<AcceptedWorkflow>(record_path, space, workflow)? else {
            return Ok(None);
        };
        let path = self.layout.accepted_copy(space, workflow, record.version);
        let Some(bytes) = self.io.read(&path)? else {
            return Err(ReadWorkflowError::CopyMissing { path });
        };
        // The hash first, then the text.
        let found = ContentHash::of(&bytes);
        if found != record.hash {
            return Err(ReadWorkflowError::CopyHash {
                path,
                expected: record.hash,
                found,
            });
        }
        match String::from_utf8(bytes) {
            Ok(yaml) => Ok(Some(AcceptedCopy { record, yaml })),
            Err(_) => Err(ReadWorkflowError::CopyNotText { path }),
        }
    }

    /// `workflow_names` (RD3): one listing and one look per folder; no file is opened.
    fn list_workflows(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        let Some(entries) = self.io.list(&self.layout.kept_space_dir(space))? else {
            return Ok(Vec::new());
        };
        let mut names: Vec<WorkflowName> = entries
            .iter()
            .filter(|entry| entry.kind == Kind::Folder)
            .filter_map(|entry| layout::workflow_of_folder_name(&entry.name))
            .collect();
        names.sort();
        // A look that fails lists the name: the read of that workflow reports what is wrong.
        names.retain(|name| {
            !matches!(
                self.io.inspect(&self.layout.accepted_record(space, name)),
                Ok(None)
            )
        });
        Ok(names)
    }

    /// `audit_trail` (AU7): the files with a record name, in the order of their numbers.
    fn read_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        let mut trail = AuditTrail {
            records: Vec::new(),
            damaged: Vec::new(),
        };
        let Some(entries) = self.io.list(&self.layout.audit_dir(space, workflow))? else {
            return Ok(trail);
        };
        let mut numbers: Vec<u32> = entries
            .iter()
            .filter_map(|entry| layout::number_of_audit_name(&entry.name))
            .collect();
        numbers.sort_unstable();
        for number in numbers {
            let path = self.layout.audit_record(space, workflow, number);
            match self.read_kept::<AuditRecord>(path, space, workflow) {
                Ok(Some(record)) => trail.records.push(record),
                // Gone between the listing and the read.
                Ok(None) => {}
                Err(error) => trail.damaged.push(error),
            }
        }
        Ok(trail)
    }

    /// The write of a paused state or of a last interval (SD1): the bytes, the look, the
    /// write. No folder is created.
    fn write_kept<T: Kept>(&self, document: &T, path: String) -> Result<(), WriteWorkflowError> {
        let (space, workflow) = document.place();
        let bytes = document
            .to_json()
            .map_err(|source| WriteWorkflowError::Encode {
                space: space.clone(),
                workflow: workflow.clone(),
                source,
            })?;
        let record = self.layout.accepted_record(space, workflow);
        if self.io.inspect(&record)?.is_none() {
            return Err(WriteWorkflowError::NotFound {
                space: space.clone(),
                workflow: workflow.clone(),
            });
        }
        self.io.write(&path, &bytes)?;
        Ok(())
    }

    /// Reads a record or a tombstone for a change (AC1, AC6, RM1), with the bytes that the
    /// file held. A damaged file is an answer here, not an error; a newer format, another
    /// place and a refused read are errors.
    fn read_for_change(
        &self,
        path: &str,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(Found, Vec<u8>), ChangeWorkflowError> {
        let Some(bytes) = self.io.read(path)? else {
            return Ok((Found::Absent, Vec::new()));
        };
        match AcceptedWorkflow::from_json(&bytes) {
            Ok(record) if record.place() == (space, workflow) => Ok((Found::Whole(record), bytes)),
            Ok(_) => Err(ChangeWorkflowError::Misplaced {
                path: path.to_owned(),
                kind: AcceptedWorkflow::KIND,
            }),
            Err(source @ ReadError::Invalid { .. }) => Ok((Found::Damaged(source), bytes)),
            Err(source @ ReadError::Unsupported { .. }) => Err(ChangeWorkflowError::Document {
                path: path.to_owned(),
                source,
            }),
        }
    }

    /// The surviving count of a workflow (DM2): the greatest version that its tombstone, the
    /// names of its copies and its audit records still name, and 0 when they name none. It
    /// changes nothing. `with_tombstone` is false when the caller has just read the
    /// tombstone and found it damaged.
    fn surviving_count(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        with_tombstone: bool,
    ) -> Result<u32, StorageError> {
        let entries = self
            .io
            .list(&self.layout.kept_dir(space, workflow))?
            .unwrap_or_default();
        // Whatever kind of entry has the name.
        let mut count = entries
            .iter()
            .filter_map(|entry| layout::version_of_copy_name(&entry.name))
            .max()
            .unwrap_or(0);
        if with_tombstone {
            let path = self.layout.tombstone(space, workflow);
            // A tombstone that cannot be used, for whatever reason, gives no number.
            if let Ok(Some(record)) = self.read_kept::<AcceptedWorkflow>(path, space, workflow) {
                count = count.max(record.version);
            }
        }
        // An audit record that cannot be used gives no number either.
        for record in self.read_trail(space, workflow)?.records {
            match record.event {
                AuditEvent::WorkflowAccepted { version, .. }
                | AuditEvent::WorkflowDeleted { version } => count = count.max(version),
                AuditEvent::RunStarted { .. } => {}
            }
        }
        Ok(count)
    }

    /// The audit step of a change (AC7 step 2, RM2 step 1): the folder `audit` is created,
    /// alone, when nothing has its name, its names are listed, and the path of the next
    /// record is found (AU2).
    fn next_audit_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<String, ChangeWorkflowError> {
        let dir = self.layout.audit_dir(space, workflow);
        self.io.create_folder(&dir)?;
        let greatest = self
            .io
            .list(&dir)?
            .unwrap_or_default()
            .iter()
            .filter_map(|entry| layout::number_of_audit_name(&entry.name))
            .max()
            .unwrap_or(0);
        let Some(number) = greatest.checked_add(1) else {
            return Err(ChangeWorkflowError::AuditFull {
                space: space.clone(),
                workflow: workflow.clone(),
            });
        };
        Ok(self.layout.audit_record(space, workflow, number))
    }

    /// Writes an audit record and then makes the change that it describes (AU6). When the
    /// change fails, the record is removed again, and the failure of the change is the one
    /// reported, also when that removal fails.
    fn change_with_audit(
        &self,
        audit_path: &str,
        audit_bytes: &[u8],
        change: impl FnOnce() -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        self.io.write(audit_path, audit_bytes)?;
        if let Err(error) = change() {
            let _ = self.io.remove_file(audit_path);
            return Err(error);
        }
        Ok(())
    }

    /// The cleanup after a change (AC7 step 6, RM2 step 5): every regular file of the folder
    /// of the workflow with a copy name is removed, but the copy of the version `keep`. A
    /// failure is not reported: the next cleanup removes what this one left.
    fn clean_copies(&self, space: &SpaceName, workflow: &WorkflowName, keep: Option<u32>) {
        let Ok(Some(entries)) = self.io.list(&self.layout.kept_dir(space, workflow)) else {
            return;
        };
        for entry in entries {
            if entry.kind != Kind::File {
                continue;
            }
            let Some(version) = layout::version_of_copy_name(&entry.name) else {
                continue;
            };
            if Some(version) == keep {
                continue;
            }
            // The path is built from the number, not from the name that was listed: a copy
            // name has one spelling, so the two are the same file.
            let _ = self
                .io
                .remove_file(&self.layout.accepted_copy(space, workflow, version));
        }
    }

    /// `accept_workflow`.
    fn accept(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        let (space, workflow) = (&new.space, &new.workflow);
        let record_path = self.layout.accepted_record(space, workflow);

        // AC1.
        let (found, _) = self.read_for_change(&record_path, space, workflow)?;

        // AC2: the base version, before anything else is read, created or written.
        let found = match (found, base_version) {
            (Found::Damaged(source), Some(_)) => {
                return Err(ChangeWorkflowError::Document {
                    path: record_path,
                    source,
                });
            }
            (found, Some(base)) => {
                let accepted = match &found {
                    Found::Whole(current) => Some(current.version),
                    Found::Absent | Found::Damaged(_) => None,
                };
                if accepted != Some(base) {
                    return Err(ChangeWorkflowError::Conflict {
                        space: space.clone(),
                        workflow: workflow.clone(),
                        base,
                        found: accepted,
                    });
                }
                found
            }
            (found, None) => found,
        };

        // AC3 and AC6: the same file, or the base of the number of a new version.
        let hash = ContentHash::of(new.yaml.as_bytes());
        let (base, previous, damaged) = match found {
            Found::Whole(current) if current.hash == hash => {
                return self.accept_same_file(new, current, hash);
            }
            // The tombstone is not read while the record can be.
            Found::Whole(current) => (current.version, Some(current), None),
            Found::Damaged(_) => (
                self.surviving_count(space, workflow, true)?,
                None,
                Some(record_path.clone()),
            ),
            Found::Absent => {
                let tombstone = self.layout.tombstone(space, workflow);
                match self.read_for_change(&tombstone, space, workflow)?.0 {
                    Found::Absent => (0, None, None),
                    Found::Whole(removed) => (removed.version, None, None),
                    Found::Damaged(_) => (
                        self.surviving_count(space, workflow, false)?,
                        None,
                        Some(tombstone),
                    ),
                }
            }
        };
        let Some(version) = base.checked_add(1) else {
            return Err(ChangeWorkflowError::VersionOverflow {
                space: space.clone(),
                workflow: workflow.clone(),
            });
        };
        let accepted = AcceptedWorkflow {
            format: AcceptedWorkflow::FORMAT,
            space: space.clone(),
            workflow: workflow.clone(),
            version,
            hash,
            accepted_at: new.accepted_at,
            accepted_by: new.accepted_by.clone(),
            through: new.through,
            source_root: new.source_root.clone(),
            source_file: new.source_file.clone(),
        };
        // The bytes of both documents, before the first storage step.
        let record_bytes = encoded(space, workflow, accepted.to_json())?;
        let audit_bytes = encoded(
            space,
            workflow,
            accepted_event(new, version, hash).to_json(),
        )?;

        // AC7.
        // 1. The folder of the workflow, with the folders above it.
        self.io
            .create_folders(&self.layout.kept_dir(space, workflow))?;
        // 2. The folder of the audit records and the number of the new one.
        let audit_path = self.next_audit_record(space, workflow)?;
        // 3. The copy, beside the earlier one: nothing reads it yet.
        self.io.write(
            &self.layout.accepted_copy(space, workflow, version),
            new.yaml.as_bytes(),
        )?;
        // 4 and 5. The audit record, then the record: from that write on, the version is
        // the accepted one.
        self.change_with_audit(&audit_path, &audit_bytes, || {
            self.io.write(&record_path, &record_bytes)
        })?;
        // 6. The older copies.
        self.clean_copies(space, workflow, Some(version));

        Ok(Acceptance {
            previous,
            accepted,
            damaged,
        })
    }

    /// The accept of the text that is the accepted one (AC4, AC5): the copy is written anew
    /// when it is missing or damaged, and the record takes the source of the call.
    fn accept_same_file(
        &self,
        new: &NewVersion,
        current: AcceptedWorkflow,
        hash: ContentHash,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        let (space, workflow) = (&new.space, &new.workflow);

        // AC4.
        let copy_path = self.layout.accepted_copy(space, workflow, current.version);
        let whole = match self.io.read(&copy_path)? {
            Some(bytes) => ContentHash::of(&bytes) == hash,
            None => false,
        };
        if !whole {
            self.io.write(&copy_path, new.yaml.as_bytes())?;
        }

        // AC5.
        let mut next = current.clone();
        next.source_root.clone_from(&new.source_root);
        if new.source_file.is_some() {
            next.source_file.clone_from(&new.source_file);
        }
        if next == current {
            return Ok(Acceptance {
                previous: Some(current),
                accepted: next,
                damaged: None,
            });
        }
        let record_bytes = encoded(space, workflow, next.to_json())?;
        let audit_bytes = encoded(
            space,
            workflow,
            accepted_event(new, current.version, hash).to_json(),
        )?;
        // The steps 2, 4 and 5 of AC7.
        let audit_path = self.next_audit_record(space, workflow)?;
        let record_path = self.layout.accepted_record(space, workflow);
        self.change_with_audit(&audit_path, &audit_bytes, || {
            self.io.write(&record_path, &record_bytes)
        })?;
        Ok(Acceptance {
            previous: Some(current),
            accepted: next,
            damaged: None,
        })
    }

    /// `remove_workflow`.
    fn remove(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        let record_path = self.layout.accepted_record(space, workflow);

        // RM1. The bytes of the tombstone are the bytes that this read gave, unchanged.
        let (found, tombstone_bytes) = self.read_for_change(&record_path, space, workflow)?;
        let (version, current) = match found {
            Found::Absent => return Ok(Removal::Absent),
            Found::Whole(current) => (current.version, Some(current)),
            Found::Damaged(_) => (self.surviving_count(space, workflow, true)?, None),
        };
        let audit_bytes = encoded(
            space,
            workflow,
            AuditRecord {
                format: AuditRecord::FORMAT,
                at,
                by: by.clone(),
                space: space.clone(),
                workflow: workflow.clone(),
                event: AuditEvent::WorkflowDeleted { version },
            }
            .to_json(),
        )?;

        // RM2.
        // 1. The folder of the audit records and the number of the new one.
        let audit_path = self.next_audit_record(space, workflow)?;
        // 2. The tombstone, which nothing reads while the record can be read.
        self.io
            .write(&self.layout.tombstone(space, workflow), &tombstone_bytes)?;
        // 3 and 4. The audit record, then the removal of the record: from then on the
        // workflow does not exist.
        self.change_with_audit(&audit_path, &audit_bytes, || {
            self.io.remove_file(&record_path)
        })?;
        // 5. The copies.
        self.clean_copies(space, workflow, None);

        Ok(match current {
            Some(current) => Removal::Removed(current),
            None => Removal::RemovedDamaged {
                path: record_path,
                version,
            },
        })
    }
}

/// The bytes of a document of a change, or why it cannot be written.
fn encoded(
    space: &SpaceName,
    workflow: &WorkflowName,
    bytes: Result<Vec<u8>, WriteError>,
) -> Result<Vec<u8>, ChangeWorkflowError> {
    bytes.map_err(|source| ChangeWorkflowError::Encode {
        space: space.clone(),
        workflow: workflow.clone(),
        source,
    })
}

/// The audit record of a write of the record of a workflow (AU5): the time, the caller and
/// `through` are those of the call.
fn accepted_event(new: &NewVersion, version: u32, hash: ContentHash) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at: new.accepted_at,
        by: new.accepted_by.clone(),
        space: new.space.clone(),
        workflow: new.workflow.clone(),
        event: AuditEvent::WorkflowAccepted {
            version,
            hash,
            through: new.through,
        },
    }
}

/// Every method does its work in place: its future is ready at the first poll.
impl WorkflowStore for FileStore {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.accept(new, base_version)
    }

    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        self.remove(space, workflow, at, by)
    }

    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        self.read_kept(
            self.layout.accepted_record(space, workflow),
            space,
            workflow,
        )
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.read_accepted(space, workflow)
    }

    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        self.list_workflows(space)
    }

    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        self.read_kept(self.layout.paused_state(space, workflow), space, workflow)
    }

    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError> {
        self.write_kept(
            state,
            self.layout.paused_state(&state.space, &state.workflow),
        )
    }

    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.io
            .remove_file(&self.layout.paused_state(space, workflow))
    }

    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        self.read_kept(self.layout.last_interval(space, workflow), space, workflow)
    }

    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError> {
        self.write_kept(last, self.layout.last_interval(&last.space, &last.workflow))
    }

    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.io
            .remove_file(&self.layout.last_interval(space, workflow))
    }

    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        self.read_trail(space, workflow)
    }
}
