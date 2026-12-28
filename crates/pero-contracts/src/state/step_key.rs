//! The key of a command of a run: a step, or a command of a hook or of a notification.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::text::enum_text;
use crate::ids::{NameError, StepId};
use crate::time::{deserialize_text, string_schema};

/// The pattern of the text of a step key: a step id, or a list, a dot and a position.
const STEP_KEY_PATTERN: &str = r"^([a-z0-9][a-z0-9_-]{0,63}|(on_success|on_failure|always|notify_failed|notify_recovered)\.(0|[1-9][0-9]{0,9}))$";

/// A list of commands of a workflow that is not its list of steps: one of the three hooks,
/// or one of the two notification events of the first version.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CommandList {
    /// The hook that runs after a successful run.
    OnSuccess,
    /// The hook that runs after a failure.
    OnFailure,
    /// The hook that runs at the end of every run.
    Always,
    /// The notification that the workflow failed.
    NotifyFailed,
    /// The notification that the workflow recovered.
    NotifyRecovered,
}

enum_text!(CommandList {
    OnSuccess => "on_success",
    OnFailure => "on_failure",
    Always => "always",
    NotifyFailed => "notify_failed",
    NotifyRecovered => "notify_recovered",
});

impl CommandList {
    /// The list with this text.
    fn from_text(text: &str) -> Option<CommandList> {
        Some(match text {
            "on_success" => CommandList::OnSuccess,
            "on_failure" => CommandList::OnFailure,
            "always" => CommandList::Always,
            "notify_failed" => CommandList::NotifyFailed,
            "notify_recovered" => CommandList::NotifyRecovered,
            _ => return None,
        })
    }
}

/// Which command of a run a step state or a step result describes.
///
/// Its text is the step id, such as `fetch`, or the text of the list, a dot and the position
/// in decimal, such as `on_failure.0`. Keys order with every step before every entry, steps
/// by id, and entries by list and then by position as a number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepKey {
    /// A step of the workflow.
    Step(StepId),
    /// The command at position `index`, counted from 0, of a hook or of a notification event.
    /// For a notification the position is that in the list that ran: the default of the
    /// space extended or replaced by the workflow.
    Entry {
        /// The hook or the notification event.
        list: CommandList,
        /// The position of the command in the list, counted from 0.
        index: u32,
    },
}

impl StepKey {
    /// The step id, when the key names a step.
    pub fn as_step(&self) -> Option<&StepId> {
        match self {
            StepKey::Step(id) => Some(id),
            StepKey::Entry { .. } => None,
        }
    }
}

impl From<StepId> for StepKey {
    fn from(id: StepId) -> StepKey {
        StepKey::Step(id)
    }
}

/// The position that the text after the dot names: `0`, or one to ten ASCII digits that do
/// not start with `0` and fit a `u32`.
fn parse_index(text: &str) -> Option<u32> {
    let canonical = text == "0" || !text.starts_with('0');
    let digits = !text.is_empty() && text.len() <= 10 && text.bytes().all(|b| b.is_ascii_digit());
    if canonical && digits {
        text.parse().ok()
    } else {
        None
    }
}

impl FromStr for StepKey {
    type Err = StepKeyError;

    fn from_str(text: &str) -> Result<StepKey, StepKeyError> {
        let Some((list, index)) = text.split_once('.') else {
            return StepId::new(text)
                .map(StepKey::Step)
                .map_err(StepKeyError::Step);
        };
        match (CommandList::from_text(list), parse_index(index)) {
            (Some(list), Some(index)) => Ok(StepKey::Entry { list, index }),
            _ => Err(StepKeyError::Malformed {
                value: text.to_owned(),
            }),
        }
    }
}

impl fmt::Display for StepKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepKey::Step(id) => f.write_str(id.as_str()),
            StepKey::Entry { list, index } => write!(f, "{list}.{index}"),
        }
    }
}

impl Serialize for StepKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for StepKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<StepKey, D::Error> {
        deserialize_text(
            deserializer,
            "a step key, such as fetch or on_failure.0, as a string",
        )
    }
}

impl JsonSchema for StepKey {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("StepKey")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::state::StepKey")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(STEP_KEY_PATTERN)
    }
}

/// Why a text is not a step key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepKeyError {
    /// The text has no dot and is not a step id.
    #[error(transparent)]
    Step(NameError),
    /// The text has a dot and is not a list, a dot and a position.
    #[error(
        "step key {value:?} is malformed: expected a step id, or one of on_success, on_failure, always, notify_failed and notify_recovered followed by a dot and a position, such as on_failure.0"
    )]
    Malformed {
        /// The text.
        value: String,
    },
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::state::text::assert_texts;

    fn step(id: &str) -> StepKey {
        StepKey::Step(StepId::new(id).unwrap())
    }

    fn entry(list: CommandList, index: u32) -> StepKey {
        StepKey::Entry { list, index }
    }

    #[test]
    fn the_lists_have_their_texts() {
        assert_texts(CommandList::ALL, CommandList::as_str);
        assert_eq!(CommandList::ALL.len(), 5);
        for list in CommandList::ALL {
            assert_eq!(CommandList::from_text(list.as_str()), Some(*list));
        }
        assert_eq!(CommandList::from_text("ON_FAILURE"), None);
    }

    #[test]
    fn a_text_without_a_dot_is_a_step() {
        assert_eq!("fetch".parse(), Ok(step("fetch")));
        assert_eq!("always".parse(), Ok(step("always")));
        assert_eq!("on_failure".parse(), Ok(step("on_failure")));
        assert_eq!(
            "".parse::<StepKey>(),
            Err(StepKeyError::Step(NameError::Empty { what: "step id" }))
        );
        assert!(matches!(
            "Fetch".parse::<StepKey>(),
            Err(StepKeyError::Step(NameError::InvalidCharacter { .. }))
        ));
    }

    #[test]
    fn a_list_a_dot_and_a_position_is_an_entry() {
        assert_eq!("on_failure.0".parse(), Ok(entry(CommandList::OnFailure, 0)));
        assert_eq!(
            "notify_recovered.12".parse(),
            Ok(entry(CommandList::NotifyRecovered, 12))
        );
        assert_eq!(
            "always.4294967295".parse(),
            Ok(entry(CommandList::Always, u32::MAX))
        );
    }

    #[test]
    fn other_texts_with_a_dot_are_malformed() {
        for text in [
            "on_failure.",
            "on_failure.01",
            "on_failure.00",
            "on_failure.4294967296",
            "on_failure.99999999999",
            "on_failure.-1",
            "on_failure.+1",
            "on_failure.x",
            "on_failure.1.2",
            "on_failure. 1",
            "on_failure.0 ",
            "fetch.0",
            ".0",
            ".",
            "a.b",
            "ON_FAILURE.0",
            "notify.failed.0",
            "on_failure.\u{ff11}",
        ] {
            assert_eq!(
                text.parse::<StepKey>(),
                Err(StepKeyError::Malformed {
                    value: text.to_owned()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn the_text_parses_back_and_the_errors_print() {
        for key in [
            step("fetch"),
            entry(CommandList::OnSuccess, 0),
            entry(CommandList::NotifyFailed, 7),
        ] {
            assert_eq!(key.to_string().parse(), Ok(key.clone()));
        }
        let id = StepId::new("fetch").unwrap();
        assert_eq!(StepKey::from(id.clone()), step("fetch"));
        assert_eq!(step("fetch").as_step(), Some(&id));
        assert_eq!(entry(CommandList::Always, 1).as_step(), None);

        let empty = "".parse::<StepKey>().unwrap_err();
        assert_eq!(empty.to_string(), "the step id is empty");
        let malformed = "a.b".parse::<StepKey>().unwrap_err();
        assert!(
            malformed
                .to_string()
                .starts_with("step key \"a.b\" is malformed: expected a step id, or one of")
        );
    }

    #[test]
    fn keys_order_steps_first_then_by_list_and_position() {
        let ordered = [
            step("a"),
            step("z"),
            entry(CommandList::OnSuccess, 5),
            entry(CommandList::OnFailure, 2),
            entry(CommandList::OnFailure, 10),
            entry(CommandList::Always, 0),
            entry(CommandList::NotifyFailed, 0),
            entry(CommandList::NotifyRecovered, 0),
        ];
        let mut sorted = ordered.to_vec();
        sorted.reverse();
        sorted.sort();
        assert_eq!(sorted, ordered);
    }

    #[test]
    fn json_is_one_checked_string_and_works_as_a_map_key() {
        let key = entry(CommandList::OnFailure, 0);
        assert_eq!(serde_json::to_string(&key).unwrap(), r#""on_failure.0""#);
        assert_eq!(
            serde_json::from_str::<StepKey>(r#""on_failure.0""#).unwrap(),
            key
        );
        let error = serde_json::from_str::<StepKey>(r#""on_failure.x""#).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("step key \"on_failure.x\" is malformed")
        );
        for json in ["1", "true", "null", "[]", "{}"] {
            assert!(serde_json::from_str::<StepKey>(json).is_err(), "{json}");
        }

        let map = BTreeMap::from([
            (entry(CommandList::OnFailure, 10), 1),
            (entry(CommandList::OnFailure, 2), 2),
            (step("fetch"), 3),
        ]);
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(json, r#"{"fetch":3,"on_failure.2":2,"on_failure.10":1}"#);
        assert_eq!(
            serde_json::from_str::<BTreeMap<StepKey, i32>>(&json).unwrap(),
            map
        );
        assert!(serde_json::from_str::<BTreeMap<StepKey, i32>>(r#"{"a.b":1}"#).is_err());
    }

    #[test]
    fn the_schema_is_a_string_with_the_pattern() {
        let schema = serde_json::to_value(schemars::schema_for!(StepKey)).unwrap();
        assert_eq!(schema["type"], "string");
        assert_eq!(schema["pattern"], STEP_KEY_PATTERN);
    }
}
