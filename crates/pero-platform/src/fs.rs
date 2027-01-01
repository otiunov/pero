//! Writing a file through a temporary file and a rename.

use std::ffi::OsString;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Writes `bytes` to `path` so that a reader sees the old content or the new one, never a part,
/// also when the writing process dies in the middle. Nothing is flushed to disk: after a crash
/// of the whole machine a file that was written shortly before can be damaged or missing.
///
/// The bytes go to a temporary file in the same folder, named `.` + the file name + `.tmp`,
/// which is then renamed to `path`. When the calling process dies at any moment of the call,
/// `path` is as it was before or holds the whole new content, and all that can be left behind
/// is the temporary file, which the next call for the same `path` overwrites. The function
/// never asks the system to write its buffers out, neither for the file nor for the folder,
/// so nothing is promised after a power failure or a failure of the kernel.
///
/// A file has one writer: two calls for the same `path` at the same time are not supported.
/// No folder is created and no lock is taken. The rename replaces the entry `path` itself, so
/// a symbolic link there is replaced and its target is not changed, and the new file has the
/// permissions of a newly created file.
///
/// A path that asks for a folder names no file: one that ends in `/`, or whose last part is
/// `.` or `..`. It is refused with [`AtomicWriteError::NoFileName`] before anything is created,
/// and the system is not asked, so the rename is never given such a path and the answer does
/// not rest on what a system makes of a `/` behind a symbolic link.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), AtomicWriteError> {
    let file_name = match path.file_name() {
        Some(file_name) if !crate::open::asks_for_a_folder(path) => file_name,
        _ => {
            return Err(AtomicWriteError::NoFileName {
                path: path.to_path_buf(),
            });
        }
    };
    let mut temp_name = OsString::with_capacity(file_name.len() + 5);
    temp_name.push(".");
    temp_name.push(file_name);
    temp_name.push(".tmp");
    // A path that is only a file name has an empty parent: the temporary file is then in the
    // current folder, next to the file.
    let temp = match path.parent() {
        Some(folder) => folder.join(temp_name),
        None => PathBuf::from(temp_name),
    };

    // What could not be opened is left alone: nothing is removed after this error.
    let mut file = match File::create(&temp) {
        Ok(file) => file,
        Err(source) => return Err(AtomicWriteError::Create { temp, source }),
    };
    if let Err(source) = file.write_all(bytes) {
        drop(file);
        remove_temporary(&temp);
        return Err(AtomicWriteError::Write { temp, source });
    }
    drop(file);

    if let Err(source) = std::fs::rename(&temp, path) {
        remove_temporary(&temp);
        return Err(AtomicWriteError::Rename {
            temp,
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

/// Removes the temporary file after a failed write. If the removal fails too, the first error
/// is the one the caller gets, so this failure is dropped.
fn remove_temporary(temp: &Path) {
    let _ = std::fs::remove_file(temp);
}

/// Why a file could not be written.
#[derive(Debug, thiserror::Error)]
pub enum AtomicWriteError {
    /// The path names no file: it has no file name, as `/`, `..` and the empty path, or it asks
    /// for a folder, as `a/` and `a/.` do.
    #[error("cannot write to {}: the path has no file name", path.display())]
    NoFileName {
        /// The path that was given.
        path: PathBuf,
    },
    /// The temporary file could not be created.
    #[error("cannot create the temporary file {}", temp.display())]
    Create {
        /// The path of the temporary file.
        temp: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The bytes could not be written to the temporary file.
    #[error("cannot write the temporary file {}", temp.display())]
    Write {
        /// The path of the temporary file.
        temp: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The temporary file could not be renamed to the path.
    #[error("cannot rename {} to {}", temp.display(), path.display())]
    Rename {
        /// The path of the temporary file.
        temp: PathBuf,
        /// The path that was given.
        path: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::os::unix::ffi::OsStrExt;

    use super::*;

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_file_holds_the_bytes_and_no_temporary_file_is_left() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"");
        write_atomic(&path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(names(dir.path()), ["state.json"]);
    }

    #[test]
    fn a_failed_rename_removes_the_temporary_file_and_keeps_what_was_there() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("folder");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("inside"), "kept").unwrap();
        match write_atomic(&path, b"x") {
            Err(AtomicWriteError::Rename {
                temp, path: failed, ..
            }) => {
                assert_eq!(temp, dir.path().join(".folder.tmp"));
                assert_eq!(failed, path);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(names(dir.path()), ["folder"]);
        assert_eq!(fs::read(path.join("inside")).unwrap(), b"kept");
    }

    #[test]
    fn a_temporary_name_that_cannot_be_opened_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".blocked.tmp")).unwrap();
        match write_atomic(&dir.path().join("blocked"), b"x") {
            Err(AtomicWriteError::Create { temp, .. }) => {
                assert_eq!(temp, dir.path().join(".blocked.tmp"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(names(dir.path()), [".blocked.tmp"]);
    }

    #[test]
    fn a_path_without_a_file_name_is_refused() {
        for path in ["/", "..", "", "a/.."] {
            match write_atomic(Path::new(path), b"x") {
                Err(AtomicWriteError::NoFileName { path: failed }) => {
                    assert_eq!(failed, Path::new(path));
                }
                other => panic!("{path:?}: {other:?}"),
            }
        }
    }

    /// `t/<rest>`: the path of the folder, a `/` and `rest`, joined as bytes, so that a `/`
    /// or a `.` at the end is kept.
    fn below(t: &Path, rest: &str) -> PathBuf {
        let mut bytes = t.as_os_str().as_bytes().to_vec();
        bytes.push(b'/');
        bytes.extend_from_slice(rest.as_bytes());
        PathBuf::from(OsStr::from_bytes(&bytes))
    }

    // Case 12 of 037 (N2, N3, N4; P1): a path that asks for a folder is refused before
    // anything is created, also behind a link, and a name with dots is written as any other.
    #[test]
    fn case_12_a_path_that_asks_for_a_folder_is_refused_before_anything_is_created() {
        let dir = tempfile::tempdir().unwrap();
        let away = tempfile::tempdir().unwrap();
        let t = dir.path();
        fs::write(below(t, "f"), b"old").unwrap();
        fs::write(below(away.path(), "real"), b"behind").unwrap();
        std::os::unix::fs::symlink(below(away.path(), "real"), below(t, "lf")).unwrap();
        fs::create_dir(below(t, "d")).unwrap();
        std::os::unix::fs::symlink(below(t, "d"), below(t, "ld")).unwrap();

        // (a)
        for base in ["f", "lf", "d", "ld", "new"] {
            for tail in ["/", "//", "/.", "/./", "/.."] {
                let given = below(t, &format!("{base}{tail}"));
                match write_atomic(&given, b"new") {
                    Err(AtomicWriteError::NoFileName { path }) => {
                        // `==` of two paths does not see a `/` or a `.` at the end.
                        assert_eq!(
                            path.as_os_str().as_bytes(),
                            given.as_os_str().as_bytes(),
                            "the path in the answer for {given:?}"
                        );
                    }
                    other => panic!("{given:?}: {other:?}"),
                }
            }
        }
        assert_eq!(names(t), ["d", "f", "ld", "lf"]);
        assert_eq!(names(away.path()), ["real"]);
        assert!(names(&below(t, "d")).is_empty());
        assert_eq!(fs::read(below(t, "f")).unwrap(), b"old");
        assert_eq!(fs::read(below(away.path(), "real")).unwrap(), b"behind");
        assert!(
            fs::symlink_metadata(below(t, "lf"))
                .unwrap()
                .file_type()
                .is_symlink()
        );

        // (b)
        for name in ["...", "a.", ".b", "..c", "d.."] {
            let given = below(t, &format!("d/{name}"));
            match write_atomic(&given, b"x") {
                Ok(()) => assert_eq!(fs::read(&given).unwrap(), b"x", "{given:?}"),
                other => panic!("{given:?}: {other:?}"),
            }
        }
        assert_eq!(names(&below(t, "d")), ["...", "..c", ".b", "a.", "d.."]);
    }
}
