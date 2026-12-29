//! Case 14: the source text of the crate (specification, G5, Y2, Y8, W2, R5). The crate still
//! calls `kill` at one place, names nothing else that signals, and the three files that hold
//! only code of this task hold what a mutation run may change as files. The test only reads
//! files.

use std::fs;
use std::path::{Path, PathBuf};

use crate::support::workspace_root;

/// The one call that signals, as the source writes it.
const KILL: &str = "libc::kill";

/// Names that no file of the crate holds, in comments and tests included.
const NEVER: [&str; 6] = [
    "killpg",
    "tgkill",
    "pthread_kill",
    "libc::raise",
    "SIGSTOP",
    "SIGCONT",
];

fn source_root() -> PathBuf {
    workspace_root()
        .join("crates")
        .join("pero-platform")
        .join("src")
}

fn read_text(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("case 14: cannot read {}: {error}", path.display()),
    }
}

/// Every `.rs` file under `folder`, at any depth.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("case 14: cannot list {}: {error}", folder.display()),
    };
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(error) => panic!("case 14: cannot list {}: {error}", folder.display()),
        };
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The path of a file below the source root, for a message.
fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Case 14: the count of `libc::kill`, the names that never occur, and the three new files.
#[test]
fn case_14_the_source_of_the_crate_names_one_call_that_signals() {
    let root = source_root();
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "case 14: no .rs file under {}",
        root.display()
    );

    // `libc::kill` occurs exactly once in all files together, and that is in `src/sys/mod.rs`.
    let mut calls: Vec<(String, usize)> = Vec::new();
    let mut forbidden: Vec<String> = Vec::new();
    for file in &files {
        let text = read_text(file);
        let count = text.matches(KILL).count();
        if count > 0 {
            calls.push((shown(file, &root), count));
        }
        for name in NEVER {
            if text.contains(name) {
                forbidden.push(format!("{} holds {name}", shown(file, &root)));
            }
        }
    }
    let the_one_place = Path::new("sys").join("mod.rs").display().to_string();
    assert_eq!(
        calls,
        vec![(the_one_place, 1)],
        "case 14: the text {KILL} must occur exactly once in the crate, in src/sys/mod.rs"
    );
    assert!(
        forbidden.is_empty(),
        "case 14: the source names something that signals: {forbidden:#?}"
    );

    // `src/group.rs` exists and holds neither `unsafe_code` nor `target_os`.
    let group = root.join("group.rs");
    assert!(group.is_file(), "case 14: {} is missing", group.display());
    let text = read_text(&group);
    for name in ["unsafe_code", "target_os"] {
        assert!(
            !text.contains(name),
            "case 14: src/group.rs holds the text {name}"
        );
    }

    // The two files of the readings exist and hold neither `unsafe_code` nor `libc::kill`:
    // with `src/group.rs` they are the files that Y8 lets a mutation run change as files.
    for name in ["group_proc.rs", "group_list.rs"] {
        let file = root.join("sys").join(name);
        assert!(file.is_file(), "case 14: {} is missing", file.display());
        let text = read_text(&file);
        for forbidden in ["unsafe_code", KILL] {
            assert!(
                !text.contains(forbidden),
                "case 14: src/sys/{name} holds the text {forbidden}"
            );
        }
    }
}
