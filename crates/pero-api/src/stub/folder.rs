//! The folder of a space, as a test states it for `daemon_reload`, and the checks of it.
//!
//! A folder is a value: paths and bytes that a test gives. Nothing here looks for a folder
//! or a file, and a path is a text that is compared byte by byte.

use std::collections::BTreeMap;

use pero_contracts::SpaceName;
use pero_contracts::state::AcceptedWorkflow;

use super::SeedError;

/// What a folder holds at one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Entry {
    /// A workflow file, with its bytes.
    Workflow(Vec<u8>),
    /// Something that a reload cannot read, with the messages of its findings.
    Unreadable(Vec<String>),
}

/// What the folder of one space holds at one moment, as a test states it: its workflow files
/// and the paths that a reload cannot read.
///
/// A function only records, as those of a seed do: a later call with the same path takes the
/// place of the earlier one, the order of the calls does not matter, and the stub checks the
/// whole when it gets the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSeed {
    /// The path of the folder.
    folder: String,
    /// What is at every path that the test named, in the order of the bytes of the paths.
    entries: BTreeMap<String, Entry>,
    /// The messages of a folder that a reload cannot read at all.
    cannot_be_read: Option<Vec<String>>,
}

impl FolderSeed {
    /// The folder at this path: one that a reload can read, with no file and no unreadable
    /// path.
    pub fn new(folder: impl Into<String>) -> FolderSeed {
        FolderSeed {
            folder: folder.into(),
            entries: BTreeMap::new(),
            cannot_be_read: None,
        }
    }

    /// A workflow file at this path, with these bytes.
    #[must_use]
    pub fn file(mut self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> FolderSeed {
        self.entries
            .insert(path.into(), Entry::Workflow(bytes.into()));
        self
    }

    /// Something at this path that a reload cannot read, with the messages of its findings.
    #[must_use]
    pub fn unreadable<M: Into<String>>(
        mut self,
        path: impl Into<String>,
        findings: impl IntoIterator<Item = M>,
    ) -> FolderSeed {
        let messages = findings.into_iter().map(Into::into).collect();
        self.entries
            .insert(path.into(), Entry::Unreadable(messages));
        self
    }

    /// A reload cannot read the folder at all, with the messages of its findings.
    #[must_use]
    pub fn cannot_be_read<M: Into<String>>(
        mut self,
        findings: impl IntoIterator<Item = M>,
    ) -> FolderSeed {
        self.cannot_be_read = Some(findings.into_iter().map(Into::into).collect());
        self
    }

    /// The path of the folder.
    pub(super) fn path(&self) -> &str {
        &self.folder
    }

    /// What is at every path of the folder, in the order of the paths.
    pub(super) fn entries(&self) -> &BTreeMap<String, Entry> {
        &self.entries
    }

    /// The messages of a folder that a reload cannot read at all.
    pub(super) fn unread(&self) -> Option<&[String]> {
        self.cannot_be_read.as_deref()
    }

    /// The seven checks of the folder of one space, in their order. `folder_managed` says how
    /// the space is managed, and `records` are the records of the space in the order of their
    /// workflows.
    pub(super) fn check<'a>(
        &self,
        space: &SpaceName,
        folder_managed: bool,
        records: impl Iterator<Item = &'a AcceptedWorkflow>,
    ) -> Result<(), SeedError> {
        let space = || space.clone();

        // 1. The space is managed through its folder.
        if !folder_managed {
            return Err(SeedError::NotFolderManaged { space: space() });
        }

        // 2. The folder is one or more times a `/` and a name.
        if names(&self.folder).is_none() {
            return Err(SeedError::FolderPath {
                space: space(),
                folder: self.folder.clone(),
            });
        }

        // 3. Every path is the folder followed by one or more times a `/` and a name.
        if let Some(path) = self.entries.keys().find(|path| self.below(path).is_none()) {
            return Err(SeedError::FolderEntry {
                space: space(),
                path: path.clone(),
            });
        }

        // 4. Every file has the name `pero` as the last but one of the names that follow the
        // folder.
        for (path, entry) in &self.entries {
            let in_pero = self
                .below(path)
                .is_some_and(|names| names.iter().rev().nth(1) == Some(&"pero"));
            if matches!(entry, Entry::Workflow(_)) && !in_pero {
                return Err(SeedError::NoWorkflowFile {
                    space: space(),
                    path: path.clone(),
                });
            }
        }

        // 5. Every mark has a message: the folder as a whole first, then the unreadable paths.
        if self.unread().is_some_and(<[String]>::is_empty) {
            return Err(SeedError::NoFinding {
                space: space(),
                path: self.folder.clone(),
            });
        }
        for (path, entry) in &self.entries {
            if matches!(entry, Entry::Unreadable(messages) if messages.is_empty()) {
                return Err(SeedError::NoFinding {
                    space: space(),
                    path: path.clone(),
                });
            }
        }

        // 6. No path lies below an unreadable path.
        for path in self.entries.keys() {
            let above = self.entries.iter().find(|(other, entry)| {
                matches!(entry, Entry::Unreadable(_)) && lies_below(path, other)
            });
            if let Some((unreadable, _)) = above {
                return Err(SeedError::BelowUnreadable {
                    space: space(),
                    path: path.clone(),
                    unreadable: unreadable.clone(),
                });
            }
        }

        // 7. Every record of the space has an absolute `source_file`.
        for record in records {
            let absolute = record
                .source_file
                .as_deref()
                .is_some_and(|file| file.starts_with('/'));
            if !absolute {
                return Err(SeedError::NoSourceFile {
                    space: space(),
                    workflow: record.workflow.clone(),
                });
            }
        }
        Ok(())
    }

    /// The names that follow the folder in a path, when the path is the folder followed by
    /// one or more times a `/` and a name.
    fn below<'a>(&self, path: &'a str) -> Option<Vec<&'a str>> {
        names(path.strip_prefix(self.folder.as_str())?)
    }
}

/// The names of a text that is one or more times a `/` and a name, where a name is not empty
/// and holds no `/`.
fn names(text: &str) -> Option<Vec<&str>> {
    let names: Vec<&str> = text.strip_prefix('/')?.split('/').collect();
    names.iter().all(|name| !name.is_empty()).then_some(names)
}

/// True when the text of `path` starts with the text of `other` followed by a `/`. Nothing
/// is resolved: `/a/b-c/d` is not below `/a/b`.
pub(super) fn lies_below(path: &str, other: &str) -> bool {
    path.strip_prefix(other)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// The root of a workflow file: its path without its last two names, `pero` and the name of
/// the file. `None` for a text with fewer than two `/`, which no file of a checked folder is.
pub(super) fn root_of(path: &str) -> Option<&str> {
    let (above, _name) = path.rsplit_once('/')?;
    let (root, _pero) = above.rsplit_once('/')?;
    Some(root)
}
