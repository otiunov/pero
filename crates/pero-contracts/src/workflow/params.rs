//! Workflow parameters: the type, the value and the definition of a parameter.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Serialize, Serializer};

/// The type of a workflow parameter.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ParamType {
    /// Any text.
    String,
    /// A whole number or a number with a fraction.
    Number,
    /// `true` or `false`.
    Bool,
    /// One of the texts listed in `choices`.
    Choice,
}

impl fmt::Display for ParamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ParamType::String => "string",
            ParamType::Number => "number",
            ParamType::Bool => "bool",
            ParamType::Choice => "choice",
        })
    }
}

/// The value of a workflow parameter: a JSON scalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamValue {
    /// A text.
    String(String),
    /// A number, kept as it was written: `3` and `3.0` are different values.
    Number(serde_json::Number),
    /// A boolean.
    Bool(bool),
}

impl Serialize for ParamValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            ParamValue::String(text) => serializer.serialize_str(text),
            ParamValue::Number(number) => number.serialize(serializer),
            ParamValue::Bool(flag) => serializer.serialize_bool(*flag),
        }
    }
}

struct ParamValueVisitor;

impl ParamValueVisitor {
    /// The error for a whole number that fits neither `i64` nor `u64`.
    fn out_of_range<E: de::Error>(&self, number: impl fmt::Display) -> E {
        E::custom(format_args!(
            "invalid value: integer `{number}`, expected {}",
            self as &dyn de::Expected
        ))
    }
}

impl Visitor<'_> for ParamValueVisitor {
    type Value = ParamValue;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a parameter value: a string, a number or a boolean")
    }

    fn visit_bool<E: de::Error>(self, flag: bool) -> Result<ParamValue, E> {
        Ok(ParamValue::Bool(flag))
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<ParamValue, E> {
        Ok(ParamValue::Number(number.into()))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<ParamValue, E> {
        Ok(ParamValue::Number(number.into()))
    }

    fn visit_i128<E: de::Error>(self, number: i128) -> Result<ParamValue, E> {
        if let Ok(number) = i64::try_from(number) {
            self.visit_i64(number)
        } else if let Ok(number) = u64::try_from(number) {
            self.visit_u64(number)
        } else {
            Err(self.out_of_range(number))
        }
    }

    fn visit_u128<E: de::Error>(self, number: u128) -> Result<ParamValue, E> {
        match u64::try_from(number) {
            Ok(number) => self.visit_u64(number),
            Err(_) => Err(self.out_of_range(number)),
        }
    }

    fn visit_f64<E: de::Error>(self, number: f64) -> Result<ParamValue, E> {
        match serde_json::Number::from_f64(number) {
            Some(number) => Ok(ParamValue::Number(number)),
            None => Err(E::invalid_value(de::Unexpected::Float(number), &self)),
        }
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<ParamValue, E> {
        Ok(ParamValue::String(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<ParamValue, E> {
        Ok(ParamValue::String(text))
    }
}

impl<'de> Deserialize<'de> for ParamValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<ParamValue, D::Error> {
        // The reader hands over the scalar it has; nothing is buffered.
        deserializer.deserialize_any(ParamValueVisitor)
    }
}

impl JsonSchema for ParamValue {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("ParamValue")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::workflow::ParamValue")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "The value of a workflow parameter: a string, a number or a boolean.",
            "type": ["string", "number", "boolean"],
        })
    }
}

/// Writes a value as compact JSON text, for messages.
struct AsJson<'a, T>(&'a T);

impl<T: Serialize + fmt::Debug> fmt::Display for AsJson<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match serde_json::to_string(self.0) {
            Ok(text) => f.write_str(&text),
            // Strings, numbers and booleans always have a JSON text; a message must still
            // never fail, so the debug form stands in.
            Err(_) => write!(f, "{:?}", self.0),
        }
    }
}

/// Why a value may not be given to a parameter.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParamValueError {
    /// The value is of another kind than the type of the parameter.
    #[error("the value {} does not match the parameter type {expected}", AsJson(.value))]
    WrongType {
        /// The type of the parameter.
        expected: ParamType,
        /// The value that was given.
        value: ParamValue,
    },
    /// The text is not one of the choices of a `choice` parameter.
    #[error("the value {} is not one of the choices {}", AsJson(.value), AsJson(.choices))]
    NotAChoice {
        /// The text that was given.
        value: String,
        /// The choices of the parameter.
        choices: Vec<String>,
    },
}

/// One parameter of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamDef {
    /// The type of the parameter: `string`, `number`, `bool` or `choice`. Required.
    #[serde(rename = "type")]
    pub kind: ParamType,
    /// The values that a `choice` parameter may take. Empty when absent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// The value that a run gets when nobody overrides it. Required.
    pub default: ParamValue,
    /// What the parameter is for. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl ParamDef {
    /// Whether `value` may be given to this parameter.
    ///
    /// The kind of the value must be the one of the type, and for a `choice` the text must
    /// equal one of `choices` exactly. `default` and `description` play no part.
    pub fn check_value(&self, value: &ParamValue) -> Result<(), ParamValueError> {
        match (self.kind, value) {
            (ParamType::String, ParamValue::String(_))
            | (ParamType::Number, ParamValue::Number(_))
            | (ParamType::Bool, ParamValue::Bool(_)) => Ok(()),
            (ParamType::Choice, ParamValue::String(text)) => {
                if self.choices.contains(text) {
                    Ok(())
                } else {
                    Err(ParamValueError::NotAChoice {
                        value: text.clone(),
                        choices: self.choices.clone(),
                    })
                }
            }
            (expected, value) => Err(ParamValueError::WrongType {
                expected,
                value: value.clone(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::de::IntoDeserializer;
    use serde::de::value::Error as ValueError;

    use super::*;

    const EXPECTING: &str = "expected a parameter value: a string, a number or a boolean";

    fn text(value: &str) -> ParamValue {
        ParamValue::String(value.to_owned())
    }

    fn whole(number: impl Into<serde_json::Number>) -> ParamValue {
        ParamValue::Number(number.into())
    }

    fn def(kind: ParamType, choices: &[&str]) -> ParamDef {
        ParamDef {
            kind,
            choices: choices.iter().map(ToString::to_string).collect(),
            default: ParamValue::Bool(false),
            description: None,
        }
    }

    #[test]
    fn a_type_is_written_in_lower_case() {
        for (kind, written) in [
            (ParamType::String, "\"string\""),
            (ParamType::Number, "\"number\""),
            (ParamType::Bool, "\"bool\""),
            (ParamType::Choice, "\"choice\""),
        ] {
            assert_eq!(serde_json::to_string(&kind).unwrap(), written);
            assert_eq!(format!("\"{kind}\""), written);
            assert_eq!(serde_json::from_str::<ParamType>(written).unwrap(), kind);
        }
        assert!(serde_json::from_str::<ParamType>("\"boolean\"").is_err());
        assert!(serde_json::from_str::<ParamType>("\"String\"").is_err());
    }

    #[test]
    fn a_value_is_a_json_scalar() {
        for (value, written) in [
            (text("eu"), "\"eu\""),
            (text("3"), "\"3\""),
            (ParamValue::Bool(true), "true"),
            (whole(3), "3"),
            (whole(-3), "-3"),
            (whole(u64::MAX), "18446744073709551615"),
            (whole(i64::MIN), "-9223372036854775808"),
        ] {
            assert_eq!(serde_json::to_string(&value).unwrap(), written);
            assert_eq!(
                serde_json::from_str::<ParamValue>(written).unwrap(),
                value,
                "{written}"
            );
        }
        let half = serde_json::from_str::<ParamValue>("0.5").unwrap();
        assert_eq!(serde_json::to_string(&half).unwrap(), "0.5");
        assert_ne!(
            serde_json::from_str::<ParamValue>("3").unwrap(),
            serde_json::from_str::<ParamValue>("3.0").unwrap()
        );
        for json in ["null", "[1]", "{}"] {
            let message = serde_json::from_str::<ParamValue>(json)
                .unwrap_err()
                .to_string();
            assert!(message.contains(EXPECTING), "{json}: {message}");
        }
    }

    #[test]
    fn a_value_reads_from_wide_and_floating_numbers() {
        fn read<'de, T: IntoDeserializer<'de, ValueError>>(
            value: T,
        ) -> Result<ParamValue, ValueError> {
            ParamValue::deserialize(value.into_deserializer())
        }

        assert_eq!(read(7_i128), Ok(whole(7)));
        assert_eq!(read(-7_i128), Ok(whole(-7)));
        assert_eq!(read(u128::from(u64::MAX)), Ok(whole(u64::MAX)));
        for result in [
            read(u128::from(u64::MAX) + 1),
            read(i128::from(i64::MIN) - 1),
            read(f64::NAN),
            read(f64::INFINITY),
            read(()),
        ] {
            let message = result.unwrap_err().to_string();
            assert!(message.contains(EXPECTING), "{message}");
        }
        assert!(matches!(read(1.5_f64), Ok(ParamValue::Number(n)) if n.as_f64() == Some(1.5)));
    }

    #[test]
    fn yaml_reads_scalars_and_rejects_null() {
        let read = serde_saphyr::from_str::<ParamValue>;
        assert_eq!(read("true").unwrap(), ParamValue::Bool(true));
        assert_eq!(read("3").unwrap(), whole(3));
        assert_eq!(read("eu").unwrap(), text("eu"));
        assert_eq!(read("\"3\"").unwrap(), text("3"));
        assert_eq!(read("10m").unwrap(), text("10m"));
        for yaml in ["null", "~", "[1, 2]", "{a: 1}", "18446744073709551616"] {
            let message = read(yaml).unwrap_err().to_string();
            assert!(message.contains(EXPECTING), "{yaml}: {message}");
        }
    }

    #[test]
    fn check_value_compares_the_kind_and_the_choices() {
        assert_eq!(def(ParamType::String, &[]).check_value(&text("")), Ok(()));
        assert_eq!(def(ParamType::Number, &[]).check_value(&whole(3)), Ok(()));
        assert_eq!(
            def(ParamType::Bool, &[]).check_value(&ParamValue::Bool(true)),
            Ok(())
        );
        assert_eq!(
            def(ParamType::Choice, &["eu", "us"]).check_value(&text("us")),
            Ok(())
        );
        assert_eq!(
            def(ParamType::String, &["eu"]).check_value(&text("asia")),
            Ok(())
        );
        assert_eq!(
            def(ParamType::Choice, &["eu"]).check_value(&text("EU")),
            Err(ParamValueError::NotAChoice {
                value: "EU".to_owned(),
                choices: vec!["eu".to_owned()],
            })
        );
        assert_eq!(
            def(ParamType::Choice, &["3"]).check_value(&whole(3)),
            Err(ParamValueError::WrongType {
                expected: ParamType::Choice,
                value: whole(3),
            })
        );
        assert_eq!(
            def(ParamType::Number, &[]).check_value(&text("3")),
            Err(ParamValueError::WrongType {
                expected: ParamType::Number,
                value: text("3"),
            })
        );
    }

    #[test]
    fn the_messages_hold_json_text() {
        assert_eq!(
            ParamValueError::WrongType {
                expected: ParamType::Number,
                value: text("eu"),
            }
            .to_string(),
            "the value \"eu\" does not match the parameter type number"
        );
        assert_eq!(
            ParamValueError::WrongType {
                expected: ParamType::String,
                value: whole(3),
            }
            .to_string(),
            "the value 3 does not match the parameter type string"
        );
        assert_eq!(
            ParamValueError::NotAChoice {
                value: "a\"b".to_owned(),
                choices: vec!["eu".to_owned(), "us".to_owned()],
            }
            .to_string(),
            "the value \"a\\\"b\" is not one of the choices [\"eu\",\"us\"]"
        );
    }

    #[test]
    fn the_schema_of_a_value_names_three_kinds_and_is_not_inlined() {
        let schema = serde_json::to_value(schemars::schema_for!(ParamValue)).unwrap();
        assert_eq!(
            schema["type"],
            serde_json::json!(["string", "number", "boolean"])
        );
        assert_eq!(schema["title"], "ParamValue");
        assert!(schema["description"].is_string());
        assert!(!ParamValue::inline_schema());
    }

    #[test]
    fn a_definition_requires_type_and_default_and_rejects_unknown_fields() {
        let def: ParamDef =
            serde_saphyr::from_str("type: choice\nchoices: [eu, us]\ndefault: eu\n").unwrap();
        assert_eq!(def.kind, ParamType::Choice);
        assert_eq!(def.choices, ["eu", "us"]);
        assert_eq!(def.default, text("eu"));
        assert_eq!(def.description, None);
        assert_eq!(
            serde_json::to_string(&def).unwrap(),
            r#"{"type":"choice","choices":["eu","us"],"default":"eu"}"#
        );

        // Reading does not compare the default with the type.
        assert!(serde_saphyr::from_str::<ParamDef>("type: number\ndefault: eu\n").is_ok());

        let missing = serde_saphyr::from_str::<ParamDef>("type: string\n").unwrap_err();
        assert!(missing.to_string().contains("missing field `default`"));
        let unknown =
            serde_saphyr::from_str::<ParamDef>("type: string\ndefault: a\nname: p\n").unwrap_err();
        assert!(unknown.to_string().contains("unknown field `name`"));
    }
}
