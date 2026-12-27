//! Names and ids: workflow names, step ids, space names and the run id.

use std::borrow::{Borrow, Cow};
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

use crate::time::{Timestamp, deserialize_text, has_shape, string_schema};

/// The longest name, in characters.
pub const MAX_NAME_LEN: usize = 64;

const NAME_PATTERN: &str = "^[a-z0-9][a-z0-9_-]{0,63}$";

/// Checks the name rule. `what` names the kind of name in messages, for example "workflow name".
///
/// A name has 1 to 64 characters, each of them one of `a` to `z`, `0` to `9`, `-` and `_`,
/// and starts with a letter or a digit.
pub fn check_name(what: &'static str, value: &str) -> Result<(), NameError> {
    if value.is_empty() {
        return Err(NameError::Empty { what });
    }
    if value.chars().count() > MAX_NAME_LEN {
        return Err(NameError::TooLong {
            what,
            value: value.to_owned(),
        });
    }
    let offending = value.chars().enumerate().find(|(position, character)| {
        let letter_or_digit = character.is_ascii_lowercase() || character.is_ascii_digit();
        let allowed_later = *position > 0 && matches!(character, '-' | '_');
        !(letter_or_digit || allowed_later)
    });
    match offending {
        Some((position, character)) => Err(NameError::InvalidCharacter {
            what,
            value: value.to_owned(),
            character,
            position,
        }),
        None => Ok(()),
    }
}

/// Why a text is not a name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    /// The text is empty.
    #[error("the {what} is empty")]
    Empty {
        /// The kind of name.
        what: &'static str,
    },
    /// The text has more than 64 characters.
    #[error("the {what} {value:?} is longer than 64 characters")]
    TooLong {
        /// The kind of name.
        what: &'static str,
        /// The whole input.
        value: String,
    },
    /// A character breaks the name rule.
    #[error(
        "the {what} {value:?} has the character {character:?} at position {position}: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit"
    )]
    InvalidCharacter {
        /// The kind of name.
        what: &'static str,
        /// The whole input.
        value: String,
        /// The first character that breaks the rule.
        character: char,
        /// Its place, counted in characters from 0.
        position: usize,
    },
}

/// Defines a name type that follows the name rule of [`check_name`].
macro_rules! name_type {
    ($(#[$doc:meta])* $name:ident, $what:literal, $expecting:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Checks the name rule and keeps exactly the given text.
            pub fn new(value: impl Into<String>) -> Result<$name, NameError> {
                let value = value.into();
                check_name($what, &value)?;
                Ok($name(value))
            }

            /// The text of the name.
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// The text of the name, without a copy.
            pub fn into_string(self) -> String {
                self.0
            }
        }

        impl FromStr for $name {
            type Err = NameError;

            fn from_str(value: &str) -> Result<$name, NameError> {
                check_name($what, value)?;
                Ok($name(value.to_owned()))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl Borrow<str> for $name {
            fn borrow(&self) -> &str {
                &self.0
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$name, D::Error> {
                deserialize_text(deserializer, $expecting)
            }
        }

        impl JsonSchema for $name {
            fn inline_schema() -> bool {
                true
            }

            fn schema_name() -> Cow<'static, str> {
                Cow::Borrowed(stringify!($name))
            }

            fn schema_id() -> Cow<'static, str> {
                Cow::Borrowed(concat!("pero_contracts::ids::", stringify!($name)))
            }

            fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
                string_schema(NAME_PATTERN)
            }
        }
    };
}

name_type!(
    /// The name of a workflow, unique within its space.
    WorkflowName,
    "workflow name",
    "a workflow name"
);

name_type!(
    /// The id of a step, unique within its workflow.
    StepId,
    "step id",
    "a step id"
);

name_type!(
    /// The name of a space.
    SpaceName,
    "space name",
    "a space name"
);

const RUN_ID_LEN: usize = 25;
const RUN_ID_TIME_LEN: usize = 19;
const RUN_ID_SUFFIX_START: usize = 21;
const SUFFIX_LEN: usize = 4;
const SUFFIX_DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const SUFFIX_BASE: u32 = 36;
/// The number of different suffixes: 36 to the power of 4.
const SUFFIX_COUNT: u32 = 1_679_616;

/// The id of a run: the UTC start time to the second, without colons, an underscore and a
/// suffix of four characters, for example `2026-12-25T03-00-00Z_k7f2`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(String);

/// The text of a timestamp with the time of day written the way a run id writes it, or back.
fn swap_time_separators(time: &str, from: char, to: char) -> String {
    time.char_indices()
        .map(|(index, character)| {
            if matches!(index, 13 | 16) && character == from {
                to
            } else {
                character
            }
        })
        .collect()
}

impl RunId {
    /// The id of a run that starts at `start`, with a suffix taken from `entropy`.
    pub fn new(start: Timestamp, entropy: u32) -> RunId {
        let mut text = swap_time_separators(&start.to_string(), ':', '-');
        text.truncate(RUN_ID_TIME_LEN);
        text.push_str("Z_");

        let mut rest = entropy % SUFFIX_COUNT;
        let mut suffix = [b'0'; SUFFIX_LEN];
        for place in suffix.iter_mut().rev() {
            let digit = usize::try_from(rest % SUFFIX_BASE).unwrap_or(0);
            *place = SUFFIX_DIGITS.get(digit).copied().unwrap_or(b'0');
            rest /= SUFFIX_BASE;
        }
        text.extend(suffix.map(char::from));
        RunId(text)
    }

    /// The start time that the first 20 characters of `text` name.
    fn parse_start(text: &str) -> Result<Timestamp, crate::time::TimestampError> {
        let time: String = text.chars().take(RUN_ID_TIME_LEN).collect();
        let mut time = swap_time_separators(&time, '-', ':');
        time.push('Z');
        time.parse()
    }

    /// The start time, to the second.
    pub fn start(&self) -> Timestamp {
        // The text was checked when the id was made, so the fallback is never taken.
        RunId::parse_start(&self.0).unwrap_or(Timestamp::UNIX_EPOCH)
    }

    /// The four characters after the underscore.
    pub fn suffix(&self) -> &str {
        self.0.get(RUN_ID_SUFFIX_START..).unwrap_or_default()
    }

    /// The whole text of the id.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for RunId {
    type Err = RunIdError;

    fn from_str(value: &str) -> Result<RunId, RunIdError> {
        let bytes = value.as_bytes();
        let well_formed = bytes.len() == RUN_ID_LEN
            && bytes
                .split_at_checked(RUN_ID_SUFFIX_START)
                .is_some_and(|(time, suffix)| {
                    has_shape(time, b"dddd-dd-ddTdd-dd-ddZ_")
                        && suffix
                            .iter()
                            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
                });
        if !well_formed {
            return Err(RunIdError::Malformed {
                value: value.to_owned(),
            });
        }
        match RunId::parse_start(value) {
            Ok(_) => Ok(RunId(value.to_owned())),
            Err(_) => Err(RunIdError::InvalidTime {
                value: value.to_owned(),
            }),
        }
    }
}

impl fmt::Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for RunId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for RunId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl Serialize for RunId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RunId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<RunId, D::Error> {
        deserialize_text(deserializer, "a run id, such as 2026-12-25T03-00-00Z_k7f2")
    }
}

impl JsonSchema for RunId {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("RunId")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::ids::RunId")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema("^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}-[0-9]{2}-[0-9]{2}Z_[a-z0-9]{4}$")
    }
}

/// Why a text is not a run id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunIdError {
    /// The text does not have the shape of a run id.
    #[error("run id {value:?} is malformed: expected the form 2026-12-25T03-00-00Z_k7f2")]
    Malformed {
        /// The whole input.
        value: String,
    },
    /// The text has the shape of a run id, but its start time is not a valid timestamp.
    #[error("run id {value:?} names a start time that does not exist or is out of range")]
    InvalidTime {
        /// The whole input.
        value: String,
    },
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    #[test]
    fn check_name_accepts_the_rule() {
        let longest = "a".repeat(64);
        for name in ["a", "0", "portal-export", "load_2", "9-_", longest.as_str()] {
            assert_eq!(check_name("workflow name", name), Ok(()), "{name}");
        }
    }

    #[test]
    fn check_name_reports_the_first_failure() {
        assert_eq!(
            check_name("step id", ""),
            Err(NameError::Empty { what: "step id" })
        );
        let too_long = "a".repeat(65);
        assert_eq!(
            check_name("step id", &too_long),
            Err(NameError::TooLong {
                what: "step id",
                value: too_long.clone()
            })
        );
        // The length is counted in characters and is checked before the characters.
        let long_and_wrong = "é".repeat(65);
        assert!(matches!(
            check_name("step id", &long_and_wrong),
            Err(NameError::TooLong { .. })
        ));
        let wide = "é".repeat(64);
        assert_eq!(
            check_name("step id", &wide),
            Err(NameError::InvalidCharacter {
                what: "step id",
                value: wide.clone(),
                character: 'é',
                position: 0
            })
        );
        for (name, character, position) in [
            ("-a", '-', 0),
            ("_a", '_', 0),
            ("Fetch", 'F', 0),
            ("fetch data", ' ', 5),
            ("éa.b", 'é', 0),
            ("aé.b", 'é', 1),
            ("aéb.c", 'é', 1),
            ("ab.c/d", '.', 2),
        ] {
            assert_eq!(
                check_name("step id", name),
                Err(NameError::InvalidCharacter {
                    what: "step id",
                    value: name.to_owned(),
                    character,
                    position
                }),
                "{name}"
            );
        }
    }

    #[test]
    fn names_keep_their_text_and_name_their_kind() {
        let name = WorkflowName::new("portal-export").unwrap();
        assert_eq!(name.as_str(), "portal-export");
        assert_eq!(name.to_string(), "portal-export");
        assert_eq!(AsRef::<str>::as_ref(&name), "portal-export");
        assert_eq!(Borrow::<str>::borrow(&name), "portal-export");
        assert_eq!("portal-export".parse::<WorkflowName>(), Ok(name.clone()));
        assert_eq!(name.into_string(), "portal-export");

        assert_eq!(
            WorkflowName::new(""),
            Err(NameError::Empty {
                what: "workflow name"
            })
        );
        assert_eq!(StepId::new(""), Err(NameError::Empty { what: "step id" }));
        assert_eq!(
            "".parse::<SpaceName>(),
            Err(NameError::Empty { what: "space name" })
        );
        assert!(StepId::new("a").unwrap() < StepId::new("b").unwrap());
    }

    #[test]
    fn names_are_checked_strings_and_map_keys() {
        let mut steps = BTreeMap::new();
        steps.insert(StepId::new("fetch").unwrap(), 1);
        steps.insert(StepId::new("load").unwrap(), 2);
        let json = serde_json::to_string(&steps).unwrap();
        assert_eq!(json, r#"{"fetch":1,"load":2}"#);
        assert_eq!(
            serde_json::from_str::<BTreeMap<StepId, i32>>(&json).unwrap(),
            steps
        );
        assert_eq!(steps.get("fetch"), Some(&1));
        assert_eq!(
            serde_saphyr::from_str::<BTreeMap<StepId, i32>>("fetch: 1\nload: 2\n").unwrap(),
            steps
        );
        assert!(serde_json::from_str::<BTreeMap<StepId, i32>>(r#"{"Fetch":1}"#).is_err());

        let error = serde_json::from_str::<StepId>("\"Fetch\"").unwrap_err();
        let typed = StepId::new("Fetch").unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
        for text in ["1", "null", "true", "[]", "{}"] {
            assert!(serde_json::from_str::<StepId>(text).is_err(), "{text}");
        }
    }

    #[test]
    fn run_id_new_writes_the_time_and_the_suffix() {
        let start = ts("2026-12-25T03:00:00.999Z");
        for (entropy, suffix) in [
            (0, "0000"),
            (35, "000z"),
            (36, "0010"),
            (942_734, "k7f2"),
            (1_679_615, "zzzz"),
            (1_679_616, "0000"),
            (u32::MAX, "41z3"),
        ] {
            let id = RunId::new(start, entropy);
            assert_eq!(id.as_str(), format!("2026-12-25T03-00-00Z_{suffix}"));
            assert_eq!(id.suffix(), suffix);
            assert_eq!(id.start(), ts("2026-12-25T03:00:00Z"));
            assert_eq!(id.as_str().parse::<RunId>(), Ok(id));
        }
        assert_eq!(
            RunId::new(Timestamp::UNIX_EPOCH, 0).as_str(),
            "1970-01-01T00-00-00Z_0000"
        );
        assert_eq!(
            RunId::new(Timestamp::MAX, 0).as_str(),
            "9998-12-31T23-59-59Z_0000"
        );
    }

    #[test]
    fn run_id_parsing_checks_the_shape_and_then_the_time() {
        let id: RunId = "2026-12-25T03-00-00Z_k7f2".parse().unwrap();
        assert_eq!(id.start(), ts("2026-12-25T03:00:00Z"));
        assert_eq!(id.suffix(), "k7f2");
        assert_eq!(id.to_string(), "2026-12-25T03-00-00Z_k7f2");

        for text in [
            "",
            "2026-12-25T03-00-00Z_k7f",
            "2026-12-25T03-00-00Z_k7f22",
            "2026-12-25T03:00:00Z_k7f2",
            "2026-12-25T03-00-00Z_K7F2",
            "2026-12-25t03-00-00Z_k7f2",
            "2026-12-25T03-00-00z_k7f2",
            "2026-12-25T03-00-00_Zk7f2",
            "2026-12-25T03-00-00Z-k7f2",
            "2026-12-25T03-00-00Z_k7-2",
            "2026-12-25T03-00-00Z_k7é",
            "ééééééééééééééééééééééééé",
        ] {
            assert_eq!(
                text.parse::<RunId>(),
                Err(RunIdError::Malformed {
                    value: text.to_owned()
                }),
                "{text:?}"
            );
        }
        for text in [
            "2026-13-25T03-00-00Z_k7f2",
            "2026-02-30T03-00-00Z_k7f2",
            "2026-12-25T24-00-00Z_k7f2",
            "2026-12-25T03-00-60Z_k7f2",
            "1969-12-31T23-59-59Z_k7f2",
            "9999-01-01T00-00-00Z_k7f2",
        ] {
            assert_eq!(
                text.parse::<RunId>(),
                Err(RunIdError::InvalidTime {
                    value: text.to_owned()
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn run_ids_sort_by_start_and_then_by_suffix() {
        let early = RunId::new(ts("2026-12-25T03:00:00Z"), 5);
        let same_second = RunId::new(ts("2026-12-25T03:00:00Z"), 6);
        let late = RunId::new(ts("2026-12-25T03:00:01Z"), 0);
        assert!(early < same_second);
        assert!(same_second < late);
    }

    #[test]
    fn run_id_is_a_checked_string_and_a_map_key() {
        let id = RunId::new(ts("2026-12-25T03:00:00Z"), 942_734);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"2026-12-25T03-00-00Z_k7f2\"");
        assert_eq!(serde_json::from_str::<RunId>(&json).unwrap(), id);

        let mut runs = BTreeMap::new();
        runs.insert(id, 1);
        let json = serde_json::to_string(&runs).unwrap();
        assert_eq!(
            serde_json::from_str::<BTreeMap<RunId, i32>>(&json).unwrap(),
            runs
        );
        assert_eq!(runs.get("2026-12-25T03-00-00Z_k7f2"), Some(&1));

        let error = serde_json::from_str::<RunId>("\"nope\"").unwrap_err();
        let typed = "nope".parse::<RunId>().unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
    }

    #[test]
    fn schemas_hold_the_patterns() {
        for schema in [
            serde_json::to_value(schemars::schema_for!(WorkflowName)).unwrap(),
            serde_json::to_value(schemars::schema_for!(StepId)).unwrap(),
            serde_json::to_value(schemars::schema_for!(SpaceName)).unwrap(),
        ] {
            assert_eq!(schema["type"], "string");
            assert_eq!(schema["pattern"], NAME_PATTERN);
        }
        let run_id = serde_json::to_value(schemars::schema_for!(RunId)).unwrap();
        assert_eq!(run_id["title"], "RunId");
        assert_eq!(run_id["type"], "string");
    }
}
