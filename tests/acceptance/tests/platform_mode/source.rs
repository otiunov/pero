//! Cases 22 and 25: the source text of the crate (specification, W2 and C1). The public
//! function and its error are written without `unsafe`, without a choice by system and
//! without a call of `libc`, in `src/mode.rs`; and the third limit in the documentation
//! comment of `open_regular` holds its new text. The tests only read files.
//!
//! This file names the texts it searches for, because it has to say what is searched for; the
//! rules of W2 and C1 are about `crates/pero-platform/src` only.

use std::fs;
use std::path::{Path, PathBuf};

/// The texts that `src/mode.rs` does not contain, in a comment either.
const NOT_IN_MODE: [&str; 3] = ["unsafe", "target_os", "libc::"];

/// The first ten lines of the new text of the third limit of `open_regular` (specification,
/// section 8), each without the white space at its start and its end. The last three lines of
/// that text are not compared here: task 028 will change them.
const THIRD_LIMIT: [&str; 10] = [
    "/// - On Linux, a symbolic link on the path that is replaced by another during the call can",
    "///   lead the system astray for that one call. Seen, on ext4: when the last part of the path",
    "///   is such a link and is followed, the call can be `NotRegular` with [`EntryKind::Folder`]",
    "///   although the path names no folder before or after; nothing is handed out then. And when",
    "///   such a link stands for a folder above the last part, the system can look the rest of",
    "///   the path up from the folder that holds the link or from `/`, and the call is then an",
    "///   `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name",
    "///   there. Read from the sources of Linux and not seen: a link that is removed does the",
    "///   same. The function cannot tell: it reports the file that the system opened. A path",
    "///   without a symbolic link meets none of this, and neither does replacing the file itself",
];

/// The two texts of the old third limit that the file does not contain any more.
const OLD_TEXTS: [&str; 2] = ["Not seen, and", "replacing or removing no link on its path"];

/// `crates/pero-platform/src`, two folders up from the acceptance crate.
fn source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("crates")
        .join("pero-platform")
        .join("src")
}

fn read_text(case: u32, path: &Path) -> String {
    assert!(
        path.is_file(),
        "case {case}: {} is missing or is no file",
        path.display()
    );
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("case {case}: cannot read {}: {error}", path.display()),
    }
}

/// Case 22: `src/mode.rs` is a file and contains none of the three texts, and `src/lib.rs`
/// has the line `mod mode;`.
#[test]
fn case_22_the_source_of_the_function_has_no_unsafe_no_choice_by_system_and_no_libc() {
    let root = source_root();

    let text = read_text(22, &root.join("mode.rs"));
    for forbidden in NOT_IN_MODE {
        assert!(
            !text.contains(forbidden),
            "case 22: src/mode.rs holds the text {forbidden}"
        );
    }

    let text = read_text(22, &root.join("lib.rs"));
    assert!(
        text.lines().any(|line| line.trim() == "mod mode;"),
        "case 22: src/lib.rs does not hold the line `mod mode;`"
    );
}

/// Case 25: the first ten lines of the new third limit stand in `src/open.rs`, one after the
/// other and in this order, and the file holds neither of the two texts of the old limit.
#[test]
fn case_25_the_comment_of_open_regular_holds_the_new_third_limit() {
    let text = read_text(25, &source_root().join("open.rs"));
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let expected: Vec<&str> = THIRD_LIMIT.iter().map(|line| line.trim()).collect();

    let stands = lines
        .windows(expected.len())
        .any(|window| window == expected.as_slice());
    if !stands {
        // Name the first line of the ten that is missing, or say that they do not follow one
        // another.
        let missing = expected.iter().find(|line| !lines.contains(line));
        match missing {
            Some(line) => panic!(
                "case 25: src/open.rs does not hold this line of the new third limit of \
                 open_regular: {line}"
            ),
            None => panic!(
                "case 25: src/open.rs holds each of the ten lines of the new third limit of \
                 open_regular, but not one after the other and in their order"
            ),
        }
    }

    for old in OLD_TEXTS {
        assert!(
            !text.contains(old),
            "case 25: src/open.rs still holds the text `{old}` of the old third limit"
        );
    }
}
