//! Case 26: the source text of the crate (specification, R1, R2, W2). The open is written
//! without `unsafe`, without a choice by system and without a number of a flag: `src/open.rs`
//! names none of the three texts, the three constants are named in `src/sys/mod.rs`, and no
//! file outside `src/sys/` names `libc`. The test only reads files.
//!
//! This file names the texts it searches for, because it has to say what is searched for; the
//! rule of W2 is about `crates/pero-platform/src` only.

use std::fs;
use std::path::{Path, PathBuf};

/// The texts that `src/open.rs` does not contain, in a comment either.
const NOT_IN_OPEN: [&str; 3] = ["unsafe", "target_os", "libc::"];

/// The text that no file outside `src/sys/` contains.
const ONLY_IN_SYS: &str = "libc::";

/// The three constants, as `src/sys/mod.rs` names them.
const FLAGS: [&str; 3] = ["libc::O_NONBLOCK", "libc::O_NOCTTY", "libc::O_NOFOLLOW"];

/// `crates/pero-platform/src`, two folders up from the acceptance crate.
fn source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("crates")
        .join("pero-platform")
        .join("src")
}

fn read_text(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("case 26: cannot read {}: {error}", path.display()),
    }
}

/// Every `.rs` file under `folder`, at any depth.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("case 26: cannot list {}: {error}", folder.display()),
    };
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(error) => panic!("case 26: cannot list {}: {error}", folder.display()),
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

/// Case 26: what the source text of the crate holds and does not hold.
#[test]
fn case_26_the_source_of_the_open_has_no_unsafe_no_choice_by_system_and_no_flag_number() {
    let root = source_root();
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "case 26: no .rs file under {}",
        root.display()
    );

    // `src/open.rs` is there and contains none of the three texts.
    let open = root.join("open.rs");
    assert!(open.is_file(), "case 26: {} is missing", open.display());
    let text = read_text(&open);
    for forbidden in NOT_IN_OPEN {
        assert!(
            !text.contains(forbidden),
            "case 26: src/open.rs holds the text {forbidden}"
        );
    }

    // No file outside `src/sys/` contains `libc::`.
    let sys = root.join("sys");
    let outside: Vec<String> = files
        .iter()
        .filter(|file| !file.starts_with(&sys))
        .filter(|file| read_text(file).contains(ONLY_IN_SYS))
        .map(|file| shown(file, &root))
        .collect();
    assert!(
        outside.is_empty(),
        "case 26: files outside src/sys/ hold the text {ONLY_IN_SYS}: {outside:#?}"
    );

    // `src/sys/mod.rs` names the three constants.
    let sys_mod = sys.join("mod.rs");
    assert!(
        sys_mod.is_file(),
        "case 26: {} is missing",
        sys_mod.display()
    );
    let text = read_text(&sys_mod);
    for flag in FLAGS {
        assert!(
            text.contains(flag),
            "case 26: src/sys/mod.rs does not hold the text {flag}"
        );
    }

    // `src/lib.rs` contains the line `mod open;`.
    let lib = root.join("lib.rs");
    assert!(lib.is_file(), "case 26: {} is missing", lib.display());
    let text = read_text(&lib);
    assert!(
        text.lines().any(|line| line.trim() == "mod open;"),
        "case 26: src/lib.rs does not hold the line `mod open;`"
    );
}
