//! The three stagings of the cases 1 and 5 (specification, Q7 and Q8).
//!
//! A staging is a set of entries and a *step*. The step is done before every single question
//! or call of a round, so that every question is the first after its step. In each staging
//! `S` is a socket file with the mode `0o755`, `F` is a regular file with the four bytes
//! `body`, `t/ls` is a symbolic link whose text is the absolute path of `S`, and `t/lf` one
//! whose text is the absolute path of `F`, each as the temporary folder is named, not made
//! canonical.
//!
//! - `plain`: the step makes a new temporary folder `t` with `S` = `t/s`, `F` = `t/real` and
//!   the two links; the folder of the step before is removed. This is the shape of the frozen
//!   case 15 of `platform_mode`, new for every question.
//! - `mode`: the entries are made once: the folders `t/x` and `t/x/dd`, `S` = `t/x/dd/s`,
//!   `F` = `t/x/dd/real`, and the two links in `t`. Before the first round the mode of `t/x`
//!   is set to `0o700` and read back, then to `0o755` and read back. The step sets the mode of
//!   `t/x` to the one of the two that it does not have, and asks nothing about `t/x`
//!   afterwards.
//! - `name`: the entries are made once: the folder `t/a`, `S` = `t/a/s`, `F` = `t/a/real`,
//!   and the two links in `t`. The step renames `t/a` to `t/b` and then `t/b` to `t/a`.
//!
//! These are the stagings of the target `platform_open_slash`, with a socket beside the file.
//!
//! A staging that cannot make an entry or cannot do its step fails the case with a message
//! that names what it could not do (Q5). Nothing here starts a thread, sleeps or reads the
//! time, and nothing connects to a socket.

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::support::{
    BODY, at, file, folder, joined, link, set_mode, set_mode_and_read_it_back, sock, temp,
};

/// The two modes that the step of `mode` gives to `t/x` in turn.
const MODES_OF_X: [u32; 2] = [0o700, 0o755];

/// The three stagings, in the order in which the cases 1 and 5 run them (Q8).
pub const IN_ORDER: [Kind; 3] = [Kind::Plain, Kind::Mode, Kind::Name];

/// Which staging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Mode,
    Name,
}

impl Kind {
    /// `<s>` of the lines of Q11.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Plain => "plain",
            Kind::Mode => "mode",
            Kind::Name => "name",
        }
    }

    /// Where `S` and `F` lie below `t`: the text between `t/` and their names.
    fn folder_of_the_entries(self) -> &'static str {
        match self {
            Kind::Plain => "",
            Kind::Mode => "x/dd/",
            Kind::Name => "a/",
        }
    }
}

/// The path of a question or of a call, as a case writes it.
#[derive(Debug, Clone, Copy)]
pub enum Asked {
    /// `t/<rest>`.
    BelowT(&'static str),
    /// The path of the socket `S` itself, followed by this text.
    TheSocketAnd(&'static str),
}

/// A staging with its entries.
pub struct Staging {
    kind: Kind,
    entries: Entries,
}

enum Entries {
    /// The temporary folder of the last step; none before the first step.
    Plain { t: Option<TempDir> },
    /// `x` is `t/x`, and `now` is the mode that the staging gave it last.
    Mode { t: TempDir, x: PathBuf, now: u32 },
    /// `a` is `t/a` and `b` is `t/b`.
    Name { t: TempDir, a: PathBuf, b: PathBuf },
}

/// Makes `S`, `F` and the two links of a staging in `t`. The folder of `S` and `F` is there
/// already. The socket is made first, with its mode set and read back, and the links last.
fn entries_in(what: &str, t: &Path, kind: Kind) {
    let inner = kind.folder_of_the_entries();
    let socket = joined(&at(t, inner), "s");
    let real = joined(&at(t, inner), "real");
    sock(what, &socket);
    file(what, &real, BODY);
    link(what, &at(t, "ls"), &socket);
    link(what, &at(t, "lf"), &real);
}

impl Staging {
    /// Makes the entries that the staging makes once, and for `mode` sets and reads back the
    /// two modes of `t/x`. `what` names the case and the staging in a failure.
    pub fn start(what: &str, kind: Kind) -> Staging {
        let entries = match kind {
            Kind::Plain => Entries::Plain { t: None },
            Kind::Mode => {
                let t = temp(what);
                let x = at(t.path(), "x");
                folder(what, &x);
                folder(what, &at(t.path(), "x/dd"));
                entries_in(what, t.path(), kind);
                for mode in MODES_OF_X {
                    set_mode_and_read_it_back(what, &x, mode);
                }
                Entries::Mode {
                    t,
                    x,
                    now: MODES_OF_X[1],
                }
            }
            Kind::Name => {
                let t = temp(what);
                let a = at(t.path(), "a");
                let b = at(t.path(), "b");
                folder(what, &a);
                entries_in(what, t.path(), kind);
                Entries::Name { t, a, b }
            }
        };
        Staging { kind, entries }
    }

    /// The step of the staging. `what` names the case, the staging and the round in a failure.
    pub fn step(&mut self, what: &str) {
        match &mut self.entries {
            Entries::Plain { t } => {
                let next = temp(what);
                entries_in(what, next.path(), Kind::Plain);
                // The folder of the step before is removed here, when its value is dropped.
                *t = Some(next);
            }
            Entries::Mode { x, now, .. } => {
                let other = if *now == MODES_OF_X[0] {
                    MODES_OF_X[1]
                } else {
                    MODES_OF_X[0]
                };
                set_mode(what, x, other);
                *now = other;
            }
            Entries::Name { a, b, .. } => {
                for (from, to) in [(&*a, &*b), (&*b, &*a)] {
                    if let Err(error) = fs::rename(from, to) {
                        panic!("{what}: the step cannot rename {from:?} to {to:?}: {error}");
                    }
                }
            }
        }
    }

    /// The temporary folder that the staging has at this moment. In `plain` that is the folder
    /// of the last step.
    fn t(&self) -> &Path {
        match &self.entries {
            Entries::Plain { t: Some(t) } | Entries::Mode { t, .. } | Entries::Name { t, .. } => {
                t.path()
            }
            Entries::Plain { t: None } => {
                panic!("the staging plain has no temporary folder before its first step")
            }
        }
    }

    /// `t/<rest>`, joined as bytes.
    pub fn at(&self, rest: &str) -> PathBuf {
        at(self.t(), rest)
    }

    /// The path of the socket `S`, which is also the text of the link `t/ls`.
    pub fn socket(&self) -> PathBuf {
        joined(&self.at(self.kind.folder_of_the_entries()), "s")
    }

    /// The path of the regular file `F`, which is also the text of the link `t/lf`.
    pub fn real(&self) -> PathBuf {
        joined(&self.at(self.kind.folder_of_the_entries()), "real")
    }

    /// The path of a question or of a call, joined as bytes.
    pub fn path(&self, asked: Asked) -> PathBuf {
        match asked {
            Asked::BelowT(rest) => self.at(rest),
            Asked::TheSocketAnd(tail) => joined(&self.socket(), tail),
        }
    }
}
