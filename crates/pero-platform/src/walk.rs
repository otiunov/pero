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
const MAX_ASKS: usize = 16;

/// The twelve permission bits of a mode.
const PERMISSION_BITS: u32 = 0o7777;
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
/// be [`WalkError::Changed`]. When the old target of a replaced link is removed, the call
/// walks once more and answers for the new target.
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
/// 6. No question, no hold and no open gives no answer sixteen times in a row.
///
/// "No answer" is an error of the kind `InvalidInput` from the system. It is never read as a
/// property of an entry and never ends a call as an [`WalkError::Io`]: the question, the hold
/// or the open is made again at once, at most sixteen times, and then the attempt counts as
/// out of date. So an entry for which a system gives that error when nothing moves is
/// `Changed`.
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
    /// sixteen times in a row. The last cause is the one that need not be a change: an entry
    /// for which a system gives that error when nothing moves is answered so too, and trying
    /// again does not help there.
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
type Id = (u64, u64);

/// What the system calls an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
    /// Anything else, with its name.
    Other(EntryKind),
}

/// The answer of the question about an entry itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct About {
    kind: Kind,
    /// The whole mode, as the system gives it.
    mode: u32,
    owner: u32,
    id: Id,
    /// The link count: above 1 when the entry has a second name.
    names: u64,
}

impl About {
    fn of(metadata: &Metadata) -> About {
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
        }
    }
}

/// What the handle of a hold said about its symbolic link, with the handle. Dropping the
/// handle closes it.
#[derive(Debug)]
struct Seen<H> {
    handle: H,
    id: Id,
    owner: u32,
    names: u64,
    text: Vec<u8>,
    /// Whether the mount of the link has the option `nosymfollow`.
    no_follow: bool,
}

/// What one hold of an entry gave.
#[derive(Debug)]
enum Held<H> {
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
/// part.
trait Ask {
    /// What keeps a link held. Dropping it lets the link go.
    type Handle;

    /// The question about the entry itself: `std::fs::symlink_metadata`.
    fn about(&mut self, path: &Path) -> io::Result<About>;

    /// One hold of the entry: `crate::sys::hold_link`. An `Err` is the error of a question to
    /// an open handle.
    fn hold(&mut self, path: &Path) -> io::Result<Held<Self::Handle>>;

    /// The open of a walked path: `open_regular` with `LastLink::Refuse`.
    fn open(&mut self, path: &Path) -> Result<OpenedFile, OpenError>;

    /// The effective user id of the process.
    fn user(&mut self) -> u32;
}

/// The one implementation that asks the system.
struct System;

impl Ask for System {
    type Handle = std::fs::File;

    fn about(&mut self, path: &Path) -> io::Result<About> {
        std::fs::symlink_metadata(path).map(|metadata| About::of(&metadata))
    }

    fn hold(&mut self, path: &Path) -> io::Result<Held<Self::Handle>> {
        Ok(match sys::hold_link(path)? {
            sys::Hold::Link(link) => Held::Link(Seen {
                handle: link.file,
                id: (link.device, link.number),
                owner: link.owner,
                names: link.names,
                text: link.text,
                no_follow: link.no_follow_mount,
            }),
            sys::Hold::NotALink => Held::NotALink,
            sys::Hold::Nothing(_) => Held::Nothing,
            sys::Hold::NotOpened(error) => Held::NotOpened(error),
        })
    }

    fn open(&mut self, path: &Path) -> Result<OpenedFile, OpenError> {
        open_regular(path, LastLink::Refuse)
    }

    fn user(&mut self) -> u32 {
        crate::current_uid()
    }
}

/// One part of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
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
fn parts(text: &[u8]) -> Vec<Part> {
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
enum Halt {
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
fn open_with<A: Ask>(ask: &mut A, path: &str) -> Result<OpenedFile, WalkError> {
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
fn walk_with<A: Ask>(ask: &mut A, path: &str) -> Result<WalkedPath, WalkError> {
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

fn as_path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

fn owned_path(bytes: Vec<u8>) -> PathBuf {
    PathBuf::from(OsString::from_vec(bytes))
}

/// The walked path with one name added.
fn with_name(walked: &[u8], name: &[u8]) -> Vec<u8> {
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
fn question<A: Ask>(ask: &mut A, path: &[u8]) -> Result<About, Halt> {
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
fn step<A: Ask>(
    ask: &mut A,
    kept: &mut Kept<A::Handle>,
    walked: &mut Vec<u8>,
    rest: &mut VecDeque<Part>,
    links: &mut usize,
    part: Part,
) -> Result<(), Halt> {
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
    let index = match kept.by_path.get(&entry) {
        // The record answers, and the system is not asked.
        Some(index) => *index,
        None => {
            // Whether an entry is a link is asked of the entry itself, and nothing else
            // decides it: no failed question is ever read as "no link".
            if question(ask, &entry)?.kind != Kind::Link {
                *walked = entry;
                return Ok(());
            }
            record(ask, kept, walked, &name, &entry)?
        }
    };
    let Some(link) = kept.records.get(index) else {
        // Every index of `by_path` is one of `records`; an attempt that finds otherwise
        // cannot answer.
        return Err(Halt::OutOfDate);
    };

    if at_last_part(rest) {
        let folder = question(ask, walked)?;
        if shared(folder.mode) && !followed(folder.mode, folder.owner, link.owner, ask.user()) {
            return Err(Halt::Foreign {
                link: entry,
                owner: link.owner,
            });
        }
    }

    *links += 1;
    if *links > MAX_LINKS {
        return Err(Halt::TooManyLinks);
    }
    if link.text.is_empty() {
        return Err(Halt::Io(io::Error::new(
            io::ErrorKind::NotFound,
            "a symbolic link with an empty text leads nowhere",
        )));
    }
    if link.text.starts_with(b"/") {
        walked.clear();
        walked.push(b'/');
    }
    for part in parts(&link.text).into_iter().rev() {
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
/// the name, at most [`MAX_ASKS`] holds; then the attempt is out of date.
fn hold<A: Ask>(ask: &mut A, entry: &[u8]) -> Result<Seen<A::Handle>, Halt> {
    for _ in 0..MAX_ASKS {
        match ask.hold(as_path(entry)) {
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
    let seen = hold(ask, entry)?;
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
fn look<A: Ask>(ask: &mut A, walked: &[u8]) -> Result<(Option<EntryKind>, About), Halt> {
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
