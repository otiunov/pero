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

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::{ErrorKind, Read};
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    use tempfile::TempDir;

    use super::*;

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

    fn io_of<T: std::fmt::Debug>(result: Result<T, Stopped>) -> (io::Error, usize) {
        match result {
            Err(Stopped {
                why: Stop::Io(error),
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

    /// The questions of the system, with a hook of the test after every question for the
    /// text of a link, staged answers in the place of some questions about an entry, a user
    /// of the test, and a record of everything that was asked.
    struct Staged<'a> {
        after_text: AfterText<'a>,
        text_of: TextOf<'a>,
        about_of: AboutOf<'a>,
        user: u32,
        texts: Vec<String>,
        abouts: Vec<String>,
        users: usize,
    }

    impl<'a> Staged<'a> {
        fn new() -> Staged<'a> {
            Staged {
                after_text: Box::new(|_| {}),
                text_of: Box::new(|_| None),
                about_of: Box::new(|_| None),
                user: pero_platform::current_uid(),
                texts: Vec::new(),
                abouts: Vec::new(),
                users: 0,
            }
        }

        fn asked_text(&self, entry: &str) -> usize {
            self.texts.iter().filter(|asked| *asked == entry).count()
        }
    }

    impl Ask for Staged<'_> {
        fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
            self.texts.push(String::from_utf8_lossy(entry).into_owned());
            let answer = match (self.text_of)(entry) {
                Some(answer) => answer,
                None => System.text(entry),
            };
            (self.after_text)(entry);
            answer
        }

        fn about(&mut self, entry: &[u8]) -> io::Result<About> {
            self.abouts
                .push(String::from_utf8_lossy(entry).into_owned());
            match (self.about_of)(entry) {
                Some(about) => Ok(about),
                None => System.about(entry),
            }
        }

        fn user(&mut self) -> u32 {
            self.users += 1;
            self.user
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
                Some((result, links)) => Attempt { result, links },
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
        // the link above the file costs no question.
        let mut staged = Staged::new();
        walk(&mut staged, format!("{c}/pub/lf").as_bytes()).unwrap();
        assert_eq!(staged.abouts, [format!("{c}/pub"), format!("{c}/pub/lf")]);
        assert_eq!(staged.users, 1);
        let mut staged = Staged::new();
        walk(&mut staged, format!("{c}/pub/ld/f").as_bytes()).unwrap();
        assert!(staged.abouts.is_empty());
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
                    })
                } else if links.iter().any(|link| link == entry) {
                    Some(About {
                        kind: Kind::Link,
                        mode: 0o777,
                        owner: link_owner,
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
        assert_eq!(staged.abouts, [format!("{c}/pub"), format!("{c}/pub/l")]);
        // X3 as written: the count goes up after the rule was applied.
        assert_eq!(links, 0);
        // With a folder mark behind it too, and it gets no second attempt.
        let mut staged = stage(1001, 1002);
        let error = refused_io(open_with(&mut staged, format!("{c}/pub/l/").as_bytes()));
        assert_eq!(error.to_string(), refusal(&format!("{c}/pub/l")));
        assert_eq!(staged.asked_text(&format!("{c}/pub/l")), 1);

        // The link stands for a folder above the file: followed, and nothing is asked
        // about it or about its folder.
        let mut staged = stage(1001, 1002);
        let walked = walk(&mut staged, format!("{c}/pub/d/f").as_bytes()).unwrap();
        assert_eq!(walked.path, format!("{c}/k/f").into_bytes());
        assert_eq!(walked.links, 1);
        assert!(staged.abouts.is_empty());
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
        assert_eq!(
            staged.abouts,
            [format!("{c}/k"), format!("{c}/pub"), format!("{c}/pub/d")]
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
            })
        });
        assert!(matches!(
            walk(&mut staged, format!("{c}/pub/l").as_bytes()),
            Err(Stopped {
                why: Stop::OutOfDate,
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
        assert_eq!(staged.abouts, [format!("{c}/cur")]);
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

        // A link that has taken the place at both attempts: the error of the second attempt.
        drop(staged);
        let mut staged = Staged::new();
        // The walk is told that the entry is no link, and the look then meets one.
        staged.text_of = Box::new(|entry| {
            (entry == p.as_bytes()).then(|| Err(io::Error::from(ErrorKind::InvalidInput)))
        });
        staged.about_of = Box::new(|entry| {
            (entry == p.as_bytes()).then_some(About {
                kind: Kind::Link,
                mode: 0o777,
                owner: 0,
            })
        });
        let error = refused_io(open_with(&mut staged, p.as_bytes()));
        assert_eq!(error.kind(), ErrorKind::Other);
        assert_eq!(
            error.to_string(),
            "a symbolic link took the place of a part of the path while it was read"
        );
        assert_eq!(staged.asked_text(&p), 2);
    }
}
