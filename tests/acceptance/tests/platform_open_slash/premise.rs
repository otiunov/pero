//! Case 1, the premise (specification, Q9 and Q11, and section 4.6): what the system of the
//! machine answers for a `/` behind a link to a regular file, under the three stagings; and
//! for a link whose own text ends in `/`, and for `/.`.
//!
//! **This case tests the system, not the product, and judges none of its answers.** It calls
//! no function of `pero-platform`. A round is six steps of the staging, each followed by one
//! question:
//!
//! 1. `std::fs::metadata(t/l/)`;
//! 2. `std::fs::symlink_metadata(t/l/)`;
//! 3. `std::fs::File::open(t/l/)` and, when it succeeds, `metadata()` of the handle;
//! 4. `std::fs::metadata(t/ls)`;
//! 5. `std::fs::symlink_metadata(t/l/.)`;
//! 6. the control `std::fs::metadata(t/l)`.
//!
//! Each of the first five answers is counted as one of three: an error of the kind
//! `NotADirectory`; a regular file; anything else. No count fails the case: it is there for
//! its lines, one for every staging that ended. The case fails in two ways only, and neither
//! is an answer to one of the five questions: the control is not a regular file of four bytes,
//! which says that the staging has broken its own entries; or the staging cannot make its
//! entries, cannot do its step, or `mode` does not read back a mode that it set.

use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::stagings::{IN_ORDER, Staging};
use crate::support::{ROUNDS, write_the_line};

/// One of the five questions that are counted.
struct Question {
    /// The question as the line of Q11 writes it.
    text: &'static str,
    /// The path of the question is `t/<rest>`, joined as bytes.
    rest: &'static str,
    ask: fn(&Path) -> io::Result<Metadata>,
}

/// The five questions, in the order of a round and of the line.
const QUESTIONS: [Question; 5] = [
    Question {
        text: "metadata(l/)",
        rest: "l/",
        ask: through,
    },
    Question {
        text: "symlink_metadata(l/)",
        rest: "l/",
        ask: of_the_entry,
    },
    Question {
        text: "File::open(l/)",
        rest: "l/",
        ask: of_the_opened_handle,
    },
    Question {
        text: "metadata(ls)",
        rest: "ls",
        ask: through,
    },
    Question {
        text: "symlink_metadata(l/.)",
        rest: "l/.",
        ask: of_the_entry,
    },
];

/// `std::fs::metadata`.
fn through(path: &Path) -> io::Result<Metadata> {
    fs::metadata(path)
}

/// `std::fs::symlink_metadata`.
fn of_the_entry(path: &Path) -> io::Result<Metadata> {
    fs::symlink_metadata(path)
}

/// `std::fs::File::open` and, when it succeeds, `metadata()` of the handle.
fn of_the_opened_handle(path: &Path) -> io::Result<Metadata> {
    File::open(path)?.metadata()
}

/// An error of the kind `NotADirectory`.
const NOT_A_DIRECTORY: usize = 0;
/// A regular file.
const A_REGULAR_FILE: usize = 1;
/// Anything else.
const ANYTHING_ELSE: usize = 2;

/// What one staging counted: for each question the three counts, and the first answer of the
/// class “anything else”, as `<question> gave <answer>`.
struct Counted {
    times: [[u64; 3]; 5],
    first_of_anything_else: Option<String>,
}

impl Counted {
    /// Counts one answer to the question `index`. Nothing is judged.
    fn add(&mut self, index: usize, answer: &io::Result<Metadata>) {
        let anything_else = match answer {
            Err(error) if error.kind() == ErrorKind::NotADirectory => {
                self.times[index][NOT_A_DIRECTORY] += 1;
                return;
            }
            Ok(about) if about.is_file() => {
                self.times[index][A_REGULAR_FILE] += 1;
                return;
            }
            Err(error) => format!("the error kind {:?}", error.kind()),
            Ok(_) => "an entry that is not a regular file".to_owned(),
        };
        self.times[index][ANYTHING_ELSE] += 1;
        if self.first_of_anything_else.is_none() {
            self.first_of_anything_else =
                Some(format!("{} gave {anything_else}", QUESTIONS[index].text));
        }
    }

    /// The line of the case for one staging (Q11).
    fn line(&self, staging: &str) -> String {
        let mut line = format!("platform_open_slash: case 1, staging {staging}: {ROUNDS} rounds");
        for (question, times) in QUESTIONS.iter().zip(self.times) {
            line.push_str(&format!(
                "; {}: {} NotADirectory, {} a regular file, {} anything else",
                question.text, times[NOT_A_DIRECTORY], times[A_REGULAR_FILE], times[ANYTHING_ELSE]
            ));
        }
        if let Some(first) = &self.first_of_anything_else {
            line.push_str(&format!("; the first of anything else: {first}"));
        }
        line
    }
}

/// The case: the three stagings one after the other, 200 rounds each.
pub fn case() {
    for kind in IN_ORDER {
        let staging_name = kind.name();
        let what = format!("platform_open_slash: case 1, staging {staging_name}");
        let mut staging = Staging::start(&what, kind);
        let mut counted = Counted {
            times: [[0; 3]; 5],
            first_of_anything_else: None,
        };
        for round in 1..=ROUNDS {
            let what = format!("{what}, round {round} of {ROUNDS}");
            for (index, question) in QUESTIONS.iter().enumerate() {
                staging.step(&what);
                let answer = (question.ask)(&staging.at(question.rest));
                // Counted, never judged.
                counted.add(index, &answer);
            }

            staging.step(&what);
            let control = fs::metadata(staging.at("l"));
            match &control {
                Ok(about) if about.is_file() && about.len() == 4 => {}
                _ => panic!(
                    "{what}: the control std::fs::metadata(t/l) must be a regular file of four \
                     bytes, got {control:?}: the staging has broken its own entries"
                ),
            }
        }
        write_the_line(&counted.line(staging_name));
    }
}
