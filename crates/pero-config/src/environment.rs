//! The variables of a process, as a value that the caller passes in.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

use crate::settings::{CONFIG_ENV, ENV_PREFIX, HOME_ENV};

/// The variables of a process, as far as the configuration reads them.
///
/// It holds the variables `PERO_CONFIG` and `HOME` and every variable whose name starts with
/// `PERO_DAEMON_`, each only when its value is not empty. Two values are equal exactly when
/// the same variables are set in them with the same values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    vars: BTreeMap<OsString, OsString>,
}

impl Environment {
    /// Keeps, of these pairs of a name and a value, what the configuration reads. The binary
    /// calls it once, with `std::env::vars_os()`.
    ///
    /// Names are compared byte for byte. When a name comes more than once, the last pair
    /// counts, and a pair that counts and has an empty value leaves the variable not set.
    pub fn new<I, K, V>(vars: I) -> Environment
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<OsString>,
        V: Into<OsString>,
    {
        let mut kept = BTreeMap::new();
        for (name, value) in vars {
            let name: OsString = name.into();
            if !is_read(&name) {
                continue;
            }
            let value: OsString = value.into();
            if value.is_empty() {
                kept.remove(&name);
            } else {
                kept.insert(name, value);
            }
        }
        Environment { vars: kept }
    }

    /// The value of a variable that is set; it is never empty.
    pub(crate) fn get(&self, name: &str) -> Option<&OsStr> {
        self.vars.get(OsStr::new(name)).map(OsString::as_os_str)
    }

    /// The names of the variables that are set and start with `PERO_DAEMON_`.
    pub(crate) fn overrides(&self) -> impl Iterator<Item = &OsStr> {
        self.vars
            .keys()
            .map(OsString::as_os_str)
            .filter(|name| has_prefix(name))
    }
}

/// Whether the configuration reads a variable of this name.
fn is_read(name: &OsStr) -> bool {
    name == OsStr::new(CONFIG_ENV) || name == OsStr::new(HOME_ENV) || has_prefix(name)
}

/// Whether a name starts with `PERO_DAEMON_`, byte for byte.
fn has_prefix(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(ENV_PREFIX.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_what_the_configuration_reads() {
        let env = Environment::new([
            ("HOME", "/h"),
            ("PERO_CONFIG", "/c"),
            ("PERO_DAEMON_X", "1"),
            ("PERO_DAEMON", "dropped"),
            ("OTHER", "dropped"),
        ]);
        assert_eq!(env.get("HOME"), Some(OsStr::new("/h")));
        assert_eq!(env.get("PERO_CONFIG"), Some(OsStr::new("/c")));
        assert_eq!(env.get("OTHER"), None);
        assert_eq!(env.get("PERO_DAEMON"), None);
        let names: Vec<&OsStr> = env.overrides().collect();
        assert_eq!(names, [OsStr::new("PERO_DAEMON_X")]);
    }

    #[test]
    fn the_last_pair_counts_and_an_empty_value_unsets() {
        let env = Environment::new([
            ("PERO_DAEMON_SOCKET", "/first"),
            ("PERO_DAEMON_SOCKET", "/s"),
            ("HOME", "/h"),
            ("HOME", ""),
        ]);
        assert_eq!(env.get("PERO_DAEMON_SOCKET"), Some(OsStr::new("/s")));
        assert_eq!(env.get("HOME"), None);
        assert_eq!(env, Environment::new([("PERO_DAEMON_SOCKET", "/s")]));
    }
}
