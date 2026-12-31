//! Case 2, the entry (specification, Q2): what `std::fs::symlink_metadata` answers for a name
//! that is a symbolic link at every moment, while the link is replaced by a rename.
//!
//! The layout and the swapper are those of case 1. A call of the reader asks the entry
//! itself, and the answer must be a symbolic link: any other answer, an error or another
//! kind of entry, fails the case and is named. The change of the task rests on that answer
//! (specification, A3).
//!
//! After it the call asks for the text once and only counts what comes: `one`, `two`, no
//! text, or anything else. No text is what it is in case 1, an error of the kind
//! `InvalidInput`; anything else is another text or an error of another kind. None of the
//! four is judged. The two texts are what tells that the swap was seen, so the round waits
//! for both.

use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use crate::support::{Answer, Case, Counts, Plan, Sums};
use crate::the_text::{TEXTS, is_text, kind_of, layout};

/// The entry was called a symbolic link.
const LINKS: usize = 0;
/// The text after it was `one`.
const ONE: usize = 1;
/// The text after it was `two`.
const TWO: usize = 2;
/// No text came after it: an error of the kind `InvalidInput`.
const UNANSWERED: usize = 3;
/// Anything else came after it: another text, or an error of another kind.
const OTHER: usize = 4;

/// The case, as the texts of its lines and its messages.
pub fn case() -> Case {
    Case {
        number: 2,
        both: ["the text one", "the text two"],
        numbers,
    }
}

/// The numbers of the second line of Q5, behind the calls and the moves.
fn numbers(sums: &Sums) -> String {
    format!(
        "{} times a symbolic link; the text after it: {} times one, {} times two, {} times \
         none, {} times anything else",
        sums.times[LINKS],
        sums.times[ONE],
        sums.times[TWO],
        sums.times[UNANSWERED],
        sums.times[OTHER]
    )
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
            call(counts, || fs::symlink_metadata(&p), || fs::read_link(&p))
        }),
    }
}

/// One call of the reader. `about` is the question about the entry `p` itself and `text` the
/// question for its text; the case gives the two questions of `std`.
fn call(
    counts: &Counts,
    mut about: impl FnMut() -> io::Result<Metadata>,
    mut text: impl FnMut() -> io::Result<PathBuf>,
) -> Answer {
    match about() {
        Ok(about) if about.file_type().is_symlink() => counts.add(LINKS),
        Ok(about) => {
            return Answer::Fails(format!(
                "symlink_metadata called the entry {}, which is no symbolic link: {about:?}",
                kind_of(&about)
            ));
        }
        Err(error) => {
            return Answer::Fails(format!(
                "symlink_metadata failed with {error:?}, for a name that is a symbolic link at \
                 every moment"
            ));
        }
    }
    // Counted, never judged.
    match text() {
        Ok(given) if is_text(&given, TEXTS[0]) => {
            counts.add(ONE);
            Answer::First
        }
        Ok(given) if is_text(&given, TEXTS[1]) => {
            counts.add(TWO);
            Answer::Second
        }
        Err(error) if error.kind() == ErrorKind::InvalidInput => {
            counts.add(UNANSWERED);
            Answer::Neither
        }
        Ok(_) | Err(_) => {
            counts.add(OTHER);
            Answer::Neither
        }
    }
}
