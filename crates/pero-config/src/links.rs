//! The open of a file whose path may lead through symbolic links that are replaced while the
//! daemon runs, such as the `current` link of a deploy.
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

use std::collections::VecDeque;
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
/// The sticky bit of a folder.
const STICKY: u32 = 0o1000;
/// The write bit for others.
const OTHERS_WRITE: u32 = 0o002;
/// The text of the error for a walk that passed [`MAX_LINKS`].
const TOO_MANY: &str = "more than 40 symbolic links on the path";
/// The text of the error for a second attempt that ended as out of date.
const MOVED: &str = "a symbolic link took the place of a part of the path while it was read";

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

/// What the walk asks, as a value that a test can replace: the text of a link, what an
/// entry is without following it, and the user of the process.
trait Ask {
    /// The text of the symbolic link at `entry`. An error of the kind `InvalidInput` says
    /// that the entry is there and is no link.
    fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>>;
    /// What `entry` is; a link at its last part is not followed.
    fn about(&mut self, entry: &[u8]) -> io::Result<About>;
    /// The effective user id of the process.
    fn user(&mut self) -> u32;
}

/// What the system says of an entry: its kind, its mode and its owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct About {
    kind: Kind,
    mode: u32,
    owner: u32,
}

/// The kinds of an entry that an attempt tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
    /// A folder, a named pipe, a socket, a device or anything else.
    Other,
}

/// The questions as the system answers them.
struct System;

impl Ask for System {
    fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
        fs::read_link(as_path(entry)).map(|text| text.into_os_string().into_vec())
    }

    fn about(&mut self, entry: &[u8]) -> io::Result<About> {
        let about = fs::symlink_metadata(as_path(entry))?;
        let kind = if about.file_type().is_symlink() {
            Kind::Link
        } else if about.is_file() {
            Kind::File
        } else {
            Kind::Other
        };
        Ok(About {
            kind,
            mode: about.mode(),
            owner: about.uid(),
        })
    }

    fn user(&mut self) -> u32 {
        pero_platform::current_uid()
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

/// How a step of an attempt ends when it gives nothing to go on with.
#[derive(Debug)]
enum Stop {
    /// A question or the open failed, or the walk gave up.
    Io(io::Error),
    /// The path names something that is not a regular file.
    NotAFile,
    /// A symbolic link stands where the walk had found none.
    OutOfDate,
}

/// A path without a symbolic link, and the number of link texts that the walk read or used
/// again to get there.
#[derive(Debug, PartialEq, Eq)]
struct Walked {
    path: Vec<u8>,
    links: usize,
}

/// A walk that did not reach its end, with the count of links at that moment.
#[derive(Debug)]
struct Stopped {
    why: Stop,
    links: usize,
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

/// Resolves the symbolic links of `path` and opens nothing.
///
/// Every question names the walked path, in which no part was a link when it was asked, and
/// at most one part more. A link is asked for its text once in a walk: the text is kept by
/// the bytes of the walked path of the link and taken from there when the path comes to
/// that link again, so a walk has one text for one link.
fn walk(ask: &mut impl Ask, path: &[u8]) -> Result<Walked, Stopped> {
    let mut walked = b"/".to_vec();
    let mut rest: VecDeque<Part> = parts(path).into();
    let mut kept: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut links = 0;

    while let Some(part) = rest.pop_front() {
        let stopped = |why| Stopped { why, links };
        let name = match part {
            Part::Name(name) => name,
            Part::Up | Part::Mark => {
                if walked != b"/" {
                    // The walked path must name a folder that may be searched.
                    match ask.text(&with_name(&walked, b".")) {
                        Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                            return Err(stopped(Stop::Io(error)));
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
        let known = kept
            .iter()
            .find(|(link, _)| *link == entry)
            .map(|(_, text)| text.clone());
        let text = match known {
            Some(text) => text,
            None => match ask.text(&entry) {
                Ok(text) => {
                    kept.push((entry.clone(), text.clone()));
                    text
                }
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                    walked = entry;
                    continue;
                }
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    // Either a folder of the walked path may not be searched, or the entry
                    // is a link whose text may not be read.
                    let why = match ask.about(&entry) {
                        Ok(about) if about.kind == Kind::Link => unreadable_link(&entry),
                        _ => error,
                    };
                    return Err(stopped(Stop::Io(why)));
                }
                Err(error) => return Err(stopped(Stop::Io(error))),
            },
        };

        if at_last_part(&rest) {
            let folder = ask
                .about(&walked)
                .map_err(|error| stopped(Stop::Io(error)))?;
            if shared(folder.mode) {
                let link = ask
                    .about(&entry)
                    .map_err(|error| stopped(Stop::Io(error)))?;
                if link.kind != Kind::Link {
                    return Err(stopped(Stop::OutOfDate));
                }
                if !followed(folder.mode, folder.owner, link.owner, ask.user()) {
                    return Err(stopped(Stop::Io(foreign_link(&entry, link.owner))));
                }
            }
        }
        links += 1;
        if links > MAX_LINKS {
            return Err(Stopped {
                why: Stop::Io(io::Error::other(TOO_MANY)),
                links,
            });
        }
        if text.is_empty() {
            return Err(Stopped {
                why: Stop::Io(io::ErrorKind::NotFound.into()),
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
        Kind::Other => Err(Stop::NotAFile),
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

/// What one attempt gave, and the number of link texts that its walk read or used again.
struct Attempt<T> {
    result: Result<T, Stop>,
    links: usize,
}

/// One attempt: the walk, the look and the open.
fn attempt(ask: &mut impl Ask, path: &[u8]) -> Attempt<OpenedFile> {
    match walk(ask, path) {
        Ok(walked) => Attempt {
            result: look(ask, &walked.path).and_then(|()| open_step(&walked.path)),
            links: walked.links,
        },
        Err(stopped) => Attempt {
            result: Err(stopped.why),
            links: stopped.links,
        },
    }
}

/// Makes one attempt, and a second one when the first ended as out of date or with
/// `NotFound` after at least one link. The second attempt alone decides then.
fn twice<T>(mut attempt: impl FnMut() -> Attempt<T>) -> Result<T, Refused> {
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
