//! The names a workflow file uses next to the base ones: pools, parameters, variables and
//! secrets.

use std::borrow::{Borrow, Cow};
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

use crate::ids::{MAX_NAME_LEN, NameError, check_name};
use crate::time::{deserialize_text, string_schema};

const POOL_NAME_PATTERN: &str = "^[a-z0-9][a-z0-9_-]{0,63}$";
const PARAM_NAME_PATTERN: &str = "^[a-z][a-z0-9_]{0,63}$";
const ENV_NAME_PATTERN: &str = "^[A-Z][A-Z0-9_]{0,63}$";

/// Why a text is not a parameter name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParamNameError {
    /// The text is empty.
    #[error("the parameter name is empty")]
    Empty,
    /// The text has more than 64 characters.
    #[error("the parameter name {value:?} is longer than 64 characters")]
    TooLong {
        /// The whole input.
        value: String,
    },
    /// A character breaks the rule.
    #[error(
        "the parameter name {value:?} has the character {character:?} at position {position}: a parameter name is made of a to z, 0 to 9 and '_', and starts with a letter"
    )]
    InvalidCharacter {
        /// The whole input.
        value: String,
        /// The first character that breaks the rule.
        character: char,
        /// Its place, counted in characters from 0.
        position: usize,
    },
}

/// Why a text is not a variable name or a secret name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EnvNameError {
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
    /// A character breaks the rule.
    #[error(
        "the {what} {value:?} has the character {character:?} at position {position}: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter"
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

/// What is wrong with a text as a name made of letters, digits and `_`.
enum Fault {
    Empty,
    TooLong,
    Character { character: char, position: usize },
}

/// Checks the shape that parameter, variable and secret names share: 1 to 64 characters,
/// each a letter accepted by `is_letter`, a digit or `_`, the first one a letter.
fn check_shape(value: &str, is_letter: fn(&char) -> bool) -> Result<(), Fault> {
    if value.is_empty() {
        return Err(Fault::Empty);
    }
    if value.chars().count() > MAX_NAME_LEN {
        return Err(Fault::TooLong);
    }
    let offending = value.chars().enumerate().find(|(position, character)| {
        let allowed_later = *position > 0 && (character.is_ascii_digit() || *character == '_');
        !(is_letter(character) || allowed_later)
    });
    match offending {
        Some((position, character)) => Err(Fault::Character {
            character,
            position,
        }),
        None => Ok(()),
    }
}

fn check_param_name(value: &str) -> Result<(), ParamNameError> {
    check_shape(value, char::is_ascii_lowercase).map_err(|fault| match fault {
        Fault::Empty => ParamNameError::Empty,
        Fault::TooLong => ParamNameError::TooLong {
            value: value.to_owned(),
        },
        Fault::Character {
            character,
            position,
        } => ParamNameError::InvalidCharacter {
            value: value.to_owned(),
            character,
            position,
        },
    })
}

fn check_env_name(what: &'static str, value: &str) -> Result<(), EnvNameError> {
    check_shape(value, char::is_ascii_uppercase).map_err(|fault| match fault {
        Fault::Empty => EnvNameError::Empty { what },
        Fault::TooLong => EnvNameError::TooLong {
            what,
            value: value.to_owned(),
        },
        Fault::Character {
            character,
            position,
        } => EnvNameError::InvalidCharacter {
            what,
            value: value.to_owned(),
            character,
            position,
        },
    })
}

fn check_pool_name(value: &str) -> Result<(), NameError> {
    check_name("pool name", value)
}

fn check_var_name(value: &str) -> Result<(), EnvNameError> {
    check_env_name("variable name", value)
}

fn check_secret_name(value: &str) -> Result<(), EnvNameError> {
    check_env_name("secret name", value)
}

/// Defines a name type that keeps exactly the text that passed `$check`.
macro_rules! workflow_name_type {
    ($(#[$doc:meta])* $name:ident, $error:ty, $check:path, $pattern:expr, $expecting:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Checks the rule of the name and keeps exactly the given text.
            pub fn new(value: impl Into<String>) -> Result<$name, $error> {
                let value = value.into();
                $check(&value)?;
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
            type Err = $error;

            fn from_str(value: &str) -> Result<$name, $error> {
                $check(value)?;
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
                Cow::Borrowed(concat!("pero_contracts::workflow::", stringify!($name)))
            }

            fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
                string_schema($pattern)
            }
        }
    };
}

workflow_name_type!(
    /// The name of a pool, as a step names it and as the space settings define it.
    ///
    /// It follows the base name rule: 1 to 64 characters from `a` to `z`, `0` to `9`, `-`
    /// and `_`, starting with a letter or a digit.
    PoolName,
    NameError,
    check_pool_name,
    POOL_NAME_PATTERN,
    "a pool name"
);

workflow_name_type!(
    /// The name of a workflow parameter: 1 to 64 characters from `a` to `z`, `0` to `9` and
    /// `_`, starting with a letter.
    ParamName,
    ParamNameError,
    check_param_name,
    PARAM_NAME_PATTERN,
    "a parameter name"
);

workflow_name_type!(
    /// The name of a space variable: 1 to 64 characters from `A` to `Z`, `0` to `9` and `_`,
    /// starting with a letter.
    VarName,
    EnvNameError,
    check_var_name,
    ENV_NAME_PATTERN,
    "a variable name"
);

workflow_name_type!(
    /// The name of a secret: 1 to 64 characters from `A` to `Z`, `0` to `9` and `_`, starting
    /// with a letter.
    SecretName,
    EnvNameError,
    check_secret_name,
    ENV_NAME_PATTERN,
    "a secret name"
);

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn a_pool_name_follows_the_base_rule() {
        assert_eq!(PoolName::new("browsers").unwrap().as_str(), "browsers");
        assert_eq!("0-a_b".parse::<PoolName>().unwrap().to_string(), "0-a_b");
        assert_eq!(
            PoolName::new(""),
            Err(NameError::Empty { what: "pool name" })
        );
        assert_eq!(
            PoolName::new("Browsers"),
            Err(NameError::InvalidCharacter {
                what: "pool name",
                value: "Browsers".to_owned(),
                character: 'B',
                position: 0,
            })
        );
    }

    #[test]
    fn a_parameter_name_is_lower_case_and_starts_with_a_letter() {
        for good in ["a", "full_refresh", "a1", "a_", &"a".repeat(64)] {
            assert_eq!(ParamName::new(good).unwrap().as_str(), good);
        }
        assert_eq!(ParamName::new(""), Err(ParamNameError::Empty));
        let long = "a".repeat(65);
        assert_eq!(
            ParamName::new(long.clone()),
            Err(ParamNameError::TooLong { value: long })
        );
        for (bad, character, position) in [
            ("_a", '_', 0),
            ("1a", '1', 0),
            ("aB", 'B', 1),
            ("a-b", '-', 1),
            ("ab\n", '\n', 2),
            ("aé", 'é', 1),
        ] {
            assert_eq!(
                bad.parse::<ParamName>(),
                Err(ParamNameError::InvalidCharacter {
                    value: bad.to_owned(),
                    character,
                    position,
                }),
                "{bad:?}"
            );
        }
    }

    /// Case 76: every ASCII character, alone and in second place, for the four name types.
    ///
    /// The expected alphabets are written out here and do not use the checks of the code.
    #[test]
    fn the_ascii_table_of_the_four_name_types() {
        const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
        const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        const DIGITS: &str = "0123456789";

        /// Runs one name type over the 128 characters and returns how many were accepted
        /// alone and in second place.
        fn run(
            what: &str,
            first: char,
            alone: &[&str],
            second: &[&str],
            accepts: fn(&str) -> bool,
            offending: fn(&str) -> Option<(char, usize)>,
        ) -> (usize, usize) {
            let mut accepted = (0, 0);
            for code in 0u8..=127 {
                let character = char::from(code);

                let text = character.to_string();
                let expected = alone.iter().any(|set| set.contains(character));
                assert_eq!(accepts(&text), expected, "{what}: {text:?} alone");
                if expected {
                    accepted.0 += 1;
                } else {
                    assert_eq!(offending(&text), Some((character, 0)), "{what}: {text:?}");
                }

                let text = format!("{first}{character}");
                let expected = second.iter().any(|set| set.contains(character));
                assert_eq!(accepts(&text), expected, "{what}: {text:?}");
                if expected {
                    accepted.1 += 1;
                } else {
                    assert_eq!(offending(&text), Some((character, 1)), "{what}: {text:?}");
                }
            }
            accepted
        }

        fn base_offender<T>(result: Result<T, NameError>) -> Option<(char, usize)> {
            match result {
                Err(NameError::InvalidCharacter {
                    character,
                    position,
                    ..
                }) => Some((character, position)),
                _ => None,
            }
        }

        fn env_offender<T>(result: Result<T, EnvNameError>) -> Option<(char, usize)> {
            match result {
                Err(EnvNameError::InvalidCharacter {
                    character,
                    position,
                    ..
                }) => Some((character, position)),
                _ => None,
            }
        }

        assert_eq!(
            run(
                "PoolName",
                'a',
                &[LOWER, DIGITS],
                &[LOWER, DIGITS, "_-"],
                |text| PoolName::new(text).is_ok(),
                |text| base_offender(PoolName::new(text)),
            ),
            (36, 38)
        );
        assert_eq!(
            run(
                "ParamName",
                'a',
                &[LOWER],
                &[LOWER, DIGITS, "_"],
                |text| ParamName::new(text).is_ok(),
                |text| match ParamName::new(text) {
                    Err(ParamNameError::InvalidCharacter {
                        character,
                        position,
                        ..
                    }) => Some((character, position)),
                    _ => None,
                },
            ),
            (26, 37)
        );
        assert_eq!(
            run(
                "VarName",
                'A',
                &[UPPER],
                &[UPPER, DIGITS, "_"],
                |text| VarName::new(text).is_ok(),
                |text| env_offender(VarName::new(text)),
            ),
            (26, 37)
        );
        assert_eq!(
            run(
                "SecretName",
                'A',
                &[UPPER],
                &[UPPER, DIGITS, "_"],
                |text| SecretName::new(text).is_ok(),
                |text| env_offender(SecretName::new(text)),
            ),
            (26, 37)
        );
    }

    #[test]
    fn length_is_counted_in_characters_before_the_characters_are_checked() {
        let sixty_four = "é".repeat(64);
        assert!(matches!(
            ParamName::new(sixty_four),
            Err(ParamNameError::InvalidCharacter { position: 0, .. })
        ));
        let sixty_five = "é".repeat(65);
        assert!(matches!(
            VarName::new(sixty_five),
            Err(EnvNameError::TooLong {
                what: "variable name",
                ..
            })
        ));
    }

    #[test]
    fn variable_and_secret_names_are_upper_case_and_say_what_they_are() {
        assert_eq!(
            VarName::new("PORTAL_API_URL").unwrap().as_str(),
            "PORTAL_API_URL"
        );
        assert_eq!(SecretName::new("A1_").unwrap().into_string(), "A1_");
        assert_eq!(
            VarName::new(""),
            Err(EnvNameError::Empty {
                what: "variable name"
            })
        );
        let error = SecretName::new("portal").unwrap_err();
        assert_eq!(
            error,
            EnvNameError::InvalidCharacter {
                what: "secret name",
                value: "portal".to_owned(),
                character: 'p',
                position: 0,
            }
        );
        assert_eq!(
            error.to_string(),
            "the secret name \"portal\" has the character 'p' at position 0: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter"
        );
        assert!(matches!(
            "_A".parse::<VarName>(),
            Err(EnvNameError::InvalidCharacter { position: 0, .. })
        ));
    }

    #[test]
    fn the_messages_of_a_parameter_name_error() {
        assert_eq!(
            ParamNameError::Empty.to_string(),
            "the parameter name is empty"
        );
        assert_eq!(
            ParamName::new("Region").unwrap_err().to_string(),
            "the parameter name \"Region\" has the character 'R' at position 0: a parameter name is made of a to z, 0 to 9 and '_', and starts with a letter"
        );
    }

    #[test]
    fn json_reads_one_checked_string_and_names_work_as_map_keys() {
        assert_eq!(
            serde_json::to_string(&ParamName::new("region").unwrap()).unwrap(),
            "\"region\""
        );
        let error = serde_json::from_str::<SecretName>("\"portal\"").unwrap_err();
        assert!(error.to_string().contains("the secret name \"portal\""));
        for text in ["1", "true", "null", "[]", "{}"] {
            assert!(serde_json::from_str::<VarName>(text).is_err(), "{text}");
        }

        let map: BTreeMap<ParamName, u32> = serde_json::from_str(r#"{"region":1,"a":2}"#).unwrap();
        assert_eq!(map.get("region"), Some(&1));
        assert_eq!(
            serde_json::to_string(&map).unwrap(),
            r#"{"a":2,"region":1}"#
        );
        assert!(serde_json::from_str::<BTreeMap<ParamName, u32>>(r#"{"Region":1}"#).is_err());

        let yaml: BTreeMap<ParamName, u32> = serde_saphyr::from_str("region: 1\na: 2\n").unwrap();
        assert_eq!(yaml, map);
    }

    #[test]
    fn the_schema_is_a_string_with_the_pattern() {
        let schema = serde_json::to_value(schemars::schema_for!(VarName)).unwrap();
        assert_eq!(schema["type"], "string");
        assert_eq!(schema["pattern"], ENV_NAME_PATTERN);
        assert_eq!(schema["title"], "VarName");
        assert!(PoolName::inline_schema());
    }
}
