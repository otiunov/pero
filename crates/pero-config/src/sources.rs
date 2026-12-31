//! The sources and the workflow files of a space folder: the scan, its result, the stamp of
//! a file and the read of its bytes (task 134-config-sources).
//!
//! The scan asks the file system only through the private walk of the crate, which reads
//! the text of every symbolic link itself and never asks the system to follow one: a
//! question about what a path or an entry names, and a listing of a folder at the path
//! that the walk came to. It opens no file. One scan is at most two attempts, and an
//! attempt whose links changed while it ran is thrown away (task 137-config-scan-links).
//! The read of a file does not let the system follow a link either: it reads the symbolic
//! links of its path itself and opens one regular file, for reading and without waiting
//! (task 136-config-open).

use std::ffi::OsStr;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;

use crate::error::one_line;
use crate::links::{self, Ask, Attempt, Halt, OutOfDate, Place, Refused};

/// The name of the folder of a source that holds its workflow files.
pub const WORKFLOWS_FOLDER: &str = "pero";

/// The most entries that the listings of one scan may return.
pub const MAX_SCAN_ENTRIES: usize = 10_000;

/// Why a scan gave nothing: nothing is known about the space, and a caller must not take
/// this for a space without workflows.
///
/// In a message, a path that is written without quotes has every control character replaced
/// by U+FFFD, so the message stays on one line; the fields hold the texts as they are.
#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    /// The text of the space folder does not start with `/`. The file system was not asked.
    #[error("the space folder {folder:?} is not an absolute path")]
    NotAbsolute {
        /// The text as it was given.
        folder: String,
    },
    /// Nothing is at the path of the space folder; a link that leads nowhere gives this too.
    #[error("the space folder {} does not exist", one_line(.folder))]
    Missing {
        /// The text as it was given.
        folder: String,
    },
    /// The path of the space folder names something that is not a folder.
    #[error("the space folder {} is not a folder", one_line(.folder))]
    NotAFolder {
        /// The text as it was given.
        folder: String,
    },
    /// The space folder could not be asked about or listed, or the question about its entry
    /// `pero` failed in another way than "nothing is there". With the space folder as
    /// given, it is also the refusal of a scan whose two attempts both found a symbolic
    /// link changed, and of an attempt that read more than [`MAX_SCAN_ENTRIES`] links.
    #[error("cannot read {}", one_line(.path))]
    Read {
        /// The space folder, as it was given, or its entry `pero`.
        path: String,
        /// The error of the system, or one that the crate built, with one of these texts:
        /// `more than 40 symbolic links on the path`, `a symbolic link changed during each
        /// of the two attempts to read it` and `more than 10000 symbolic links were read`,
        /// of the kind `Other`; and, of the kind `PermissionDenied` and with the link in
        /// its text, a symbolic link of another user at the end of a question in a folder
        /// that every user may write, and a symbolic link that the user of the daemon may
        /// not read.
        #[source]
        source: io::Error,
    },
    /// The listings of the scan returned more than `limit` entries.
    #[error(
        "the space folder {} and the pero folders of its sources hold more than {limit} entries",
        one_line(.folder)
    )]
    TooManyEntries {
        /// The text as it was given.
        folder: String,
        /// The limit: [`MAX_SCAN_ENTRIES`].
        limit: usize,
    },
}

/// One entry that a scan could not use: something is there, and the scan could not read
/// it. It is returned beside the sources and the files that were read.
///
/// In a message the path has every control character replaced by U+FFFD; the field holds
/// the text as it is. A part of a name that is not valid UTF-8 is U+FFFD in the field too.
#[derive(Debug, thiserror::Error)]
pub enum ScanEntryError {
    /// A question about the entry, or the listing of a workflows folder, failed. A link that
    /// leads nowhere gives this with a cause of the kind `NotFound`.
    #[error("cannot read {}", one_line(.path))]
    Read {
        /// The path of the entry.
        path: String,
        /// The error of the system, or one that the crate built: more than 40 symbolic
        /// links on the way of the question, of the kind `Other`; and, of the kind
        /// `PermissionDenied` and with the link in its text, an entry that is a symbolic
        /// link of another user in a folder that every user may write, and a symbolic link
        /// that the user of the daemon may not read.
        #[source]
        source: io::Error,
    },
    /// An entry of a workflows folder has the name of a workflow file and is no regular
    /// file: a folder, a named pipe, a socket.
    #[error(
        "the entry {} has the name of a workflow file and is not a regular file",
        one_line(.path)
    )]
    NotAFile {
        /// The path of the entry.
        path: String,
    },
    /// A source or a workflow file has a name that is not valid UTF-8.
    #[error("the entry {} has a name that is not valid UTF-8", one_line(.path))]
    NotUtf8 {
        /// The path of the entry, with every part of the name that is not valid UTF-8
        /// replaced by U+FFFD.
        path: String,
    },
    /// A source or a workflow file has a name that holds a control character.
    #[error("the entry {} has a name that holds a control character", one_line(.path))]
    ControlCharacter {
        /// The path of the entry.
        path: String,
    },
}

impl ScanEntryError {
    /// The path of the entry: the field `path` of every variant.
    pub fn path(&self) -> &str {
        match self {
            ScanEntryError::Read { path, .. }
            | ScanEntryError::NotAFile { path }
            | ScanEntryError::NotUtf8 { path }
            | ScanEntryError::ControlCharacter { path } => path,
        }
    }

    /// The place of the variant in the order of its definition: the second key of the order
    /// of the faults, and what `same_as` compares beside the path.
    fn rank(&self) -> u8 {
        match self {
            ScanEntryError::Read { .. } => 0,
            ScanEntryError::NotAFile { .. } => 1,
            ScanEntryError::NotUtf8 { .. } => 2,
            ScanEntryError::ControlCharacter { .. } => 3,
        }
    }
}

/// Why the bytes of a workflow file were not read.
///
/// In a message the path has every control character replaced by U+FFFD; the field holds
/// the text as it is.
#[derive(Debug, thiserror::Error)]
pub enum WorkflowFileError {
    /// A question about the path, the open or the read failed. The questions are the text
    /// of every symbolic link of the path, which is read and never followed by the system,
    /// and what the path without links names. A file that is gone gives this with a cause
    /// of the kind `NotFound`. Four causes are built here and not by the system: more than
    /// 40 symbolic links on the path, and a symbolic link that took the place of a part of
    /// the path at both attempts of a read, both of the kind `Other`; a path that ends in a
    /// symbolic link of another user in a folder that every user may write, and a symbolic
    /// link that the user of the daemon may not read, both of the kind `PermissionDenied`
    /// and with the link in their text.
    #[error("cannot read the workflow file {}", one_line(.path))]
    Read {
        /// The path of the file.
        path: String,
        /// The error of the system, or one of the four that the crate built, which the
        /// comment of the variant names.
        #[source]
        source: io::Error,
    },
    /// The path names something that is not a regular file.
    #[error("the workflow file {} is not a regular file", one_line(.path))]
    NotAFile {
        /// The path of the file.
        path: String,
    },
    /// The file holds more bytes than the bound of the caller.
    #[error("the workflow file {} has more than {limit} bytes", one_line(.path))]
    TooLarge {
        /// The path of the file.
        path: String,
        /// The bound that the caller named.
        limit: usize,
    },
}

/// What a scan saw of a file without reading it. Equal for a file that did not change.
///
/// A stamp holds five things that the system says about the file: its device, its file
/// number on that device, its size, its modification date and its change date, the dates as
/// exactly as the system gives them. Two stamps are equal exactly when all five are equal.
/// The access date, the mode and the path are not in it, and no date is compared with the
/// clock or with another date by order.
///
/// What is promised: two scans give a file equal stamps when nothing wrote to it, replaced
/// it or changed what the system records about it in between; and different stamps when its
/// size, its modification date (by any amount that the file system keeps) or the file itself
/// (a replacement by rename) changed.
///
/// Nothing more is promised, in either direction. An equal stamp is no proof of equal
/// bytes: a write in place that keeps the size and both dates within what the file system
/// keeps is not seen, and neither is a file of the same size whose modification date was put
/// back on a volume that keeps no change date or a coarse one; a change behind the cache of
/// a network mount is seen late. A different stamp is no proof of other bytes: where the
/// system moves the change date for it, a change of the mode or the owner, a second name
/// made or removed, a rename, an extended attribute and, on some systems, an access date set
/// by a tool move the stamp, and a remount can change the device and the file numbers of
/// every file at once. So a stamp is a reason to read a file again and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileStamp {
    device: u64,
    file_number: u64,
    size: u64,
    modified_seconds: i64,
    modified_nanoseconds: i64,
    changed_seconds: i64,
    changed_nanoseconds: i64,
}

impl FileStamp {
    /// The size of the file in bytes, at the scan.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The stamp of the file that an answer of the system describes.
    fn of(about: links::Stamp) -> FileStamp {
        FileStamp {
            device: about.device,
            file_number: about.file_number,
            size: about.size,
            modified_seconds: about.modified_seconds,
            modified_nanoseconds: about.modified_nanoseconds,
            changed_seconds: about.changed_seconds,
            changed_nanoseconds: about.changed_nanoseconds,
        }
    }
}

/// One workflow file as a scan found it: a regular file directly in the workflows folder of
/// a source, whose name does not start with `.` and ends with `.yaml` or `.yml`.
///
/// Two values are equal when their paths, their roots and their stamps are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowFile {
    path: String,
    source_root: String,
    stamp: FileStamp,
}

impl WorkflowFile {
    /// The absolute path of the file: a text made of the space folder and the names of the
    /// listing, in which no link is resolved.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The root of the source that holds the file.
    pub fn source_root(&self) -> &str {
        &self.source_root
    }

    /// What the scan saw of the file. For a link it describes the file that the link leads
    /// to.
    pub fn stamp(&self) -> FileStamp {
        self.stamp
    }

    /// The bytes that the file holds now, when they are at most `max_bytes`.
    ///
    /// The bytes are those at the path at the call, unchanged and not decoded; the stamp of
    /// the scan is not used, and the text of the path is walked anew at every call. The
    /// symbolic links of the path are read here and never followed by the system, what the
    /// path then names is asked once, and only a regular file is opened, without waiting:
    /// a named pipe does not hold the call, whatever is done to the path meanwhile. The
    /// size and the bytes are those of the one file that was opened. No owner and no mode
    /// is checked.
    ///
    /// When a symbolic link of the path is replaced by a rename during the call, the answer
    /// is for the old target or for the new one, never for a third file. When the old
    /// target is removed right after, the path is walked a second time, once. A link or a
    /// file that is removed and not replaced is gone, and the call says so. A path is
    /// followed through at most 40 links; a path that ends in a link of another user, in a
    /// folder that every user may write and that has the sticky bit, is not read.
    ///
    /// The call blocks its thread for as long as the file system takes. One wait without
    /// an end is left: a file that the system calls regular on a volume that hangs.
    pub fn read(&self, max_bytes: usize) -> Result<Vec<u8>, WorkflowFileError> {
        let read_error = |source: io::Error| WorkflowFileError::Read {
            path: self.path.clone(),
            source,
        };
        let too_large = || WorkflowFileError::TooLarge {
            path: self.path.clone(),
            limit: max_bytes,
        };
        let bound = u64::try_from(max_bytes).unwrap_or(u64::MAX);

        let opened = links::open_file(&self.path).map_err(|refused| self.refused(refused))?;
        if opened.size() > bound {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        opened
            .into_file()
            .take(bound.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(read_error)?;
        if bytes.len() > max_bytes {
            return Err(too_large());
        }
        Ok(bytes)
    }

    /// The error of a read for a file that could not be opened, with the path as it was
    /// given.
    fn refused(&self, refused: Refused) -> WorkflowFileError {
        match refused {
            Refused::Io(source) => WorkflowFileError::Read {
                path: self.path.clone(),
                source,
            },
            Refused::NotAFile => WorkflowFileError::NotAFile {
                path: self.path.clone(),
            },
        }
    }
}

/// What one scan found: the sources of a space folder, their workflow files, and the
/// entries that could not be read.
///
/// The value is not `Clone` and not `PartialEq`, because a fault keeps the error of the
/// system as its cause; [`SpaceScan::same_as`] is its comparison.
#[derive(Debug)]
pub struct SpaceScan {
    sources: Vec<String>,
    files: Vec<WorkflowFile>,
    faults: Vec<ScanEntryError>,
}

impl SpaceScan {
    /// Puts the three lists into their order. Faults with one path, which two names that
    /// are not valid UTF-8 can give, are ordered by their variant, so that the order never
    /// depends on the order of a listing.
    fn new(
        mut sources: Vec<String>,
        mut files: Vec<WorkflowFile>,
        mut faults: Vec<ScanEntryError>,
    ) -> SpaceScan {
        sources.sort_unstable();
        files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        faults
            .sort_by(|a, b| (a.path().as_bytes(), a.rank()).cmp(&(b.path().as_bytes(), b.rank())));
        SpaceScan {
            sources,
            files,
            faults,
        }
    }

    /// The roots of the sources, in the byte order of their texts. The root of a source is
    /// here also when its workflows folder holds no workflow file or could not be listed.
    pub fn sources(&self) -> &[String] {
        &self.sources
    }

    /// The workflow files, in the byte order of their paths.
    pub fn files(&self) -> &[WorkflowFile] {
        &self.files
    }

    /// The entries that could not be read, in the byte order of their paths; faults with
    /// one path stand in the order of the variants of [`ScanEntryError`].
    pub fn faults(&self) -> &[ScanEntryError] {
        &self.faults
    }

    /// Whether a fault lies at this path or above it: some fault has a path `p` such that
    /// `path` is `p` or starts with `p` followed by `/`. A workflow whose file is hidden may
    /// still be there and must not be removed. Texts are compared; the file system is not
    /// asked.
    pub fn hides(&self, path: &str) -> bool {
        self.faults.iter().any(|fault| {
            path.strip_prefix(fault.path())
                .is_some_and(|below| below.is_empty() || below.starts_with('/'))
        })
    }

    /// Whether the two scans found the same sources, files, stamps and faults: the same
    /// roots, equal [`WorkflowFile`] values, and faults that have, entry by entry, the same
    /// variant and the same path. The cause of a fault is not compared.
    ///
    /// Two scans of a folder in which nothing changed are the same. The answer rests on the
    /// stamps, so it promises what [`FileStamp`] promises and no more: "the same" is no
    /// proof that no byte changed, and "not the same" is no proof that one did.
    pub fn same_as(&self, other: &SpaceScan) -> bool {
        self.sources == other.sources
            && self.files == other.files
            && self.faults.len() == other.faults.len()
            && self
                .faults
                .iter()
                .zip(&other.faults)
                .all(|(a, b)| a.rank() == b.rank() && a.path() == b.path())
    }
}

/// Reads the sources and the workflow files of the folder of a folder-managed space.
///
/// When the folder holds a folder `pero`, it is the one source of the space. Otherwise every
/// direct subfolder that holds a folder `pero` is a source. The workflow files of a source
/// are the regular files directly in its `pero` folder whose names do not start with `.`
/// and end with `.yaml` or `.yml`, in any case of the letters. Links are followed, and
/// every path of the result is a text: the folder as given, without the `/` characters at
/// its end, and the names of the listings.
///
/// The symbolic links on the way are read by the crate and never followed by the system:
/// those of the path of the space folder, and every entry that is a link, a source, a
/// workflows folder or a workflow file. A way is followed through at most 40 links, counted
/// from the root. One call makes at most two attempts. An attempt has one text for every
/// link, asks about every entry below the path that it walked, and reads every link again
/// at its end; when a link changed, nothing of what the attempt found is returned, and a
/// second attempt is made. So while a link on the way is replaced by a rename, the result
/// is that of the old state or of the new one and never a mix of two trees. When the
/// second attempt finds a link changed too, the call refuses: [`ScanError::Read`] with the
/// folder as given and a cause of the kind `Other` with the text `a symbolic link changed
/// during each of the two attempts to read it`. An attempt reads at most
/// [`MAX_SCAN_ENTRIES`] links; one more is the same error with the text `more than 10000
/// symbolic links were read`.
///
/// A failure that leaves nothing to say about the space is the error; an entry that could
/// not be read is a fault beside the result ([`SpaceScan::faults`]). A folder that exists
/// and holds no source is an empty result.
///
/// The scan opens no file, writes nothing and keeps nothing between two calls. It blocks
/// the calling thread for as long as the file system takes to answer; the questions of one
/// call are bounded by the entries that the listings may return, the 40 links of one way
/// and the links that an attempt may read, twice.
pub fn scan_space(folder: &str) -> Result<SpaceScan, ScanError> {
    scan_with(
        &mut links::System,
        folder,
        MAX_SCAN_ENTRIES,
        MAX_SCAN_ENTRIES,
    )
}

/// The scan with the questions of `ask`, and with the limit on the listed entries and the
/// bound on the link texts of one attempt as values, so that a test reaches them with a
/// handful of files.
pub(crate) fn scan_with<A: Ask>(
    ask: &mut A,
    folder: &str,
    limit: usize,
    kept: usize,
) -> Result<SpaceScan, ScanError> {
    if !folder.starts_with('/') {
        return Err(ScanError::NotAbsolute {
            folder: folder.to_owned(),
        });
    }
    let read = |source| ScanError::Read {
        path: folder.to_owned(),
        source,
    };
    let settled = links::settle(ask, kept, |attempt| {
        match scan_once(attempt, folder, limit) {
            Ok(scan) => Ok(Ok(scan)),
            Err(Ended::Error(error)) => Ok(Err(error)),
            Err(Ended::Full) => Ok(Err(read(attempt.too_many_kept()))),
            Err(Ended::OutOfDate) => Err(OutOfDate),
        }
    });
    settled.unwrap_or_else(|refusal| Err(read(refusal)))
}

/// Why one attempt of a scan ended without a `SpaceScan`.
enum Ended {
    /// The scan has an error, which is its result when the attempt holds.
    Error(ScanError),
    /// A link changed under the attempt: nothing of it is used.
    OutOfDate,
    /// The attempt read more links than it may keep.
    Full,
}

impl From<ScanError> for Ended {
    fn from(error: ScanError) -> Ended {
        Ended::Error(error)
    }
}

/// The error of a question that failed. "Out of date" and "full" are no answer about an
/// entry: they end the attempt at once.
fn failed(halt: Halt) -> Result<io::Error, Ended> {
    match halt {
        Halt::Io(error) => Ok(error),
        Halt::OutOfDate => Err(Ended::OutOfDate),
        Halt::Full => Err(Ended::Full),
    }
}

/// A source: its root, a text, and the place of its workflows folder.
type Source = (String, Place);

/// One attempt of a scan: every question and every listing goes through `attempt`.
fn scan_once<A: Ask>(
    attempt: &mut Attempt<'_, A>,
    folder: &str,
    limit: usize,
) -> Result<SpaceScan, Ended> {
    let space = match attempt.path(folder.as_bytes()) {
        Ok((place, named)) if named.is_folder() => place,
        Ok(_) => {
            return Err(Ended::Error(ScanError::NotAFolder {
                folder: folder.to_owned(),
            }));
        }
        Err(halt) => {
            let source = failed(halt)?;
            return Err(Ended::Error(if source.kind() == io::ErrorKind::NotFound {
                ScanError::Missing {
                    folder: folder.to_owned(),
                }
            } else {
                ScanError::Read {
                    path: folder.to_owned(),
                    source,
                }
            }));
        }
    };

    let stem = stem_of(folder);
    let mut counter = Counter {
        folder,
        limit,
        count: 0,
    };
    let mut faults = Vec::new();

    let sources: Vec<Source> = match attempt.entry(&space, WORKFLOWS_FOLDER.as_bytes()) {
        Ok((place, named)) if named.is_folder() => vec![(root_of(stem), place)],
        Ok(_) => list_sources(attempt, &space, folder, stem, &mut counter, &mut faults)?,
        Err(halt) => {
            let source = failed(halt)?;
            if source.kind() != io::ErrorKind::NotFound {
                return Err(Ended::Error(ScanError::Read {
                    path: below(stem, WORKFLOWS_FOLDER),
                    source,
                }));
            }
            list_sources(attempt, &space, folder, stem, &mut counter, &mut faults)?
        }
    };

    let mut files = Vec::new();
    let mut roots = Vec::with_capacity(sources.len());
    for (root, workflows) in sources {
        list_workflows(
            attempt,
            &root,
            &workflows,
            &mut counter,
            &mut files,
            &mut faults,
        )?;
        roots.push(root);
    }
    Ok(SpaceScan::new(roots, files, faults))
}

/// The count of the entries that the listings of one scan returned.
struct Counter<'a> {
    folder: &'a str,
    limit: usize,
    count: usize,
}

impl Counter<'_> {
    /// Counts one listed entry, whatever it is.
    fn one_more(&mut self) -> Result<(), ScanError> {
        self.count = self.count.saturating_add(1);
        if self.count > self.limit {
            return Err(ScanError::TooManyEntries {
                folder: self.folder.to_owned(),
                limit: self.limit,
            });
        }
        Ok(())
    }
}

/// Lists the space folder at its place and returns the sources among its entries.
fn list_sources<A: Ask>(
    attempt: &mut Attempt<'_, A>,
    space: &Place,
    folder: &str,
    stem: &str,
    counter: &mut Counter<'_>,
    faults: &mut Vec<ScanEntryError>,
) -> Result<Vec<Source>, Ended> {
    let unlisted = |source: io::Error| ScanError::Read {
        path: folder.to_owned(),
        source,
    };
    let mut sources = Vec::new();
    for name in attempt.list(space).map_err(unlisted)? {
        let name = name.map_err(unlisted)?;
        counter.one_more()?;
        // The questions go to the entry by its real name, also when it is no text.
        let text = OsStr::from_bytes(&name);
        if is_hidden(text) {
            continue;
        }
        let entry = match attempt.entry(space, &name) {
            Ok((place, named)) if named.is_folder() => place,
            Ok(_) => continue,
            Err(halt) => {
                faults.push(ScanEntryError::Read {
                    path: below_lossy(stem, text),
                    source: failed(halt)?,
                });
                continue;
            }
        };
        let workflows = match attempt.entry(&entry, WORKFLOWS_FOLDER.as_bytes()) {
            Ok((place, named)) if named.is_folder() => place,
            Ok(_) => continue,
            Err(halt) => {
                let source = failed(halt)?;
                if source.kind() != io::ErrorKind::NotFound {
                    faults.push(ScanEntryError::Read {
                        path: below(&below_lossy(stem, text), WORKFLOWS_FOLDER),
                        source,
                    });
                }
                continue;
            }
        };
        match source_root(stem, text) {
            Ok(root) => sources.push((root, workflows)),
            Err(fault) => faults.push(fault),
        }
    }
    Ok(sources)
}

/// Lists the workflows folder of one source at its place and adds its workflow files and
/// its faults. When the listing fails, the source gives one fault and nothing else.
fn list_workflows<A: Ask>(
    attempt: &mut Attempt<'_, A>,
    root: &str,
    workflows: &Place,
    counter: &mut Counter<'_>,
    files: &mut Vec<WorkflowFile>,
    faults: &mut Vec<ScanEntryError>,
) -> Result<(), Ended> {
    let folder = workflows_folder(root);
    let mut found = Vec::new();
    let mut found_faults = Vec::new();
    // An error of the listing, at its start or at any of its entries.
    let mut unlisted = None;
    match attempt.list(workflows) {
        Err(source) => unlisted = Some(source),
        Ok(names) => {
            for name in names {
                let name = match name {
                    Ok(name) => name,
                    Err(source) => {
                        unlisted = Some(source);
                        break;
                    }
                };
                counter.one_more()?;
                let path = match candidate(&folder, OsStr::from_bytes(&name)) {
                    Candidate::PassedOver => continue,
                    Candidate::Fault(fault) => {
                        found_faults.push(fault);
                        continue;
                    }
                    Candidate::Named(path) => path,
                };
                match attempt.entry(workflows, &name) {
                    // The stamp describes the file that the walk came to.
                    Ok((_, named)) if named.is_file() => found.push(WorkflowFile {
                        stamp: FileStamp::of(named.stamp()),
                        path,
                        source_root: root.to_owned(),
                    }),
                    Ok(_) => found_faults.push(ScanEntryError::NotAFile { path }),
                    Err(halt) => found_faults.push(ScanEntryError::Read {
                        path,
                        source: failed(halt)?,
                    }),
                }
            }
        }
    }
    match unlisted {
        None => {
            files.append(&mut found);
            faults.append(&mut found_faults);
        }
        Some(source) => faults.push(ScanEntryError::Read {
            path: folder,
            source,
        }),
    }
    Ok(())
}

/// What the name of an entry of a workflows folder makes of it, before any question.
#[derive(Debug)]
enum Candidate {
    /// No candidate: the entry is passed over without a question about it.
    PassedOver,
    /// A candidate whose name cannot be used.
    Fault(ScanEntryError),
    /// A candidate, with its path: the question about it decides the rest.
    Named(String),
}

/// Judges the name of an entry of the workflows folder `folder`.
fn candidate(folder: &str, name: &OsStr) -> Candidate {
    if is_hidden(name) || !has_workflow_ending(name) {
        return Candidate::PassedOver;
    }
    match name.to_str() {
        None => Candidate::Fault(ScanEntryError::NotUtf8 {
            path: below_lossy(folder, name),
        }),
        Some(name) if name.chars().any(char::is_control) => {
            Candidate::Fault(ScanEntryError::ControlCharacter {
                path: below(folder, name),
            })
        }
        Some(name) => Candidate::Named(below(folder, name)),
    }
}

/// The root of the source that the entry `name` of the space folder is, when its name can
/// be used. The entry is known to be a folder that holds a folder `pero`.
fn source_root(stem: &str, name: &OsStr) -> Result<String, ScanEntryError> {
    match name.to_str() {
        None => Err(ScanEntryError::NotUtf8 {
            path: below_lossy(stem, name),
        }),
        Some(name) if name.chars().any(char::is_control) => Err(ScanEntryError::ControlCharacter {
            path: below(stem, name),
        }),
        Some(name) => Ok(below(stem, name)),
    }
}

/// Whether a name starts with `.`.
fn is_hidden(name: &OsStr) -> bool {
    name.as_bytes().first() == Some(&b'.')
}

/// Whether a name ends with `.yaml` or `.yml`, the ASCII letters in any case.
fn has_workflow_ending(name: &OsStr) -> bool {
    let name = name.as_bytes();
    [b".yaml".as_slice(), b".yml".as_slice()]
        .iter()
        .any(|ending| {
            name.len()
                .checked_sub(ending.len())
                .and_then(|start| name.get(start..))
                .is_some_and(|end| end.eq_ignore_ascii_case(ending))
        })
}

/// The stem: the text of the space folder without the `/` characters at its end. It is
/// empty for the folder `/`.
fn stem_of(folder: &str) -> &str {
    folder.trim_end_matches('/')
}

/// The root of the one source that the space folder itself is.
fn root_of(stem: &str) -> String {
    if stem.is_empty() {
        "/".to_owned()
    } else {
        stem.to_owned()
    }
}

/// The workflows folder of a source: `<root>/pero`, and `/pero` for the root `/`.
fn workflows_folder(root: &str) -> String {
    below(stem_of(root), WORKFLOWS_FOLDER)
}

/// `<above>/<name>`, joined as texts.
fn below(above: &str, name: &str) -> String {
    format!("{above}/{name}")
}

/// `<above>/<name>` as a text, with every part of the name that is not valid UTF-8
/// replaced by U+FFFD.
fn below_lossy(above: &str, name: &OsStr) -> String {
    below(above, &name.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::io::Write;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    /// The scan of the system with a limit of the test on the listed entries.
    fn scan_within(folder: &str, limit: usize) -> Result<SpaceScan, ScanError> {
        scan_with(&mut links::System, folder, limit, MAX_SCAN_ENTRIES)
    }

    /// A temporary folder with its path as a text, and the space folder `S` in it.
    struct Case {
        t: String,
        _folder: tempfile::TempDir,
    }

    impl Case {
        fn new() -> Case {
            let folder = tempfile::tempdir().unwrap();
            let t = folder.path().to_str().unwrap().to_owned();
            fs::create_dir(format!("{t}/space")).unwrap();
            Case { t, _folder: folder }
        }

        fn s(&self, rest: &str) -> String {
            format!("{}/space/{rest}", self.t)
        }

        fn space(&self) -> String {
            format!("{}/space", self.t)
        }

        fn scan(&self) -> SpaceScan {
            scan_space(&self.space()).unwrap()
        }
    }

    // Case 46 of task 136: a refusal of the open keeps the path as it was given, and an
    // error is the source of `Read` with its kind and its text unchanged.
    #[test]
    fn a_refusal_of_the_open_becomes_an_error_with_the_path_as_given() {
        let case = Case::new();
        file(&case.s("src/pero/a.yaml"), b"x");
        let scan = case.scan();
        let kept = &scan.files()[0];
        let path = case.s("src/pero/a.yaml");

        match kept.refused(Refused::NotAFile) {
            WorkflowFileError::NotAFile { path: named } => assert_eq!(named, path),
            other => panic!("unexpected error: {other:?}"),
        }
        let built = [
            (io::ErrorKind::NotFound, "a text of the test"),
            (
                io::ErrorKind::Other,
                "more than 40 symbolic links on the path",
            ),
            (
                io::ErrorKind::Other,
                "a symbolic link took the place of a part of the path while it was read",
            ),
            (
                io::ErrorKind::PermissionDenied,
                "the symbolic link /tmp/l is not followed: it belongs to the user with the id 1002, and every user may write the folder that holds it",
            ),
            (
                io::ErrorKind::PermissionDenied,
                "the symbolic link /tmp/l may not be read by the user of the daemon",
            ),
        ];
        for (kind, text) in built {
            match kept.refused(Refused::Io(io::Error::new(kind, text))) {
                WorkflowFileError::Read {
                    path: named,
                    source,
                } => {
                    assert_eq!(named, path);
                    assert_eq!(source.kind(), kind);
                    assert_eq!(source.to_string(), text);
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }
    }

    fn file(path: &str, bytes: &[u8]) {
        fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn link(path: &str, target: &str) {
        fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target, path).unwrap();
    }

    /// One line on standard error that a passing test does not hide.
    fn say(line: &str) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }

    fn os(bytes: &[u8]) -> OsString {
        OsString::from_vec(bytes.to_vec())
    }

    fn stamp() -> FileStamp {
        FileStamp {
            device: 1,
            file_number: 2,
            size: 3,
            modified_seconds: 4,
            modified_nanoseconds: 5,
            changed_seconds: 6,
            changed_nanoseconds: 7,
        }
    }

    // Case 61.
    #[test]
    fn a_name_that_is_not_utf8_is_a_fault_with_the_replacement_character() {
        match candidate("/s/a/pero", &os(b"bad\xff.yaml")) {
            Candidate::Fault(ScanEntryError::NotUtf8 { path }) => {
                assert_eq!(path, "/s/a/pero/bad\u{fffd}.yaml");
            }
            other => panic!("expected NotUtf8, got {other:?}"),
        }
        match source_root("/s", &os(b"x\xff")) {
            Err(ScanEntryError::NotUtf8 { path }) => assert_eq!(path, "/s/x\u{fffd}"),
            other => panic!("expected NotUtf8, got {other:?}"),
        }
        assert!(matches!(
            candidate("/s/a/pero", &os(b"\xff.txt")),
            Candidate::PassedOver
        ));
    }

    #[test]
    fn the_name_decides_before_any_question() {
        for name in [
            "e.yaml.bak",
            "g.yaml~",
            "#h.yaml#",
            ".i.yaml.swp",
            ".yaml",
            ".yml",
            "yaml",
            "yml",
            "notes.txt",
            "schemas",
            "",
            ".a.yaml",
        ] {
            assert!(
                matches!(
                    candidate("/r/pero", OsStr::new(name)),
                    Candidate::PassedOver
                ),
                "{name:?}"
            );
        }
        for name in ["a.yaml", "b.yml", "C.YAML", "d.Yml", "a.b.yAmL", "ä.yml"] {
            match candidate("/r/pero", OsStr::new(name)) {
                Candidate::Named(path) => assert_eq!(path, format!("/r/pero/{name}")),
                other => panic!("{name:?}: {other:?}"),
            }
        }
        match candidate("/r/pero", OsStr::new("a\nb.yaml")) {
            Candidate::Fault(ScanEntryError::ControlCharacter { path }) => {
                assert_eq!(path, "/r/pero/a\nb.yaml");
            }
            other => panic!("{other:?}"),
        }
        // Not valid UTF-8 is judged before a control character.
        match candidate("/r/pero", &os(b"a\n\xff.yml")) {
            Candidate::Fault(ScanEntryError::NotUtf8 { path }) => {
                assert_eq!(path, "/r/pero/a\n\u{fffd}.yml");
            }
            other => panic!("{other:?}"),
        }
        match source_root("/s", OsStr::new("a\u{85}b")) {
            Err(ScanEntryError::ControlCharacter { path }) => assert_eq!(path, "/s/a\u{85}b"),
            other => panic!("{other:?}"),
        }
        assert_eq!(source_root("", OsStr::new("a")).unwrap(), "/a");
    }

    // Case 62, the part of the scan.
    #[test]
    fn the_paths_of_the_folder_that_is_the_root_of_the_file_system() {
        assert_eq!(stem_of("/"), "");
        assert_eq!(stem_of("//"), "");
        assert_eq!(stem_of("/s/"), "/s");
        assert_eq!(root_of(""), "/");
        assert_eq!(root_of("/s"), "/s");
        assert_eq!(workflows_folder("/"), "/pero");
        assert_eq!(workflows_folder("/s"), "/s/pero");
        match candidate(&workflows_folder(&root_of("")), OsStr::new("a.yaml")) {
            Candidate::Named(path) => assert_eq!(path, "/pero/a.yaml"),
            other => panic!("{other:?}"),
        }
    }

    /// A real name that is not valid UTF-8, where the file system takes one. Returns false
    /// and says so when it refuses the name.
    fn make_folder_with_bytes(path: OsString) -> bool {
        match fs::create_dir_all(&path) {
            Ok(()) => true,
            Err(error) => {
                say(&format!(
                    "pero-config: a unit test of the scan did not run with a real name: the \
                     file system refuses a name that is not UTF-8: {error}"
                ));
                false
            }
        }
    }

    #[test]
    fn real_names_that_are_not_utf8_are_faults_in_a_fixed_order() {
        let case = Case::new();
        file(&case.s("good/pero/a.yaml"), b"x");
        let mut source = OsString::from(case.s(""));
        source.push(os(b"x\xff/pero"));
        if !make_folder_with_bytes(source.clone()) {
            return;
        }
        let mut inside = source;
        inside.push("/a.yaml");
        fs::write(&inside, b"x").unwrap();
        // A second name that gives the same text, and a file in the sound source.
        let mut other = OsString::from(case.s(""));
        other.push(os(b"x\xfe/pero"));
        fs::create_dir_all(&other).unwrap();
        let mut bad = OsString::from(case.s("good/pero/"));
        bad.push(os(b"b\xff.yml"));
        fs::write(&bad, b"x").unwrap();

        let scan = case.scan();
        assert_eq!(scan.sources(), [case.s("good")]);
        assert_eq!(scan.files().len(), 1);
        let faults: Vec<(u8, &str)> = scan.faults().iter().map(|f| (f.rank(), f.path())).collect();
        let bad = case.s("good/pero/b\u{fffd}.yml");
        let x = case.s("x\u{fffd}");
        assert_eq!(
            faults,
            [(2, bad.as_str()), (2, x.as_str()), (2, x.as_str())]
        );
        assert!(scan.hides(&case.s("x\u{fffd}/pero/a.yaml")));
        assert!(scan.same_as(&case.scan()));
    }

    // Design review 1, finding 11: faults with one path have a fixed order.
    #[test]
    fn faults_with_one_path_do_not_depend_on_the_order_of_the_listing() {
        let read = || ScanEntryError::Read {
            path: "/s/x\u{fffd}".to_owned(),
            source: io::Error::other("made up"),
        };
        let not_utf8 = || ScanEntryError::NotUtf8 {
            path: "/s/x\u{fffd}".to_owned(),
        };
        let first = || ScanEntryError::NotAFile {
            path: "/s/a".to_owned(),
        };
        let one = SpaceScan::new(vec![], vec![], vec![not_utf8(), read(), first()]);
        let two = SpaceScan::new(vec![], vec![], vec![first(), read(), not_utf8()]);
        assert!(one.same_as(&two));
        assert!(two.same_as(&one));
        let ranks: Vec<u8> = one.faults().iter().map(ScanEntryError::rank).collect();
        assert_eq!(ranks, [1, 0, 2]);
        // The variant is compared.
        let three = SpaceScan::new(vec![], vec![], vec![first(), read(), read()]);
        assert!(!one.same_as(&three));
    }

    #[test]
    fn the_result_is_sorted_by_bytes() {
        let at = |path: &str| WorkflowFile {
            path: path.to_owned(),
            source_root: "/s".to_owned(),
            stamp: stamp(),
        };
        let scan = SpaceScan::new(
            vec!["/s/a-b".to_owned(), "/s/a".to_owned()],
            vec![at("/s/a/pero/x.yaml"), at("/s/a-b/pero/x.yaml")],
            vec![],
        );
        assert_eq!(scan.sources(), ["/s/a", "/s/a-b"]);
        assert_eq!(scan.files()[0].path(), "/s/a-b/pero/x.yaml");
    }

    // Gaps 5, 6 and 8 of the acceptance tests: each of the five things of a stamp decides,
    // the dates with their fractions.
    #[test]
    fn every_part_of_a_stamp_decides_its_equality() {
        let base = stamp();
        assert_eq!(base, stamp());
        assert_eq!(base.size(), 3);
        let changed = [
            FileStamp { device: 9, ..base },
            FileStamp {
                file_number: 9,
                ..base
            },
            FileStamp { size: 9, ..base },
            FileStamp {
                modified_seconds: 9,
                ..base
            },
            FileStamp {
                modified_nanoseconds: 9,
                ..base
            },
            FileStamp {
                changed_seconds: 9,
                ..base
            },
            FileStamp {
                changed_nanoseconds: 9,
                ..base
            },
        ];
        for other in changed {
            assert_ne!(base, other);
        }
        // Seven numbers of eight bytes: nothing else is in a stamp.
        assert_eq!(std::mem::size_of::<FileStamp>(), 56);
    }

    #[test]
    fn a_stamp_holds_what_the_system_says_about_the_file() {
        let case = Case::new();
        let path = case.s("pero/a.yaml");
        file(&path, b"hello");
        let about = fs::metadata(&path).unwrap();
        let scan = case.scan();
        let found = scan.files()[0].stamp();
        assert_eq!(
            found,
            FileStamp {
                device: about.dev(),
                file_number: about.ino(),
                size: 5,
                modified_seconds: about.mtime(),
                modified_nanoseconds: about.mtime_nsec(),
                changed_seconds: about.ctime(),
                changed_nanoseconds: about.ctime_nsec(),
            }
        );
    }

    // Gap 8: a modification date that moves by a millisecond is another stamp, where the
    // file system keeps milliseconds.
    #[test]
    fn a_millisecond_of_the_modification_date_is_another_stamp() {
        let case = Case::new();
        let path = case.s("pero/a.yaml");
        file(&path, b"x");
        let set = |milliseconds: u64| {
            let moment = UNIX_EPOCH + Duration::from_millis(1_000_000_000 + milliseconds);
            fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(moment)
                .unwrap();
            fs::metadata(&path).unwrap().mtime_nsec()
        };
        let kept_one = set(1);
        let one = case.scan().files()[0].stamp();
        let kept_two = set(2);
        let two = case.scan().files()[0].stamp();
        if kept_one == kept_two {
            say(
                "pero-config: a unit test of the stamp did not run: the file system of the \
                 temporary folder keeps no milliseconds of a modification date",
            );
            return;
        }
        assert_eq!(one.modified_nanoseconds, 1_000_000);
        assert_eq!(two.modified_nanoseconds, 2_000_000);
        assert_ne!(one, two);
    }

    // Gap 7: the access date is not in a stamp. Where setting it moves the change date, as
    // on Linux, the two stamps differ by the change date and the test cannot tell.
    #[test]
    fn the_access_date_is_not_in_a_stamp() {
        let case = Case::new();
        let path = case.s("pero/a.yaml");
        file(&path, b"x");
        let before = fs::metadata(&path).unwrap();
        let one = case.scan().files()[0].stamp();
        let times = fs::FileTimes::new().set_accessed(UNIX_EPOCH + Duration::from_secs(86_400));
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_times(times)
            .unwrap();
        let after = fs::metadata(&path).unwrap();
        let two = case.scan().files()[0].stamp();
        assert_ne!(
            (before.atime(), before.atime_nsec()),
            (after.atime(), after.atime_nsec()),
            "the access date did not move"
        );
        if (before.ctime(), before.ctime_nsec()) != (after.ctime(), after.ctime_nsec()) {
            say(
                "pero-config: a unit test of the stamp did not run: setting the access date of \
                 a file moves its change date on this system",
            );
            assert_ne!(one, two);
            return;
        }
        assert_eq!(one, two);
    }

    // Gap 1: the read does not use the stamp of the scan.
    #[test]
    fn a_file_that_shrank_since_the_scan_is_read_by_its_size_now() {
        let case = Case::new();
        let path = case.s("pero/a.yaml");
        file(&path, b"new and longer");
        let scan = case.scan();
        let kept = scan.files()[0].clone();
        assert_eq!(kept.stamp().size(), 14);
        match kept.read(10) {
            Err(WorkflowFileError::TooLarge { limit: 10, .. }) => {}
            other => panic!("{other:?}"),
        }
        fs::write(&path, b"old").unwrap();
        assert_eq!(kept.read(10).unwrap(), b"old");
        assert_eq!(kept.read(3).unwrap(), b"old");
        assert!(matches!(
            kept.read(2),
            Err(WorkflowFileError::TooLarge { limit: 2, .. })
        ));
    }

    #[test]
    fn the_bounds_of_the_read() {
        let case = Case::new();
        file(&case.s("pero/a.yaml"), b"");
        file(&case.s("pero/b.yaml"), b"\xff\x00x");
        let scan = case.scan();
        assert_eq!(scan.files()[0].read(0).unwrap(), b"");
        assert_eq!(scan.files()[0].read(usize::MAX).unwrap(), b"");
        assert_eq!(scan.files()[1].read(usize::MAX).unwrap(), b"\xff\x00x");
        match scan.files()[1].read(0) {
            Err(WorkflowFileError::TooLarge { path, limit: 0 }) => {
                assert_eq!(path, case.s("pero/b.yaml"));
            }
            other => panic!("{other:?}"),
        }
    }

    // Gap 2: the error values keep the text of the folder as it was given.
    #[test]
    fn the_errors_keep_the_text_of_the_folder_as_given() {
        let case = Case::new();
        let given = format!("{}//", case.space());
        file(&case.s("pero/a.yaml"), b"x");
        file(&case.s("pero/b.txt"), b"x");
        file(&case.s("pero/.c"), b"x");
        assert_eq!(scan_within(&given, 3).unwrap().files().len(), 1);
        match scan_within(&given, 2) {
            Err(ScanError::TooManyEntries { folder, limit: 2 }) => assert_eq!(folder, given),
            other => panic!("{other:?}"),
        }
        let gone = format!("{}/gone/", case.t);
        match scan_space(&gone) {
            Err(ScanError::Missing { folder }) => assert_eq!(folder, gone),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_space_folder_that_cannot_be_listed_keeps_its_text_as_given() {
        let case = Case::new();
        let given = format!("{}/", case.space());
        fs::set_permissions(case.space(), fs::Permissions::from_mode(0o300)).unwrap();
        let listed = fs::read_dir(case.space()).is_ok();
        let result = scan_space(&given);
        fs::set_permissions(case.space(), fs::Permissions::from_mode(0o755)).unwrap();
        if listed {
            say(
                "pero-config: a unit test of the scan did not run: permissions do not stop \
                 this user from listing a folder",
            );
            return;
        }
        match result {
            Err(ScanError::Read { path, source }) => {
                assert_eq!(path, given);
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("{other:?}"),
        }
    }

    // Gaps 3 and 4: an entry that is passed over by its name is never asked about.
    #[test]
    fn an_entry_that_is_passed_over_by_its_name_gives_no_fault() {
        let case = Case::new();
        let nothing = format!("{}/nothing", case.t);
        file(&case.s("a/pero/x.yaml"), b"x");
        link(&case.s("a/pero/notes.txt"), &nothing);
        link(&case.s("a/pero/.hidden.yaml"), &nothing);
        link(&case.s(".gone"), &nothing);
        let scan = case.scan();
        assert_eq!(scan.sources(), [case.s("a")]);
        assert_eq!(scan.files().len(), 1);
        assert!(scan.faults().is_empty(), "{:?}", scan.faults());

        let one = Case::new();
        file(&one.s("pero/a.yaml"), b"x");
        link(&one.s("pero/notes.txt"), &nothing);
        link(&one.s("pero/.b.yml"), &nothing);
        let scan = one.scan();
        assert_eq!(scan.files().len(), 1);
        assert!(scan.faults().is_empty(), "{:?}", scan.faults());
    }

    // Design review 1, finding 2: what the numbered statements give for a `pero` link that
    // leads nowhere.
    #[test]
    fn a_pero_link_that_leads_nowhere() {
        let nothing_case = Case::new();
        let nothing = format!("{}/nothing", nothing_case.t);

        // Of the space folder itself: the listing meets the entry (S6, step 1).
        let own = Case::new();
        link(&own.s("pero"), &nothing);
        let scan = own.scan();
        assert!(scan.sources().is_empty());
        assert_eq!(scan.faults().len(), 1);
        assert_eq!(scan.faults()[0].path(), own.s("pero"));
        assert!(scan.hides(&own.s("pero/a.yaml")));

        // Of a subfolder: nothing is at `<path>/pero`, so the folder is passed over (S6,
        // step 3).
        let sub = Case::new();
        link(&sub.s("d/pero"), &nothing);
        let scan = sub.scan();
        assert!(scan.sources().is_empty());
        assert!(scan.faults().is_empty());
        assert!(!scan.hides(&sub.s("d/pero/a.yaml")));
    }

    #[test]
    fn hides_compares_whole_components() {
        let scan = SpaceScan::new(
            vec![],
            vec![],
            vec![ScanEntryError::NotAFile {
                path: "/s/old".to_owned(),
            }],
        );
        assert!(scan.hides("/s/old"));
        assert!(scan.hides("/s/old/pero/a.yaml"));
        assert!(!scan.hides("/s/older"));
        assert!(!scan.hides("/s"));
        assert!(!scan.hides(""));
    }
}
