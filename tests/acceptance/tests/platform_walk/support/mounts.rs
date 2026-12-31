//! The mounts that the process sees on Linux, read from `/proc/self/mountinfo` as text, and
//! “a second path of a folder” of the conventions (case 24).
//!
//! Three things read the text: case 14, for the options of the mount that the folder of
//! `PERO_TEST_NOSYMFOLLOW` lies on; case 24, for a second mount of the file system of the
//! temporary folder; and the support of the swap cases, for one line of its output. Nothing
//! here mounts anything, and nothing here is asked on macOS but the one fixed path of the data
//! volume.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use pero_platform::Platform;

use super::no_link_on;

/// The text of Linux with the mounts that this process sees (proc(5), `mountinfo`).
pub const MOUNTS: &str = "/proc/self/mountinfo";

/// The path under which macOS shows its data volume a second time.
const DATA_VOLUME: &str = "/System/Volumes/Data";

/// One line of `mountinfo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    /// The device number, the third field.
    pub device: String,
    /// The root of the mount within its file system, the fourth field.
    pub root: String,
    /// The mount point, the fifth field.
    pub point: String,
    /// The options of the mount, the sixth field.
    pub options: String,
    /// The file system type, the first field behind the `-`.
    pub kind: String,
    /// The source of the mount, the second field behind the `-`.
    pub source: String,
}

impl Mount {
    /// Whether the options of the mount have this word.
    pub fn has_option(&self, word: &str) -> bool {
        self.options.split(',').any(|option| option == word)
    }

    /// What `path` has behind the mount point, when it is the mount point or lies below it:
    /// the empty text, or a text that starts with `/`.
    fn behind<'a>(&self, path: &'a str) -> Option<&'a str> {
        if self.point == "/" {
            return Some(if path == "/" { "" } else { path });
        }
        path.strip_prefix(self.point.as_str())
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// The lines of a text of `mountinfo`. A line: two ids, the device, the root, the mount point,
/// the options, optional fields up to a `-`, the type, the source, the options of the file
/// system. A line that has not these fields is left out. A mount point with a space or a
/// backslash in its name, which the text writes as a number, is kept as it is written and so
/// matches no path of a test.
pub fn parse(text: &str) -> Vec<Mount> {
    let mut mounts = Vec::new();
    for line in text.lines() {
        let mut fields = line.split(' ');
        let (Some(device), Some(root), Some(point), Some(options)) =
            (fields.nth(2), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let mut rest = fields.skip_while(|field| *field != "-").skip(1);
        let (Some(kind), Some(source)) = (rest.next(), rest.next()) else {
            continue;
        };
        mounts.push(Mount {
            device: device.to_owned(),
            root: root.to_owned(),
            point: point.to_owned(),
            options: options.to_owned(),
            kind: kind.to_owned(),
            source: source.to_owned(),
        });
    }
    mounts
}

/// The mounts of this process, read once.
pub fn read() -> io::Result<Vec<Mount>> {
    fs::read_to_string(MOUNTS).map(|text| parse(&text))
}

/// The mount that holds `path`: of the lines whose mount point is the path or a folder above
/// it, the one with the longest mount point, and of several such the last, which lies over
/// the others.
pub fn mount_of<'a>(mounts: &'a [Mount], path: &str) -> Option<&'a Mount> {
    let mut found: Option<&Mount> = None;
    for mount in mounts {
        let longest = found.map_or(0, |mount| mount.point.len());
        if mount.behind(path).is_some() && mount.point.len() >= longest {
            found = Some(mount);
        }
    }
    found
}

/// The candidates for a second path of the folder `c`, in their order.
///
/// On macOS: the text `/System/Volumes/Data` followed by `c`. On Linux, with the line of
/// `mountinfo` whose mount point `m` is the longest one that `c` lies below: for every other
/// line with the same device number and the same root, the mount point of that line followed
/// by what `c` has behind `m`. A text of `mountinfo` that cannot be read gives no candidate.
fn candidates(c: &str) -> Vec<String> {
    match Platform::current() {
        Platform::Macos => vec![format!("{DATA_VOLUME}{c}")],
        Platform::Linux => {
            let Ok(mounts) = read() else {
                return Vec::new();
            };
            candidates_among(&mounts, c)
        }
    }
}

/// The candidates of Linux, from the lines of `mountinfo`.
fn candidates_among(mounts: &[Mount], c: &str) -> Vec<String> {
    let Some(own) = mount_of(mounts, c) else {
        return Vec::new();
    };
    let Some(behind) = own.behind(c) else {
        return Vec::new();
    };
    mounts
        .iter()
        .filter(|other| {
            // Every other line: a line that gives `c` itself again is no second path, and
            // `second_path` leaves it out by its text.
            !std::ptr::eq(*other, own) && other.device == own.device && other.root == own.root
        })
        .map(|other| {
            if other.point == "/" {
                if behind.is_empty() {
                    "/".to_owned()
                } else {
                    behind.to_owned()
                }
            } else {
                format!("{}{behind}", other.point)
            }
        })
        .collect()
}

/// “A second path of a folder” of the conventions: the first candidate that differs from `c`
/// as a text, for which `std::fs::symlink_metadata` gives no symbolic link, nor for any path
/// above it, and to which `std::fs::metadata` gives the device and the file number of `c`.
pub fn second_path(c: &str) -> Option<String> {
    let own = match fs::metadata(c) {
        Ok(about) => (about.dev(), about.ino()),
        Err(error) => panic!("cannot ask about the temporary folder {c:?}: {error}"),
    };
    candidates(c).into_iter().find(|candidate| {
        candidate != c
            && no_link_on(Path::new(candidate))
            && fs::metadata(candidate).is_ok_and(|about| (about.dev(), about.ino()) == own)
    })
}
