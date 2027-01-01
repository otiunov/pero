//! One attempt to read many paths so that they are answered as they were together at one
//! moment.
//!
//! A scan of a folder and a lookup of a working directory read many paths, and the symbolic
//! links on them can be replaced meanwhile. An attempt keeps one set of records over all its
//! walks: what it read of every link, and for the first links the open handle. At its end it
//! asks every link once more, and only when all of them are still in place do its answers
//! count.
//!
//! The walk itself is the one of `crate::walk`: the parts of a text, the question about an
//! entry, the hold of a link and the step. This module adds the records of an attempt, its
//! states and its end check. It asks the system only through the private trait of the walk.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::open::EntryKind;
use crate::walk::{
    About, Ask, Date, Halt, Held, Id, Kind, Links, Names, PERMISSION_BITS, Part, System, as_path,
    cross, hold, look, owned_path, parts, question, step, with_name,
};

/// The most records of an attempt whose handles stay open.
const MAX_HELD: usize = 40;

/// The mark of the next attempt of the process. It is the one thing that the crate keeps
/// between attempts, and no answer depends on its value.
static NEXT_MARK: AtomicU64 = AtomicU64::new(1);

/// One attempt to read many paths so that they are answered as they were together at one
/// moment.
///
/// A caller that must read a tree behind symbolic links which may be replaced meanwhile makes
/// an attempt, asks all its questions of it ([`walk`](WalkAttempt::walk),
/// [`entry`](WalkAttempt::entry), [`list`](WalkAttempt::list), [`enter`](WalkAttempt::enter))
/// and ends it with [`holds`](WalkAttempt::holds). The attempt reads every symbolic link
/// itself, as [`open_walked`](crate::open_walked) does, keeps what it read of each link for
/// all its walks, and never gives the system a path with a link in it.
///
/// The premise is the one of [`open_walked`](crate::open_walked), for the time of the attempt:
/// a link is replaced by a new link that is renamed over its name, a link that was replaced is
/// not put back under a name on a walked path, and no folder on a walked path is replaced by
/// another entry. Then, when `holds` returns true and the attempt read at most 40 links, every
/// link that it read was under its walked path with the text that the attempt used at the
/// moment the end check began, and every answer of `walk`, `entry` and `enter` is the answer
/// that the same question gets in a tree at rest in which each of these links has that text.
///
/// An answer of an attempt that does not hold must not be used: neither its values nor its
/// errors. An attempt that answered [`AttemptError::OutOfDate`], or whose `holds` is false,
/// gives nothing. It tries nothing again by itself; a caller makes a new attempt from its own
/// texts.
///
/// **A link after the fortieth.** The first 40 links of an attempt are held open until it
/// ends, and a later link is not held: it is known by its file number, its text and its
/// change date. On a Linux kernel before 6.13, on a file system that gives a file number
/// again, that is the number and the text alone for the length of an attempt, so that a link
/// which is replaced there and back within one attempt can pass the end check. One slow
/// replacement of such a link can make more than one attempt out of date. And on a file
/// system whose links have the link count 0 while they are at rest no attempt holds that
/// reads such a link.
///
/// The calls block: they take the time of the file system, about one question for every part
/// of a path, one hold for every link that is new to the attempt, and at the end check one
/// question or one hold for every walked path of a link. A caller that reads a large tree, or
/// a volume that may hang, may move the attempt to a blocking thread: the types are `Send`.
/// An attempt has at most 41 descriptors open for links, 40 that are held and the one that is
/// being asked, and each [`Listing`] that the caller keeps is one more. All of them are closed
/// when `holds` returns or the attempt is dropped, and nothing is kept between attempts.
#[must_use = "the answers of an attempt count only when its `holds` returned true"]
pub struct WalkAttempt {
    inner: Attempt<System>,
}

impl WalkAttempt {
    /// An attempt that keeps at most `bound` walked paths of links. It has asked nothing.
    ///
    /// A link that is reached under two walked paths counts twice. The bound is checked
    /// before a link is opened.
    pub fn new(bound: usize) -> WalkAttempt {
        WalkAttempt {
            inner: Attempt::new(System, bound),
        }
    }

    /// Walks an absolute path from `/` and says what it names.
    ///
    /// A path that does not start with `/` is [`AttemptError::NotAbsolute`], and one with a
    /// NUL byte an [`AttemptError::Io`] of the kind `InvalidInput`; nothing is asked for
    /// either. Every other path is walked part by part as [`walk_path`](crate::walk_path)
    /// walks it, with the records of the attempt: a link that an earlier walk of the attempt
    /// crossed under the same walked path is answered by its record, and nothing is asked
    /// about it again. The path without links that results is asked once what it names.
    ///
    /// The attempt becomes out of date, and answers [`AttemptError::OutOfDate`] from then
    /// on, when it sees a link change under it or the system gives no answer sixteen times
    /// in a row. It becomes full, and answers [`AttemptError::TooManyKept`] from then on,
    /// when it comes to a link under a walked path that is new to it while it keeps as many
    /// as its bound says. Every other error is an answer, and the attempt goes on.
    pub fn walk(&mut self, path: &str) -> Result<(Place, Found), AttemptError> {
        self.inner.walk(path)
    }

    /// Says what the entry `name` of the folder at `place` names.
    ///
    /// The name is one name: an empty one, `.`, `..` and one with a `/` or a NUL byte are
    /// [`AttemptError::NotAName`], and nothing is asked. An entry that is no symbolic link is
    /// answered from one question about it. A symbolic link is walked to its end, with the
    /// count of links going on from the count of the place.
    ///
    /// A place of another attempt is [`AttemptError::OtherAttempt`]. The state of the
    /// attempt is judged first, then the place, then the name.
    pub fn entry(&mut self, place: &Place, name: &OsStr) -> Result<(Place, Found), AttemptError> {
        self.inner.entry(place, name)
    }

    /// Lists the folder at `place`.
    ///
    /// The names are what the system gave for the folder while it was read. The end check
    /// says nothing about a name that came or went in that time: a listing is no part of the
    /// attempt, keeps no record, and may be kept beyond it.
    pub fn list(&mut self, place: &Place) -> Result<Listing, AttemptError> {
        self.inner.list(place).map(|names| Listing { names })
    }

    /// Says whether the folder at `place` may be entered: whether the place names a folder
    /// that the process may search. An error of the system is an [`AttemptError::Io`].
    pub fn enter(&mut self, place: &Place) -> Result<(), AttemptError> {
        self.inner.enter(place)
    }

    /// The end check: whether every link that the attempt read is still the link under its
    /// walked path. It ends the attempt.
    ///
    /// Every walked path under which the attempt keeps a link is asked once, in the order in
    /// which the paths were kept, and the first that does not hold ends the check. A link
    /// that is held holds when its path still gives a symbolic link with its file number. A
    /// link that is not held is held anew, once, and holds when that hold gives its file
    /// number, its text and its change date and the replacement of the link has not begun.
    /// Any other answer, an error and no answer mean that the attempt does not hold, and
    /// nothing is asked a second time. An attempt that is out of date does not hold and asks
    /// nothing; a full one is checked for what it keeps.
    #[must_use = "when the end check is false, nothing that the attempt answered may be used"]
    pub fn holds(mut self) -> bool {
        self.inner.check()
    }
}

/// A place that an attempt reached: a path without a symbolic link, and the count of links on
/// the way to it. Only an attempt makes one, and only the attempt that made it takes it.
///
/// A place is good only for the attempt that gave it, for as long as that attempt is open:
/// every other attempt answers [`AttemptError::OtherAttempt`] for it, also when it walked
/// the same path. Two places are equal when the same attempt gave them and they have the
/// same walked path and the same count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    mark: u64,
    path: PathBuf,
    links: usize,
}

impl Place {
    /// The walked path: it starts with `/`, and no part of it was a symbolic link when the
    /// attempt asked. It has no empty part, no part `.` and no part `..`, and ends with `/`
    /// only when it is `/`. It need not be UTF-8.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The number of link texts that were read or used again on the way from `/`.
    pub fn links(&self) -> usize {
        self.links
    }
}

/// What the system said about the entry at a place, in one answer.
///
/// The values are of one question about a path at one moment, not of a handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// `None` for a regular file; never `Some(EntryKind::Link)`.
    pub kind: Option<EntryKind>,
    /// The twelve permission bits.
    pub mode: u32,
    /// The user id of the owner.
    pub owner: u32,
    /// The device of the entry.
    pub device: u64,
    /// The file number of the entry.
    pub file_number: u64,
    /// The size in bytes, as the system gives it for the entry.
    pub size: u64,
    /// The seconds of the date of the last change of the content.
    pub modified_seconds: i64,
    /// The nanoseconds of that date.
    pub modified_nanoseconds: i64,
    /// The seconds of the date of the last change of the entry itself.
    pub changed_seconds: i64,
    /// The nanoseconds of that date.
    pub changed_nanoseconds: i64,
}

impl Found {
    /// Whether the entry is a regular file: `kind` is `None`.
    pub fn is_file(&self) -> bool {
        self.kind.is_none()
    }

    /// Whether the entry is a folder: `kind` is `Some(EntryKind::Folder)`.
    pub fn is_folder(&self) -> bool {
        self.kind == Some(EntryKind::Folder)
    }

    fn of(kind: Option<EntryKind>, about: &About) -> Found {
        Found {
            kind,
            mode: about.mode & PERMISSION_BITS,
            owner: about.owner,
            device: about.id.0,
            file_number: about.id.1,
            size: about.size,
            modified_seconds: about.modified.0,
            modified_nanoseconds: about.modified.1,
            changed_seconds: about.changed.0,
            changed_nanoseconds: about.changed.1,
        }
    }
}

/// The names of the entries of a folder, read as they are taken.
///
/// The names are what the system gave for the folder while it was read, byte for byte,
/// without `.` and `..`, in the order of the system. The end check of the attempt says
/// nothing about a name that came or went in that time. A listing holds one descriptor
/// until it is dropped.
#[derive(Debug)]
pub struct Listing {
    names: Listed<Names>,
}

impl Iterator for Listing {
    /// A name, or `AttemptError::Io` with the walked path of the listed folder.
    type Item = Result<OsString, AttemptError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.names.next()
    }
}

/// The names of a listing with the walked path of the listed folder, which an error of an
/// item names.
#[derive(Debug)]
struct Listed<L> {
    names: L,
    path: PathBuf,
}

impl<L: Iterator<Item = io::Result<OsString>>> Iterator for Listed<L> {
    type Item = Result<OsString, AttemptError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.names.next().map(|name| {
            name.map_err(|source| AttemptError::Io {
                path: self.path.clone(),
                source,
            })
        })
    }
}

/// Why a question of an attempt gave nothing.
///
/// [`AttemptError::OutOfDate`] and [`AttemptError::TooManyKept`] end the attempt: every later
/// question answers the same again. Every other variant is an answer, which counts as every
/// answer does only when the end check of the attempt returned true. `path` is what the call
/// asked: the text that `walk` was given, the walked path of the place with the name added
/// for `entry`, and the walked path of the place for `list`, `enter` and an item of a
/// listing.
#[derive(Debug, thiserror::Error)]
pub enum AttemptError {
    /// The path does not start with `/`. Nothing was asked.
    #[error("the path {} does not start with /", path.display())]
    NotAbsolute {
        /// The path that was given, unchanged.
        path: PathBuf,
    },
    /// A question to the system failed. A path with a NUL byte is refused so too, with the
    /// kind `InvalidInput`, before anything is asked.
    #[error("cannot read the path {}", path.display())]
    Io {
        /// What the call asked.
        path: PathBuf,
        /// The error of the question, unchanged.
        #[source]
        source: io::Error,
    },
    /// The walk read or used again more than 40 link texts, counted from `/` through the
    /// place.
    #[error("more than 40 symbolic links on the path {}", path.display())]
    TooManyLinks {
        /// What the call asked.
        path: PathBuf,
    },
    /// The path ends in a link of another user, in a folder that every user may write and
    /// that has the sticky bit, and the link belongs neither to the user of the process nor
    /// to the owner of the folder.
    #[error(
        "the symbolic link {} on the path {} is not followed: it belongs to the user with the id {owner}, and every user may write the folder that holds it",
        link.display(),
        path.display()
    )]
    ForeignLink {
        /// What the call asked.
        path: PathBuf,
        /// The walked path of the link.
        link: PathBuf,
        /// The user id of the owner of the link.
        owner: u32,
    },
    /// A link that the user of the process may not read. Only macOS has one. The end check
    /// does not ask this link again.
    #[error(
        "the symbolic link {} on the path {} may not be read by the user of the process",
        link.display(),
        path.display()
    )]
    UnreadableLink {
        /// What the call asked.
        path: PathBuf,
        /// The walked path of the link.
        link: PathBuf,
    },
    /// A link on a mount with the option `nosymfollow`. Only Linux has one. The end check
    /// does not ask this link again.
    #[error(
        "the symbolic link {} on the path {} is not followed: it lies on a mount with the option nosymfollow",
        link.display(),
        path.display()
    )]
    NoFollowMount {
        /// What the call asked.
        path: PathBuf,
        /// The walked path of the link.
        link: PathBuf,
    },
    /// The attempt is out of date: a link changed under it, or the system gave no answer
    /// sixteen times in a row. Nothing that the attempt answered may be used.
    #[error(
        "a symbolic link changed during the attempt; the path {} was not answered",
        path.display()
    )]
    OutOfDate {
        /// What the call asked.
        path: PathBuf,
    },
    /// The attempt is full: it keeps as many walked paths of links as its bound says, and the
    /// call came to one more.
    #[error(
        "more than {bound} symbolic links were read in one attempt; the path {} was not answered",
        path.display()
    )]
    TooManyKept {
        /// What the call asked.
        path: PathBuf,
        /// The bound that the attempt was made with.
        bound: usize,
    },
    /// The name is empty, is `.` or `..`, or holds a `/` or a NUL byte. Nothing was asked.
    #[error("{name:?} is not the name of one entry of the folder {}", folder.display())]
    NotAName {
        /// The walked path of the place.
        folder: PathBuf,
        /// The name that was given, unchanged.
        name: OsString,
    },
    /// The place was given by another attempt. Nothing was asked.
    #[error("the place {} was given by another attempt", place.display())]
    OtherAttempt {
        /// The walked path of the place that was given.
        place: PathBuf,
    },
}

/// The state of an attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    /// Every question answers `OutOfDate` and asks nothing, and the end check is false.
    OutOfDate,
    /// Every question answers `TooManyKept` and asks nothing. The end check is still made.
    Full,
}

/// Why a walk of an attempt ended without an answer.
#[derive(Debug)]
enum Stop {
    /// What a walk itself says.
    Halt(Halt),
    /// The walk came to a link under a new walked path while the attempt was full.
    Full,
}

impl From<Halt> for Stop {
    fn from(halt: Halt) -> Stop {
        Stop::Halt(halt)
    }
}

/// What an attempt keeps of one link.
struct Record<H> {
    /// The open handle of one of the first records. It is never asked again: it keeps the
    /// file number of the link from being given to another link while the attempt lasts.
    handle: Option<H>,
    id: Id,
    owner: u32,
    /// The text, in as many bytes as it has.
    text: Box<[u8]>,
    /// The change date of the link, as its handle gave it of itself at the hold.
    changed: Date,
}

/// A walked path under which an attempt keeps a record.
struct Kept {
    /// The index of the record.
    record: usize,
    /// How many paths were kept before this one.
    order: usize,
}

/// The records of one attempt, and the walked paths under which each is kept.
struct Book<H> {
    bound: usize,
    records: Vec<Record<H>>,
    by_id: BTreeMap<Id, usize>,
    by_path: BTreeMap<Vec<u8>, Kept>,
}

impl<H> Book<H> {
    /// Whether a hold with this device and file number is judged by the number alone: it is
    /// of a held record, or of a link that is new to an attempt which still holds its new
    /// records.
    fn known_by_number(&self, id: Id) -> bool {
        match self
            .by_id
            .get(&id)
            .and_then(|index| self.records.get(*index))
        {
            Some(record) => record.handle.is_some(),
            None => self.records.len() < MAX_HELD,
        }
    }

    /// The record of the link at the walked path `entry`, which the system has just called a
    /// symbolic link and which is no kept path.
    fn make<A: Ask<Handle = H>>(&mut self, ask: &mut A, entry: &[u8]) -> Result<usize, Stop> {
        // The bound is checked before the link is opened, so the answer does not depend on
        // what the hold would have found.
        if self.by_path.len() >= self.bound {
            return Err(Stop::Full);
        }
        // A hold is late when its handle gave the link count 0: the replacement of its link
        // had begun. Where the link is known by its number, a late hold is the answer of the
        // old link, and the end check by the number says whether the name still gives it.
        // Everywhere else the change date will be compared, and the date of a late hold is
        // the date of a removal: such a hold gave nothing.
        let seen = hold(ask, entry, |seen| {
            seen.names == 0 && !self.known_by_number(seen.id)
        })?;
        // The mount is judged for every hold that is used, before a record is looked up.
        if seen.no_follow {
            return Err(Halt::NoFollow {
                link: entry.to_vec(),
            }
            .into());
        }
        let index = match self.by_id.get(&seen.id).copied() {
            Some(index) => {
                let Some(record) = self.records.get(index) else {
                    // Every index of `by_id` is one of `records`; an attempt that finds
                    // otherwise cannot answer.
                    return Err(Halt::OutOfDate.into());
                };
                // A held record: no other link has its number, so the entry is that link
                // under another walked path. A record that is not held: the number can
                // belong to another link by now, and the text and the change date say so.
                if record.handle.is_none()
                    && (*record.text != *seen.text || record.changed != seen.changed)
                {
                    return Err(Halt::OutOfDate.into());
                }
                // The new handle is closed when `seen` is dropped.
                index
            }
            None => {
                let index = self.records.len();
                let handle = (index < MAX_HELD).then_some(seen.handle);
                self.records.push(Record {
                    handle,
                    id: seen.id,
                    owner: seen.owner,
                    text: seen.text.into_boxed_slice(),
                    changed: seen.changed,
                });
                self.by_id.insert(seen.id, index);
                index
            }
        };
        let order = self.by_path.len();
        self.by_path.insert(
            entry.to_vec(),
            Kept {
                record: index,
                order,
            },
        );
        Ok(index)
    }

    /// The end check of what the attempt keeps.
    fn holds<A: Ask<Handle = H>>(&self, ask: &mut A) -> bool {
        let mut kept: Vec<(&Vec<u8>, &Kept)> = self.by_path.iter().collect();
        kept.sort_by_key(|(_, kept)| kept.order);
        kept.into_iter().all(|(path, kept)| {
            let Some(record) = self.records.get(kept.record) else {
                return false;
            };
            if record.handle.is_some() {
                // The number alone: no other link has it while the handle is open.
                matches!(
                    ask.about(as_path(path)),
                    Ok(about) if about.kind == Kind::Link && about.id == record.id
                )
            } else {
                // One new hold, so that the three values are of one object. The handle is
                // closed before the next path is asked.
                matches!(
                    ask.hold(as_path(path)),
                    Ok(Held::Link(seen))
                        if seen.names != 0
                            && seen.id == record.id
                            && *seen.text == *record.text
                            && seen.changed == record.changed
                )
            }
        })
    }
}

impl<A: Ask> Links<A> for Book<A::Handle> {
    type Stop = Stop;

    fn kept(&self, entry: &[u8]) -> Option<usize> {
        self.by_path.get(entry).map(|kept| kept.record)
    }

    fn record(
        &mut self,
        ask: &mut A,
        _walked: &[u8],
        _name: &[u8],
        entry: &[u8],
    ) -> Result<usize, Stop> {
        // No folder rule: nothing is asked about the folder of the link or about another
        // kept link.
        self.make(ask, entry)
    }

    fn link(&self, index: usize) -> Option<(u32, &[u8])> {
        self.records
            .get(index)
            .map(|record| (record.owner, &*record.text))
    }
}

/// An attempt with the questions of `A`.
struct Attempt<A: Ask> {
    ask: A,
    mark: u64,
    state: State,
    book: Book<A::Handle>,
}

impl<A: Ask> Attempt<A> {
    fn new(ask: A, bound: usize) -> Attempt<A> {
        Attempt {
            ask,
            mark: NEXT_MARK.fetch_add(1, Ordering::Relaxed),
            state: State::Open,
            book: Book {
                bound,
                records: Vec::new(),
                by_id: BTreeMap::new(),
                by_path: BTreeMap::new(),
            },
        }
    }

    /// The answer of an attempt that has ended, for a call that asked `path`.
    fn ended(&self, path: impl FnOnce() -> PathBuf) -> Result<(), AttemptError> {
        match self.state {
            State::Open => Ok(()),
            State::OutOfDate => Err(AttemptError::OutOfDate { path: path() }),
            State::Full => Err(AttemptError::TooManyKept {
                path: path(),
                bound: self.book.bound,
            }),
        }
    }

    /// The answer for a place that another attempt gave.
    fn foreign(&self, place: &Place) -> Result<(), AttemptError> {
        if place.mark == self.mark {
            Ok(())
        } else {
            Err(AttemptError::OtherAttempt {
                place: place.path.clone(),
            })
        }
    }

    /// The error of a call that asked `path` and whose walk stopped, with the state that
    /// follows.
    fn stopped(&mut self, stop: Stop, path: PathBuf) -> AttemptError {
        match stop {
            Stop::Full => {
                self.state = State::Full;
                AttemptError::TooManyKept {
                    path,
                    bound: self.book.bound,
                }
            }
            // A walk of an attempt opens no file, so it never says that something is not a
            // regular file; an attempt that finds otherwise cannot answer.
            Stop::Halt(Halt::OutOfDate | Halt::NotRegular(_)) => {
                self.state = State::OutOfDate;
                AttemptError::OutOfDate { path }
            }
            Stop::Halt(Halt::Io(source)) => AttemptError::Io { path, source },
            Stop::Halt(Halt::TooManyLinks) => AttemptError::TooManyLinks { path },
            Stop::Halt(Halt::Foreign { link, owner }) => AttemptError::ForeignLink {
                path,
                link: owned_path(link),
                owner,
            },
            Stop::Halt(Halt::Unreadable { link }) => AttemptError::UnreadableLink {
                path,
                link: owned_path(link),
            },
            Stop::Halt(Halt::NoFollow { link }) => AttemptError::NoFollowMount {
                path,
                link: owned_path(link),
            },
        }
    }

    fn walk(&mut self, path: &str) -> Result<(Place, Found), AttemptError> {
        self.ended(|| PathBuf::from(path))?;
        if !path.starts_with('/') {
            return Err(AttemptError::NotAbsolute {
                path: PathBuf::from(path),
            });
        }
        if path.contains('\0') {
            // What `std` answers for such a path to every question, without asking the
            // system. It is decided here, so that the walk never takes it for an answer of
            // the system.
            return Err(AttemptError::Io {
                path: PathBuf::from(path),
                source: io::Error::new(io::ErrorKind::InvalidInput, "the path holds a NUL byte"),
            });
        }
        self.rest(b"/".to_vec(), 0, parts(path.as_bytes()).into())
            .map_err(|stop| self.stopped(stop, PathBuf::from(path)))
    }

    fn entry(&mut self, place: &Place, name: &OsStr) -> Result<(Place, Found), AttemptError> {
        let walked = place.path.as_os_str().as_bytes();
        let name_bytes = name.as_bytes();
        let entry = with_name(walked, name_bytes);
        self.ended(|| owned_path(entry.clone()))?;
        self.foreign(place)?;
        if name_bytes.is_empty()
            || name_bytes == b"."
            || name_bytes == b".."
            || name_bytes.iter().any(|byte| *byte == b'/' || *byte == 0)
        {
            return Err(AttemptError::NotAName {
                folder: place.path.clone(),
                name: name.to_owned(),
            });
        }
        self.below(walked.to_vec(), place.links, name_bytes, entry.clone())
            .map_err(|stop| self.stopped(stop, owned_path(entry)))
    }

    /// The entry `name` of the folder at the walked path `walked`, whose walked path is
    /// `entry`.
    fn below(
        &mut self,
        mut walked: Vec<u8>,
        mut links: usize,
        name: &[u8],
        entry: Vec<u8>,
    ) -> Result<(Place, Found), Stop> {
        let index = match self.book.by_path.get(&entry) {
            // The record answers, and the system is not asked.
            Some(kept) => kept.record,
            None => {
                let about = question(&mut self.ask, &entry)?;
                let kind = match about.kind {
                    Kind::File => None,
                    Kind::Other(kind) => Some(kind),
                    // This question is the question of the walk for this part; it is not
                    // asked again.
                    Kind::Link => return self.through(walked, links, name, entry),
                };
                // One question for an entry that is no link.
                return Ok((self.place(entry, links), Found::of(kind, &about)));
            }
        };
        let mut rest = VecDeque::new();
        cross(
            &mut self.ask,
            &self.book,
            &mut walked,
            &mut rest,
            &mut links,
            entry,
            index,
        )?;
        self.rest(walked, links, rest)
    }

    /// The entry at `entry` is a symbolic link that is new under this walked path: its
    /// record is made, and it is walked to its end.
    fn through(
        &mut self,
        mut walked: Vec<u8>,
        mut links: usize,
        name: &[u8],
        entry: Vec<u8>,
    ) -> Result<(Place, Found), Stop> {
        let index = self.book.record(&mut self.ask, &walked, name, &entry)?;
        let mut rest = VecDeque::new();
        cross(
            &mut self.ask,
            &self.book,
            &mut walked,
            &mut rest,
            &mut links,
            entry,
            index,
        )?;
        self.rest(walked, links, rest)
    }

    /// Walks the parts that are left and looks at what the walked path names.
    fn rest(
        &mut self,
        mut walked: Vec<u8>,
        mut links: usize,
        mut rest: VecDeque<Part>,
    ) -> Result<(Place, Found), Stop> {
        while let Some(part) = rest.pop_front() {
            step(
                &mut self.ask,
                &mut self.book,
                &mut walked,
                &mut rest,
                &mut links,
                part,
            )?;
        }
        let (kind, about) = look(&mut self.ask, &walked)?;
        Ok((self.place(walked, links), Found::of(kind, &about)))
    }

    fn place(&self, walked: Vec<u8>, links: usize) -> Place {
        Place {
            mark: self.mark,
            path: owned_path(walked),
            links,
        }
    }

    fn list(&mut self, place: &Place) -> Result<Listed<A::Listing>, AttemptError> {
        self.ended(|| place.path.clone())?;
        self.foreign(place)?;
        match self.ask.list(&place.path) {
            Ok(names) => Ok(Listed {
                names,
                path: place.path.clone(),
            }),
            Err(source) => Err(AttemptError::Io {
                path: place.path.clone(),
                source,
            }),
        }
    }

    fn enter(&mut self, place: &Place) -> Result<(), AttemptError> {
        self.ended(|| place.path.clone())?;
        self.foreign(place)?;
        let searched = with_name(place.path.as_os_str().as_bytes(), b".");
        match question(&mut self.ask, &searched) {
            Ok(_) => Ok(()),
            Err(halt) => Err(self.stopped(Stop::Halt(halt), place.path.clone())),
        }
    }

    /// The end check. Every handle of the attempt is closed when it returns.
    fn check(&mut self) -> bool {
        let holds = self.state != State::OutOfDate && self.book.holds(&mut self.ask);
        self.book.by_path.clear();
        self.book.by_id.clear();
        self.book.records.clear();
        holds
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use crate::open::{OpenError, OpenedFile};
    use crate::walk::tests::{Double, Listed as DoubleListing, Q, Token};
    use crate::walk::{Seen, WalkError, open_with, walk_with};

    use super::*;

    // ----- A built world: every answer is scripted, and the system is never asked -----

    /// The user of the process in a built world.
    const ME: u32 = 1000;

    /// The change date that a scripted hold gives when the test names none.
    const DATE: Date = (100, 7);

    /// One scripted answer of the question about an entry.
    #[derive(Debug, Clone)]
    enum Said {
        Is(About),
        Fails(io::ErrorKind),
    }

    /// What a scripted hold says of its link.
    #[derive(Debug, Clone)]
    struct Link {
        device: u64,
        id: u64,
        owner: u32,
        names: u64,
        text: Vec<u8>,
        no_follow: bool,
        changed: Date,
    }

    /// One scripted hold.
    #[derive(Debug, Clone)]
    enum Plan {
        Link(Link),
        NotALink,
        Nothing,
        NotOpened(io::ErrorKind),
    }

    impl Plan {
        fn with(mut self, change: impl FnOnce(&mut Link)) -> Plan {
            match &mut self {
                Plan::Link(link) => change(link),
                other => panic!("{other:?} is no link"),
            }
            self
        }

        /// The handle gives the link count 0: the hold is late.
        fn late(self) -> Plan {
            self.with(|link| link.names = 0)
        }

        fn dated(self, changed: Date) -> Plan {
            self.with(|link| link.changed = changed)
        }

        fn no_follow(self) -> Plan {
            self.with(|link| link.no_follow = true)
        }

        fn owned(self, owner: u32) -> Plan {
            self.with(|link| link.owner = owner)
        }

        fn on(self, device: u64) -> Plan {
            self.with(|link| link.device = device)
        }
    }

    /// A hold of a link at rest on the device 1, with the date [`DATE`].
    fn lk(id: u64, text: &str) -> Plan {
        Plan::Link(Link {
            device: 1,
            id,
            owner: ME,
            names: 1,
            text: text.as_bytes().to_vec(),
            no_follow: false,
            changed: DATE,
        })
    }

    fn about(kind: Kind, mode: u32, id: u64) -> About {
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

    fn folder(id: u64) -> Said {
        Said::Is(about(Kind::Other(EntryKind::Folder), 0o040_755, id))
    }

    fn file(id: u64) -> Said {
        Said::Is(about(Kind::File, 0o100_644, id))
    }

    fn link(id: u64) -> Said {
        Said::Is(about(Kind::Link, 0o120_777, id))
    }

    /// A link for which the question about the entry counts `names` names.
    fn link_counting(id: u64, names: u64) -> Said {
        Said::Is(About {
            names,
            ..about(Kind::Link, 0o120_777, id)
        })
    }

    /// The scripts of a built world. A question takes the first answer of the script of its
    /// path and leaves the last one in place, so the last answer of a script is given again
    /// and again. A question with a path that has no script fails the test.
    #[derive(Default)]
    struct Scene {
        about: HashMap<Vec<u8>, VecDeque<Said>>,
        hold: HashMap<Vec<u8>, VecDeque<Plan>>,
    }

    fn next<T: Clone>(scripts: &mut HashMap<Vec<u8>, VecDeque<T>>, path: &[u8], what: &str) -> T {
        let lossy = String::from_utf8_lossy(path).into_owned();
        let Some(script) = scripts.get_mut(path) else {
            panic!("the double was asked {what} {lossy}");
        };
        let answer = if script.len() > 1 {
            script.pop_front()
        } else {
            script.front().cloned()
        };
        answer.unwrap_or_else(|| panic!("the script {what} {lossy} is empty"))
    }

    /// A built world that a test can change while an attempt reads it.
    #[derive(Clone, Default)]
    struct Stage(Rc<RefCell<Scene>>);

    impl Stage {
        /// A world with the folder `/w` and the file `/w/target`.
        fn new() -> Stage {
            let stage = Stage::default();
            stage.says("/w", &[folder(1)]).says("/w/target", &[file(2)]);
            stage
        }

        fn says(&self, path: &str, script: &[Said]) -> &Stage {
            self.0
                .borrow_mut()
                .about
                .insert(path.as_bytes().to_vec(), script.iter().cloned().collect());
            self
        }

        fn holds(&self, path: &str, script: &[Plan]) -> &Stage {
            self.0
                .borrow_mut()
                .hold
                .insert(path.as_bytes().to_vec(), script.iter().cloned().collect());
            self
        }

        /// The links `/w/l0` to `/w/l<n - 1>`, each with a number of its own and the text
        /// `target`.
        fn fill(&self, n: usize) -> &Stage {
            for i in 0..n {
                let path = format!("/w/l{i}");
                let id = 100 + u64::try_from(i).unwrap();
                self.says(&path, &[link(id)])
                    .holds(&path, &[lk(id, "target")]);
            }
            self
        }

        fn double(&self) -> Double {
            let mut double = Double::counting();
            double.me = Some(ME);
            let scene = Rc::clone(&self.0);
            double.about = Box::new(move |path, _| {
                Some(match next(&mut scene.borrow_mut().about, path, "about") {
                    Said::Is(about) => Ok(about),
                    Said::Fails(kind) => Err(io::Error::from(kind)),
                })
            });
            let (scene, tokens) = (Rc::clone(&self.0), Rc::clone(&double.tokens));
            double.hold = Box::new(move |path, _| {
                Some(match next(&mut scene.borrow_mut().hold, path, "to hold") {
                    Plan::Link(link) => {
                        // The hold of the system reads a text into a buffer of 1 024 bytes
                        // or more.
                        let mut text = Vec::with_capacity(1024);
                        text.extend_from_slice(&link.text);
                        Ok(Held::Link(Seen {
                            handle: Token::new(&tokens, None),
                            id: (link.device, link.id),
                            owner: link.owner,
                            names: link.names,
                            text,
                            no_follow: link.no_follow,
                            changed: link.changed,
                        }))
                    }
                    Plan::NotALink => Ok(Held::NotALink),
                    Plan::Nothing => Ok(Held::Nothing),
                    Plan::NotOpened(kind) => Ok(Held::NotOpened(io::Error::from(kind))),
                })
            });
            double.list = Box::new(|path, _| -> Option<io::Result<DoubleListing>> {
                panic!(
                    "the double was asked to list {}",
                    String::from_utf8_lossy(path)
                )
            });
            double.open = Box::new(|path, _| -> Option<Result<OpenedFile, OpenError>> {
                panic!(
                    "the double was asked to open {}",
                    String::from_utf8_lossy(path)
                )
            });
            double
        }

        fn attempt(&self, bound: usize) -> Attempt<Double> {
            Attempt::new(self.double(), bound)
        }
    }

    type Answer = Result<(Place, Found), AttemptError>;

    /// The answer is a place with this walked path and this count of links.
    fn at(answer: Answer, path: &str, links: usize) -> (Place, Found) {
        match answer {
            Ok((place, found)) => {
                assert_eq!(place.path(), Path::new(path));
                assert_eq!(place.links(), links, "{path}");
                (place, found)
            }
            Err(error) => panic!("expected the place {path}, got {error:?}"),
        }
    }

    fn error_of<T>(answer: Result<T, AttemptError>) -> AttemptError {
        match answer {
            Ok(_) => panic!("expected an error, got an answer"),
            Err(error) => error,
        }
    }

    fn out_of_date<T>(answer: Result<T, AttemptError>, asked: &str) {
        match error_of(answer) {
            AttemptError::OutOfDate { path } => assert_eq!(path, Path::new(asked)),
            other => panic!("expected OutOfDate for {asked}, got {other:?}"),
        }
    }

    fn full<T>(answer: Result<T, AttemptError>, asked: &str, bound: usize) {
        match error_of(answer) {
            AttemptError::TooManyKept { path, bound: said } => {
                assert_eq!(path, Path::new(asked));
                assert_eq!(said, bound);
            }
            other => panic!("expected TooManyKept for {asked}, got {other:?}"),
        }
    }

    fn other_attempt<T>(answer: Result<T, AttemptError>, given: &str) {
        match error_of(answer) {
            AttemptError::OtherAttempt { place } => assert_eq!(place, Path::new(given)),
            other => panic!("expected OtherAttempt for {given}, got {other:?}"),
        }
    }

    fn io_error<T>(answer: Result<T, AttemptError>, asked: &str, kind: io::ErrorKind) {
        match error_of(answer) {
            AttemptError::Io { path, source } => {
                assert_eq!(path, Path::new(asked));
                assert_eq!(source.kind(), kind, "{source:?}");
            }
            other => panic!("expected Io({kind:?}) for {asked}, got {other:?}"),
        }
    }

    fn too_many_links<T>(answer: Result<T, AttemptError>, asked: &str) {
        match error_of(answer) {
            AttemptError::TooManyLinks { path } => assert_eq!(path, Path::new(asked)),
            other => panic!("expected TooManyLinks for {asked}, got {other:?}"),
        }
    }

    fn no_follow_mount<T>(answer: Result<T, AttemptError>, asked: &str, at_link: &str) {
        match error_of(answer) {
            AttemptError::NoFollowMount { path, link } => {
                assert_eq!(path, Path::new(asked));
                assert_eq!(link, Path::new(at_link));
            }
            other => panic!("expected NoFollowMount for {asked}, got {other:?}"),
        }
    }

    fn name(text: &str) -> &OsStr {
        OsStr::new(text)
    }

    /// Walks `/w/l0` to `/w/l<n - 1>`.
    fn walk_fill(attempt: &mut Attempt<Double>, n: usize) {
        for i in 0..n {
            at(attempt.walk(&format!("/w/l{i}")), "/w/target", 1);
        }
    }

    /// The end check, with the questions that it asked.
    fn checked(attempt: &mut Attempt<Double>) -> (bool, Vec<(Q, Vec<u8>)>) {
        let before = attempt.ask.asked.len();
        let holds = attempt.check();
        (holds, attempt.ask.asked[before..].to_vec())
    }

    fn asked(q: Q, path: &str) -> (Q, Vec<u8>) {
        (q, path.as_bytes().to_vec())
    }

    /// A place `/w` of another attempt.
    fn foreign_place() -> Place {
        let mut other = Stage::new().attempt(1);
        at(other.walk("/w"), "/w", 0).0
    }

    // ----- The cases -----

    // Case 40 (R1): a kept path answers.
    #[test]
    fn case_40_a_link_that_three_walks_cross_is_held_once() {
        let stage = Stage::new();
        stage
            .says("/w/cur", &[link(101)])
            // A second hold would give another text and another owner.
            .holds("/w/cur", &[lk(101, "r"), lk(101, "elsewhere").owned(7)])
            .says("/w/r", &[folder(3)])
            .says("/w/r/a", &[file(4)])
            .says("/w/r/b", &[file(5)]);
        let mut a = stage.attempt(10);
        at(a.walk("/w/cur/a"), "/w/r/a", 1);
        at(a.walk("/w/cur/b"), "/w/r/b", 1);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        let (_, found) = at(a.entry(&w, name("cur")), "/w/r", 1);
        assert!(found.is_folder());
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 1);
        assert_eq!(a.ask.total(Q::Hold), 1);
        // The second and the third crossing ask nothing about the entry.
        assert_eq!(a.ask.count(Q::About, "/w/cur"), 1);
        assert_eq!(a.book.records.len(), 1);
        assert_eq!(&*a.book.records[0].text, b"r");
        assert_eq!(a.book.records[0].owner, ME);
    }

    // Case 41 (Q2): one question for an entry that is no link, and none for a kept path.
    #[test]
    fn case_41_an_entry_that_is_no_link_is_one_question_and_a_kept_path_is_none() {
        let stage = Stage::new();
        stage
            .says(
                "/w/f",
                &[Said::Is(About {
                    kind: Kind::File,
                    mode: 0o104_640,
                    owner: 77,
                    id: (3, 44),
                    names: 2,
                    size: 7,
                    modified: (5, 6),
                    changed: (8, 9),
                })],
            )
            .says("/w/cur", &[link(101)])
            .holds("/w/cur", &[lk(101, "target")]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);

        let before = a.ask.asked.len();
        let (_, found) = at(a.entry(&w, name("f")), "/w/f", 0);
        assert_eq!(a.ask.asked[before..], [asked(Q::About, "/w/f")]);
        assert_eq!(
            found,
            Found {
                kind: None,
                mode: 0o4640,
                owner: 77,
                device: 3,
                file_number: 44,
                size: 7,
                modified_seconds: 5,
                modified_nanoseconds: 6,
                changed_seconds: 8,
                changed_nanoseconds: 9,
            }
        );
        assert!(found.is_file() && !found.is_folder());

        at(a.walk("/w/cur"), "/w/target", 1);
        at(a.entry(&w, name("cur")), "/w/target", 1);
        assert_eq!(a.ask.count(Q::About, "/w/cur"), 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 1);
    }

    /// The questions of `entry` for a link that is new to the attempt and whose text is
    /// `target`: the entry is asked and held once, its folder is asked once for the rule of
    /// a link at the last part, and the target is asked as a part and at the look.
    fn questions_of_a_new_link(path: &str) -> BTreeMap<(Q, Vec<u8>), usize> {
        BTreeMap::from([
            (asked(Q::About, path), 1),
            (asked(Q::Hold, path), 1),
            (asked(Q::About, "/w"), 1),
            (asked(Q::About, "/w/target"), 2),
        ])
    }

    // Case 42 (Q2, R2): the questions of an entry that is a link new to the attempt.
    #[test]
    fn case_42_an_entry_that_is_a_new_link_is_asked_once_and_held_once() {
        let stage = Stage::new();
        stage.fill(1);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        a.ask.asked.clear();
        let (_, found) = at(a.entry(&w, name("l0")), "/w/target", 1);
        assert!(found.is_file());
        assert_eq!(a.ask.tally(), questions_of_a_new_link("/w/l0"));
        assert_eq!(a.ask.users, 0);
    }

    // Case 43 (Q2, B3, X3): the count goes on below a place, and the last link of a walk
    // that is refused for its count keeps its record.
    #[test]
    fn case_43_the_count_of_links_goes_on_below_a_place_and_a_refused_walk_keeps_its_records() {
        for replaced in [false, true] {
            let stage = Stage::new();
            stage
                .says("/w/c1", &[link(201)])
                .holds("/w/c1", &[lk(201, "d")]);
            for k in 2..=39_u64 {
                let path = format!("/w/c{k}");
                stage
                    .says(&path, &[link(200 + k)])
                    .holds(&path, &[lk(200 + k, &format!("c{}", k - 1))]);
            }
            stage
                .says("/w/d", &[folder(3)])
                .says("/w/d/f", &[file(4)])
                .says("/w/d/a", &[link(301)])
                .holds("/w/d/a", &[lk(301, "f")])
                .says("/w/d/b", &[link(302)])
                .holds("/w/d/b", &[lk(302, "c")])
                .says("/w/d/c", &[link(303)])
                .holds("/w/d/c", &[lk(303, "f")]);
            let mut a = stage.attempt(100);
            let (d, _) = at(a.walk("/w/c39"), "/w/d", 39);
            at(a.entry(&d, name("a")), "/w/d/f", 40);
            too_many_links(a.entry(&d, name("b")), "/w/d/b");
            // The attempt stays open: the next call is asked as usual.
            at(a.entry(&d, name("f")), "/w/d/f", 39);
            assert_eq!(a.state, State::Open);
            // The records of the refused walk are kept, the one of its last link too.
            assert_eq!(a.book.records.len(), 42);
            too_many_links(a.entry(&d, name("b")), "/w/d/b");
            assert_eq!(a.ask.count(Q::Hold, "/w/d/b"), 1);
            assert_eq!(a.ask.count(Q::Hold, "/w/d/c"), 1);

            if replaced {
                stage.holds("/w/d/c", &[lk(999, "f")]);
            }
            let (holds, questions) = checked(&mut a);
            assert_eq!(holds, !replaced);
            // `b` and `c` are the forty-first and the forty-second link: each is held anew.
            assert!(questions.contains(&asked(Q::Hold, "/w/d/b")));
            assert!(questions.contains(&asked(Q::Hold, "/w/d/c")));
            assert_eq!(questions.len(), 42);
        }
    }

    // Case 44 (R4, R7, B1): 40 handles stay open, and none after the attempt.
    #[test]
    fn case_44_the_first_40_links_are_held_and_no_handle_outlives_the_attempt() {
        let stage = Stage::new();
        stage.fill(45);

        let mut a = stage.attempt(100);
        let tokens = Rc::clone(&a.ask.tokens);
        for i in 0..45 {
            at(a.walk(&format!("/w/l{i}")), "/w/target", 1);
            assert_eq!(tokens.alive.get(), (i + 1).min(40), "after the link {i}");
            assert!(tokens.most.get() <= 41);
        }
        assert_eq!(tokens.made.get(), 45);
        assert_eq!(a.book.records.len(), 45);
        assert!(a.check());
        // The five links that are not held were each held anew, one at a time.
        assert_eq!(tokens.made.get(), 50);
        assert!(tokens.most.get() <= 41);
        assert_eq!(tokens.alive.get(), 0);

        let mut a = stage.attempt(100);
        let tokens = Rc::clone(&a.ask.tokens);
        walk_fill(&mut a, 45);
        assert_eq!(tokens.alive.get(), 40);
        drop(a);
        assert_eq!(tokens.alive.get(), 0);
    }

    /// A world with the link `/w/cur` (the number 101, the text `r`), a second walked path
    /// `/w/CUR` of it, and the file `/w/r/f`.
    fn two_paths() -> Stage {
        let stage = Stage::new();
        stage
            .says("/w/cur", &[link(101)])
            .holds("/w/cur", &[lk(101, "r")])
            .says("/w/CUR", &[link(101)])
            .holds("/w/CUR", &[lk(101, "any other text").dated((1, 1))])
            .says("/w/r", &[folder(3)])
            .says("/w/r/f", &[file(4)]);
        stage
    }

    // Case 45 (R3, R6): the second walked path of a held record.
    #[test]
    fn case_45_a_second_walked_path_of_a_held_link_is_the_same_record_and_a_kept_path() {
        let stage = two_paths();
        stage.fill(1);
        let mut a = stage.attempt(2);
        let tokens = Rc::clone(&a.ask.tokens);
        at(a.walk("/w/cur/f"), "/w/r/f", 1);
        // The record answers with its own text, and the new handle is closed.
        at(a.walk("/w/CUR/f"), "/w/r/f", 1);
        assert_eq!(a.book.records.len(), 1);
        assert_eq!((tokens.made.get(), tokens.alive.get()), (2, 1));
        // The record is kept under the second path too: a second crossing asks nothing.
        at(a.walk("/w/CUR/f"), "/w/r/f", 1);
        assert_eq!(a.ask.count(Q::About, "/w/CUR"), 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 1);
        // Two kept paths count for the bound.
        assert_eq!(a.book.by_path.len(), 2);
        full(a.walk("/w/l0"), "/w/l0", 2);

        let mut a = stage.attempt(1);
        at(a.walk("/w/cur/f"), "/w/r/f", 1);
        full(a.walk("/w/CUR/f"), "/w/CUR/f", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 0);
    }

    /// A world with 40 links at rest and the link `/w/cur` (the number 500, the text
    /// `target`, the date [`DATE`]); the question about it counts `names` names. An attempt
    /// that walks the 40 links first does not hold `/w/cur`.
    fn behind_forty(names: u64) -> Stage {
        let stage = Stage::new();
        stage
            .fill(40)
            .says("/w/cur", &[link_counting(500, names)])
            .holds("/w/cur", &[lk(500, "target")]);
        stage
    }

    // Case 46 (R3): a number of a record that is not held, with and without its text and its
    // change date.
    #[test]
    fn case_46_a_known_number_of_a_link_that_is_not_held_needs_its_text_and_its_change_date() {
        let second = |hold: Plan| {
            let stage = behind_forty(1);
            stage.says("/w/CUR", &[link(500)]).holds("/w/CUR", &[hold]);
            let mut a = stage.attempt(100);
            walk_fill(&mut a, 40);
            at(a.walk("/w/cur"), "/w/target", 1);
            assert_eq!(a.ask.tokens.alive.get(), 40);
            let answer = a.walk("/w/CUR");
            (a, answer)
        };

        // Its text and its change date: the same record, kept under both paths.
        let (mut a, answer) = second(lk(500, "target"));
        at(answer, "/w/target", 1);
        assert_eq!(a.book.records.len(), 41);
        assert_eq!(a.book.by_path.len(), 42);
        at(a.walk("/w/CUR"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 1);
        let (holds, questions) = checked(&mut a);
        assert!(holds);
        assert_eq!(
            questions[40..],
            [asked(Q::Hold, "/w/cur"), asked(Q::Hold, "/w/CUR")]
        );

        // Another text, another date in the seconds, another date in the nanoseconds alone.
        for hold in [
            lk(500, "other"),
            lk(500, "target").dated((DATE.0 + 1, DATE.1)),
            lk(500, "target").dated((DATE.0, DATE.1 + 1)),
        ] {
            let (mut a, answer) = second(hold.clone());
            out_of_date(answer, "/w/CUR");
            assert_eq!(a.state, State::OutOfDate, "{hold:?}");
            out_of_date(a.walk("/w"), "/w");
            assert!(!a.check());
        }
    }

    // Case 47 (R5): no folder rule.
    #[test]
    fn case_47_a_second_link_of_a_folder_asks_nothing_about_the_first() {
        let stage = Stage::new();
        stage.fill(2);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        at(a.entry(&w, name("l0")), "/w/target", 1);
        a.ask.asked.clear();
        at(a.entry(&w, name("l1")), "/w/target", 1);
        // The questions of case 42: none about `/w/l0`, and the folder once, for the rule of
        // a link at the last part.
        assert_eq!(a.ask.tally(), questions_of_a_new_link("/w/l1"));
    }

    // Case 48 (C2, C3, C4, D10): the end check of held records.
    #[test]
    fn case_48_the_end_check_asks_every_held_link_once_in_order_and_stops_at_the_first_that_fails()
    {
        let run = |change: &dyn Fn(&Stage)| {
            let stage = Stage::new();
            stage.fill(3);
            let mut a = stage.attempt(10);
            walk_fill(&mut a, 3);
            change(&stage);
            checked(&mut a)
        };
        let all = [
            asked(Q::About, "/w/l0"),
            asked(Q::About, "/w/l1"),
            asked(Q::About, "/w/l2"),
        ];

        // All with their numbers, also with another change date and the link count 0:
        // neither is compared for a held link.
        assert_eq!(run(&|_| {}), (true, all.to_vec()));
        let (holds, questions) = run(&|stage| {
            stage.says(
                "/w/l1",
                &[Said::Is(About {
                    names: 0,
                    changed: (77, 77),
                    ..about(Kind::Link, 0o120_777, 101)
                })],
            );
        });
        assert_eq!((holds, questions), (true, all.to_vec()));

        // Another number: false, and the paths behind it are not asked.
        let (holds, questions) = run(&|stage| {
            stage.says("/w/l1", &[link(999)]);
        });
        assert_eq!((holds, questions), (false, all[..2].to_vec()));

        // No symbolic link, an error, and no answer: each false, and each asked once.
        for said in [
            file(100),
            Said::Fails(io::ErrorKind::NotFound),
            Said::Fails(io::ErrorKind::InvalidInput),
        ] {
            let (holds, questions) = run(&|stage| {
                stage.says("/w/l0", std::slice::from_ref(&said));
            });
            assert_eq!((holds, questions), (false, all[..1].to_vec()), "{said:?}");
        }
    }

    // Case 49 (C2, D10, D19, H4, H5): the end check of records that are not held.
    #[test]
    fn case_49_the_end_check_holds_a_link_that_is_not_held_once_and_compares_three_values() {
        // The hold of `/w/cur` at the end check, for a record whose question had counted
        // `names` names.
        let run = |names: u64, hold: Plan| {
            let stage = behind_forty(names);
            let mut a = stage.attempt(100);
            walk_fill(&mut a, 40);
            at(a.walk("/w/cur"), "/w/target", 1);
            // The script has two holds, so a second hold at the check would be seen.
            stage.holds("/w/cur", &[hold, Plan::NotALink]);
            let (holds, questions) = checked(&mut a);
            // The 40 held links by their paths, and one hold of the link that is not held.
            assert_eq!(questions.len(), 41);
            assert_eq!(questions[40], asked(Q::Hold, "/w/cur"));
            assert_eq!(a.ask.tokens.alive.get(), 0);
            holds
        };

        for names in [1, 0] {
            // The number, the text and the change date of the record. That is all that is
            // asked: a link that was replaced twice in between and gives the three holds too.
            assert!(run(names, lk(500, "target")), "{names}");
            // The flags of the mount are not judged again.
            assert!(run(names, lk(500, "target").no_follow()));
            assert!(!run(names, lk(501, "target")));
            assert!(!run(names, lk(500, "target").on(2)));
            assert!(!run(names, lk(500, "other")));
            assert!(!run(names, lk(500, "target").dated((DATE.0 + 1, DATE.1))));
            assert!(!run(names, lk(500, "target").dated((DATE.0, DATE.1 + 1))));
            assert!(!run(names, Plan::NotALink));
            assert!(!run(names, Plan::NotOpened(io::ErrorKind::NotFound)));
            assert!(!run(names, Plan::Nothing));
            // A late hold does not hold, whatever else it gave and whatever the question
            // about the entry had counted when the record was made.
            assert!(!run(names, lk(500, "target").late()), "{names}");
        }

        // A held record whose path gives its number holds, also with another change date
        // and with the link count 0.
        let stage = behind_forty(1);
        let mut a = stage.attempt(100);
        walk_fill(&mut a, 40);
        stage.says(
            "/w/l7",
            &[Said::Is(About {
                names: 0,
                changed: (77, 77),
                ..about(Kind::Link, 0o120_777, 107)
            })],
        );
        assert!(a.check());
    }

    // Case 50 (C2, D7): the end check asks every kept path, the second path of a link too.
    #[test]
    fn case_50_the_end_check_asks_the_second_walked_path_of_a_link() {
        for replaced in [false, true] {
            let stage = two_paths();
            let mut a = stage.attempt(10);
            at(a.walk("/w/cur/f"), "/w/r/f", 1);
            at(a.walk("/w/CUR/f"), "/w/r/f", 1);
            if replaced {
                stage.says("/w/CUR", &[link(999)]);
            }
            let (holds, questions) = checked(&mut a);
            assert_eq!(holds, !replaced);
            assert_eq!(
                questions,
                [asked(Q::About, "/w/cur"), asked(Q::About, "/w/CUR")]
            );
        }
    }

    /// Every later call of an attempt that is out of date answers `OutOfDate` with its own
    /// path and asks nothing, and the end check is false and asks nothing.
    fn stays_out_of_date(a: &mut Attempt<Double>, w: &Place) {
        let other = foreign_place();
        assert_eq!(a.state, State::OutOfDate);
        let before = a.ask.asked.len();
        out_of_date(a.walk("/w/target"), "/w/target");
        out_of_date(a.walk("no/slash"), "no/slash");
        out_of_date(a.entry(w, name("target")), "/w/target");
        out_of_date(a.entry(w, name("..")), "/w/..");
        out_of_date(a.entry(&other, name("target")), "/w/target");
        out_of_date(a.list(w), "/w");
        out_of_date(a.list(&other), "/w");
        out_of_date(a.enter(w), "/w");
        out_of_date(a.enter(&other), "/w");
        assert_eq!(a.ask.asked.len(), before);
        assert!(!a.check());
        assert_eq!(a.ask.asked.len(), before);
    }

    // Case 51 (X1, C1, Q5): the six ways out of date, and what follows.
    #[test]
    fn case_51_an_attempt_that_is_out_of_date_stays_so_and_asks_nothing() {
        let no_answer = Said::Fails(io::ErrorKind::InvalidInput);

        // A hold that finds no link.
        let stage = Stage::new();
        stage
            .says("/w/x", &[link(101)])
            .holds("/w/x", &[Plan::NotALink]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        out_of_date(a.walk("/w/x"), "/w/x");
        assert_eq!(a.ask.count(Q::Hold, "/w/x"), 1);
        stays_out_of_date(&mut a, &w);

        // A question without an answer, sixteen times.
        let stage = Stage::new();
        stage.says("/w/x", &[no_answer]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        out_of_date(a.entry(&w, name("x")), "/w/x");
        assert_eq!(a.ask.count(Q::About, "/w/x"), 16);
        stays_out_of_date(&mut a, &w);

        // Sixteen holds that give nothing.
        let stage = Stage::new();
        stage
            .says("/w/x", &[link(101)])
            .holds("/w/x", &[Plan::Nothing]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        out_of_date(a.walk("/w/x"), "/w/x");
        assert_eq!(a.ask.count(Q::Hold, "/w/x"), 16);
        stays_out_of_date(&mut a, &w);

        // Sixteen late holds of the forty-first link of an attempt.
        let stage = behind_forty(1);
        stage.holds("/w/cur", &[lk(500, "target").late()]);
        let mut a = stage.attempt(100);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        walk_fill(&mut a, 40);
        out_of_date(a.walk("/w/cur"), "/w/cur");
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 16);
        assert_eq!(a.ask.tokens.alive.get(), 40);
        stays_out_of_date(&mut a, &w);

        // A link at the look.
        let stage = Stage::new();
        stage.says("/w/x", &[file(5), link(6)]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        out_of_date(a.walk("/w/x"), "/w/x");
        stays_out_of_date(&mut a, &w);

        // A known number of a record that is not held, with another text.
        let stage = behind_forty(1);
        stage
            .says("/w/CUR", &[link(500)])
            .holds("/w/CUR", &[lk(500, "other")]);
        let mut a = stage.attempt(100);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        walk_fill(&mut a, 40);
        at(a.walk("/w/cur"), "/w/target", 1);
        out_of_date(a.entry(&w, name("CUR")), "/w/CUR");
        stays_out_of_date(&mut a, &w);
    }

    // Case 52 (R6, X2, C5, Q5): the bound.
    #[test]
    fn case_52_a_full_attempt_stays_full_asks_nothing_and_is_still_checked() {
        let stage = Stage::new();
        stage.fill(3);
        let mut a = stage.attempt(2);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        walk_fill(&mut a, 2);
        // A kept path that is crossed again is never refused.
        walk_fill(&mut a, 2);
        full(a.walk("/w/l2"), "/w/l2", 2);
        // The link was not opened.
        assert_eq!(a.ask.count(Q::Hold, "/w/l2"), 0);
        assert_eq!(a.state, State::Full);

        let other = foreign_place();
        let before = a.ask.asked.len();
        full(a.walk("/w/target"), "/w/target", 2);
        full(a.walk("/w/l0"), "/w/l0", 2);
        full(a.walk("no/slash"), "no/slash", 2);
        full(a.entry(&w, name("..")), "/w/..", 2);
        full(a.entry(&other, name("target")), "/w/target", 2);
        full(a.list(&w), "/w", 2);
        full(a.enter(&other), "/w", 2);
        assert_eq!(a.ask.asked.len(), before);

        let (holds, questions) = checked(&mut a);
        assert!(holds);
        assert_eq!(
            questions,
            [asked(Q::About, "/w/l0"), asked(Q::About, "/w/l1")]
        );

        // A full attempt whose link was replaced does not hold.
        let mut a = stage.attempt(2);
        walk_fill(&mut a, 2);
        full(a.walk("/w/l2"), "/w/l2", 2);
        stage.says("/w/l1", &[link(999)]);
        assert!(!a.check());

        // A bound of 0 refuses the first link.
        let stage = Stage::new();
        stage.fill(1);
        let mut a = stage.attempt(0);
        at(a.walk("/w/target"), "/w/target", 0);
        full(a.walk("/w/l0"), "/w/l0", 0);
        assert!(a.check());
    }

    // Case 53 (X3, X4): an error behind a link is an answer, and no second walk is made.
    #[test]
    fn case_53_not_found_behind_a_link_is_an_answer_and_the_link_stays_kept() {
        let stage = Stage::new();
        stage
            .says("/w/cur", &[link(101)])
            .holds("/w/cur", &[lk(101, "r")])
            .says("/w/r", &[folder(3)])
            .says("/w/r/missing", &[Said::Fails(io::ErrorKind::NotFound)]);
        let mut a = stage.attempt(10);
        io_error(
            a.walk("/w/cur/missing"),
            "/w/cur/missing",
            io::ErrorKind::NotFound,
        );
        // The path was walked once: its first part was asked once.
        assert_eq!(a.ask.count(Q::About, "/w"), 1);
        assert_eq!(a.ask.count(Q::About, "/w/r/missing"), 1);
        assert_eq!(a.state, State::Open);
        at(a.walk("/w/target"), "/w/target", 0);
        let (holds, questions) = checked(&mut a);
        assert!(holds);
        assert_eq!(questions, [asked(Q::About, "/w/cur")]);
    }

    // Case 54 (R2, X1, X3): holds that give nothing, and a mount with `nosymfollow`.
    #[test]
    fn case_54_sixteen_holds_of_one_step_and_a_link_on_a_mount_with_nosymfollow() {
        // Nothing 15 times, and then a link.
        let mut script = vec![Plan::Nothing; 15];
        script.push(lk(101, "target"));
        let stage = Stage::new();
        stage.says("/w/x", &[link(101)]).holds("/w/x", &script);
        let mut a = stage.attempt(10);
        at(a.walk("/w/x"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/x"), 16);

        // Nothing 16 times.
        let mut script = vec![Plan::Nothing; 16];
        script.push(lk(101, "target"));
        stage.holds("/w/x", &script);
        let mut a = stage.attempt(10);
        out_of_date(a.walk("/w/x"), "/w/x");
        assert_eq!(a.ask.count(Q::Hold, "/w/x"), 16);
        assert_eq!(a.state, State::OutOfDate);

        for by_entry in [false, true] {
            // A link that is new to the attempt.
            let stage = Stage::new();
            stage
                .says("/w/x", &[link(101)])
                .holds("/w/x", &[lk(101, "target").no_follow()]);
            let mut a = stage.attempt(10);
            let (w, _) = at(a.walk("/w"), "/w", 0);
            let ask = |a: &mut Attempt<Double>, entry: &str| {
                if by_entry {
                    a.entry(&w, name(entry))
                } else {
                    a.walk(&format!("/w/{entry}"))
                }
            };
            no_follow_mount(ask(&mut a, "x"), "/w/x", "/w/x");
            assert_eq!(a.state, State::Open);
            assert!(a.book.records.is_empty() && a.book.by_path.is_empty());
            assert_eq!(a.ask.tokens.alive.get(), 0);
            // A second walk to the link asks and holds it again.
            no_follow_mount(ask(&mut a, "x"), "/w/x", "/w/x");
            assert_eq!(a.ask.count(Q::About, "/w/x"), 2);
            assert_eq!(a.ask.count(Q::Hold, "/w/x"), 2);
            // The end check asks nothing about it.
            assert_eq!(checked(&mut a), (true, Vec::new()));

            // A link whose number is that of a held record.
            let stage = two_paths();
            stage.holds("/w/CUR", &[lk(101, "r").no_follow()]);
            let mut a = stage.attempt(10);
            let (w, _) = at(a.walk("/w"), "/w", 0);
            let ask = |a: &mut Attempt<Double>, entry: &str| {
                if by_entry {
                    a.entry(&w, name(entry))
                } else {
                    a.walk(&format!("/w/{entry}"))
                }
            };
            at(ask(&mut a, "cur"), "/w/r", 1);
            no_follow_mount(ask(&mut a, "CUR"), "/w/CUR", "/w/CUR");
            assert_eq!(a.state, State::Open);
            assert_eq!((a.book.records.len(), a.book.by_path.len()), (1, 1));
            assert_eq!(a.ask.tokens.alive.get(), 1);
            no_follow_mount(ask(&mut a, "CUR"), "/w/CUR", "/w/CUR");
            assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 2);
            assert_eq!(checked(&mut a), (true, vec![asked(Q::About, "/w/cur")]));
        }
    }

    // Case 55 (Q1, Q2): what is refused before anything is asked.
    #[test]
    fn case_55_a_text_and_a_name_that_are_refused_ask_nothing() {
        let stage = Stage::new();
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        let before = a.ask.asked.len();
        for text in ["", "d/f", "./f"] {
            match error_of(a.walk(text)) {
                AttemptError::NotAbsolute { path } => assert_eq!(path, Path::new(text)),
                other => panic!("{text}: {other:?}"),
            }
        }
        io_error(a.walk("/a\0b"), "/a\0b", io::ErrorKind::InvalidInput);
        for given in ["", ".", "..", "a/b", "a\0"] {
            match error_of(a.entry(&w, name(given))) {
                AttemptError::NotAName { folder, name } => {
                    assert_eq!(folder, Path::new("/w"));
                    assert_eq!(name, OsStr::new(given));
                }
                other => panic!("{given:?}: {other:?}"),
            }
        }
        assert_eq!(a.ask.asked.len(), before);
        assert_eq!(a.state, State::Open);
    }

    // Case 56 (Q3, Q4, D12): the listing and the question whether a folder may be entered.
    #[test]
    fn case_56_a_listing_hands_on_names_and_errors_and_enter_asks_the_folder_mark() {
        let stage = Stage::new();
        stage
            .says("/", &[folder(0)])
            .says("/.", &[folder(0)])
            .says("/w/.", &[folder(1)]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        let (root, _) = at(a.walk("/"), "/", 0);

        a.ask.list = Box::new(|_, _| {
            let items: Vec<io::Result<OsString>> = vec![
                Ok(OsString::from("a")),
                Err(io::Error::from(io::ErrorKind::Other)),
                Ok(OsString::from("b")),
            ];
            Some(Ok(Box::new(items.into_iter()) as DoubleListing))
        });
        let before = a.ask.asked.len();
        let mut listing = match a.list(&w) {
            Ok(listing) => listing,
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(a.ask.asked[before..], [asked(Q::List, "/w")]);
        let item: Option<Result<OsString, AttemptError>> = listing.next();
        assert_eq!(item.unwrap().unwrap(), OsStr::new("a"));
        // An error of an item names the walked path of the folder, and the listing goes on.
        io_error(listing.next().unwrap(), "/w", io::ErrorKind::Other);
        assert_eq!(listing.next().unwrap().unwrap(), OsStr::new("b"));
        assert!(listing.next().is_none());
        assert_eq!(a.state, State::Open);

        // An error of the listing itself.
        a.ask.list = Box::new(|_, _| Some(Err(io::Error::from(io::ErrorKind::PermissionDenied))));
        io_error(a.list(&w), "/w", io::ErrorKind::PermissionDenied);
        // No answer has no special meaning for a listing.
        a.ask.list = Box::new(|_, _| Some(Err(io::Error::from(io::ErrorKind::InvalidInput))));
        io_error(a.list(&w), "/w", io::ErrorKind::InvalidInput);
        assert_eq!(a.ask.total(Q::List), 3);
        assert_eq!(a.state, State::Open);

        // `enter` asks the walked path with `/.` once.
        let before = a.ask.asked.len();
        a.enter(&w).unwrap();
        a.enter(&root).unwrap();
        assert_eq!(
            a.ask.asked[before..],
            [asked(Q::About, "/w/."), asked(Q::About, "/.")]
        );
        stage.says("/w/.", &[Said::Fails(io::ErrorKind::PermissionDenied)]);
        io_error(a.enter(&w), "/w", io::ErrorKind::PermissionDenied);
        // An answer that is none is asked again.
        stage.says(
            "/w/.",
            &[Said::Fails(io::ErrorKind::InvalidInput), folder(1)],
        );
        let before = a.ask.asked.len();
        a.enter(&w).unwrap();
        assert_eq!(a.ask.asked.len(), before + 2);
        assert_eq!(a.state, State::Open);
        assert_eq!(checked(&mut a), (true, Vec::new()));

        // The sixteenth makes the attempt out of date.
        stage.says("/w/.", &[Said::Fails(io::ErrorKind::InvalidInput)]);
        let mut a = stage.attempt(10);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        out_of_date(a.enter(&w), "/w");
        assert_eq!(a.ask.count(Q::About, "/w/."), 16);
        stays_out_of_date(&mut a, &w);
    }

    // Case 57 (section 4): the ten messages, and the types.
    #[test]
    fn case_57_the_ten_messages_and_the_five_types_that_are_send() {
        let path = || PathBuf::from("/p");
        let link = || PathBuf::from("/l");
        let texts = [
            (
                AttemptError::NotAbsolute {
                    path: PathBuf::from("d/f"),
                },
                "the path d/f does not start with /",
            ),
            (
                AttemptError::Io {
                    path: path(),
                    source: io::Error::from(io::ErrorKind::NotFound),
                },
                "cannot read the path /p",
            ),
            (
                AttemptError::TooManyLinks { path: path() },
                "more than 40 symbolic links on the path /p",
            ),
            (
                AttemptError::ForeignLink {
                    path: path(),
                    link: link(),
                    owner: 7,
                },
                "the symbolic link /l on the path /p is not followed: it belongs to the user with the id 7, and every user may write the folder that holds it",
            ),
            (
                AttemptError::UnreadableLink {
                    path: path(),
                    link: link(),
                },
                "the symbolic link /l on the path /p may not be read by the user of the process",
            ),
            (
                AttemptError::NoFollowMount {
                    path: path(),
                    link: link(),
                },
                "the symbolic link /l on the path /p is not followed: it lies on a mount with the option nosymfollow",
            ),
            (
                AttemptError::OutOfDate { path: path() },
                "a symbolic link changed during the attempt; the path /p was not answered",
            ),
            (
                AttemptError::TooManyKept {
                    path: path(),
                    bound: 3,
                },
                "more than 3 symbolic links were read in one attempt; the path /p was not answered",
            ),
            (
                AttemptError::NotAName {
                    folder: PathBuf::from("/d"),
                    name: OsString::from(".."),
                },
                "\"..\" is not the name of one entry of the folder /d",
            ),
            (
                AttemptError::OtherAttempt {
                    place: PathBuf::from("/d"),
                },
                "the place /d was given by another attempt",
            ),
        ];
        for (error, text) in &texts {
            assert_eq!(error.to_string(), *text);
        }
        let source = std::error::Error::source(&texts[1].0).unwrap();
        assert!(source.downcast_ref::<io::Error>().is_some());

        fn send<T: Send>() {}
        send::<WalkAttempt>();
        send::<Place>();
        send::<Found>();
        send::<Listing>();
        send::<AttemptError>();
        fn items<I: Iterator<Item = Result<OsString, AttemptError>>>() {}
        items::<Listing>();
    }

    // Case 58 (G1, G2, G3, H3): the public type on a real folder.
    #[test]
    fn case_58_the_public_attempt_on_a_real_folder_with_one_link() {
        use std::os::unix::fs::{MetadataExt, symlink};

        for replaced in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let c = std::fs::canonicalize(dir.path()).unwrap();
            let c = c.to_str().unwrap();
            std::fs::create_dir_all(format!("{c}/d")).unwrap();
            std::fs::write(format!("{c}/d/f"), b"abc").unwrap();
            symlink("d", format!("{c}/l")).unwrap();

            let mut a = WalkAttempt::new(10);
            let (place, found) = a.walk(&format!("{c}/l/f")).unwrap();
            assert_eq!(place.path(), Path::new(&format!("{c}/d/f")));
            assert_eq!(place.links(), 1);
            let real = std::fs::symlink_metadata(format!("{c}/d/f")).unwrap();
            assert!(found.is_file());
            assert_eq!(found.size, 3);
            assert_eq!(found.owner, crate::current_uid());
            assert_eq!((found.device, found.file_number), (real.dev(), real.ino()));
            assert_eq!(found.mode, real.mode() & 0o7777);
            assert_eq!(
                (found.modified_seconds, found.modified_nanoseconds),
                (real.mtime(), real.mtime_nsec())
            );
            assert_eq!(
                (found.changed_seconds, found.changed_nanoseconds),
                (real.ctime(), real.ctime_nsec())
            );

            let (top, found) = a.walk(c).unwrap();
            assert!(found.is_folder());
            let (folder, found) = a.entry(&top, name("l")).unwrap();
            assert_eq!(folder.path(), Path::new(&format!("{c}/d")));
            assert_eq!(folder.links(), 1);
            assert!(found.is_folder());
            let names: Vec<OsString> = a.list(&folder).unwrap().map(Result::unwrap).collect();
            assert_eq!(names, [OsString::from("f")]);
            a.enter(&folder).unwrap();
            let (_, found) = a.entry(&folder, name("f")).unwrap();
            assert!(found.is_file());
            io_error(
                a.entry(&folder, name("missing")),
                &format!("{c}/d/missing"),
                io::ErrorKind::NotFound,
            );

            if replaced {
                symlink("d", format!("{c}/l.next")).unwrap();
                std::fs::rename(format!("{c}/l.next"), format!("{c}/l")).unwrap();
            }
            assert_eq!(a.holds(), !replaced);
        }
    }

    // Case 59 (B2): a record keeps its text at the length of the text.
    #[test]
    fn case_59_a_record_keeps_its_text_in_as_many_bytes_as_the_text_has() {
        let stage = Stage::new();
        stage
            .fill(40)
            .says("/w/thirteen-0", &[link(600)])
            .holds("/w/thirteen-0", &[lk(600, ".//././target")])
            .says("/w/thirteen-1", &[link(601)])
            .holds("/w/thirteen-1", &[lk(601, ".//././target")]);
        let mut a = stage.attempt(100);
        at(a.walk("/w/thirteen-0"), "/w/target", 1);
        walk_fill(&mut a, 40);
        at(a.walk("/w/thirteen-1"), "/w/target", 1);
        for index in [0, 41] {
            let record = &a.book.records[index];
            assert_eq!(record.handle.is_some(), index == 0);
            // A boxed slice has no room beyond its length.
            let text: Box<[u8]> = record.text.clone();
            assert_eq!(text.len(), 13);
            assert_eq!(std::mem::size_of_val::<[u8]>(&record.text), 13);
        }
    }

    // Case 60 (R2, X1, D19): a late hold of a link that is not held is a hold that gave
    // nothing.
    #[test]
    fn case_60_a_late_hold_of_a_link_that_is_not_held_is_made_again() {
        let first: Date = (50, 5);
        // The forty-first link of an attempt, with this script of holds.
        let run = |names: u64, script: &[Plan]| {
            let stage = behind_forty(names);
            stage.holds("/w/cur", script);
            let mut a = stage.attempt(100);
            walk_fill(&mut a, 40);
            let answer = a.walk("/w/cur");
            (stage, a, answer)
        };

        // The question counts 1, and then 0: nothing differs, because what the question
        // counted is not read.
        for names in [1, 0] {
            // The text of the late hold leads nowhere that the world knows, and its mount
            // has `nosymfollow`: nothing of its answer is used.
            let (stage, mut a, answer) = run(
                names,
                &[
                    lk(500, "the-old-text").late().dated(first).no_follow(),
                    lk(500, "target"),
                ],
            );
            at(answer, "/w/target", 1);
            assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 2, "{names}");
            let record = &a.book.records[40];
            assert_eq!(&*record.text, b"target");
            assert_eq!(record.changed, DATE);
            assert!(record.handle.is_none());
            // The change date of the record is the one of the second hold: a later hold of
            // that number with that text and the date of the first hold is another link.
            stage
                .says("/w/CUR", &[link(500)])
                .holds("/w/CUR", &[lk(500, "target").dated(first)]);
            out_of_date(a.walk("/w/CUR"), "/w/CUR");
            assert_eq!(a.state, State::OutOfDate);
        }

        // 15 late holds in front: answered, with 16 holds.
        let mut script = vec![lk(500, "the-old-text").late(); 15];
        script.push(lk(500, "target"));
        let (_, a, answer) = run(1, &script);
        at(answer, "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 16);

        // 16: out of date.
        let mut script = vec![lk(500, "the-old-text").late(); 16];
        script.push(lk(500, "target"));
        let (_, a, answer) = run(1, &script);
        out_of_date(answer, "/w/cur");
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 16);
        assert_eq!(a.state, State::OutOfDate);

        // A hold that gives nothing, a late hold, and then an answer.
        let (_, a, answer) = run(
            1,
            &[
                Plan::Nothing,
                lk(500, "the-old-text").late(),
                lk(500, "target"),
            ],
        );
        at(answer, "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 3);

        // The two kinds count together towards the 16.
        let mut script = vec![Plan::Nothing; 8];
        script.extend(vec![lk(500, "the-old-text").late(); 8]);
        script.push(lk(500, "target"));
        let (_, a, answer) = run(1, &script);
        out_of_date(answer, "/w/cur");
        assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 16);

        // A second walked path whose hold gives the number of a record that is not held:
        // late, with the text and the change date of the record, and then once more with
        // the link count 1.
        let (stage, mut a, answer) = run(1, &[lk(500, "target")]);
        at(answer, "/w/target", 1);
        stage.says("/w/CUR", &[link(500)]).holds(
            "/w/CUR",
            &[lk(500, "target").late(), lk(500, "target"), Plan::NotALink],
        );
        at(a.walk("/w/CUR"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 2);
        assert_eq!(a.book.records.len(), 41);
        assert_eq!(a.book.by_path.len(), 42);
        assert_eq!(a.state, State::Open);
    }

    // Case 61 (K4): in the walk of one path a hold with the link count 0 is the answer.
    #[test]
    fn case_61_the_walk_of_one_path_takes_a_hold_with_the_link_count_0_as_its_answer() {
        for names in [1, 0] {
            let stage = Stage::new();
            stage.says("/w/cur", &[link_counting(101, names)]).holds(
                "/w/cur",
                &[lk(101, "target").late(), lk(101, "a-second-hold")],
            );

            let mut double = stage.double();
            let walked = walk_with(&mut double, "/w/cur").unwrap();
            assert_eq!(walked.path(), Path::new("/w/target"));
            assert_eq!(walked.links(), 1);
            assert_eq!(double.count(Q::Hold, "/w/cur"), 1, "{names}");

            stage.holds(
                "/w/cur",
                &[lk(101, "target").late(), lk(101, "a-second-hold")],
            );
            let mut double = stage.double();
            double.open = Box::new(|path, _| {
                Some(Err(OpenError::Io {
                    path: owned_path(path.to_vec()),
                    source: io::Error::from(io::ErrorKind::PermissionDenied),
                }))
            });
            match open_with(&mut double, "/w/cur") {
                Err(WalkError::Io { source, .. }) => {
                    assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
                }
                Err(other) => panic!("{other:?}"),
                Ok(_) => panic!("the double opened a file"),
            }
            assert_eq!(double.count(Q::Hold, "/w/cur"), 1, "{names}");
            // The text of that one hold was followed.
            assert_eq!(double.count(Q::Open, "/w/target"), 1);
        }
    }

    // Case 62 (X3, G1): a link of another user at the last part keeps its record.
    #[test]
    fn case_62_a_foreign_link_is_refused_and_its_record_is_kept() {
        for by_entry in [false, true] {
            for replaced in [false, true] {
                let stage = Stage::new();
                stage
                    .says(
                        "/w/pub",
                        &[Said::Is(About {
                            owner: 2000,
                            ..about(Kind::Other(EntryKind::Folder), 0o041_777, 40)
                        })],
                    )
                    .says("/w/pub/l", &[link(101)])
                    .holds("/w/pub/l", &[lk(101, "x").owned(3000)])
                    .says("/w/pub/f", &[file(41)]);
                let mut a = stage.attempt(10);
                let (public, _) = at(a.walk("/w/pub"), "/w/pub", 0);
                let ask = |a: &mut Attempt<Double>| {
                    if by_entry {
                        a.entry(&public, name("l"))
                    } else {
                        a.walk("/w/pub/l")
                    }
                };
                for _ in 0..2 {
                    match error_of(ask(&mut a)) {
                        AttemptError::ForeignLink { path, link, owner } => {
                            assert_eq!(path, Path::new("/w/pub/l"));
                            assert_eq!(link, Path::new("/w/pub/l"));
                            assert_eq!(owner, 3000);
                        }
                        other => panic!("{other:?}"),
                    }
                }
                // The record is kept: the second walk made no hold.
                assert_eq!(a.ask.count(Q::Hold, "/w/pub/l"), 1);
                assert_eq!(a.ask.count(Q::About, "/w/pub/l"), 1);
                assert_eq!(a.state, State::Open);
                at(a.entry(&public, name("f")), "/w/pub/f", 0);

                if replaced {
                    stage.says("/w/pub/l", &[link(999)]);
                }
                let (holds, questions) = checked(&mut a);
                assert_eq!(holds, !replaced);
                assert_eq!(questions, [asked(Q::About, "/w/pub/l")]);
            }
        }
    }

    // Case 63 (X3, G1): a link that may not be read leaves no record.
    #[test]
    fn case_63_a_link_that_may_not_be_read_is_refused_and_leaves_no_record() {
        for by_entry in [false, true] {
            let stage = Stage::new();
            stage
                .says("/w/x", &[link(101)])
                .holds("/w/x", &[Plan::NotOpened(io::ErrorKind::PermissionDenied)]);
            let mut a = stage.attempt(10);
            let (w, _) = at(a.walk("/w"), "/w", 0);
            for round in 1..=2 {
                let answer = if by_entry {
                    a.entry(&w, name("x"))
                } else {
                    a.walk("/w/x")
                };
                match error_of(answer) {
                    AttemptError::UnreadableLink { path, link } => {
                        assert_eq!(path, Path::new("/w/x"));
                        assert_eq!(link, Path::new("/w/x"));
                    }
                    other => panic!("{other:?}"),
                }
                // Every walk to it asks and opens again.
                assert_eq!(a.ask.count(Q::Hold, "/w/x"), round);
            }
            assert_eq!(a.state, State::Open);
            assert!(a.book.records.is_empty() && a.book.by_path.is_empty());
            assert_eq!(checked(&mut a), (true, Vec::new()));
        }
    }

    // Case 64 (Q8, Q5, X3): a place belongs to its attempt.
    #[test]
    fn case_64_a_place_of_another_attempt_is_refused_and_nothing_is_asked() {
        let stage = Stage::new();
        stage.says("/w/.", &[folder(1)]);
        let mut first = stage.attempt(10);
        let mut second = stage.attempt(10);
        let (theirs, _) = at(first.walk("/w"), "/w", 0);
        let (mine, _) = at(second.walk("/w"), "/w", 0);
        assert_ne!(theirs, mine);
        assert_eq!(theirs, theirs.clone());

        let refused = |second: &mut Attempt<Double>, theirs: &Place| {
            let before = second.ask.asked.len();
            other_attempt(second.entry(theirs, name("target")), "/w");
            // The place is judged before the name.
            other_attempt(second.entry(theirs, name("..")), "/w");
            other_attempt(second.list(theirs), "/w");
            other_attempt(second.enter(theirs), "/w");
            assert_eq!(second.ask.asked.len(), before);
            assert!(second.book.records.is_empty());
            assert_eq!(second.state, State::Open);
        };
        // While the first attempt is alive, after its end check, and after it was dropped.
        refused(&mut second, &theirs);
        assert!(first.check());
        refused(&mut second, &theirs);
        drop(first);
        refused(&mut second, &theirs);

        // A place of its own is asked as usual, and so is a clone of it.
        at(second.entry(&mine, name("target")), "/w/target", 0);
        second.enter(&mine.clone()).unwrap();

        // No later attempt takes the kept place.
        for _ in 0..1000 {
            let mut later = stage.attempt(10);
            other_attempt(later.enter(&theirs), "/w");
            assert!(later.ask.asked.is_empty());
        }
        assert!(second.check());
    }

    // Case 65 (R2, R3, H5, D16): a late hold of a link that is held, or will be, is used.
    #[test]
    fn case_65_a_late_hold_of_a_link_that_is_held_is_the_answer_of_the_old_link() {
        // The first link of an attempt. What the question about the entry counted changes
        // nothing.
        for names in [1, 0] {
            let stage = Stage::new();
            stage
                .says("/w/cur", &[link_counting(101, names)])
                .holds(
                    "/w/cur",
                    &[lk(101, "target").late(), lk(101, "a-second-hold")],
                )
                .says("/w/CUR", &[link_counting(101, names)])
                .holds("/w/CUR", &[lk(101, "another-text").late(), Plan::NotALink]);
            let mut a = stage.attempt(10);
            at(a.walk("/w/cur"), "/w/target", 1);
            // One hold: the late hold is used, and the record is held.
            assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 1, "{names}");
            assert_eq!(a.ask.tokens.alive.get(), 1);
            assert!(a.book.records[0].handle.is_some());
            assert_eq!(&*a.book.records[0].text, b"target");

            // A second walked path whose hold gives the number of that held record, late
            // and with another text: one hold, and the record is the answer.
            at(a.walk("/w/CUR"), "/w/target", 1);
            assert_eq!(a.ask.count(Q::Hold, "/w/CUR"), 1, "{names}");
            assert_eq!(a.state, State::Open);
            assert_eq!(a.book.records.len(), 1);
            assert_eq!(a.ask.tokens.alive.get(), 1);

            // At the end check each held record is asked by its path, and holds when the
            // path gives its number.
            let (holds, questions) = checked(&mut a);
            assert!(holds);
            assert_eq!(
                questions,
                [asked(Q::About, "/w/cur"), asked(Q::About, "/w/CUR")]
            );

            // The mount is judged for a late hold that is used.
            stage.holds(
                "/w/cur",
                &[lk(101, "target").late().no_follow(), lk(101, "target")],
            );
            let mut a = stage.attempt(10);
            no_follow_mount(a.walk("/w/cur"), "/w/cur", "/w/cur");
            assert_eq!(a.ask.count(Q::Hold, "/w/cur"), 1);
        }

        // The fortieth and the forty-first link of one attempt, each with a late first
        // hold; the question about the forty-first counts 0.
        let stage = Stage::new();
        stage
            .fill(39)
            .says("/w/fortieth", &[link(300)])
            .holds(
                "/w/fortieth",
                &[lk(300, "target").late(), lk(300, "a-second-hold")],
            )
            .says("/w/forty-first", &[link_counting(301, 0)])
            .holds(
                "/w/forty-first",
                &[lk(301, "the-old-text").late(), lk(301, "target")],
            );
        let mut a = stage.attempt(100);
        walk_fill(&mut a, 39);
        at(a.walk("/w/fortieth"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/fortieth"), 1);
        assert_eq!(a.ask.tokens.alive.get(), 40);
        at(a.walk("/w/forty-first"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/forty-first"), 2);
        assert_eq!(a.ask.tokens.alive.get(), 40);
        assert!(a.book.records[39].handle.is_some());
        assert!(a.book.records[40].handle.is_none());
        let (holds, questions) = checked(&mut a);
        assert!(holds);
        assert_eq!(
            questions[39..],
            [
                asked(Q::About, "/w/fortieth"),
                asked(Q::Hold, "/w/forty-first")
            ]
        );
    }

    /// A world with the folder `/w`, the file `/w/target`, 40 links `/w/z0` to `/w/z39` on
    /// a device on which every question about a link and every handle of a link gives the
    /// link count 0, one more link `/w/z-new` there, and a link `/w/n` on a device whose
    /// links count 1.
    fn counting_zero() -> Stage {
        const Z: u64 = 9;
        let on_z = |id: u64| {
            Said::Is(About {
                id: (Z, id),
                names: 0,
                ..about(Kind::Link, 0o120_777, id)
            })
        };
        let stage = Stage::new();
        for i in 0..40_u64 {
            let path = format!("/w/z{i}");
            stage
                .says(&path, &[on_z(700 + i)])
                .holds(&path, &[lk(700 + i, "target").on(Z).late()]);
        }
        stage
            .says("/w/z-again", &[on_z(707)])
            .holds("/w/z-again", &[lk(707, "target").on(Z).late()])
            .says("/w/z-new", &[on_z(800)])
            .holds("/w/z-new", &[lk(800, "target").on(Z).late()])
            .says("/w/n", &[link(900)])
            .holds("/w/n", &[lk(900, "target")]);
        stage
    }

    // Case 66 (R2, C2, X1, G4, D19): a file system whose links count 0 while they are at
    // rest.
    #[test]
    fn case_66_on_a_file_system_whose_links_count_0_at_rest_only_held_links_are_read() {
        let walk_forty = |a: &mut Attempt<Double>| {
            for i in 0..40 {
                let path = format!("/w/z{i}");
                at(a.walk(&path), "/w/target", 1);
                // Each link is answered after one hold, and its record is held.
                assert_eq!(a.ask.count(Q::Hold, &path), 1);
                assert_eq!(a.ask.tokens.alive.get(), i + 1);
            }
        };
        let forty: Vec<(Q, Vec<u8>)> = (0..40)
            .map(|i| asked(Q::About, &format!("/w/z{i}")))
            .collect();

        // Part 1: the first 40 links are read there as everywhere.
        let stage = counting_zero();
        let mut a = stage.attempt(100);
        walk_forty(&mut a);
        assert_eq!(checked(&mut a), (true, forty.clone()));

        // Part 2.
        let mut a = stage.attempt(100);
        let (w, _) = at(a.walk("/w"), "/w", 0);
        walk_forty(&mut a);
        // A second walked path whose hold gives the number of a held record.
        at(a.walk("/w/z-again"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/z-again"), 1);
        // A link of the other device that is new to the attempt: its record is not held.
        at(a.walk("/w/n"), "/w/target", 1);
        assert_eq!(a.ask.count(Q::Hold, "/w/n"), 1);
        assert_eq!(a.book.records.len(), 41);
        assert_eq!(a.ask.tokens.alive.get(), 40);
        // A link of the device whose number no record has: every hold is late.
        out_of_date(a.walk("/w/z-new"), "/w/z-new");
        assert_eq!(a.ask.count(Q::Hold, "/w/z-new"), 16);
        stays_out_of_date(&mut a, &w);

        // Part 3.
        let mut a = stage.attempt(100);
        walk_forty(&mut a);
        at(a.walk("/w/n"), "/w/target", 1);
        let mut expected = forty;
        expected.push(asked(Q::Hold, "/w/n"));
        assert_eq!(checked(&mut a), (true, expected));
    }
}
