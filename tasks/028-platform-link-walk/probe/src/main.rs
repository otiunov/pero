//! The probe of the design of 028-platform-link-walk. A program of its own: it holds the walk
//! of 136 and 137 as it is on main ("old"), and the walk of this design ("new"), which opens
//! a handle on every link, knows a link by its device and file number, and compares the held
//! link at the end of an attempt.
//!
//! probe sys <base>
//! probe fixed <base>
//! probe swap <base> <layout> <reader> <calls> <paced 0|1>
//! probe cost <base> <layout> <reader> <calls>

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

static QUESTIONS: AtomicU64 = AtomicU64::new(0);

fn q() {
    QUESTIONS.fetch_add(1, Ordering::Relaxed);
}

fn p(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

// ---------------------------------------------------------------- the system layer

#[cfg(target_os = "linux")]
fn link_flags() -> i32 {
    libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC
}

#[cfg(target_os = "macos")]
fn link_flags() -> i32 {
    libc::O_SYMLINK | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC
}

/// A handle on the entry itself; a link at the last part is not followed.
fn open_link(path: &[u8]) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(link_flags())
        .open(p(path))
}

#[cfg(target_os = "linux")]
fn text_of(link: &File) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; 4097];
    let n = unsafe {
        libc::readlinkat(
            link.as_raw_fd(),
            c"".as_ptr(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
        )
    };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    buffer.truncate(n as usize);
    Ok(buffer)
}

#[cfg(target_os = "macos")]
fn text_of(link: &File) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; 1025];
    let n = unsafe { libc::freadlink(link.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    buffer.truncate(n as usize);
    Ok(buffer)
}

/// The flags of the mount that the handle was opened through. Linux only.
#[cfg(target_os = "linux")]
fn mount_flags(link: &File) -> io::Result<u64> {
    // `fstatvfs` and not `fstatfs`: the crate libc 0.2.192 does not give the field `f_flags`
    // of `statfs` on every Linux target (not on aarch64 with glibc), and it gives `f_flag` of
    // `statvfs` on all of them. The C library passes the flags of the kernel through.
    let mut answer = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    let result = unsafe { libc::fstatvfs(link.as_raw_fd(), answer.as_mut_ptr()) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { answer.assume_init() }.f_flag as u64)
}

#[cfg(target_os = "macos")]
fn mount_flags(_link: &File) -> io::Result<u64> {
    Ok(0)
}

/// `ST_NOSYMFOLLOW` of include/linux/statfs.h.
const ST_NOSYMFOLLOW: u64 = 0x2000;

// ---------------------------------------------------------------- the walk

#[derive(Clone, PartialEq, Debug)]
enum Part {
    Name(Vec<u8>),
    Up,
    Mark,
}

fn parts(text: &[u8]) -> Vec<Part> {
    let mut parts: Vec<Part> = text
        .split(|b| *b == b'/')
        .filter(|part| !part.is_empty() && *part != b".")
        .map(|part| {
            if part == b".." {
                Part::Up
            } else {
                Part::Name(part.to_vec())
            }
        })
        .collect();
    let last = text.rsplit(|b| *b == b'/').next().unwrap_or_default();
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
    let cut = walked.iter().rposition(|b| *b == b'/').unwrap_or(0);
    walked.truncate(cut.max(1));
}

#[derive(Debug)]
enum Halt {
    Io(io::Error),
    OutOfDate,
    Full,
}

#[derive(Clone, Copy)]
struct Opts {
    /// The walk opens a handle on every link and knows it by device and file number.
    ids: bool,
    /// How many links are held open until the attempt ends.
    held: usize,
    /// A new link under a path that is not kept is compared with every held link of its
    /// folder.
    spelling: bool,
    /// When that comparison cannot tell, because the kept link is no longer under its name,
    /// the attempt is out of date. Without it the link counts as another entry.
    strict: bool,
}

const OLD: Opts = Opts {
    ids: false,
    held: 0,
    spelling: false,
    strict: false,
};

struct Rec {
    path: Vec<u8>,
    id: (u64, u64),
    text: Vec<u8>,
    handle: Option<File>,
    /// The walked path of the folder that holds the link, its last name, and the device and
    /// file number of that folder, which is asked when a second link is recorded.
    folder_path: Vec<u8>,
    name: Vec<u8>,
    folder: Option<(u64, u64)>,
}

struct Kept {
    by_path: BTreeMap<Vec<u8>, usize>,
    by_id: BTreeMap<(u64, u64), usize>,
    recs: Vec<Rec>,
    bound: usize,
    opts: Opts,
}

impl Kept {
    fn new(bound: usize, opts: Opts) -> Kept {
        Kept {
            by_path: BTreeMap::new(),
            by_id: BTreeMap::new(),
            recs: Vec::new(),
            bound,
            opts,
        }
    }
}

fn id_of(metadata: &fs::Metadata) -> (u64, u64) {
    (metadata.dev(), metadata.ino())
}

/// The record of the link at `entry`, whose text the system has just given as `first`.
/// `walked` is the folder that holds it and `name` its name there.
fn record(
    kept: &mut Kept,
    walked: &[u8],
    name: &[u8],
    entry: &[u8],
    first: Vec<u8>,
) -> Result<usize, Halt> {
    if !kept.opts.ids {
        if kept.recs.len() >= kept.bound {
            return Err(Halt::Full);
        }
        kept.recs.push(Rec {
            path: entry.to_vec(),
            id: (0, 0),
            text: first,
            handle: None,
            folder_path: walked.to_vec(),
            name: name.to_vec(),
            folder: None,
        });
        let index = kept.recs.len() - 1;
        kept.by_path.insert(entry.to_vec(), index);
        return Ok(index);
    }
    q();
    let handle = open_link(entry).map_err(Halt::Io)?;
    q();
    let about = handle.metadata().map_err(Halt::Io)?;
    if !about.file_type().is_symlink() {
        return Err(Halt::OutOfDate);
    }
    let id = id_of(&about);
    if let Some(index) = kept.by_id.get(&id).copied() {
        kept.by_path.insert(entry.to_vec(), index);
        return Ok(index);
    }
    let mut here = None;
    if kept.opts.spelling && !kept.recs.is_empty() {
        // Is this the entry of a link that is kept, under another walked path? An entry is
        // one name in one folder, so only a kept link of the same folder can be it.
        q();
        let folder = id_of(&fs::symlink_metadata(p(walked)).map_err(Halt::Io)?);
        here = Some(folder);
        for index in 0..kept.recs.len() {
            if kept.recs[index].handle.is_none() {
                continue;
            }
            if kept.recs[index].folder.is_none() {
                q();
                let about =
                    fs::symlink_metadata(p(&kept.recs[index].folder_path)).map_err(Halt::Io)?;
                kept.recs[index].folder = Some(id_of(&about));
            }
            if kept.recs[index].folder != Some(folder) {
                continue;
            }
            if kept.recs[index].name == name {
                // The same name in the same folder: the same entry, with another link by now.
                kept.by_path.insert(entry.to_vec(), index);
                return Ok(index);
            }
            if kept.opts.strict {
                q();
                match fs::symlink_metadata(p(&kept.recs[index].path)) {
                    Ok(now) if id_of(&now) == id => {
                        kept.by_path.insert(entry.to_vec(), index);
                        return Ok(index);
                    }
                    Ok(now) if id_of(&now) == kept.recs[index].id => {}
                    _ => {
                        // The kept link is no longer under its name. When the new link is
                        // still under its own, the two names are two entries: one entry
                        // would have had the new link, then another, then the new one again.
                        q();
                        match fs::symlink_metadata(p(entry)) {
                            Ok(now) if id_of(&now) == id => {}
                            _ => return Err(Halt::OutOfDate),
                        }
                    }
                }
            } else {
                q();
                if let Ok(now) = fs::symlink_metadata(p(&kept.recs[index].path)) {
                    if id_of(&now) == id {
                        kept.by_path.insert(entry.to_vec(), index);
                        return Ok(index);
                    }
                }
            }
        }
    }
    if kept.recs.len() >= kept.bound {
        return Err(Halt::Full);
    }
    q();
    let text = text_of(&handle).map_err(Halt::Io)?;
    if cfg!(target_os = "linux") {
        q();
        let flags = mount_flags(&handle).map_err(Halt::Io)?;
        if flags & ST_NOSYMFOLLOW != 0 {
            return Err(Halt::Io(io::Error::other("nosymfollow")));
        }
    }
    let hold = kept.recs.len() < kept.opts.held;
    let index = kept.recs.len();
    kept.recs.push(Rec {
        path: entry.to_vec(),
        id,
        text,
        handle: if hold { Some(handle) } else { None },
        folder_path: walked.to_vec(),
        name: name.to_vec(),
        folder: here,
    });
    if hold {
        kept.by_id.insert(id, index);
    }
    kept.by_path.insert(entry.to_vec(), index);
    Ok(index)
}

fn walk_from(
    kept: &mut Kept,
    start: Vec<u8>,
    start_links: usize,
    mut rest: VecDeque<Part>,
) -> Result<(Vec<u8>, usize), (Halt, usize)> {
    let mut walked = start;
    let mut links = start_links;
    while let Some(part) = rest.pop_front() {
        let name = match part {
            Part::Name(name) => name,
            Part::Up | Part::Mark => {
                if walked != b"/" {
                    q();
                    match fs::read_link(p(&with_name(&walked, b"."))) {
                        Err(error) if error.kind() != io::ErrorKind::InvalidInput => {
                            return Err((Halt::Io(error), links));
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
        let index = match kept.by_path.get(&entry).copied() {
            Some(index) => index,
            None => {
                q();
                match fs::read_link(p(&entry)) {
                    Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                        walked = entry;
                        continue;
                    }
                    Err(error) => return Err((Halt::Io(error), links)),
                    Ok(first) => record(
                        kept,
                        &walked,
                        &name,
                        &entry,
                        first.into_os_string().into_vec(),
                    )
                    .map_err(|halt| (halt, links))?,
                }
            }
        };
        let text = kept.recs[index].text.clone();
        if rest.iter().all(|part| *part == Part::Mark) {
            // The question of 136 X13 about the folder that holds a link at the last part.
            q();
            fs::symlink_metadata(p(&walked)).map_err(|error| (Halt::Io(error), links))?;
        }
        links += 1;
        if links > 40 {
            return Err((Halt::Io(io::Error::other("TOO_MANY")), links));
        }
        if text.is_empty() {
            return Err((Halt::Io(io::ErrorKind::NotFound.into()), links));
        }
        if text.first() == Some(&b'/') {
            walked = b"/".to_vec();
        }
        for part in parts(&text).into_iter().rev() {
            rest.push_front(part);
        }
    }
    Ok((walked, links))
}

// ---------------------------------------------------------------- the open of one file

enum Stop {
    Io(io::Error),
    NotAFile,
    OutOfDate,
}

fn open_once(path: &[u8], opts: Opts) -> (Result<String, Stop>, usize) {
    let mut kept = Kept::new(41, opts);
    let (walked, links) = match walk_from(&mut kept, b"/".to_vec(), 0, parts(path).into()) {
        Ok(found) => found,
        Err((Halt::Io(error), links)) => return (Err(Stop::Io(error)), links),
        Err((Halt::OutOfDate, links)) => return (Err(Stop::OutOfDate), links),
        Err((Halt::Full, links)) => return (Err(Stop::Io(io::Error::other("FULL"))), links),
    };
    q();
    let look = match fs::symlink_metadata(p(&walked)) {
        Ok(look) => look,
        Err(error) => return (Err(Stop::Io(error)), links),
    };
    if look.file_type().is_symlink() {
        return (Err(Stop::OutOfDate), links);
    }
    if !look.is_file() {
        return (Err(Stop::NotAFile), links);
    }
    q();
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_NOFOLLOW)
        .open(p(&walked));
    let mut file = match opened {
        Ok(file) => file,
        Err(error) => {
            if error.raw_os_error() == Some(libc::ELOOP) {
                return (Err(Stop::OutOfDate), links);
            }
            return (Err(Stop::Io(error)), links);
        }
    };
    match file.metadata() {
        Ok(about) if about.is_file() => {}
        Ok(_) => return (Err(Stop::NotAFile), links),
        Err(error) => return (Err(Stop::Io(error)), links),
    }
    let mut content = String::new();
    match file.read_to_string(&mut content) {
        Ok(_) => (Ok(content), links),
        Err(error) => (Err(Stop::Io(error)), links),
    }
}

/// The read of 136: one attempt, and a second one after "out of date" or after `NotFound`
/// behind a link.
fn open_file(path: &[u8], opts: Opts) -> String {
    let (first, links) = open_once(path, opts);
    let again = match &first {
        Err(Stop::OutOfDate) => true,
        Err(Stop::Io(error)) => error.kind() == io::ErrorKind::NotFound && links > 0,
        _ => false,
    };
    let last = if again { open_once(path, opts).0 } else { first };
    match last {
        Ok(content) => content,
        Err(Stop::Io(error)) => format!("ERR:{:?}:{}", error.kind(), error),
        Err(Stop::NotAFile) => "NOTAFILE".to_owned(),
        Err(Stop::OutOfDate) => "REFUSED".to_owned(),
    }
}

// ---------------------------------------------------------------- the attempt of a scan

struct Place {
    path: Vec<u8>,
    links: usize,
}

struct Attempt {
    kept: Kept,
}

impl Attempt {
    fn new(bound: usize, opts: Opts) -> Attempt {
        Attempt {
            kept: Kept::new(bound, opts),
        }
    }

    fn look(&mut self, walked: Vec<u8>, links: usize) -> Result<(Place, fs::Metadata), Halt> {
        q();
        let about = fs::symlink_metadata(p(&walked)).map_err(Halt::Io)?;
        if about.file_type().is_symlink() {
            return Err(Halt::OutOfDate);
        }
        Ok((
            Place {
                path: walked,
                links,
            },
            about,
        ))
    }

    fn path(&mut self, text: &[u8]) -> Result<(Place, fs::Metadata), Halt> {
        let (walked, links) = walk_from(&mut self.kept, b"/".to_vec(), 0, parts(text).into())
            .map_err(|(halt, _)| halt)?;
        self.look(walked, links)
    }

    fn entry(&mut self, place: &Place, name: &[u8]) -> Result<(Place, fs::Metadata), Halt> {
        let entry = with_name(&place.path, name);
        if !self.kept.by_path.contains_key(&entry) {
            q();
            let about = fs::symlink_metadata(p(&entry)).map_err(Halt::Io)?;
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
        let (walked, links) = walk_from(
            &mut self.kept,
            place.path.clone(),
            place.links,
            VecDeque::from([Part::Name(name.to_vec())]),
        )
        .map_err(|(halt, _)| halt)?;
        self.look(walked, links)
    }

    /// The end check. Old: every kept link still has its text. New: every kept link is
    /// still the link that was read, by device and file number; a link that is not held is
    /// asked for its text too.
    fn holds(&mut self) -> bool {
        let ids = self.kept.opts.ids;
        self.kept.recs.iter().all(|rec| {
            if !ids {
                q();
                return matches!(fs::read_link(p(&rec.path)), Ok(now) if now.as_os_str().as_bytes() == rec.text);
            }
            q();
            match fs::symlink_metadata(p(&rec.path)) {
                Ok(now) if id_of(&now) == rec.id => {
                    if rec.handle.is_some() {
                        return true;
                    }
                    q();
                    matches!(fs::read_link(p(&rec.path)), Ok(now) if now.as_os_str().as_bytes() == rec.text)
                }
                _ => false,
            }
        })
    }
}

/// One attempt of the small scan: the space folder, its `pero`, and the size of every entry
/// of that folder, by name.
fn scan_once(attempt: &mut Attempt, space: &[u8]) -> Result<String, Halt> {
    let (place, about) = attempt.path(space)?;
    if !about.is_dir() {
        return Ok("NOTAFOLDER".to_owned());
    }
    let (pero, about) = attempt.entry(&place, b"pero")?;
    if !about.is_dir() {
        return Ok("NOPERO".to_owned());
    }
    q();
    let listing = fs::read_dir(p(&pero.path)).map_err(Halt::Io)?;
    let mut names: Vec<Vec<u8>> = Vec::new();
    for entry in listing {
        names.push(entry.map_err(Halt::Io)?.file_name().into_vec());
    }
    names.sort();
    let mut found = Vec::with_capacity(names.len());
    for name in names {
        let shown = String::from_utf8_lossy(&name).into_owned();
        match attempt.entry(&pero, &name) {
            Ok((_, about)) if about.is_file() => found.push(format!("{shown}={}", about.len())),
            Ok(_) => found.push(format!("{shown}=!notafile")),
            Err(Halt::Io(error)) => found.push(format!("{shown}=!{:?}", error.kind())),
            Err(other) => return Err(other),
        }
    }
    Ok(found.join(","))
}

fn scan(space: &[u8], opts: Opts, bound: usize) -> String {
    for _ in 0..2 {
        let mut attempt = Attempt::new(bound, opts);
        let result = match scan_once(&mut attempt, space) {
            Ok(result) => result,
            Err(Halt::Io(error)) => format!("ERR:{:?}", error.kind()),
            Err(Halt::Full) => "FULL".to_owned(),
            Err(Halt::OutOfDate) => continue,
        };
        if attempt.holds() {
            return result;
        }
    }
    "REFUSED".to_owned()
}

// ---------------------------------------------------------------- layouts

fn put(path: &str, bytes: &[u8]) {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn link(path: &str, target: &str) {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    std::os::unix::fs::symlink(target, path).unwrap();
}

struct Layout {
    /// The path that the reader is called with.
    call: String,
    /// The moves of the swapper, in their order, again and again: the link and its new text.
    moves: Vec<(String, String)>,
    /// The answers that the path had a right to.
    allowed: Vec<String>,
}

fn ignores_case(base: &str) -> bool {
    put(&format!("{base}/casecheck"), b"x");
    fs::metadata(format!("{base}/CASECHECK")).is_ok()
}

/// The second path of the base folder, from the variable `PROBE_ALT`: the path of the same
/// folder through another mount. It must name the same folder, by device and file number,
/// and hold no symbolic link.
fn alt_base(base: &str) -> String {
    fs::create_dir_all(base).unwrap();
    let Ok(alt) = std::env::var("PROBE_ALT") else {
        eprintln!("did not run: PROBE_ALT is not set");
        std::process::exit(7);
    };
    let (one, two) = (fs::metadata(base).unwrap(), fs::metadata(&alt).unwrap());
    if id_of(&one) != id_of(&two) {
        eprintln!("did not run: {alt} is not the folder {base}");
        std::process::exit(7);
    }
    alt
}

fn layout(base: &str, name: &str) -> Layout {
    fs::create_dir_all(base).unwrap();
    let b = |rest: &str| format!("{base}/{rest}");
    match name {
        "above" => {
            put(&b("r1/f"), b"r1");
            put(&b("r2/f"), b"r2");
            put(&b("f"), b"decoy");
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/f"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["r1".into(), "r2".into()],
            }
        }
        "last" => {
            put(&b("x"), b"x");
            put(&b("y"), b"y");
            link(&b("p"), "x");
            Layout {
                call: b("p"),
                moves: vec![(b("p"), "y".into()), (b("p"), "x".into())],
                allowed: vec!["x".into(), "y".into()],
            }
        }
        "twice" | "twice-case" => {
            let second = if name == "twice" { "cur" } else { "CUR" };
            if name == "twice-case" && !ignores_case(base) {
                eprintln!("did not run: the volume of {base} tells case apart");
                std::process::exit(7);
            }
            for (tree, tag) in [("r1", "r1"), ("r2", "r2")] {
                put(&b(&format!("{tree}/a")), format!("{tag}a").as_bytes());
                put(&b(&format!("{tree}/b")), format!("{tag}b").as_bytes());
            }
            link(&b("r1/s"), &format!("../{second}/a"));
            link(&b("r2/s"), &format!("../{second}/b"));
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/s"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["r1a".into(), "r2b".into()],
            }
        }
        "twice-alt" => {
            // The second crossing goes through another path to the same folder, with no link
            // on it: a second mount of the file system, or the data volume of macOS.
            let alt = alt_base(base);
            for (tree, tag) in [("r1", "r1"), ("r2", "r2")] {
                put(&b(&format!("{tree}/a")), format!("{tag}a").as_bytes());
                put(&b(&format!("{tree}/b")), format!("{tag}b").as_bytes());
            }
            link(&b("r1/s"), &format!("{alt}/cur/a"));
            link(&b("r2/s"), &format!("{alt}/cur/b"));
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/s"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["r1a".into(), "r2b".into()],
            }
        }
        "scan-alt" => {
            let alt = alt_base(base);
            for (tree, size) in [("r1", 1), ("r2", 2)] {
                put(&b(&format!("{tree}/v")), &vec![b'#'; size]);
                link(&b(&format!("{tree}/space/pero/x.yaml")), &b("cur/v"));
                link(
                    &b(&format!("{tree}/space/pero/y.yaml")),
                    &format!("{alt}/cur/v"),
                );
            }
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/space"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["x.yaml=1,y.yaml=1".into(), "x.yaml=2,y.yaml=2".into()],
            }
        }
        "pair" => {
            // Two different links in one folder; the path crosses the one that is replaced
            // first and the other one after it.
            put(&b("shared/a"), b"sa");
            put(&b("shared/b"), b"sb");
            link(&b("r1/s"), "../other/a");
            link(&b("r2/s"), "../other/b");
            link(&b("other"), "shared");
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/s"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["sa".into(), "sb".into()],
            }
        }
        "scan-plain" => {
            for (tree, size) in [("r1", 1), ("r2", 2)] {
                put(&b(&format!("{tree}/space/pero/a.yaml")), &vec![b'#'; size]);
                put(&b(&format!("{tree}/space/pero/b.yaml")), &vec![b'#'; size]);
            }
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/space"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["a.yaml=1,b.yaml=1".into(), "a.yaml=2,b.yaml=2".into()],
            }
        }
        "scan-two" => {
            for (tree, size) in [("oa", 1), ("ob", 2)] {
                put(&b(&format!("{tree}/space/pero/m.yaml")), &vec![b'#'; size]);
                link(&b(&format!("{tree}/space/pero/w.yaml")), &b("inner/w"));
            }
            put(&b("ia/w"), b"#");
            put(&b("ib/w"), b"##");
            link(&b("outer"), "oa");
            link(&b("inner"), "ia");
            Layout {
                call: b("outer/space"),
                moves: vec![
                    (b("outer"), "ob".into()),
                    (b("inner"), "ib".into()),
                    (b("inner"), "ia".into()),
                    (b("outer"), "oa".into()),
                ],
                allowed: vec![
                    "m.yaml=1,w.yaml=1".into(),
                    "m.yaml=2,w.yaml=2".into(),
                    "m.yaml=2,w.yaml=1".into(),
                ],
            }
        }
        "scan-case" => {
            if !ignores_case(base) {
                eprintln!("did not run: the volume of {base} tells case apart");
                std::process::exit(7);
            }
            for (tree, size) in [("r1", 1), ("r2", 2)] {
                put(&b(&format!("{tree}/v")), &vec![b'#'; size]);
                link(&b(&format!("{tree}/space/pero/x.yaml")), &b("cur/v"));
                link(&b(&format!("{tree}/space/pero/y.yaml")), &b("CUR/v"));
            }
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/space"),
                moves: vec![(b("cur"), "r2".into()), (b("cur"), "r1".into())],
                allowed: vec!["x.yaml=1,y.yaml=1".into(), "x.yaml=2,y.yaml=2".into()],
            }
        }
        "scan-100" | "scan-100links" => {
            for i in 0..100 {
                if name == "scan-100" {
                    put(&b(&format!("r1/space/pero/w{i:03}.yaml")), b"#");
                } else {
                    put(&b(&format!("r1/files/sub/w{i:03}")), b"#");
                    link(
                        &b(&format!("r1/space/pero/w{i:03}.yaml")),
                        &format!("../../files/sub/w{i:03}"),
                    );
                }
            }
            link(&b("cur"), "r1");
            Layout {
                call: b("cur/space"),
                moves: vec![],
                allowed: vec![],
            }
        }
        other => panic!("no layout {other}"),
    }
}

fn reader(name: &str) -> Box<dyn Fn(&[u8]) -> String> {
    let new = Opts {
        ids: true,
        held: 40,
        spelling: true,
        strict: true,
    };
    let loose = Opts {
        strict: false,
        ..new
    };
    let no_spelling = Opts {
        spelling: false,
        ..new
    };
    let not_held = Opts {
        held: 0,
        ..no_spelling
    };
    match name {
        "sys-open" => Box::new(|path| match fs::read_to_string(p(path)) {
            Ok(content) => content,
            Err(error) => format!("ERR:{:?}:{}", error.kind(), error),
        }),
        "old-open" => Box::new(|path| open_file(path, OLD)),
        "id-open" => Box::new(move |path| open_file(path, no_spelling)),
        "new-open" => Box::new(move |path| open_file(path, new)),
        "loose-open" => Box::new(move |path| open_file(path, loose)),
        "old-scan" => Box::new(|path| scan(path, OLD, 10_000)),
        "number-scan" => Box::new(move |path| scan(path, not_held, 10_000)),
        "new-scan" => Box::new(move |path| scan(path, no_spelling, 10_000)),
        other => panic!("no reader {other}"),
    }
}

// ---------------------------------------------------------------- the runs

fn swap(base: &str, layout_name: &str, reader_name: &str, calls: u64, paced: bool) {
    let layout = layout(base, layout_name);
    let read = reader(reader_name);
    let stop = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicU64::new(0));
    let moved = Arc::new(AtomicU64::new(0));
    let swapper = {
        let (stop, done, moved) = (stop.clone(), done.clone(), moved.clone());
        let moves = layout.moves.clone();
        let spare = format!("{base}/.spare");
        std::thread::spawn(move || {
            let mut next = 0;
            while !stop.load(Ordering::Relaxed) {
                let (link_path, text) = &moves[next % moves.len()];
                next += 1;
                std::os::unix::fs::symlink(text, &spare).unwrap();
                fs::rename(&spare, link_path).unwrap();
                moved.fetch_add(1, Ordering::Relaxed);
                if paced {
                    let seen = done.load(Ordering::Relaxed);
                    while done.load(Ordering::Relaxed) < seen + 2 && !stop.load(Ordering::Relaxed)
                    {
                        std::thread::yield_now();
                    }
                }
            }
        })
    };
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let started = Instant::now();
    for _ in 0..calls {
        let answer = read(layout.call.as_bytes());
        *counts.entry(answer).or_default() += 1;
        done.fetch_add(1, Ordering::Relaxed);
    }
    let elapsed = started.elapsed();
    stop.store(true, Ordering::Relaxed);
    swapper.join().unwrap();
    let mut wrong = 0;
    let mut refused = 0;
    let mut line = String::new();
    for (answer, count) in &counts {
        let mark = if layout.allowed.contains(answer) {
            ""
        } else if answer == "REFUSED" {
            refused += count;
            ""
        } else {
            wrong += count;
            " <-- NOT ALLOWED"
        };
        line.push_str(&format!("\n    {count:>9}  {answer:?}{mark}"));
    }
    println!(
        "swap {layout_name} {reader_name} paced={} calls={calls} moves={} wrong={wrong} refused={refused} seconds={:.1}{line}",
        paced as u8,
        moved.load(Ordering::Relaxed),
        elapsed.as_secs_f64()
    );
}

fn cost(base: &str, layout_name: &str, reader_name: &str, calls: u64) {
    let layout = layout(base, layout_name);
    let read = reader(reader_name);
    let first = read(layout.call.as_bytes());
    QUESTIONS.store(0, Ordering::Relaxed);
    let started = Instant::now();
    for _ in 0..calls {
        std::hint::black_box(read(layout.call.as_bytes()));
    }
    let elapsed = started.elapsed();
    let shown: String = first.chars().take(60).collect();
    println!(
        "cost {layout_name} {reader_name} calls={calls} microseconds_per_call={:.2} questions_per_call={:.1} answer={shown:?}",
        elapsed.as_secs_f64() * 1e6 / calls as f64,
        QUESTIONS.load(Ordering::Relaxed) as f64 / calls as f64,
    );
}

fn replace(link_path: &str, spare: &str, text: &str) {
    std::os::unix::fs::symlink(text, spare).unwrap();
    fs::rename(spare, link_path).unwrap();
}

fn sys(base: &str) {
    fs::create_dir_all(base).unwrap();
    let l = format!("{base}/l");
    let spare = format!("{base}/.spare");
    put(&format!("{base}/x"), b"x");
    link(&l, "x");

    // The handle on a link: its kind, its text and the flags of its mount.
    let handle = open_link(l.as_bytes()).unwrap();
    let about = handle.metadata().unwrap();
    println!(
        "sys handle: is_symlink={} owner={} mode={:o} text={:?} mount_flags={:#x}",
        about.file_type().is_symlink(),
        about.uid(),
        about.mode(),
        String::from_utf8_lossy(&text_of(&handle).unwrap()),
        mount_flags(&handle).unwrap()
    );
    for other in ["/proc/self", "/sys/class/net/lo", "/etc/mtab", "/tmp", "/var"] {
        match open_link(other.as_bytes()) {
            Ok(handle) => {
                let about = handle.metadata().unwrap();
                if about.file_type().is_symlink() {
                    println!(
                        "sys handle {other}: text={:?} mount_flags={:#x}",
                        text_of(&handle).map(|t| String::from_utf8_lossy(&t).into_owned()),
                        mount_flags(&handle).unwrap_or(u64::MAX)
                    );
                } else {
                    println!("sys handle {other}: no link");
                }
            }
            Err(error) => println!("sys handle {other}: {error}"),
        }
    }

    // The text of a held link does not change when the name gets another link.
    replace(&l, &spare, "y");
    println!(
        "sys held link after the name got another link: held text={:?} text by path={:?} nlink={}",
        String::from_utf8_lossy(&text_of(&handle).unwrap()),
        fs::read_link(&l).unwrap(),
        handle.metadata().unwrap().nlink()
    );
    drop(handle);

    // File numbers: is the number of a link that was replaced given to a later link?
    for held in [false, true] {
        replace(&l, &spare, "x");
        let first = fs::symlink_metadata(&l).unwrap().ino();
        let keep = if held {
            Some(open_link(l.as_bytes()).unwrap())
        } else {
            None
        };
        let mut again = 0;
        let rounds = 20_000;
        for i in 0..rounds {
            replace(&l, &spare, if i % 2 == 0 { "y" } else { "x" });
            if fs::symlink_metadata(&l).unwrap().ino() == first {
                again += 1;
            }
        }
        println!(
            "sys file numbers: held={held} first={first} replaced={rounds} times, a later link had the first number {again} times"
        );
        drop(keep);
    }

    // macOS: a link that may not be read.
    if cfg!(target_os = "macos") {
        let closed = format!("{base}/closed");
        link(&closed, "x");
        let status = std::process::Command::new("chmod")
            .args(["-h", "000", &closed])
            .status()
            .unwrap();
        println!("sys closed link: chmod -h 000 {status}");
        println!(
            "sys closed link: lstat mode={:o}",
            fs::symlink_metadata(&closed).unwrap().mode()
        );
        println!(
            "sys closed link: read_link={:?}",
            fs::read_link(&closed).map_err(|e| e.kind())
        );
        println!(
            "sys closed link: open handle={:?}",
            open_link(closed.as_bytes()).map(|_| ()).map_err(|e| e.kind())
        );
        #[cfg(target_os = "macos")]
        {
            let event_only = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_SYMLINK | libc::O_EVTONLY | libc::O_CLOEXEC)
                .open(&closed);
            match event_only {
                Ok(handle) => println!(
                    "sys closed link: open O_EVTONLY ok, is_symlink={} text={:?}",
                    handle.metadata().unwrap().file_type().is_symlink(),
                    text_of(&handle).map_err(|e| e.kind())
                ),
                Err(error) => println!("sys closed link: open O_EVTONLY {:?}", error.kind()),
            }
        }
        println!(
            "sys closed link: the system follows it: {:?}",
            fs::read_to_string(&closed).map_err(|e| e.kind())
        );
        let _ = std::process::Command::new("chmod")
            .args(["-h", "755", &closed])
            .status();
    }

    // A link that another user made: the owner and the text from one handle.
    if let Ok(foreign) = std::env::var("PROBE_FOREIGN") {
        match open_link(foreign.as_bytes()) {
            Ok(handle) => {
                let about = handle.metadata().unwrap();
                println!(
                    "sys foreign link {foreign}: owner by the handle={} owner by the path={} text by the handle={:?} the user of the probe={}",
                    about.uid(),
                    fs::symlink_metadata(&foreign).unwrap().uid(),
                    text_of(&handle).map(|t| String::from_utf8_lossy(&t).into_owned()),
                    unsafe { libc::geteuid() }
                );
            }
            Err(error) => println!("sys foreign link {foreign}: {error}"),
        }
    }

    // A link that became a file between the first question and the handle.
    let turned = format!("{base}/turned");
    put(&turned, b"file");
    let handle = open_link(turned.as_bytes()).unwrap();
    println!(
        "sys handle on a file: is_symlink={} text={:?}",
        handle.metadata().unwrap().file_type().is_symlink(),
        text_of(&handle).map_err(|e| e.to_string())
    );
}

/// A folder on a mount with the option `nosymfollow`: what the system says, what the handle
/// says, and what the new read says.
fn nsf(base: &str) {
    fs::create_dir_all(base).unwrap();
    let l = format!("{base}/l");
    put(&format!("{base}/x"), b"x");
    link(&l, "x");
    println!(
        "nsf the system: {:?}",
        fs::read_to_string(&l).map_err(|e| e.to_string())
    );
    println!("nsf read_link: {:?}", fs::read_link(&l));
    let handle = open_link(l.as_bytes()).unwrap();
    println!(
        "nsf handle: mount_flags={:#x} nosymfollow={}",
        mount_flags(&handle).unwrap(),
        mount_flags(&handle).unwrap() & ST_NOSYMFOLLOW != 0
    );
    println!("nsf old read: {:?}", reader("old-open")(l.as_bytes()));
    println!("nsf new read: {:?}", reader("new-open")(l.as_bytes()));
}

fn fixed(base: &str) {
    fs::create_dir_all(base).unwrap();
    let b = |rest: &str| format!("{base}/{rest}");
    put(&b("d/f"), b"f");
    put(&b("d/sub/g"), b"g");
    link(&b("rel"), "d/f");
    link(&b("abs"), &b("d/f"));
    link(&b("dir"), "d");
    link(&b("up"), "d/sub/../f");
    link(&b("slash"), "d/");
    link(&b("nowhere"), "missing");
    link(&b("loop1"), "loop2");
    link(&b("loop2"), "loop1");
    link(&b("chain0"), "d/f");
    for i in 1..=41 {
        link(&b(&format!("chain{i}")), &format!("chain{}", i - 1));
    }
    link(&b("d/back"), "../dir/sub/g");
    link(&b("two"), "dir/back");
    let paths = [
        "d/f", "rel", "abs", "dir/f", "dir/sub/g", "up", "slash/f", "slash", "dir", "nowhere",
        "loop1", "chain32", "chain33", "chain39", "chain40", "chain41", "d/back", "two",
        "d/f/", "d/f/x", "dir/../d/f", "d//sub/./g", "missing/f", "rel/", "dir/",
    ];
    let system = reader("sys-open");
    let old = reader("old-open");
    let new = reader("new-open");
    let mut same = 0;
    for path in paths {
        let full = b(path);
        let (s, o, n) = (
            system(full.as_bytes()),
            old(full.as_bytes()),
            new(full.as_bytes()),
        );
        let kind = |answer: &str| -> String { answer.split(':').take(2).collect::<Vec<_>>().join(":") };
        if o == n {
            same += 1;
        }
        println!(
            "fixed {path:<12} system={:<28} old={:<28} new={:<28}{}",
            kind(&s),
            kind(&o),
            kind(&n),
            if o == n { "" } else { "  <-- old and new differ" }
        );
    }
    println!("fixed: old and new agree on {same} of {} paths", paths.len());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize| {
        let value = args.get(i).cloned().unwrap_or_default();
        if i == 2 && !value.starts_with('/') {
            // The walk takes absolute paths. The folder above the base is given without a
            // link in it; nothing resolves it here.
            let here = std::env::current_dir().unwrap();
            return format!("{}/{value}", here.display());
        }
        value
    };
    match arg(1).as_str() {
        "sys" => sys(&arg(2)),
        "fixed" => fixed(&arg(2)),
        "nsf" => nsf(&arg(2)),
        "swap" => swap(&arg(2), &arg(3), &arg(4), arg(5).parse().unwrap(), arg(6) == "1"),
        "cost" => cost(&arg(2), &arg(3), &arg(4), arg(5).parse().unwrap()),
        other => panic!("no command {other}"),
    }
}
