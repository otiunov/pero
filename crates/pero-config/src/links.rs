//! The open of a file, the scan of a space folder and the lookup of a working directory,
//! whose paths may lead through symbolic links that are replaced while the daemon runs, such
//! as the `current` link of a deploy.
//!
//! The system is never asked to follow a symbolic link here. The walk asks every part of the
//! path for the text of a link, puts that text in the place of the part, and ends with a
//! path that holds no link. One look says what that path names, and only a regular file is
//! opened, without waiting and with a link at the last part refused. So a link that is
//! replaced by a rename during the call gives the file of its old target or of its new one,
//! whole, and never a file that the path named at neither time.
//!
//! The paths are absolute, as the configuration and the scan give them: the walk starts at
//! the root, and a text that does not start with `/` is read from there too. A text is
//! handled as bytes, as the system takes it.
//!
//! An error from the question for the text never makes an entry a part of the path. When
//! the system gives no text (an error of the kind `InvalidInput`), the walk asks the entry
//! itself what it is, and only an entry that is no symbolic link becomes a part. A link
//! without a text is asked for its text again, in place, at most 16 times in all;
//! then the attempt is out of date. Task 139-config-links-macos-26 added this, because on
//! macOS 26 the question for the text of a link that was being replaced by a rename
//! sometimes gave that error, and a link that is taken for a part is followed by the
//! system.
//!
//! A scan and a lookup ask many questions, so they are made of attempts (task
//! 137-config-scan-links). An [`Attempt`] keeps one text for every link that any of its
//! walks read, asks about an entry below the path that it walked and never from the given
//! text again, and at its end reads every kept link once more: a text that changed throws
//! the attempt away. [`settle`] makes at most two attempts and then refuses. The scan and
//! the lookup get places from here and never a walked path.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use pero_platform::{EntryKind, LastLink, OpenError, OpenedFile};

use crate::error::one_line;

/// The most link texts that one walk reads or uses again.
const MAX_LINKS: usize = 40;
/// The most questions for the text of one entry in one step of a walk.
const MAX_TEXT_ASKS: usize = 16;
/// The sticky bit of a folder.
const STICKY: u32 = 0o1000;
/// The write bit for others.
const OTHERS_WRITE: u32 = 0o002;
/// The text of the error for a walk that passed [`MAX_LINKS`].
const TOO_MANY: &str = "more than 40 symbolic links on the path";
/// The text of the error for a second attempt that ended as out of date.
const MOVED: &str = "a symbolic link took the place of a part of the path while it was read";
/// The text of the refusal of a scan or of a lookup whose two attempts were both out of
/// date.
const CHANGED: &str = "a symbolic link changed during each of the two attempts to read it";

/// Why no file was opened.
#[derive(Debug)]
pub(crate) enum Refused {
    /// A question or the open failed, or the walk gave up: too many links, a path that had
    /// changed again at the second attempt, a link of another user at the last part in a
    /// folder that every user may write, or a link that may not be read.
    Io(io::Error),
    /// The path names something that is not a regular file.
    NotAFile,
}

/// Opens the regular file that `path` names, for reading and without waiting. The symbolic
/// links of the path are read here and never followed by the system.
///
/// One attempt is the walk, the look and the open. A second attempt is made, at once and
/// from the given path again, in two cases: the first met a symbolic link where the walk
/// had found none, or it ended with `NotFound` after its walk had read a link, which is
/// what a target looks like that was removed right after its link was moved. There is never
/// a third attempt.
pub(crate) fn open_file(path: &str) -> Result<OpenedFile, Refused> {
    open_with(&mut System, path.as_bytes())
}

/// [`open_file`] with the questions of `ask`.
fn open_with(ask: &mut impl Ask, path: &[u8]) -> Result<OpenedFile, Refused> {
    twice(|| attempt(ask, path))
}

/// What the walk and an attempt ask, as a value that a test can replace: the text of a
/// link, what an entry is without following it, the names in a folder, and the user of the
/// process.
pub(crate) trait Ask {
    /// The names of the entries of a folder, as bytes, one by one as the listing gives
    /// them.
    type Names: Iterator<Item = io::Result<Vec<u8>>>;

    /// The text of the symbolic link at `entry`. An error of the kind `InvalidInput` says
    /// that the system gave no text: the entry may be no link, or a link whose text did
    /// not come, and only [`Ask::about`] tells the two apart.
    fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>>;
    /// What `entry` is; a link at its last part is not followed.
    fn about(&mut self, entry: &[u8]) -> io::Result<About>;
    /// The effective user id of the process.
    fn user(&mut self) -> u32;
    /// Lists the folder at `folder`, a walked path.
    fn list(&mut self, folder: &[u8]) -> io::Result<Self::Names>;
}

/// What the system says of an entry: its kind, its mode, its owner, and what a stamp is
/// made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct About {
    kind: Kind,
    mode: u32,
    owner: u32,
    stamp: Stamp,
}

/// The kinds of an entry that an attempt tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
    /// A folder.
    Folder,
    /// A named pipe, a socket, a device or anything else. A test may stage a folder as
    /// this where only its mode and its owner are asked.
    Other,
}

/// The five things that the system says about a file and that a stamp is made of: the
/// device, the file number, the size, the modification date and the change date.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub(crate) device: u64,
    pub(crate) file_number: u64,
    pub(crate) size: u64,
    pub(crate) modified_seconds: i64,
    pub(crate) modified_nanoseconds: i64,
    pub(crate) changed_seconds: i64,
    pub(crate) changed_nanoseconds: i64,
}

/// The questions as the system answers them.
pub(crate) struct System;

/// The listing of a folder by the system, as names.
pub(crate) struct Listed(fs::ReadDir);

impl Iterator for Listed {
    type Item = io::Result<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.0.next()?;
        Some(entry.map(|entry| entry.file_name().into_vec()))
    }
}

impl Ask for System {
    type Names = Listed;

    fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
        fs::read_link(as_path(entry)).map(|text| text.into_os_string().into_vec())
    }

    fn about(&mut self, entry: &[u8]) -> io::Result<About> {
        let about = fs::symlink_metadata(as_path(entry))?;
        let kind = if about.file_type().is_symlink() {
            Kind::Link
        } else if about.is_file() {
            Kind::File
        } else if about.is_dir() {
            Kind::Folder
        } else {
            Kind::Other
        };
        Ok(About {
            kind,
            mode: about.mode(),
            owner: about.uid(),
            stamp: Stamp {
                device: about.dev(),
                file_number: about.ino(),
                size: about.size(),
                modified_seconds: about.mtime(),
                modified_nanoseconds: about.mtime_nsec(),
                changed_seconds: about.ctime(),
                changed_nanoseconds: about.ctime_nsec(),
            },
        })
    }

    fn user(&mut self) -> u32 {
        pero_platform::current_uid()
    }

    fn list(&mut self, folder: &[u8]) -> io::Result<Listed> {
        fs::read_dir(as_path(folder)).map(Listed)
    }
}

fn as_path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

/// One part of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    /// A name of an entry.
    Name(Vec<u8>),
    /// The part `..`.
    Up,
    /// The folder mark: the text ends with `/` or with the part `.`, so it asks for a
    /// folder.
    Mark,
}

/// The parts of a text: what stands between its `/` characters, without the empty parts and
/// the parts `.`, and with the folder mark at the end of a text that ends with `/` or with
/// the part `.`.
fn parts(text: &[u8]) -> Vec<Part> {
    let mut parts: Vec<Part> = text
        .split(|byte| *byte == b'/')
        .filter(|part| !part.is_empty() && *part != b".")
        .map(|part| {
            if part == b".." {
                Part::Up
            } else {
                Part::Name(part.to_vec())
            }
        })
        .collect();
    let last = text.rsplit(|byte| *byte == b'/').next().unwrap_or_default();
    if !text.is_empty() && (last.is_empty() || last == b".") {
        parts.push(Part::Mark);
    }
    parts
}

/// Whether a link is at the last part: nothing is still to go behind it but folder marks.
fn at_last_part<'a>(rest: impl IntoIterator<Item = &'a Part>) -> bool {
    rest.into_iter().all(|part| *part == Part::Mark)
}

/// Whether every user may write the folder while only the owner of an entry may replace it:
/// the mode has the sticky bit and the write bit for others.
fn shared(folder_mode: u32) -> bool {
    folder_mode & STICKY != 0 && folder_mode & OTHERS_WRITE != 0
}

/// Whether a link at the last part is followed: always in a folder that is not shared, and
/// in a shared one when the link belongs to the user of the process or to the owner of the
/// folder.
fn followed(folder_mode: u32, folder_owner: u32, link_owner: u32, user: u32) -> bool {
    !shared(folder_mode) || link_owner == user || link_owner == folder_owner
}

/// A walked path for a message: lossy UTF-8, with control characters replaced.
fn shown(entry: &[u8]) -> String {
    one_line(&String::from_utf8_lossy(entry))
}

/// The error for a link of another user at the last part, in a shared folder.
fn foreign_link(entry: &[u8], owner: u32) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!(
            "the symbolic link {} is not followed: it belongs to the user with the id {owner}, and every user may write the folder that holds it",
            shown(entry)
        ),
    )
}

/// The error for a link whose text the user of the process may not read.
fn unreadable_link(entry: &[u8]) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!(
            "the symbolic link {} may not be read by the user of the daemon",
            shown(entry)
        ),
    )
}

/// How a step of the open of a file ends when it gives nothing to go on with.
#[derive(Debug)]
enum Stop {
    /// A question or the open failed, or the walk gave up.
    Io(io::Error),
    /// The path names something that is not a regular file.
    NotAFile,
    /// A symbolic link stands where the walk had found none.
    OutOfDate,
}

impl From<Halt> for Stop {
    fn from(halt: Halt) -> Stop {
        match halt {
            Halt::Io(error) => Stop::Io(error),
            Halt::OutOfDate => Stop::OutOfDate,
            // One walk keeps at most 41 texts, the one that ended it among them, so a walk
            // of its own that could keep no more has passed the bound of the links.
            Halt::Full => Stop::Io(io::Error::other(TOO_MANY)),
        }
    }
}

/// Why a walk, or a question of an attempt, has no answer.
#[derive(Debug)]
pub(crate) enum Halt {
    /// A question failed, or the walk gave up: too many links, a link of another user at
    /// the last part in a folder that every user may write, or a link that may not be
    /// read.
    Io(io::Error),
    /// A link came where the walk saw none, or went where it read one.
    OutOfDate,
    /// The text of one link more would not fit into what the attempt may keep.
    Full,
}

/// A path without a symbolic link, and the number of link texts that the walk read or used
/// again to get there.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Walked {
    path: Vec<u8>,
    links: usize,
}

/// A walk that did not reach its end, with the count of links at that moment.
#[derive(Debug)]
struct Stopped {
    why: Halt,
    links: usize,
}

/// The texts of the links that were read, each under the walked path of its link, and the
/// most of them that may be kept.
struct Kept {
    texts: BTreeMap<Vec<u8>, Vec<u8>>,
    bound: usize,
}

impl Kept {
    fn new(bound: usize) -> Kept {
        Kept {
            texts: BTreeMap::new(),
            bound,
        }
    }

    /// Keeps the text that the system gave for a link. False when as many texts are kept
    /// as may be: the text is not kept then.
    fn keep(&mut self, link: Vec<u8>, text: Vec<u8>) -> bool {
        if self.texts.len() >= self.bound {
            return false;
        }
        self.texts.insert(link, text);
        true
    }
}

/// The walked path with one name added.
fn with_name(walked: &[u8], name: &[u8]) -> Vec<u8> {
    let mut entry = walked.to_vec();
    if entry.last() != Some(&b'/') {
        entry.push(b'/');
    }
    entry.extend_from_slice(name);
    entry
}

/// Takes the last name of a walked path away. The root stays the root.
fn without_last_name(walked: &mut Vec<u8>) {
    let cut = walked.iter().rposition(|byte| *byte == b'/').unwrap_or(0);
    walked.truncate(cut.max(1));
}

/// Resolves the symbolic links of `path` and opens nothing: one walk from the root, with
/// kept texts of its own.
fn walk(ask: &mut impl Ask, path: &[u8]) -> Result<Walked, Stopped> {
    let root = Walked {
        path: b"/".to_vec(),
        links: 0,
    };
    // A walk ends by its count before it reads a 42nd text.
    let mut kept = Kept::new(MAX_LINKS + 1);
    walk_from(ask, root, parts(path).into(), &mut kept)
}

/// Walks the parts `rest` from the walked path of `start`, and goes on from its count of
/// links.
///
/// Every question names the walked path, in which no part was a link when it was asked, and
/// at most one part more. A link is asked for its text once: the text is kept by the bytes
/// of the walked path of the link and taken from there when a walk with the same kept texts
/// comes to that link again, so there is one text for one link. A text is kept when the
/// system gives it, before it is counted.
///
/// An error from the question for the text does not make an entry a part of the walked
/// path. After an error of the kind `InvalidInput` the entry is asked itself: an error of
/// that question ends the walk, an entry that is no symbolic link is added as a part, and
/// a link is asked for its text again, with nothing kept and nothing counted. When the
/// answer number [`MAX_TEXT_ASKS`] for one entry is such an error for a link too, the walk
/// ends as out of date. Task 139-config-links-macos-26 added this, because on macOS 26 the
/// question for the text of a link that was being replaced by a rename sometimes gave that
/// error, and the system follows a link that was added as a part.
fn walk_from(
    ask: &mut impl Ask,
    start: Walked,
    mut rest: VecDeque<Part>,
    kept: &mut Kept,
) -> Result<Walked, Stopped> {
    let Walked {
        path: mut walked,
        mut links,
    } = start;

    while let Some(part) = rest.pop_front() {
        let stopped = |why| Stopped { why, links };
        let name = match part {
            Part::Name(name) => name,
            Part::Up | Part::Mark => {
                if walked != b"/" {
                    // The walked path must name a folder that may be searched.
                    match ask.text(&with_name(&walked, b".")) {
                        Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                            return Err(stopped(Halt::Io(error)));
                        }
                        _ => {}
                    }
                    if part == Part::Up {
                        without_last_name(&mut walked);
                    }
                }
                continue;
            }
        };
        let entry = with_name(&walked, &name);
        let known = kept.texts.get(&entry).cloned();
        // The text of the entry when it is a link, and nothing when it is none.
        let text = match known {
            Some(text) => Some(text),
            None => {
                let mut asks = 0;
                loop {
                    asks += 1;
                    match ask.text(&entry) {
                        Ok(text) => {
                            if !kept.keep(entry.clone(), text.clone()) {
                                return Err(stopped(Halt::Full));
                            }
                            break Some(text);
                        }
                        Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                            // The system gave no text. That alone does not say that the
                            // entry is no link, so the entry is asked itself.
                            match ask.about(&entry) {
                                Err(error) => return Err(stopped(Halt::Io(error))),
                                Ok(about) if about.kind != Kind::Link => break None,
                                // A link whose text did not come: asked again, in place.
                                Ok(_) if asks < MAX_TEXT_ASKS => {}
                                Ok(_) => return Err(stopped(Halt::OutOfDate)),
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                            // Either a folder of the walked path may not be searched, or
                            // the entry is a link whose text may not be read.
                            let why = match ask.about(&entry) {
                                Ok(about) if about.kind == Kind::Link => unreadable_link(&entry),
                                _ => error,
                            };
                            return Err(stopped(Halt::Io(why)));
                        }
                        Err(error) => return Err(stopped(Halt::Io(error))),
                    }
                }
            }
        };
        let Some(text) = text else {
            // The entry itself said that it is no symbolic link.
            walked = entry;
            continue;
        };

        if at_last_part(&rest) {
            let folder = ask
                .about(&walked)
                .map_err(|error| stopped(Halt::Io(error)))?;
            if shared(folder.mode) {
                let link = ask
                    .about(&entry)
                    .map_err(|error| stopped(Halt::Io(error)))?;
                if link.kind != Kind::Link {
                    return Err(stopped(Halt::OutOfDate));
                }
                if !followed(folder.mode, folder.owner, link.owner, ask.user()) {
                    return Err(stopped(Halt::Io(foreign_link(&entry, link.owner))));
                }
            }
        }
        links += 1;
        if links > MAX_LINKS {
            return Err(Stopped {
                why: Halt::Io(io::Error::other(TOO_MANY)),
                links,
            });
        }
        if text.is_empty() {
            return Err(Stopped {
                why: Halt::Io(io::ErrorKind::NotFound.into()),
                links,
            });
        }
        if text.first() == Some(&b'/') {
            walked = b"/".to_vec();
        }
        for part in parts(&text).into_iter().rev() {
            rest.push_front(part);
        }
    }
    Ok(Walked {
        path: walked,
        links,
    })
}

/// Asks once what the walked path names, and opens nothing. Only a regular file goes on.
fn look(ask: &mut impl Ask, walked: &[u8]) -> Result<(), Stop> {
    match ask.about(walked).map_err(Stop::Io)?.kind {
        Kind::File => Ok(()),
        Kind::Link => Err(Stop::OutOfDate),
        Kind::Folder | Kind::Other => Err(Stop::NotAFile),
    }
}

/// Opens the walked path without waiting. A link at its last part is not followed: it came
/// after the walk asked.
fn open_step(walked: &[u8]) -> Result<OpenedFile, Stop> {
    match pero_platform::open_regular(as_path(walked), LastLink::Refuse) {
        Ok(opened) => Ok(opened),
        Err(OpenError::NotRegular {
            kind: EntryKind::Link,
            ..
        }) => Err(Stop::OutOfDate),
        Err(OpenError::NotRegular { .. }) => Err(Stop::NotAFile),
        Err(OpenError::Io { source, .. }) => Err(Stop::Io(source)),
    }
}

/// What one attempt of an open gave, and the number of link texts that its walk read or
/// used again.
struct Tried<T> {
    result: Result<T, Stop>,
    links: usize,
}

/// One attempt of an open: the walk, the look and the open.
fn attempt(ask: &mut impl Ask, path: &[u8]) -> Tried<OpenedFile> {
    match walk(ask, path) {
        Ok(walked) => Tried {
            result: look(ask, &walked.path).and_then(|()| open_step(&walked.path)),
            links: walked.links,
        },
        Err(stopped) => Tried {
            result: Err(stopped.why.into()),
            links: stopped.links,
        },
    }
}

/// Makes one attempt, and a second one when the first ended as out of date or with
/// `NotFound` after at least one link. The second attempt alone decides then.
fn twice<T>(mut attempt: impl FnMut() -> Tried<T>) -> Result<T, Refused> {
    let first = attempt();
    let again = match &first.result {
        Err(Stop::OutOfDate) => true,
        Err(Stop::Io(error)) => error.kind() == io::ErrorKind::NotFound && first.links > 0,
        Ok(_) | Err(Stop::NotAFile) => false,
    };
    let last = if again { attempt() } else { first };
    match last.result {
        Ok(file) => Ok(file),
        Err(Stop::Io(error)) => Err(Refused::Io(error)),
        Err(Stop::NotAFile) => Err(Refused::NotAFile),
        Err(Stop::OutOfDate) => Err(Refused::Io(io::Error::other(MOVED))),
    }
}

/// A walked path and the number of link texts used on the way to it. Nothing outside this
/// module reads what is in it.
#[derive(Debug)]
pub(crate) struct Place(Walked);

/// What a place names: its kind and what a stamp is made of. It is never a symbolic link.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Named {
    kind: Kind,
    stamp: Stamp,
}

impl Named {
    fn of(about: About) -> Named {
        Named {
            kind: about.kind,
            stamp: about.stamp,
        }
    }

    /// Whether the place names a folder.
    pub(crate) fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }

    /// Whether the place names a regular file.
    pub(crate) fn is_file(&self) -> bool {
        self.kind == Kind::File
    }

    /// What a stamp of the entry is made of.
    pub(crate) fn stamp(&self) -> Stamp {
        self.stamp
    }
}

/// An attempt that found a link changed under it: nothing of what it found is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OutOfDate;

/// One attempt of a scan or of a lookup. It keeps the text of every link that any of its
/// walks read, so the whole attempt has one text for one link, and it keeps at most as
/// many texts as its bound says.
pub(crate) struct Attempt<'a, A: Ask> {
    ask: &'a mut A,
    kept: Kept,
}

impl<'a, A: Ask> Attempt<'a, A> {
    /// An attempt that has kept nothing.
    fn new(ask: &'a mut A, bound: usize) -> Attempt<'a, A> {
        Attempt {
            ask,
            kept: Kept::new(bound),
        }
    }

    /// Walks an absolute text from the root and looks at what it names.
    pub(crate) fn path(&mut self, text: &[u8]) -> Result<(Place, Named), Halt> {
        let root = Walked {
            path: b"/".to_vec(),
            links: 0,
        };
        self.walk_and_look(root, parts(text).into())
    }

    /// What the entry `name` of the folder at `place` names. An entry that is no link
    /// costs one question. A link is walked from the place of its folder, with the count
    /// of that place, and it is at the last part of its question.
    pub(crate) fn entry(&mut self, place: &Place, name: &[u8]) -> Result<(Place, Named), Halt> {
        let entry = with_name(&place.0.path, name);
        if !self.kept.texts.contains_key(&entry) {
            let about = self.ask.about(&entry).map_err(Halt::Io)?;
            if about.kind != Kind::Link {
                let at = Walked {
                    path: entry,
                    links: place.0.links,
                };
                return Ok((Place(at), Named::of(about)));
            }
        }
        self.walk_and_look(place.0.clone(), VecDeque::from([Part::Name(name.to_vec())]))
    }

    /// A walk with the kept texts of the attempt, and one look at the place where it
    /// ends. A link there came after the walk asked: the attempt is out of date.
    fn walk_and_look(
        &mut self,
        start: Walked,
        rest: VecDeque<Part>,
    ) -> Result<(Place, Named), Halt> {
        let walked =
            walk_from(self.ask, start, rest, &mut self.kept).map_err(|stopped| stopped.why)?;
        let about = self.ask.about(&walked.path).map_err(Halt::Io)?;
        if about.kind == Kind::Link {
            return Err(Halt::OutOfDate);
        }
        Ok((Place(walked), Named::of(about)))
    }

    /// The names of the entries of the folder at `place`, as the listing gives them.
    pub(crate) fn list(&mut self, place: &Place) -> io::Result<A::Names> {
        self.ask.list(&place.0.path)
    }

    /// Whether the user of the process may enter the folder at `place`: the question for
    /// the text of its own entry `.`, which the system answers with "no link" only when
    /// the folder may be searched.
    pub(crate) fn enter(&mut self, place: &Place) -> io::Result<()> {
        match self.ask.text(&with_name(&place.0.path, b".")) {
            Err(error) if error.kind() != io::ErrorKind::InvalidInput => Err(error),
            _ => Ok(()),
        }
    }

    /// The end check: whether every link that the attempt read still has the text that
    /// was kept, byte for byte. Each link is asked once; an error of any kind is a
    /// change. An attempt that kept nothing holds without a question.
    pub(crate) fn holds(&mut self) -> bool {
        let Attempt { ask, kept } = self;
        kept.texts
            .iter()
            .all(|(link, text)| matches!(ask.text(link), Ok(now) if now == *text))
    }

    /// The error of an attempt that would keep more texts than its bound.
    pub(crate) fn too_many_kept(&self) -> io::Error {
        io::Error::other(format!(
            "more than {} symbolic links were read",
            self.kept.bound
        ))
    }
}

/// Makes the attempts of one scan or of one lookup: `one` is called with an attempt that
/// has kept nothing and asks everything of the call through it. Its result, a value or an
/// error of the call alike, is the result of the call when the attempt was not found out
/// of date on its way and holds at its end. Otherwise there is a second attempt, and when
/// that is out of date too, the refusal. There is never a third attempt.
pub(crate) fn settle<A: Ask, T>(
    ask: &mut A,
    bound: usize,
    mut one: impl FnMut(&mut Attempt<'_, A>) -> Result<T, OutOfDate>,
) -> Result<T, io::Error> {
    two_attempts(|| {
        let mut attempt = Attempt::new(ask, bound);
        let result = one(&mut attempt);
        held(result, || attempt.holds())
    })
}

/// What an attempt gives to its call: its result when it holds, and nothing when it is
/// out of date. The end check is not made for an attempt that was found out of date on its
/// way.
fn held<T>(result: Result<T, OutOfDate>, holds: impl FnOnce() -> bool) -> Option<T> {
    match result {
        Ok(result) if holds() => Some(result),
        _ => None,
    }
}

/// The decision on a second attempt, for the scan and the lookup: the first attempt that
/// gives a result decides, a second attempt is the last, and two attempts without a result
/// are the refusal.
fn two_attempts<T>(mut attempt: impl FnMut() -> Option<T>) -> Result<T, io::Error> {
    if let Some(result) = attempt() {
        return Ok(result);
    }
    attempt().ok_or_else(|| io::Error::other(CHANGED))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::{ErrorKind, Read};
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    use tempfile::TempDir;

    use super::*;
    use crate::sources::{MAX_SCAN_ENTRIES, ScanEntryError, ScanError, SpaceScan, scan_with};
    use crate::workdir::{WorkdirError, resolve_with};

    /// A temporary folder with its canonical path, a text without a link, so that a count
    /// of links is exact.
    struct Folder {
        c: String,
        _dir: TempDir,
    }

    fn folder() -> Folder {
        let dir = tempfile::tempdir().unwrap();
        let c = fs::canonicalize(dir.path())
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        Folder { c, _dir: dir }
    }

    fn above(path: &str) {
        fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    }

    fn mk_dir(path: &str) {
        fs::create_dir_all(path).unwrap();
    }

    fn mk_file(path: &str, bytes: &[u8]) {
        above(path);
        fs::write(path, bytes).unwrap();
    }

    fn mk_link(path: &str, text: &str) {
        above(path);
        std::os::unix::fs::symlink(text, path).unwrap();
    }

    /// Replaces what is at `path` by a symbolic link, with a rename.
    fn put(path: &str, text: &str) {
        let next = format!("{path}.next");
        mk_link(&next, text);
        fs::rename(&next, path).unwrap();
    }

    fn mk_pipe(path: &str) {
        above(path);
        assert!(Command::new("mkfifo").arg(path).status().unwrap().success());
    }

    fn set_mode(path: &str, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    /// Gives a mode back when the test ends, also when it fails.
    struct ModeGuard {
        path: String,
        mode: u32,
    }

    impl Drop for ModeGuard {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.mode));
        }
    }

    fn bytes_of(opened: OpenedFile) -> Vec<u8> {
        let mut bytes = Vec::new();
        opened.into_file().read_to_end(&mut bytes).unwrap();
        bytes
    }

    fn name(text: &str) -> Part {
        Part::Name(text.as_bytes().to_vec())
    }

    /// The questions about an entry that a walk asks for a path without a link, by the
    /// text of 139 of 136 X3: one for each part, after the question for its text.
    fn each_part(path: &str) -> Vec<String> {
        let mut walked = String::new();
        path.split('/')
            .filter(|part| !part.is_empty())
            .map(|part| {
                walked.push('/');
                walked.push_str(part);
                walked.clone()
            })
            .collect()
    }

    fn io_of<T: std::fmt::Debug>(result: Result<T, Stopped>) -> (io::Error, usize) {
        match result {
            Err(Stopped {
                why: Halt::Io(error),
                links,
            }) => (error, links),
            other => panic!("unexpected end of the walk: {other:?}"),
        }
    }

    fn refused_io<T: std::fmt::Debug>(result: Result<T, Refused>) -> io::Error {
        match result {
            Err(Refused::Io(error)) => error,
            other => panic!("unexpected result: {other:?}"),
        }
    }

    /// What a test does right after a question for the text of a link.
    type AfterText<'a> = Box<dyn FnMut(&[u8]) + 'a>;
    /// The answer of a test in the place of a question for the text of a link.
    type TextOf<'a> = Box<dyn Fn(&[u8]) -> Option<io::Result<Vec<u8>>> + 'a>;
    /// The answer of a test in the place of a question about an entry.
    type AboutOf<'a> = Box<dyn Fn(&[u8]) -> Option<About> + 'a>;

    /// What a test does right after the listing of a folder was started.
    type AfterList<'a> = Box<dyn FnMut(&[u8]) + 'a>;
    /// The answer of a test in the place of one question for the text of an entry, by the
    /// number of that question among those for the text of the same entry, from 1.
    type TextAt<'a> = Box<dyn FnMut(&[u8], usize) -> Option<io::Result<Vec<u8>>> + 'a>;
    /// The same for a question about an entry: a value or an error.
    type AboutAt<'a> = Box<dyn FnMut(&[u8], usize) -> Option<io::Result<About>> + 'a>;

    /// The questions of the system, with a hook of the test after every question for the
    /// text of a link and after every listing, staged answers in the place of some
    /// questions about an entry, a user of the test, and a record of everything that was
    /// asked: by its kind, and in `log` in its order, where a question for a text that the
    /// system answered with a text is written `link <path>`.
    ///
    /// Task 139 added the answers by the number of a question, `text_at` and `about_at`,
    /// which are asked before `text_of` and `about_of`, and `most_texts`: the double fails
    /// the test when the text of one entry is asked more often than that, which is 1 000
    /// times, so that a walk without a bound fails a test and does not hang the test
    /// program. No test asks for one text that often.
    struct Staged<'a> {
        after_text: AfterText<'a>,
        after_list: AfterList<'a>,
        text_of: TextOf<'a>,
        about_of: AboutOf<'a>,
        text_at: TextAt<'a>,
        about_at: AboutAt<'a>,
        most_texts: usize,
        user: u32,
        texts: Vec<String>,
        abouts: Vec<String>,
        lists: Vec<String>,
        log: Vec<String>,
        users: usize,
    }

    impl<'a> Staged<'a> {
        fn new() -> Staged<'a> {
            Staged {
                after_text: Box::new(|_| {}),
                after_list: Box::new(|_| {}),
                text_of: Box::new(|_| None),
                about_of: Box::new(|_| None),
                text_at: Box::new(|_, _| None),
                about_at: Box::new(|_, _| None),
                most_texts: 1000,
                user: pero_platform::current_uid(),
                texts: Vec::new(),
                abouts: Vec::new(),
                lists: Vec::new(),
                log: Vec::new(),
                users: 0,
            }
        }

        fn asked_text(&self, entry: &str) -> usize {
            self.texts.iter().filter(|asked| *asked == entry).count()
        }

        fn asked_about(&self, entry: &str) -> usize {
            self.abouts.iter().filter(|asked| *asked == entry).count()
        }

        fn listed(&self, folder: &str) -> usize {
            self.lists.iter().filter(|asked| *asked == folder).count()
        }
    }

    impl Ask for Staged<'_> {
        type Names = std::vec::IntoIter<io::Result<Vec<u8>>>;

        fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
            let shown = String::from_utf8_lossy(entry).into_owned();
            let nth = self.asked_text(&shown) + 1;
            assert!(
                nth <= self.most_texts,
                "question {nth} for the text of {shown}: the walk has no bound"
            );
            let answer = match (self.text_at)(entry, nth) {
                Some(answer) => answer,
                None => match (self.text_of)(entry) {
                    Some(answer) => answer,
                    None => System.text(entry),
                },
            };
            let kind = if answer.is_ok() { "link" } else { "text" };
            self.log.push(format!("{kind} {shown}"));
            self.texts.push(shown);
            (self.after_text)(entry);
            answer
        }

        fn about(&mut self, entry: &[u8]) -> io::Result<About> {
            let shown = String::from_utf8_lossy(entry).into_owned();
            self.log.push(format!("about {shown}"));
            let nth = self.asked_about(&shown) + 1;
            self.abouts.push(shown);
            if let Some(answer) = (self.about_at)(entry, nth) {
                return answer;
            }
            match (self.about_of)(entry) {
                Some(about) => Ok(about),
                None => System.about(entry),
            }
        }

        fn user(&mut self) -> u32 {
            self.users += 1;
            self.user
        }

        fn list(&mut self, folder: &[u8]) -> io::Result<Self::Names> {
            let shown = String::from_utf8_lossy(folder).into_owned();
            self.log.push(format!("list {shown}"));
            self.lists.push(shown);
            let names: Vec<io::Result<Vec<u8>>> = System.list(folder)?.collect();
            (self.after_list)(folder);
            Ok(names.into_iter())
        }
    }

    // Case 40.
    #[test]
    fn the_parts_of_a_text() {
        assert_eq!(parts(b"/a//b/./c"), [name("a"), name("b"), name("c")]);
        assert_eq!(parts(b"/a/b/"), [name("a"), name("b"), Part::Mark]);
        assert_eq!(parts(b"/a/b/."), [name("a"), name("b"), Part::Mark]);
        assert_eq!(parts(b"/"), [Part::Mark]);
        assert_eq!(parts(b"."), [Part::Mark]);
        assert_eq!(parts(b"r1"), [name("r1")]);
        assert_eq!(parts(b"../x"), [Part::Up, name("x")]);
        assert_eq!(parts(b"./x"), [name("x")]);
        assert_eq!(parts(b"a/.."), [name("a"), Part::Up]);
        assert_eq!(parts(b"a/./"), [name("a"), Part::Mark]);
        assert_eq!(
            parts(b"a/\xffb"),
            [name("a"), Part::Name(b"\xffb".to_vec())]
        );
        assert_eq!(parts(b""), []);
    }

    /// The answers of `open_file` and of the open of the system with links followed, as
    /// texts that can be compared: the bytes, "not a file", or the kind of an error.
    fn both(path: &str) -> (String, String) {
        let ours = match open_file(path) {
            Ok(opened) => format!("bytes {:?}", bytes_of(opened)),
            Err(Refused::NotAFile) => "not a file".to_owned(),
            Err(Refused::Io(error)) => format!("error {:?}", error.kind()),
        };
        let theirs = match pero_platform::open_regular(Path::new(path), LastLink::Follow) {
            Ok(opened) => format!("bytes {:?}", bytes_of(opened)),
            Err(OpenError::NotRegular { .. }) => "not a file".to_owned(),
            Err(OpenError::Io { source, .. }) => format!("error {:?}", source.kind()),
        };
        (ours, theirs)
    }

    // Case 41.
    #[test]
    fn a_path_that_nobody_changes_is_answered_as_the_system_answers_it() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/f"), b"the file");
        mk_file(&format!("{c}/d/in"), b"inside");
        mk_link(&format!("{c}/lf_rel"), "f");
        mk_link(&format!("{c}/lf_abs"), &format!("{c}/f"));
        mk_link(&format!("{c}/ld_rel"), "d");
        mk_link(&format!("{c}/ld_abs"), &format!("{c}/d"));
        mk_link(&format!("{c}/c1"), "c2");
        mk_link(&format!("{c}/c2"), "f");
        mk_link(&format!("{c}/dots"), "d/../f");
        mk_link(&format!("{c}/ds"), "d/");
        mk_link(&format!("{c}/fs"), "f/");
        mk_link(&format!("{c}/gone"), "nowhere");
        mk_pipe(&format!("{c}/p"));
        mk_link(&format!("{c}/lp"), "p");
        mk_file(&format!("{c}/shut/in"), b"closed in");
        mk_link(&format!("{c}/lshut"), "shut");
        mk_link(&format!("{c}/lshuts"), "shut/");
        // What `x/../` is put in front with: a folder, a file and nothing.
        mk_dir(&format!("{c}/xd"));
        mk_file(&format!("{c}/xf"), b"x");
        set_mode(&format!("{c}/shut"), 0o000);
        let _guard = ModeGuard {
            path: format!("{c}/shut"),
            mode: 0o755,
        };
        let stopped = fs::read_dir(format!("{c}/shut")).is_err();

        // A row: the path below the folder; whether it names the closed folder itself; and
        // whether it does so by a link whose text ends with `/`.
        let mut rows = vec![
            ("f", false, false),
            ("d", false, false),
            ("d/in", false, false),
            ("lf_rel", false, false),
            ("lf_abs", false, false),
            ("ld_rel", false, false),
            ("ld_abs", false, false),
            ("ld_rel/in", false, false),
            ("ld_abs/in", false, false),
            ("c1", false, false),
            ("dots", false, false),
            ("ds", false, false),
            ("ds/in", false, false),
            ("fs", false, false),
            ("gone", false, false),
            ("gone/in", false, false),
            ("nothing", false, false),
            ("p", false, false),
            ("lp", false, false),
        ];
        if stopped {
            rows.extend([
                ("shut", true, false),
                ("shut/in", false, false),
                ("lshut", true, false),
                ("lshut/in", false, false),
                ("lshuts", true, true),
            ]);
        }

        let mut exceptions = 0;
        for (base, closed, text_slash) in rows {
            let plain = format!("{c}/{base}");
            let (head, last) = plain.rsplit_once('/').unwrap();
            let variants = [
                plain.clone(),
                format!("{head}//{last}"),
                format!("{head}/./{last}"),
                format!("{plain}/"),
                format!("{c}/xd/../{base}"),
                format!("{c}/xf/../{base}"),
                format!("{c}/xn/../{base}"),
                format!("/..{plain}"),
            ];
            for path in variants {
                let (ours, theirs) = both(&path);
                // The eighth difference of G2: the closed folder, asked for as a folder.
                // Behind a file or behind nothing the path ends earlier, for both.
                if closed
                    && (text_slash || path.ends_with('/'))
                    && !path.contains("/xf/")
                    && !path.contains("/xn/")
                {
                    assert_eq!(
                        (ours.as_str(), theirs.as_str()),
                        ("error PermissionDenied", "not a file"),
                        "{path}"
                    );
                    exceptions += 1;
                    continue;
                }
                assert_eq!(ours, theirs, "{path}");
            }
        }
        if stopped {
            assert!(exceptions > 0);
        }
        // The file itself is read, so the comparison is not one of refusals alone.
        assert_eq!(
            both(&format!("{c}/c1")).0,
            format!("bytes {:?}", b"the file")
        );
        assert_eq!(
            both(&format!("{c}/ds/in")).0,
            format!("bytes {:?}", b"inside")
        );

        assert!(matches!(open_file("/dev/null"), Err(Refused::NotAFile)));
        let long = format!("{c}/{}", "n".repeat(300));
        assert_eq!(
            refused_io(open_file(&long)).kind(),
            ErrorKind::InvalidFilename
        );
        let nul = format!("{c}/a\0b");
        assert_eq!(refused_io(open_file(&nul)).kind(), ErrorKind::InvalidInput);
    }

    // Case 42.
    #[test]
    fn forty_links_are_walked_and_forty_one_are_not() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/f"), b"the file");
        for n in 1..=40 {
            mk_link(&format!("{c}/a{n}"), &format!("a{}", n + 1));
        }
        // `a1` is the head of a chain of 41 links, `a2` of one of 40.
        mk_link(&format!("{c}/a41"), "f");
        mk_link(&format!("{c}/x"), "y");
        mk_link(&format!("{c}/y"), "x");
        mk_link(&format!("{c}/d"), ".");
        let forty = format!("{c}/{}f", "d/".repeat(40));
        let forty_one = format!("{c}/{}f", "d/".repeat(41));
        let at_f = Walked {
            path: format!("{c}/f").into_bytes(),
            links: 40,
        };

        for path in [format!("{c}/a2"), forty] {
            assert_eq!(walk(&mut System, path.as_bytes()).unwrap(), at_f, "{path}");
            assert_eq!(bytes_of(open_file(&path).unwrap()), b"the file", "{path}");
        }
        for path in [format!("{c}/a1"), format!("{c}/x"), forty_one] {
            let (error, links) = io_of(walk(&mut System, path.as_bytes()));
            assert_eq!(error.kind(), ErrorKind::Other, "{path}");
            assert_eq!(error.to_string(), "more than 40 symbolic links on the path");
            assert_eq!(links, 41);
            let error = refused_io(open_file(&path));
            assert_eq!(error.kind(), ErrorKind::Other, "{path}");
            assert_eq!(error.to_string(), "more than 40 symbolic links on the path");
        }
    }

    /// Drives the decision on a second attempt with built attempts. Gives the number of
    /// attempts that were made and the result as a text.
    fn driven(attempts: Vec<(Result<&'static str, Stop>, usize)>) -> (usize, String) {
        let made = Cell::new(0);
        let mut attempts = attempts.into_iter();
        let result = twice(|| {
            made.set(made.get() + 1);
            match attempts.next() {
                Some((result, links)) => Tried { result, links },
                None => panic!("an attempt more than the test has built"),
            }
        });
        let text = match result {
            Ok(file) => file.to_owned(),
            Err(Refused::NotAFile) => "not a file".to_owned(),
            Err(Refused::Io(error)) => format!("{:?}: {error}", error.kind()),
        };
        (made.get(), text)
    }

    fn not_found() -> Result<&'static str, Stop> {
        Err(Stop::Io(io::Error::new(ErrorKind::NotFound, "gone")))
    }

    // Case 43.
    #[test]
    fn a_second_attempt_is_made_in_two_cases_and_never_a_third() {
        let moved = "Other: a symbolic link took the place of a part of the path while it was read";
        let out_of_date = || Err(Stop::OutOfDate);
        // A third attempt is built for every row, and it is never taken.
        let third = || (Ok("a third attempt"), 0);

        assert_eq!(
            driven(vec![(out_of_date(), 0), (Ok("file"), 1), third()]),
            (2, "file".to_owned())
        );
        assert_eq!(
            driven(vec![(not_found(), 1), (Ok("file"), 1), third()]),
            (2, "file".to_owned())
        );
        assert_eq!(
            driven(vec![(not_found(), 1), (not_found(), 1), third()]),
            (2, "NotFound: gone".to_owned())
        );
        assert_eq!(
            driven(vec![(not_found(), 0), third()]),
            (1, "NotFound: gone".to_owned())
        );
        let denied = Err(Stop::Io(io::Error::new(ErrorKind::PermissionDenied, "no")));
        assert_eq!(
            driven(vec![(denied, 3), third()]),
            (1, "PermissionDenied: no".to_owned())
        );
        assert_eq!(
            driven(vec![(Err(Stop::NotAFile), 2), third()]),
            (1, "not a file".to_owned())
        );
        assert_eq!(
            driven(vec![
                (Err(Stop::Io(io::Error::other(TOO_MANY))), 41),
                third()
            ]),
            (
                1,
                "Other: more than 40 symbolic links on the path".to_owned()
            )
        );
        assert_eq!(
            driven(vec![(out_of_date(), 0), (out_of_date(), 0), third()]),
            (2, moved.to_owned())
        );
        assert_eq!(
            driven(vec![(not_found(), 1), (out_of_date(), 1), third()]),
            (2, moved.to_owned())
        );
        assert_eq!(
            driven(vec![(out_of_date(), 0), (not_found(), 1), third()]),
            (2, "NotFound: gone".to_owned())
        );
        let foreign = foreign_link(b"/tmp/l", 1002);
        let text = format!("PermissionDenied: {foreign}");
        assert_eq!(
            driven(vec![(Err(Stop::Io(foreign)), 1), third()]),
            (1, text)
        );
        let unreadable = unreadable_link(b"/tmp/l");
        let text = format!("PermissionDenied: {unreadable}");
        assert_eq!(
            driven(vec![(Err(Stop::Io(unreadable)), 1), third()]),
            (1, text)
        );
        // A file at the first attempt is the file.
        assert_eq!(
            driven(vec![(Ok("file"), 5), third()]),
            (1, "file".to_owned())
        );
    }

    // Case 44: the walk and the look contain no open, so a named pipe that nothing has open
    // cannot hold them and no writer is let through.
    #[test]
    fn the_walk_and_the_look_refuse_a_named_pipe_and_open_nothing() {
        let folder = folder();
        let c = &folder.c;
        mk_pipe(&format!("{c}/p"));
        mk_link(&format!("{c}/l"), "p");
        for path in [format!("{c}/p"), format!("{c}/l")] {
            let walked = walk(&mut System, path.as_bytes()).unwrap();
            assert_eq!(walked.path, format!("{c}/p").into_bytes());
            assert!(matches!(
                look(&mut System, &walked.path),
                Err(Stop::NotAFile)
            ));
        }
    }

    // Case 47, part (a).
    #[test]
    fn a_link_of_another_user_is_not_followed_in_a_shared_folder_only() {
        assert!(!followed(0o1777, 0, 501, 502));
        assert!(followed(0o1777, 0, 502, 502));
        assert!(followed(0o1777, 0, 0, 502));
        for mode in [0o0777, 0o1775, 0o1755, 0o755] {
            assert!(followed(mode, 0, 501, 502), "mode {mode:o}");
        }
        // The kind bits of a whole mode change nothing.
        assert!(!followed(0o41777, 0, 501, 502));
        assert!(followed(0o40755, 0, 501, 502));
    }

    // Case 47, part (b).
    #[test]
    fn an_own_link_in_a_shared_folder_is_followed() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/k/f"), b"the file");
        mk_dir(&format!("{c}/pub"));
        set_mode(&format!("{c}/pub"), 0o1777);
        assert_eq!(
            fs::metadata(format!("{c}/pub")).unwrap().mode() & 0o7777,
            0o1777
        );
        mk_link(&format!("{c}/pub/lf"), &format!("{c}/k/f"));
        mk_link(&format!("{c}/pub/ld"), &format!("{c}/k"));
        for path in [format!("{c}/pub/lf"), format!("{c}/pub/ld/f")] {
            assert_eq!(bytes_of(open_file(&path).unwrap()), b"the file", "{path}");
        }
        // The link at the last part is asked about, in its folder, and the user is read;
        // the link above the file costs no question. Every part that is no link is asked
        // about once (text of 139).
        let mut staged = Staged::new();
        walk(&mut staged, format!("{c}/pub/lf").as_bytes()).unwrap();
        assert_eq!(
            staged.abouts,
            [
                each_part(&format!("{c}/pub")),
                vec![format!("{c}/pub"), format!("{c}/pub/lf")],
                each_part(&format!("{c}/k/f")),
            ]
            .concat()
        );
        assert_eq!(staged.users, 1);
        let mut staged = Staged::new();
        walk(&mut staged, format!("{c}/pub/ld/f").as_bytes()).unwrap();
        assert_eq!(
            staged.abouts,
            [
                each_part(&format!("{c}/pub")),
                each_part(&format!("{c}/k/f"))
            ]
            .concat()
        );
        assert_eq!(staged.users, 0);
    }

    // Case 47, part (c).
    #[test]
    fn the_two_errors_that_name_a_link() {
        let entry = b"/tmp/a\nb\xff";
        let foreign = foreign_link(entry, 1002);
        assert_eq!(foreign.kind(), ErrorKind::PermissionDenied);
        assert_eq!(
            foreign.to_string(),
            "the symbolic link /tmp/a\u{fffd}b\u{fffd} is not followed: it belongs to the user with the id 1002, and every user may write the folder that holds it"
        );
        let unreadable = unreadable_link(entry);
        assert_eq!(unreadable.kind(), ErrorKind::PermissionDenied);
        assert_eq!(
            unreadable.to_string(),
            "the symbolic link /tmp/a\u{fffd}b\u{fffd} may not be read by the user of the daemon"
        );
    }

    // Case 47, part (d).
    #[test]
    fn a_link_is_at_the_last_part_when_only_folder_marks_are_still_to_go() {
        assert!(at_last_part(&[]));
        assert!(at_last_part(&[Part::Mark]));
        assert!(at_last_part(&[Part::Mark, Part::Mark]));
        assert!(!at_last_part(&[name("x")]));
        assert!(!at_last_part(&[Part::Mark, name("x")]));
        assert!(!at_last_part(&[name("x"), Part::Mark]));
        assert!(!at_last_part(&[Part::Up]));
    }

    // Finding 3 of design review 2: the wiring of X13, with staged answers for the mode and
    // the owner. The folder `pub` is staged as one of the mode 1777 of the user 0, and the
    // links in it as links of the user 1002; the reader is the user 1001.
    #[test]
    fn a_link_of_another_user_at_the_last_part_of_a_shared_folder_is_refused() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/k/f"), b"the file");
        mk_dir(&format!("{c}/pub"));
        mk_link(&format!("{c}/pub/l"), &format!("{c}/k/f"));
        mk_link(&format!("{c}/pub/d"), &format!("{c}/k"));
        mk_link(&format!("{c}/k/again"), &format!("{c}/pub/d"));
        let stage = |user: u32, link_owner: u32| {
            let mut staged = Staged::new();
            let shared_folder = format!("{c}/pub").into_bytes();
            let links = [
                format!("{c}/pub/l").into_bytes(),
                format!("{c}/pub/d").into_bytes(),
            ];
            staged.about_of = Box::new(move |entry| {
                if entry == shared_folder {
                    Some(About {
                        kind: Kind::Other,
                        mode: 0o1777,
                        owner: 0,
                        stamp: Stamp::default(),
                    })
                } else if links.iter().any(|link| link == entry) {
                    Some(About {
                        kind: Kind::Link,
                        mode: 0o777,
                        owner: link_owner,
                        stamp: Stamp::default(),
                    })
                } else {
                    None
                }
            });
            staged.user = user;
            staged
        };
        let refusal = |link: &str| {
            format!(
                "the symbolic link {link} is not followed: it belongs to the user with the id 1002, and every user may write the folder that holds it"
            )
        };

        // The link is the last part of the path: refused, by the text of section 4. The
        // folder that holds it is asked, and then the link itself.
        let mut staged = stage(1001, 1002);
        let (error, links) = io_of(walk(&mut staged, format!("{c}/pub/l").as_bytes()));
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        assert_eq!(error.to_string(), refusal(&format!("{c}/pub/l")));
        // In front of them, every part that is no link is asked about once (text of 139).
        assert_eq!(
            staged.abouts,
            [
                each_part(&format!("{c}/pub")),
                vec![format!("{c}/pub"), format!("{c}/pub/l")],
            ]
            .concat()
        );
        // X3 as written: the count goes up after the rule was applied.
        assert_eq!(links, 0);
        // With a folder mark behind it too, and it gets no second attempt.
        let mut staged = stage(1001, 1002);
        let error = refused_io(open_with(&mut staged, format!("{c}/pub/l/").as_bytes()));
        assert_eq!(error.to_string(), refusal(&format!("{c}/pub/l")));
        assert_eq!(staged.asked_text(&format!("{c}/pub/l")), 1);

        // The link stands for a folder above the file: followed, and nothing is asked
        // about it or about its folder but the question of every part that is no link
        // (text of 139).
        let mut staged = stage(1001, 1002);
        let walked = walk(&mut staged, format!("{c}/pub/d/f").as_bytes()).unwrap();
        assert_eq!(walked.path, format!("{c}/k/f").into_bytes());
        assert_eq!(walked.links, 1);
        assert_eq!(
            staged.abouts,
            [
                each_part(&format!("{c}/pub")),
                each_part(&format!("{c}/k/f"))
            ]
            .concat()
        );
        assert_eq!(staged.users, 0);
        assert_eq!(
            bytes_of(open_with(&mut stage(1001, 1002), format!("{c}/pub/d/f").as_bytes()).unwrap()),
            b"the file"
        );

        // The path crosses the link two times, first as a folder above and then, through a
        // link of the reader, as its last part: refused for the text that was kept.
        let mut staged = stage(1001, 1002);
        let (error, links) = io_of(walk(&mut staged, format!("{c}/pub/d/again").as_bytes()));
        assert_eq!(error.to_string(), refusal(&format!("{c}/pub/d")));
        assert_eq!(links, 2);
        assert_eq!(staged.asked_text(&format!("{c}/pub/d")), 1);
        // The three questions of the rule, each behind the questions of the parts that are
        // no link on the way to it (text of 139).
        assert_eq!(
            staged.abouts,
            [
                each_part(&format!("{c}/pub")),
                each_part(&format!("{c}/k")),
                vec![format!("{c}/k")],
                each_part(&format!("{c}/pub")),
                vec![format!("{c}/pub"), format!("{c}/pub/d")],
            ]
            .concat()
        );

        // A link of the reader and a link of the owner of the folder are followed there.
        for (user, link_owner) in [(1002, 1002), (1001, 0)] {
            let mut staged = stage(user, link_owner);
            let walked = walk(&mut staged, format!("{c}/pub/l").as_bytes()).unwrap();
            assert_eq!(walked.path, format!("{c}/k/f").into_bytes());
            assert_eq!(staged.users, 1);
        }

        // An entry that is no link any more when it is asked: the attempt is out of date.
        let mut staged = stage(1001, 1002);
        let link = format!("{c}/pub/l").into_bytes();
        staged.about_of = Box::new(move |entry| {
            Some(About {
                kind: if entry == link {
                    Kind::File
                } else {
                    Kind::Other
                },
                mode: 0o1777,
                owner: 0,
                stamp: Stamp::default(),
            })
        });
        assert!(matches!(
            walk(&mut staged, format!("{c}/pub/l").as_bytes()),
            Err(Stopped {
                why: Halt::OutOfDate,
                links: 0
            })
        ));
    }

    // X14, with staged answers, so that it is held on a system that has no link which may
    // not be read.
    #[test]
    fn a_link_that_may_not_be_read_is_named_and_a_closed_folder_is_not() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/f"), b"the file");
        mk_link(&format!("{c}/cur"), "r1");
        let denied = |entry: &[u8], link: &[u8]| {
            (entry == link).then(|| Err(io::Error::from(ErrorKind::PermissionDenied)))
        };

        let link = format!("{c}/cur").into_bytes();
        let mut staged = Staged::new();
        staged.text_of = Box::new(move |entry| denied(entry, &link));
        let error = refused_io(open_with(&mut staged, format!("{c}/cur/f").as_bytes()));
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        assert_eq!(
            error.to_string(),
            format!("the symbolic link {c}/cur may not be read by the user of the daemon")
        );
        // The parts above the link are no links and are asked about (text of 139).
        assert_eq!(
            staged.abouts,
            [each_part(c), vec![format!("{c}/cur")]].concat()
        );
        assert_eq!(staged.asked_text(&format!("{c}/cur")), 1);

        // The same answer for an entry that is no link: a folder may not be searched, and
        // the error of the question is the error of the walk.
        let entry = format!("{c}/r1/f").into_bytes();
        let mut staged = Staged::new();
        staged.text_of = Box::new(move |asked| denied(asked, &entry));
        let (error, links) = io_of(walk(&mut staged, format!("{c}/cur/f").as_bytes()));
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        assert!(!error.to_string().contains("symbolic link"));
        assert_eq!(links, 1);
    }

    // X3: an empty text of a link ends the walk with `NotFound`. No file system gives one,
    // so the answer is staged.
    #[test]
    fn an_empty_text_of_a_link_is_not_found() {
        let mut staged = Staged::new();
        staged.text_of = Box::new(|entry| (entry == b"/empty").then(|| Ok(Vec::new())));
        let (error, links) = io_of(walk(&mut staged, b"/empty/f"));
        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(links, 1);
    }

    // Case 48.
    #[test]
    fn one_walk_has_one_text_for_one_link() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/a"), b"one");
        mk_file(&format!("{c}/r2/b"), b"two");
        mk_file(&format!("{c}/r1/b"), b"three");
        mk_file(&format!("{c}/r2/a"), b"four");
        mk_link(&format!("{c}/r1/s"), "../cur/a");
        mk_link(&format!("{c}/r2/s"), "../cur/b");
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");

        // Directly after the first question for the link `cur`, the link is replaced.
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() && !replaced {
                replaced = true;
                put(&cur, "r2");
            }
        });
        let walked = walk(&mut staged, format!("{c}/cur/s").as_bytes()).unwrap();
        assert_eq!(
            walked,
            Walked {
                path: format!("{c}/r1/a").into_bytes(),
                links: 3
            }
        );
        assert_eq!(staged.asked_text(&cur), 1);
        drop(staged);
        assert_eq!(fs::read_link(&cur).unwrap().to_str(), Some("r2"));

        // Nothing is kept from one walk to the next.
        let walked = walk(&mut System, format!("{c}/cur/s").as_bytes()).unwrap();
        assert_eq!(
            walked,
            Walked {
                path: format!("{c}/r2/b").into_bytes(),
                links: 3
            }
        );
    }

    // Finding 5 of design review 2: a link is known by its whole walked path. Two links of
    // one name in two folders are two links.
    #[test]
    fn two_links_of_one_name_in_two_folders_have_a_text_each() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/b/f"), b"the file");
        mk_link(&format!("{c}/a/x"), "../b/x");
        mk_link(&format!("{c}/b/x"), "f");
        let walked = walk(&mut System, format!("{c}/a/x").as_bytes()).unwrap();
        assert_eq!(
            walked,
            Walked {
                path: format!("{c}/b/f").into_bytes(),
                links: 2
            }
        );
        assert_eq!(
            bytes_of(open_file(&format!("{c}/a/x")).unwrap()),
            b"the file"
        );
    }

    // Case 49.
    #[test]
    fn a_link_at_the_look_or_at_the_open_is_out_of_date_and_not_something_else() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/f"), b"the file");
        mk_dir(&format!("{c}/d"));
        mk_link(&format!("{c}/l"), "f");
        mk_link(&format!("{c}/m"), "d");
        let at = |name: &str| format!("{c}/{name}").into_bytes();

        assert!(matches!(look(&mut System, &at("l")), Err(Stop::OutOfDate)));
        assert!(matches!(look(&mut System, &at("m")), Err(Stop::OutOfDate)));
        assert!(look(&mut System, &at("f")).is_ok());
        assert!(matches!(look(&mut System, &at("d")), Err(Stop::NotAFile)));

        assert!(matches!(open_step(&at("l")), Err(Stop::OutOfDate)));
        assert!(matches!(open_step(&at("m")), Err(Stop::OutOfDate)));
        assert!(matches!(open_step(&at("d")), Err(Stop::NotAFile)));
        assert_eq!(bytes_of(open_step(&at("f")).unwrap()), b"the file");

        assert_eq!(bytes_of(open_file(&format!("{c}/l")).unwrap()), b"the file");
    }

    // X8 (b), end to end and on every system: the target of a link is moved away right
    // after the link was read and replaced; the read walks a second time and answers for
    // the new target.
    #[test]
    fn a_target_that_is_removed_after_its_link_was_read_is_walked_again() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/f"), b"one");
        mk_file(&format!("{c}/r2/f"), b"two");
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");

        let mut moved = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() && !moved {
                moved = true;
                put(&cur, "r2");
                fs::rename(format!("{c}/r1"), format!("{c}/away")).unwrap();
            }
        });
        let opened = open_with(&mut staged, format!("{c}/cur/f").as_bytes()).unwrap();
        assert_eq!(bytes_of(opened), b"two");
        assert_eq!(staged.asked_text(&cur), 2);
        drop(staged);

        // The first attempt alone ends with `NotFound` after one link.
        put(&cur, "r1");
        let (error, links) = io_of(walk(&mut System, format!("{c}/cur/f").as_bytes()));
        assert_eq!((error.kind(), links), (ErrorKind::NotFound, 1));
        // And a read through a link whose target stays away asks twice and says so.
        let mut staged = Staged::new();
        let error = refused_io(open_with(&mut staged, format!("{c}/cur/f").as_bytes()));
        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(staged.asked_text(&cur), 2);

        // Without a link on the path nothing is asked a second time.
        let mut staged = Staged::new();
        let error = refused_io(open_with(&mut staged, format!("{c}/nothing").as_bytes()));
        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(staged.asked_text(&format!("{c}/nothing")), 1);
        drop(staged);

        // Case 49 of task 137 (code review 1 of 136, finding 1): the `NotFound` comes after
        // the walk. The link is replaced and the folder `r1` moved away directly after the
        // question for the last part of the path, so the walk of the first attempt ends
        // with a path, and the look meets nothing there.
        fs::rename(format!("{c}/away"), format!("{c}/r1")).unwrap();
        let last = format!("{c}/r1/f");
        let mut moved = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == last.as_bytes() && !moved {
                moved = true;
                put(&cur, "r2");
                fs::rename(format!("{c}/r1"), format!("{c}/away")).unwrap();
            }
        });
        let opened = open_with(&mut staged, format!("{c}/cur/f").as_bytes()).unwrap();
        assert_eq!(bytes_of(opened), b"two");
        assert_eq!(staged.asked_text(&cur), 2);
        // The first walk came to its end, and its look was asked.
        assert_eq!(staged.asked_text(&last), 1);
        assert_eq!(staged.asked_about(&last), 1);
    }

    // X8 (a), end to end: a link takes the place of the file after the walk asked it; the
    // look finds the link, and the second attempt follows it.
    #[test]
    fn a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/one"), b"one");
        mk_file(&format!("{c}/two"), b"two");
        fs::hard_link(format!("{c}/one"), format!("{c}/p")).unwrap();
        let p = format!("{c}/p");

        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == p.as_bytes() && !replaced {
                replaced = true;
                put(&p, "two");
            }
        });
        let opened = open_with(&mut staged, p.as_bytes()).unwrap();
        assert_eq!(bytes_of(opened), b"two");
        assert_eq!(staged.asked_text(&p), 2);
        // Case 32 of task 139: by 136 X3 as 139 changed it, the question about the entry
        // found the link and the text was asked again in place, so this is one attempt. An
        // attempt asks every part of `c` for its text once.
        assert_eq!(staged.asked_about(&p), 1, "{:?}", staged.log);
        assert_eq!(staged.asked_text(c), 1, "{:?}", staged.log);

        // A link that has taken the place at both attempts: the error of the second attempt.
        drop(staged);
        let mut staged = Staged::new();
        // The system gives no text for the entry at any question, and calls it a link:
        // sixteen questions in each attempt (text of 139).
        staged.text_of = Box::new(|entry| {
            (entry == p.as_bytes()).then(|| Err(io::Error::from(ErrorKind::InvalidInput)))
        });
        staged.about_of = Box::new(|entry| {
            (entry == p.as_bytes()).then_some(About {
                kind: Kind::Link,
                mode: 0o777,
                owner: 0,
                stamp: Stamp::default(),
            })
        });
        let error = refused_io(open_with(&mut staged, p.as_bytes()));
        assert_eq!(error.kind(), ErrorKind::Other);
        assert_eq!(
            error.to_string(),
            "a symbolic link took the place of a part of the path while it was read"
        );
        assert_eq!(staged.asked_text(&p), 32);
        drop(staged);

        // Case 34 of task 139, the third part: the walk of the first attempt takes `p` for
        // a file, its look meets the link, and the second attempt follows it (X8, case
        // (a)). The link comes directly after the first question for the text of `p`, and
        // the first question about `p` is answered "a regular file": that stands for a link
        // that comes after the walk asked about the entry and before the look.
        let folder = folder_again();
        let c = &folder.c;
        mk_file(&format!("{c}/one"), b"one");
        mk_file(&format!("{c}/two"), b"two");
        fs::hard_link(format!("{c}/one"), format!("{c}/p")).unwrap();
        let p = format!("{c}/p");
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == p.as_bytes() && !replaced {
                replaced = true;
                put(&p, "two");
            }
        });
        staged.about_at = Box::new(|entry, nth| (entry == p.as_bytes() && nth == 1).then(a_file));
        let opened = open_with(&mut staged, p.as_bytes()).unwrap();
        assert_eq!(bytes_of(opened), b"two");
        // Two attempts: the text of `p` once in each; `p` asked about by the walk and by
        // the look of the first; and every part of `c` asked for its text once in each.
        assert_eq!(staged.asked_text(&p), 2, "{:?}", staged.log);
        assert_eq!(staged.asked_about(&p), 2, "{:?}", staged.log);
        assert_eq!(staged.asked_text(c), 2, "{:?}", staged.log);
    }

    /// The staged answer "a regular file" to a question about an entry.
    fn a_file() -> io::Result<About> {
        Ok(About {
            kind: Kind::File,
            mode: 0o644,
            owner: 0,
            stamp: Stamp::default(),
        })
    }

    // The tests of task 137-config-scan-links: the attempt of a scan and of a lookup. The
    // case numbers below are those of its test cases.

    const CHANGED_TEXT: &str = "a symbolic link changed during each of the two attempts to read it";
    const TOO_MANY_TEXT: &str = "more than 40 symbolic links on the path";

    fn at(path: &str, links: usize) -> Walked {
        Walked {
            path: path.as_bytes().to_vec(),
            links,
        }
    }

    fn parts_of(path: &str) -> usize {
        path.split('/').filter(|part| !part.is_empty()).count()
    }

    fn scan(ask: &mut impl Ask, folder: &str) -> Result<SpaceScan, ScanError> {
        scan_with(ask, folder, MAX_SCAN_ENTRIES, MAX_SCAN_ENTRIES)
    }

    fn lookup(ask: &mut impl Ask, workdir: &str, roots: &[String]) -> Result<String, WorkdirError> {
        resolve_with(ask, MAX_SCAN_ENTRIES, Some(workdir), roots, None)
    }

    /// A scan as texts: the sources, the files as `path:size`, and the paths of the faults.
    type Shown = (Vec<String>, Vec<String>, Vec<String>);

    fn shown_scan(scan: &SpaceScan) -> Shown {
        (
            scan.sources().to_vec(),
            scan.files()
                .iter()
                .map(|file| format!("{}:{}", file.path(), file.stamp().size()))
                .collect(),
            scan.faults()
                .iter()
                .map(|fault| fault.path().to_owned())
                .collect(),
        )
    }

    /// The two trees of the acceptance cases, below `<c>/r1` and `<c>/r2`.
    fn trees(c: &str) {
        for name in ["a/pero/x.yaml", "b/pero/x.yaml", "b/pero/y.yaml"] {
            mk_file(&format!("{c}/r1/space/{name}"), b"1");
        }
        for name in ["b/pero/x.yaml", "b/pero/z.yaml", "c/pero/x.yaml"] {
            mk_file(&format!("{c}/r2/space/{name}"), b"22");
        }
    }

    /// The scan of the first tree through the space folder `s`.
    fn one(s: &str) -> Shown {
        (
            vec![format!("{s}/a"), format!("{s}/b")],
            vec![
                format!("{s}/a/pero/x.yaml:1"),
                format!("{s}/b/pero/x.yaml:1"),
                format!("{s}/b/pero/y.yaml:1"),
            ],
            vec![],
        )
    }

    /// The scan of the second tree through the space folder `s`.
    fn two(s: &str) -> Shown {
        (
            vec![format!("{s}/b"), format!("{s}/c")],
            vec![
                format!("{s}/b/pero/x.yaml:2"),
                format!("{s}/b/pero/z.yaml:2"),
                format!("{s}/c/pero/x.yaml:2"),
            ],
            vec![],
        )
    }

    /// The path, the kind and the text of the cause of a scan that ended with `Read`.
    fn scan_read(result: Result<SpaceScan, ScanError>) -> (String, ErrorKind, String) {
        match result {
            Err(ScanError::Read { path, source }) => (path, source.kind(), source.to_string()),
            other => panic!("unexpected result of the scan: {other:?}"),
        }
    }

    /// The same of a lookup, with the working directory in front.
    fn lookup_read(result: Result<String, WorkdirError>) -> (String, String, ErrorKind, String) {
        match result {
            Err(WorkdirError::Read {
                workdir: Some(workdir),
                path,
                source,
            }) => (workdir, path, source.kind(), source.to_string()),
            other => panic!("unexpected result of the lookup: {other:?}"),
        }
    }

    // Case 40.
    #[test]
    fn an_attempt_has_one_text_for_one_link_over_all_its_walks() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/space/y"), b"one");
        mk_file(&format!("{c}/r2/space/y"), b"two!");
        mk_link(&format!("{c}/r1/space/x"), "../../cur/space/y");
        mk_link(&format!("{c}/r2/space/x"), "../../cur/space/y");
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let space = format!("{c}/cur/space");

        // Directly after the first question for the link `cur`, the link is replaced.
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() && !replaced {
                replaced = true;
                put(&cur, "r2");
            }
        });
        let mut attempt = Attempt::new(&mut staged, MAX_SCAN_ENTRIES);
        let (place, named) = attempt.path(space.as_bytes()).unwrap();
        assert_eq!(place.0, at(&format!("{c}/r1/space"), 1));
        assert!(named.is_folder());
        // The entry leads back through `cur`: the kept text is used, and it counts.
        let (entry, named) = attempt.entry(&place, b"x").unwrap();
        assert_eq!(entry.0, at(&format!("{c}/r1/space/y"), 3));
        assert!(named.is_file());
        assert_eq!(named.stamp().size, 3);
        // The link has another text by now, so the attempt does not hold.
        assert!(!attempt.holds());
        assert_eq!(staged.asked_text(&cur), 2);
        drop(staged);

        // Nothing is kept from one attempt to the next.
        let mut system = System;
        let mut attempt = Attempt::new(&mut system, MAX_SCAN_ENTRIES);
        let (place, _) = attempt.path(space.as_bytes()).unwrap();
        let (entry, named) = attempt.entry(&place, b"x").unwrap();
        assert_eq!(entry.0, at(&format!("{c}/r2/space/y"), 3));
        assert_eq!(named.stamp().size, 4);
        assert!(attempt.holds());

        // The links on the way to a place count for a question about its entry.
        mk_file(&format!("{c}/real/f"), b"the file");
        mk_link(&format!("{c}/real/first"), "f");
        mk_link(&format!("{c}/real/second"), "first");
        for n in 1..39 {
            mk_link(&format!("{c}/l{n}"), &format!("l{}", n + 1));
        }
        mk_link(&format!("{c}/l39"), "real");
        let mut attempt = Attempt::new(&mut system, MAX_SCAN_ENTRIES);
        let (place, _) = attempt.path(format!("{c}/l1").as_bytes()).unwrap();
        assert_eq!(place.0, at(&format!("{c}/real"), 39));
        let (entry, named) = attempt.entry(&place, b"first").unwrap();
        assert_eq!(entry.0, at(&format!("{c}/real/f"), 40));
        assert!(named.is_file());
        match attempt.entry(&place, b"second") {
            Err(Halt::Io(error)) => {
                assert_eq!(error.kind(), ErrorKind::Other);
                assert_eq!(error.to_string(), TOO_MANY_TEXT);
            }
            other => panic!("unexpected answer: {other:?}"),
        }
    }

    // Case 41.
    #[test]
    fn a_scan_and_a_lookup_without_links_ask_what_is_counted_and_nothing_at_their_end() {
        let folder = folder();
        let c = &folder.c;
        let p = parts_of(c) + 1;
        // Every path that is asked for a text is the text of the folder or lies above it.
        let above =
            |folder: &str, asked: &str| folder == asked || folder.starts_with(&format!("{asked}/"));

        // (a) The space folder is the one source.
        let space = format!("{c}/space");
        for name in ["a.yaml", "b.yaml", "c.yml", "d.yaml", "e.yaml", "notes.txt"] {
            mk_file(&format!("{space}/pero/{name}"), b"x");
        }
        mk_dir(&format!("{space}/pero/sub"));
        let mut staged = Staged::new();
        let found = scan(&mut staged, &space).unwrap();
        assert_eq!(found.files().len(), 5);
        assert_eq!(staged.texts.len(), p, "{:?}", staged.texts);
        assert!(staged.texts.iter().all(|asked| above(&space, asked)));
        // One after the question for the text of each part of the folder (text of 139), and
        // the seven below it.
        assert_eq!(staged.abouts.len(), p + 7, "{:?}", staged.abouts);
        assert!(
            staged
                .abouts
                .iter()
                .all(|asked| asked.starts_with(&space) || above(&space, asked))
        );
        assert_eq!(staged.lists, [format!("{space}/pero")]);
        // No question after the result: the last one is about a file.
        assert!(staged.log.last().unwrap().starts_with("about "));

        // (b) Three sources.
        let space = format!("{c}/three");
        for source in ["s1", "s2", "s3"] {
            mk_file(&format!("{space}/{source}/pero/a.yaml"), b"x");
            mk_file(&format!("{space}/{source}/pero/b.yaml"), b"x");
        }
        mk_dir(&format!("{space}/.hidden"));
        let mut staged = Staged::new();
        let found = scan(&mut staged, &space).unwrap();
        assert_eq!(found.sources().len(), 3);
        assert_eq!(found.files().len(), 6);
        assert_eq!(staged.texts.len(), p, "{:?}", staged.texts);
        assert_eq!(staged.abouts.len(), p + 14, "{:?}", staged.abouts);
        assert!(
            staged
                .abouts
                .iter()
                .all(|asked| asked.starts_with(&space) || above(&space, asked))
        );
        assert_eq!(staged.lists.len(), 4);
        assert_eq!(staged.listed(&space), 1);
        assert!(staged.log.last().unwrap().starts_with("about "));

        // The lookup: two roots, the folder in the second.
        mk_dir(&format!("{c}/first"));
        mk_dir(&format!("{c}/second/app"));
        let roots = [format!("{c}/first"), format!("{c}/second")];
        let mut staged = Staged::new();
        assert_eq!(
            lookup(&mut staged, "app", &roots).unwrap(),
            format!("{c}/second/app")
        );
        // Every part of both candidates, the first down to the part that is not there,
        // and the folder that is found, followed by `/.`.
        assert_eq!(staged.texts.len(), 2 * (p + 1) + 1, "{:?}", staged.texts);
        assert_eq!(staged.asked_text(&format!("{c}/first/app")), 1);
        assert_eq!(staged.texts.last().unwrap(), &format!("{c}/second/app/."));
        // One after the question for the text of every part of a candidate that is there
        // (text of 139): `p` of the first and `p` + 1 of the second; the last is the look.
        assert_eq!(staged.abouts.len(), 2 * p + 2, "{:?}", staged.abouts);
        assert_eq!(staged.abouts.last().unwrap(), &format!("{c}/second/app"));
        assert!(staged.lists.is_empty());
    }

    // Case 42.
    #[test]
    fn the_question_about_an_entry_asks_once_for_what_is_no_link_and_walks_a_link() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/d/f"), b"the file");
        mk_link(&format!("{c}/d/l"), "f");
        mk_dir(&format!("{c}/k"));
        mk_link(&format!("{c}/d/m"), "../k");
        mk_file(&format!("{c}/g"), b"g");
        let g = format!("{c}/g");
        let d = format!("{c}/d");
        let f = format!("{c}/d/f");
        let l = format!("{c}/d/l");

        // Directly after the question for the text of `g`, a link takes its place.
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == g.as_bytes() && !replaced {
                replaced = true;
                put(&g, "d/f");
            }
        });
        // Text of 139: the first question about `g` is answered "a regular file". The walk
        // asks about an entry whose text did not come; without the staged answer it would
        // find the link itself and follow it.
        staged.about_at = Box::new(|entry, nth| (entry == g.as_bytes() && nth == 1).then(a_file));
        let mut attempt = Attempt::new(&mut staged, MAX_SCAN_ENTRIES);
        let (place, _) = attempt.path(d.as_bytes()).unwrap();
        assert_eq!(place.0, at(&d, 0));
        let asked = |attempt: &Attempt<'_, Staged<'_>>| attempt.ask.log.len();

        // A regular file: one question, and the count of the folder.
        let before = asked(&attempt);
        let (entry, named) = attempt.entry(&place, b"f").unwrap();
        assert_eq!(entry.0, at(&f, 0));
        assert!(named.is_file());
        assert_eq!(attempt.ask.log[before..], [format!("about {f}")]);

        // A link to it: the question, the walk of the one part with the folder of the link
        // asked for the rule of a shared folder, and one look. The walk asks about the file
        // that the text names, after the question for its text (text of 139).
        let before = asked(&attempt);
        let (entry, named) = attempt.entry(&place, b"l").unwrap();
        assert_eq!(entry.0, at(&f, 1));
        assert!(named.is_file());
        assert_eq!(
            attempt.ask.log[before..],
            [
                format!("about {l}"),
                format!("link {l}"),
                format!("about {d}"),
                format!("text {f}"),
                format!("about {f}"),
                format!("about {f}"),
            ]
        );

        // A link to a folder.
        let (entry, named) = attempt.entry(&place, b"m").unwrap();
        assert_eq!(entry.0, at(&format!("{c}/k"), 1));
        assert!(named.is_folder());

        // The same link again: its text is kept, so the entry is not asked about and its
        // text is not read.
        let before = asked(&attempt);
        let (entry, _) = attempt.entry(&place, b"l").unwrap();
        assert_eq!(entry.0, at(&f, 1));
        assert_eq!(
            attempt.ask.log[before..],
            [
                format!("about {d}"),
                format!("text {f}"),
                format!("about {f}"),
                format!("about {f}"),
            ]
        );

        // The walk found a file and the look finds a link: out of date, and no error.
        assert!(matches!(attempt.path(g.as_bytes()), Err(Halt::OutOfDate)));
    }

    /// What a built attempt found: the result of its call, or that it is out of date.
    type Found = Result<Result<&'static str, io::Error>, OutOfDate>;

    fn value(text: &'static str) -> Found {
        Ok(Ok(text))
    }

    fn error(error: io::Error) -> Found {
        Ok(Err(error))
    }

    /// Drives the decision on a second attempt with built attempts: each has its result,
    /// or is out of date on its way, and says whether its end check holds. Gives the number
    /// of attempts and of end checks that were made, and the result as a text.
    fn decided(attempts: Vec<(Found, bool)>) -> (usize, usize, String) {
        let made = Cell::new(0);
        let checks = Cell::new(0);
        let mut attempts = attempts.into_iter();
        let result = two_attempts(|| {
            made.set(made.get() + 1);
            match attempts.next() {
                Some((result, holds)) => held(result, || {
                    checks.set(checks.get() + 1);
                    holds
                }),
                None => panic!("an attempt more than the test has built"),
            }
        });
        let text = match result {
            Ok(Ok(value)) => value.to_owned(),
            Ok(Err(error)) => format!("error {:?}: {error}", error.kind()),
            Err(refusal) => format!("refusal {:?}: {refusal}", refusal.kind()),
        };
        (made.get(), checks.get(), text)
    }

    // Case 43.
    #[test]
    fn a_scan_and_a_lookup_make_a_second_attempt_only_when_out_of_date_and_never_a_third() {
        // A third attempt is built for every row, and it is never taken.
        let third = || (value("a third attempt"), true);
        let refusal = format!("refusal Other: {CHANGED_TEXT}");

        // An attempt that holds decides, with a value or with any error.
        assert_eq!(
            decided(vec![(value("first"), true), third()]),
            (1, 1, "first".to_owned())
        );
        let full = {
            let mut system = System;
            Attempt::new(&mut system, 4).too_many_kept()
        };
        assert_eq!(full.to_string(), "more than 4 symbolic links were read");
        let errors = [
            io::Error::new(ErrorKind::NotFound, "gone"),
            io::Error::new(ErrorKind::PermissionDenied, "no"),
            io::Error::other(TOO_MANY),
            foreign_link(b"/tmp/l", 1002),
            unreadable_link(b"/tmp/l"),
            full,
        ];
        for built in errors {
            let text = format!("error {:?}: {built}", built.kind());
            assert_eq!(decided(vec![(error(built), true), third()]), (1, 1, text));
        }

        // Out of date by a look: no end check for it, and the second attempt decides.
        assert_eq!(
            decided(vec![
                (Err(OutOfDate), true),
                (value("second"), true),
                third()
            ]),
            (2, 1, "second".to_owned())
        );
        // A value that fails its end check is returned nowhere.
        assert_eq!(
            decided(vec![
                (value("first"), false),
                (value("second"), true),
                third()
            ]),
            (2, 2, "second".to_owned())
        );
        assert_eq!(
            decided(vec![
                (Err(OutOfDate), true),
                (error(io::Error::new(ErrorKind::NotFound, "gone")), true),
                third()
            ]),
            (2, 1, "error NotFound: gone".to_owned())
        );
        // Both out of date, in each of the two ways: the refusal.
        assert_eq!(
            decided(vec![
                (Err(OutOfDate), true),
                (Err(OutOfDate), true),
                third()
            ]),
            (2, 0, refusal.clone())
        );
        assert_eq!(
            decided(vec![
                (value("first"), false),
                (value("second"), false),
                third()
            ]),
            (2, 2, refusal.clone())
        );
        assert_eq!(
            decided(vec![
                (Err(OutOfDate), true),
                (value("second"), false),
                third()
            ]),
            (2, 1, refusal.clone())
        );
        // An error is thrown away like a value when its attempt does not hold.
        let full = io::Error::other("more than 4 symbolic links were read");
        assert_eq!(
            decided(vec![(error(full), false), (value("second"), true), third()]),
            (2, 2, "second".to_owned())
        );
        let gone = io::Error::new(ErrorKind::NotFound, "gone");
        assert_eq!(
            decided(vec![(error(gone), false), (Err(OutOfDate), true), third()]),
            (2, 1, refusal)
        );
    }

    // Case 44.
    #[test]
    fn a_scan_whose_link_changed_is_made_a_second_time_and_then_refused() {
        // (1) The link is replaced directly after the first listing of the space folder:
        // the first attempt is thrown away, and the second gives the second tree.
        let folder = folder();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let first = format!("{c}/r1/space");
        let second = format!("{c}/r2/space");
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_list = Box::new(|listed| {
            if listed == first.as_bytes() && !replaced {
                replaced = true;
                put(&cur, "r2");
            }
        });
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(shown_scan(&found), two(&s));
        assert_eq!((staged.listed(&first), staged.listed(&second)), (1, 1));
        // The walk and the end check of each attempt.
        assert_eq!(staged.asked_text(&cur), 4);
        drop(staged);

        // (2) The link is replaced after that listing in each attempt, and in every
        // further one that there might be: two attempts, and the refusal.
        let folder = folder_again();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let first = format!("{c}/r1/space");
        let second = format!("{c}/r2/space");
        let mut staged = Staged::new();
        staged.after_list = Box::new(|listed| {
            if listed == first.as_bytes() {
                put(&cur, "r2");
            } else if listed == second.as_bytes() {
                put(&cur, "r1");
            }
        });
        assert_eq!(
            scan_read(scan(&mut staged, &s)),
            (s.clone(), ErrorKind::Other, CHANGED_TEXT.to_owned())
        );
        assert_eq!((staged.listed(&first), staged.listed(&second)), (1, 1));
        assert_eq!(staged.asked_text(&cur), 4);
        drop(staged);

        // (3) Nothing moves: one attempt, and the link is read in the walk and at the end.
        let folder = folder_again();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let mut staged = Staged::new();
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(shown_scan(&found), one(&s));
        assert_eq!(staged.listed(&format!("{c}/r1/space")), 1);
        assert_eq!(staged.asked_text(&cur), 2);
        assert_eq!(staged.log.last().unwrap(), &format!("link {cur}"));
    }

    /// A second layout in one test.
    fn folder_again() -> Folder {
        folder()
    }

    // Case 45.
    #[test]
    fn a_scan_of_a_tree_that_is_emptied_after_its_link_left_it_gives_the_new_tree() {
        let folder = folder();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let first = format!("{c}/r1/space");
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.after_list = Box::new(|listed| {
            if listed == first.as_bytes() && !replaced {
                replaced = true;
                put(&cur, "r2");
                for name in ["a/pero/x.yaml", "b/pero/x.yaml", "b/pero/y.yaml"] {
                    fs::remove_file(format!("{first}/{name}")).unwrap();
                }
            }
        });
        // Without the end check this is the two sources of the first tree with no file
        // and no fault.
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(shown_scan(&found), two(&s));
        assert_eq!(staged.listed(&first), 1);
    }

    // Case 46.
    #[test]
    fn a_lookup_whose_link_changed_is_made_a_second_time_and_then_refused() {
        let layout = |c: &str| {
            mk_dir(&format!("{c}/k/r1/apps/app"));
            mk_dir(&format!("{c}/park/r2/apps/app"));
            mk_dir(&format!("{c}/main/app"));
            mk_link(&format!("{c}/k/cur"), "r1");
        };
        // The move of a deploy that takes the old tree away at once.
        let deploy = |c: &str, from: &str, to: &str| {
            fs::rename(format!("{c}/park/{to}"), format!("{c}/k/{to}")).unwrap();
            put(&format!("{c}/k/cur"), to);
            fs::rename(format!("{c}/k/{from}"), format!("{c}/park/{from}")).unwrap();
        };

        // (1) The tree is moved away directly after the first question for the link. The
        // first attempt finds the folder of the second root; its end check throws it away.
        let folder = folder();
        let c = &folder.c;
        layout(c);
        let cur = format!("{c}/k/cur");
        let roots = [format!("{c}/k/cur/apps"), format!("{c}/main")];
        let mut asked = 0;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() {
                asked += 1;
                if asked == 1 {
                    deploy(c, "r1", "r2");
                }
            }
        });
        assert_eq!(
            lookup(&mut staged, "app", &roots).unwrap(),
            format!("{c}/k/cur/apps/app")
        );
        // Two attempts: the walk and the end check of each.
        assert_eq!(staged.asked_text(&cur), 4);
        // The folder that is found is asked about by the walk (text of 139) and by the look.
        assert_eq!(staged.asked_about(&format!("{c}/main/app")), 2);
        drop(staged);

        // (2) The same in the first attempt and the reverse in the second: the refusal,
        // with the candidate of the first root.
        let folder = folder_again();
        let c = &folder.c;
        layout(c);
        let cur = format!("{c}/k/cur");
        let roots = [format!("{c}/k/cur/apps"), format!("{c}/main")];
        let mut asked = 0;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() {
                asked += 1;
                // The first question of the first attempt, and the first of the second,
                // which comes after the end check of the first.
                if asked == 1 {
                    deploy(c, "r1", "r2");
                } else if asked == 3 {
                    deploy(c, "r2", "r1");
                }
            }
        });
        assert_eq!(
            lookup_read(lookup(&mut staged, "app", &roots)),
            (
                "app".to_owned(),
                format!("{c}/k/cur/apps/app"),
                ErrorKind::Other,
                CHANGED_TEXT.to_owned()
            )
        );
        assert_eq!(staged.asked_text(&cur), 4);
        drop(staged);

        // The second layout: two roots behind one link are asked within one attempt, so
        // the link is read once for both, and once at the end.
        let folder = folder_again();
        let c = &folder.c;
        mk_dir(&format!("{c}/r1/a/app"));
        mk_dir(&format!("{c}/r1/b"));
        mk_link(&format!("{c}/cur"), "r1");
        let roots = [format!("{c}/cur/b"), format!("{c}/cur/a")];
        let mut staged = Staged::new();
        assert_eq!(
            lookup(&mut staged, "app", &roots).unwrap(),
            format!("{c}/cur/a/app")
        );
        assert_eq!(staged.asked_text(&format!("{c}/cur")), 2);
        assert_eq!(staged.log.last().unwrap(), &format!("link {c}/cur"));
    }

    /// An entry of a file system that a test builds.
    enum Built {
        Folder {
            mode: u32,
            owner: u32,
            names: Vec<&'static str>,
        },
        File,
        /// A link; without a text it is one whose text may not be read.
        Link {
            owner: u32,
            text: Option<&'static str>,
        },
    }

    /// The questions answered from built values alone: no file system is asked.
    struct BuiltAsk {
        entries: BTreeMap<&'static str, Built>,
        user: u32,
    }

    impl Ask for BuiltAsk {
        type Names = std::vec::IntoIter<io::Result<Vec<u8>>>;

        fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
            let entry = std::str::from_utf8(entry).unwrap();
            if let Some(folder) = entry.strip_suffix("/.") {
                return Err(match self.entries.get(folder) {
                    Some(Built::Folder { .. }) => ErrorKind::InvalidInput.into(),
                    Some(_) => ErrorKind::NotADirectory.into(),
                    None => ErrorKind::NotFound.into(),
                });
            }
            match self.entries.get(entry) {
                Some(Built::Link {
                    text: Some(text), ..
                }) => Ok(text.as_bytes().to_vec()),
                Some(Built::Link { text: None, .. }) => Err(ErrorKind::PermissionDenied.into()),
                Some(_) => Err(ErrorKind::InvalidInput.into()),
                None => Err(ErrorKind::NotFound.into()),
            }
        }

        fn about(&mut self, entry: &[u8]) -> io::Result<About> {
            let entry = std::str::from_utf8(entry).unwrap();
            let (kind, mode, owner) = match self.entries.get(entry) {
                Some(Built::Folder { mode, owner, .. }) => (Kind::Folder, *mode, *owner),
                Some(Built::File) => (Kind::File, 0o644, self.user),
                Some(Built::Link { owner, .. }) => (Kind::Link, 0o777, *owner),
                None => return Err(ErrorKind::NotFound.into()),
            };
            Ok(About {
                kind,
                mode,
                owner,
                stamp: Stamp::default(),
            })
        }

        fn user(&mut self) -> u32 {
            self.user
        }

        fn list(&mut self, folder: &[u8]) -> io::Result<Self::Names> {
            match self.entries.get(std::str::from_utf8(folder).unwrap()) {
                Some(Built::Folder { names, .. }) => Ok(names
                    .iter()
                    .map(|name| Ok(name.as_bytes().to_vec()))
                    .collect::<Vec<_>>()
                    .into_iter()),
                Some(_) => Err(ErrorKind::NotADirectory.into()),
                None => Err(ErrorKind::NotFound.into()),
            }
        }
    }

    /// A folder `/pub` of the mode 1777 that belongs to the user 0, with links of the
    /// users 501, 502 and 0 that each lead to a source, and with `dark`, when it is asked
    /// for, a link of the reader whose text may not be read. The reader is the user 502.
    fn shared_folder(dark: bool) -> BuiltAsk {
        let plain = |names: &[&'static str]| Built::Folder {
            mode: 0o755,
            owner: 0,
            names: names.to_vec(),
        };
        let mut names = vec!["l501", "l502", "l0"];
        if dark {
            names.push("dark");
        }
        let mut entries = BTreeMap::from([
            (
                "/pub",
                Built::Folder {
                    mode: 0o1777,
                    owner: 0,
                    names,
                },
            ),
            (
                "/pub/l501",
                Built::Link {
                    owner: 501,
                    text: Some("/src/a"),
                },
            ),
            (
                "/pub/l502",
                Built::Link {
                    owner: 502,
                    text: Some("/src/b"),
                },
            ),
            (
                "/pub/l0",
                Built::Link {
                    owner: 0,
                    text: Some("/src/c"),
                },
            ),
            ("/src", plain(&["a", "b", "c"])),
            ("/src/a", plain(&["pero", "sp"])),
            ("/src/a/pero", plain(&["w.yaml"])),
            ("/src/a/pero/w.yaml", Built::File),
            ("/src/a/sp", plain(&["pero"])),
            ("/src/a/sp/pero", plain(&["w.yaml"])),
            ("/src/a/sp/pero/w.yaml", Built::File),
            ("/src/b", plain(&["pero"])),
            ("/src/b/pero", plain(&["w.yaml"])),
            ("/src/b/pero/w.yaml", Built::File),
            ("/src/c", plain(&["pero"])),
            ("/src/c/pero", plain(&["w.yaml"])),
            ("/src/c/pero/w.yaml", Built::File),
        ]);
        if dark {
            entries.insert(
                "/pub/dark",
                Built::Link {
                    owner: 502,
                    text: None,
                },
            );
        }
        BuiltAsk { entries, user: 502 }
    }

    /// The faults of a scan: the path, the kind and the text of the cause of each.
    fn faults_of(scan: &SpaceScan) -> Vec<(String, ErrorKind, String)> {
        scan.faults()
            .iter()
            .map(|fault| match fault {
                ScanEntryError::Read { path, source } => {
                    (path.clone(), source.kind(), source.to_string())
                }
                other => panic!("unexpected fault: {other:?}"),
            })
            .collect()
    }

    // Case 47.
    #[test]
    fn a_link_of_another_user_and_a_link_that_may_not_be_read_in_a_scan_and_a_lookup() {
        let denied = ErrorKind::PermissionDenied;
        let foreign = "the symbolic link /pub/l501 is not followed: it belongs to the user with the id 501, and every user may write the folder that holds it".to_owned();
        let unreadable =
            "the symbolic link /pub/dark may not be read by the user of the daemon".to_owned();
        let roots = ["/pub".to_owned()];

        // (a) The shared folder is the space folder: an entry is at the last part of its
        // question. The links of the reader and of the owner of the folder are sources.
        let found = scan(&mut shared_folder(false), "/pub").unwrap();
        assert_eq!(found.sources(), ["/pub/l0", "/pub/l502"]);
        assert_eq!(found.files().len(), 2);
        assert_eq!(
            faults_of(&found),
            [("/pub/l501".to_owned(), denied, foreign.clone())]
        );
        // (b) The space folder is itself the link of the other user.
        assert_eq!(
            scan_read(scan(&mut shared_folder(false), "/pub/l501")),
            ("/pub/l501".to_owned(), denied, foreign.clone())
        );
        // (c) A link that stands for a folder above is followed whoever owns it.
        let found = scan(&mut shared_folder(false), "/pub/l501/sp").unwrap();
        assert_eq!(found.sources(), ["/pub/l501/sp"]);
        assert_eq!(found.files().len(), 1);
        assert!(found.faults().is_empty());
        // (d) The candidate of a lookup ends in the link.
        assert_eq!(
            lookup_read(lookup(&mut shared_folder(false), "l501", &roots)),
            (
                "l501".to_owned(),
                "/pub/l501".to_owned(),
                denied,
                foreign.clone()
            )
        );
        // The link of the reader is followed there.
        assert_eq!(
            lookup(&mut shared_folder(false), "l502", &roots).unwrap(),
            "/pub/l502"
        );

        // (e) A link whose text may not be read cannot be followed anywhere.
        let found = scan(&mut shared_folder(true), "/pub").unwrap();
        assert_eq!(found.sources(), ["/pub/l0", "/pub/l502"]);
        assert_eq!(
            faults_of(&found),
            [
                ("/pub/dark".to_owned(), denied, unreadable.clone()),
                ("/pub/l501".to_owned(), denied, foreign)
            ]
        );
        for folder in ["/pub/dark", "/pub/dark/sp"] {
            assert_eq!(
                scan_read(scan(&mut shared_folder(true), folder)),
                (folder.to_owned(), denied, unreadable.clone())
            );
        }
        assert_eq!(
            lookup_read(lookup(&mut shared_folder(true), "dark", &roots)),
            (
                "dark".to_owned(),
                "/pub/dark".to_owned(),
                denied,
                unreadable.clone()
            )
        );
        assert_eq!(
            lookup_read(lookup(&mut shared_folder(true), "dark/sp", &roots)),
            (
                "dark/sp".to_owned(),
                "/pub/dark/sp".to_owned(),
                denied,
                unreadable
            )
        );
    }

    // Case 48.
    #[test]
    fn an_attempt_keeps_as_many_texts_as_its_bound_and_one_more_is_its_error() {
        let folder = folder();
        let c = &folder.c;
        let space = format!("{c}/space");
        // A workflow file that is a link through one more link: two texts.
        let add = |n: usize| {
            mk_file(&format!("{c}/store/f{n}"), b"x");
            mk_link(&format!("{c}/store/m{n}"), &format!("f{n}"));
            mk_link(
                &format!("{space}/app/pero/w{n}.yaml"),
                &format!("../../../store/m{n}"),
            );
        };
        add(1);
        add(2);

        // Exactly as many texts as the bound are no error.
        let mut staged = Staged::new();
        let found = scan_with(&mut staged, &space, MAX_SCAN_ENTRIES, 4).unwrap();
        assert_eq!(found.files().len(), 2);
        assert!(found.faults().is_empty());

        add(3);
        let mut staged = Staged::new();
        assert_eq!(
            scan_read(scan_with(&mut staged, &space, MAX_SCAN_ENTRIES, 4)),
            (
                space.clone(),
                ErrorKind::Other,
                "more than 4 symbolic links were read".to_owned()
            )
        );
        // Five texts were read, and the fifth did not fit. Nothing was asked after it but
        // the end check, with one question for each of the four kept links. One attempt.
        let links: Vec<&String> = staged
            .log
            .iter()
            .filter(|line| line.starts_with("link "))
            .collect();
        assert_eq!(links.len(), 9, "{:?}", staged.log);
        let tail = &staged.log[staged.log.len() - 5..];
        assert!(
            tail.iter().all(|line| line.starts_with("link ")),
            "{tail:?}"
        );
        let mut kept: Vec<&String> = links[..4].to_vec();
        kept.sort();
        let mut checked: Vec<&String> = tail[1..].iter().collect();
        checked.sort();
        assert_eq!(kept, checked);
        assert!(!kept.contains(&&tail[0]));
        assert_eq!(staged.listed(&space), 1);

        // The lookup: the error names the candidate that was being asked.
        mk_dir(&format!("{c}/x/d/app"));
        mk_link(&format!("{c}/x/a"), "b");
        mk_link(&format!("{c}/x/b"), "d");
        let roots = [format!("{c}/nothing"), format!("{c}/x/a")];
        assert_eq!(
            resolve_with(&mut System, 2, Some("app"), &roots, None).unwrap(),
            format!("{c}/x/a/app")
        );
        assert_eq!(
            lookup_read(resolve_with(&mut System, 1, Some("app"), &roots, None)),
            (
                "app".to_owned(),
                format!("{c}/x/a/app"),
                ErrorKind::Other,
                "more than 1 symbolic links were read".to_owned()
            )
        );
    }

    // The tests of task 139-config-links-macos-26: a link whose text the system does not
    // give is still a link. The case numbers below are those of its test cases. The cases
    // 32 and 34 stand in the test of 136
    // `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again`.

    const MOVED_TEXT: &str =
        "a symbolic link took the place of a part of the path while it was read";

    fn no_text() -> io::Result<Vec<u8>> {
        Err(io::Error::from(ErrorKind::InvalidInput))
    }

    /// "The text of `entry` gives no text `k` times": the first `k` questions for it are
    /// answered with an error of the kind `InvalidInput`, every later one by the system.
    fn no_text_times(entry: &str, k: usize) -> TextAt<'_> {
        Box::new(move |asked, nth| (asked == entry.as_bytes() && nth <= k).then(no_text))
    }

    /// Whether no question of the record names a path that holds `text`.
    fn none_names(staged: &Staged<'_>, text: &str) -> bool {
        staged
            .texts
            .iter()
            .chain(&staged.abouts)
            .chain(&staged.lists)
            .all(|asked| !asked.contains(text))
    }

    // Case 20.
    #[test]
    fn a_link_whose_text_does_not_come_at_once_is_asked_again_and_followed() {
        for k in [1, 15] {
            let folder = folder();
            let c = &folder.c;
            mk_file(&format!("{c}/r1/f"), b"x");
            mk_link(&format!("{c}/cur"), "r1");
            let cur = format!("{c}/cur");
            let mut staged = Staged::new();
            staged.text_at = no_text_times(&cur, k);
            let walked = walk(&mut staged, format!("{c}/cur/f").as_bytes()).unwrap();
            assert_eq!(walked, at(&format!("{c}/r1/f"), 1), "k = {k}");
            assert_eq!(staged.asked_text(&cur), k + 1, "k = {k}");
            assert_eq!(staged.asked_about(&cur), k, "k = {k}");
            // The link is never a part of a path that the system is asked for.
            assert!(none_names(&staged, &format!("{cur}/")), "{:?}", staged.log);
            // The questions for the link come one after the other, in place.
            let first = staged
                .log
                .iter()
                .position(|line| line.ends_with(&cur))
                .unwrap();
            let mut in_place = Vec::new();
            for _ in 0..k {
                in_place.push(format!("text {cur}"));
                in_place.push(format!("about {cur}"));
            }
            in_place.push(format!("link {cur}"));
            assert_eq!(staged.log[first..first + 2 * k + 1], in_place, "k = {k}");
        }
    }

    // Case 21: the layout of case 30 of `config_links`.
    #[test]
    fn a_read_behind_a_link_without_a_text_two_times_gives_the_file_in_one_attempt() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/k/own"), b"the bytes of the test");
        mk_link(&format!("{c}/k/prod"), "own");
        let prod = format!("{c}/k/prod");
        let mut staged = Staged::new();
        staged.text_at = no_text_times(&prod, 2);
        let opened = open_with(&mut staged, prod.as_bytes()).unwrap();
        assert_eq!(bytes_of(opened), b"the bytes of the test");
        assert_eq!(staged.asked_text(&prod), 3, "{:?}", staged.log);
        assert_eq!(staged.asked_about(&prod), 2, "{:?}", staged.log);
        // One attempt: every part of `c` was asked for its text once.
        assert_eq!(staged.asked_text(c), 1, "{:?}", staged.log);
    }

    // Case 22: the layout of case 27 of `config_links`.
    #[test]
    fn a_lookup_behind_a_link_without_a_text_asks_nothing_through_the_link() {
        let folder = folder();
        let c = &folder.c;
        mk_dir(&format!("{c}/r1/apps/app"));
        mk_dir(&format!("{c}/r2/apps"));
        mk_dir(&format!("{c}/main/app"));
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let roots = [format!("{c}/cur/apps"), format!("{c}/main")];
        let mut staged = Staged::new();
        staged.text_at = no_text_times(&cur, 1);
        assert_eq!(
            lookup(&mut staged, "app", &roots).unwrap(),
            format!("{c}/cur/apps/app")
        );
        // Without a text, with one, and at the end check.
        assert_eq!(staged.asked_text(&cur), 3, "{:?}", staged.log);
        assert_eq!(staged.asked_about(&cur), 1, "{:?}", staged.log);
        // One attempt: every part of `c` was asked for its text once.
        assert_eq!(staged.asked_text(c), 1, "{:?}", staged.log);
        assert_eq!(staged.log.last().unwrap(), &format!("link {cur}"));
        assert!(none_names(&staged, &format!("{cur}/")), "{:?}", staged.log);
    }

    // Case 23: the layout of case 20 of `config_links`.
    #[test]
    fn a_scan_behind_a_link_without_a_text_keeps_the_text_and_gives_one_tree() {
        let folder = folder();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let first = format!("{c}/r1/space");
        let second = format!("{c}/r2/space");
        let mut replaced = false;
        let mut staged = Staged::new();
        staged.text_at = no_text_times(&cur, 1);
        staged.after_list = Box::new(|listed| {
            if listed == first.as_bytes() && !replaced {
                replaced = true;
                put(&cur, "r2");
            }
        });
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(shown_scan(&found), two(&s), "{:?}", staged.log);
        // The first attempt read the first tree by the kept text and was thrown away by
        // its end check; the second read the second tree.
        assert_eq!((staged.listed(&first), staged.listed(&second)), (1, 1));
        // Without a text and with one in the first walk, the end check of the first
        // attempt, and the walk and the end check of the second.
        assert_eq!(staged.asked_text(&cur), 5, "{:?}", staged.log);
        assert!(none_names(&staged, &format!("{cur}/")), "{:?}", staged.log);
    }

    // Case 24: the layout of case 23 of `config_links`.
    #[test]
    fn two_files_behind_one_link_without_a_text_are_of_one_tree() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/a"), b"1");
        mk_file(&format!("{c}/r1/b"), b"1");
        mk_file(&format!("{c}/r2/a"), b"22");
        mk_file(&format!("{c}/r2/b"), b"22");
        mk_link(&format!("{c}/cur"), "r1");
        mk_link(&format!("{c}/space/app/pero/a.yaml"), "../../../cur/a");
        mk_link(&format!("{c}/space/app/pero/b.yaml"), "../../../cur/b");
        let cur = format!("{c}/cur");
        let s = format!("{c}/space");
        let mut staged = Staged::new();
        // The first answer for `cur` is no text; at the second question the link is
        // replaced, and the system answers.
        staged.text_at = Box::new(|asked, nth| {
            if asked != cur.as_bytes() {
                return None;
            }
            if nth == 1 {
                return Some(no_text());
            }
            if nth == 2 {
                put(&cur, "r2");
            }
            None
        });
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(
            shown_scan(&found),
            (
                vec![format!("{s}/app")],
                vec![
                    format!("{s}/app/pero/a.yaml:2"),
                    format!("{s}/app/pero/b.yaml:2")
                ],
                vec![]
            ),
            "{:?}",
            staged.log
        );
        // Without a text, with `r2`, and at the end check: the walk of the second file
        // took the kept text. One attempt.
        assert_eq!(staged.asked_text(&cur), 3, "{:?}", staged.log);
        assert_eq!(staged.asked_about(&cur), 1, "{:?}", staged.log);
        assert_eq!(staged.listed(&s), 1);
        assert!(none_names(&staged, &format!("{cur}/")), "{:?}", staged.log);
    }

    // Case 25. The double fails the test at the 1 001st question for one text, as every
    // `Staged` does, so a walk without a bound fails the case and does not hang the test
    // program.
    #[test]
    fn a_link_that_never_gives_its_text_ends_the_attempt_after_sixteen_questions() {
        assert_eq!(MAX_TEXT_ASKS, 16);

        // (a) The walk.
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/f"), b"x");
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let mut staged = Staged::new();
        assert_eq!(staged.most_texts, 1000);
        staged.text_at = no_text_times(&cur, usize::MAX);
        let result = walk(&mut staged, format!("{c}/cur/f").as_bytes());
        assert!(
            matches!(
                result,
                Err(Stopped {
                    why: Halt::OutOfDate,
                    links: 0
                })
            ),
            "{result:?}"
        );
        assert_eq!(staged.asked_text(&cur), 16);
        assert_eq!(staged.asked_about(&cur), 16);
        // Nothing is asked after them.
        let tail = &staged.log[staged.log.len() - 32..];
        for pair in tail.chunks(2) {
            assert_eq!(pair, [format!("text {cur}"), format!("about {cur}")]);
        }
        assert!(none_names(&staged, &format!("{cur}/")));
        drop(staged);

        // (b) The read of a file: two attempts, and the error of 136 X8.
        let folder = folder_again();
        let c = &folder.c;
        mk_file(&format!("{c}/k/own"), b"the bytes of the test");
        mk_link(&format!("{c}/k/prod"), "own");
        let prod = format!("{c}/k/prod");
        let mut staged = Staged::new();
        assert_eq!(staged.most_texts, 1000);
        staged.text_at = no_text_times(&prod, usize::MAX);
        let error = refused_io(open_with(&mut staged, prod.as_bytes()));
        assert_eq!(
            (error.kind(), error.to_string()),
            (ErrorKind::Other, MOVED_TEXT.to_owned())
        );
        assert_eq!(staged.asked_text(&prod), 32);
        assert_eq!(staged.asked_about(&prod), 32);
        // Nothing was opened: no question names the file, and the last one is about the
        // link.
        assert!(none_names(&staged, &format!("{c}/k/own")));
        assert_eq!(staged.log.last().unwrap(), &format!("about {prod}"));
        drop(staged);

        // (c) The scan: two attempts without an end check, and the refusal of 137 E4.
        let folder = folder_again();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let mut staged = Staged::new();
        assert_eq!(staged.most_texts, 1000);
        staged.text_at = no_text_times(&cur, usize::MAX);
        assert_eq!(
            scan_read(scan(&mut staged, &s)),
            (s.clone(), ErrorKind::Other, CHANGED_TEXT.to_owned())
        );
        assert!(staged.lists.is_empty(), "{:?}", staged.lists);
        assert_eq!(staged.asked_text(&cur), 32);
        assert_eq!(staged.asked_about(&cur), 32);
        assert_eq!(staged.log.last().unwrap(), &format!("about {cur}"));
        drop(staged);

        // (d) The lookup: the same refusal, with the candidate of the first root.
        let folder = folder_again();
        let c = &folder.c;
        mk_dir(&format!("{c}/r1/apps/app"));
        mk_dir(&format!("{c}/r2/apps"));
        mk_dir(&format!("{c}/main/app"));
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let roots = [format!("{c}/cur/apps"), format!("{c}/main")];
        let mut staged = Staged::new();
        assert_eq!(staged.most_texts, 1000);
        staged.text_at = no_text_times(&cur, usize::MAX);
        assert_eq!(
            lookup_read(lookup(&mut staged, "app", &roots)),
            (
                "app".to_owned(),
                format!("{c}/cur/apps/app"),
                ErrorKind::Other,
                CHANGED_TEXT.to_owned()
            )
        );
        assert!(
            none_names(&staged, &format!("{c}/main")),
            "{:?}",
            staged.log
        );
        assert_eq!(staged.asked_text(&cur), 32);
        assert_eq!(staged.asked_about(&cur), 32);
    }

    // Case 26.
    #[test]
    fn an_error_of_the_question_about_an_entry_ends_the_walk() {
        // (a) The file is removed directly after the first question for its text.
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/f"), b"x");
        let f = format!("{c}/f");
        let mut removed = false;
        let mut staged = Staged::new();
        staged.after_text = Box::new(|entry| {
            if entry == f.as_bytes() && !removed {
                removed = true;
                fs::remove_file(&f).unwrap();
            }
        });
        let (error, links) = io_of(walk(&mut staged, f.as_bytes()));
        assert_eq!((error.kind(), links), (ErrorKind::NotFound, 0));
        assert_eq!((staged.asked_text(&f), staged.asked_about(&f)), (1, 1));
        assert_eq!(staged.log.last().unwrap(), &format!("about {f}"));
        drop(staged);

        // (b) The question about the entry is refused: the part is not added, so nothing
        // is asked below it.
        mk_file(&format!("{c}/g/h"), b"x");
        let g = format!("{c}/g");
        let mut staged = Staged::new();
        staged.about_at = Box::new(|entry, _| {
            (entry == g.as_bytes()).then(|| Err(io::Error::from(ErrorKind::PermissionDenied)))
        });
        let (error, links) = io_of(walk(&mut staged, format!("{g}/h").as_bytes()));
        assert_eq!((error.kind(), links), (ErrorKind::PermissionDenied, 0));
        assert!(!error.to_string().contains("symbolic link"));
        assert_eq!((staged.asked_text(&g), staged.asked_about(&g)), (1, 1));
        assert_eq!(staged.log.last().unwrap(), &format!("about {g}"));
    }

    // Case 27.
    #[test]
    fn a_question_without_a_text_counts_no_link() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/f"), b"x");
        // `l1` is the head of a chain of 40 links, `m1` of one of 41.
        for n in 1..=40 {
            let to = if n == 40 {
                "f".to_owned()
            } else {
                format!("l{}", n + 1)
            };
            mk_link(&format!("{c}/l{n}"), &to);
        }
        for n in 1..=41 {
            let to = if n == 41 {
                "f".to_owned()
            } else {
                format!("m{}", n + 1)
            };
            mk_link(&format!("{c}/m{n}"), &to);
        }
        // The text of every link gives no text 1 time.
        let chain = |asked: &[u8]| {
            asked
                .strip_prefix(c.as_bytes())
                .is_some_and(|below| below.starts_with(b"/l") || below.starts_with(b"/m"))
        };

        let mut staged = Staged::new();
        staged.text_at = Box::new(|asked, nth| (chain(asked) && nth == 1).then(no_text));
        let walked = walk(&mut staged, format!("{c}/l1").as_bytes()).unwrap();
        assert_eq!(walked, at(&format!("{c}/f"), 40));
        for n in 1..=40 {
            let link = format!("{c}/l{n}");
            assert_eq!(
                (staged.asked_text(&link), staged.asked_about(&link)),
                (2, 1),
                "{link}"
            );
        }
        drop(staged);

        let mut staged = Staged::new();
        staged.text_at = Box::new(|asked, nth| (chain(asked) && nth == 1).then(no_text));
        let (error, links) = io_of(walk(&mut staged, format!("{c}/m1").as_bytes()));
        assert_eq!(
            (error.kind(), error.to_string(), links),
            (ErrorKind::Other, TOO_MANY_TEXT.to_owned(), 41)
        );
    }

    // Case 28: the layout of case 48 of 136.
    #[test]
    fn a_kept_text_is_the_answer_and_neither_question_is_asked_for_its_link() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/r1/a"), b"one");
        mk_file(&format!("{c}/r2/b"), b"two");
        mk_file(&format!("{c}/r1/b"), b"three");
        mk_file(&format!("{c}/r2/a"), b"four");
        mk_link(&format!("{c}/r1/s"), "../cur/a");
        mk_link(&format!("{c}/r2/s"), "../cur/b");
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let mut asked = 0;
        let mut staged = Staged::new();
        staged.text_at = no_text_times(&cur, 1);
        // Directly after the second question for `cur`, which gives the text, the link is
        // replaced.
        staged.after_text = Box::new(|entry| {
            if entry == cur.as_bytes() {
                asked += 1;
                if asked == 2 {
                    put(&cur, "r2");
                }
            }
        });
        let walked = walk(&mut staged, format!("{c}/cur/s").as_bytes()).unwrap();
        assert_eq!(walked, at(&format!("{c}/r1/a"), 3), "{:?}", staged.log);
        assert_eq!(staged.asked_text(&cur), 2);
        assert_eq!(staged.asked_about(&cur), 1);
        drop(staged);
        assert_eq!(fs::read_link(&cur).unwrap().to_str(), Some("r2"));
    }

    /// A double over built values in which the first questions for the text of some
    /// entries fail, by their number, with the kinds that the test names. It records the
    /// questions for a text and about an entry.
    struct Scripted {
        built: BuiltAsk,
        script: BTreeMap<&'static str, Vec<ErrorKind>>,
        texts: Vec<String>,
        abouts: Vec<String>,
    }

    impl Ask for Scripted {
        type Names = std::vec::IntoIter<io::Result<Vec<u8>>>;

        fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
            let name = std::str::from_utf8(entry).unwrap().to_owned();
            let before = self.texts.iter().filter(|asked| **asked == name).count();
            let staged = self
                .script
                .get(name.as_str())
                .and_then(|kinds| kinds.get(before))
                .copied();
            self.texts.push(name);
            match staged {
                Some(kind) => Err(kind.into()),
                None => self.built.text(entry),
            }
        }

        fn about(&mut self, entry: &[u8]) -> io::Result<About> {
            self.abouts
                .push(std::str::from_utf8(entry).unwrap().to_owned());
            self.built.about(entry)
        }

        fn user(&mut self) -> u32 {
            self.built.user()
        }

        fn list(&mut self, folder: &[u8]) -> io::Result<Self::Names> {
            self.built.list(folder)
        }
    }

    // Case 29.
    #[test]
    fn the_folder_questions_and_the_rules_of_a_link_are_as_they_were() {
        // (a) A question for a path that ends with `/.` is asked once, and no question
        // about an entry follows it.
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/d/f"), b"x");
        let dot = format!("{c}/d/.");
        let once = |staged: &Staged<'_>| {
            assert!(
                staged.abouts.iter().all(|asked| !asked.ends_with("/.")),
                "{:?}",
                staged.abouts
            );
            let dots: Vec<&String> = staged
                .texts
                .iter()
                .filter(|asked| asked.ends_with("/."))
                .collect();
            assert_eq!(dots, [&dot], "{:?}", staged.log);
            // What follows the question is no question about an entry of that path.
            let asked = staged
                .log
                .iter()
                .position(|line| *line == format!("text {dot}"))
                .unwrap();
            if let Some(next) = staged.log.get(asked + 1) {
                assert!(next.starts_with("text "), "{:?}", staged.log);
            }
        };
        let mut staged = Staged::new();
        let walked = walk(&mut staged, format!("{c}/d/../d/f").as_bytes()).unwrap();
        assert_eq!(walked, at(&format!("{c}/d/f"), 0));
        once(&staged);
        let mut staged = Staged::new();
        let walked = walk(&mut staged, format!("{c}/d/").as_bytes()).unwrap();
        assert_eq!(walked, at(&format!("{c}/d"), 0));
        once(&staged);
        let mut staged = Staged::new();
        assert_eq!(
            lookup(&mut staged, "d", std::slice::from_ref(c)).unwrap(),
            format!("{c}/d")
        );
        once(&staged);

        // (b) The rules of 136 X13 and X14 are applied after a text came, by whichever
        // question, and to an error of any of the questions for the text.
        let entries = BTreeMap::from([
            (
                "/pub",
                Built::Folder {
                    mode: 0o1777,
                    owner: 0,
                    names: vec!["l501", "dark"],
                },
            ),
            (
                "/pub/l501",
                Built::Link {
                    owner: 501,
                    text: Some("/src/f"),
                },
            ),
            (
                "/pub/dark",
                Built::Link {
                    owner: 502,
                    text: Some("/src/f"),
                },
            ),
            (
                "/src",
                Built::Folder {
                    mode: 0o755,
                    owner: 0,
                    names: vec!["f"],
                },
            ),
            ("/src/f", Built::File),
        ]);
        let mut scripted = Scripted {
            built: BuiltAsk { entries, user: 502 },
            script: BTreeMap::from([
                ("/pub/l501", vec![ErrorKind::InvalidInput]),
                (
                    "/pub/dark",
                    vec![ErrorKind::InvalidInput, ErrorKind::PermissionDenied],
                ),
            ]),
            texts: Vec::new(),
            abouts: Vec::new(),
        };
        // The text comes at the second question: the link of another user at the last
        // part of a shared folder.
        let (error, links) = io_of(walk(&mut scripted, b"/pub/l501"));
        assert_eq!((error.kind(), links), (ErrorKind::PermissionDenied, 0));
        assert_eq!(
            error.to_string(),
            "the symbolic link /pub/l501 is not followed: it belongs to the user with the id 501, and every user may write the folder that holds it"
        );
        assert_eq!(scripted.texts, ["/pub", "/pub/l501", "/pub/l501"]);
        assert_eq!(scripted.abouts, ["/pub", "/pub/l501", "/pub", "/pub/l501"]);
        // No text, and then a text that may not be read.
        scripted.texts.clear();
        scripted.abouts.clear();
        let (error, links) = io_of(walk(&mut scripted, b"/pub/dark"));
        assert_eq!((error.kind(), links), (ErrorKind::PermissionDenied, 0));
        assert_eq!(
            error.to_string(),
            "the symbolic link /pub/dark may not be read by the user of the daemon"
        );
        assert_eq!(scripted.texts, ["/pub", "/pub/dark", "/pub/dark"]);
        assert_eq!(scripted.abouts, ["/pub", "/pub/dark", "/pub/dark"]);
    }

    /// A read, a scan or a lookup as a text that can be compared: the kind of the error
    /// with what carries it, or what was returned.
    fn read_shown(ask: &mut impl Ask, path: &str) -> String {
        match open_with(ask, path.as_bytes()) {
            Ok(opened) => format!("bytes {:?}", bytes_of(opened)),
            Err(Refused::NotAFile) => "not a file".to_owned(),
            Err(Refused::Io(error)) => format!("refused {:?}", error.kind()),
        }
    }

    fn scan_shown(ask: &mut impl Ask, folder: &str) -> String {
        match scan(ask, folder) {
            Ok(found) => format!("scan {:?}", shown_scan(&found)),
            Err(ScanError::Read { path, source }) if path == folder => {
                format!("read {:?}", source.kind())
            }
            Err(other) => format!("{other:?}"),
        }
    }

    fn lookup_shown(ask: &mut impl Ask, root: &str) -> String {
        match lookup(ask, "app", std::slice::from_ref(&root.to_owned())) {
            Ok(found) => format!("found {found}"),
            Err(WorkdirError::Read {
                workdir: Some(workdir),
                path,
                source,
            }) if workdir == "app" && path == format!("{root}/app") => {
                format!("read {:?}", source.kind())
            }
            Err(other) => format!("{other:?}"),
        }
    }

    // Case 30.
    #[test]
    fn a_path_with_a_nul_byte_ends_the_walk_at_the_part_that_holds_it() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/d/x"), b"the file");
        mk_file(&format!("{c}/d/space/pero/a.yaml"), b"1");
        mk_dir(&format!("{c}/d/apps/app"));
        let part = format!("{c}/d/n\0n");
        // The part with the byte was asked for its text and about the entry once each, and
        // nothing was asked for a part behind it.
        let ended = |staged: &Staged<'_>| {
            assert_eq!(
                (staged.asked_text(&part), staged.asked_about(&part)),
                (1, 1),
                "{:?}",
                staged.log
            );
            assert!(none_names(staged, "n\0n/"), "{:?}", staged.log);
            assert_eq!(staged.log.last().unwrap(), &format!("about {part}"));
        };

        // (a) Parts behind the part with the byte; (b) `..` behind it, which the walk as
        // it was merged read as if the two parts were not there.
        for (file, space, root) in [("x/y", "x/y", "x/y"), ("../x", "../space", "../apps")] {
            let mut staged = Staged::new();
            assert_eq!(
                read_shown(&mut staged, &format!("{part}/{file}")),
                "refused InvalidInput"
            );
            ended(&staged);
            let mut staged = Staged::new();
            assert_eq!(
                scan_shown(&mut staged, &format!("{part}/{space}")),
                "read InvalidInput"
            );
            ended(&staged);
            let mut staged = Staged::new();
            assert_eq!(
                lookup_shown(&mut staged, &format!("{part}/{root}")),
                "read InvalidInput"
            );
            ended(&staged);
        }
    }

    // Case 33.
    #[test]
    fn a_kept_link_without_a_text_at_the_end_check_makes_the_attempt_out_of_date() {
        let folder = folder();
        let c = &folder.c;
        trees(c);
        mk_link(&format!("{c}/cur"), "r1");
        let cur = format!("{c}/cur");
        let s = format!("{c}/cur/space");
        let mut staged = Staged::new();
        // The second question for the text of the link is the end check of the first
        // attempt. Nothing is replaced.
        staged.text_at = Box::new(|asked, nth| (asked == cur.as_bytes() && nth == 2).then(no_text));
        let found = scan(&mut staged, &s).unwrap();
        assert_eq!(shown_scan(&found), one(&s));
        // Two attempts: the walk and the end check of each, and no question about the
        // link, which the end check does not ask.
        assert_eq!(staged.asked_text(&cur), 4, "{:?}", staged.log);
        assert_eq!(staged.asked_about(&cur), 0, "{:?}", staged.log);
        assert_eq!(staged.listed(&format!("{c}/r1/space")), 2);
    }

    // Code reviews 1 and 2 of 139, finding 1 of each: what the walk does at a later question
    // about an entry, after the earlier ones said "a symbolic link" and the text was asked
    // again, and with a text that comes late. Each test asks it at every number of the
    // question from the second to the last that K2 allows. No number of the test cases;
    // the statements are K1, points 1 to 3, K2 and K4.

    /// The staged answer "a symbolic link" to a question about an entry.
    fn a_link() -> io::Result<About> {
        Ok(About {
            kind: Kind::Link,
            mode: 0o777,
            owner: 0,
            stamp: Stamp::default(),
        })
    }

    // K1, point 1, at every later question about an entry, the sixteenth included: its
    // error ends the walk.
    #[test]
    fn an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error() {
        for kind in [
            ErrorKind::PermissionDenied,
            ErrorKind::NotFound,
            ErrorKind::InvalidInput,
        ] {
            for n in 2..=MAX_TEXT_ASKS {
                let folder = folder();
                let c = &folder.c;
                mk_file(&format!("{c}/d/f"), b"x");
                mk_link(&format!("{c}/l"), "d");
                let l = format!("{c}/l");
                let mut staged = Staged::new();
                // No text `n` times. Every question about the entry before the one of the
                // number `n` is answered by the system, "a symbolic link"; that one is the
                // error.
                staged.text_at = no_text_times(&l, n);
                staged.about_at = Box::new(|entry, nth| {
                    (entry == l.as_bytes() && nth == n).then(|| Err(io::Error::from(kind)))
                });
                let stopped = match walk(&mut staged, format!("{l}/f").as_bytes()) {
                    Err(stopped) => stopped,
                    Ok(walked) => panic!("question {n}, {kind:?}: the walk went on: {walked:?}"),
                };
                let links = stopped.links;
                let error = match stopped.why {
                    Halt::Io(error) => error,
                    other => panic!("question {n}, {kind:?}: unexpected end: {other:?}"),
                };
                assert_eq!((error.kind(), links), (kind, 0), "question {n}, {kind:?}");
                // The error of the question itself, not the one of 136 X14.
                assert!(
                    !error.to_string().contains("symbolic link"),
                    "question {n}, {kind:?}: {error}"
                );
                assert_eq!(
                    (staged.asked_text(&l), staged.asked_about(&l)),
                    (n, n),
                    "question {n}, {kind:?}: {:?}",
                    staged.log
                );
                // The part was not added, and nothing was asked after the error.
                assert_eq!(
                    staged.log.last().unwrap(),
                    &format!("about {l}"),
                    "question {n}, {kind:?}"
                );
                assert!(
                    none_names(&staged, &format!("{l}/")),
                    "question {n}, {kind:?}: {:?}",
                    staged.log
                );
                assert!(
                    none_names(&staged, &format!("{c}/d")),
                    "question {n}, {kind:?}: {:?}",
                    staged.log
                );
            }
        }
    }

    // K1, point 2, at every later question about an entry, the sixteenth included: an
    // entry that is no link is added as a part, and the walk goes on through it.
    #[test]
    fn an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part() {
        let folder = folder();
        let c = &folder.c;
        mk_file(&format!("{c}/d/f"), b"x");
        mk_file(&format!("{c}/p"), b"the file");
        let d = format!("{c}/d");
        let p = format!("{c}/p");

        for n in 2..=MAX_TEXT_ASKS {
            // A folder on the way: every question about it below the number `n` is
            // answered "a symbolic link", so its text is asked again; the one of the
            // number `n` is answered by the system.
            let mut staged = Staged::new();
            staged.about_at =
                Box::new(|entry, nth| (entry == d.as_bytes() && nth < n).then(a_link));
            let walked = match walk(&mut staged, format!("{d}/f").as_bytes()) {
                Ok(walked) => walked,
                Err(stopped) => panic!("question {n}: the walk ended: {stopped:?}"),
            };
            assert_eq!(
                walked,
                at(&format!("{d}/f"), 0),
                "question {n}: {:?}",
                staged.log
            );
            assert_eq!(
                (staged.asked_text(&d), staged.asked_about(&d)),
                (n, n),
                "question {n}: {:?}",
                staged.log
            );
            // The text and the entry in turn, `n` times, and then the next part.
            let mut end = Vec::new();
            for _ in 0..n {
                end.push(format!("text {d}"));
                end.push(format!("about {d}"));
            }
            end.push(format!("text {d}/f"));
            end.push(format!("about {d}/f"));
            assert_eq!(
                staged.log[staged.log.len() - end.len()..],
                end[..],
                "question {n}"
            );
            drop(staged);

            // A file at the last part, through a read: the bytes, in one attempt. The
            // walk asked about the file `n` times and the look once.
            let mut staged = Staged::new();
            staged.about_at =
                Box::new(|entry, nth| (entry == p.as_bytes() && nth < n).then(a_link));
            let opened = match open_with(&mut staged, p.as_bytes()) {
                Ok(opened) => opened,
                Err(refused) => panic!("question {n}: the read ended: {refused:?}"),
            };
            assert_eq!(bytes_of(opened), b"the file", "question {n}");
            assert_eq!(
                (staged.asked_text(&p), staged.asked_about(&p)),
                (n, n + 1),
                "question {n}: {:?}",
                staged.log
            );
            assert_eq!(staged.asked_text(c), 1, "question {n}: {:?}", staged.log);
        }
    }

    // K1, point 3, with K4, point 1: a text that comes at a later question, whichever, is
    // kept like one that came at once, so in an attempt that has kept as many texts as its
    // bound it is the error of the bound and is not followed, and with room for it it is
    // followed.
    #[test]
    fn a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed() {
        // An attempt of the bound 1, and one of a larger bound.
        for bound in [1, 3] {
            let folder = folder();
            let c = &folder.c;
            // As many links as the bound, each to a folder of its own, and one more, `b`.
            for i in 0..bound {
                mk_dir(&format!("{c}/x{i}"));
                mk_link(&format!("{c}/a{i}"), &format!("x{i}"));
            }
            mk_dir(&format!("{c}/y"));
            mk_link(&format!("{c}/b"), "y");
            let b = format!("{c}/b");
            // The same through a lookup: the candidate leads through one link more than
            // the bound, `l0` to `l1` and so on, and the last of them to the folder `d`.
            mk_dir(&format!("{c}/k/d/app"));
            for i in 0..bound {
                mk_link(&format!("{c}/k/l{i}"), &format!("l{}", i + 1));
            }
            mk_link(&format!("{c}/k/l{bound}"), "d");
            let last = format!("{c}/k/l{bound}");
            let roots = [format!("{c}/k/l0")];

            // The text of the late link comes at the question of the number `n` for it.
            for n in 2..=MAX_TEXT_ASKS {
                let here = format!("bound {bound}, question {n}");

                // The attempt has kept as many texts as its bound: the late text does not
                // fit, and it is not followed.
                let mut staged = Staged::new();
                staged.text_at = no_text_times(&b, n - 1);
                let mut attempt = Attempt::new(&mut staged, bound);
                for i in 0..bound {
                    match attempt.path(format!("{c}/a{i}").as_bytes()) {
                        Ok((place, _)) => {
                            assert_eq!(place.0, at(&format!("{c}/x{i}"), 1), "{here}");
                        }
                        Err(halt) => panic!("{here}: link {i} was not walked: {halt:?}"),
                    }
                }
                match attempt.path(b.as_bytes()) {
                    Err(Halt::Full) => {}
                    other => panic!("{here}: unexpected answer: {other:?}"),
                }
                // Nothing was asked after the text that did not fit.
                assert_eq!(
                    attempt.ask.log.last().unwrap(),
                    &format!("link {b}"),
                    "{here}"
                );
                assert_eq!(
                    (staged.asked_text(&b), staged.asked_about(&b)),
                    (n, n - 1),
                    "{here}: {:?}",
                    staged.log
                );
                assert!(
                    none_names(&staged, &format!("{c}/y")),
                    "{here}: {:?}",
                    staged.log
                );
                drop(staged);

                // With room for one text more the same staging is followed, and the end
                // check holds the late text like every other.
                let mut staged = Staged::new();
                staged.text_at = no_text_times(&b, n - 1);
                let mut attempt = Attempt::new(&mut staged, bound + 1);
                for i in 0..bound {
                    match attempt.path(format!("{c}/a{i}").as_bytes()) {
                        Ok((place, _)) => {
                            assert_eq!(place.0, at(&format!("{c}/x{i}"), 1), "{here}");
                        }
                        Err(halt) => panic!("{here}: link {i} was not walked: {halt:?}"),
                    }
                }
                match attempt.path(b.as_bytes()) {
                    Ok((place, _)) => assert_eq!(place.0, at(&format!("{c}/y"), 1), "{here}"),
                    Err(halt) => panic!("{here}: the late text was not followed: {halt:?}"),
                }
                assert!(attempt.holds(), "{here}");
                // The walk asked `n` times for the text, and the end check once.
                assert_eq!(
                    (staged.asked_text(&b), staged.asked_about(&b)),
                    (n + 1, n - 1),
                    "{here}: {:?}",
                    staged.log
                );
                drop(staged);

                // Through a lookup: the error of the bound, with the text of 137.
                let mut staged = Staged::new();
                staged.text_at = no_text_times(&last, n - 1);
                assert_eq!(
                    lookup_read(resolve_with(&mut staged, bound, Some("app"), &roots, None)),
                    (
                        "app".to_owned(),
                        format!("{c}/k/l0/app"),
                        ErrorKind::Other,
                        format!("more than {bound} symbolic links were read")
                    ),
                    "{here}"
                );
                assert!(
                    none_names(&staged, &format!("{c}/k/d")),
                    "{here}: {:?}",
                    staged.log
                );
                drop(staged);
                // With room for one text more the same staging gives the folder, in one
                // attempt: the walk asked `n` times for the late text, the end check once.
                let mut staged = Staged::new();
                staged.text_at = no_text_times(&last, n - 1);
                match resolve_with(&mut staged, bound + 1, Some("app"), &roots, None) {
                    Ok(found) => assert_eq!(found, format!("{c}/k/l0/app"), "{here}"),
                    Err(error) => panic!("{here}: the late text was not followed: {error:?}"),
                }
                assert_eq!(staged.asked_text(&last), n + 1, "{here}: {:?}", staged.log);
            }
        }
    }

    // Code review 3 of 139, finding 1: the other two answers of a later question for the
    // text, `PermissionDenied` and an error of another kind, and the rule of 136 X13 for
    // a text that comes late, each at every number of the question from the second to the
    // sixteenth. No number of the test cases; the statements are K1, point 3, K4, points
    // 3 and 4, K6 and D1.

    /// The error of a walk that ended with one, and its count; `here` names the step of
    /// the test in the message of any other end.
    fn io_at(result: Result<Walked, Stopped>, here: &str) -> (io::Error, usize) {
        match result {
            Err(Stopped {
                why: Halt::Io(error),
                links,
            }) => (error, links),
            other => panic!("{here}: unexpected end of the walk: {other:?}"),
        }
    }

    /// Built values with a folder that every user may write, `/pub`, and three links in
    /// it to the file `/src/f`: `l501` of the user 501, and `dark` and `mine` of the user
    /// 502, who is the user of the questions.
    fn scripted_pub(script: BTreeMap<&'static str, Vec<ErrorKind>>) -> Scripted {
        let link = |owner| Built::Link {
            owner,
            text: Some("/src/f"),
        };
        let entries = BTreeMap::from([
            (
                "/pub",
                Built::Folder {
                    mode: 0o1777,
                    owner: 0,
                    names: vec!["l501", "dark", "mine"],
                },
            ),
            ("/pub/l501", link(501)),
            ("/pub/dark", link(502)),
            ("/pub/mine", link(502)),
            (
                "/src",
                Built::Folder {
                    mode: 0o755,
                    owner: 0,
                    names: vec!["f"],
                },
            ),
            ("/src/f", Built::File),
        ]);
        Scripted {
            built: BuiltAsk { entries, user: 502 },
            script,
            texts: Vec::new(),
            abouts: Vec::new(),
        }
    }

    /// The record of a walk of `/pub/<name>`: the folder once, and then the entry as
    /// often as `times` says.
    fn pub_then(name: &str, times: usize) -> Vec<String> {
        let mut asked = vec!["/pub".to_owned()];
        asked.extend(std::iter::repeat_n(format!("/pub/{name}"), times));
        asked
    }

    // K1, point 3, with D1: an error of another kind from a later question for the text
    // is that error, as 136 X3 says, and never "no symbolic link".
    #[test]
    fn an_error_of_another_kind_at_a_later_question_for_the_text_ends_the_walk_with_it() {
        for kind in [
            ErrorKind::NotFound,
            ErrorKind::NotADirectory,
            ErrorKind::Other,
        ] {
            for n in 2..=MAX_TEXT_ASKS {
                let here = format!("question {n}, {kind:?}");
                let folder = folder();
                let c = &folder.c;
                mk_file(&format!("{c}/d/f"), b"x");
                mk_link(&format!("{c}/l"), "d");
                let l = format!("{c}/l");
                let mut staged = Staged::new();
                // No text `n` - 1 times, and the error at the question of the number `n`.
                // Every question about the entry is answered by the system, "a symbolic
                // link".
                staged.text_at = Box::new(|entry, nth| {
                    if entry != l.as_bytes() || nth > n {
                        None
                    } else if nth < n {
                        Some(no_text())
                    } else {
                        Some(Err(io::Error::from(kind)))
                    }
                });
                let (error, links) = io_at(walk(&mut staged, format!("{l}/f").as_bytes()), &here);
                assert_eq!((error.kind(), links), (kind, 0), "{here}");
                assert!(
                    !error.to_string().contains("symbolic link"),
                    "{here}: {error}"
                );
                assert_eq!(
                    (staged.asked_text(&l), staged.asked_about(&l)),
                    (n, n - 1),
                    "{here}: {:?}",
                    staged.log
                );
                // The part was not added, and nothing was asked after the error: not the
                // entry either.
                assert_eq!(staged.log.last().unwrap(), &format!("text {l}"), "{here}");
                assert!(
                    none_names(&staged, &format!("{l}/")),
                    "{here}: {:?}",
                    staged.log
                );
                assert!(
                    none_names(&staged, &format!("{c}/d")),
                    "{here}: {:?}",
                    staged.log
                );
            }
        }
    }

    // K4, point 4, with 136 X14: `PermissionDenied` from a later question for the text of
    // an entry that is a symbolic link is the error that names the link.
    #[test]
    fn a_link_whose_text_may_not_be_read_at_a_later_question_is_the_error_of_the_link() {
        for n in 2..=MAX_TEXT_ASKS {
            let here = format!("question {n}");
            let mut kinds = vec![ErrorKind::InvalidInput; n - 1];
            kinds.push(ErrorKind::PermissionDenied);
            let mut scripted = scripted_pub(BTreeMap::from([("/pub/dark", kinds)]));
            let (error, links) = io_at(walk(&mut scripted, b"/pub/dark"), &here);
            assert_eq!(
                (error.kind(), links),
                (ErrorKind::PermissionDenied, 0),
                "{here}"
            );
            assert_eq!(
                error.to_string(),
                "the symbolic link /pub/dark may not be read by the user of the daemon",
                "{here}"
            );
            // The entry was asked after every question for its text, the last included,
            // and nothing after it.
            assert_eq!(scripted.texts, pub_then("dark", n), "{here}");
            assert_eq!(scripted.abouts, pub_then("dark", n), "{here}");
        }
    }

    // K4, point 4, with 136 X14: `PermissionDenied` from a later question for the text of
    // an entry that is no symbolic link, or whose own question fails, is that error
    // itself. It is not "no symbolic link" either: the part is not added.
    #[test]
    fn a_text_that_may_not_be_asked_at_a_later_question_for_what_is_no_link_is_that_error() {
        // The question of the number `n` about the entry: by the system, "a folder", or
        // an error.
        for fails in [false, true] {
            for n in 2..=MAX_TEXT_ASKS {
                let here = format!("question {n}, the entry fails: {fails}");
                let folder = folder();
                let c = &folder.c;
                mk_file(&format!("{c}/d/f"), b"x");
                let d = format!("{c}/d");
                let mut staged = Staged::new();
                // The system gives no text for a folder; the question of the number `n`
                // is answered `PermissionDenied`.
                staged.text_at = Box::new(|entry, nth| {
                    (entry == d.as_bytes() && nth == n)
                        .then(|| Err(io::Error::from(ErrorKind::PermissionDenied)))
                });
                // "A symbolic link" for every question about the entry below the number
                // `n`.
                staged.about_at = Box::new(|entry, nth| {
                    if entry != d.as_bytes() || nth > n {
                        None
                    } else if nth < n {
                        Some(a_link())
                    } else if fails {
                        Some(Err(io::Error::from(ErrorKind::NotFound)))
                    } else {
                        None
                    }
                });
                let (error, links) = io_at(walk(&mut staged, format!("{d}/f").as_bytes()), &here);
                assert_eq!(
                    (error.kind(), links),
                    (ErrorKind::PermissionDenied, 0),
                    "{here}"
                );
                // The error of the question for the text, not the one of 136 X14.
                assert!(
                    !error.to_string().contains("symbolic link"),
                    "{here}: {error}"
                );
                assert_eq!(
                    (staged.asked_text(&d), staged.asked_about(&d)),
                    (n, n),
                    "{here}: {:?}",
                    staged.log
                );
                assert_eq!(staged.log.last().unwrap(), &format!("about {d}"), "{here}");
                assert!(
                    none_names(&staged, &format!("{d}/")),
                    "{here}: {:?}",
                    staged.log
                );
            }
        }
    }

    // K4, point 3, with 136 X13: a text that comes at a later question is under the rule
    // for a link at the last part of a folder that every user may write, like a text that
    // came at once: the link of another user is not followed, the user's own is.
    #[test]
    fn a_text_that_comes_at_a_later_question_in_a_shared_folder_is_under_the_rule_of_x13() {
        for n in 2..=MAX_TEXT_ASKS {
            let here = format!("question {n}");
            let late = || vec![ErrorKind::InvalidInput; n - 1];
            let mut scripted = scripted_pub(BTreeMap::from([
                ("/pub/l501", late()),
                ("/pub/mine", late()),
            ]));
            let (error, links) = io_at(walk(&mut scripted, b"/pub/l501"), &here);
            assert_eq!(
                (error.kind(), links),
                (ErrorKind::PermissionDenied, 0),
                "{here}"
            );
            assert_eq!(
                error.to_string(),
                "the symbolic link /pub/l501 is not followed: it belongs to the user with the id 501, and every user may write the folder that holds it",
                "{here}"
            );
            // K1 asked about the entry after every question without a text, and the rule
            // of X13 asked about the folder and the entry once more.
            assert_eq!(scripted.texts, pub_then("l501", n), "{here}");
            let mut abouts = pub_then("l501", n - 1);
            abouts.push("/pub".to_owned());
            abouts.push("/pub/l501".to_owned());
            assert_eq!(scripted.abouts, abouts, "{here}");

            // The user's own link in the same folder, with the same staging, is followed.
            scripted.texts.clear();
            scripted.abouts.clear();
            match walk(&mut scripted, b"/pub/mine") {
                Ok(walked) => assert_eq!(walked, at("/src/f", 1), "{here}"),
                Err(stopped) => panic!("{here}: the own link was not followed: {stopped:?}"),
            }
            assert_eq!(
                scripted
                    .texts
                    .iter()
                    .filter(|asked| *asked == "/pub/mine")
                    .count(),
                n,
                "{here}: {:?}",
                scripted.texts
            );
        }
    }

    // K1, point 3, with K4, point 2: a text that comes at a later question is kept, so a
    // second walk of the attempt through the link asks nothing for its text, and the end
    // check asks once.
    #[test]
    fn a_text_that_came_at_a_later_question_is_kept_and_not_asked_again() {
        for n in 2..=MAX_TEXT_ASKS {
            let here = format!("question {n}");
            let folder = folder();
            let c = &folder.c;
            mk_file(&format!("{c}/d/f"), b"x");
            mk_link(&format!("{c}/l"), "d");
            let l = format!("{c}/l");
            let mut staged = Staged::new();
            staged.text_at = no_text_times(&l, n - 1);
            let mut attempt = Attempt::new(&mut staged, 1);
            for walk in 1..=2 {
                match attempt.path(format!("{l}/f").as_bytes()) {
                    Ok((place, _)) => {
                        assert_eq!(place.0, at(&format!("{c}/d/f"), 1), "{here}, walk {walk}");
                    }
                    Err(halt) => panic!("{here}, walk {walk}: not walked: {halt:?}"),
                }
                assert_eq!(
                    (attempt.ask.asked_text(&l), attempt.ask.asked_about(&l)),
                    (n, n - 1),
                    "{here}, walk {walk}: {:?}",
                    attempt.ask.log
                );
            }
            assert!(attempt.holds(), "{here}");
            assert_eq!(staged.asked_text(&l), n + 1, "{here}: {:?}", staged.log);
        }
    }
}
