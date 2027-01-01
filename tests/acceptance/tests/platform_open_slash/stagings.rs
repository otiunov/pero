//! The three stagings of the cases 1 and 6 (specification, Q7 and Q8).
//!
//! A staging is a set of entries and a *step*. The step is done before every single question
//! or call of a round, so that every question is the first after its step. In each staging
//! `t/l` is a symbolic link whose text is the absolute path of a regular file with the four
//! bytes `body`, as `tempfile::tempdir()` names its folder, and `t/ls` is a symbolic link with
//! the text `l/`.
//!
//! - `plain`: the step makes a new temporary folder `t` with the file `t/real`, the link `t/l`
//!   to it and `t/ls`; the folder of the step before is removed. This is the shape of the
//!   frozen case 15 of `platform_open`, new for every question.
//! - `mode`: the entries are made once: the folders `t/x` and `t/x/dd`, the file
//!   `t/x/dd/real`, the link `t/l` to it and `t/ls`. Before the first round the mode of `t/x`
//!   is set to `0o700` and read back, then to `0o755` and read back. The step sets the mode of
//!   `t/x` to the one of the two that it does not have, and asks nothing about `t/x`
//!   afterwards.
//! - `name`: the entries are made once: the folder `t/a`, the file `t/a/real`, the link `t/l`
//!   to it and `t/ls`. The step renames `t/a` to `t/b` and then `t/b` to `t/a`.
//!
//! A staging asks the system nothing about its entries after it has made them, apart from the
//! two modes that `mode` reads back before its first round: a question of the staging itself
//! would be the first after the step, in the place of the question of the case.
//!
//! A staging that cannot make an entry or cannot do its step fails the case with a message
//! that names what it could not do (Q5). Nothing here starts a thread, sleeps or reads the
//! time.

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::support::{at, file, folder, link, set_mode, set_mode_and_read_it_back, temp};

/// The text of the link `t/ls`.
const TEXT_OF_LS: &str = "l/";

/// The two modes that the step of `mode` gives to `t/x` in turn.
const MODES_OF_X: [u32; 2] = [0o700, 0o755];

/// The three stagings, in the order in which the cases 1 and 6 run them (Q8).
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
}

/// A staging with its entries.
pub struct Staging {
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

impl Staging {
    /// Makes the entries that the staging makes once, and for `mode` sets and reads back the
    /// two modes of `t/x`. `what` names the case and the staging in a failure.
    pub fn start(what: &str, kind: Kind) -> Staging {
        let entries = match kind {
            Kind::Plain => Entries::Plain { t: None },
            Kind::Mode => {
                let t = temp(what);
                let x = at(t.path(), "x");
                let real = at(t.path(), "x/dd/real");
                folder(what, &x);
                folder(what, &at(t.path(), "x/dd"));
                file(what, &real);
                link(what, &at(t.path(), "l"), &real);
                link(what, &at(t.path(), "ls"), Path::new(TEXT_OF_LS));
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
                let real = at(t.path(), "a/real");
                folder(what, &a);
                file(what, &real);
                link(what, &at(t.path(), "l"), &real);
                link(what, &at(t.path(), "ls"), Path::new(TEXT_OF_LS));
                Entries::Name { t, a, b }
            }
        };
        Staging { entries }
    }

    /// The step of the staging. `what` names the case, the staging and the round in a failure.
    pub fn step(&mut self, what: &str) {
        match &mut self.entries {
            Entries::Plain { t } => {
                let next = temp(what);
                let real = at(next.path(), "real");
                file(what, &real);
                link(what, &at(next.path(), "l"), &real);
                link(what, &at(next.path(), "ls"), Path::new(TEXT_OF_LS));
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

    /// `t/<rest>` in the temporary folder that the staging has at this moment, joined as
    /// bytes. In `plain` that is the folder of the last step.
    pub fn at(&self, rest: &str) -> PathBuf {
        let t = match &self.entries {
            Entries::Plain { t: Some(t) } | Entries::Mode { t, .. } | Entries::Name { t, .. } => t,
            Entries::Plain { t: None } => {
                panic!("the staging plain has no temporary folder before its first step")
            }
        };
        at(t.path(), rest)
    }
}
