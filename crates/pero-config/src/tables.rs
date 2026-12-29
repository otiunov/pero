//! What the main file and a space file share: the place of a refused value, and the three
//! tables `vars`, `pools` and `notify` with their checks.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use pero_contracts::Duration;
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName};
use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserializer, MapAccess, Visitor};
use toml::Spanned;

use crate::error::{ConfigError, ValueError, ValueOrigin};
use crate::file;
use crate::settings::{NOTIFY, POOLS, VARS};
use crate::value;

/// One file whose values are checked: the main file or a space file, with its text.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Source<'a> {
    /// The path of the file.
    pub(crate) file: &'a str,
    /// The text of the file.
    pub(crate) text: &'a str,
}

impl Source<'_> {
    /// The error of a value that is refused, with the place of the byte offset of its first
    /// character.
    pub(crate) fn refuse(
        &self,
        setting: &'static str,
        offset: usize,
        source: ValueError,
    ) -> ConfigError {
        let (line, column) = file::place(self.text, offset);
        ConfigError::Value {
            setting,
            origin: ValueOrigin::File {
                file: self.file.to_owned(),
                line,
                column,
            },
            source,
        }
    }

    /// One value of the file, checked by the rule of its kind.
    pub(crate) fn checked<V, T>(
        &self,
        setting: &'static str,
        value: &Spanned<V>,
        check: impl FnOnce(&V) -> Result<T, ValueError>,
    ) -> Result<T, ConfigError> {
        check(value.get_ref()).map_err(|source| self.refuse(setting, value.span().start, source))
    }

    /// One value of the file that may be absent, checked by the rule of its kind.
    pub(crate) fn optional<V, T>(
        &self,
        setting: &'static str,
        value: &Option<Spanned<V>>,
        check: impl FnOnce(&V) -> Result<T, ValueError>,
    ) -> Result<Option<T>, ConfigError> {
        match value {
            Some(value) => self.checked(setting, value, check).map(Some),
            None => Ok(None),
        }
    }
}

/// A value that is read from a TOML table and from nothing else. A type with a derived
/// reader would also read from an array, by the position of its fields; this one refuses an
/// array as a value of the wrong type.
#[derive(Debug)]
pub(crate) struct TableOnly<T>(pub(crate) T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for TableOnly<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TableVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for TableVisitor<T> {
            type Value = T;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a table")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map))
            }
        }

        deserializer
            .deserialize_map(TableVisitor(PhantomData))
            .map(TableOnly)
    }
}

/// The table `vars` as the TOML reader gives it: the keys in their byte order, each key and
/// each value with its place.
pub(crate) type RawVars = BTreeMap<Spanned<String>, Spanned<String>>;

/// The table `pools` as the TOML reader gives it.
pub(crate) type RawPools = BTreeMap<Spanned<String>, Spanned<i64>>;

/// The table `notify` as the TOML reader gives it. An event whose key is absent is `None`;
/// an event with an empty array is named and has no command.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawNotify {
    failed: Option<Vec<TableOnly<RawCommand>>>,
    recovered: Option<Vec<TableOnly<RawCommand>>>,
}

/// One command of a default notification as the TOML reader gives it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCommand {
    run: Spanned<String>,
    timeout: Spanned<String>,
    workdir: Option<Spanned<String>>,
    secrets: Option<Vec<Spanned<String>>>,
}

/// The three tables of one file, checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Tables {
    /// The entries of `vars`.
    pub(crate) vars: BTreeMap<VarName, String>,
    /// The entries of `pools`, each with its limit.
    pub(crate) pools: BTreeMap<PoolName, u32>,
    /// The commands of `notify.failed`; `None` when the file does not name the key.
    pub(crate) failed: Option<Vec<Hook>>,
    /// The commands of `notify.recovered`; `None` when the file does not name the key.
    pub(crate) recovered: Option<Vec<Hook>>,
}

/// Checks the three tables of one file: `vars`, then `pools`, then `notify`.
pub(crate) fn tables(
    source: Source<'_>,
    raw_vars: Option<&RawVars>,
    raw_pools: Option<&RawPools>,
    raw_notify: Option<&TableOnly<RawNotify>>,
) -> Result<Tables, ConfigError> {
    let vars = match raw_vars {
        Some(raw) => vars(source, raw)?,
        None => BTreeMap::new(),
    };
    let pools = match raw_pools {
        Some(raw) => pools(source, raw)?,
        None => BTreeMap::new(),
    };
    let (failed, recovered) = match raw_notify {
        Some(TableOnly(raw)) => (
            commands(source, raw.failed.as_deref())?,
            commands(source, raw.recovered.as_deref())?,
        ),
        None => (None, None),
    };
    Ok(Tables {
        vars,
        pools,
        failed,
        recovered,
    })
}

/// The variables: every key a variable name, every value a text without a control character.
/// The entries are checked in the byte order of their keys, the key before the value.
fn vars(source: Source<'_>, raw: &RawVars) -> Result<BTreeMap<VarName, String>, ConfigError> {
    let mut vars = BTreeMap::new();
    for (key, value) in raw {
        let name = source.checked(VARS, key, |key| Ok(VarName::new(key.as_str())?))?;
        let value = source.checked(VARS, value, |value| {
            if value.chars().any(char::is_control) {
                return Err(ValueError::ControlCharacter {
                    value: value.clone(),
                });
            }
            Ok(value.clone())
        })?;
        vars.insert(name, value);
    }
    Ok(vars)
}

/// The pools: every key a pool name, every value a count.
fn pools(source: Source<'_>, raw: &RawPools) -> Result<BTreeMap<PoolName, u32>, ConfigError> {
    let mut pools = BTreeMap::new();
    for (key, value) in raw {
        let name = source.checked(POOLS, key, |key| Ok(PoolName::new(key.as_str())?))?;
        let limit = source.checked(POOLS, value, |value| value::count_from_integer(*value))?;
        pools.insert(name, limit);
    }
    Ok(pools)
}

/// The commands of one event, in the order of the file; `None` for an event that the file
/// does not name.
fn commands(
    source: Source<'_>,
    raw: Option<&[TableOnly<RawCommand>]>,
) -> Result<Option<Vec<Hook>>, ConfigError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    raw.iter()
        .map(|TableOnly(command)| hook(source, command))
        .collect::<Result<Vec<Hook>, ConfigError>>()
        .map(Some)
}

/// One command, checked in the order `run`, `workdir`, `timeout`, `secrets`.
fn hook(source: Source<'_>, raw: &RawCommand) -> Result<Hook, ConfigError> {
    let run = source.checked(NOTIFY, &raw.run, |run| {
        if run.is_empty() {
            return Err(ValueError::Empty);
        }
        Ok(run.clone())
    })?;
    let workdir = source.optional(NOTIFY, &raw.workdir, |workdir| {
        value::check_text(workdir).map(|()| workdir.clone())
    })?;
    let timeout = source.checked(NOTIFY, &raw.timeout, |timeout| {
        let duration = Duration::from_str(timeout)?;
        if duration.is_zero() {
            return Err(ValueError::ZeroTimeout {
                value: timeout.clone(),
            });
        }
        Ok(duration)
    })?;
    let mut secrets = Vec::new();
    for secret in raw.secrets.iter().flatten() {
        secrets.push(source.checked(NOTIFY, secret, |secret| {
            Ok(SecretName::new(secret.as_str())?)
        })?);
    }
    Ok(Hook {
        workdir,
        run,
        timeout: Some(timeout),
        secrets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Document {
        vars: Option<RawVars>,
        pools: Option<RawPools>,
        notify: Option<TableOnly<RawNotify>>,
    }

    fn read(text: &str) -> Result<Tables, ConfigError> {
        let document: Document = file::parse("/e/pero.toml", text)?;
        tables(
            Source {
                file: "/e/pero.toml",
                text,
            },
            document.vars.as_ref(),
            document.pools.as_ref(),
            document.notify.as_ref(),
        )
    }

    fn place(result: Result<Tables, ConfigError>) -> (&'static str, usize, usize, ValueError) {
        match result {
            Err(ConfigError::Value {
                setting,
                origin: ValueOrigin::File { line, column, .. },
                source,
            }) => (setting, line, column, source),
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn the_three_tables_are_read_with_their_values() {
        let tables = read(
            "[vars]\nB = \"\"\nA = \" x \"\n[pools]\ndb = 0x10\n[[notify.failed]]\nrun = \"a\\nb\"\ntimeout = \"90m\"\nworkdir = \"./w\"\nsecrets = [\"S\", \"S\"]\n[notify]\nrecovered = []\n",
        )
        .unwrap();
        let names: Vec<&str> = tables.vars.keys().map(VarName::as_str).collect();
        assert_eq!(names, ["A", "B"]);
        assert_eq!(tables.vars.values().collect::<Vec<_>>(), [" x ", ""]);
        assert_eq!(tables.pools.values().copied().collect::<Vec<_>>(), [16]);
        let secret = SecretName::new("S").unwrap();
        assert_eq!(
            tables.failed,
            Some(vec![Hook {
                workdir: Some("./w".to_owned()),
                run: "a\nb".to_owned(),
                timeout: Some(Duration::from_secs(5400)),
                secrets: vec![secret.clone(), secret],
            }])
        );
        assert_eq!(tables.recovered, Some(Vec::new()));

        let none = read("").unwrap();
        assert_eq!(none, Tables::default());
        assert_eq!(read("[notify]\n").unwrap(), Tables::default());
    }

    #[test]
    fn a_fault_is_reported_at_the_key_or_at_the_value() {
        let (setting, line, column, source) = place(read("[vars]\nB = \"a\\tb\"\n\"a\" = \"x\"\n"));
        // The entry `B` comes first in the byte order of the keys.
        assert_eq!((setting, line, column), ("vars", 2, 5));
        assert!(matches!(source, ValueError::ControlCharacter { .. }));

        let (setting, line, column, source) = place(read("[pools]\n\"Db\" = 1\n"));
        assert_eq!((setting, line, column), ("pools", 2, 1));
        assert!(matches!(source, ValueError::Name(_)));

        let (setting, line, column, source) = place(read(
            "notify = { recovered = [{ run = \"\", timeout = \"1m\" }], failed = [{ run = \"a\", timeout = \"0s\", secrets = [\"bad\"] }] }\n",
        ));
        // `failed` before `recovered`, and the timeout before the secrets.
        assert_eq!((setting, line, column), ("notify", 1, 89));
        assert_eq!(
            source,
            ValueError::ZeroTimeout {
                value: "0s".to_owned()
            }
        );
    }

    // Design review 1, finding 1: an array in the place of a table is a value of the wrong
    // type, as K6 says.
    #[test]
    fn an_array_in_the_place_of_a_table_is_refused_by_the_reader() {
        for text in [
            "notify = []\n",
            "notify = [[], []]\n",
            "notify = [[{ run = \"a\", timeout = \"1m\" }], []]\n",
            "[notify]\nfailed = [[\"a\", \"1m\"]]\n",
            "[notify]\nfailed = [[]]\n",
            "vars = [[]]\n",
            "pools = []\n",
        ] {
            assert!(
                matches!(read(text), Err(ConfigError::File { .. })),
                "{text}"
            );
        }
        match read("[notify]\nfailed = [[\"a\", \"1m\"]]\n") {
            Err(ConfigError::File { line, column, .. }) => assert_eq!((line, column), (2, 11)),
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn a_command_without_a_required_key_is_reported_at_the_line_on_which_it_starts() {
        for (text, expected, key) in [
            ("# c\n[[notify.failed]]\ntimeout = \"1m\"\n", 2, "run"),
            ("[notify]\nfailed = [{ run = \"a\" }]\n", 2, "timeout"),
        ] {
            match read(text) {
                Err(ConfigError::File { line, message, .. }) => {
                    assert_eq!(line, expected, "{text}");
                    assert!(
                        message.starts_with(&format!("missing field `{key}`")),
                        "{message}"
                    );
                }
                other => panic!("unexpected result for {text}: {other:?}"),
            }
        }
    }
}
