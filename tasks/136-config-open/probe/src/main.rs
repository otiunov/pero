//! The probe of the design of 136-config-open: the program whose output, in `../out/`, is
//! what section 2 of the specification of 136 measured. It is a record. It is no part of the
//! workspace, no check builds it, and it is not the code of the task: the developer writes
//! `crates/pero-config/src/links.rs` from the specification and not from this file, which
//! has `unwrap` in it and is checked by nothing.
//!
//! `probe136 <mode> <base> <calls> [flags]` makes a layout in a new folder below `<base>`,
//! starts a swapper thread and a reader, and prints one line of numbers.
//!
//! Layouts:
//! - `last`: the files `x` and `y`; the link `p` is given to `x` and to `y` in turn.
//! - `above`: the folders `r1` and `r2`, each with a file `f`; the link `cur` is given to
//!   `r1` and to `r2` in turn; the reader asks for `cur/f`.
//! - `gone`: as `above`, but every move makes a new folder, gives the link to it and then
//!   removes the folder that the link left.
//! - `hard`: the name `p` is the entry itself, by hard links: `x` and `y` in turn; with
//!   `--pipe` the file `x` and a named pipe; with `--link` the file `x` and a symbolic link
//!   to `y`.
//! - `twice` (design 2): the path crosses the replaced link two times. `r1/s` is a link with
//!   the text `../cur/a` and `r2/s` one with the text `../cur/b`; the link `cur` is given to
//!   `r1` and to `r2` in turn; the reader asks for `cur/s`. Right are `r1/a` and `r2/b`;
//!   `r1/b` and `r2/a` are files that the path named at no moment.
//! - `pipe`, `chain`, `fixed`: no swap; a writer on a named pipe, a chain of links, and
//!   fixed paths with the answer of the system beside that of the walk.
//! - `sticky <path> 0` (design 2): no layout is made; the path is asked as it is, by the
//!   system, by the walk of design 1 and by the walk.
//! - `unreadable` (design 2): a link whose mode is taken away with `chmod -h 000`.
//!
//! Readers (`--reader`): `open` (`open_regular` with `Follow`, as merged), `stat`
//! (`std::fs::metadata`), `list` (`std::fs::read_dir` of `cur`), `readlink`
//! (`std::fs::read_link` of the link), `raw` (an open with `std` and a look at what folder
//! came), `walk` (the remedy: links read in user space, then `open_regular` with `Refuse`),
//! `walk1` (the remedy without its second look), `compare` (open, then ask the path again
//! and compare the file). Design 2: `walk` keeps the text of every link for one attempt and
//! holds the rule for a link of another user in a sticky folder, for a link at the last
//! part of what is still to go, as Linux does; `walk-rule-all` holds that rule for every
//! link, which is what `walk` did up to the run 7 on Linux; `walk-d1` is the walk as
//! design 1 had it, without the two; `walk-look-other`, `walk-open-other` and
//! `walk-open-follow` are the remedy with one fault each, for the layout `hard --link`.
//! `--sticky` gives the folder that holds the link the mode 1777.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

use pero_platform::{EntryKind, LastLink, OpenError, OpenedFile, open_regular};

const MAX_LINKS: u32 = 40;

// ---------------------------------------------------------------------------------------
// The remedy, as the specification of 136 words it.
// ---------------------------------------------------------------------------------------

/// What one walk found: the path with no link in it, and how many links were read.
struct Walked {
    path: PathBuf,
    links: u32,
}

/// Why one attempt gave no file.
enum Refusal {
    /// A question or the open failed.
    Io(io::Error),
    /// The path names something that is not a regular file.
    NotRegular(EntryKind),
    /// More links than the bound.
    TooManyLinks,
    /// A symbolic link stood where the walk had found none.
    OutOfDate,
    /// A link of another user in a folder that every user may write and that has the sticky
    /// bit: the rule of `fs.protected_symlinks` of Linux.
    ForeignLink,
    /// A link whose text the user may not read, which only macOS has.
    UnreadableLink,
}

/// Which read is run: the remedy, or the remedy with one thing left out or done wrong.
#[derive(Clone, Copy)]
struct Shape {
    /// The text of a link is kept for the attempt and used again (design 2).
    keep: bool,
    /// The rule for a link of another user in a sticky folder (design 2).
    rule: bool,
    /// That rule for every link, and not only for one at the last part.
    rule_all: bool,
    /// The last part as the runs 8 to 10 had it: one folder mark at most behind the link.
    one_mark: bool,
    /// The look in front of the open.
    look: bool,
    /// The second attempt.
    second: bool,
    /// A fault: the look files a link under "not a file".
    look_other: bool,
    /// A fault: a link at the open is taken for "not a file".
    open_other: bool,
    /// A fault: the open of the walked path follows a link at its last part.
    open_follow: bool,
}

impl Shape {
    const REMEDY: Shape = Shape {
        keep: true,
        rule: true,
        rule_all: false,
        one_mark: false,
        look: true,
        second: true,
        look_other: false,
        open_other: false,
        open_follow: false,
    };
    const DESIGN_1: Shape = Shape { keep: false, rule: false, ..Shape::REMEDY };
    const RULE_ALL: Shape = Shape { rule_all: true, ..Shape::REMEDY };
    const ONE_MARK: Shape = Shape { one_mark: true, ..Shape::REMEDY };
}

fn path_of(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

/// Resolves every symbolic link of the absolute path `path` without asking the system to
/// follow one: every part is asked with `read_link`, which holds the link while it reads.
fn walk(path: &[u8], shape: Shape) -> Result<Walked, Refusal> {
    let mut pending: Vec<Vec<u8>> = parts(path);
    pending.reverse();
    let mut resolved: Vec<u8> = Vec::with_capacity(path.len() + 16);
    let mut links = 0u32;
    // The links that this walk read: the walked path of each, and its text.
    let mut kept: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    while let Some(part) = pending.pop() {
        if part == b"." || part == b".." {
            // What stands in front must be a folder that may be searched: the system says so.
            if !resolved.is_empty() {
                let mut asked = resolved.clone();
                asked.extend_from_slice(b"/.");
                match fs::read_link(path_of(&asked)) {
                    Err(error) if error.kind() != io::ErrorKind::InvalidInput => return Err(Refusal::Io(error)),
                    _ => {}
                }
                if part == b".." {
                    match resolved.iter().rposition(|byte| *byte == b'/') {
                        Some(at) => resolved.truncate(at),
                        None => resolved.clear(),
                    }
                }
            }
            continue;
        }
        let before = resolved.len();
        resolved.push(b'/');
        resolved.extend_from_slice(&part);
        // The last part of what is still to go, or only folder marks follow it: the one
        // place where Linux asks whose link it is. A path and a link text that both end
        // with `/` leave two marks, which the runs 8 to 10 did not take for the last part.
        let trailing = if shape.one_mark {
            pending.is_empty() || (pending.len() == 1 && pending[0] == b".")
        } else {
            pending.iter().all(|part| part.as_slice() == b".")
        };
        let remembered = kept.iter().find(|(link, _)| *link == resolved).map(|(_, text)| text.clone());
        let fresh = remembered.is_none();
        let text = match remembered {
            Some(text) => text,
            None => match fs::read_link(path_of(&resolved)) {
                Ok(text) => {
                    let text = text.into_os_string().as_bytes().to_vec();
                    if shape.keep {
                        kept.push((resolved.clone(), text.clone()));
                    }
                    text
                }
                // Not a link: the part stays.
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => continue,
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied && shape.rule => {
                    return match fs::symlink_metadata(path_of(&resolved)) {
                        Ok(about) if about.file_type().is_symlink() => Err(Refusal::UnreadableLink),
                        _ => Err(Refusal::Io(error)),
                    };
                }
                Err(error) => return Err(Refusal::Io(error)),
            },
        };
        // The rule for a link of another user: asked for a link at the last part, also when
        // its text was kept from an earlier part of the same walk.
        if shape.rule && (trailing || (shape.rule_all && fresh)) {
            let folder = if before == 0 { &b"/"[..] } else { &resolved[..before] };
            let folder = fs::symlink_metadata(path_of(folder)).map_err(Refusal::Io)?;
            if folder.mode() & 0o1002 == 0o1002 {
                let link = fs::symlink_metadata(path_of(&resolved)).map_err(Refusal::Io)?;
                if !link.file_type().is_symlink() {
                    return Err(Refusal::OutOfDate);
                }
                if link.uid() != pero_platform::current_uid() && link.uid() != folder.uid() {
                    return Err(Refusal::ForeignLink);
                }
            }
        }
        // A text that is used again counts like one that is read.
        links += 1;
        if links > MAX_LINKS {
            return Err(Refusal::TooManyLinks);
        }
        if text.is_empty() {
            return Err(Refusal::Io(io::Error::from(io::ErrorKind::NotFound)));
        }
        if text.first() == Some(&b'/') {
            resolved.clear();
        } else {
            resolved.truncate(before);
        }
        let mut more = parts(&text);
        more.reverse();
        pending.extend(more);
    }
    if resolved.is_empty() {
        resolved.push(b'/');
    }
    Ok(Walked {
        path: PathBuf::from(OsStr::from_bytes(&resolved)),
        links,
    })
}

/// The parts of a text: what stands between its `/`, without the empty parts and without
/// the parts `.`. A text that ends with `/` or with a part `.` asks for a folder: it keeps
/// one `.` as its last part.
fn parts(text: &[u8]) -> Vec<Vec<u8>> {
    let mut parts: Vec<Vec<u8>> = text
        .split(|byte| *byte == b'/')
        .filter(|part| !part.is_empty() && *part != b".")
        .map(<[u8]>::to_vec)
        .collect();
    if text.ends_with(b"/") || text.ends_with(b"/.") || text == b"." {
        parts.push(b".".to_vec());
    }
    parts
}

/// One attempt: the walk, the look at what the walked path names, and the open.
fn attempt(path: &[u8], shape: Shape) -> (Result<OpenedFile, Refusal>, u32) {
    let walked = match walk(path, shape) {
        Ok(walked) => walked,
        Err(refusal) => return (Err(refusal), 1),
    };
    if shape.look {
        match fs::symlink_metadata(&walked.path) {
            Err(error) => return (Err(Refusal::Io(error)), walked.links),
            Ok(named) => {
                let kind = named.file_type();
                if kind.is_symlink() {
                    let refusal = if shape.look_other { Refusal::NotRegular(EntryKind::Other) } else { Refusal::OutOfDate };
                    return (Err(refusal), walked.links);
                }
                if kind.is_dir() {
                    return (Err(Refusal::NotRegular(EntryKind::Folder)), walked.links);
                }
                if !kind.is_file() {
                    return (Err(Refusal::NotRegular(EntryKind::Other)), walked.links);
                }
            }
        }
    }
    let last = if shape.open_follow { LastLink::Follow } else { LastLink::Refuse };
    let opened = match open_regular(&walked.path, last) {
        Ok(opened) => Ok(opened),
        Err(OpenError::Io { source, .. }) => Err(Refusal::Io(source)),
        Err(OpenError::NotRegular { kind: EntryKind::Link, .. }) if !shape.open_other => Err(Refusal::OutOfDate),
        Err(OpenError::NotRegular { kind, .. }) => Err(Refusal::NotRegular(kind)),
    };
    (opened, walked.links)
}

/// How often a second attempt was made, by its reason.
#[derive(Default)]
struct Seconds {
    out_of_date: AtomicU64,
    not_found: AtomicU64,
}

impl Seconds {
    fn sum(&self) -> u64 {
        self.out_of_date.load(Ordering::Relaxed) + self.not_found.load(Ordering::Relaxed)
    }
}

/// The read of the specification: one attempt, and one more when the first met a link that
/// had come where none was, or found nothing after it had read a link.
fn read_through(path: &[u8], shape: Shape, seconds: &Seconds) -> Result<OpenedFile, Refusal> {
    let (first, links) = attempt(path, shape);
    let again = match &first {
        Err(Refusal::OutOfDate) => Some(&seconds.out_of_date),
        Err(Refusal::Io(error)) if links > 0 && error.kind() == io::ErrorKind::NotFound => Some(&seconds.not_found),
        _ => None,
    };
    match again {
        Some(counter) if shape.second => {
            counter.fetch_add(1, Ordering::Relaxed);
            attempt(path, shape).0
        }
        _ => first,
    }
}

// ---------------------------------------------------------------------------------------
// The layouts and the swapper.
// ---------------------------------------------------------------------------------------

fn file(path: &Path, byte: u8, size: usize, mode: u32) {
    fs::write(path, vec![byte; size]).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// What an opened file is, by its size and its bytes.
fn name_of(opened: OpenedFile) -> String {
    let (mode, size) = (opened.mode(), opened.size());
    let mut bytes = Vec::new();
    if let Err(error) = opened.into_file().take(128).read_to_end(&mut bytes) {
        return format!("read-error:{:?}", error.kind());
    }
    classify(mode, size, &bytes)
}

fn classify(mode: u32, size: u64, bytes: &[u8]) -> String {
    let same = bytes.first().is_some_and(|first| bytes.iter().all(|byte| byte == first));
    let named = match (bytes.first(), bytes.len(), mode) {
        (Some(b'a'), 10, 0o600) => "A",
        (Some(b'b'), 20, 0o640) => "B",
        (Some(b'd'), 30, 0o644) => "decoy-in-the-folder-of-the-link",
        (Some(b'e'), 31, 0o644) => "decoy-one-folder-up",
        (Some(b'g'), 32, 0o644) => "decoy-two-folders-up",
        (Some(b'n'), 12, 0o600) => "N",
        (Some(b'p'), 33, 0o644) => "THIRD-FILE-r1/b",
        (Some(b'q'), 34, 0o644) => "THIRD-FILE-r2/a",
        _ => "",
    };
    if !named.is_empty() && same && size as usize == bytes.len() {
        named.to_owned()
    } else {
        format!("MIX(mode {mode:o}, size {size}, {} bytes read, first {:?})", bytes.len(), bytes.first())
    }
}

fn refusal_name(refusal: &Refusal) -> String {
    match refusal {
        Refusal::Io(error) => format!("Io:{:?}", error.kind()),
        Refusal::NotRegular(kind) => format!("NotRegular:{kind:?}"),
        Refusal::TooManyLinks => "TooManyLinks".to_owned(),
        Refusal::OutOfDate => "OutOfDate-twice".to_owned(),
        Refusal::ForeignLink => "ForeignLink".to_owned(),
        Refusal::UnreadableLink => "UnreadableLink".to_owned(),
    }
}

fn open_error_name(error: &OpenError) -> String {
    match error {
        OpenError::Io { source, .. } => format!("Io:{:?}", source.kind()),
        OpenError::NotRegular { kind, .. } => format!("NotRegular:{kind:?}"),
    }
}

#[derive(Default)]
struct Tally {
    names: Vec<(String, u64)>,
}

impl Tally {
    fn add(&mut self, name: String) {
        match self.names.iter_mut().find(|(known, _)| *known == name) {
            Some((_, count)) => *count += 1,
            None => self.names.push((name, 1)),
        }
    }

    fn line(&self) -> String {
        let mut names: Vec<&(String, u64)> = self.names.iter().collect();
        names.sort_by(|left, right| right.1.cmp(&left.1));
        names.iter().map(|(name, count)| format!("{count} x {name}")).collect::<Vec<_>>().join("; ")
    }
}

struct Options {
    mode: String,
    base: PathBuf,
    calls: u64,
    reader: String,
    decoy: bool,
    /// The decoys are folders named `f`, not files: every walk of the system that goes
    /// astray then ends in a refusal, also the walk of a look that follows links.
    decoy_folder: bool,
    absolute: bool,
    long: bool,
    paced: bool,
    no_second: bool,
    no_swap: bool,
    /// On the Mac the probe removes nothing: its folder stays under the scratch folder.
    no_delete: bool,
    /// The layout hard: the name is given to a named pipe and to the file `x` in turn.
    pipe: bool,
    /// The layout hard: the name is given to a symbolic link to `y` and to the file `x` in turn.
    link: bool,
    /// The layout gone without a removal: the folder that the link left is moved away, and
    /// moved back when it is the turn of its name again.
    move_away: bool,
    /// The folder that holds the link gets the mode 1777.
    sticky: bool,
}

fn options() -> Options {
    let arguments: Vec<String> = std::env::args().collect();
    let flag = |name: &str| arguments.iter().any(|argument| argument == name);
    let value = |name: &str| {
        arguments.iter().position(|argument| argument == name).and_then(|at| arguments.get(at + 1)).cloned()
    };
    Options {
        mode: arguments[1].clone(),
        base: PathBuf::from(&arguments[2]),
        calls: arguments[3].parse().unwrap(),
        reader: value("--reader").unwrap_or_else(|| "open".to_owned()),
        decoy: flag("--decoy"),
        decoy_folder: flag("--decoy-folder"),
        absolute: flag("--absolute"),
        long: flag("--long"),
        paced: flag("--paced"),
        no_second: flag("--no-second"),
        no_swap: flag("--no-swap"),
        no_delete: flag("--no-delete"),
        move_away: flag("--move-away"),
        pipe: flag("--pipe"),
        link: flag("--link"),
        sticky: flag("--sticky"),
    }
}

fn main() {
    let options = options();
    assert!(
        !(options.no_delete && options.mode == "gone" && !options.move_away),
        "the layout gone removes folders, unless --move-away"
    );
    if options.mode == "pipe" {
        pipe_mode(&options);
        return;
    }
    if options.mode == "chain" {
        chain_mode(&options);
        return;
    }
    if options.mode == "fixed" {
        fixed_mode(&options);
        return;
    }
    if options.mode == "sticky" {
        sticky_mode(&options);
        return;
    }
    if options.mode == "unreadable" {
        unreadable_mode(&options);
        return;
    }
    // A folder of this run: three levels, so that decoys can lie one and two folders up.
    let top = options.base.join(format!("probe136-{}", std::process::id()));
    let middle = top.join(if options.long { "m".repeat(70) } else { "m".to_owned() });
    let t = middle.join("t");
    fs::create_dir_all(&t).unwrap();

    let moves = Arc::new(AtomicU64::new(0));
    let done_calls = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let seconds = Seconds::default();

    let (link, asked): (PathBuf, PathBuf) = match options.mode.as_str() {
        "last" => {
            file(&t.join("x"), b'a', 10, 0o600);
            file(&t.join("y"), b'b', 20, 0o640);
            (t.join("p"), t.join("p"))
        }
        "hard" => {
            // The name `p` is the entry itself, by a hard link: `x` and `y` in turn, or `x`
            // and the named pipe `q`.
            file(&t.join("x"), b'a', 10, 0o600);
            file(&t.join("y"), b'b', 20, 0o640);
            if options.pipe {
                make_pipe(&t.join("q"));
            }
            (t.join("p"), t.join("p"))
        }
        "above" | "gone" => {
            for (folder, byte, size, mode) in [("r1", b'a', 10, 0o600), ("r2", b'b', 20, 0o640)] {
                fs::create_dir(t.join(folder)).unwrap();
                file(&t.join(folder).join("f"), byte, size, mode);
            }
            if options.decoy_folder {
                fs::create_dir(t.join("f")).unwrap();
                fs::create_dir(middle.join("f")).unwrap();
                fs::create_dir(top.join("f")).unwrap();
            }
            if options.decoy {
                file(&t.join("f"), b'd', 30, 0o644);
                file(&middle.join("f"), b'e', 31, 0o644);
                file(&top.join("f"), b'g', 32, 0o644);
            }
            (t.join("cur"), t.join("cur").join("f"))
        }
        "twice" => {
            // The path `cur/s` crosses the link `cur` two times: `s` leads back through it.
            for folder in ["r1", "r2"] {
                fs::create_dir(t.join(folder)).unwrap();
            }
            file(&t.join("r1").join("a"), b'a', 10, 0o600);
            file(&t.join("r2").join("b"), b'b', 20, 0o640);
            file(&t.join("r1").join("b"), b'p', 33, 0o644);
            file(&t.join("r2").join("a"), b'q', 34, 0o644);
            for (folder, name) in [("r1", "a"), ("r2", "b")] {
                let text = if options.absolute { t.join("cur").join(name) } else { PathBuf::from("../cur").join(name) };
                symlink(&text, t.join(folder).join("s")).unwrap();
            }
            (t.join("cur"), t.join("cur").join("s"))
        }
        other => panic!("unknown mode {other}"),
    };
    let targets: [PathBuf; 2] = match (options.mode.as_str(), options.absolute) {
        ("last", _) => [t.join("y"), t.join("x")],
        ("hard", _) if options.link => [if options.absolute { t.join("y") } else { PathBuf::from("y") }, t.join("x")],
        ("hard", _) => [t.join(if options.pipe { "q" } else { "y" }), t.join("x")],
        (_, true) => [t.join("r2"), t.join("r1")],
        (_, false) => [PathBuf::from("r2"), PathBuf::from("r1")],
    };
    if options.sticky {
        fs::set_permissions(&t, fs::Permissions::from_mode(0o1777)).unwrap();
        assert_eq!(fs::symlink_metadata(&t).unwrap().mode() & 0o7777, 0o1777, "the mode of the folder");
    }
    let hard = options.mode == "hard";
    if hard {
        fs::hard_link(&targets[1], &link).unwrap();
    } else {
        symlink(&targets[1], &link).unwrap();
    }
    let text_length = targets[1].as_os_str().len();

    let swapper = {
        let (t, link, targets) = (t.clone(), link.clone(), targets.clone());
        let (moves, stop, done_calls) = (Arc::clone(&moves), Arc::clone(&stop), Arc::clone(&done_calls));
        let (gone, paced, absolute, no_swap) =
            (options.mode == "gone", options.paced, options.absolute, options.no_swap);
        let move_away = options.move_away;
        let link_turns = options.link;
        thread::spawn(move || {
            if no_swap {
                return;
            }
            let next = t.join("next");
            let mut turn = 0usize;
            let mut old: Option<PathBuf> = None;
            let mut seen_calls = 0u64;
            while !stop.load(Ordering::Relaxed) {
                if paced {
                    // The next move starts only after the reader has returned twice more.
                    while done_calls.load(Ordering::Relaxed) < seen_calls + 2 {
                        if stop.load(Ordering::Relaxed) {
                            return;
                        }
                        std::hint::spin_loop();
                    }
                }
                if gone && move_away {
                    // r1 and r2 in turn: the one whose turn it is comes back from the folder
                    // away, the link is given to it, and the other one is moved away.
                    let (to, from) = if turn % 2 == 0 { ("r2", "r1") } else { ("r1", "r2") };
                    let away = t.join("away");
                    if turn == 0 {
                        fs::create_dir(&away).unwrap();
                        fs::rename(t.join("r2"), away.join("r2")).unwrap();
                    }
                    fs::rename(away.join(to), t.join(to)).unwrap();
                    let text = if absolute { t.join(to) } else { PathBuf::from(to) };
                    symlink(&text, &next).unwrap();
                    fs::rename(&next, &link).unwrap();
                    fs::rename(t.join(from), away.join(from)).unwrap();
                    turn += 1;
                } else if gone {
                    let count = moves.load(Ordering::Relaxed);
                    let name = format!("n{count}");
                    let folder = t.join(&name);
                    fs::create_dir(&folder).unwrap();
                    file(&folder.join("f"), b'n', 12, 0o600);
                    let text = if absolute { folder.clone() } else { PathBuf::from(&name) };
                    symlink(&text, &next).unwrap();
                    fs::rename(&next, &link).unwrap();
                    if let Some(old) = old.replace(folder) {
                        fs::remove_file(old.join("f")).unwrap();
                        fs::remove_dir(&old).unwrap();
                    }
                } else if hard && link_turns && turn % 2 == 0 {
                    // The name becomes a symbolic link to `y`; at the next turn the file `x`.
                    symlink(&targets[0], &next).unwrap();
                    fs::rename(&next, &link).unwrap();
                    turn += 1;
                } else if hard {
                    fs::hard_link(&targets[turn % 2], &next).unwrap();
                    fs::rename(&next, &link).unwrap();
                    turn += 1;
                } else {
                    symlink(&targets[turn % 2], &next).unwrap();
                    fs::rename(&next, &link).unwrap();
                    turn += 1;
                }
                moves.fetch_add(1, Ordering::Relaxed);
                seen_calls = done_calls.load(Ordering::Relaxed);
            }
        })
    };

    let asked_bytes = asked.as_os_str().as_bytes().to_vec();
    let folder_numbers: Vec<(String, u64, u64)> = [("the folder of the link", t.clone()), ("/", PathBuf::from("/")), ("one folder up", middle.clone())]
        .into_iter()
        .map(|(name, path)| {
            let about = fs::metadata(&path).unwrap();
            (name.to_owned(), about.dev(), about.ino())
        })
        .collect();

    let mut tally = Tally::default();
    let mut compare_attempts_max = 0u64;
    let mut compare_rejects = 0u64;
    let started = Instant::now();
    for _ in 0..options.calls {
        let name = match options.reader.as_str() {
            "open" => match open_regular(&asked, LastLink::Follow) {
                Ok(opened) => name_of(opened),
                Err(error) => open_error_name(&error),
            },
            "stat" => match fs::metadata(&asked) {
                Ok(about) if about.is_file() => format!("file-of-{}-bytes", about.len()),
                Ok(about) if about.is_dir() => "a-folder".to_owned(),
                Ok(_) => "another-kind".to_owned(),
                Err(error) => format!("Io:{:?}", error.kind()),
            },
            "list" => match fs::read_dir(asked.parent().unwrap()) {
                Ok(entries) => {
                    let mut names: Vec<String> = entries
                        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()).unwrap_or_else(|error| format!("<{:?}>", error.kind())))
                        .collect();
                    names.sort();
                    // The folder of the link itself holds many names; only its kind matters.
                    if names.iter().any(|name| name == "cur" || name == "r1") {
                        "the-listing-of-the-folder-of-the-link".to_owned()
                    } else {
                        format!("listing[{}]", names.join(","))
                    }
                }
                Err(error) => format!("Io:{:?}", error.kind()),
            },
            "readlink" => match fs::read_link(&link) {
                Ok(text) if text == targets[0] || text == targets[1] => "a-whole-text".to_owned(),
                Ok(text) if options.mode == "gone" && text.as_os_str().len() >= 2 => "a-text".to_owned(),
                Ok(text) => format!("ANOTHER-TEXT({:?})", text),
                Err(error) => format!("Io:{:?}", error.kind()),
            },
            "raw" => match fs::File::open(&asked).and_then(|opened| opened.metadata()) {
                Ok(about) if about.is_file() => format!("file-of-{}-bytes", about.len()),
                Ok(about) if about.is_dir() => {
                    let which = folder_numbers
                        .iter()
                        .find(|(_, device, number)| *device == about.dev() && *number == about.ino())
                        .map_or("ANOTHER FOLDER", |(name, _, _)| name.as_str());
                    format!("a-folder-handle:{which}")
                }
                Ok(_) => "another-kind".to_owned(),
                Err(error) => format!("Io:{:?}", error.kind()),
            },
            "walk" | "walk1" | "walk-nolook" | "walk-d1" | "walk-rule-all" | "walk-look-other" | "walk-open-other" | "walk-open-follow" => {
                let base = match options.reader.as_str() {
                    "walk-d1" => Shape::DESIGN_1,
                    "walk-rule-all" => Shape::RULE_ALL,
                    _ => Shape::REMEDY,
                };
                let shape = Shape {
                    look: options.reader != "walk-nolook",
                    second: options.reader != "walk1" && !options.no_second,
                    look_other: options.reader == "walk-look-other",
                    open_other: options.reader == "walk-open-other",
                    open_follow: options.reader == "walk-open-follow",
                    ..base
                };
                match read_through(&asked_bytes, shape, &seconds) {
                    Ok(opened) => name_of(opened),
                    Err(refusal) => refusal_name(&refusal),
                }
            }
            "look-values" => {
                // The fault S2 of 135, code review 1, in a caller: the mode and the size are
                // those of the look, and the bytes those of the open.
                match walk(&asked_bytes, Shape::REMEDY) {
                    Err(refusal) => refusal_name(&refusal),
                    Ok(walked) => match fs::symlink_metadata(&walked.path) {
                        Err(error) => format!("Io:{:?}", error.kind()),
                        Ok(named) if !named.is_file() => "NotRegular:look".to_owned(),
                        Ok(named) => match open_regular(&walked.path, LastLink::Refuse) {
                            Err(error) => open_error_name(&error),
                            Ok(opened) => {
                                let mut bytes = Vec::new();
                                opened.into_file().take(128).read_to_end(&mut bytes).unwrap();
                                classify(named.permissions().mode() & 0o7777, named.len(), &bytes)
                            }
                        },
                    },
                }
            }
            "statfirst-walk" => {
                // The fault S1 of 135, code review 1, in a caller: a look by the system, with
                // links followed, that only refuses earlier; then the remedy unchanged.
                match fs::metadata(&asked) {
                    Err(error) => format!("LOOK:Io:{:?}", error.kind()),
                    Ok(about) if !about.is_file() => "LOOK:not-a-file".to_owned(),
                    Ok(_) => match read_through(&asked_bytes, Shape::REMEDY, &seconds) {
                        Ok(opened) => name_of(opened),
                        Err(refusal) => refusal_name(&refusal),
                    },
                }
            }
            "compare" => {
                // Open with links followed; then ask the path again and take the file only
                // when both name one file. At most 64 attempts.
                let mut attempts = 0u64;
                let mut answer = "GAVE-UP-AFTER-64".to_owned();
                while attempts < 64 {
                    attempts += 1;
                    match open_regular(&asked, LastLink::Follow) {
                        Ok(opened) => {
                            let (mode, size) = (opened.mode(), opened.size());
                            let handle = opened.into_file();
                            let of_handle = handle.metadata().unwrap();
                            match fs::metadata(&asked) {
                                Ok(of_path) if of_path.dev() == of_handle.dev() && of_path.ino() == of_handle.ino() => {
                                    let mut bytes = Vec::new();
                                    handle.take(128).read_to_end(&mut bytes).unwrap();
                                    answer = classify(mode, size, &bytes);
                                    break;
                                }
                                _ => compare_rejects += 1,
                            }
                        }
                        Err(error) => {
                            // A refusal is taken only when a second call gives the same.
                            let first = open_error_name(&error);
                            match open_regular(&asked, LastLink::Follow) {
                                Err(again) if open_error_name(&again) == first => {
                                    answer = first;
                                    break;
                                }
                                _ => compare_rejects += 1,
                            }
                        }
                    }
                }
                compare_attempts_max = compare_attempts_max.max(attempts);
                answer
            }
            other => panic!("unknown reader {other}"),
        };
        tally.add(name);
        done_calls.fetch_add(1, Ordering::Relaxed);
    }
    let took = started.elapsed();
    stop.store(true, Ordering::Relaxed);
    swapper.join().unwrap();

    let mount = mount_of(&t);
    println!(
        "mode={}{}{} reader={} decoy={}{} absolute={} paced={} second-look={} swap={} | link text of {} bytes | calls={} moves={} | {:.0} ns a call | second looks={} (out of date {}, not found {}) | compare: rejects={} most attempts={} | answers: {} | mount: {}",
        options.mode,
        if options.link { " (a file and a link in turn)" } else if options.pipe { " (a file and a pipe in turn)" } else { "" },
        if options.sticky { " (in a folder of the mode 1777)" } else { "" },
        options.reader,
        options.decoy,
        if options.decoy_folder { " (folders)" } else { "" },
        options.absolute,
        options.paced,
        !options.no_second,
        !options.no_swap,
        text_length,
        options.calls,
        moves.load(Ordering::Relaxed),
        took.as_nanos() as f64 / options.calls as f64,
        seconds.sum(),
        seconds.out_of_date.load(Ordering::Relaxed),
        seconds.not_found.load(Ordering::Relaxed),
        compare_rejects,
        compare_attempts_max,
        tally.line(),
        mount,
    );
    // The folder of this run is the probe's own; it is removed with it.
    if !options.no_delete {
        let _ = fs::remove_dir_all(&top);
    }
}

/// The file system type of the mount that holds `folder`, from `/proc/self/mountinfo`.
fn mount_of(folder: &Path) -> String {
    let Ok(text) = fs::read_to_string("/proc/self/mountinfo") else {
        return "not Linux".to_owned();
    };
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    let mut best: Option<(usize, String)> = None;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        let Some(dash) = fields.iter().position(|field| *field == "-") else { continue };
        let (Some(point), Some(kind)) = (fields.get(4), fields.get(dash + 1)) else { continue };
        if folder.starts_with(point) && best.as_ref().is_none_or(|(length, _)| point.len() >= *length) {
            best = Some((point.len(), format!("{point} {kind}")));
        }
    }
    best.map_or_else(|| "not found".to_owned(), |(_, found)| found)
}

// ---------------------------------------------------------------------------------------
// The writer on a named pipe: does a read open the pipe?
// ---------------------------------------------------------------------------------------

/// A thread that opens the pipe for writing, which waits until something opens it for
/// reading, and then says that it came through.
fn writer(pipe: PathBuf) -> (Arc<AtomicBool>, Arc<AtomicBool>, thread::JoinHandle<()>) {
    let entering = Arc::new(AtomicBool::new(false));
    let through = Arc::new(AtomicBool::new(false));
    let handle = {
        let (entering, through) = (Arc::clone(&entering), Arc::clone(&through));
        thread::spawn(move || {
            entering.store(true, Ordering::SeqCst);
            let opened = fs::OpenOptions::new().write(true).open(&pipe);
            assert!(opened.is_ok(), "the writer: {opened:?}");
            through.store(true, Ordering::SeqCst);
        })
    };
    (entering, through, handle)
}

/// The test's own open of the pipe, repeated until the writer is through. Returns the count.
fn release(pipe: &Path, through: &AtomicBool) -> u64 {
    let started = Instant::now();
    let mut opens = 0u64;
    while !through.load(Ordering::SeqCst) {
        assert!(started.elapsed().as_secs() < 60, "CONTROL FAILED: the writer was not let through in 60 s");
        opens += 1;
        match open_regular(pipe, LastLink::Follow) {
            Err(OpenError::NotRegular { kind: EntryKind::NamedPipe, .. }) => {}
            other => panic!("the control open gave {:?}", other.map(|_| "a file").map_err(|error| open_error_name(&error))),
        }
        thread::yield_now();
    }
    opens
}

fn make_pipe(path: &Path) {
    let status = std::process::Command::new("mkfifo").arg(path).status().unwrap();
    assert!(status.success(), "mkfifo");
}

fn pipe_mode(options: &Options) {
    let top = options.base.join(format!("probe136-{}", std::process::id()));
    let t = top.join("m").join("t");
    fs::create_dir_all(&t).unwrap();
    let seconds = Seconds::default();

    // Control 1: an open of a pipe does let a waiting writer through, here.
    let control = t.join("c1");
    make_pipe(&control);
    let (entering, through, first) = writer(control.clone());
    while !entering.load(Ordering::SeqCst) {
        std::hint::spin_loop();
    }
    let control_1 = release(&control, &through);
    first.join().unwrap();

    // The read under test, against a second pipe with a second writer.
    let pipe = t.join("q");
    make_pipe(&pipe);
    let (entering, through, second) = writer(pipe.clone());
    while !entering.load(Ordering::SeqCst) {
        std::hint::spin_loop();
    }
    let bytes = pipe.as_os_str().as_bytes().to_vec();
    let mut tally = Tally::default();
    let mut first_through: Option<u64> = None;
    let started = Instant::now();
    for call in 1..=options.calls {
        let name = match options.reader.as_str() {
            "open" => match open_regular(&pipe, LastLink::Follow) {
                Ok(opened) => name_of(opened),
                Err(error) => open_error_name(&error),
            },
            "walk" | "walk-nolook" => {
                let shape = Shape { look: options.reader != "walk-nolook", ..Shape::REMEDY };
                match read_through(&bytes, shape, &seconds) {
                    Ok(opened) => name_of(opened),
                    Err(refusal) => refusal_name(&refusal),
                }
            }
            "idle" => {
                for _ in 0..2000 {
                    std::hint::spin_loop();
                }
                "nothing-asked".to_owned()
            }
            other => panic!("unknown reader {other}"),
        };
        tally.add(name);
        if first_through.is_none() && through.load(Ordering::SeqCst) {
            first_through = Some(call);
        }
    }
    let took = started.elapsed();

    // Control 2: the second writer was waiting, and an open lets it through.
    let control_2 = if through.load(Ordering::SeqCst) { 0 } else { release(&pipe, &through) };
    second.join().unwrap();
    println!(
        "mode=pipe reader={} | calls={} in {} ms | control 1: the writer came through after {} opens of the test | the read let the writer through: {} | control 2: {} | answers: {} | mount: {}",
        options.reader,
        options.calls,
        took.as_millis(),
        control_1,
        first_through.map_or_else(|| "never".to_owned(), |call| format!("seen after call {call}")),
        if control_2 == 0 { "not needed".to_owned() } else { format!("the writer came through after {control_2} opens of the test") },
        tally.line(),
        mount_of(&t),
    );
    if !options.no_delete {
        let _ = fs::remove_dir_all(&top);
    }
}

// ---------------------------------------------------------------------------------------
// A chain of links: where does the system stop, and where the walk?
// ---------------------------------------------------------------------------------------

fn chain_mode(options: &Options) {
    let top = options.base.join(format!("probe136-{}", std::process::id()));
    let t = top.join("m").join("t");
    fs::create_dir_all(&t).unwrap();
    file(&t.join("file"), b'a', 10, 0o600);
    let count = options.calls;
    for number in 1..=count {
        let text = if number == count { "file".to_owned() } else { format!("l{}", number + 1) };
        symlink(&text, t.join(format!("l{number}"))).unwrap();
    }
    let asked = t.join("l1");
    let seconds = Seconds::default();
    let by_system = match open_regular(&asked, LastLink::Follow) {
        Ok(opened) => name_of(opened),
        Err(error) => open_error_name(&error),
    };
    let by_question = match fs::metadata(&asked) {
        Ok(about) => format!("file-of-{}-bytes", about.len()),
        Err(error) => format!("Io:{:?} (number {:?})", error.kind(), error.raw_os_error()),
    };
    let by_walk = match read_through(asked.as_os_str().as_bytes(), Shape::REMEDY, &seconds) {
        Ok(opened) => name_of(opened),
        Err(refusal) => refusal_name(&refusal),
    };
    println!(
        "mode=chain links={count} | open_regular with Follow: {by_system} | std::fs::metadata: {by_question} | the walk: {by_walk} | mount: {}",
        mount_of(&t)
    );
    if !options.no_delete {
        let _ = fs::remove_dir_all(&top);
    }
}

// ---------------------------------------------------------------------------------------
// Fixed layouts: the answer of the system for a path against the answer of the walk.
// ---------------------------------------------------------------------------------------

fn short(name: String) -> String {
    if name.starts_with("NotRegular:") { "NotRegular".to_owned() } else { name }
}

fn fixed_mode(options: &Options) {
    let top = options.base.join(format!("probe136-{}", std::process::id()));
    let t = top.join("m").join("t");
    fs::create_dir_all(t.join("d")).unwrap();
    fs::create_dir_all(t.join("noperm")).unwrap();
    file(&t.join("x"), b'a', 10, 0o600);
    file(&t.join("d").join("x2"), b'b', 20, 0o640);
    file(&t.join("noperm").join("x3"), b'd', 30, 0o644);
    file(&t.join("x000"), b'n', 12, 0o600);
    fs::set_permissions(t.join("x000"), fs::Permissions::from_mode(0o000)).unwrap();
    make_pipe(&t.join("pipe"));
    let abs = |name: &str| t.join(name).into_os_string().into_string().unwrap();
    for (name, text) in [
        ("l_rel", "x".to_owned()),
        ("l_abs", abs("x")),
        ("l_dir", "d".to_owned()),
        ("l_dir_abs", abs("d")),
        ("l_up", "d/../x".to_owned()),
        ("l_slash", "x/".to_owned()),
        ("l_dslash", "d/".to_owned()),
        ("l_ddot", "d/.".to_owned()),
        ("l_dot", ".".to_owned()),
        ("l_dotdot", "..".to_owned()),
        ("l_root", "/".to_owned()),
        ("dangling", "nothing".to_owned()),
        ("circle", "circle".to_owned()),
        ("l_null", "/dev/null".to_owned()),
        ("l_pipe", "pipe".to_owned()),
        ("l_two", "l_rel".to_owned()),
        ("l_noperm", "noperm/x3".to_owned()),
        ("l_closed", "noperm".to_owned()),
        ("l_closed_slash", "noperm/".to_owned()),
        ("l_through_file", "x/y".to_owned()),
        ("l_double", "d//x2".to_owned()),
    ] {
        symlink(&text, t.join(name)).unwrap();
    }
    symlink("../x", t.join("d").join("l_updir")).unwrap();
    symlink("..", t.join("d").join("l_parent")).unwrap();
    fs::set_permissions(t.join("noperm"), fs::Permissions::from_mode(0o000)).unwrap();
    let long = "n".repeat(300);
    let asked: Vec<String> = [
        "x", "x/", "x/.", "x/..", "d", "d/", "d/.", "d/..", "d/x2", "/x", "./x", "d/../x", "d/./x2",
        "x/../x", "missing", "missing/../x", "missing/", "l_rel", "l_rel/", "l_rel/.", "l_abs",
        "l_dir", "l_dir/", "l_dir/x2", "l_dir_abs/x2", "l_dir/../x", "l_dir/../d/x2", "l_up",
        "l_slash", "l_dslash", "l_dslash/x2", "l_ddot/x2", "l_dot/x", "l_dotdot/t/x",
        "l_root", "dangling", "dangling/x", "circle", "circle/x", "l_null", "l_pipe", "pipe",
        "l_two", "l_two/", "noperm/x3", "noperm/../x", "noperm", "l_noperm", "l_through_file",
        "l_double", "d/l_updir", "d/l_parent/x", "d/l_parent/d/x2", "x000", long.as_str(),
        "d/../../t/x", "d/../../../../../../../../../../../../..",
        "noperm/", "noperm/.", "l_closed", "l_closed/", "l_closed_slash",
    ]
    .iter()
    .map(|name| if *name == "/x" { format!("{}//x", t.display()) } else { format!("{}/{}", t.display(), name) })
    .collect();
    let seconds = Seconds::default();
    let mut different = 0u32;
    let mut lines = Vec::new();
    for path in asked.iter().map(String::as_str).chain(["/", "/.", "/..", "//", "/dev/null"]) {
        let by_system = short(match open_regular(Path::new(path), LastLink::Follow) {
            Ok(opened) => name_of(opened),
            Err(error) => open_error_name(&error),
        });
        let by_walk = short(match read_through(path.as_bytes(), Shape::REMEDY, &seconds) {
            Ok(opened) => name_of(opened),
            Err(refusal) => refusal_name(&refusal),
        });
        let shown = path.strip_prefix(&format!("{}/", t.display())).map_or_else(|| path.to_owned(), |rest| format!("t/{}", if rest.len() > 40 { "<300 x n>" } else { rest }));
        let mark = if by_system == by_walk { "same" } else { different += 1; "DIFFERENT" };
        lines.push(format!("{shown:<28} | system: {by_system:<22} | walk: {by_walk:<22} | {mark}"));
    }
    // The modes go back, so that the folder of the run can be removed by whoever removes it.
    fs::set_permissions(t.join("noperm"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(t.join("x000"), fs::Permissions::from_mode(0o600)).unwrap();
    println!("mode=fixed | {} paths, {different} with another answer | mount: {}", lines.len(), mount_of(&t));
    for line in lines {
        println!("  {line}");
    }
    if !options.no_delete {
        let _ = fs::remove_dir_all(&top);
    }
}

// ---------------------------------------------------------------------------------------
// Design 2: a link of another user in a sticky folder, and a link that may not be read.
// ---------------------------------------------------------------------------------------

fn answer(path: &Path, shape: Shape) -> String {
    match read_through(path.as_os_str().as_bytes(), shape, &Seconds::default()) {
        Ok(opened) => name_of(opened),
        Err(refusal) => refusal_name(&refusal),
    }
}

fn by_system(path: &Path) -> String {
    match open_regular(path, LastLink::Follow) {
        Ok(opened) => name_of(opened),
        Err(error) => open_error_name(&error),
    }
}

/// Asks one path that somebody else laid out: the system, the walk of design 1, the walk.
fn sticky_mode(options: &Options) {
    let asked = &options.base;
    let me = pero_platform::current_uid();
    let about = |path: &Path| match fs::symlink_metadata(path) {
        Ok(about) => format!("mode {:o}, owner {}", about.mode() & 0o7777, about.uid()),
        Err(error) => format!("{:?}", error.kind()),
    };
    println!(
        "mode=sticky path={} | the user {me} | the system: {} | the walk of design 1: {} | the walk with the rule for every link: {} | the walk with one folder mark at most: {} | the walk: {} | mount: {}",
        asked.display(),
        by_system(asked),
        answer(asked, Shape::DESIGN_1),
        answer(asked, Shape::RULE_ALL),
        answer(asked, Shape::ONE_MARK),
        answer(asked, Shape::REMEDY),
        mount_of(asked.parent().unwrap()),
    );
    let mut folder = asked.clone();
    while folder.pop() {
        if folder.as_os_str() == "/" {
            break;
        }
        println!("  {} : {}", folder.display(), about(&folder));
    }
    println!("  {} : {}", asked.display(), about(asked));
}

/// A link whose permissions are taken away: macOS keeps a mode for a link, Linux does not.
fn unreadable_mode(options: &Options) {
    let top = options.base.join(format!("probe136-{}", std::process::id()));
    let t = top.join("m").join("t");
    fs::create_dir_all(t.join("r1")).unwrap();
    file(&t.join("r1").join("f"), b'a', 10, 0o600);
    symlink("r1", t.join("cur")).unwrap();
    symlink("r1/f", t.join("last")).unwrap();
    let mode = |name: &str| fs::symlink_metadata(t.join(name)).map(|about| about.mode() & 0o7777).unwrap();
    let before = (mode("cur"), mode("last"));
    let mut commands = Vec::new();
    for name in ["cur", "last"] {
        let status = std::process::Command::new("chmod").arg("-h").arg("000").arg(t.join(name)).output();
        commands.push(match status {
            Ok(output) => format!("exit {:?}, {}", output.status.code(), String::from_utf8_lossy(&output.stderr).trim()),
            Err(error) => format!("{:?}", error.kind()),
        });
    }
    println!(
        "mode=unreadable | the user {} | the modes of the two links before {:o} and {:o}, after `chmod -h 000` {:o} and {:o} | the command: {} | mount: {}",
        pero_platform::current_uid(),
        before.0,
        before.1,
        mode("cur"),
        mode("last"),
        commands.join("; "),
        mount_of(&t),
    );
    for (what, path) in [("the link above the file", t.join("cur").join("f")), ("the link at the last part", t.join("last"))] {
        println!(
            "  {what} | std::fs::read_link of the link: {} | the system: {} | the walk of design 1: {} | the walk: {}",
            match fs::read_link(if what.contains("above") { t.join("cur") } else { t.join("last") }) {
                Ok(_) => "a text".to_owned(),
                Err(error) => format!("Io:{:?}", error.kind()),
            },
            by_system(&path),
            answer(&path, Shape::DESIGN_1),
            answer(&path, Shape::REMEDY),
        );
    }
    // The modes go back, so that the folder of the run can be removed by whoever removes it.
    for name in ["cur", "last"] {
        let _ = std::process::Command::new("chmod").arg("-h").arg("755").arg(t.join(name)).output();
    }
    if !options.no_delete {
        let _ = fs::remove_dir_all(&top);
    }
}
