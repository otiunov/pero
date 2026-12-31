//! Case 3, a question through the link (specification, Q3): what the system answers when it
//! follows, by itself, a symbolic link that is being replaced by a rename.
//!
//! In a new temporary folder: the folders `r1` and `r2`, a file `r1/f` of 1 byte and a file
//! `r2/f` of 2 bytes, and the name `cur`, a symbolic link with the text `r1`, which the
//! swapper replaces in turn by links with the texts `r2` and `r1`. A call of the reader asks
//! `std::fs::symlink_metadata` for `cur/f`, a path in which the link is not the last part.
//!
//! **This is the one case that judges no answer.** Every answer is counted in one of five
//! classes: a regular file of 1 byte, a regular file of 2 bytes, an error of the kind
//! `InvalidInput`, an error of the kind `NotFound`, and anything else, of which the first is
//! kept in its `{:?}` form. No class fails the case: it is there for its line, which says
//! what a system does that is asked such a question. The product asks none (specification,
//! K6).
//!
//! The case does not pass by counting, though: the two sizes are what tells that the swap was
//! seen, and a round ends only when both came. A round on a system that never answers with
//! both is ended by the watchdog and fails.

use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};

use crate::support::{Answer, Case, Counts, Plan, Sums, dir, file, folder, link};

/// The two texts of the link `cur`: the one that it has at the start of a round, and the
/// other.
const TEXTS: [&str; 2] = ["r1", "r2"];

/// A regular file of 1 byte: `r1/f`.
const SIZE_1: usize = 0;
/// A regular file of 2 bytes: `r2/f`.
const SIZE_2: usize = 1;
/// An error of the kind `InvalidInput`.
const INVALID: usize = 2;
/// An error of the kind `NotFound`.
const MISSING: usize = 3;
/// Anything else.
const OTHER: usize = 4;

/// The case, as the texts of its lines and its messages.
pub fn case() -> Case {
    Case {
        number: 3,
        both: ["the file of 1 byte", "the file of 2 bytes"],
        numbers,
    }
}

/// The numbers of the third line of Q5, behind the calls and the moves.
fn numbers(sums: &Sums) -> String {
    let first = match &sums.first {
        Some(answer) if sums.times[OTHER] > 0 => format!(", the first of them: {answer}"),
        _ => String::new(),
    };
    format!(
        "{} times the file of 1 byte, {} times the file of 2 bytes, {} times InvalidInput, {} \
         times NotFound, {} times anything else{first}",
        sums.times[SIZE_1],
        sums.times[SIZE_2],
        sums.times[INVALID],
        sums.times[MISSING],
        sums.times[OTHER]
    )
}

/// One round of the case.
pub fn plan() -> Plan {
    let folder = folder();
    let root = folder.path();
    dir(&root.join("r1"));
    dir(&root.join("r2"));
    file(&root.join("r1").join("f"), b"1");
    file(&root.join("r2").join("f"), b"22");
    let name = root.join("cur");
    link(&name, TEXTS[0]);
    // `cur/f`: the system follows `cur` to answer.
    let through = name.join("f");
    Plan {
        folder,
        name,
        texts: TEXTS,
        call: Box::new(move |counts| call(counts, || fs::symlink_metadata(&through))),
    }
}

/// One call of the reader. `through` is the question about `cur/f`; the case gives the
/// question of `std`.
fn call(counts: &Counts, mut through: impl FnMut() -> io::Result<Metadata>) -> Answer {
    // Counted, never judged.
    match through() {
        Ok(about) if about.is_file() && about.len() == 1 => {
            counts.add(SIZE_1);
            Answer::First
        }
        Ok(about) if about.is_file() && about.len() == 2 => {
            counts.add(SIZE_2);
            Answer::Second
        }
        Err(error) if error.kind() == ErrorKind::InvalidInput => {
            counts.add(INVALID);
            Answer::Neither
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            counts.add(MISSING);
            Answer::Neither
        }
        other => {
            // Kept before it is counted, so a line with a count above zero has the answer.
            counts.keep_the_first(|| format!("{other:?}"));
            counts.add(OTHER);
            Answer::Neither
        }
    }
}
