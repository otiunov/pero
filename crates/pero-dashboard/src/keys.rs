//! The two keys of one `ui`, how a key is compared, and the state of the link key
//! (specification, K1 to K5 and G5).

use std::cell::Cell;
use std::fmt;

/// How many random bytes `ui` takes.
pub const ENTROPY_BYTES: usize = 32;
/// How many characters a key has.
pub const KEY_CHARS: usize = 32;

/// The digits of a key.
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The two keys of one `ui`. It has no `PartialEq`: only the gate compares a key, in the way
/// of K3.
#[derive(Clone)]
pub struct Keys {
    link: String,
    session: String,
}

impl Keys {
    /// The keys that these random bytes give: the link key is the lower-case hexadecimal
    /// digits of the first sixteen bytes, the session key those of the other sixteen.
    pub fn from_entropy(entropy: [u8; ENTROPY_BYTES]) -> Keys {
        let (link, session) = entropy.split_at(ENTROPY_BYTES / 2);
        Keys {
            link: hex(link),
            session: hex(session),
        }
    }

    /// The key of the printed link.
    pub fn link(&self) -> &str {
        &self.link
    }

    /// The key that every request of the pages carries.
    pub fn session(&self) -> &str {
        &self.session
    }
}

/// Prints `Keys(..)`: no key.
impl fmt::Debug for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Keys(..)")
    }
}

/// The bytes as lower-case hexadecimal digits.
fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        for digit in [byte >> 4, byte & 0x0f] {
            text.push(char::from(DIGITS[usize::from(digit)]));
        }
    }
    text
}

/// Whether a part of a path is this key (K3). The bytes are compared as they are: nothing is
/// decoded and no case is folded. After the lengths, every byte of the key is looked at,
/// whatever the result so far, so the time of the comparison says nothing about where the
/// two differ.
pub(crate) fn key_matches(key: &str, candidate: &[u8]) -> bool {
    let key = key.as_bytes();
    if key.len() != candidate.len() {
        return false;
    }
    let mut difference = 0_u8;
    for (ours, theirs) in key.iter().zip(candidate) {
        difference |= ours ^ theirs;
    }
    difference == 0
}

/// The state of the link key (K4, G5): unspent when `ui` starts, spent by the first whole
/// `GET` of the link, and never unspent again.
pub(crate) struct Link {
    /// The port of the listener, for the text of the record.
    port: u16,
    spent: Cell<bool>,
    /// Whether the record of a spent link that was asked for again has been written.
    warned: Cell<bool>,
}

/// What the gate does with a request for the link.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Entered {
    /// The key was unspent and is now spent: the redirect to the session.
    Redirect,
    /// The key is unspent and stays so: the method was not `GET`.
    Method,
    /// The key was spent before. `warn` is the record to log, for the first such request
    /// only.
    Refused { warn: Option<String> },
}

impl Link {
    /// The unspent link of a `ui` that listens on this port.
    pub(crate) fn new(port: u16) -> Link {
        Link {
            port,
            spent: Cell::new(false),
            warned: Cell::new(false),
        }
    }

    /// Decides a whole request for the link. `get` says whether its method is `GET`.
    pub(crate) fn enter(&self, get: bool) -> Entered {
        if self.spent.get() {
            let warn = (!self.warned.replace(true)).then(|| {
                format!(
                    "the link of the dashboard on 127.0.0.1:{} was asked for again after it was opened, and refused; if you opened it only once and your browser was refused, someone else has the dashboard: stop this command",
                    self.port
                )
            });
            return Entered::Refused { warn };
        }
        if !get {
            return Entered::Method;
        }
        self.spent.set(true);
        Entered::Redirect
    }
}
