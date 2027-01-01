//! A walk of a path that reads every symbolic link itself.
//!
//! The system resolves a path in one go, and on Linux a read through a symbolic link that is
//! replaced meanwhile can end at a file that the path named at no moment. So the walk takes
//! the path apart, asks about every part by itself, opens a link that it finds, takes the text
//! of the link from that handle, and never gives the system a path with a link in it. What a
//! call hands out is then of the target that the links had before a replacement or of the
//! one they have after it.
//!
//! The walk asks the system only through the private trait [`Ask`]: the question about an
//! entry itself, one hold of a link, the open of a walked path and the user of the process.
//! Every call that is foreign to `std` and every choice by system is in `crate::sys`.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs::Metadata;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::open::{EntryKind, LastLink, OpenError, OpenedFile, open_regular};
use crate::sys;

/// The most link texts that one walk reads or uses again.
const MAX_LINKS: usize = 40;

/// The most times that one question about an entry is asked, that one entry is held in one
/// step of a walk, and that an attempt opens its file, while the system gives no answer.
pub(crate) const MAX_ASKS: usize = 16;

/// The twelve permission bits of a mode.
pub(crate) const PERMISSION_BITS: u32 = 0o7777;
/// The sticky bit of a folder.
const STICKY: u32 = 0o1000;
/// The write bit for others.
const OTHERS_WRITE: u32 = 0o002;

/// Opens the regular file that `path` names, for reading and without waiting. The symbolic
/// links of the path are read here, each through a handle on the link, and the system is
/// never asked to follow one.
///
/// The path must start with `/`. Every part of it is asked about by itself; a symbolic link is
/// opened without being followed, and the one handle says who owns the link and gives its
/// text, which is then walked in the place of the part. The path without links that results
/// is asked once what it names, and a regular file there is opened with
/// [`open_regular`](crate::open_regular) and [`LastLink::Refuse`]. The values and the bytes of
/// the [`OpenedFile`] are those of the one file that was opened.
///
/// **What it gives when the path changes during the call.** The premise: a link on the path is
/// replaced by a new link that is renamed over its name. A link that was replaced is not put
/// back under a name on the path: links are not exchanged, a link that is moved has no second
/// hard link, and a link is not moved from one name to another. And no folder on the way is
/// replaced by another entry during the call. Then a call answers for the target that a
/// replaced link had before the rename or for the one it has after it: the file there, whole,
/// or the refusal that the same call gives for that target when nothing moves, and never a
/// file that the path named at no moment. When one link is reached under two paths (two
/// spellings on a volume that ignores case, a second mount) and replaced twice during each of
/// the two attempts, or two links of one folder are both replaced during each, the answer can
/// be [`WalkError::Changed`]. It can be too on a system that gives no answer for a link that
/// is replaced during a hold (the sixth behaviour below): there a link that is replaced at
/// least sixteen times during each of the two attempts can be answered so, and one
/// replacement during a call never is. When the old target of a replaced link is removed,
/// the call walks once more and answers for the new target.
///
/// **What that rests on in the system.** Six behaviours; unit tests of this crate ask them of
/// the system itself, on every machine that runs the tests, and print what it answered:
///
/// 1. The question about an entry whose name holds a symbolic link at every moment, while the
///    link is replaced by renames, answers "a symbolic link" or gives no answer.
/// 2. The open of such an entry itself gives a handle on one of the links that the name held,
///    and the handle says of itself that it is a symbolic link; or either gives no answer.
/// 3. The handle gives the text of its own link, never another text, or gives no answer.
/// 4. A link that is held open keeps its device and file number, and no other link gets that
///    number while it is held.
/// 5. A question about an entry that is replaced by a rename, and the open of such an entry,
///    answer for one of the two entries or give no answer.
/// 6. A question, a hold or an open gives no answer only while the entry that it asks is
///    being replaced: every one that gives none has a replacement of its own, and one that
///    no replacement meets answers.
///
/// "No answer" is an error of the kind `InvalidInput` from the system. It is never read as a
/// property of an entry and never ends a call as an [`WalkError::Io`]: the question, the hold
/// or the open is made again at once, at most sixteen times, and then the attempt counts as
/// out of date. So an entry for which a system gives that error when nothing moves is
/// `Changed`. And where a system gives a hold no answer when its link is replaced during
/// that hold, as a macOS was seen to give the text of such a link none, a link that is
/// replaced during sixteen holds in a row puts an attempt out of date.
///
/// **Limits.** A folder on the way that gives way to a link within the call is followed by
/// the system. Two different links of one path that are both replaced within one call, the
/// outer one first, can lead to a file that the path named at no moment: a read of one path
/// asks no link again at its end. What the premise excludes (links that are exchanged or
/// moved, a hard link of a link under a name on the path) can do the same. Two replacements
/// with a removal within one call can give `NotFound`. A file system that gives one file
/// number to two links, or two numbers to one, is not told apart from the above. Beyond the
/// rule of [`WalkError::ForeignLink`] the walk is no guard against a user who may write a
/// link on the path.
///
/// **Systems.** On macOS the text of a link is asked of its handle with a call that the
/// system has from macOS 13, which is therefore the floor; and a link that the user of the
/// process may not read cannot be opened and is refused ([`WalkError::UnreadableLink`]). On
/// Linux every link is asked for the options of its mount, and a link on a mount with
/// `nosymfollow` is refused ([`WalkError::NoFollowMount`]); that question goes to the file
/// system of the link, so a file system that does not answer it refuses its links with an
/// `Io`.
///
/// The call blocks: it takes the time of the file system, about one question for every part
/// of the path and four more for every link, and on a volume that hangs it hangs too.
/// It may be made on the thread of the daemon, as `open_regular` may; a caller that walks
/// many paths, or a path on a volume that may hang, decides for itself whether to move the
/// call to a blocking thread. It waits for no other process, creates, changes and locks
/// nothing, and keeps nothing between calls: at most 41 descriptors on links are open during
/// a walk, and all are closed before the file is opened.
pub fn open_walked(path: &str) -> Result<OpenedFile, WalkError> {
    open_with(&mut System, path)
}

/// Resolves the symbolic links of `path` in the same way and says what the path names. It
/// opens no file and no folder.
///
/// The walk, its premise, what it rests on in the system and its limits are those of
/// [`open_walked`]; the call blocks in the same way, may be made on the thread of the daemon,
/// and keeps nothing between calls. In the place of the open there is one question about the
/// path without links, and its one answer fills the [`WalkedPath`]. So the answer is of a
/// moment: when a link on the path is replaced during the call, the returned path leads into
/// the old target or into the new one, never into the folder that holds the link, and what it
/// names later is for the caller to deal with. The call never reports an entry as a symbolic
/// link.
pub fn walk_path(path: &str) -> Result<WalkedPath, WalkError> {
    walk_with(&mut System, path)
}

/// A path without a symbolic link, and what the system said about the entry there when the
/// walk had reached it.
///
/// The values are of a moment and of a question about a path, not of a handle: they say what
/// was there when the walk arrived, and the entry can be another one afterwards. A caller
/// that must judge a file by its owner or its mode opens it with
/// [`open_walked`](crate::open_walked) and asks the [`OpenedFile`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkedPath {
    path: PathBuf,
    kind: Option<EntryKind>,
    mode: u32,
    owner: u32,
    links: usize,
}

impl WalkedPath {
    /// The walked path: it starts with `/`, and no part of it was a symbolic link when the
    /// walk asked. It has no empty part, no part `.` and no part `..`, and ends with `/` only
    /// when it is `/`. It need not be UTF-8, because the text of a link need not be.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The same path, owned.
    pub fn into_path(self) -> PathBuf {
        self.path
    }

    /// What the path names: `None` for a regular file, and never `Some(EntryKind::Link)`.
    pub fn kind(&self) -> Option<EntryKind> {
        self.kind
    }

    /// Whether the path names a regular file.
    pub fn is_file(&self) -> bool {
        self.kind.is_none()
    }

    /// Whether the path names a folder.
    pub fn is_folder(&self) -> bool {
        self.kind == Some(EntryKind::Folder)
    }

    /// The twelve permission bits of the entry, from the one question of the look.
    pub fn mode(&self) -> u32 {
        self.mode
    }

    /// The user id of the owner of the entry, from the same answer.
    pub fn owner(&self) -> u32 {
        self.owner
    }

    /// The number of link texts that the walk read or used again on the way.
    pub fn links(&self) -> usize {
        self.links
    }
}

/// Why a walk gave nothing.
///
/// [`WalkError::Changed`] says that the path changed during both attempts, and nothing else
/// says it: every other variant is an answer about a path at rest, or about one of the two
/// targets of a link that was replaced. A caller that wants to try again later does so on
/// `Changed` and on nothing else. `path` is the text that the call was given, byte for byte.
#[derive(Debug, thiserror::Error)]
pub enum WalkError {
    /// The path does not start with `/`. Nothing was asked.
    #[error("the path {path} does not start with /")]
    NotAbsolute {
        /// The path that was given, unchanged.
        path: String,
    },
    /// A question to the system or the open failed. A path with a NUL byte is refused so too,
    /// with the kind `InvalidInput`, before anything is asked.
    #[error("cannot walk the path {path}")]
    Io {
        /// The path that was given, unchanged.
        path: String,
        /// The error of the question or of the open, unchanged.
        #[source]
        source: io::Error,
    },
    /// The walk read or used again more than 40 link texts.
    #[error("more than 40 symbolic links on the path {path}")]
    TooManyLinks {
        /// The path that was given, unchanged.
        path: String,
    },
    /// The path ends in a link of another user, in a folder that every user may write and
    /// that has the sticky bit, and the link belongs neither to the user of the process nor
    /// to the owner of the folder. A link that stands for a folder above the last part is
    /// followed whoever owns it.
    #[error(
        "the symbolic link {} on the path {path} is not followed: it belongs to the user with the id {owner}, and every user may write the folder that holds it",
        link.display()
    )]
    ForeignLink {
        /// The path that was given, unchanged.
        path: String,
        /// The walked path of the link.
        link: PathBuf,
        /// The user id of the owner of the link, from the handle that gave its text.
        owner: u32,
    },
    /// A link that the user of the process may not read. Only macOS has one; `chmod -h a+r`
    /// on the link is the way out.
    #[error(
        "the symbolic link {} on the path {path} may not be read by the user of the process",
        link.display()
    )]
    UnreadableLink {
        /// The path that was given, unchanged.
        path: String,
        /// The walked path of the link.
        link: PathBuf,
    },
    /// A link on a mount with the option `nosymfollow`. Only Linux has one.
    #[error(
        "the symbolic link {} on the path {path} is not followed: it lies on a mount with the option nosymfollow",
        link.display()
    )]
    NoFollowMount {
        /// The path that was given, unchanged.
        path: String,
        /// The walked path of the link.
        link: PathBuf,
    },
    /// The links of the path changed during each of the two attempts: an entry changed its
    /// kind under the walk, one link under two paths or two links of one folder were replaced
    /// again and again, or the system gave no answer (an error of the kind `InvalidInput`)
    /// sixteen times in a row. Under a replacement the last cause is a change too: the link
    /// was replaced at least sixteen times during each attempt, and a caller may try again
    /// later. It is also the one cause that need not be a change: an entry for which a system
    /// gives that error when nothing moves is answered so too, and trying again does not help
    /// there.
    #[error(
        "the symbolic links on the path {path} changed during each of the two attempts to walk it"
    )]
    Changed {
        /// The path that was given, unchanged.
        path: String,
    },
    /// The path names something that is not a regular file. Only `open_walked` answers it.
    #[error("{path} is {kind}, not a regular file")]
    NotRegular {
        /// The path that was given, unchanged.
        path: String,
        /// What the path names; never [`EntryKind::Link`].
        kind: EntryKind,
    },
}

/// The device and the file number of an entry.
pub(crate) type Id = (u64, u64);

/// A date of an entry: the seconds and the nanoseconds, as the system gives them.
pub(crate) type Date = (i64, i64);

/// What the system calls an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
    /// Anything else, with its name.
    Other(EntryKind),
}

/// The answer of the question about an entry itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct About {
    pub(crate) kind: Kind,
    /// The whole mode, as the system gives it.
    pub(crate) mode: u32,
    pub(crate) owner: u32,
    pub(crate) id: Id,
    /// The link count: above 1 when the entry has a second name.
    pub(crate) names: u64,
    /// The size in bytes.
    pub(crate) size: u64,
    /// The date of the last change of the content.
    pub(crate) modified: Date,
    /// The date of the last change of the entry itself.
    pub(crate) changed: Date,
}

impl About {
    pub(crate) fn of(metadata: &Metadata) -> About {
        let file_type = metadata.file_type();
        let kind = if file_type.is_file() {
            Kind::File
        } else if file_type.is_symlink() {
            Kind::Link
        } else {
            Kind::Other(EntryKind::of(file_type))
        };
        About {
            kind,
            mode: metadata.mode(),
            owner: metadata.uid(),
            id: (metadata.dev(), metadata.ino()),
            names: metadata.nlink(),
            size: metadata.size(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }
}

/// What the handle of a hold said about its symbolic link, with the handle. Dropping the
/// handle closes it.
#[derive(Debug)]
pub(crate) struct Seen<H> {
    pub(crate) handle: H,
    pub(crate) id: Id,
    pub(crate) owner: u32,
    /// The link count that the handle gave: 0 when the replacement of the link had begun.
    pub(crate) names: u64,
    pub(crate) text: Vec<u8>,
    /// Whether the mount of the link has the option `nosymfollow`.
    pub(crate) no_follow: bool,
    /// The date of the last change of the link itself, from the same answer of the handle.
    pub(crate) changed: Date,
}

/// What one hold of an entry gave.
#[derive(Debug)]
pub(crate) enum Held<H> {
    /// The handle is a symbolic link and gave its text.
    Link(Seen<H>),
    /// The handle is no symbolic link.
    NotALink,
    /// The open, or a question to the handle, gave no answer.
    Nothing,
    /// The open failed with an error of another kind.
    NotOpened(io::Error),
}

/// The questions that the walk takes to the system. There is no question for a text by a
/// path. Every path that a question is given is a walked path, in which no part was a link
/// when it was asked, with at most one part more, and no question follows a link at the last
/// part but the listing, whose path is a walked path.
pub(crate) trait Ask {
    /// What keeps a link held. Dropping it lets the link go.
    type Handle;

    /// The names of a folder, as they are read.
    type Listing: Iterator<Item = io::Result<OsString>>;

    /// The question about the entry itself: `std::fs::symlink_metadata`.
    fn about(&mut self, path: &Path) -> io::Result<About>;

    /// One hold of the entry: `crate::sys::hold_link`. An `Err` is the error of a question to
    /// an open handle.
    fn hold(&mut self, path: &Path) -> io::Result<Held<Self::Handle>>;

    /// The open of a walked path: `open_regular` with `LastLink::Refuse`.
    fn open(&mut self, path: &Path) -> Result<OpenedFile, OpenError>;

    /// The listing of the folder at a walked path: `std::fs::read_dir`. Only an attempt of
    /// many walks asks it.
    fn list(&mut self, path: &Path) -> io::Result<Self::Listing>;

    /// The effective user id of the process.
    fn user(&mut self) -> u32;
}

/// The names that `std::fs::read_dir` gives, in its order and without `.` and `..`.
#[derive(Debug)]
pub(crate) struct Names(std::fs::ReadDir);

impl Iterator for Names {
    type Item = io::Result<OsString>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next()
            .map(|entry| entry.map(|entry| entry.file_name()))
    }
}

/// What a hold of the system gave, as the walk reads it. Whichever call of a hold gave no
/// answer, the walk does the same: the hold is made again.
fn held(hold: sys::Hold) -> Held<std::fs::File> {
    match hold {
        sys::Hold::Link(link) => Held::Link(Seen {
            handle: link.file,
            id: (link.device, link.number),
            owner: link.owner,
            names: link.names,
            text: link.text,
            no_follow: link.no_follow_mount,
            changed: (link.changed_seconds, link.changed_nanoseconds),
        }),
        sys::Hold::NotALink => Held::NotALink,
        sys::Hold::Nothing(_) => Held::Nothing,
        sys::Hold::NotOpened(error) => Held::NotOpened(error),
    }
}

/// The one implementation that asks the system.
pub(crate) struct System;

impl Ask for System {
    type Handle = std::fs::File;
    type Listing = Names;

    fn about(&mut self, path: &Path) -> io::Result<About> {
        std::fs::symlink_metadata(path).map(|metadata| About::of(&metadata))
    }

    fn hold(&mut self, path: &Path) -> io::Result<Held<Self::Handle>> {
        sys::hold_link(path).map(held)
    }

    fn open(&mut self, path: &Path) -> Result<OpenedFile, OpenError> {
        open_regular(path, LastLink::Refuse)
    }

    fn list(&mut self, path: &Path) -> io::Result<Names> {
        std::fs::read_dir(path).map(Names)
    }

    fn user(&mut self) -> u32 {
        crate::current_uid()
    }
}

/// One part of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    /// A name of an entry.
    Name(Vec<u8>),
    /// The part `..`.
    Up,
    /// The folder mark: the text ended with `/` or with the part `.`.
    Mark,
}

/// The parts of a text: what stands between its `/` characters, without the empty parts and
/// without the parts `.`. A text that ends with `/`, or whose last part is `.`, has the
/// folder mark as its last part.
pub(crate) fn parts(text: &[u8]) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut marked = false;
    for piece in text.split(|byte| *byte == b'/') {
        marked = piece.is_empty() || piece == b".";
        if marked {
            continue;
        }
        parts.push(if piece == b".." {
            Part::Up
        } else {
            Part::Name(piece.to_vec())
        });
    }
    // An empty text has one empty piece and no `/`: it has no part at all.
    if marked && !text.is_empty() {
        parts.push(Part::Mark);
    }
    parts
}

/// Why an attempt, or its walk, ended without an answer.
#[derive(Debug)]
pub(crate) enum Halt {
    /// The attempt saw the path change in a way that it cannot answer for, or the system gave
    /// no answer sixteen times in a row.
    OutOfDate,
    /// A question or the open failed.
    Io(io::Error),
    TooManyLinks,
    Foreign {
        link: Vec<u8>,
        owner: u32,
    },
    Unreadable {
        link: Vec<u8>,
    },
    NoFollow {
        link: Vec<u8>,
    },
    NotRegular(EntryKind),
}

/// An attempt that ended without an answer, with the count of links that its walk had.
#[derive(Debug)]
struct Stopped {
    halt: Halt,
    links: usize,
}

/// Whether a call makes a second attempt after this first one. It asks nothing. A second
/// attempt is made in exactly two cases: the first ended out of date, or it ended with an
/// error of the kind `NotFound` when its count of links was at least 1, because the old
/// target of a link that was replaced may have been removed.
fn second_attempt<T>(first: &Result<T, Stopped>) -> bool {
    match first {
        Err(Stopped {
            halt: Halt::OutOfDate,
            ..
        }) => true,
        Err(Stopped {
            halt: Halt::Io(error),
            links,
        }) => error.kind() == io::ErrorKind::NotFound && *links >= 1,
        _ => false,
    }
}

/// The error of a call whose last attempt ended with `halt`. An attempt that is out of date
/// is `Changed` here: there is no further attempt.
fn refusal(path: &str, halt: Halt) -> WalkError {
    let path = path.to_owned();
    match halt {
        Halt::OutOfDate => WalkError::Changed { path },
        Halt::Io(source) => WalkError::Io { path, source },
        Halt::TooManyLinks => WalkError::TooManyLinks { path },
        Halt::Foreign { link, owner } => WalkError::ForeignLink {
            path,
            link: owned_path(link),
            owner,
        },
        Halt::Unreadable { link } => WalkError::UnreadableLink {
            path,
            link: owned_path(link),
        },
        Halt::NoFollow { link } => WalkError::NoFollowMount {
            path,
            link: owned_path(link),
        },
        Halt::NotRegular(kind) => WalkError::NotRegular { path, kind },
    }
}

/// One call: the paths that are refused before anything is asked, then one attempt, and a
/// second one when [`second_attempt`] says so, never a third. The result of the last attempt
/// is the result of the call.
fn call<T>(path: &str, mut attempt: impl FnMut() -> Result<T, Stopped>) -> Result<T, WalkError> {
    if !path.starts_with('/') {
        return Err(WalkError::NotAbsolute {
            path: path.to_owned(),
        });
    }
    if path.contains('\0') {
        // What `std` answers for such a path to every question, without asking the system.
        // It is decided here, so that the walk never takes it for an answer of the system.
        return Err(WalkError::Io {
            path: path.to_owned(),
            source: io::Error::new(io::ErrorKind::InvalidInput, "the path holds a NUL byte"),
        });
    }
    let first = attempt();
    let last = if second_attempt(&first) {
        attempt()
    } else {
        first
    };
    last.map_err(|stopped| refusal(path, stopped.halt))
}

/// `open_walked` with the questions of `ask`: an attempt is the walk, the look and the open.
pub(crate) fn open_with<A: Ask>(ask: &mut A, path: &str) -> Result<OpenedFile, WalkError> {
    call(path, || {
        let (walked, links) = walk(ask, path.as_bytes())?;
        let stopped = |halt| Stopped { halt, links };
        let (kind, _) = look(ask, &walked).map_err(stopped)?;
        match kind {
            None => open(ask, &walked).map_err(stopped),
            Some(kind) => Err(stopped(Halt::NotRegular(kind))),
        }
    })
}

/// `walk_path` with the questions of `ask`: an attempt is the walk and the look.
pub(crate) fn walk_with<A: Ask>(ask: &mut A, path: &str) -> Result<WalkedPath, WalkError> {
    call(path, || {
        let (walked, links) = walk(ask, path.as_bytes())?;
        let (kind, about) = look(ask, &walked).map_err(|halt| Stopped { halt, links })?;
        Ok(WalkedPath {
            path: owned_path(walked),
            kind,
            mode: about.mode & PERMISSION_BITS,
            owner: about.owner,
            links,
        })
    })
}

pub(crate) fn as_path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

pub(crate) fn owned_path(bytes: Vec<u8>) -> PathBuf {
    PathBuf::from(OsString::from_vec(bytes))
}

/// The walked path with one name added.
pub(crate) fn with_name(walked: &[u8], name: &[u8]) -> Vec<u8> {
    let mut entry = Vec::with_capacity(walked.len() + 1 + name.len());
    entry.extend_from_slice(walked);
    if walked != b"/" {
        entry.push(b'/');
    }
    entry.extend_from_slice(name);
    entry
}

/// Takes the last part of a walked path away. `/` stays `/`.
fn without_last_name(walked: &mut Vec<u8>) {
    let cut = walked
        .iter()
        .rposition(|byte| *byte == b'/')
        .unwrap_or(0)
        .max(1);
    walked.truncate(cut);
}

/// The question about an entry itself. An error of the kind `InvalidInput` is no answer: it
/// says nothing about the entry, and the same question is asked again at once, at most
/// [`MAX_ASKS`] times; then the attempt is out of date. Any other error is `Halt::Io`.
pub(crate) fn question<A: Ask>(ask: &mut A, path: &[u8]) -> Result<About, Halt> {
    for _ in 0..MAX_ASKS {
        match ask.about(as_path(path)) {
            Ok(about) => return Ok(about),
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
            Err(error) => return Err(Halt::Io(error)),
        }
    }
    Err(Halt::OutOfDate)
}

/// What an attempt keeps of one link.
struct Record<H> {
    /// The open handle. It is never asked again: it keeps the file number of the link from
    /// being given to another link while the attempt lasts.
    _handle: H,
    id: Id,
    owner: u32,
    text: Vec<u8>,
    /// The walked path under which the record was made.
    path: Vec<u8>,
    /// The walked path of the folder that holds the link.
    folder: Vec<u8>,
    /// The name of the link in that folder.
    name: Vec<u8>,
    /// The device and the file number of that folder, once they were asked.
    folder_id: Option<Id>,
}

/// The records of one attempt, in the order in which they were made, and the walked paths
/// under which each is kept.
struct Kept<H> {
    records: Vec<Record<H>>,
    by_path: BTreeMap<Vec<u8>, usize>,
}

/// What a walk asks of the records of its links. The walk of one path keeps them for one
/// walk, with the folder rule; an attempt of many walks keeps them for all its walks, with
/// rules of its own.
pub(crate) trait Links<A: Ask> {
    /// Why a walk with these records ends without an answer: what a walk itself can say,
    /// and what the records add.
    type Stop: From<Halt>;

    /// The record that is kept under the walked path `entry`.
    fn kept(&self, entry: &[u8]) -> Option<usize>;

    /// The record of the link at `entry`, which the system has just called a symbolic link:
    /// `walked` is the folder that holds it and `name` its name there. The answer is the
    /// index of the record, which is kept under the walked path `entry` from now on.
    fn record(
        &mut self,
        ask: &mut A,
        walked: &[u8],
        name: &[u8],
        entry: &[u8],
    ) -> Result<usize, Self::Stop>;

    /// The owner and the text of a record.
    fn link(&self, index: usize) -> Option<(u32, &[u8])>;
}

impl<A: Ask> Links<A> for Kept<A::Handle> {
    type Stop = Halt;

    fn kept(&self, entry: &[u8]) -> Option<usize> {
        self.by_path.get(entry).copied()
    }

    fn record(
        &mut self,
        ask: &mut A,
        walked: &[u8],
        name: &[u8],
        entry: &[u8],
    ) -> Result<usize, Halt> {
        record(ask, self, walked, name, entry)
    }

    fn link(&self, index: usize) -> Option<(u32, &[u8])> {
        self.records
            .get(index)
            .map(|record| (record.owner, record.text.as_slice()))
    }
}

/// The walk of one attempt: the walked path of the text, and the count of links. Every handle
/// on a link is closed when it returns, by its last part or by an error.
fn walk<A: Ask>(ask: &mut A, text: &[u8]) -> Result<(Vec<u8>, usize), Stopped> {
    let mut kept = Kept {
        records: Vec::new(),
        by_path: BTreeMap::new(),
    };
    let mut walked = b"/".to_vec();
    let mut rest: VecDeque<Part> = parts(text).into();
    let mut links = 0;
    while let Some(part) = rest.pop_front() {
        if let Err(halt) = step(ask, &mut kept, &mut walked, &mut rest, &mut links, part) {
            return Err(Stopped { halt, links });
        }
    }
    Ok((walked, links))
}

/// One part of a walk.
pub(crate) fn step<A: Ask, L: Links<A>>(
    ask: &mut A,
    kept: &mut L,
    walked: &mut Vec<u8>,
    rest: &mut VecDeque<Part>,
    links: &mut usize,
    part: Part,
) -> Result<(), L::Stop> {
    let name = match part {
        Part::Name(name) => name,
        Part::Up | Part::Mark => {
            if walked.as_slice() != b"/" {
                // The walked path must name a folder that may be searched.
                question(ask, &with_name(walked, b"."))?;
                if part == Part::Up {
                    without_last_name(walked);
                }
            }
            return Ok(());
        }
    };
    let entry = with_name(walked, &name);
    let index = match kept.kept(&entry) {
        // The record answers, and the system is not asked.
        Some(index) => index,
        None => {
            // Whether an entry is a link is asked of the entry itself, and nothing else
            // decides it: no failed question is ever read as "no link".
            if question(ask, &entry)?.kind != Kind::Link {
                *walked = entry;
                return Ok(());
            }
            kept.record(ask, walked, &name, &entry)?
        }
    };
    cross(ask, kept, walked, rest, links, entry, index)?;
    Ok(())
}

/// The walk crosses the link at `entry`, whose record has the index `index`: the rule for a
/// link at the last part, the count of links, and the text of the link in the place of the
/// part. `walked` is the folder that holds the link.
pub(crate) fn cross<A: Ask, L: Links<A>>(
    ask: &mut A,
    kept: &L,
    walked: &mut Vec<u8>,
    rest: &mut VecDeque<Part>,
    links: &mut usize,
    entry: Vec<u8>,
    index: usize,
) -> Result<(), Halt> {
    let Some((owner, text)) = kept.link(index) else {
        // Every index that the records give is one of theirs; an attempt that finds
        // otherwise cannot answer.
        return Err(Halt::OutOfDate);
    };

    if at_last_part(rest) {
        let folder = question(ask, walked)?;
        if shared(folder.mode) && !followed(folder.mode, folder.owner, owner, ask.user()) {
            return Err(Halt::Foreign { link: entry, owner });
        }
    }

    *links += 1;
    if *links > MAX_LINKS {
        return Err(Halt::TooManyLinks);
    }
    if text.is_empty() {
        return Err(Halt::Io(io::Error::new(
            io::ErrorKind::NotFound,
            "a symbolic link with an empty text leads nowhere",
        )));
    }
    if text.starts_with(b"/") {
        walked.clear();
        walked.push(b'/');
    }
    for part in parts(text).into_iter().rev() {
        rest.push_front(part);
    }
    Ok(())
}

/// Whether a link is at the last part: no part is still to go behind it but folder marks.
fn at_last_part(rest: &VecDeque<Part>) -> bool {
    rest.iter().all(|part| *part == Part::Mark)
}

/// Whether every user may write the folder and it has the sticky bit.
fn shared(folder_mode: u32) -> bool {
    folder_mode & STICKY != 0 && folder_mode & OTHERS_WRITE != 0
}

/// Whether a link at the last part is followed. It asks nothing. A link is not followed in
/// exactly one case: every user may write the folder that holds it, the folder has the sticky
/// bit, and the link belongs neither to the user of the process nor to the owner of the
/// folder.
fn followed(folder_mode: u32, folder_owner: u32, link_owner: u32, me: u32) -> bool {
    !shared(folder_mode) || link_owner == me || link_owner == folder_owner
}

/// The holds of one step: the entry is held, and a hold that gave nothing is made again by
/// the name, at most [`MAX_ASKS`] holds; then the attempt is out of date. `nothing` says of a
/// hold that gave a link and its text whether it counts as one that gave nothing: the walk of
/// one path takes every such hold as its answer, and an attempt of many walks has a rule.
pub(crate) fn hold<A: Ask>(
    ask: &mut A,
    entry: &[u8],
    nothing: impl Fn(&Seen<A::Handle>) -> bool,
) -> Result<Seen<A::Handle>, Halt> {
    for _ in 0..MAX_ASKS {
        match ask.hold(as_path(entry)) {
            // The handle is closed, and the entry is opened again.
            Ok(Held::Link(seen)) if nothing(&seen) => {}
            Ok(Held::Link(seen)) => return Ok(seen),
            // Another entry took the name since the walk asked.
            Ok(Held::NotALink) => return Err(Halt::OutOfDate),
            // No answer says nothing about the entry. The handle, if there was one, is
            // closed, and the entry is opened again.
            Ok(Held::Nothing) => {}
            Ok(Held::NotOpened(error)) => {
                return Err(match question(ask, entry) {
                    Ok(about) if about.kind != Kind::Link => Halt::OutOfDate,
                    Ok(_) if error.kind() == io::ErrorKind::PermissionDenied => Halt::Unreadable {
                        link: entry.to_vec(),
                    },
                    Ok(_) | Err(Halt::Io(_)) => Halt::Io(error),
                    Err(halt) => halt,
                });
            }
            Err(error) => return Err(Halt::Io(error)),
        }
    }
    Err(Halt::OutOfDate)
}

/// The record of the link at `entry`, which the system has just called a symbolic link:
/// `walked` is the folder that holds it and `name` its name there. The answer is the index of
/// the record, which is kept under the walked path `entry` from now on.
fn record<A: Ask>(
    ask: &mut A,
    kept: &mut Kept<A::Handle>,
    walked: &[u8],
    name: &[u8],
    entry: &[u8],
) -> Result<usize, Halt> {
    // In a read of one path every hold that gave a link and its text is the answer, whatever
    // link count its handle gave.
    let seen = hold(ask, entry, |_| false)?;
    // The mount is judged for every hold that gave a text, before a record is looked up: a
    // link that is reached through a second mount is judged by that mount.
    if seen.no_follow {
        return Err(Halt::NoFollow {
            link: entry.to_vec(),
        });
    }

    // One link, by device and file number: the entry is a kept link under another walked
    // path. The new handle is closed when `seen` is dropped.
    if let Some(index) = kept.records.iter().position(|record| record.id == seen.id) {
        kept.by_path.insert(entry.to_vec(), index);
        return Ok(index);
    }

    // The folder rule: a new link is compared with every kept link of the same folder.
    let mut here = None;
    if !kept.records.is_empty() {
        let folder = question(ask, walked)?.id;
        here = Some(folder);
        for index in 0..kept.records.len() {
            let Some(kept_link) = kept.records.get_mut(index) else {
                break;
            };
            let theirs = match kept_link.folder_id {
                Some(id) => id,
                None => {
                    let id = question(ask, &kept_link.folder)?.id;
                    kept_link.folder_id = Some(id);
                    id
                }
            };
            if theirs == folder && same_entry(ask, kept_link, &seen, name, entry)? {
                kept.by_path.insert(entry.to_vec(), index);
                return Ok(index);
            }
        }
    }

    // A link that is new to the attempt.
    let index = kept.records.len();
    kept.records.push(Record {
        _handle: seen.handle,
        id: seen.id,
        owner: seen.owner,
        text: seen.text,
        path: entry.to_vec(),
        folder: walked.to_vec(),
        name: name.to_vec(),
        folder_id: here,
    });
    kept.by_path.insert(entry.to_vec(), index);
    Ok(index)
}

/// The folder rule for one kept link `kept_link` whose folder is the folder of the new hold
/// `seen`, which was made of `entry` with the name `name`: whether the two are one entry, so
/// that the kept text answers. `Ok(false)` says that they are two entries.
fn same_entry<A: Ask>(
    ask: &mut A,
    kept_link: &Record<A::Handle>,
    seen: &Seen<A::Handle>,
    name: &[u8],
    entry: &[u8],
) -> Result<bool, Halt> {
    // One folder and one name, byte for byte: one entry.
    if kept_link.name == name {
        return Ok(true);
    }
    match question(ask, &kept_link.path) {
        // The name of the kept link still holds it: two entries.
        Ok(now) if now.id == kept_link.id => Ok(false),
        // The name of the kept link has come to hold the new link.
        Ok(now) if now.id == seen.id => {
            // A link with a second name can be two entries.
            if now.names > 1 || seen.names > 1 {
                return Err(Halt::OutOfDate);
            }
            match question(ask, entry) {
                Ok(still) if still.id == seen.id => Ok(true),
                // The link has left the entry.
                _ => Err(Halt::OutOfDate),
            }
        }
        // It names something else, or the question failed: the entry itself decides.
        Ok(_) | Err(Halt::Io(_)) => match question(ask, entry) {
            Ok(now) if now.id == seen.id => Ok(false),
            _ => Err(Halt::OutOfDate),
        },
        Err(halt) => Err(halt),
    }
}

/// The look: the walked path is asked once what it names, and that one answer is the answer
/// of the look. `None` is a regular file. A symbolic link there ends the attempt out of date.
/// Nothing is opened.
pub(crate) fn look<A: Ask>(ask: &mut A, walked: &[u8]) -> Result<(Option<EntryKind>, About), Halt> {
    let about = question(ask, walked)?;
    match about.kind {
        Kind::File => Ok((None, about)),
        Kind::Link => Err(Halt::OutOfDate),
        Kind::Other(kind) => Ok((Some(kind), about)),
    }
}

/// The open of an attempt. An `Io` of the kind `InvalidInput` is no answer: the open is made
/// again at once, at most [`MAX_ASKS`] opens; then the attempt is out of date. The look is
/// not asked again.
fn open<A: Ask>(ask: &mut A, walked: &[u8]) -> Result<OpenedFile, Halt> {
    for _ in 0..MAX_ASKS {
        match ask.open(as_path(walked)) {
            Ok(file) => return Ok(file),
            Err(OpenError::NotRegular {
                kind: EntryKind::Link,
                ..
            }) => return Err(Halt::OutOfDate),
            Err(OpenError::NotRegular { kind, .. }) => return Err(Halt::NotRegular(kind)),
            Err(OpenError::Io { source, .. }) if source.kind() == io::ErrorKind::InvalidInput => {}
            Err(OpenError::Io { source, .. }) => return Err(Halt::Io(source)),
        }
    }
    Err(Halt::OutOfDate)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::Cell;
    use std::collections::HashMap;
    use std::fs;
    use std::io::Read;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::rc::Rc;

    use crate::sys::premise::{self, NoAnswers, ROUNDS, Swapper};

    use super::*;

    // ----- The double: an implementation of the questions that counts, hooks and builds -----

    /// The kind of a question.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) enum Q {
        About,
        Hold,
        Open,
        List,
    }

    /// The tokens of the holds of a double: how many are alive, the most that were alive at
    /// one moment, and how many were made.
    #[derive(Debug, Default)]
    pub(crate) struct Tokens {
        pub(crate) alive: Cell<usize>,
        pub(crate) most: Cell<usize>,
        pub(crate) made: Cell<usize>,
    }

    /// What a double hands out as the handle of a hold. It counts when it is made and when
    /// it is dropped, and keeps the real handle when the hold was one of the system.
    #[derive(Debug)]
    pub(crate) struct Token {
        _file: Option<fs::File>,
        tokens: Rc<Tokens>,
    }

    impl Token {
        pub(crate) fn new(tokens: &Rc<Tokens>, file: Option<fs::File>) -> Token {
            tokens.alive.set(tokens.alive.get() + 1);
            tokens.most.set(tokens.most.get().max(tokens.alive.get()));
            tokens.made.set(tokens.made.get() + 1);
            Token {
                _file: file,
                tokens: Rc::clone(tokens),
            }
        }
    }

    impl Drop for Token {
        fn drop(&mut self) {
            self.tokens.alive.set(self.tokens.alive.get() - 1);
        }
    }

    /// A built answer for the question with this path that is asked for the n-th time, from
    /// 1; `None` passes the question on to the system.
    pub(crate) type Built<T> = Box<dyn FnMut(&[u8], usize) -> Option<T>>;

    /// What a double runs directly after a question: its kind, its path, and how often it
    /// was asked with this path, this time included.
    pub(crate) type Hook = Box<dyn FnMut(Q, &[u8], usize)>;

    /// The double. Every question is counted by its kind and its path. A built answer takes
    /// the place of the system; `after` runs directly after a question was answered.
    pub(crate) struct Double {
        pub(crate) asked: Vec<(Q, Vec<u8>)>,
        pub(crate) users: usize,
        pub(crate) about: Built<io::Result<About>>,
        pub(crate) hold: Built<io::Result<Held<Token>>>,
        pub(crate) open: Built<Result<OpenedFile, OpenError>>,
        pub(crate) list: Built<io::Result<Listed>>,
        pub(crate) after: Hook,
        pub(crate) me: Option<u32>,
        pub(crate) tokens: Rc<Tokens>,
    }

    /// The listing that a double hands out.
    pub(crate) type Listed = Box<dyn Iterator<Item = io::Result<OsString>>>;

    impl Double {
        /// A counting double: every question goes to the system.
        pub(crate) fn counting() -> Double {
            Double {
                asked: Vec::new(),
                users: 0,
                about: Box::new(|_, _| None),
                hold: Box::new(|_, _| None),
                open: Box::new(|_, _| None),
                list: Box::new(|_, _| None),
                after: Box::new(|_, _, _| {}),
                me: None,
                tokens: Rc::default(),
            }
        }

        /// A double that runs `hook` directly after every question.
        pub(crate) fn hooked(hook: impl FnMut(Q, &[u8], usize) + 'static) -> Double {
            Double {
                after: Box::new(hook),
                ..Double::counting()
            }
        }

        fn note(&mut self, q: Q, path: &Path) -> (Vec<u8>, usize) {
            let bytes = path.as_os_str().as_bytes().to_vec();
            self.asked.push((q, bytes.clone()));
            let n = self.count(q, &bytes);
            (bytes, n)
        }

        /// How often the question of this kind was asked with this path.
        pub(crate) fn count(&self, q: Q, path: impl AsRef<[u8]>) -> usize {
            self.asked
                .iter()
                .filter(|(kind, asked)| *kind == q && asked.as_slice() == path.as_ref())
                .count()
        }

        /// How often a question of this kind was asked at all.
        pub(crate) fn total(&self, q: Q) -> usize {
            self.asked.iter().filter(|(kind, _)| *kind == q).count()
        }

        /// Every question with how often it was asked.
        pub(crate) fn tally(&self) -> BTreeMap<(Q, Vec<u8>), usize> {
            let mut tally = BTreeMap::new();
            for asked in &self.asked {
                *tally.entry(asked.clone()).or_insert(0) += 1;
            }
            tally
        }
    }

    impl Ask for Double {
        type Handle = Token;
        type Listing = Listed;

        fn about(&mut self, path: &Path) -> io::Result<About> {
            let (bytes, n) = self.note(Q::About, path);
            let answer = (self.about)(&bytes, n).unwrap_or_else(|| System.about(path));
            (self.after)(Q::About, &bytes, n);
            answer
        }

        fn hold(&mut self, path: &Path) -> io::Result<Held<Token>> {
            let (bytes, n) = self.note(Q::Hold, path);
            let answer = (self.hold)(&bytes, n).unwrap_or_else(|| {
                Ok(match System.hold(path)? {
                    Held::Link(seen) => Held::Link(Seen {
                        handle: Token::new(&self.tokens, Some(seen.handle)),
                        id: seen.id,
                        owner: seen.owner,
                        names: seen.names,
                        text: seen.text,
                        no_follow: seen.no_follow,
                        changed: seen.changed,
                    }),
                    Held::NotALink => Held::NotALink,
                    Held::Nothing => Held::Nothing,
                    Held::NotOpened(error) => Held::NotOpened(error),
                })
            });
            (self.after)(Q::Hold, &bytes, n);
            answer
        }

        fn open(&mut self, path: &Path) -> Result<OpenedFile, OpenError> {
            let (bytes, n) = self.note(Q::Open, path);
            let answer = (self.open)(&bytes, n).unwrap_or_else(|| System.open(path));
            (self.after)(Q::Open, &bytes, n);
            answer
        }

        fn list(&mut self, path: &Path) -> io::Result<Listed> {
            let (bytes, n) = self.note(Q::List, path);
            let answer = (self.list)(&bytes, n)
                .unwrap_or_else(|| System.list(path).map(|names| Box::new(names) as Listed));
            (self.after)(Q::List, &bytes, n);
            answer
        }

        fn user(&mut self) -> u32 {
            self.users += 1;
            self.me.unwrap_or_else(|| System.user())
        }
    }

    pub(crate) fn no_answer() -> io::Error {
        io::Error::from(io::ErrorKind::InvalidInput)
    }

    // ----- A built world: every answer is scripted, and the system is never asked -----

    /// The user of the process in a built world.
    const ME: u32 = 1000;

    /// One scripted answer of the question about an entry.
    #[derive(Debug, Clone)]
    enum Said {
        Is(About),
        Fails(io::ErrorKind),
    }

    /// One scripted hold.
    #[derive(Debug, Clone)]
    enum Plan {
        Link {
            id: u64,
            owner: u32,
            names: u64,
            text: Vec<u8>,
            no_follow: bool,
        },
        NotALink,
        Nothing,
        NotOpened(io::ErrorKind),
        Fails(io::ErrorKind),
    }

    fn built(kind: Kind, mode: u32, id: u64) -> About {
        About {
            kind,
            mode,
            owner: ME,
            id: (1, id),
            names: 1,
            size: 0,
            modified: (0, 0),
            changed: (0, 0),
        }
    }

    fn a_folder(id: u64) -> Said {
        Said::Is(built(Kind::Other(EntryKind::Folder), 0o040_755, id))
    }

    fn a_file(id: u64) -> Said {
        Said::Is(built(Kind::File, 0o100_644, id))
    }

    fn a_link(id: u64) -> Said {
        Said::Is(built(Kind::Link, 0o120_777, id))
    }

    fn a_link_with_names(id: u64, names: u64) -> Said {
        Said::Is(About {
            names,
            ..built(Kind::Link, 0o120_777, id)
        })
    }

    fn holds_link(id: u64, text: &str) -> Plan {
        Plan::Link {
            id,
            owner: ME,
            names: 1,
            text: text.as_bytes().to_vec(),
            no_follow: false,
        }
    }

    /// The scripts of a built world. The n-th question with a path gets the answer of its
    /// script at the place `(n - 1) % length`, so that a second attempt, which asks as the
    /// first did, gets the same answers. A question with a path that has no script fails the
    /// test, and so does every open.
    #[derive(Default)]
    struct World {
        about: HashMap<Vec<u8>, Vec<Said>>,
        hold: HashMap<Vec<u8>, Vec<Plan>>,
    }

    impl World {
        fn says(mut self, path: impl AsRef<[u8]>, script: &[Said]) -> World {
            self.about.insert(path.as_ref().to_vec(), script.to_vec());
            self
        }

        fn holds(mut self, path: impl AsRef<[u8]>, script: &[Plan]) -> World {
            self.hold.insert(path.as_ref().to_vec(), script.to_vec());
            self
        }

        fn double(self) -> Double {
            let World { about, hold } = self;
            let tokens = Rc::new(Tokens::default());
            let for_holds = Rc::clone(&tokens);
            Double {
                about: Box::new(move |path, n| {
                    let script = about.get(path).unwrap_or_else(|| {
                        panic!(
                            "the double was asked about {}",
                            String::from_utf8_lossy(path)
                        )
                    });
                    Some(match &script[(n - 1) % script.len()] {
                        Said::Is(about) => Ok(*about),
                        Said::Fails(kind) => Err(io::Error::from(*kind)),
                    })
                }),
                hold: Box::new(move |path, n| {
                    let script = hold.get(path).unwrap_or_else(|| {
                        panic!(
                            "the double was asked to hold {}",
                            String::from_utf8_lossy(path)
                        )
                    });
                    Some(match &script[(n - 1) % script.len()] {
                        Plan::Link {
                            id,
                            owner,
                            names,
                            text,
                            no_follow,
                        } => Ok(Held::Link(Seen {
                            handle: Token::new(&for_holds, None),
                            id: (1, *id),
                            owner: *owner,
                            names: *names,
                            text: text.clone(),
                            no_follow: *no_follow,
                            changed: (0, 0),
                        })),
                        Plan::NotALink => Ok(Held::NotALink),
                        Plan::Nothing => Ok(Held::Nothing),
                        Plan::NotOpened(kind) => Ok(Held::NotOpened(io::Error::from(*kind))),
                        Plan::Fails(kind) => Err(io::Error::from(*kind)),
                    })
                }),
                open: Box::new(|path, _| {
                    panic!(
                        "the double was asked to open {}",
                        String::from_utf8_lossy(path)
                    )
                }),
                me: Some(ME),
                tokens,
                ..Double::counting()
            }
        }
    }

    // ----- A real tree in a temporary folder that is made canonical -----

    struct Tree {
        _dir: tempfile::TempDir,
        /// The canonical path of the folder: a text without a link.
        c: String,
    }

    fn tree() -> Tree {
        let dir = tempfile::tempdir().unwrap();
        let c = fs::canonicalize(dir.path())
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        Tree { _dir: dir, c }
    }

    fn file(path: &str, bytes: &[u8]) {
        fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn link(path: &str, text: &str) {
        fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
        symlink(text, path).unwrap();
    }

    /// Replaces what is at `path` by a symbolic link, in one step.
    fn put(path: &str, text: &str) {
        let spare = format!("{path}.next");
        symlink(text, &spare).unwrap();
        fs::rename(&spare, path).unwrap();
    }

    /// Replaces what is at `path` by a regular file, in one step.
    fn put_file(path: &str, bytes: &[u8]) {
        let spare = format!("{path}.next");
        fs::write(&spare, bytes).unwrap();
        fs::rename(&spare, path).unwrap();
    }

    impl Tree {
        fn at(&self, rel: &str) -> String {
            format!("{}/{rel}", self.c)
        }

        fn file(&self, rel: &str, bytes: &[u8]) {
            file(&self.at(rel), bytes);
        }

        fn dir(&self, rel: &str) {
            fs::create_dir_all(self.at(rel)).unwrap();
        }

        fn link(&self, rel: &str, text: &str) {
            link(&self.at(rel), text);
        }

        /// The first part of the folder, as a path: with links whose texts are relative, a
        /// walk asks about it exactly once, so its count is the count of the attempts.
        fn first_part(&self) -> String {
            let name = self.c.split('/').nth(1).unwrap();
            assert!(
                self.c.len() > name.len() + 1,
                "the folder has one part only"
            );
            format!("/{name}")
        }

        fn attempts(&self, double: &Double) -> usize {
            double.count(Q::About, self.first_part())
        }
    }

    fn bytes_of(result: Result<OpenedFile, WalkError>) -> Vec<u8> {
        let mut bytes = Vec::new();
        result.unwrap().into_file().read_to_end(&mut bytes).unwrap();
        bytes
    }

    fn assert_changed<T: std::fmt::Debug>(result: Result<T, WalkError>, given: &str) {
        match result {
            Err(WalkError::Changed { path }) => assert_eq!(path, given),
            other => panic!("expected Changed, got {other:?}"),
        }
    }

    fn assert_io<T: std::fmt::Debug>(
        result: Result<T, WalkError>,
        given: &str,
        kind: io::ErrorKind,
    ) {
        match result {
            Err(WalkError::Io { path, source }) => {
                assert_eq!(path, given);
                assert_eq!(source.kind(), kind, "{source:?}");
            }
            other => panic!("expected Io({kind:?}), got {other:?}"),
        }
    }

    fn walked_bytes(result: &Result<(Vec<u8>, usize), Stopped>) -> (&[u8], usize) {
        match result {
            Ok((walked, links)) => (walked.as_slice(), *links),
            Err(stopped) => panic!("the walk stopped: {stopped:?}"),
        }
    }

    // ----- The cases -----

    // Case 40 (W1): the parts of a text.
    #[test]
    fn case_40_the_parts_of_a_text() {
        let name = |text: &str| Part::Name(text.as_bytes().to_vec());
        assert_eq!(parts(b"/a//b/./c"), [name("a"), name("b"), name("c")]);
        assert_eq!(parts(b"/a/b/"), [name("a"), name("b"), Part::Mark]);
        assert_eq!(parts(b"/a/b/."), [name("a"), name("b"), Part::Mark]);
        assert_eq!(parts(b"/"), [Part::Mark]);
        assert_eq!(parts(b"a/../b"), [name("a"), Part::Up, name("b")]);
        assert_eq!(parts(b""), []);
        // Beyond the row: the texts that a link can have.
        assert_eq!(parts(b"."), [Part::Mark]);
        assert_eq!(parts(b".."), [Part::Up]);
        assert_eq!(parts(b"../a/"), [Part::Up, name("a"), Part::Mark]);
        assert_eq!(parts(b"...").len(), 1);
    }

    #[test]
    fn a_walked_path_gets_a_name_and_loses_its_last_one() {
        assert_eq!(with_name(b"/", b"a"), b"/a");
        assert_eq!(with_name(b"/a", b"b"), b"/a/b");
        for (from, to) in [("/a/b", "/a"), ("/a", "/"), ("/", "/")] {
            let mut walked = from.as_bytes().to_vec();
            without_last_name(&mut walked);
            assert_eq!(walked, to.as_bytes(), "{from}");
        }
    }

    fn stopped_with(halt: Halt, links: usize) -> Result<u8, Stopped> {
        Err(Stopped { halt, links })
    }

    fn io_halt(kind: io::ErrorKind) -> Halt {
        Halt::Io(io::Error::from(kind))
    }

    // Case 41 (A3, A4): what decides about a second attempt, with built results.
    #[test]
    fn case_41_a_second_attempt_is_made_in_two_cases_and_never_a_third() {
        use io::ErrorKind::{NotFound, PermissionDenied};

        assert!(second_attempt(&stopped_with(Halt::OutOfDate, 0)));
        assert!(second_attempt(&stopped_with(io_halt(NotFound), 1)));
        assert!(!second_attempt(&stopped_with(io_halt(NotFound), 0)));
        assert!(!second_attempt(&stopped_with(io_halt(PermissionDenied), 3)));
        assert!(!second_attempt(&stopped_with(
            Halt::NotRegular(EntryKind::Folder),
            2
        )));
        assert!(!second_attempt(&stopped_with(Halt::TooManyLinks, 41)));
        assert!(!second_attempt(&stopped_with(
            Halt::Foreign {
                link: b"/l".to_vec(),
                owner: 7
            },
            1
        )));
        assert!(!second_attempt(&stopped_with(
            Halt::Unreadable {
                link: b"/l".to_vec()
            },
            1
        )));
        assert!(!second_attempt(&stopped_with(
            Halt::NoFollow {
                link: b"/l".to_vec()
            },
            1
        )));
        assert!(!second_attempt(&Ok::<u8, Stopped>(1)));

        // The call: the attempts are taken from a list, and their number is counted.
        let run = |attempts: Vec<Result<u8, Stopped>>| {
            let mut attempts = attempts.into_iter();
            let mut made = 0;
            let result = call("/p", || {
                made += 1;
                attempts.next().unwrap()
            });
            (result, made)
        };

        // The result is that of the second attempt.
        let (result, made) = run(vec![stopped_with(Halt::OutOfDate, 0), Ok(7)]);
        assert_eq!((result.unwrap(), made), (7, 2));
        let (result, made) = run(vec![stopped_with(io_halt(NotFound), 1), Ok(8)]);
        assert_eq!((result.unwrap(), made), (8, 2));
        let (result, made) = run(vec![
            stopped_with(Halt::OutOfDate, 0),
            stopped_with(Halt::NotRegular(EntryKind::Socket), 0),
            Ok(9),
        ]);
        assert!(matches!(
            result,
            Err(WalkError::NotRegular {
                kind: EntryKind::Socket,
                ..
            })
        ));
        assert_eq!(made, 2);

        // Never a third: a second attempt that is out of date is `Changed`, and one that
        // finds nothing is the error.
        let (result, made) = run(vec![
            stopped_with(Halt::OutOfDate, 0),
            stopped_with(Halt::OutOfDate, 0),
            Ok(9),
        ]);
        assert_changed(result, "/p");
        assert_eq!(made, 2);
        let (result, made) = run(vec![
            stopped_with(io_halt(NotFound), 2),
            stopped_with(io_halt(NotFound), 2),
            Ok(9),
        ]);
        assert_io(result, "/p", NotFound);
        assert_eq!(made, 2);

        // One attempt for everything else.
        let (result, made) = run(vec![stopped_with(io_halt(NotFound), 0), Ok(9)]);
        assert_io(result, "/p", NotFound);
        assert_eq!(made, 1);
        let (result, made) = run(vec![stopped_with(io_halt(PermissionDenied), 3), Ok(9)]);
        assert_io(result, "/p", PermissionDenied);
        assert_eq!(made, 1);
        let (result, made) = run(vec![stopped_with(Halt::TooManyLinks, 41), Ok(9)]);
        assert!(matches!(result, Err(WalkError::TooManyLinks { .. })));
        assert_eq!(made, 1);
        let (result, made) = run(vec![Ok(3), Ok(9)]);
        assert_eq!((result.unwrap(), made), (3, 1));
    }

    /// The layout of acceptance case 22: the text of a link in each tree leads back through
    /// the link that is replaced.
    fn crossed_twice() -> Tree {
        let t = tree();
        for (rel, bytes) in [
            ("r1/a", "r1a"),
            ("r1/b", "r1b"),
            ("r2/a", "r2a"),
            ("r2/b", "r2b"),
        ] {
            t.file(rel, bytes.as_bytes());
        }
        t.link("r1/s", "../cur/a");
        t.link("r2/s", "../cur/b");
        t.link("cur", "r1");
        t
    }

    // Case 42 (L9, W3, H2): the second crossing of a link takes the record and asks nothing.
    #[test]
    fn case_42_a_link_that_is_crossed_twice_is_asked_and_held_once() {
        let t = crossed_twice();
        let cur = t.at("cur");
        let moved = cur.clone();
        let mut double = Double::hooked(move |q, path, n| {
            if q == Q::Hold && path == moved.as_bytes() && n == 1 {
                put(&moved, "r2");
            }
        });
        let result = walk(&mut double, t.at("cur/s").as_bytes());
        assert_eq!(walked_bytes(&result), (t.at("r1/a").as_bytes(), 3));
        assert_eq!(double.count(Q::About, &cur), 1);
        assert_eq!(double.count(Q::Hold, &cur), 1);
        // Two links were held: `cur` and `r1/s`.
        assert_eq!(double.total(Q::Hold), 2);
        // No link is at the last part in a folder that every user may write, so the user of
        // the process is not asked (N3), and nothing is opened by a walk.
        assert_eq!(double.users, 0);
        assert_eq!(double.total(Q::Open), 0);
        // The same walk without the record would read `r2/a`: the name now holds `r2`.
        assert_eq!(fs::read(t.at("cur/a")).unwrap(), b"r2a");
    }

    // Case 43 (L3, H3): one link under two walked paths is one record, by its number.
    #[test]
    fn case_43_one_link_under_two_walked_paths_is_one_record() {
        let t = tree();
        t.file("r1/f", b"in");
        t.link("cur", "r1");
        let (cur, upper) = (t.at("cur"), t.at("CUR"));
        let tokens = Rc::new(Tokens::default());
        let alive_later = Rc::new(Cell::new(usize::MAX));

        let mut double = Double::counting();
        double.tokens = Rc::clone(&tokens);
        // The double answers for `CUR` as the system answers for `cur`.
        let (from, to) = (upper.clone(), cur.clone());
        double.about = Box::new(move |path, _| {
            (path == from.as_bytes()).then(|| System.about(Path::new(&to)))
        });
        let (from, to, for_holds) = (upper.clone(), cur.clone(), Rc::clone(&tokens));
        double.hold = Box::new(move |path, _| {
            (path == from.as_bytes()).then(|| {
                Ok(match System.hold(Path::new(&to))? {
                    Held::Link(seen) => Held::Link(Seen {
                        handle: Token::new(&for_holds, Some(seen.handle)),
                        id: seen.id,
                        owner: seen.owner,
                        names: seen.names,
                        text: seen.text,
                        no_follow: seen.no_follow,
                        changed: seen.changed,
                    }),
                    other => panic!("the hold of the link is {other:?}"),
                })
            })
        });
        // The tokens that are alive when the walk asks its next question after the hold of
        // `CUR`: the part `r1`, for the second time.
        let (r1, seen_alive, counted) = (t.at("r1"), Rc::clone(&alive_later), Rc::clone(&tokens));
        double.after = Box::new(move |q, path, n| {
            if q == Q::About && path == r1.as_bytes() && n == 2 {
                seen_alive.set(counted.alive.get());
            }
        });

        let path = t.at("cur/../CUR/../CUR/f");
        let result = walk(&mut double, path.as_bytes());
        // The count goes up at every crossing: three times.
        assert_eq!(walked_bytes(&result), (t.at("r1/f").as_bytes(), 3));
        // One record: the second hold was made, and released at once.
        assert_eq!(tokens.made.get(), 2);
        assert_eq!(alive_later.get(), 1);
        assert_eq!(tokens.alive.get(), 0);
        // The record is kept under both walked paths: the second crossing of `CUR` asks
        // nothing.
        assert_eq!(double.count(Q::About, &cur), 1);
        assert_eq!(double.count(Q::Hold, &cur), 1);
        assert_eq!(double.count(Q::About, &upper), 1);
        assert_eq!(double.count(Q::Hold, &upper), 1);
        // No question of the folder rule: the folder is asked as a part of the path alone.
        assert_eq!(double.count(Q::About, &t.c), 1);
    }

    /// The built world of case 44: the folder `/w/d` with the links `one` (the number 101,
    /// the text `t`) and `two` (the number 102, the text `u`), and a file `f` behind each
    /// text. A part adds what the questions about the two entries answer.
    fn two_names() -> World {
        World::default()
            .says("/w", &[a_folder(1)])
            .says("/w/d", &[a_folder(10)])
            .says("/w/d/t", &[a_folder(11)])
            .says("/w/d/t/.", &[a_folder(11)])
            .says("/w/d/u", &[a_folder(12)])
            .says("/w/d/t/f", &[a_file(21)])
            .says("/w/d/u/f", &[a_file(22)])
            .holds("/w/d/one", &[holds_link(101, "t")])
            .holds("/w/d/two", &[holds_link(102, "u")])
    }

    /// The path of case 44 that comes to `one` first and then to `two`.
    const BOTH: &str = "/w/d/one/../two/f";

    fn walked_to(double: &mut Double, path: &str) -> (String, usize) {
        let walked = walk_with(double, path).unwrap();
        (walked.path().to_str().unwrap().to_owned(), walked.links())
    }

    // Case 44 (L4, L5, H3, D5): the folder rule, one part for each branch.
    #[test]
    fn case_44_the_folder_rule_compares_a_new_link_with_the_kept_links_of_its_folder() {
        use io::ErrorKind::{NotFound, PermissionDenied};

        // (a) The folder of the second entry is another folder than the folder of the
        // record: a new record, and the walked path of the record is not asked.
        let mut double = World::default()
            .says("/w", &[a_folder(1)])
            .says("/w/e", &[a_folder(20)])
            .says("/w/e/one", &[a_link(101)])
            .holds("/w/e/one", &[holds_link(101, "/w/d")])
            .says("/w/d", &[a_folder(10)])
            .says("/w/d/two", &[a_link(102)])
            .holds("/w/d/two", &[holds_link(102, "u")])
            .says("/w/d/u", &[a_folder(12)])
            .says("/w/d/u/f", &[a_file(22)])
            .double();
        assert_eq!(
            walked_to(&mut double, "/w/e/one/two/f"),
            ("/w/d/u/f".to_owned(), 2)
        );
        assert_eq!(double.count(Q::About, "/w/e/one"), 1);
        // Each folder once as a part of the path and once for the rule.
        assert_eq!(double.count(Q::About, "/w/d"), 2);
        assert_eq!(double.count(Q::About, "/w/e"), 2);
        assert_eq!(double.count(Q::About, "/w/d/two"), 1);

        // (b) One folder; the walked path of the record names the link of the new hold, and
        // the second entry, asked once more, still names it: the record is the answer, with
        // its text, and the new hold is released.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(102)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        let alive = Rc::new(Cell::new(usize::MAX));
        let (seen_alive, counted) = (Rc::clone(&alive), Rc::clone(&double.tokens));
        double.after = Box::new(move |q, path, n| {
            if q == Q::About && path == b"/w/d/t" && n == 2 {
                seen_alive.set(counted.alive.get());
            }
        });
        assert_eq!(walked_to(&mut double, BOTH), ("/w/d/t/f".to_owned(), 2));
        assert_eq!(double.tokens.made.get(), 2);
        assert_eq!(alive.get(), 1);
        // The folder: once as a part, once as the folder of the entry, once as the folder of
        // the record. One question about each entry beyond the one of the walk.
        assert_eq!(double.count(Q::About, "/w/d"), 3);
        assert_eq!(double.count(Q::About, "/w/d/one"), 2);
        assert_eq!(double.count(Q::About, "/w/d/two"), 2);

        // (c) One folder, and the walked path of the record names the link of the record:
        // two entries, a new record.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_eq!(walked_to(&mut double, BOTH), ("/w/d/u/f".to_owned(), 2));
        assert_eq!(double.count(Q::About, "/w/d"), 3);
        assert_eq!(double.count(Q::About, "/w/d/one"), 2);
        assert_eq!(double.count(Q::About, "/w/d/two"), 1);

        // (d) It names a third link, and the second entry still names the new hold: two
        // entries, a new record.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(103)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_eq!(walked_to(&mut double, BOTH), ("/w/d/u/f".to_owned(), 2));
        assert_eq!(double.count(Q::About, "/w/d/one"), 2);
        assert_eq!(double.count(Q::About, "/w/d/two"), 2);
        // The same when the question about the walked path of the record fails.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), Said::Fails(NotFound)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_eq!(walked_to(&mut double, BOTH), ("/w/d/u/f".to_owned(), 2));

        // (e) As (d), but the second entry names something else: out of date, and the call
        // makes its second attempt.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(103)])
            .says("/w/d/two", &[a_link(102), a_link(104)])
            .double();
        assert_changed(walk_with(&mut double, BOTH), BOTH);
        assert_eq!(double.count(Q::About, "/w"), 2);

        // (f) One folder and one name, under two walked paths: the record is the answer,
        // and nothing is asked about it.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101)])
            .says("/w/d/.", &[a_folder(10)])
            .says("/w/D", &[a_folder(10)])
            .says("/w/D/one", &[a_link(105)])
            .holds("/w/D/one", &[holds_link(105, "u")])
            .says("/w/D/t", &[a_folder(11)])
            .says("/w/D/t/f", &[a_file(21)])
            .double();
        assert_eq!(
            walked_to(&mut double, "/w/d/one/../../D/one/f"),
            ("/w/D/t/f".to_owned(), 2)
        );
        assert_eq!(double.count(Q::About, "/w/d/one"), 1);
        assert_eq!(double.count(Q::About, "/w/D/one"), 1);
        assert_eq!(double.count(Q::About, "/w/D"), 2);
        assert_eq!(double.count(Q::About, "/w/d"), 2);

        // (g) No record is held: no question about any folder.
        let mut double = two_names().says("/w/d/two", &[a_link(102)]).double();
        assert_eq!(
            walked_to(&mut double, "/w/d/two/f"),
            ("/w/d/u/f".to_owned(), 1)
        );
        assert_eq!(double.count(Q::About, "/w/d"), 1);
        assert_eq!(double.count(Q::About, "/w/d/two"), 1);

        // (h) As (b), but the answer for the walked path of the record has the link count
        // 2: a link with a second name is not taken for one entry under two names.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link_with_names(102, 2)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_changed(walk_with(&mut double, BOTH), BOTH);
        assert_eq!(double.count(Q::About, "/w"), 2);
        // The entry was not asked once more: one question about it in each attempt.
        assert_eq!(double.count(Q::About, "/w/d/two"), 2);
        // And once more with the link count 2 in the answer of the new hold about itself and
        // 1 in the other.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(102)])
            .says("/w/d/two", &[a_link(102)])
            .holds(
                "/w/d/two",
                &[Plan::Link {
                    id: 102,
                    owner: ME,
                    names: 2,
                    text: b"u".to_vec(),
                    no_follow: false,
                }],
            )
            .double();
        assert_changed(walk_with(&mut double, BOTH), BOTH);
        assert_eq!(double.count(Q::About, "/w"), 2);
        assert_eq!(double.count(Q::About, "/w/d/two"), 2);

        // (i) As (b), but the second entry, asked once more, names something else: the link
        // has left the entry.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(102)])
            .says("/w/d/two", &[a_link(102), a_link(104)])
            .double();
        assert_changed(walk_with(&mut double, BOTH), BOTH);
        assert_eq!(double.count(Q::About, "/w"), 2);
        // And once more with that question failing.
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101), a_link(102)])
            .says("/w/d/two", &[a_link(102), Said::Fails(NotFound)])
            .double();
        assert_changed(walk_with(&mut double, BOTH), BOTH);
        assert_eq!(double.count(Q::About, "/w"), 2);

        // (j) The question about the folder of the second entry fails: the error, after one
        // attempt.
        let mut double = two_names()
            .says("/w/d", &[a_folder(10), Said::Fails(PermissionDenied)])
            .says("/w/d/one", &[a_link(101)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_io(walk_with(&mut double, BOTH), BOTH, PermissionDenied);
        assert_eq!(double.count(Q::About, "/w"), 1);
        assert_eq!(double.count(Q::About, "/w/d"), 2);
        // And once more with the question about the folder of the record failing so.
        let mut double = two_names()
            .says(
                "/w/d",
                &[a_folder(10), a_folder(10), Said::Fails(PermissionDenied)],
            )
            .says("/w/d/one", &[a_link(101)])
            .says("/w/d/two", &[a_link(102)])
            .double();
        assert_io(walk_with(&mut double, BOTH), BOTH, PermissionDenied);
        assert_eq!(double.count(Q::About, "/w"), 1);
        assert_eq!(double.count(Q::About, "/w/d"), 3);
    }

    // The folder of a record is asked once in an attempt, however many links are compared
    // with it (L4).
    #[test]
    fn the_folder_of_a_record_is_asked_once_in_an_attempt() {
        let mut double = two_names()
            .says("/w/d/one", &[a_link(101)])
            .says("/w/d/two", &[a_link(102)])
            .says("/w/d/u/.", &[a_folder(12)])
            .says("/w/d/three", &[a_link(106)])
            .holds("/w/d/three", &[holds_link(106, "t")])
            .double();
        assert_eq!(
            walked_to(&mut double, "/w/d/one/../two/../three/f"),
            ("/w/d/t/f".to_owned(), 3)
        );
        // As a part once; for `two`: the folder of the entry and the folder of `one`; for
        // `three`: the folder of the entry alone, because the folders of both records are
        // known by then.
        assert_eq!(double.count(Q::About, "/w/d"), 4);
        // `three` was compared with both records.
        assert_eq!(double.count(Q::About, "/w/d/one"), 3);
        assert_eq!(double.count(Q::About, "/w/d/two"), 2);
    }

    // Case 45 (L2, A4, H5): a link on a mount with `nosymfollow` is refused.
    #[test]
    fn case_45_a_link_on_a_mount_with_nosymfollow_is_refused_and_nothing_is_followed() {
        let flagged = |id: u64| Plan::Link {
            id,
            owner: ME,
            names: 1,
            text: b"t".to_vec(),
            no_follow: true,
        };
        let world = || {
            World::default()
                .says("/w", &[a_folder(1)])
                .says("/w/cur", &[a_link(101)])
                .holds("/w/cur", &[flagged(101)])
        };
        let asked = vec![
            (Q::About, b"/w".to_vec()),
            (Q::About, b"/w/cur".to_vec()),
            (Q::Hold, b"/w/cur".to_vec()),
        ];

        let mut double = world().double();
        match open_with(&mut double, "/w/cur/f") {
            Err(WalkError::NoFollowMount { path, link }) => {
                assert_eq!(path, "/w/cur/f");
                assert_eq!(link, Path::new("/w/cur"));
            }
            other => panic!("{other:?}"),
        }
        // No later part is asked, nothing is opened, and there is one attempt.
        assert_eq!(double.asked, asked);

        let mut double = world().double();
        match walk_with(&mut double, "/w/cur/f") {
            Err(WalkError::NoFollowMount { path, link }) => {
                assert_eq!(path, "/w/cur/f");
                assert_eq!(link, Path::new("/w/cur"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(double.asked, asked);

        // The link is first reached through a hold without the flag, and a second time
        // under another walked path through a hold with the flag and the same number: the
        // flag is judged before the record is looked up.
        let mut double = World::default()
            .says("/w", &[a_folder(1)])
            .says("/w/cur", &[a_link(101)])
            .holds("/w/cur", &[holds_link(101, "t")])
            .says("/w/t", &[a_folder(11)])
            .says("/w/t/.", &[a_folder(11)])
            .says("/w/.", &[a_folder(1)])
            .says("/v", &[a_folder(30)])
            .says("/v/cur", &[a_link(101)])
            .holds("/v/cur", &[flagged(101)])
            .double();
        let path = "/w/cur/../../v/cur/f";
        match walk_with(&mut double, path) {
            Err(WalkError::NoFollowMount { path: given, link }) => {
                assert_eq!(given, path);
                assert_eq!(link, Path::new("/v/cur"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(double.count(Q::About, "/w"), 1);
    }

    // Case 46 (L6, H4): the rule of the sticky folder.
    #[test]
    fn case_46_a_link_at_the_last_part_of_a_sticky_folder_is_judged_by_the_owner_of_its_handle() {
        // (a) The function of four values: not followed in exactly one combination.
        let (me, folder_owner, third) = (501, 0, 777);
        for mode in [0o041_777, 0o041_775, 0o040_777, 0o040_755] {
            for link_owner in [me, folder_owner, third] {
                let refused = mode == 0o041_777 && link_owner == third;
                assert_eq!(
                    followed(mode, folder_owner, link_owner, me),
                    !refused,
                    "the mode {mode:o}, a link of {link_owner}"
                );
            }
        }
        // A folder of the user of the process, and a link of a third user.
        assert!(!followed(0o041_777, me, third, me));
        assert!(followed(0o041_777, me, me, me));
        assert!(shared(0o041_777) && !shared(0o041_775) && !shared(0o040_777));

        // (b) The function of the parts still to go.
        let name = Part::Name(b"x".to_vec());
        assert!(at_last_part(&VecDeque::new()));
        assert!(at_last_part(&VecDeque::from([Part::Mark, Part::Mark])));
        assert!(!at_last_part(&VecDeque::from([name.clone()])));
        assert!(!at_last_part(&VecDeque::from([Part::Mark, name])));
        assert!(!at_last_part(&VecDeque::from([Part::Up])));

        // (c) A real folder of the mode 1777 with links of the user of the process, and a
        // double whose holds say that the links belong to another user.
        let t = tree();
        t.file("real/f", b"own");
        t.dir("pub");
        fs::set_permissions(t.at("pub"), fs::Permissions::from_mode(0o1777)).unwrap();
        t.link("pub/l", "../real/f");
        t.link("pub/d", "../real");
        let other = crate::current_uid().wrapping_add(4242);
        let foreign = move || {
            let mut double = Double::counting();
            let tokens = Rc::clone(&double.tokens);
            double.hold = Box::new(move |path, _| {
                Some(Ok(match System.hold(as_path(path)) {
                    Ok(Held::Link(seen)) => Held::Link(Seen {
                        handle: Token::new(&tokens, Some(seen.handle)),
                        id: seen.id,
                        owner: other,
                        names: seen.names,
                        text: seen.text,
                        no_follow: seen.no_follow,
                        changed: seen.changed,
                    }),
                    other => panic!("the hold of the link is {other:?}"),
                }))
            });
            double
        };

        // A walk that ends in the link.
        for path in [t.at("pub/l"), t.at("pub/l/"), t.at("pub/d/.")] {
            let link_path = path.trim_end_matches(['/', '.']).to_owned();
            let mut double = foreign();
            match walk_with(&mut double, &path) {
                Err(WalkError::ForeignLink {
                    path: given,
                    link,
                    owner,
                }) => {
                    assert_eq!(given, path);
                    assert_eq!(link, Path::new(&link_path));
                    assert_eq!(owner, other);
                }
                other => panic!("{path}: {other:?}"),
            }
            // The folder is asked once for the rule, beyond the question of the walk; the
            // link is not asked again after its hold; and there is one attempt.
            assert_eq!(double.count(Q::About, t.at("pub")), 2, "{path}");
            assert_eq!(double.count(Q::About, &link_path), 1, "{path}");
            assert_eq!(double.count(Q::Hold, &link_path), 1, "{path}");
            assert_eq!(double.users, 1, "{path}");
            assert_eq!(t.attempts(&double), 1, "{path}");
        }
        let mut double = foreign();
        assert!(matches!(
            open_with(&mut double, &t.at("pub/l")),
            Err(WalkError::ForeignLink { .. })
        ));
        assert_eq!(double.total(Q::Open), 0);

        // The link above a file is followed whoever owns it, and nothing is asked for the
        // rule.
        let mut double = foreign();
        assert_eq!(bytes_of(open_with(&mut double, &t.at("pub/d/f"))), b"own");
        assert_eq!(double.count(Q::About, t.at("pub")), 1);
        assert_eq!(double.users, 0);

        // With the owner that the system gives, the link of the user is followed.
        let mut double = Double::counting();
        assert_eq!(bytes_of(open_with(&mut double, &t.at("pub/l"))), b"own");
        assert_eq!(double.users, 1);

        // (d) A link of the owner of the folder, who is not the user of the process, is
        // followed; a link of a third user in the same folder is not.
        let sticky = Said::Is(About {
            owner: 2000,
            ..built(Kind::Other(EntryKind::Folder), 0o041_777, 40)
        });
        let world = |link_owner: u32| {
            World::default()
                .says("/w", &[a_folder(1)])
                .says("/w/pub", std::slice::from_ref(&sticky))
                .says("/w/pub/l", &[a_link(101)])
                .holds(
                    "/w/pub/l",
                    &[Plan::Link {
                        id: 101,
                        owner: link_owner,
                        names: 1,
                        text: b"x".to_vec(),
                        no_follow: false,
                    }],
                )
                .says("/w/pub/x", &[a_file(41)])
                .double()
        };
        let mut double = world(2000);
        assert_eq!(
            walked_to(&mut double, "/w/pub/l"),
            ("/w/pub/x".to_owned(), 1)
        );
        assert_eq!(double.users, 1);
        let mut double = world(3000);
        match walk_with(&mut double, "/w/pub/l") {
            Err(WalkError::ForeignLink { link, owner, .. }) => {
                assert_eq!(link, Path::new("/w/pub/l"));
                assert_eq!(owner, 3000);
            }
            other => panic!("{other:?}"),
        }
        // A link of the user of the process, in the folder of another.
        let mut double = world(ME);
        assert_eq!(
            walked_to(&mut double, "/w/pub/l"),
            ("/w/pub/x".to_owned(), 1)
        );
    }

    // Case 47 (L1, L8, A3, H7): the ends of a hold, for an entry of which the walk was told
    // that it is a symbolic link.
    #[test]
    fn case_47_the_ends_of_a_hold_that_gives_no_link() {
        use io::ErrorKind::{NotFound, Other, PermissionDenied};

        const PATH: &str = "/w/l";
        let world = |about: &[Said], hold: Plan| {
            World::default()
                .says("/w", &[a_folder(1)])
                .says(PATH, about)
                .holds(PATH, &[hold])
                .double()
        };
        let a_socket = Said::Is(built(Kind::Other(EntryKind::Socket), 0o140_755, 9));

        // (a) The open fails with `PermissionDenied`, and the entry is a link.
        let mut double = world(&[a_link(101)], Plan::NotOpened(PermissionDenied));
        match open_with(&mut double, PATH) {
            Err(WalkError::UnreadableLink { path, link }) => {
                assert_eq!(path, PATH);
                assert_eq!(link, Path::new(PATH));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(double.count(Q::About, "/w"), 1);
        assert_eq!(double.count(Q::About, PATH), 2);

        // (b) The same, and the entry is a regular file: out of date, a second attempt.
        let mut double = world(&[a_link(101), a_file(9)], Plan::NotOpened(PermissionDenied));
        assert_changed(walk_with(&mut double, PATH), PATH);
        assert_eq!(double.count(Q::About, "/w"), 2);

        // (c) The same, and the question about the entry fails: the error of the open.
        let mut double = world(
            &[a_link(101), Said::Fails(NotFound)],
            Plan::NotOpened(PermissionDenied),
        );
        assert_io(walk_with(&mut double, PATH), PATH, PermissionDenied);
        assert_eq!(double.count(Q::About, "/w"), 1);

        // (d) The open fails with an error of another kind, and the entry is a link.
        let mut double = world(&[a_link(101)], Plan::NotOpened(Other));
        assert_io(walk_with(&mut double, PATH), PATH, Other);
        assert_eq!(double.count(Q::About, "/w"), 1);

        // (e) As (d), and the entry is a socket: out of date.
        let mut double = world(&[a_link(101), a_socket], Plan::NotOpened(Other));
        assert_changed(walk_with(&mut double, PATH), PATH);
        assert_eq!(double.count(Q::About, "/w"), 2);

        // (f) The hold says "no link": out of date.
        let mut double = world(&[a_link(101)], Plan::NotALink);
        assert_changed(walk_with(&mut double, PATH), PATH);
        assert_eq!(double.count(Q::About, "/w"), 2);
        assert_eq!(double.count(Q::Hold, PATH), 2);

        // (g) A question to the handle fails: that error, and not `UnreadableLink`; the
        // entry is not asked.
        let mut double = world(&[a_link(101)], Plan::Fails(PermissionDenied));
        assert_io(walk_with(&mut double, PATH), PATH, PermissionDenied);
        assert_eq!(double.count(Q::About, PATH), 1);
        assert_eq!(double.count(Q::About, "/w"), 1);

        // Beyond the row: a hold that gives nothing every time is made sixteen times in each
        // attempt, and the entry is not asked again.
        let mut double = world(&[a_link(101)], Plan::Nothing);
        assert_changed(walk_with(&mut double, PATH), PATH);
        assert_eq!(double.count(Q::Hold, PATH), 2 * MAX_ASKS);
        assert_eq!(double.count(Q::About, PATH), 2);
    }

    // Case 48(L1, A3, H7): another entry takes the name between the question and the hold.
    #[test]
    fn case_48_a_file_that_takes_the_name_of_a_link_before_the_hold_is_read_by_the_second_attempt()
    {
        let t = tree();
        t.file("x", b"behind the link");
        t.link("p", "x");
        let p = t.at("p");
        let moved = p.clone();
        let mut double = Double::hooked(move |q, path, n| {
            if q == Q::About && path == moved.as_bytes() && n == 1 {
                put_file(&moved, b"regular");
            }
        });
        assert_eq!(bytes_of(open_with(&mut double, &p)), b"regular");
        // The first attempt is out of date at the hold, whose handle says of itself that
        // it is no link; the second finds no link and holds nothing.
        assert_eq!(double.count(Q::Hold, &p), 1);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.tokens.made.get(), 0);
    }

    // Case 49 (A1 to A3, A5, N5): a link that takes the name between the walk and the look.
    #[test]
    fn case_49_a_link_at_the_look_is_out_of_date() {
        // (a) Once: the file behind the link, from the second attempt.
        for opens in [true, false] {
            let t = tree();
            t.file("p", b"plain");
            t.file("q", b"behind");
            let p = t.at("p");
            let moved = p.clone();
            let mut double = Double::hooked(move |q, path, n| {
                if q == Q::About && path == moved.as_bytes() && n == 1 {
                    put(&moved, "q");
                }
            });
            if opens {
                assert_eq!(bytes_of(open_with(&mut double, &p)), b"behind");
            } else {
                let walked = walk_with(&mut double, &p).unwrap();
                assert_eq!(walked.path(), Path::new(&t.at("q")));
                assert_eq!(walked.links(), 1);
                assert!(walked.is_file());
            }
            assert_eq!(t.attempts(&double), 2);
        }

        // (b) In both attempts, with the file put back before each attempt: `Changed`.
        for opens in [true, false] {
            let t = tree();
            t.file("p", b"plain");
            t.file("q", b"behind");
            let p = t.at("p");
            let moved = p.clone();
            let mut double = Double::hooked(move |q, path, n| {
                if q != Q::About || path != moved.as_bytes() {
                    return;
                }
                if n % 2 == 1 {
                    // After the last question of a walk: the look will find a link.
                    put(&moved, "q");
                } else {
                    // After the look: the file is back before the next attempt.
                    put_file(&moved, b"plain");
                }
            });
            if opens {
                assert_changed(open_with(&mut double, &p), &p);
            } else {
                assert_changed(walk_with(&mut double, &p), &p);
            }
            // Exactly two attempts, each with one question of the walk and one look.
            assert_eq!(t.attempts(&double), 2);
            assert_eq!(double.count(Q::About, &p), 4);
            assert_eq!(double.total(Q::Open), 0);
            assert_eq!(double.total(Q::Hold), 0);
        }
    }

    // Case 50 (A3, H6): an old target that is gone is walked again, once.
    #[test]
    fn case_50_not_found_behind_a_link_gives_a_second_attempt() {
        // (a) The layout of acceptance case 27, and its move after the question for the
        // last part of the first attempt.
        let t = tree();
        t.file("k/r1/f", b"r1");
        t.file("park/r2/f", b"r2");
        t.link("k/cur", "r1");
        let last = t.at("k/r1/f");
        let (park_r2, k_r2, cur, k_r1, park_r1) = (
            t.at("park/r2"),
            t.at("k/r2"),
            t.at("k/cur"),
            t.at("k/r1"),
            t.at("park/r1"),
        );
        let mut double = Double::hooked(move |q, path, n| {
            if q == Q::About && path == last.as_bytes() && n == 1 {
                fs::rename(&park_r2, &k_r2).unwrap();
                put(&cur, "r2");
                fs::rename(&k_r1, &park_r1).unwrap();
            }
        });
        assert_eq!(bytes_of(open_with(&mut double, &t.at("k/cur/f"))), b"r2");
        assert_eq!(t.attempts(&double), 2);

        // (b) Without a move: one attempt where no link was on the way, two where one was.
        let t = tree();
        t.file("k/r1/f", b"r1");
        t.link("k/cur", "r1");
        let mut double = Double::counting();
        let path = t.at("k/r1/missing");
        assert_io(
            open_with(&mut double, &path),
            &path,
            io::ErrorKind::NotFound,
        );
        assert_eq!(t.attempts(&double), 1);
        let mut double = Double::counting();
        let path = t.at("k/cur/missing");
        assert_io(
            open_with(&mut double, &path),
            &path,
            io::ErrorKind::NotFound,
        );
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.count(Q::Hold, t.at("k/cur")), 2);
    }

    /// A chain of links in the folder: `l1` leads to `l2`, and so on, and the last to
    /// `real`.
    fn chain(t: &Tree, links: usize) {
        t.file("real", b"end");
        for number in 1..links {
            t.link(&format!("l{number}"), &format!("l{}", number + 1));
        }
        t.link(&format!("l{links}"), "real");
    }

    // Case 51 (L7, L9, N2, A3): the bound of 40 links, and a text that is empty.
    #[test]
    fn case_51_forty_links_are_read_and_the_walk_ends_when_the_count_passes_forty() {
        // (a) Forty links.
        let t = tree();
        chain(&t, 40);
        let mut double = Double::counting();
        let result = walk(&mut double, t.at("l1").as_bytes());
        assert_eq!(walked_bytes(&result), (t.at("real").as_bytes(), 40));
        assert_eq!(double.total(Q::Hold), 40);

        // (b) One link more: the walk ends when the count passes 40.
        let t = tree();
        chain(&t, 41);
        let mut double = Double::counting();
        match walk(&mut double, t.at("l1").as_bytes()) {
            Err(Stopped {
                halt: Halt::TooManyLinks,
                links: 41,
            }) => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(double.total(Q::Hold), 41);
        assert_eq!(double.count(Q::About, t.at("real")), 0);
        let path = t.at("l1");
        match open_with(&mut Double::counting(), &path) {
            Err(WalkError::TooManyLinks { path: given }) => assert_eq!(given, path),
            other => panic!("{other:?}"),
        }
        // A circle ends at the bound too.
        let t = tree();
        t.link("a", "b");
        t.link("b", "a");
        let mut double = Double::counting();
        assert!(matches!(
            walk_with(&mut double, &t.at("a/x")),
            Err(WalkError::TooManyLinks { .. })
        ));
        assert_eq!(double.total(Q::Hold), 2);
        assert_eq!(t.attempts(&double), 1);

        // (d) A link that the walk comes to again counts each time, and is held once.
        let t = tree();
        t.file("k/f", b"in");
        t.link("k/self", ".");
        let mut double = Double::counting();
        let p40 = format!("{}{}/f", t.at("k"), "/self".repeat(40));
        let result = walk(&mut double, p40.as_bytes());
        assert_eq!(walked_bytes(&result), (t.at("k/f").as_bytes(), 40));
        assert_eq!(double.total(Q::Hold), 1);
        let p41 = format!("{}{}/f", t.at("k"), "/self".repeat(41));
        assert!(matches!(
            open_with(&mut Double::counting(), &p41),
            Err(WalkError::TooManyLinks { .. })
        ));

        // (e) A link whose hold gives an empty text leads nowhere.
        let world = || {
            World::default()
                .says("/w", &[a_folder(1)])
                .says("/w/cur", &[a_link(101)])
                .holds("/w/cur", &[holds_link(101, "")])
                .double()
        };
        match walk(&mut world(), b"/w/cur/f") {
            Err(Stopped {
                halt: Halt::Io(error),
                links: 1,
            }) => assert_eq!(error.kind(), io::ErrorKind::NotFound),
            other => panic!("{other:?}"),
        }
        let mut double = world();
        assert_io(
            walk_with(&mut double, "/w/cur/f"),
            "/w/cur/f",
            io::ErrorKind::NotFound,
        );
        assert_eq!(double.count(Q::About, "/w"), 2);
    }

    // Case 52 (A6, N1): the handles of an attempt.
    #[test]
    fn case_52_at_most_41_links_are_held_and_none_after_the_walk() {
        let t = tree();
        chain(&t, 41);
        t.link("nowhere", "missing");
        t.file("d/f", b"f");
        t.link("dir", "d");

        // The tokens that are alive at each question about the path that the look asks.
        let run = |path: String, looked: String| {
            let at_look = Rc::new(Cell::new(usize::MAX));
            let mut double = Double::counting();
            let (seen, counted) = (Rc::clone(&at_look), Rc::clone(&double.tokens));
            double.after = Box::new(move |q, asked, _| {
                if q == Q::About && asked == looked.as_bytes() {
                    seen.set(counted.alive.get());
                }
            });
            let result = open_with(&mut double, &path);
            // When the call has returned, every token was dropped.
            assert_eq!(double.tokens.alive.get(), 0, "{path}");
            (result, double.tokens.most.get(), at_look.get())
        };

        // Forty links: `l2` to `l41`.
        let (result, most, at_look) = run(t.at("l2"), t.at("real"));
        assert_eq!(bytes_of(result), b"end");
        assert_eq!((most, at_look), (40, 0));

        // Forty-one: the handle that is being asked is the forty-first.
        let (result, most, _) = run(t.at("l1"), t.at("real"));
        assert!(matches!(result, Err(WalkError::TooManyLinks { .. })));
        assert_eq!(most, 41);

        // A link to nothing: both attempts end with an error, and nothing stays open.
        let (result, most, _) = run(t.at("nowhere"), t.at("missing"));
        assert!(matches!(result, Err(WalkError::Io { .. })));
        assert_eq!(most, 1);

        // A link above a file.
        let (result, most, at_look) = run(t.at("dir/f"), t.at("d/f"));
        assert_eq!(bytes_of(result), b"f");
        assert_eq!((most, at_look), (1, 0));
    }

    // Case 55 (P1 to P3, W5): what `walk_path` asks and gives.
    #[test]
    fn case_55_walk_path_asks_about_entries_and_holds_links_and_opens_nothing() {
        let t = tree();
        t.file("d/f", b"f");
        t.file("d/sub/g", b"g");
        t.link("dir", "d");
        t.link("nowhere", "missing");
        t.link("d/back", "../dir/sub/g");
        t.link("two", "dir/back");

        let check = |double: &Double| {
            assert_eq!(double.total(Q::Open), 0);
            for (q, path) in &double.asked {
                if *q == Q::Hold {
                    // Nothing is held but links.
                    assert!(
                        fs::symlink_metadata(as_path(path))
                            .unwrap()
                            .file_type()
                            .is_symlink()
                    );
                }
            }
        };

        let mut double = Double::counting();
        let walked = walk_with(&mut double, &t.at("dir")).unwrap();
        assert_eq!(walked.path(), Path::new(&t.at("d")));
        assert_eq!(walked.kind(), Some(EntryKind::Folder));
        assert!(walked.is_folder() && !walked.is_file());
        assert_eq!(walked.links(), 1);
        assert_eq!(walked.owner(), crate::current_uid());
        assert_eq!(
            walked.mode(),
            fs::metadata(t.at("d")).unwrap().mode() & 0o7777
        );
        // The look is one question about the walked path, and the last question of the call.
        assert_eq!(
            double.asked.last(),
            Some(&(Q::About, t.at("d").into_bytes()))
        );
        assert_eq!(double.count(Q::About, t.at("d")), 2);
        check(&double);

        let mut double = Double::counting();
        let walked = walk_with(&mut double, &t.at("two")).unwrap();
        assert_eq!(walked.path(), Path::new(&t.at("d/sub/g")));
        assert_eq!(walked.kind(), None);
        assert!(walked.is_file() && !walked.is_folder());
        assert_eq!(walked.links(), 4);
        assert_eq!(walked.clone().into_path(), PathBuf::from(t.at("d/sub/g")));
        // Three links were held; `dir` was used a second time from its record.
        assert_eq!(double.total(Q::Hold), 3);
        assert_eq!(double.count(Q::About, t.at("d/sub/g")), 2);
        check(&double);

        let mut double = Double::counting();
        let path = t.at("nowhere");
        assert_io(
            walk_with(&mut double, &path),
            &path,
            io::ErrorKind::NotFound,
        );
        check(&double);

        // `/` names a folder, and nothing is asked on the way.
        let mut double = Double::counting();
        let root = walk_with(&mut double, "/").unwrap();
        assert_eq!(root.path(), Path::new("/"));
        assert!(root.is_folder());
        assert_eq!(double.asked, [(Q::About, b"/".to_vec())]);
    }

    // The text of a link is bytes: a text that is not UTF-8 is followed byte for byte, and
    // the walked path holds its bytes (D13, P1).
    #[test]
    fn a_link_text_that_is_not_utf_8_is_followed_byte_for_byte() {
        let target: &[u8] = b"/w/t\xFF";
        let mut double = World::default()
            .says("/w", &[a_folder(1)])
            .says("/w/l", &[a_link(101)])
            .holds(
                "/w/l",
                &[Plan::Link {
                    id: 101,
                    owner: ME,
                    names: 1,
                    text: b"t\xFF".to_vec(),
                    no_follow: false,
                }],
            )
            .says(target, &[a_file(9)])
            .double();
        let walked = walk_with(&mut double, "/w/l").unwrap();
        assert_eq!(walked.path().as_os_str().as_bytes(), target);
        assert!(walked.path().to_str().is_none());
        assert_eq!(walked.links(), 1);
    }

    // Case 56 (A5): the messages.
    #[test]
    fn case_56_the_eight_messages_and_the_one_source() {
        use std::error::Error;

        let path = || "/p/q".to_owned();
        let link = || PathBuf::from("/p/l");
        let plain = [
            (
                WalkError::NotAbsolute {
                    path: "p/q".to_owned(),
                },
                "the path p/q does not start with /",
            ),
            (
                WalkError::TooManyLinks { path: path() },
                "more than 40 symbolic links on the path /p/q",
            ),
            (
                WalkError::ForeignLink {
                    path: path(),
                    link: link(),
                    owner: 1002,
                },
                "the symbolic link /p/l on the path /p/q is not followed: it belongs to the user with the id 1002, and every user may write the folder that holds it",
            ),
            (
                WalkError::UnreadableLink {
                    path: path(),
                    link: link(),
                },
                "the symbolic link /p/l on the path /p/q may not be read by the user of the process",
            ),
            (
                WalkError::NoFollowMount {
                    path: path(),
                    link: link(),
                },
                "the symbolic link /p/l on the path /p/q is not followed: it lies on a mount with the option nosymfollow",
            ),
            (
                WalkError::Changed { path: path() },
                "the symbolic links on the path /p/q changed during each of the two attempts to walk it",
            ),
            (
                WalkError::NotRegular {
                    path: path(),
                    kind: EntryKind::NamedPipe,
                },
                "/p/q is a named pipe, not a regular file",
            ),
        ];
        for (error, message) in plain {
            assert_eq!(error.to_string(), message);
            assert!(error.source().is_none(), "{message}");
        }
        let io = WalkError::Io {
            path: path(),
            source: io::Error::from(io::ErrorKind::NotFound),
        };
        assert_eq!(io.to_string(), "cannot walk the path /p/q");
        let source = io.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), io::ErrorKind::NotFound);
    }

    // The paths that are refused before anything is asked (A5, D12).
    #[test]
    fn a_path_that_is_not_absolute_asks_nothing() {
        for path in ["d/f", "", "./d/f"] {
            let mut double = Double::counting();
            match open_with(&mut double, path) {
                Err(WalkError::NotAbsolute { path: given }) => assert_eq!(given, path),
                other => panic!("{other:?}"),
            }
            assert!(matches!(
                walk_with(&mut double, path),
                Err(WalkError::NotAbsolute { .. })
            ));
            assert!(double.asked.is_empty());
        }
    }

    // Case 88 (S5, S6, A2): premise 4, a regular file whose name is replaced.
    #[test]
    fn case_88_premise_4_a_regular_file_whose_name_is_replaced() {
        let _turn = premise::turn();
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("p");
        fs::write(&p, b"x").unwrap();
        let (name, spare) = (p.clone(), dir.path().join("p.next"));
        let mut swapper = Swapper::start(move |made| {
            let bytes: &[u8] = if made % 2 == 0 { b"yy" } else { b"x" };
            fs::write(&spare, bytes)?;
            fs::rename(&spare, &name)
        });

        let (mut regular, mut file_x, mut file_yy) = (0_u64, 0_u64, 0_u64);
        let mut no_question = NoAnswers::default();
        let mut no_open = NoAnswers::default();
        let done = premise::rounds(&mut swapper, 100_000, |_, _| {
            match fs::symlink_metadata(&p) {
                Ok(about) if about.file_type().is_file() => {
                    regular += 1;
                    no_question.answered();
                }
                // No answer is counted and fails nothing, however many came in a row.
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => no_question.none(),
                Ok(about) => {
                    return Err(format!(
                        "premise 4: the question about the entry answered {:?}, which is no regular file",
                        about.file_type()
                    ));
                }
                Err(error) => {
                    return Err(format!(
                        "premise 4: the question about the entry failed with {error:?}"
                    ));
                }
            }
            match open_regular(&p, LastLink::Refuse) {
                Ok(opened) => {
                    no_open.answered();
                    let size = opened.size();
                    let mut bytes = Vec::new();
                    opened
                        .into_file()
                        .read_to_end(&mut bytes)
                        .map_err(|error| {
                            format!("premise 4: the read of the opened file failed with {error:?}")
                        })?;
                    match (size, bytes.as_slice()) {
                        (1, b"x") => file_x += 1,
                        (2, b"yy") => file_yy += 1,
                        _ => {
                            return Err(format!(
                                "premise 4: the open gave a file of the size {size} with the bytes {:?}, which is neither of the two files",
                                String::from_utf8_lossy(&bytes)
                            ));
                        }
                    }
                    Ok(())
                }
                Err(OpenError::Io { source, .. })
                    if source.kind() == io::ErrorKind::InvalidInput =>
                {
                    no_open.none();
                    Ok(())
                }
                Err(other) => Err(format!("premise 4: the open answered {other:?}")),
            }
        });
        // The moves are those that the stop returns: every move that can have met a call is
        // made when the second thread has ended. The count read before stands in only when
        // the stop failed, and that fails the case below.
        let read = swapper.moves();
        let stopped = swapper.stop();
        let moves = *stopped.as_ref().unwrap_or(&read);
        premise::say(&format!(
            "pero-platform: premise 4 (a file whose name is replaced): {} of {ROUNDS} rounds passed; {} calls, {moves} moves; the question: {regular} times a regular file, {} times no answer, at most {} in a row, the runs by their length: {}; the open: {file_x} times the file x, {file_yy} times the file yy, {} times no answer, at most {} in a row, the runs by their length: {}",
            done.passed,
            done.calls,
            no_question.times,
            no_question.most,
            no_question.runs(),
            no_open.times,
            no_open.most,
            no_open.runs()
        ));
        if let Some(failure) = done.failure {
            panic!("{failure}");
        }
        stopped.unwrap();
        // The questions and the opens without an answer are counted together.
        if let Err(unpaid) = premise::paid("premise 4", no_question.times + no_open.times, moves) {
            panic!("{unpaid}");
        }
    }

    /// The layout of acceptance case 20: the link `cur` above the file `f`, and the decoy
    /// `f` beside the link.
    fn with_decoy() -> Tree {
        let t = tree();
        t.file("r1/f", b"r1");
        t.file("f", b"decoy");
        t.link("cur", "r1");
        t
    }

    /// What must hold in every part of case 89: the decoy was not asked about, and `cur`
    /// was never added to the walked path.
    fn never_as_no_link(t: &Tree, double: &Double) {
        let below = format!("{}/", t.at("cur"));
        for (_, path) in &double.asked {
            assert!(
                !path.starts_with(below.as_bytes()),
                "cur was walked as a folder"
            );
            assert_ne!(path.as_slice(), t.at("f").as_bytes(), "the decoy was asked");
        }
    }

    // Case 89 (W6, L1, A2, A3, A5, N2, N5, D18): an answer of the kind `InvalidInput` is no
    // answer, wherever it comes from.
    #[test]
    fn case_89_no_answer_is_asked_again_in_place_and_is_never_no_link() {
        let t = with_decoy();
        let path = t.at("cur/f");
        let (cur, looked) = (t.at("cur"), t.at("r1/f"));

        // What a call asks when everything answers.
        let mut plain = Double::counting();
        assert_eq!(bytes_of(open_with(&mut plain, &path)), b"r1");
        let plain = plain.tally();
        let more = |q: Q, asked: &str, times: usize| {
            let mut tally = plain.clone();
            *tally.get_mut(&(q, asked.as_bytes().to_vec())).unwrap() += times;
            tally
        };

        // The question about an entry (W6): (a) once, (b) 15 times.
        for times in [1, 15] {
            let mut double = Double::counting();
            let entry = cur.clone();
            double.about = Box::new(move |asked, n| {
                (asked == entry.as_bytes() && n <= times).then(|| Err(no_answer()))
            });
            assert_eq!(bytes_of(open_with(&mut double, &path)), b"r1");
            // The question was made once more than it gave no answer, and nothing else was
            // asked a second time.
            assert_eq!(double.tally(), more(Q::About, &cur, times));
            assert_eq!(t.attempts(&double), 1);
            never_as_no_link(&t, &double);
        }
        // (c) 16 times in each attempt.
        let mut double = Double::counting();
        let entry = cur.clone();
        double.about =
            Box::new(move |asked, _| (asked == entry.as_bytes()).then(|| Err(no_answer())));
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.count(Q::About, &cur), 32);
        assert_eq!(double.total(Q::Hold), 0);
        assert_eq!(double.total(Q::Open), 0);
        never_as_no_link(&t, &double);

        // (d) The look gives none once: it is the second question about the walked path.
        let mut double = Double::counting();
        let entry = looked.clone();
        double.about = Box::new(move |asked, n| {
            (asked == entry.as_bytes() && n == 2).then(|| Err(no_answer()))
        });
        assert_eq!(bytes_of(open_with(&mut double, &path)), b"r1");
        assert_eq!(double.tally(), more(Q::About, &looked, 1));
        never_as_no_link(&t, &double);
        // And the question for a folder mark gives none once.
        let mut double = Double::counting();
        let mark = t.at("r1/.");
        let entry = mark.clone();
        double.about = Box::new(move |asked, n| {
            (asked == entry.as_bytes() && n == 1).then(|| Err(no_answer()))
        });
        let marked = t.at("cur/");
        let walked = walk_with(&mut double, &marked).unwrap();
        assert_eq!(walked.path(), Path::new(&t.at("r1")));
        assert!(walked.is_folder());
        assert_eq!(walked.links(), 1);
        assert_eq!(double.count(Q::About, &mark), 2);
        assert_eq!(t.attempts(&double), 1);
        never_as_no_link(&t, &double);

        // (e) The look gives none 16 times in each attempt: the question of the walk about
        // the same path answers, the 16 looks behind it do not.
        let mut double = Double::counting();
        let entry = looked.clone();
        double.about = Box::new(move |asked, n| {
            (asked == entry.as_bytes() && n % 17 != 1).then(|| Err(no_answer()))
        });
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.count(Q::About, &looked), 2 + 32);
        assert_eq!(double.total(Q::Open), 0);
        never_as_no_link(&t, &double);

        // The hold (L1): (f) once, whichever of its four calls gave no answer; (g) 15 times.
        for which in [
            sys::NoAnswer::Open,
            sys::NoAnswer::Itself,
            sys::NoAnswer::Text,
            sys::NoAnswer::Flags,
        ] {
            assert!(matches!(held(sys::Hold::Nothing(which)), Held::Nothing));
        }
        for times in [1, 15] {
            let mut double = Double::counting();
            let entry = cur.clone();
            double.hold = Box::new(move |asked, n| {
                (asked == entry.as_bytes() && n <= times).then(|| Ok(Held::Nothing))
            });
            assert_eq!(bytes_of(open_with(&mut double, &path)), b"r1");
            // The question of the walk about `cur` was asked once.
            assert_eq!(double.tally(), more(Q::Hold, &cur, times));
            assert_eq!(double.count(Q::About, &cur), 1);
            never_as_no_link(&t, &double);
        }
        // (h) 16 times in each attempt.
        let mut double = Double::counting();
        let entry = cur.clone();
        double.hold =
            Box::new(move |asked, _| (asked == entry.as_bytes()).then(|| Ok(Held::Nothing)));
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.count(Q::Hold, &cur), 32);
        assert_eq!(double.count(Q::About, &cur), 2);
        assert_eq!(double.total(Q::Open), 0);
        never_as_no_link(&t, &double);

        // The open (A2): (i) once, (j) 15 times.
        let no_open = |asked: &[u8]| OpenError::Io {
            path: owned_path(asked.to_vec()),
            source: no_answer(),
        };
        for times in [1, 15] {
            let mut double = Double::counting();
            double.open = Box::new(move |asked, n| (n <= times).then(|| Err(no_open(asked))));
            assert_eq!(bytes_of(open_with(&mut double, &path)), b"r1");
            // The look was asked once: nothing but the open was made again.
            assert_eq!(double.tally(), more(Q::Open, &looked, times));
            never_as_no_link(&t, &double);
        }
        // (k) 16 times in each attempt.
        let mut double = Double::counting();
        double.open = Box::new(move |asked, _| Some(Err(no_open(asked))));
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.count(Q::Open, &looked), 32);
        assert_eq!(double.count(Q::About, &looked), 4);
        never_as_no_link(&t, &double);

        // An open that fails for another reason is the error, at once.
        let mut double = Double::counting();
        double.open = Box::new(|asked, _| {
            Some(Err(OpenError::Io {
                path: owned_path(asked.to_vec()),
                source: io::Error::from(io::ErrorKind::PermissionDenied),
            }))
        });
        assert_io(
            open_with(&mut double, &path),
            &path,
            io::ErrorKind::PermissionDenied,
        );
        assert_eq!(double.total(Q::Open), 1);
        // A link under the name at the open is out of date, and another kind is named.
        let mut double = Double::counting();
        double.open = Box::new(|asked, _| {
            Some(Err(OpenError::NotRegular {
                path: owned_path(asked.to_vec()),
                kind: EntryKind::Link,
            }))
        });
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(double.total(Q::Open), 2);
        let mut double = Double::counting();
        double.open = Box::new(|asked, _| {
            Some(Err(OpenError::NotRegular {
                path: owned_path(asked.to_vec()),
                kind: EntryKind::NamedPipe,
            }))
        });
        assert!(matches!(
            open_with(&mut double, &path),
            Err(WalkError::NotRegular {
                kind: EntryKind::NamedPipe,
                ..
            })
        ));
        assert_eq!(double.total(Q::Open), 1);

        // (l) A path with a NUL byte: the error that `std` gives for it, and nothing is
        // asked.
        for path in [
            format!("{}/d\0/f", t.c),
            format!("{}/missing/a\0b", t.c),
            "/\0".to_owned(),
        ] {
            let mut double = Double::hooked(|q, asked, _| {
                panic!("asked {q:?} of {}", String::from_utf8_lossy(asked))
            });
            assert_io(
                open_with(&mut double, &path),
                &path,
                io::ErrorKind::InvalidInput,
            );
            assert_io(
                walk_with(&mut double, &path),
                &path,
                io::ErrorKind::InvalidInput,
            );
            assert!(double.asked.is_empty());
            assert_eq!(double.users, 0);
        }
    }

    /// A double for a system on which a handle on a link gives no text once the name of the
    /// link went to another link, as macOS 26 answered 20 000 times of 20 000 (premise 3).
    /// The first `times` holds of `link` go as they go there under a swapper: the link is
    /// really opened, the name gets a new link by a rename, with the texts `r2` and `r1` in
    /// turn, and the text of the handle does not come, so the hold gave nothing and its
    /// handle is closed. Every later hold is the hold of the system.
    fn text_lost_after_a_replacement(link: &str, times: usize) -> Double {
        let mut double = Double::counting();
        let link = link.to_owned();
        double.hold = Box::new(move |asked, n| {
            (asked == link.as_bytes() && n <= times).then(|| {
                let opened = System.hold(as_path(asked))?;
                assert!(matches!(opened, Held::Link(_)), "{opened:?}");
                put(&link, if n % 2 == 1 { "r2" } else { "r1" });
                drop(opened);
                Ok(Held::Nothing)
            })
        });
        double
    }

    // D18, L1, H2, S3, N2: a link whose handle never gives its text after the name was
    // replaced. The call answers for the link that the name holds, never for a third file,
    // and it ends.
    #[test]
    fn a_handle_that_gives_no_text_after_its_name_was_replaced_is_never_asked_again() {
        let layout = || {
            let t = with_decoy();
            t.file("r2/f", b"r2");
            t
        };

        // (a) One replacement between the open and the text: the entry is opened again by
        // its name, and the new link answers. (b) Fifteen in a row: the sixteenth hold.
        for times in [1, 15] {
            let t = layout();
            let (path, cur) = (t.at("cur/f"), t.at("cur"));
            let mut double = text_lost_after_a_replacement(&cur, times);
            // The last replacement put `r2` under the name.
            assert_eq!(bytes_of(open_with(&mut double, &path)), b"r2");
            assert_eq!(double.count(Q::Hold, &cur), times + 1);
            // The question of the walk about the entry is not asked again, and one attempt
            // answers.
            assert_eq!(double.count(Q::About, &cur), 1);
            assert_eq!(t.attempts(&double), 1);
            assert_eq!(double.total(Q::Open), 1);
            // Only the hold that gave a text left a handle, and the walk closed it.
            assert_eq!(double.tokens.made.get(), 1);
            assert_eq!(double.tokens.alive.get(), 0);
            never_as_no_link(&t, &double);
        }

        // (c) Every hold loses its text: sixteen holds in each of the two attempts, then
        // `Changed`. Nothing is asked a seventeenth time, nothing is opened, and no hold
        // is left.
        let t = layout();
        let (path, cur) = (t.at("cur/f"), t.at("cur"));
        let mut double = text_lost_after_a_replacement(&cur, usize::MAX);
        assert_changed(open_with(&mut double, &path), &path);
        assert_eq!(double.count(Q::Hold, &cur), 2 * MAX_ASKS);
        assert_eq!(double.count(Q::About, &cur), 2);
        assert_eq!(t.attempts(&double), 2);
        assert_eq!(double.total(Q::Open), 0);
        assert_eq!(double.tokens.made.get(), 0);
        never_as_no_link(&t, &double);
        let mut double = text_lost_after_a_replacement(&cur, usize::MAX);
        assert_changed(walk_with(&mut double, &path), &path);
        assert_eq!(double.count(Q::Hold, &cur), 2 * MAX_ASKS);

        // (d) A link that the path crosses twice, replaced after its one hold. On such a
        // system the kept handle would give no text from then on. The walk does not ask it:
        // the text of the record answers the second crossing, so the call gives the old
        // file, whole, with one hold of the link.
        let t = crossed_twice();
        let (path, cur) = (t.at("cur/s"), t.at("cur"));
        let moved = cur.clone();
        let mut double = Double::hooked(move |q, asked, n| {
            if q == Q::Hold && asked == moved.as_bytes() && n == 1 {
                put(&moved, "r2");
            }
        });
        assert_eq!(bytes_of(open_with(&mut double, &path)), b"r1a");
        assert_eq!(double.count(Q::Hold, &cur), 1);
        assert_eq!(double.count(Q::About, &cur), 1);
        assert_eq!(t.attempts(&double), 1);
    }

    // The two public functions ask the system as the doubles of the cases above do.
    #[test]
    fn the_public_functions_read_through_a_link_and_refuse_what_is_no_file() {
        let t = with_decoy();
        assert_eq!(bytes_of(open_walked(&t.at("cur/f"))), b"r1");
        let walked = walk_path(&t.at("cur")).unwrap();
        assert_eq!(walked.path(), Path::new(&t.at("r1")));
        assert_eq!(walked.links(), 1);
        match open_walked(&t.at("cur")) {
            Err(WalkError::NotRegular { path, kind }) => {
                assert_eq!(path, t.at("cur"));
                assert_eq!(kind, EntryKind::Folder);
            }
            other => panic!("{other:?}"),
        }
    }
}
