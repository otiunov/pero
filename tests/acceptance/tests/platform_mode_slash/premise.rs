//! Case 1, the premise (specification, Q9 and Q11, and section 3): what the system of the
//! machine answers for a `/` behind a link to a socket, for `/.`, for a `/` behind the socket
//! itself, and what a rename to a `/` behind a link to a regular file does, under the three
//! stagings.
//!
//! **This case tests the system, not the product, and judges none of its answers.** It calls
//! neither `set_socket_mode` nor `write_atomic`, and no other function of `pero-platform`. A
//! round is five steps of the staging, each followed by one question:
//!
//! 1. `std::fs::symlink_metadata(t/ls/)`;
//! 2. `std::fs::symlink_metadata(t/ls/.)`;
//! 3. `std::fs::symlink_metadata(S/)`, the path of the socket itself followed by `/`;
//! 4. the rename: after the step the file `t/n` is written with the three bytes `new`, then
//!    `std::fs::rename(t/n, t/lf/)`. The file lies in `t` itself, so writing it asks the system
//!    nothing about a folder of the text of a link, and the rename is the first question after
//!    the step that does;
//! 5. the controls: `std::fs::symlink_metadata(t/ls)` is a symbolic link;
//!    `std::fs::symlink_metadata(S)` is a socket with the mode `0o755`; `std::fs::read(t/lf)`
//!    gives `body`.
//!
//! Each of the first three answers is counted as one of three: an error of the kind
//! `NotADirectory`; a socket; anything else. The rename is counted as one of four: an error of
//! the kind `NotADirectory`; *the file behind the link replaced*, which is `Ok` with `F`
//! holding `new` and `t/lf` still a symbolic link; *the link replaced*, which is `Ok` with
//! `t/lf` no longer a symbolic link and `F` holding `body`; anything else. After the rename is
//! counted, and before the next step, the case puts its entries back: `t/n` is removed when it
//! is there, `t/lf` is made again as the link to `F` when it is no symbolic link, and `F` is
//! written with `body`.
//!
//! No count fails the case: it is there for its lines, one for every staging that ended. The
//! case fails in two ways only, and neither is an answer to one of the four questions: a
//! control does not hold, which says that the staging has broken its own entries; or the case
//! cannot make or put back what it needs, or `mode` does not read back a mode that it set.

use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{FileTypeExt, MetadataExt};

use crate::stagings::{Asked, IN_ORDER, Staging};
use crate::support::{BODY, MODE_OF_A_SOCKET, ROUNDS, file, link, write_the_line};

/// The three bytes of the file `t/n`.
const NEW: &[u8] = b"new";

/// One of the three questions about a path that are counted.
struct Question {
    /// The question as the line of Q11 writes it.
    text: &'static str,
    /// The path of the question.
    asked: Asked,
}

/// The three questions with `std::fs::symlink_metadata`, in the order of a round and of the
/// line.
const QUESTIONS: [Question; 3] = [
    Question {
        text: "symlink_metadata(ls/)",
        asked: Asked::BelowT("ls/"),
    },
    Question {
        text: "symlink_metadata(ls/.)",
        asked: Asked::BelowT("ls/."),
    },
    Question {
        text: "symlink_metadata(s/)",
        asked: Asked::TheSocketAnd("/"),
    },
];

/// The rename as the line of Q11 writes it.
const THE_RENAME: &str = "rename(n, lf/)";

/// Where the rename is asked to put `t/n`: `t/lf/`.
const RENAMED_TO: Asked = Asked::BelowT("lf/");

/// How an answer to one of the three questions is counted.
enum Seen {
    NotADirectory,
    ASocket,
    /// With `<answer>` of the line.
    AnythingElse(String),
}

/// How the rename is counted.
enum Renamed {
    NotADirectory,
    TheFileBehindTheLinkReplaced,
    TheLinkReplaced,
    /// With `<answer>` of the line.
    AnythingElse(String),
}

/// Counts one answer to a question. Nothing is judged.
fn seen(answer: &io::Result<Metadata>) -> Seen {
    match answer {
        Err(error) if error.kind() == ErrorKind::NotADirectory => Seen::NotADirectory,
        Ok(about) if about.file_type().is_socket() => Seen::ASocket,
        Err(error) => Seen::AnythingElse(format!("the error kind {:?}", error.kind())),
        Ok(_) => Seen::AnythingElse("an entry that is not a socket".to_owned()),
    }
}

/// Counts the answer of the rename, from what `t/lf` and `F` are afterwards. Nothing is judged.
fn renamed(answer: &io::Result<()>, staging: &Staging) -> Renamed {
    match answer {
        Err(error) if error.kind() == ErrorKind::NotADirectory => return Renamed::NotADirectory,
        Err(error) => {
            return Renamed::AnythingElse(format!("the error kind {:?}", error.kind()));
        }
        Ok(()) => {}
    }
    let still_a_link = matches!(
        fs::symlink_metadata(staging.at("lf")),
        Ok(about) if about.file_type().is_symlink()
    );
    let behind = fs::read(staging.real()).ok();
    if still_a_link && behind.as_deref() == Some(NEW) {
        Renamed::TheFileBehindTheLinkReplaced
    } else if !still_a_link && behind.as_deref() == Some(BODY) {
        Renamed::TheLinkReplaced
    } else {
        Renamed::AnythingElse("Ok with neither replaced".to_owned())
    }
}

/// Puts the entries back after the rename was counted: `t/n` is removed when it is there,
/// `t/lf` is made again as the link to `F` when it is no symbolic link, and `F` is written
/// with `body`.
fn put_the_entries_back(what: &str, staging: &Staging) {
    let n = staging.at("n");
    match fs::remove_file(&n) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => panic!("{what}: cannot remove {n:?} after the rename: {error}"),
    }

    let lf = staging.at("lf");
    let real = staging.real();
    let make_it_again = match fs::symlink_metadata(&lf) {
        Ok(about) if about.file_type().is_symlink() => false,
        Ok(_) => {
            // What took the place of the link is removed before the link is made again.
            if let Err(error) = fs::remove_file(&lf) {
                panic!("{what}: cannot remove {lf:?}, which is no symbolic link any more: {error}");
            }
            true
        }
        Err(error) if error.kind() == ErrorKind::NotFound => true,
        Err(error) => panic!("{what}: cannot ask about {lf:?} after the rename: {error}"),
    };
    if make_it_again {
        link(what, &lf, &real);
    }

    file(what, &real, BODY);
}

/// The three controls of a round. One that does not hold fails the case: then the staging has
/// broken its own entries.
fn controls(what: &str, staging: &Staging) {
    let broken = "the staging has broken its own entries";

    let ls = fs::symlink_metadata(staging.at("ls"));
    match &ls {
        Ok(about) if about.file_type().is_symlink() => {}
        _ => panic!(
            "{what}: the control std::fs::symlink_metadata(t/ls) must be a symbolic link, got \
             {ls:?}: {broken}"
        ),
    }

    let socket = fs::symlink_metadata(staging.socket());
    match &socket {
        Ok(about) if about.file_type().is_socket() && about.mode() & 0o7777 == MODE_OF_A_SOCKET => {
        }
        _ => panic!(
            "{what}: the control std::fs::symlink_metadata(S) must be a socket with the mode \
             {MODE_OF_A_SOCKET:04o}, got {socket:?}: {broken}"
        ),
    }

    let through = fs::read(staging.at("lf"));
    match &through {
        Ok(bytes) if bytes == BODY => {}
        _ => panic!(
            "{what}: the control std::fs::read(t/lf) must give the four bytes of body, got \
             {through:?}: {broken}"
        ),
    }
}

/// What one staging counted: for each question the three counts, for the rename the four, and
/// the first answer of the class “anything else”, as `<question> gave <answer>`.
struct Counted {
    questions: [[u64; 3]; 3],
    rename: [u64; 4],
    first_of_anything_else: Option<String>,
}

impl Counted {
    fn anything_else(&mut self, question: &str, answer: &str) {
        if self.first_of_anything_else.is_none() {
            self.first_of_anything_else = Some(format!("{question} gave {answer}"));
        }
    }

    fn add(&mut self, index: usize, seen: Seen) {
        let class = match seen {
            Seen::NotADirectory => 0,
            Seen::ASocket => 1,
            Seen::AnythingElse(answer) => {
                self.anything_else(QUESTIONS[index].text, &answer);
                2
            }
        };
        self.questions[index][class] += 1;
    }

    fn add_the_rename(&mut self, renamed: Renamed) {
        let class = match renamed {
            Renamed::NotADirectory => 0,
            Renamed::TheFileBehindTheLinkReplaced => 1,
            Renamed::TheLinkReplaced => 2,
            Renamed::AnythingElse(answer) => {
                self.anything_else(THE_RENAME, &answer);
                3
            }
        };
        self.rename[class] += 1;
    }

    /// The line of the case for one staging (Q11).
    fn line(&self, staging: &str) -> String {
        let mut line = format!("platform_mode_slash: case 1, staging {staging}: {ROUNDS} rounds");
        for (question, times) in QUESTIONS.iter().zip(self.questions) {
            line.push_str(&format!(
                "; {}: {} NotADirectory, {} a socket, {} anything else",
                question.text, times[0], times[1], times[2]
            ));
        }
        line.push_str(&format!(
            "; {THE_RENAME}: {} NotADirectory, {} the file behind the link replaced, {} the link \
             replaced, {} anything else",
            self.rename[0], self.rename[1], self.rename[2], self.rename[3]
        ));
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
        let what = format!("platform_mode_slash: case 1, staging {staging_name}");
        let mut staging = Staging::start(&what, kind);
        let mut counted = Counted {
            questions: [[0; 3]; 3],
            rename: [0; 4],
            first_of_anything_else: None,
        };
        for round in 1..=ROUNDS {
            let what = format!("{what}, round {round} of {ROUNDS}");

            // 1 to 3: counted, never judged.
            for (index, question) in QUESTIONS.iter().enumerate() {
                staging.step(&what);
                let answer = fs::symlink_metadata(staging.path(question.asked));
                counted.add(index, seen(&answer));
            }

            // 4: counted, never judged; then the entries are put back.
            staging.step(&what);
            let n = staging.at("n");
            file(&what, &n, NEW);
            let answer = fs::rename(&n, staging.path(RENAMED_TO));
            counted.add_the_rename(renamed(&answer, &staging));
            put_the_entries_back(&what, &staging);

            // 5: the controls.
            staging.step(&what);
            controls(&what, &staging);
        }
        write_the_line(&counted.line(staging_name));
    }
}
