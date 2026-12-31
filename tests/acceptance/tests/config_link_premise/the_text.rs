//! Case 1, the text (specification, Q1): what `std::fs::read_link` answers for a name that is
//! a symbolic link at every moment, while the link is replaced by a rename.
//!
//! A call of the reader asks as the walk of `pero-config` asks by K1 and K2 of the
//! specification, and it calls nothing of that crate: the text; after an error of the kind
//! `InvalidInput`, the entry itself, with `std::fs::symlink_metadata`; and then the text
//! again, at most [`MAX_TEXT_ASKS`] times in all. It judges every answer when it comes:
//!
//! - a text ends the call, and it must be `one` or `two`;
//! - an error of the kind `InvalidInput` from `read_link` is a question without a text. It is
//!   counted, and the entry is asked; the answer must be a symbolic link;
//! - anything else fails the case and is named: another text, an error of another kind from
//!   `read_link`, an error or another kind of entry from `symlink_metadata`, and a call whose
//!   sixteenth question for the text gave none. The entry is asked after the sixteenth such
//!   question too, as K2 counts it, so a call asks at most 16 times `read_link` and at most
//!   16 times `symlink_metadata`; what the entry answers there is judged first.
//!
//! The round waits for both texts, each as the end of a call.

use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::support::{Answer, Case, Counts, Plan, Sums, folder, link};

/// The most questions for the text in one call: `MAX_TEXT_ASKS` of the specification (K2).
pub const MAX_TEXT_ASKS: u64 = 16;

/// The two texts of the link `p`: the one that it has at the start of a round, and the other.
/// Neither names anything that exists.
pub const TEXTS: [&str; 2] = ["one", "two"];

/// A call that ended with the text `one`.
const ONE: usize = 0;
/// A call that ended with the text `two`.
const TWO: usize = 1;
/// A question for the text that gave none: an error of the kind `InvalidInput`.
const UNANSWERED: usize = 2;

/// The case, as the texts of its lines and its messages.
pub fn case() -> Case {
    Case {
        number: 1,
        both: ["the text one", "the text two"],
        numbers,
    }
}

/// The numbers of the first line of Q5, behind the calls and the moves.
fn numbers(sums: &Sums) -> String {
    format!(
        "{} times the text one, {} times the text two, {} questions without a text, at most {} \
         of them in one call",
        sums.times[ONE], sums.times[TWO], sums.times[UNANSWERED], sums.most
    )
}

/// The layout of the cases 1 and 2: a new temporary folder with the one entry `p`, a symbolic
/// link with the text `one`. Returns the folder and the path of `p`.
pub fn layout() -> (TempDir, PathBuf) {
    let folder = folder();
    let p = folder.path().join("p");
    link(&p, TEXTS[0]);
    (folder, p)
}

/// Whether a text that the system gave for a link is exactly this one.
pub fn is_text(given: &Path, text: &str) -> bool {
    given.as_os_str() == text
}

/// What kind of entry an answer of `symlink_metadata` names, for a message.
pub fn kind_of(about: &Metadata) -> &'static str {
    let kind = about.file_type();
    if kind.is_symlink() {
        "a symbolic link"
    } else if kind.is_dir() {
        "a folder"
    } else if kind.is_file() {
        "a regular file"
    } else {
        "an entry of another kind"
    }
}

/// One round of the case.
pub fn plan() -> Plan {
    let (folder, p) = layout();
    let name = p.clone();
    Plan {
        folder,
        name,
        texts: TEXTS,
        call: Box::new(move |counts| {
            call(counts, || fs::read_link(&p), || fs::symlink_metadata(&p))
        }),
    }
}

/// One call of the reader. `text` is the question for the text of `p` and `about` the
/// question about the entry `p` itself; the case gives the two questions of `std`.
fn call(
    counts: &Counts,
    mut text: impl FnMut() -> io::Result<PathBuf>,
    mut about: impl FnMut() -> io::Result<Metadata>,
) -> Answer {
    // The questions of this call for the text that gave none.
    let mut unanswered = 0;
    loop {
        let error = match text() {
            Ok(given) if is_text(&given, TEXTS[0]) => {
                counts.add(ONE);
                return Answer::First;
            }
            Ok(given) if is_text(&given, TEXTS[1]) => {
                counts.add(TWO);
                return Answer::Second;
            }
            Ok(given) => {
                return Answer::Fails(format!(
                    "read_link gave the text {given:?}, which is neither {:?} nor {:?}",
                    TEXTS[0], TEXTS[1]
                ));
            }
            Err(error) if error.kind() == ErrorKind::InvalidInput => error,
            Err(error) => {
                return Answer::Fails(format!(
                    "read_link failed with {error:?}, which is neither a text nor an error of \
                     the kind InvalidInput"
                ));
            }
        };
        unanswered += 1;
        counts.add(UNANSWERED);
        counts.at_most(unanswered);
        match about() {
            Ok(about) if about.file_type().is_symlink() => {}
            Ok(about) => {
                return Answer::Fails(format!(
                    "question {unanswered} of the call for the text gave no text ({error:?}), \
                     and symlink_metadata then called the entry {}, which is no symbolic link: \
                     {about:?}",
                    kind_of(&about)
                ));
            }
            Err(second) => {
                return Answer::Fails(format!(
                    "question {unanswered} of the call for the text gave no text ({error:?}), \
                     and symlink_metadata then failed with {second:?}"
                ));
            }
        }
        if unanswered == MAX_TEXT_ASKS {
            return Answer::Fails(format!(
                "the sixteenth question of the call for the text gave no text, like the fifteen \
                 before it: each failed with an error of the kind InvalidInput, the last with \
                 {error:?}, and symlink_metadata called the entry a symbolic link after each"
            ));
        }
    }
}
