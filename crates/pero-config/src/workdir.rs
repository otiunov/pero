//! The lookup of the folder that a working directory names (task 134-config-sources).
//!
//! The lookup asks the file system one kind of question only, what a path names, with links
//! followed (`std::fs::metadata`): once for every root that is reached, and once more for
//! the folder that is found.

use std::fs;
use std::io;

use crate::error::one_line;

/// Why a working directory names no folder.
///
/// A working directory is written into a message as a quoted text; a path is written
/// without quotes, with every control character replaced by U+FFFD. The fields hold the
/// texts as they are. In the last four variants `workdir` is the working directory exactly
/// as the caller gave it, and absent when the caller gave none.
#[derive(Debug, thiserror::Error)]
pub enum WorkdirError {
    /// The working directory is the empty text.
    #[error("the working directory is empty: leave it out to run in the apps root itself")]
    Empty,
    /// The working directory holds a control character.
    #[error("the working directory {workdir:?} holds a control character")]
    ControlCharacter {
        /// The working directory as it was given.
        workdir: String,
    },
    /// The working directory starts with `/`.
    #[error(
        "the working directory {workdir:?} is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./"
    )]
    Absolute {
        /// The working directory as it was given.
        workdir: String,
    },
    /// One of the parts between the `/` characters of the working directory is `..`.
    #[error("the working directory {workdir:?} holds the path component \"..\"")]
    ParentComponent {
        /// The working directory as it was given.
        workdir: String,
    },
    /// The working directory is `.` or starts with `./`, and the workflow has no source
    /// root.
    #[error(
        "the working directory {workdir:?} is relative to the source of the workflow, and the workflow has no source root"
    )]
    NoSourceRoot {
        /// The working directory as it was given.
        workdir: String,
    },
    /// A root of the lookup does not start with `/`.
    #[error("the root {root:?} is not an absolute path")]
    RootNotAbsolute {
        /// The first such root, in the order of the lookup.
        root: String,
    },
    /// Nothing is at the place of the working directory in any root, or there is no root.
    #[error("{}", not_found(.workdir, .candidates))]
    NotFound {
        /// The working directory, when the caller gave one.
        workdir: Option<String>,
        /// The paths that were asked about, in their order.
        candidates: Vec<String>,
    },
    /// Something that is not a folder is at the place of the working directory.
    #[error("{} leads to {}, which is not a folder", subject(.workdir), one_line(.path))]
    NotAFolder {
        /// The working directory, when the caller gave one.
        workdir: Option<String>,
        /// The path that was asked about.
        path: String,
    },
    /// The question about the place of the working directory failed in another way than
    /// "nothing is there".
    #[error("cannot look at {}, where {} leads", one_line(.path), subject(.workdir))]
    Read {
        /// The working directory, when the caller gave one.
        workdir: Option<String>,
        /// The path that was asked about.
        path: String,
        /// The error of the system.
        #[source]
        source: io::Error,
    },
    /// The folder is there, and the user of the process may not enter it.
    #[error(
        "cannot enter the folder {}, where {} leads",
        one_line(.path),
        subject(.workdir)
    )]
    CannotEnter {
        /// The working directory, when the caller gave one.
        workdir: Option<String>,
        /// The path of the folder.
        path: String,
        /// The error of the system.
        #[source]
        source: io::Error,
    },
}

/// What a message calls the working directory of a command.
fn subject(workdir: &Option<String>) -> String {
    match workdir {
        Some(workdir) => format!("the working directory {workdir:?}"),
        None => "the working directory of a command that names none".to_owned(),
    }
}

/// The message of [`WorkdirError::NotFound`].
fn not_found(workdir: &Option<String>, candidates: &[String]) -> String {
    let subject = subject(workdir);
    if candidates.is_empty() {
        return format!("{subject} is not found: there is no apps root to look in");
    }
    let candidates: Vec<String> = candidates.iter().map(|path| one_line(path)).collect();
    format!(
        "{subject} is not found: nothing is at {}",
        candidates.join(", ")
    )
}

/// Finds the folder that a working directory names.
///
/// `workdir` is the working directory of a step, a hook or a notification, absent when the
/// command names none; `apps_roots` are the apps roots of the space in their search order;
/// `source_root` is the source root of the workflow, absent when it has none.
///
/// A working directory that is `.` or starts with `./` is relative to the source root.
/// Every other one, and an absent one, is relative to the apps root: the roots are asked in
/// their order, and the first in which something is at the path decides. Only "nothing is
/// there" moves the search to the next root. The empty text, a control character, an
/// absolute path and a `..` component are refused before the file system is asked.
///
/// The answer is a text: the root without the `/` characters at its end, a `/` and the
/// working directory without its empty parts and its `.` parts. It names a folder that the
/// user of the process may enter; links are followed by the system and not resolved in the
/// text. The lookup lists, opens and writes nothing.
pub fn resolve_workdir(
    workdir: Option<&str>,
    apps_roots: &[String],
    source_root: Option<&str>,
) -> Result<String, WorkdirError> {
    if let Some(workdir) = workdir {
        check_text(workdir)?;
    }
    let from_source = workdir.is_some_and(|workdir| workdir == "." || workdir.starts_with("./"));
    let own_root;
    let roots: &[String] = if from_source {
        match source_root {
            Some(root) => {
                own_root = [root.to_owned()];
                &own_root
            }
            None => {
                return Err(WorkdirError::NoSourceRoot {
                    workdir: workdir.unwrap_or_default().to_owned(),
                });
            }
        }
    } else {
        apps_roots
    };
    if let Some(root) = roots.iter().find(|root| !root.starts_with('/')) {
        return Err(WorkdirError::RootNotAbsolute { root: root.clone() });
    }

    let rest = rest_of(workdir.unwrap_or_default());
    let given = || workdir.map(str::to_owned);
    let mut candidates = Vec::with_capacity(roots.len());
    for root in roots {
        let path = candidate(root, &rest);
        match fs::metadata(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => candidates.push(path),
            Err(source) => {
                return Err(WorkdirError::Read {
                    workdir: given(),
                    path,
                    source,
                });
            }
            Ok(about) if !about.is_dir() => {
                return Err(WorkdirError::NotAFolder {
                    workdir: given(),
                    path,
                });
            }
            Ok(_) => {
                // The system answers for the entry `.` of a folder only when the user may
                // search the folder.
                return match fs::metadata(format!("{path}/.")) {
                    Ok(_) => Ok(path),
                    Err(source) => Err(WorkdirError::CannotEnter {
                        workdir: given(),
                        path,
                        source,
                    }),
                };
            }
        }
    }
    Err(WorkdirError::NotFound {
        workdir: given(),
        candidates,
    })
}

/// The rules for the text of a working directory, in their order.
fn check_text(workdir: &str) -> Result<(), WorkdirError> {
    if workdir.is_empty() {
        return Err(WorkdirError::Empty);
    }
    if workdir.chars().any(char::is_control) {
        return Err(WorkdirError::ControlCharacter {
            workdir: workdir.to_owned(),
        });
    }
    if workdir.starts_with('/') {
        return Err(WorkdirError::Absolute {
            workdir: workdir.to_owned(),
        });
    }
    if workdir.split('/').any(|part| part == "..") {
        return Err(WorkdirError::ParentComponent {
            workdir: workdir.to_owned(),
        });
    }
    Ok(())
}

/// The rest of a working directory: its parts between the `/` characters, without the
/// empty parts and the parts that are `.`, joined by `/`.
fn rest_of(workdir: &str) -> String {
    workdir
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// The candidate of a root: the root without the `/` characters at its end, then, when the
/// rest is not empty, a `/` and the rest. For a root of nothing but `/` it is `/` and the
/// rest.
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

#[cfg(test)]
mod tests {
    use super::*;

    // Case 62, the part of the lookup.
    #[test]
    fn the_candidates_of_roots_that_are_nothing_but_slashes() {
        assert_eq!(candidate("/", "a"), "/a");
        assert_eq!(candidate("//", "a"), "/a");
        assert_eq!(candidate("/", ""), "/");
        assert_eq!(candidate("//", ""), "/");
        assert_eq!(candidate("/apps//", "a/b"), "/apps/a/b");
        assert_eq!(candidate("/apps/", ""), "/apps");
    }

    #[test]
    fn the_rest_has_no_empty_parts_and_no_dots() {
        for workdir in ["./app/", ".//app", "./app/.", "app"] {
            assert_eq!(rest_of(workdir), "app", "{workdir:?}");
        }
        for workdir in [".", "./", "", "././/."] {
            assert_eq!(rest_of(workdir), "", "{workdir:?}");
        }
        assert_eq!(rest_of(".config/a..b/..."), ".config/a..b/...");
    }

    #[test]
    fn the_rules_for_the_text_come_in_their_order() {
        assert!(matches!(check_text(""), Err(WorkdirError::Empty)));
        assert!(matches!(
            check_text("/a\n/.."),
            Err(WorkdirError::ControlCharacter { .. })
        ));
        assert!(matches!(
            check_text("/a/.."),
            Err(WorkdirError::Absolute { .. })
        ));
        assert!(matches!(
            check_text("a/../b"),
            Err(WorkdirError::ParentComponent { .. })
        ));
        for name in ["a..b", "...", "..a", "~", "$HOME", "*", ".", "./"] {
            assert!(check_text(name).is_ok(), "{name:?}");
        }
    }

    #[test]
    fn the_roots_are_checked_before_any_question() {
        let roots = ["/nothing-of-pero-here".to_owned(), "apps".to_owned()];
        match resolve_workdir(Some("a"), &roots, None) {
            Err(WorkdirError::RootNotAbsolute { root }) => assert_eq!(root, "apps"),
            other => panic!("{other:?}"),
        }
        // The roots that the lookup does not use are not looked at.
        match resolve_workdir(Some("./a"), &roots, None) {
            Err(WorkdirError::NoSourceRoot { workdir }) => assert_eq!(workdir, "./a"),
            other => panic!("{other:?}"),
        }
        match resolve_workdir(Some("."), &[], Some("src")) {
            Err(WorkdirError::RootNotAbsolute { root }) => assert_eq!(root, "src"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_message_of_not_found() {
        let error = WorkdirError::NotFound {
            workdir: None,
            candidates: vec!["/a\nb".to_owned(), "/c".to_owned()],
        };
        assert_eq!(
            error.to_string(),
            "the working directory of a command that names none is not found: nothing is at \
             /a\u{fffd}b, /c"
        );
        let error = WorkdirError::NotFound {
            workdir: Some("x".to_owned()),
            candidates: vec![],
        };
        assert_eq!(
            error.to_string(),
            "the working directory \"x\" is not found: there is no apps root to look in"
        );
    }
}
