//! probe137: the scan of a space folder and the lookup of a working directory as the design
//! of 137-config-scan-links has them, beside those of main (`pero_config::scan_space` and
//! `pero_config::resolve_workdir`), while a second thread replaces a symbolic link.
//!
//! Readers:
//! - `control`: the functions of `pero-config` as main has them. They ask the system with
//!   links followed.
//! - `new`: the design. One attempt keeps the text of every link that it reads, asks every
//!   entry below the walked path of its folder, and asks every kept link again at its end.
//! - `noend`: the design without the questions at the end of an attempt.
//! - `fresh`: every question of the scan walks its whole path anew, with the two attempts of
//!   136 for each question, and nothing is asked at the end.
//!
//! This is a record of a measurement and no part of the workspace.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

const MAX_LINKS: usize = 40;
const TOO_MANY: &str = "more than 40 symbolic links on the path";
const MOVED: &str = "a symbolic link took the place of a part of the path while it was read";

fn as_path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

// ---------------------------------------------------------------------------------------
// The walk of 136 (X1 to X5, X9, X12 to X14), with three changes: it starts at a place, it
// takes the kept texts from the attempt, and it carries the count of the place on.
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Name(Vec<u8>),
    Up,
    Mark,
}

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

fn with_name(walked: &[u8], name: &[u8]) -> Vec<u8> {
    let mut entry = walked.to_vec();
    if entry.last() != Some(&b'/') {
        entry.push(b'/');
    }
    entry.extend_from_slice(name);
    entry
}

fn without_last_name(walked: &mut Vec<u8>) {
    let cut = walked.iter().rposition(|byte| *byte == b'/').unwrap_or(0);
    walked.truncate(cut.max(1));
}

#[derive(Debug)]
enum Stop {
    Io(io::Error),
    OutOfDate,
}

/// A walked path, which holds no symbolic link, and the number of link texts that were read
/// or used again to get there.
#[derive(Debug, Clone)]
struct Place {
    path: Vec<u8>,
    links: usize,
}

fn top() -> Place {
    Place {
        path: b"/".to_vec(),
        links: 0,
    }
}

/// One attempt: the link texts that its walks read, and the count of its questions.
struct Trail {
    kept: BTreeMap<Vec<u8>, Vec<u8>>,
    asked: u64,
    uid: u32,
    /// The attempt read a text when `MAX_KEPT` were kept (E6 of the specification).
    full: bool,
}

/// The bound of E6: the texts that one attempt keeps.
const MAX_KEPT: usize = 10_000;
const TOO_MANY_KEPT: &str = "more than 10000 symbolic links were read";

impl Trail {
    fn new(uid: u32) -> Trail {
        Trail {
            kept: BTreeMap::new(),
            asked: 0,
            uid,
            full: false,
        }
    }

    fn text(&mut self, entry: &[u8]) -> io::Result<Vec<u8>> {
        self.asked += 1;
        fs::read_link(as_path(entry)).map(|text| text.into_os_string().into_vec())
    }

    fn about(&mut self, entry: &[u8]) -> io::Result<fs::Metadata> {
        self.asked += 1;
        fs::symlink_metadata(as_path(entry))
    }

    fn list(&mut self, place: &Place) -> io::Result<Vec<Vec<u8>>> {
        self.asked += 1;
        let mut names = Vec::new();
        for entry in fs::read_dir(as_path(&place.path))? {
            names.push(entry?.file_name().into_vec());
        }
        Ok(names)
    }

    /// Walks the parts from a place.
    fn walk(&mut self, from: &Place, text: Vec<Part>) -> Result<Place, Stop> {
        let mut walked = from.path.clone();
        let mut links = from.links;
        let mut rest: VecDeque<Part> = text.into();
        while let Some(part) = rest.pop_front() {
            let name = match part {
                Part::Name(name) => name,
                Part::Up | Part::Mark => {
                    if walked != b"/" {
                        match self.text(&with_name(&walked, b".")) {
                            Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                                return Err(Stop::Io(error));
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
            let text = match self.kept.get(&entry).cloned() {
                Some(text) => text,
                None => match self.text(&entry) {
                    Ok(text) => {
                        if self.full || self.kept.len() >= MAX_KEPT {
                            self.full = true;
                            return Err(Stop::Io(io::Error::other(TOO_MANY_KEPT)));
                        }
                        self.kept.insert(entry.clone(), text.clone());
                        text
                    }
                    Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                        walked = entry;
                        continue;
                    }
                    Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                        let why = match self.about(&entry) {
                            Ok(about) if about.file_type().is_symlink() => io::Error::new(
                                io::ErrorKind::PermissionDenied,
                                format!(
                                    "the symbolic link {} may not be read by the user of the daemon",
                                    String::from_utf8_lossy(&entry)
                                ),
                            ),
                            _ => error,
                        };
                        return Err(Stop::Io(why));
                    }
                    Err(error) => return Err(Stop::Io(error)),
                },
            };
            if rest.iter().all(|part| *part == Part::Mark) {
                let folder = self.about(&walked).map_err(Stop::Io)?;
                if folder.mode() & 0o1000 != 0 && folder.mode() & 0o002 != 0 {
                    let link = self.about(&entry).map_err(Stop::Io)?;
                    if !link.file_type().is_symlink() {
                        return Err(Stop::OutOfDate);
                    }
                    if link.uid() != self.uid && link.uid() != folder.uid() {
                        return Err(Stop::Io(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            format!(
                                "the symbolic link {} is not followed: it belongs to the user with the id {}, and every user may write the folder that holds it",
                                String::from_utf8_lossy(&entry),
                                link.uid()
                            ),
                        )));
                    }
                }
            }
            links += 1;
            if links > MAX_LINKS {
                return Err(Stop::Io(io::Error::other(TOO_MANY)));
            }
            if text.is_empty() {
                return Err(Stop::Io(io::ErrorKind::NotFound.into()));
            }
            if text.first() == Some(&b'/') {
                walked = b"/".to_vec();
            }
            for part in parts(&text).into_iter().rev() {
                rest.push_front(part);
            }
        }
        Ok(Place {
            path: walked,
            links,
        })
    }

    /// What a place is; a link there came after the walk.
    fn look(&mut self, place: &Place) -> Result<fs::Metadata, Stop> {
        let about = self.about(&place.path).map_err(Stop::Io)?;
        if about.file_type().is_symlink() {
            return Err(Stop::OutOfDate);
        }
        Ok(about)
    }

    /// The entry `name` of the folder at a place: one question when it is no link.
    fn entry(&mut self, place: &Place, name: &[u8]) -> Result<(Place, fs::Metadata), Stop> {
        let entry = with_name(&place.path, name);
        if !self.kept.contains_key(&entry) {
            let about = self.about(&entry).map_err(Stop::Io)?;
            if !about.file_type().is_symlink() {
                return Ok((
                    Place {
                        path: entry,
                        links: place.links,
                    },
                    about,
                ));
            }
        }
        let to = self.walk(place, vec![Part::Name(name.to_vec())])?;
        let about = self.look(&to)?;
        Ok((to, about))
    }

    /// Whether every link that the attempt read still has the text that was kept.
    fn holds(&mut self) -> bool {
        let kept: Vec<(Vec<u8>, Vec<u8>)> = self
            .kept
            .iter()
            .map(|(entry, text)| (entry.clone(), text.clone()))
            .collect();
        for (entry, text) in kept {
            match self.text(&entry) {
                Ok(now) if now == text => {}
                _ => return false,
            }
        }
        true
    }
}

// ---------------------------------------------------------------------------------------
// The questions of a scan, in two shapes.
// ---------------------------------------------------------------------------------------

trait Questions {
    type At: Clone;
    fn folder(&mut self, text: &str) -> Result<(Self::At, fs::Metadata), Stop>;
    fn entry(&mut self, at: &Self::At, name: &[u8]) -> Result<(Self::At, fs::Metadata), Stop>;
    fn list(&mut self, at: &Self::At) -> io::Result<Vec<Vec<u8>>>;
}

/// The design: every question is asked below a walked path, with the kept texts of the
/// attempt.
struct Pinned<'a> {
    trail: &'a mut Trail,
}

impl Questions for Pinned<'_> {
    type At = Place;

    fn folder(&mut self, text: &str) -> Result<(Place, fs::Metadata), Stop> {
        let place = self.trail.walk(&top(), parts(text.as_bytes()))?;
        let about = self.trail.look(&place)?;
        Ok((place, about))
    }

    fn entry(&mut self, at: &Place, name: &[u8]) -> Result<(Place, fs::Metadata), Stop> {
        self.trail.entry(at, name)
    }

    fn list(&mut self, at: &Place) -> io::Result<Vec<Vec<u8>>> {
        self.trail.list(at)
    }
}

/// Every question walks its whole text anew, with the two attempts of 136 X8.
struct Fresh {
    uid: u32,
    asked: u64,
}

impl Fresh {
    fn twice<T>(
        &mut self,
        mut attempt: impl FnMut(&mut Trail) -> Result<T, Stop>,
    ) -> Result<T, Stop> {
        let mut trail = Trail::new(self.uid);
        let first = attempt(&mut trail);
        self.asked += trail.asked;
        let again = match &first {
            Err(Stop::OutOfDate) => true,
            Err(Stop::Io(error)) => {
                error.kind() == io::ErrorKind::NotFound && !trail.kept.is_empty()
            }
            Ok(_) => false,
        };
        if !again {
            return first;
        }
        let mut trail = Trail::new(self.uid);
        let second = attempt(&mut trail);
        self.asked += trail.asked;
        match second {
            Err(Stop::OutOfDate) => Err(Stop::Io(io::Error::other(MOVED))),
            other => other,
        }
    }
}

impl Questions for Fresh {
    type At = Vec<u8>;

    fn folder(&mut self, text: &str) -> Result<(Vec<u8>, fs::Metadata), Stop> {
        let bytes = text.as_bytes().to_vec();
        let about = self.twice(|trail| {
            let place = trail.walk(&top(), parts(&bytes))?;
            trail.look(&place)
        })?;
        Ok((bytes, about))
    }

    fn entry(&mut self, at: &Vec<u8>, name: &[u8]) -> Result<(Vec<u8>, fs::Metadata), Stop> {
        let bytes = with_name(at, name);
        let about = self.twice(|trail| {
            let place = trail.walk(&top(), parts(&bytes))?;
            trail.look(&place)
        })?;
        Ok((bytes, about))
    }

    fn list(&mut self, at: &Vec<u8>) -> io::Result<Vec<Vec<u8>>> {
        let listed = self.twice(|trail| {
            let place = trail.walk(&top(), parts(at))?;
            trail.list(&place).map_err(Stop::Io)
        });
        match listed {
            Ok(names) => Ok(names),
            Err(Stop::Io(error)) => Err(error),
            Err(Stop::OutOfDate) => Err(io::Error::other(MOVED)),
        }
    }
}

// ---------------------------------------------------------------------------------------
// The scan of 134, S1 to S7 and F1 to F5, over the questions. The names of the probe are
// plain texts, so the rules for names that are no text are left out.
// ---------------------------------------------------------------------------------------

enum ScanEnd {
    Found {
        sources: Vec<String>,
        files: Vec<(String, u64)>,
        faults: Vec<String>,
    },
    Missing,
    NotAFolder,
    Read(String, io::Error),
    OutOfDate,
}

fn kind_of(error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::Other {
        format!("Other:{error}")
    } else if error.to_string().starts_with("the symbolic link") {
        format!("{:?}:{error}", error.kind())
    } else {
        format!("{:?}", error.kind())
    }
}

fn fault(what: &str, path: &str, error: Option<&io::Error>) -> String {
    match error {
        Some(error) => format!("{what}({path},{})", kind_of(error)),
        None => format!("{what}({path})"),
    }
}

fn ending(name: &[u8]) -> bool {
    [b".yaml".as_slice(), b".yml".as_slice()]
        .iter()
        .any(|ending| {
            name.len() >= ending.len()
                && name[name.len() - ending.len()..].eq_ignore_ascii_case(ending)
        })
}

fn scan_with<Q: Questions>(q: &mut Q, folder: &str) -> ScanEnd {
    let (at, about) = match q.folder(folder) {
        Ok(found) => found,
        Err(Stop::OutOfDate) => return ScanEnd::OutOfDate,
        Err(Stop::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
            return ScanEnd::Missing;
        }
        Err(Stop::Io(error)) => return ScanEnd::Read(folder.to_owned(), error),
    };
    if !about.is_dir() {
        return ScanEnd::NotAFolder;
    }
    let stem = folder.trim_end_matches('/');
    let mut faults = Vec::new();
    let mut sources: Vec<(String, Q::At)> = Vec::new();
    let own = match q.entry(&at, b"pero") {
        Ok((place, about)) if about.is_dir() => Some(place),
        Ok(_) => None,
        Err(Stop::Io(error)) if error.kind() == io::ErrorKind::NotFound => None,
        Err(Stop::Io(error)) => return ScanEnd::Read(format!("{stem}/pero"), error),
        Err(Stop::OutOfDate) => return ScanEnd::OutOfDate,
    };
    match own {
        Some(place) => {
            let root = if stem.is_empty() { "/" } else { stem };
            sources.push((root.to_owned(), place));
        }
        None => {
            let names = match q.list(&at) {
                Ok(names) => names,
                Err(error) => return ScanEnd::Read(folder.to_owned(), error),
            };
            for name in names {
                if name.first() == Some(&b'.') {
                    continue;
                }
                let shown = format!("{stem}/{}", String::from_utf8_lossy(&name));
                let (below, about) = match q.entry(&at, &name) {
                    Ok(found) => found,
                    Err(Stop::OutOfDate) => return ScanEnd::OutOfDate,
                    Err(Stop::Io(error)) => {
                        faults.push(fault("read", &shown, Some(&error)));
                        continue;
                    }
                };
                if !about.is_dir() {
                    continue;
                }
                match q.entry(&below, b"pero") {
                    Ok((place, about)) if about.is_dir() => sources.push((shown, place)),
                    Ok(_) => {}
                    Err(Stop::Io(error)) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(Stop::Io(error)) => {
                        faults.push(fault("read", &format!("{shown}/pero"), Some(&error)));
                    }
                    Err(Stop::OutOfDate) => return ScanEnd::OutOfDate,
                }
            }
        }
    }
    let mut files = Vec::new();
    for (root, place) in &sources {
        let workflows = format!("{}/pero", root.trim_end_matches('/'));
        let names = match q.list(place) {
            Ok(names) => names,
            Err(error) => {
                faults.push(fault("read", &workflows, Some(&error)));
                continue;
            }
        };
        for name in names {
            if name.first() == Some(&b'.') || !ending(&name) {
                continue;
            }
            let path = format!("{workflows}/{}", String::from_utf8_lossy(&name));
            match q.entry(place, &name) {
                Ok((_, about)) if about.is_file() => files.push((path, about.size())),
                Ok(_) => faults.push(fault("notafile", &path, None)),
                Err(Stop::Io(error)) => faults.push(fault("read", &path, Some(&error))),
                Err(Stop::OutOfDate) => return ScanEnd::OutOfDate,
            }
        }
    }
    let mut sources: Vec<String> = sources.into_iter().map(|(root, _)| root).collect();
    sources.sort();
    files.sort();
    faults.sort();
    ScanEnd::Found {
        sources,
        files,
        faults,
    }
}

/// An answer of a scan as one text, with the folder written as `S`.
fn scan_text(end: ScanEnd, folder: &str) -> String {
    let stem = folder.trim_end_matches('/');
    let short = |path: &str| match path.strip_prefix(stem) {
        Some(rest) => format!("S{rest}"),
        None => path.to_owned(),
    };
    match end {
        ScanEnd::Found {
            sources,
            files,
            faults,
        } => {
            let sources: Vec<String> = sources.iter().map(|path| short(path)).collect();
            let files: Vec<String> = files
                .iter()
                .map(|(path, size)| format!("{}:{size}", short(path)))
                .collect();
            let faults: Vec<String> = faults.iter().map(|text| text.replace(stem, "S")).collect();
            format!(
                "ok sources=[{}] files=[{}] faults=[{}]",
                sources.join(","),
                files.join(","),
                faults.join(",")
            )
        }
        ScanEnd::Missing => "missing".to_owned(),
        ScanEnd::NotAFolder => "notafolder".to_owned(),
        ScanEnd::Read(path, error) => format!("read({},{})", short(&path), kind_of(&error)),
        ScanEnd::OutOfDate => format!("read(S,Other:{MOVED})"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reader {
    Control,
    New,
    NoEnd,
    Fresh,
}

/// A scan and the number of questions that it asked (0 for the control).
fn scan(reader: Reader, folder: &str, uid: u32) -> (String, u64) {
    match reader {
        Reader::Control => (scan_control(folder), 0),
        Reader::Fresh => {
            let mut fresh = Fresh { uid, asked: 0 };
            let end = scan_with(&mut fresh, folder);
            (scan_text(end, folder), fresh.asked)
        }
        Reader::New | Reader::NoEnd => {
            let mut asked = 0;
            for _ in 0..2 {
                let mut trail = Trail::new(uid);
                let end = scan_with(&mut Pinned { trail: &mut trail }, folder);
                // E6 and N7: an attempt that is full has one result, whatever the scan made
                // of the errors of its questions.
                let end = if trail.full {
                    ScanEnd::Read(folder.to_owned(), io::Error::other(TOO_MANY_KEPT))
                } else {
                    end
                };
                let stale = matches!(end, ScanEnd::OutOfDate)
                    || (reader == Reader::New && !trail.holds());
                asked += trail.asked;
                if !stale {
                    return (scan_text(end, folder), asked);
                }
            }
            (scan_text(ScanEnd::OutOfDate, folder), asked)
        }
    }
}

fn scan_control(folder: &str) -> String {
    use pero_config::{ScanEntryError, ScanError};
    let end = match pero_config::scan_space(folder) {
        Ok(found) => ScanEnd::Found {
            sources: found.sources().to_vec(),
            files: found
                .files()
                .iter()
                .map(|file| (file.path().to_owned(), file.stamp().size()))
                .collect(),
            faults: {
                let mut faults: Vec<String> = found
                    .faults()
                    .iter()
                    .map(|entry| match entry {
                        ScanEntryError::Read { path, source } => {
                            fault("read", path, Some(source))
                        }
                        ScanEntryError::NotAFile { path } => fault("notafile", path, None),
                        other => fault("name", other.path(), None),
                    })
                    .collect();
                faults.sort();
                faults
            },
        },
        Err(ScanError::Missing { .. }) => ScanEnd::Missing,
        Err(ScanError::NotAFolder { .. }) => ScanEnd::NotAFolder,
        Err(ScanError::Read { path, source }) => ScanEnd::Read(path, source),
        Err(other) => return format!("error({other})"),
    };
    scan_text(end, folder)
}

// ---------------------------------------------------------------------------------------
// The lookup of 134, L5 to L7, for a working directory relative to the apps roots.
// ---------------------------------------------------------------------------------------

enum LookEnd {
    Found(String),
    NotFound(Vec<String>),
    NotAFolder(String),
    Read(String, io::Error),
    CannotEnter(String, io::Error),
    OutOfDate(String),
}

fn candidate(root: &str, rest: &str) -> String {
    let root = root.trim_end_matches('/');
    if rest.is_empty() {
        if root.is_empty() {
            "/".to_owned()
        } else {
            root.to_owned()
        }
    } else {
        format!("{root}/{rest}")
    }
}

fn lookup_attempt(trail: &mut Trail, rest: &str, roots: &[String]) -> LookEnd {
    let mut candidates = Vec::new();
    for root in roots {
        let path = candidate(root, rest);
        let place = match trail.walk(&top(), parts(path.as_bytes())) {
            Ok(place) => place,
            Err(Stop::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                candidates.push(path);
                continue;
            }
            Err(Stop::Io(error)) => return LookEnd::Read(path, error),
            Err(Stop::OutOfDate) => return LookEnd::OutOfDate(path),
        };
        match trail.look(&place) {
            Err(Stop::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                candidates.push(path);
                continue;
            }
            Err(Stop::Io(error)) => return LookEnd::Read(path, error),
            Err(Stop::OutOfDate) => return LookEnd::OutOfDate(path),
            Ok(about) if !about.is_dir() => return LookEnd::NotAFolder(path),
            Ok(_) => {}
        }
        return match trail.text(&with_name(&place.path, b".")) {
            Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                LookEnd::CannotEnter(path, error)
            }
            _ => LookEnd::Found(path),
        };
    }
    LookEnd::NotFound(candidates)
}

fn look_text(end: LookEnd, base: &str) -> String {
    let short = |path: &str| path.replace(base, "~");
    match end {
        LookEnd::Found(path) => format!("ok({})", short(&path)),
        LookEnd::NotFound(paths) => format!("notfound([{}])", short(&paths.join(","))),
        LookEnd::NotAFolder(path) => format!("notafolder({})", short(&path)),
        LookEnd::Read(path, error) => format!("read({},{})", short(&path), kind_of(&error)),
        LookEnd::CannotEnter(path, error) => {
            format!("cannotenter({},{})", short(&path), kind_of(&error))
        }
        LookEnd::OutOfDate(path) => format!("read({},Other:{MOVED})", short(&path)),
    }
}

fn lookup(reader: Reader, rest: &str, roots: &[String], base: &str, uid: u32) -> (String, u64) {
    if reader == Reader::Control {
        use pero_config::WorkdirError;
        let workdir = if rest.is_empty() { None } else { Some(rest) };
        let end = match pero_config::resolve_workdir(workdir, roots, None) {
            Ok(path) => LookEnd::Found(path),
            Err(WorkdirError::NotFound { candidates, .. }) => LookEnd::NotFound(candidates),
            Err(WorkdirError::NotAFolder { path, .. }) => LookEnd::NotAFolder(path),
            Err(WorkdirError::Read { path, source, .. }) => LookEnd::Read(path, source),
            Err(WorkdirError::CannotEnter { path, source, .. }) => {
                LookEnd::CannotEnter(path, source)
            }
            Err(other) => return (format!("error({other})"), 0),
        };
        return (look_text(end, base), 0);
    }
    let mut asked = 0;
    let mut last = String::new();
    for _ in 0..2 {
        let mut trail = Trail::new(uid);
        let end = lookup_attempt(&mut trail, rest, roots);
        let stale = match &end {
            LookEnd::OutOfDate(path) => {
                last = path.clone();
                true
            }
            LookEnd::Found(path)
            | LookEnd::NotAFolder(path)
            | LookEnd::Read(path, _)
            | LookEnd::CannotEnter(path, _) => {
                last = path.clone();
                reader == Reader::New && !trail.holds()
            }
            LookEnd::NotFound(paths) => {
                last = paths.last().cloned().unwrap_or_default();
                reader == Reader::New && !trail.holds()
            }
        };
        asked += trail.asked;
        if !stale {
            return (look_text(end, base), asked);
        }
    }
    (look_text(LookEnd::OutOfDate(last), base), asked)
}

// ---------------------------------------------------------------------------------------
// Entries.
// ---------------------------------------------------------------------------------------

fn dir(path: &str) {
    fs::create_dir_all(path).unwrap_or_else(|error| panic!("dir {path}: {error}"));
}

fn file(path: &str, bytes: &str) {
    if let Some(above) = Path::new(path).parent() {
        fs::create_dir_all(above).unwrap_or_else(|error| panic!("dir above {path}: {error}"));
    }
    fs::write(path, bytes).unwrap_or_else(|error| panic!("file {path}: {error}"));
}

fn link(path: &str, text: &str) {
    if let Some(above) = Path::new(path).parent() {
        fs::create_dir_all(above).unwrap_or_else(|error| panic!("dir above {path}: {error}"));
    }
    std::os::unix::fs::symlink(text, path)
        .unwrap_or_else(|error| panic!("link {path} -> {text}: {error}"));
}

/// Replaces what is at `path` by a link in one step.
fn put(path: &str, text: &str) -> io::Result<()> {
    put_via(&format!("{path}.next"), path, text)
}

/// The same with the spare link at a place of the caller's choice: a spare inside a folder
/// that the scan lists is an entry of that folder for a moment.
fn put_via(spare: &str, path: &str, text: &str) -> io::Result<()> {
    std::os::unix::fs::symlink(text, spare)?;
    fs::rename(spare, path)
}

fn mode(path: &str, bits: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(bits))
        .unwrap_or_else(|error| panic!("mode {path}: {error}"));
}

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A new folder of the probe below `place`. The probe removes it itself.
fn base_in(place: &str) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let base = format!(
        "{}/p137-{}-{n}",
        place.trim_end_matches('/'),
        std::process::id()
    );
    fs::create_dir(&base).unwrap_or_else(|error| panic!("base {base}: {error}"));
    base
}

fn uid_of(base: &str) -> u32 {
    fs::symlink_metadata(base)
        .unwrap_or_else(|error| panic!("uid of {base}: {error}"))
        .uid()
}

// ---------------------------------------------------------------------------------------
// The swap.
// ---------------------------------------------------------------------------------------

type Mover = Box<dyn FnMut(bool) -> io::Result<()> + Send>;
type Call = Box<dyn Fn(Reader) -> (String, u64)>;

struct Layout {
    call: Call,
    /// Brings the second entry (true) or the first (false) under the name.
    mover: Mover,
    first: String,
    second: String,
}

struct Options {
    reader: Reader,
    paced: bool,
    absolute: bool,
    no_swap: bool,
    spare_inside: bool,
    /// How many of the other answers are printed.
    show: usize,
}

fn texts(base: &str, absolute: bool, one: &str, two: &str) -> (String, String) {
    if absolute {
        (format!("{base}/{one}"), format!("{base}/{two}"))
    } else {
        (one.to_owned(), two.to_owned())
    }
}

/// The two trees of the layouts whose link stands above the space folder.
fn two_trees(base: &str, r1: &str, r2: &str) {
    file(&format!("{r1}/space/a/pero/x.yaml"), "1");
    file(&format!("{r1}/space/b/pero/x.yaml"), "1");
    file(&format!("{r1}/space/b/pero/y.yaml"), "1");
    file(&format!("{r2}/space/b/pero/x.yaml"), "22");
    file(&format!("{r2}/space/b/pero/z.yaml"), "22");
    file(&format!("{r2}/space/c/pero/x.yaml"), "22");
    let _ = base;
}

const TREE_ONE: &str =
    "ok sources=[S/a,S/b] files=[S/a/pero/x.yaml:1,S/b/pero/x.yaml:1,S/b/pero/y.yaml:1] faults=[]";
const TREE_TWO: &str =
    "ok sources=[S/b,S/c] files=[S/b/pero/x.yaml:2,S/b/pero/z.yaml:2,S/c/pero/x.yaml:2] faults=[]";

fn layout(name: &str, base: &str, options: &Options) -> Layout {
    let uid = uid_of(base);
    let b = base.to_owned();
    match name {
        // The link stands above the space folder; the folder that holds the link has a space
        // folder of its own, the decoy.
        "above" => {
            two_trees(&b, &format!("{b}/r1"), &format!("{b}/r2"));
            file(&format!("{b}/space/d/pero/x.yaml"), "333");
            let (one, two) = texts(&b, options.absolute, "r1", "r2");
            link(&format!("{b}/cur"), &one);
            let folder = format!("{b}/cur/space");
            let name = format!("{b}/cur");
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| put(&name, if second { &two } else { &one })),
                first: TREE_ONE.to_owned(),
                second: TREE_TWO.to_owned(),
            }
        }
        // The space folder is the link; the folder that holds it has a `pero` of its own.
        "last" => {
            two_trees(&b, &format!("{b}/r1"), &format!("{b}/r2"));
            file(&format!("{b}/pero/d.yaml"), "333");
            let (one, two) = texts(&b, options.absolute, "r1/space", "r2/space");
            link(&format!("{b}/space"), &one);
            let folder = format!("{b}/space");
            let name = folder.clone();
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| put(&name, if second { &two } else { &one })),
                first: TREE_ONE.to_owned(),
                second: TREE_TWO.to_owned(),
            }
        }
        // One source of the space folder is the link.
        "source" => {
            file(&format!("{b}/space/fix/pero/k.yaml"), "k");
            file(&format!("{b}/rel/1/pero/x.yaml"), "1");
            file(&format!("{b}/rel/1/pero/y.yaml"), "1");
            file(&format!("{b}/rel/2/pero/x.yaml"), "22");
            file(&format!("{b}/rel/2/pero/z.yaml"), "22");
            let (one, two) = if options.absolute {
                (format!("{b}/rel/1"), format!("{b}/rel/2"))
            } else {
                ("../rel/1".to_owned(), "../rel/2".to_owned())
            };
            link(&format!("{b}/space/app"), &one);
            let folder = format!("{b}/space");
            let name = format!("{b}/space/app");
            // `--spare-inside` makes the spare link in the space folder, as `ln` and `mv`
            // of a deploy would; without it the spare is outside.
            let spare = if options.spare_inside {
                format!("{b}/space/app.next")
            } else {
                dir(&format!("{b}/spare"));
                format!("{b}/spare/app")
            };
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| {
                    put_via(&spare, &name, if second { &two } else { &one })
                }),
                first: "ok sources=[S/app,S/fix] files=[S/app/pero/x.yaml:1,S/app/pero/y.yaml:1,S/fix/pero/k.yaml:1] faults=[]".to_owned(),
                second: "ok sources=[S/app,S/fix] files=[S/app/pero/x.yaml:2,S/app/pero/z.yaml:2,S/fix/pero/k.yaml:1] faults=[]".to_owned(),
            }
        }
        // One workflow file is a link, and it is replaced; a plain file stands beside it. The
        // listing of the workflows folder runs while one of its entries is renamed over.
        "entry" => {
            file(&format!("{b}/r1/a"), "1");
            file(&format!("{b}/r2/a"), "22");
            file(&format!("{b}/space/app/pero/k.yaml"), "k");
            for n in 0..20 {
                file(&format!("{b}/space/app/pero/w{n:02}.yaml"), "k");
            }
            let (one, two) = if options.absolute {
                (format!("{b}/r1/a"), format!("{b}/r2/a"))
            } else {
                ("../../../r1/a".to_owned(), "../../../r2/a".to_owned())
            };
            link(&format!("{b}/space/app/pero/a.yaml"), &one);
            let folder = format!("{b}/space");
            let name = format!("{b}/space/app/pero/a.yaml");
            let spare = if options.spare_inside {
                format!("{b}/space/app/pero/a.yaml.next")
            } else {
                dir(&format!("{b}/spare"));
                format!("{b}/spare/a")
            };
            let plain: Vec<String> = (0..20)
                .map(|n| format!("S/app/pero/w{n:02}.yaml:1"))
                .collect();
            let plain = plain.join(",");
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| {
                    put_via(&spare, &name, if second { &two } else { &one })
                }),
                first: format!(
                    "ok sources=[S/app] files=[S/app/pero/a.yaml:1,S/app/pero/k.yaml:1,{plain}] faults=[]"
                ),
                second: format!(
                    "ok sources=[S/app] files=[S/app/pero/a.yaml:2,S/app/pero/k.yaml:1,{plain}] faults=[]"
                ),
            }
        }
        // Two workflow files are links whose texts lead through one link, which is replaced.
        "files" => {
            file(&format!("{b}/r1/a"), "1");
            file(&format!("{b}/r1/b"), "1");
            file(&format!("{b}/r2/a"), "22");
            file(&format!("{b}/r2/b"), "22");
            file(&format!("{b}/a"), "333");
            file(&format!("{b}/b"), "333");
            if options.absolute {
                link(&format!("{b}/space/app/pero/a.yaml"), &format!("{b}/cur/a"));
                link(&format!("{b}/space/app/pero/b.yaml"), &format!("{b}/cur/b"));
            } else {
                link(&format!("{b}/space/app/pero/a.yaml"), "../../../cur/a");
                link(&format!("{b}/space/app/pero/b.yaml"), "../../../cur/b");
            }
            let (one, two) = texts(&b, options.absolute, "r1", "r2");
            link(&format!("{b}/cur"), &one);
            let folder = format!("{b}/space");
            let name = format!("{b}/cur");
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| put(&name, if second { &two } else { &one })),
                first: "ok sources=[S/app] files=[S/app/pero/a.yaml:1,S/app/pero/b.yaml:1] faults=[]".to_owned(),
                second: "ok sources=[S/app] files=[S/app/pero/a.yaml:2,S/app/pero/b.yaml:2] faults=[]".to_owned(),
            }
        }
        // The tree that the link has left is moved away at once.
        "gone" => {
            two_trees(&b, &format!("{b}/k/r1"), &format!("{b}/park/r2"));
            file(&format!("{b}/k/space/d/pero/x.yaml"), "333");
            link(&format!("{b}/k/cur"), "r1");
            let folder = format!("{b}/k/cur/space");
            let k = format!("{b}/k");
            let park = format!("{b}/park");
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| {
                    let (to, from) = if second { ("r2", "r1") } else { ("r1", "r2") };
                    fs::rename(format!("{park}/{to}"), format!("{k}/{to}"))?;
                    put(&format!("{k}/cur"), to)?;
                    fs::rename(format!("{k}/{from}"), format!("{park}/{from}"))
                }),
                first: TREE_ONE.to_owned(),
                second: TREE_TWO.to_owned(),
            }
        }
        // The workflow files of the tree that the link has left are removed one by one, and
        // written again before the link comes back.
        "emptied" => {
            two_trees(&b, &format!("{b}/r1"), &format!("{b}/r2"));
            file(&format!("{b}/space/d/pero/x.yaml"), "333");
            link(&format!("{b}/cur"), "r1");
            let folder = format!("{b}/cur/space");
            let one = [
                format!("{b}/r1/space/a/pero/x.yaml"),
                format!("{b}/r1/space/b/pero/x.yaml"),
                format!("{b}/r1/space/b/pero/y.yaml"),
            ];
            let two = [
                format!("{b}/r2/space/b/pero/x.yaml"),
                format!("{b}/r2/space/b/pero/z.yaml"),
                format!("{b}/r2/space/c/pero/x.yaml"),
            ];
            let name = format!("{b}/cur");
            Layout {
                call: Box::new(move |reader| scan(reader, &folder, uid)),
                mover: Box::new(move |second| {
                    let (to, text, bytes, from) = if second {
                        (&two, "r2", "22", &one)
                    } else {
                        (&one, "r1", "1", &two)
                    };
                    for path in to {
                        fs::write(path, bytes)?;
                    }
                    put(&name, text)?;
                    for path in from {
                        fs::remove_file(path)?;
                    }
                    Ok(())
                }),
                first: TREE_ONE.to_owned(),
                second: TREE_TWO.to_owned(),
            }
        }
        // The lookup: the own apps root lies behind the link. The first tree has the
        // application, the second has not, and the main root has it. The decoy is a file.
        "wabove" => {
            dir(&format!("{b}/r1/apps/app"));
            dir(&format!("{b}/r2/apps"));
            dir(&format!("{b}/main/app"));
            file(&format!("{b}/apps/app"), "decoy");
            let (one, two) = texts(&b, options.absolute, "r1", "r2");
            link(&format!("{b}/cur"), &one);
            let roots = vec![format!("{b}/cur/apps"), format!("{b}/main")];
            let name = format!("{b}/cur");
            let base = b.clone();
            Layout {
                call: Box::new(move |reader| lookup(reader, "app", &roots, &base, uid)),
                mover: Box::new(move |second| put(&name, if second { &two } else { &one })),
                first: "ok(~/cur/apps/app)".to_owned(),
                second: "ok(~/main/app)".to_owned(),
            }
        }
        // The lookup: both trees have the application, the main root has it too, and the
        // tree that the link has left is moved away at once. One answer is right.
        "wgone" => {
            dir(&format!("{b}/k/r1/apps/app"));
            dir(&format!("{b}/park/r2/apps/app"));
            dir(&format!("{b}/main/app"));
            file(&format!("{b}/k/apps/app"), "decoy");
            link(&format!("{b}/k/cur"), "r1");
            let roots = vec![format!("{b}/k/cur/apps"), format!("{b}/main")];
            let k = format!("{b}/k");
            let park = format!("{b}/park");
            let base = b.clone();
            Layout {
                call: Box::new(move |reader| lookup(reader, "app", &roots, &base, uid)),
                mover: Box::new(move |second| {
                    let (to, from) = if second { ("r2", "r1") } else { ("r1", "r2") };
                    fs::rename(format!("{park}/{to}"), format!("{k}/{to}"))?;
                    put(&format!("{k}/cur"), to)?;
                    fs::rename(format!("{k}/{from}"), format!("{park}/{from}"))
                }),
                first: "ok(~/k/cur/apps/app)".to_owned(),
                second: "ok(~/k/cur/apps/app)".to_owned(),
            }
        }
        // The lookup: the candidate itself is the link, to a file and to nothing in turn.
        // The folder that holds the link is a folder, so an answer that goes astray is `ok`.
        "wlast" => {
            file(&format!("{b}/f1"), "x");
            dir(&format!("{b}/apps"));
            let (one, two) = if options.absolute {
                (format!("{b}/f1"), format!("{b}/nothing"))
            } else {
                ("../f1".to_owned(), "../nothing".to_owned())
            };
            link(&format!("{b}/apps/app"), &one);
            let roots = vec![format!("{b}/apps")];
            let name = format!("{b}/apps/app");
            let base = b.clone();
            Layout {
                call: Box::new(move |reader| lookup(reader, "app", &roots, &base, uid)),
                mover: Box::new(move |second| put(&name, if second { &two } else { &one })),
                first: "notafolder(~/apps/app)".to_owned(),
                second: "notfound([~/apps/app])".to_owned(),
            }
        }
        other => panic!("no layout {other}"),
    }
}

fn swap(name: &str, place: &str, calls: u64, options: &Options) {
    let base = base_in(place);
    let Layout {
        call,
        mut mover,
        first,
        second,
    } = layout(name, &base, options);

    // Both answers are checked with nothing moving, for every reader.
    let at_start = call(options.reader).0;
    mover(true).unwrap_or_else(|error| panic!("the first move: {error}"));
    let after = call(options.reader).0;
    mover(false).unwrap_or_else(|error| panic!("the move back: {error}"));
    if at_start != first || after != second {
        println!(
            "SETUP MISMATCH layout={name} reader={:?}\n  first  {at_start}\n  wanted {first}\n  second {after}\n  wanted {second}",
            options.reader
        );
        let _ = fs::remove_dir_all(&base);
        std::process::exit(2);
    }

    let stop = Arc::new(AtomicBool::new(false));
    let returned = Arc::new(AtomicU64::new(0));
    let moves = Arc::new(AtomicU64::new(0));
    let swapper = {
        let stop = Arc::clone(&stop);
        let returned = Arc::clone(&returned);
        let moves = Arc::clone(&moves);
        let paced = options.paced;
        let no_swap = options.no_swap;
        std::thread::spawn(move || -> io::Result<()> {
            let mut to_second = true;
            while !no_swap && !stop.load(Ordering::Relaxed) {
                mover(to_second)?;
                moves.fetch_add(1, Ordering::Relaxed);
                to_second = !to_second;
                if paced {
                    let seen = returned.load(Ordering::Relaxed);
                    while returned.load(Ordering::Relaxed) < seen + 2
                        && !stop.load(Ordering::Relaxed)
                    {
                        std::thread::yield_now();
                    }
                }
            }
            Ok(())
        })
    };

    // What marks an answer that came from the folder that holds the replaced link, where the
    // fault of ext4 goes on: a file of three bytes, or the decoy of a lookup.
    let decoy = match name {
        "above" | "last" | "files" | "gone" | "emptied" => ":3",
        "wabove" | "wgone" => "notafolder",
        "wlast" => "ok(",
        _ => "",
    };
    let (mut firsts, mut seconds, mut refused, mut others) = (0u64, 0u64, 0u64, 0u64);
    let mut decoys = 0u64;
    let mut other: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut asked = 0u64;
    let started = Instant::now();
    for n in 0..calls {
        let (answer, questions) = call(options.reader);
        returned.fetch_add(1, Ordering::Relaxed);
        asked += questions;
        if answer == first {
            firsts += 1;
        } else if answer == second {
            seconds += 1;
        } else if answer.contains(MOVED) {
            refused += 1;
        } else {
            others += 1;
            let from_decoy = !decoy.is_empty() && answer.contains(decoy);
            if from_decoy {
                decoys += 1;
            }
            if from_decoy || other.len() < 400 || other.contains_key(&answer) {
                other.entry(answer).or_insert((0, n)).0 += 1;
            }
        }
        if swapper.is_finished() {
            break;
        }
    }
    let micros = started.elapsed().as_micros() as f64 / returned.load(Ordering::Relaxed) as f64;
    stop.store(true, Ordering::Relaxed);
    let swapped = swapper.join();
    println!(
        "swap layout={name} reader={:?} paced={} absolute={} spare_inside={} place={place} calls={} moves={} first={firsts} second={seconds} refused={refused} other={others} from_decoy={decoys} distinct_other={} micros={micros:.2} asked_per_call={:.1}",
        options.reader,
        options.paced,
        options.absolute,
        options.spare_inside,
        returned.load(Ordering::Relaxed),
        moves.load(Ordering::Relaxed),
        other.len(),
        asked as f64 / returned.load(Ordering::Relaxed) as f64,
    );
    if first == second {
        println!("  one answer is right in this layout; it is counted as first");
    }
    // The most frequent other answers, and every answer from the decoy.
    let mut shown: Vec<(&String, &(u64, u64))> = other.iter().collect();
    shown.sort_by(|a, b| b.1.0.cmp(&a.1.0));
    for (at, (answer, (count, first_at))) in shown.iter().enumerate() {
        let from_decoy = !decoy.is_empty() && answer.contains(decoy);
        if at < options.show || (from_decoy && at < options.show + 12) {
            let mark = if from_decoy { " DECOY" } else { "" };
            println!("  other x{count} (first at call {first_at}){mark}: {answer}");
        }
    }
    match swapped {
        Ok(Ok(())) => {}
        Ok(Err(error)) => println!("  SWAPPER FAILED: {error}"),
        Err(_) => println!("  SWAPPER PANICKED"),
    }
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

// ---------------------------------------------------------------------------------------
// The secrets read of 136 while its link leads in turn to a file of the user and to a file
// of another user (code review 1 of 136, finding 2).
// ---------------------------------------------------------------------------------------

fn ready<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match future.as_mut().poll(&mut context) {
        std::task::Poll::Ready(output) => output,
        std::task::Poll::Pending => panic!("the future is pending"),
    }
}

/// The link `<base>/k/prod.env` leads in turn to `own.env`, a file of the user with the
/// mode 0600, and to `/bin/sh`. The read as merged (`merged`) answers with the value or
/// with `ForeignOwner`. `fault` is a read that takes the owner from a question about the
/// path and everything else from the opened file: it can answer `OpenToOthers`, for the
/// mode of `/bin/sh` beside the owner of `own.env`.
fn secrets(place: &str, calls: u64, fault: bool, paced: bool) {
    use pero_config::{Config, EnvFileSecrets, Environment, SecretProvider, SecretsError, Spaces};
    let base = base_in(place);
    let me = uid_of(&base);
    let other_owner = fs::metadata("/bin/sh").map(|about| about.uid()).unwrap_or(0);
    file(&format!("{base}/pero.toml"), "");
    dir(&format!("{base}/spaces"));
    file(&format!("{base}/k/own.env"), "A=made-up-one\n");
    mode(&format!("{base}/k/own.env"), 0o600);
    let path = format!("{base}/k/prod.env");
    link(&path, "own.env");
    file(
        &format!("{base}/spaces.d/prod.toml"),
        &format!("secrets_file = '{path}'\n"),
    );
    let spaces_root = format!("{base}/spaces");
    let roots = [
        ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
        ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
        ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
    ];
    let main = format!("{base}/pero.toml");
    let config = Config::load(Some(Path::new(&main)), &Environment::new(roots.iter().copied()))
        .unwrap_or_else(|error| panic!("config: {error:?}"));
    let spaces = Spaces::load(&config).unwrap_or_else(|error| panic!("spaces: {error:?}"));
    let provider = EnvFileSecrets::new(&spaces);
    let space = pero_contracts::SpaceName::new("prod").expect("space name");
    let names = [pero_contracts::workflow::SecretName::new("A").expect("secret name")];

    let stop = Arc::new(AtomicBool::new(false));
    let returned = Arc::new(AtomicU64::new(0));
    let moves = Arc::new(AtomicU64::new(0));
    let swapper = {
        let stop = Arc::clone(&stop);
        let returned = Arc::clone(&returned);
        let moves = Arc::clone(&moves);
        let name = path.clone();
        std::thread::spawn(move || -> io::Result<()> {
            let mut second = true;
            while !stop.load(Ordering::Relaxed) {
                put(&name, if second { "/bin/sh" } else { "own.env" })?;
                moves.fetch_add(1, Ordering::Relaxed);
                second = !second;
                if paced {
                    let seen = returned.load(Ordering::Relaxed);
                    while returned.load(Ordering::Relaxed) < seen + 2
                        && !stop.load(Ordering::Relaxed)
                    {
                        std::thread::yield_now();
                    }
                }
            }
            Ok(())
        })
    };
    let (mut value, mut foreign, mut refused, mut others) = (0u64, 0u64, 0u64, 0u64);
    let mut other: BTreeMap<String, u64> = BTreeMap::new();
    let started = Instant::now();
    for _ in 0..calls {
        let answer = if fault {
            match pero_platform::open_regular(Path::new(&path), pero_platform::LastLink::Follow) {
                Err(error) => format!("open failed: {error:?}"),
                Ok(opened) => match fs::metadata(&path) {
                    Err(error) => format!("the question failed: {:?}", error.kind()),
                    Ok(about) if about.uid() != me => "foreign".to_owned(),
                    Ok(_) if opened.mode() & 0o077 != 0 => {
                        format!("OpenToOthers({:o})", opened.mode())
                    }
                    Ok(_) => "value".to_owned(),
                },
            }
        } else {
            match ready(provider.fetch(&space, &names)) {
                Ok(found) => {
                    let right = found
                        .iter()
                        .all(|(name, value)| name.as_str() == "A" && value.expose() == "made-up-one");
                    if right && found.len() == 1 {
                        "value".to_owned()
                    } else {
                        "another value".to_owned()
                    }
                }
                Err(SecretsError::ForeignOwner { owner, daemon, .. })
                    if owner == other_owner && daemon == me =>
                {
                    "foreign".to_owned()
                }
                Err(SecretsError::Read { source, .. }) if source.to_string() == MOVED => {
                    "moved".to_owned()
                }
                Err(SecretsError::Read { source, .. }) => format!("Read({})", kind_of(&source)),
                Err(error) => format!("{error:?}").chars().take(60).collect(),
            }
        };
        returned.fetch_add(1, Ordering::Relaxed);
        match answer.as_str() {
            "value" => value += 1,
            "foreign" => foreign += 1,
            "moved" => refused += 1,
            _ => {
                others += 1;
                *other.entry(answer).or_insert(0) += 1;
            }
        }
        if swapper.is_finished() {
            break;
        }
    }
    let done = returned.load(Ordering::Relaxed);
    let micros = started.elapsed().as_micros() as f64 / done as f64;
    stop.store(true, Ordering::Relaxed);
    let swapped = swapper.join();
    println!(
        "secrets place={place} reader={} paced={paced} me={me} owner_of_bin_sh={other_owner} calls={done} moves={} value={value} foreign_owner={foreign} moved={refused} other={others} micros={micros:.2}",
        if fault { "fault" } else { "merged" },
        moves.load(Ordering::Relaxed),
    );
    for (answer, count) in &other {
        println!("  other x{count}: {answer}");
    }
    match swapped {
        Ok(Ok(())) => {}
        Ok(Err(error)) => println!("  SWAPPER FAILED: {error}"),
        Err(_) => println!("  SWAPPER PANICKED"),
    }
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

// ---------------------------------------------------------------------------------------
// One listing while an entry of the listed folder is renamed over.
// ---------------------------------------------------------------------------------------

/// Lists a folder of `plain` files and one link again and again, while the link is replaced
/// by a rename from a spare name. Counts the listings that do not hold the name of the link
/// exactly once, and those with a wrong number of names.
fn listing(place: &str, calls: u64, plain: usize, spare_inside: bool) {
    let base = base_in(place);
    let folder = format!("{base}/d");
    dir(&folder);
    for n in 0..plain {
        file(&format!("{folder}/w{n:05}.yaml"), "");
    }
    file(&format!("{base}/r1/a"), "1");
    file(&format!("{base}/r2/a"), "22");
    let name = format!("{folder}/a.yaml");
    link(&name, "../r1/a");
    let spare = if spare_inside {
        format!("{folder}/a.yaml.next")
    } else {
        dir(&format!("{base}/spare"));
        format!("{base}/spare/a")
    };
    let stop = Arc::new(AtomicBool::new(false));
    let moves = Arc::new(AtomicU64::new(0));
    let swapper = {
        let stop = Arc::clone(&stop);
        let moves = Arc::clone(&moves);
        std::thread::spawn(move || -> io::Result<()> {
            let mut second = true;
            while !stop.load(Ordering::Relaxed) {
                put_via(&spare, &name, if second { "../r2/a" } else { "../r1/a" })?;
                moves.fetch_add(1, Ordering::Relaxed);
                second = !second;
            }
            Ok(())
        })
    };
    let (mut once, mut missing, mut twice, mut short, mut long, mut failed) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut done = 0u64;
    let started = Instant::now();
    for _ in 0..calls {
        done += 1;
        let listed = fs::read_dir(&folder).and_then(|entries| {
            let mut names = Vec::new();
            for entry in entries {
                names.push(entry?.file_name().into_vec());
            }
            Ok(names)
        });
        let names = match listed {
            Ok(names) => names,
            Err(_) => {
                failed += 1;
                continue;
            }
        };
        let links = names.iter().filter(|name| *name == b"a.yaml").count();
        let others = names
            .iter()
            .filter(|name| *name != b"a.yaml" && *name != b"a.yaml.next")
            .count();
        match links {
            0 => missing += 1,
            1 => once += 1,
            _ => twice += 1,
        }
        if others < plain {
            short += 1;
        } else if others > plain {
            long += 1;
        }
        if swapper.is_finished() {
            break;
        }
    }
    let micros = started.elapsed().as_micros() as f64 / done as f64;
    stop.store(true, Ordering::Relaxed);
    let swapped = swapper.join();
    println!(
        "listing place={place} plain={plain} spare_inside={spare_inside} calls={done} moves={} link_once={once} link_missing={missing} link_twice={twice} plain_short={short} plain_long={long} failed={failed} micros={micros:.1}",
        moves.load(Ordering::Relaxed),
    );
    match swapped {
        Ok(Ok(())) => {}
        Ok(Err(error)) => println!("  SWAPPER FAILED: {error}"),
        Err(_) => println!("  SWAPPER PANICKED"),
    }
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

// ---------------------------------------------------------------------------------------
// The cost of a scan with nothing moved.
// ---------------------------------------------------------------------------------------

fn cost(place: &str, calls: u64, reader: Reader, sources: usize, files: usize, behind: bool, file_links: bool) {
    let base = base_in(place);
    let uid = uid_of(&base);
    let space = format!("{base}/real/space");
    for s in 0..sources {
        let workflows = if sources == 1 {
            format!("{space}/pero")
        } else {
            format!("{space}/s{s}/pero")
        };
        dir(&workflows);
        for f in 0..files {
            if file_links {
                file(&format!("{base}/store/s{s}/w{f}"), "x");
                let up = if sources == 1 { "../../.." } else { "../../../.." };
                link(
                    &format!("{workflows}/w{f}.yaml"),
                    &format!("{up}/store/s{s}/w{f}"),
                );
            } else {
                file(&format!("{workflows}/w{f}.yaml"), "x");
            }
        }
    }
    let folder = if behind {
        link(&format!("{base}/cur"), "real");
        format!("{base}/cur/space")
    } else {
        space
    };
    let (answer, asked) = scan(reader, &folder, uid);
    let wanted = sources * files;
    let found = answer.matches(".yaml:").count();
    let started = Instant::now();
    for _ in 0..calls {
        let _ = scan(reader, &folder, uid);
    }
    let micros = started.elapsed().as_micros() as f64 / calls as f64;
    println!(
        "cost reader={reader:?} place={place} sources={sources} files_each={files} behind_link={behind} file_links={file_links} parts_of_folder={} calls={calls} micros_per_scan={micros:.1} questions_per_scan={asked} files_found={found} of {wanted}",
        parts(folder.as_bytes()).len(),
    );
    if found != wanted {
        println!("  WRONG COUNT: {answer}");
    }
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

fn cost_lookup(place: &str, calls: u64, reader: Reader, behind: bool) {
    let base = base_in(place);
    let uid = uid_of(&base);
    dir(&format!("{base}/real/own"));
    dir(&format!("{base}/real/main/tasks/portal"));
    let at = if behind {
        link(&format!("{base}/cur"), "real");
        format!("{base}/cur")
    } else {
        format!("{base}/real")
    };
    let roots = vec![format!("{at}/own"), format!("{at}/main")];
    let (answer, asked) = lookup(reader, "tasks/portal", &roots, &base, uid);
    let started = Instant::now();
    for _ in 0..calls {
        let _ = lookup(reader, "tasks/portal", &roots, &base, uid);
    }
    let micros = started.elapsed().as_micros() as f64 / calls as f64;
    println!(
        "cost-lookup reader={reader:?} place={place} behind_link={behind} calls={calls} micros_per_lookup={micros:.2} questions_per_lookup={asked} answer={answer}"
    );
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

// ---------------------------------------------------------------------------------------
// Fixed layouts: the answer of main beside the answer of the design, nothing moved.
// ---------------------------------------------------------------------------------------

fn fixed(place: &str) {
    let base = base_in(place);
    let uid = uid_of(&base);
    let stopped = {
        let shut = format!("{base}/shut-test");
        dir(&shut);
        mode(&shut, 0o000);
        let stopped = fs::read_dir(&shut).is_err();
        mode(&shut, 0o755);
        stopped
    };
    let mut same = 0;
    let mut differ = 0;
    let mut compare = |what: &str, control: String, new: String| {
        if control == new {
            same += 1;
            println!("fixed same   {what}: {control}");
        } else {
            differ += 1;
            println!("fixed DIFFER {what}\n    main: {control}\n    new:  {new}");
        }
    };
    let mut n = 0;
    let mut next = || {
        n += 1;
        let t = format!("{base}/c{n}");
        dir(&t);
        t
    };
    let both = |folder: &str| (scan(Reader::Control, folder, uid).0, scan(Reader::New, folder, uid).0);

    // The scan.
    let t = next();
    file(&format!("{t}/space/pero/a.yaml"), "x");
    let (c, w) = both(&format!("{t}/space"));
    compare("one source", c, w);
    let (c, w) = both(&format!("{t}/space/"));
    compare("one source, a / at the end", c, w);
    let (c, w) = both(&format!("{t}/space//"));
    compare("one source, // at the end", c, w);
    let (c, w) = both(&format!("{t}/space/."));
    compare("one source, /. at the end", c, w);
    dir(&format!("{t}/x"));
    let (c, w) = both(&format!("{t}/x/../space"));
    compare("one source, a .. in the text", c, w);
    let (c, w) = both(&format!("{t}/nope"));
    compare("nothing there", c, w);
    let (c, w) = both(&format!("{t}/space/pero/a.yaml"));
    compare("a file as the space folder", c, w);
    let (c, w) = both(&format!("{t}/space/pero/a.yaml/"));
    compare("a file with a / at the end", c, w);
    let (c, w) = both(&format!("{t}/space/pero/a.yaml/space"));
    compare("a path through a file", c, w);

    let t = next();
    file(&format!("{t}/space/a/pero/x.yaml"), "x");
    file(&format!("{t}/space/b/pero/y.yml"), "yy");
    file(&format!("{t}/space/docs/readme.md"), "x");
    file(&format!("{t}/space/notes.yaml"), "x");
    file(&format!("{t}/space/.hidden/pero/h.yaml"), "x");
    dir(&format!("{t}/space/empty/pero"));
    file(&format!("{t}/space/odd/pero"), "x");
    file(&format!("{t}/space/a/pero/sub/m.yaml"), "x");
    file(&format!("{t}/space/a/pero/.h.yaml"), "x");
    dir(&format!("{t}/space/a/pero/dir.yaml"));
    let (c, w) = both(&format!("{t}/space"));
    compare("several sources", c, w);

    let t = next();
    file(&format!("{t}/real/pero/a.yaml"), "x");
    link(&format!("{t}/space"), &format!("{t}/real"));
    let (c, w) = both(&format!("{t}/space"));
    compare("the space folder is a link", c, w);
    link(&format!("{t}/gone"), &format!("{t}/nothing"));
    let (c, w) = both(&format!("{t}/gone"));
    compare("the space folder is a link to nothing", c, w);
    link(&format!("{t}/tofile"), &format!("{t}/real/pero/a.yaml"));
    let (c, w) = both(&format!("{t}/tofile"));
    compare("the space folder is a link to a file", c, w);
    link(&format!("{t}/loop"), &format!("{t}/loop"));
    let (c, w) = both(&format!("{t}/loop"));
    compare("the space folder is a link in a circle", c, w);
    link(&format!("{t}/rel"), "real/");
    let (c, w) = both(&format!("{t}/rel"));
    compare("the space folder is a link whose text ends with /", c, w);

    let t = next();
    file(&format!("{t}/clones/billing/pero/x.yaml"), "x");
    link(&format!("{t}/space/billing"), &format!("{t}/clones/billing"));
    file(&format!("{t}/elsewhere/y.yaml"), "yy");
    dir(&format!("{t}/space/crm"));
    link(&format!("{t}/space/crm/pero"), &format!("{t}/elsewhere"));
    link(&format!("{t}/space/gone"), &format!("{t}/nothing"));
    link(&format!("{t}/space/b"), &format!("{t}/space/b"));
    dir(&format!("{t}/space/a"));
    link(&format!("{t}/space/a/pero"), &format!("{t}/space/a/pero"));
    dir(&format!("{t}/space/d"));
    link(&format!("{t}/space/d/pero"), &format!("{t}/nothing"));
    link(&format!("{t}/space/tofile"), &format!("{t}/elsewhere/y.yaml"));
    let (c, w) = both(&format!("{t}/space"));
    compare("sources that are links, and links that lead nowhere or in a circle", c, w);

    let t = next();
    link(&format!("{t}/space/pero"), &format!("{t}/nothing"));
    let (c, w) = both(&format!("{t}/space"));
    compare("the own pero is a link to nothing", c, w);
    let t = next();
    link(&format!("{t}/space/pero"), &format!("{t}/space/pero"));
    let (c, w) = both(&format!("{t}/space"));
    compare("the own pero is a link in a circle", c, w);
    let t = next();
    file(&format!("{t}/space/real/a.yaml"), "x");
    link(&format!("{t}/space/pero"), "real");
    let (c, w) = both(&format!("{t}/space"));
    compare("the own pero is a link with a relative text", c, w);

    let t = next();
    file(&format!("{t}/outside/real.yaml"), "from outside");
    link(&format!("{t}/space/pero/l.yaml"), &format!("{t}/outside/real.yaml"));
    link(&format!("{t}/space/pero/d.yaml"), &format!("{t}/nothing"));
    link(&format!("{t}/space/pero/loop.yaml"), &format!("{t}/space/pero/loop.yaml"));
    link(&format!("{t}/space/pero/dir.yaml"), &format!("{t}/outside"));
    link(&format!("{t}/space/pero/plain"), &format!("{t}/outside/real.yaml"));
    link(&format!("{t}/space/pero/up.yaml"), "../../outside/real.yaml");
    link(&format!("{t}/space/pero/slash.yaml"), &format!("{t}/outside/real.yaml/"));
    let (c, w) = both(&format!("{t}/space"));
    compare("workflow files that are links", c, w);

    // Chains of links.
    for count in [32usize, 33, 40, 41] {
        let t = next();
        file(&format!("{t}/real/pero/a.yaml"), "x");
        for i in 1..count {
            link(&format!("{t}/l{i}"), &format!("l{}", i + 1));
        }
        link(&format!("{t}/l{count}"), "real");
        let (c, w) = both(&format!("{t}/l1"));
        compare(&format!("the space folder through {count} links"), c, w);
    }
    for (above, own) in [(31usize, 1usize), (31, 2), (39, 1), (39, 2), (40, 1)] {
        let t = next();
        file(&format!("{t}/store/f"), "x");
        dir(&format!("{t}/real/pero"));
        for i in 1..above {
            link(&format!("{t}/l{i}"), &format!("l{}", i + 1));
        }
        link(&format!("{t}/l{above}"), "real");
        // The workflow file is a link, and `own` counts it.
        if own == 1 {
            link(&format!("{t}/real/pero/w.yaml"), "../../store/f");
        } else {
            for i in 1..own - 1 {
                link(&format!("{t}/store/m{i}"), &format!("m{}", i + 1));
            }
            link(&format!("{t}/store/m{}", own - 1), "f");
            link(&format!("{t}/real/pero/w.yaml"), "../../store/m1");
        }
        let (c, w) = both(&format!("{t}/l1"));
        compare(
            &format!(
                "{above} links to the space folder, then a workflow file through {own} links"
            ),
            c,
            w,
        );
    }

    // Folders that are closed.
    if stopped {
        let t = next();
        file(&format!("{t}/space/pero/a.yaml"), "x");
        mode(&format!("{t}/space"), 0o000);
        let (c, w) = both(&format!("{t}/space"));
        let (c2, w2) = both(&format!("{t}/space/"));
        mode(&format!("{t}/space"), 0o755);
        compare("a closed space folder", c, w);
        compare("a closed space folder with a / at the end", c2, w2);
        mode(&format!("{t}/space"), 0o400);
        let (c, w) = both(&format!("{t}/space"));
        mode(&format!("{t}/space"), 0o755);
        compare("a space folder of the mode 0400", c, w);
        mode(&format!("{t}/space"), 0o100);
        let (c, w) = both(&format!("{t}/space"));
        mode(&format!("{t}/space"), 0o755);
        compare("a space folder of the mode 0100", c, w);

        let t = next();
        file(&format!("{t}/space/a/pero/a.yaml"), "x");
        mode(&format!("{t}/space"), 0o300);
        let (c, w) = both(&format!("{t}/space"));
        mode(&format!("{t}/space"), 0o755);
        compare("several sources, the space folder of the mode 0300", c, w);

        let t = next();
        for s in ["a", "b", "c", "d"] {
            file(&format!("{t}/space/{s}/pero/x.yaml"), "x");
        }
        file(&format!("{t}/space/c/pero/y.yaml"), "x");
        mode(&format!("{t}/space/a"), 0o000);
        mode(&format!("{t}/space/b/pero"), 0o000);
        mode(&format!("{t}/space/c/pero"), 0o400);
        let (c, w) = both(&format!("{t}/space"));
        mode(&format!("{t}/space/a"), 0o755);
        mode(&format!("{t}/space/b/pero"), 0o755);
        mode(&format!("{t}/space/c/pero"), 0o755);
        compare("closed sources and closed workflows folders", c, w);
    } else {
        println!("fixed: the user is not stopped by a mode; the closed folders were not run");
    }

    // The lookup.
    let look = |rest: &str, roots: &[String]| {
        (
            lookup(Reader::Control, rest, roots, &base, uid).0,
            lookup(Reader::New, rest, roots, &base, uid).0,
        )
    };
    let t = next();
    let own = format!("{t}/own");
    let main = format!("{t}/main");
    let apps = vec![own.clone(), main.clone()];
    dir(&format!("{own}/billing"));
    dir(&format!("{main}/billing/etl"));
    dir(&format!("{main}/crm"));
    file(&format!("{own}/plain"), "x");
    dir(&format!("{t}/elsewhere/inner"));
    link(&format!("{own}/lbilling"), &format!("{t}/elsewhere"));
    link(&format!("{own}/lcrm"), &format!("{t}/nothing"));
    dir(&format!("{main}/lcrm"));
    link(&format!("{own}/doc"), &format!("{own}/plain"));
    dir(&format!("{main}/doc"));
    link(&format!("{own}/loop"), &format!("{own}/loop"));
    dir(&format!("{main}/loop"));
    link(&format!("{own}/up"), "..");
    link(&format!("{own}/slash"), "billing/");
    for rest in [
        "billing",
        "crm",
        "billing/etl",
        "nope",
        "plain",
        "plain/x",
        "lbilling",
        "lbilling/inner",
        "lcrm",
        "doc",
        "loop",
        "up/elsewhere",
        "slash",
        "",
    ] {
        let (c, w) = look(rest, &apps);
        compare(&format!("lookup of {rest:?}"), c, w);
    }
    let (c, w) = look("billing", &[format!("{own}/"), format!("{main}//")]);
    compare("lookup with roots that end with /", c, w);
    let (c, w) = look("x", &[]);
    compare("lookup without a root", c, w);
    for count in [32usize, 33, 40, 41] {
        let t = next();
        dir(&format!("{t}/real/app"));
        for i in 1..count {
            link(&format!("{t}/l{i}"), &format!("l{}", i + 1));
        }
        link(&format!("{t}/l{count}"), "real");
        let (c, w) = look("app", &[format!("{t}/l1")]);
        compare(&format!("lookup below a root through {count} links"), c, w);
    }
    if stopped {
        let t = next();
        let own = format!("{t}/own");
        let main = format!("{t}/main");
        let apps = vec![own.clone(), main.clone()];
        dir(&own);
        dir(&format!("{main}/billing"));
        dir(&format!("{main}/locked"));
        dir(&format!("{main}/enter-only"));
        mode(&format!("{main}/enter-only"), 0o100);
        let (c, w) = look("enter-only", &apps);
        mode(&format!("{main}/enter-only"), 0o755);
        compare("lookup of a folder of the mode 0100", c, w);
        for bits in [0o000, 0o400, 0o600] {
            mode(&format!("{main}/locked"), bits);
            let (c, w) = look("locked", &apps);
            mode(&format!("{main}/locked"), 0o755);
            compare(&format!("lookup of a folder of the mode {bits:o}"), c, w);
        }
        mode(&own, 0o000);
        let (c, w) = look("billing", &apps);
        let (c2, w2) = look("", &apps);
        mode(&own, 0o755);
        compare("lookup below a closed root", c, w);
        compare("lookup of a closed root itself", c2, w2);
        link(&format!("{main}/tolocked"), "locked");
        link(&format!("{main}/tolockedslash"), "locked/");
        mode(&format!("{main}/locked"), 0o000);
        let (c, w) = look("tolocked", &apps);
        let (c2, w2) = look("tolockedslash", &apps);
        mode(&format!("{main}/locked"), 0o755);
        compare("lookup of a link to a closed folder", c, w);
        compare("lookup of a link to a closed folder whose text ends with /", c2, w2);
    }

    // A folder that every user may write, with the sticky bit: a link of the user of the
    // probe is followed at the last part of a question (136 X13).
    let t = next();
    file(&format!("{t}/real/space/app/pero/a.yaml"), "x");
    dir(&format!("{t}/real/work"));
    dir(&format!("{t}/pub"));
    mode(&format!("{t}/pub"), 0o1777);
    link(&format!("{t}/pub/space"), &format!("{t}/real/space"));
    link(&format!("{t}/pub/app"), &format!("{t}/real/space/app"));
    link(&format!("{t}/pub/work"), &format!("{t}/real/work"));
    let (c, w) = both(&format!("{t}/pub/space"));
    compare("the space folder is a link of the user in a sticky folder", c, w);
    let (c, w) = both(&format!("{t}/pub"));
    compare("a source is a link of the user in a sticky space folder", c, w);
    let (c, w) = look("work", &[format!("{t}/pub")]);
    compare("lookup of a link of the user in a sticky folder", c, w);

    // A link whose text the user may not read (136 X14): only macOS has one.
    let t = next();
    file(&format!("{t}/real/space/app/pero/a.yaml"), "x");
    dir(&format!("{t}/real/apps/app"));
    link(&format!("{t}/cur"), "real");
    file(&format!("{t}/plain/app/pero/a.yaml"), "x");
    link(&format!("{t}/plain/lnk"), "app");
    link(&format!("{t}/plain/app/pero/l.yaml"), "a.yaml");
    for name in ["cur", "plain/lnk", "plain/app/pero/l.yaml"] {
        let _ = std::process::Command::new("chmod")
            .args(["-h", "000"])
            .arg(format!("{t}/{name}"))
            .stderr(std::process::Stdio::null())
            .status();
    }
    if fs::read_link(format!("{t}/cur")).is_ok() {
        println!("fixed: a link without the read permission cannot be made here; not run");
    } else {
        let (c, w) = both(&format!("{t}/cur/space"));
        compare("a link above the space folder that may not be read", c, w);
        let (c, w) = both(&format!("{t}/plain"));
        compare("a source and a workflow file that are links which may not be read", c, w);
        let (c, w) = look("app", &[format!("{t}/cur/apps"), format!("{t}/real/apps")]);
        compare("lookup through a link that may not be read", c, w);
    }

    // The bound of E6: 250 workflow files, each through 40 links, are 10 000 texts.
    let t = next();
    dir(&format!("{t}/space/app/pero"));
    for n in 0..250 {
        file(&format!("{t}/store/f{n:03}"), "x");
        for i in 1..39 {
            link(&format!("{t}/store/l{n:03}-{i}"), &format!("l{n:03}-{}", i + 1));
        }
        link(&format!("{t}/store/l{n:03}-39"), &format!("f{n:03}"));
        link(
            &format!("{t}/space/app/pero/w{n:03}.yaml"),
            &format!("../../../store/l{n:03}-1"),
        );
    }
    let exact = scan(Reader::New, &format!("{t}/space"), uid);
    println!(
        "fixed bound: 10 000 links: {} ({} questions)",
        if exact.0.len() > 160 { format!("{} ... {}", &exact.0[..100], &exact.0[exact.0.len() - 60..]) } else { exact.0.clone() },
        exact.1
    );
    link(&format!("{t}/space/app/pero/z.yaml"), "../../../store/f000");
    let over = scan(Reader::New, &format!("{t}/space"), uid);
    println!("fixed bound: 10 001 links: {} ({} questions)", over.0, over.1);

    println!("fixed: {same} the same, {differ} differ");
    if let Err(error) = fs::remove_dir_all(&base) {
        println!("  could not remove {base}: {error}");
    }
}

fn reader_of(text: &str) -> Reader {
    match text {
        "control" => Reader::Control,
        "new" => Reader::New,
        "noend" => Reader::NoEnd,
        "fresh" => Reader::Fresh,
        other => panic!("no reader {other}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    let value = |name: &str| {
        args.iter()
            .position(|arg| arg == name)
            .and_then(|at| args.get(at + 1))
            .cloned()
    };
    let reader = reader_of(&value("--reader").unwrap_or_else(|| "new".to_owned()));
    match args.first().map(String::as_str) {
        Some("swap") => {
            let options = Options {
                reader,
                paced: flag("--paced"),
                absolute: flag("--absolute"),
                no_swap: flag("--no-swap"),
                spare_inside: flag("--spare-inside"),
                show: value("--show").map_or(6, |text| text.parse().expect("show")),
            };
            let calls: u64 = args[3].parse().expect("calls");
            swap(&args[1], &args[2], calls, &options);
        }
        Some("cost") => {
            let calls: u64 = args[2].parse().expect("calls");
            let sources: usize = value("--sources").map_or(1, |text| text.parse().expect("sources"));
            let files: usize = value("--files").map_or(100, |text| text.parse().expect("files"));
            cost(
                &args[1],
                calls,
                reader,
                sources,
                files,
                flag("--behind-link"),
                flag("--file-links"),
            );
        }
        Some("cost-lookup") => {
            let calls: u64 = args[2].parse().expect("calls");
            cost_lookup(&args[1], calls, reader, flag("--behind-link"));
        }
        Some("fixed") => fixed(&args[1]),
        Some("secrets") => {
            let calls: u64 = args[2].parse().expect("calls");
            secrets(&args[1], calls, flag("--fault"), flag("--paced"));
        }
        Some("listing") => {
            let calls: u64 = args[2].parse().expect("calls");
            let plain: usize = value("--plain").map_or(100, |text| text.parse().expect("plain"));
            listing(&args[1], calls, plain, flag("--spare-inside"));
        }
        _ => {
            println!(
                "usage: probe137 swap <layout> <place> <calls> [--reader control|new|noend|fresh] [--paced] [--absolute] [--no-swap]\n       probe137 cost <place> <calls> [--reader r] [--sources n] [--files n] [--behind-link] [--file-links]\n       probe137 cost-lookup <place> <calls> [--reader r] [--behind-link]\n       probe137 fixed <place>"
            );
            std::process::exit(2);
        }
    }
}
