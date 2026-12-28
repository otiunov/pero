//! Who did something, and how a run was started.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::ids::{RunId, StepId};
use crate::time::Timestamp;

// The readers of the enums with a tag go through a private copy whose variants all have
// braces. The derived reader of a variant without braces ignores members next to the tag,
// also with `deny_unknown_fields`; the reader of a variant with braces rejects them.

/// Who did something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Actor {
    /// The daemon itself: the schedule, the periodic check of the workflow folders, the
    /// built-in system workflows.
    Daemon,
    /// A caller of the API. `name` is the name of the identity that the authentication
    /// interface returned: in the first version the operating system user on the socket.
    User {
        /// The name of the identity.
        name: String,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ActorRepr {
    Daemon {},
    User { name: String },
}

impl<'de> Deserialize<'de> for Actor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Actor, D::Error> {
        Ok(match ActorRepr::deserialize(deserializer)? {
            ActorRepr::Daemon {} => Actor::Daemon,
            ActorRepr::User { name } => Actor::User { name },
        })
    }
}

/// How a run was started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// By the schedule. `scheduled_for` is the scheduled time, which is the end of the interval.
    Schedule {
        /// The scheduled time.
        scheduled_for: Timestamp,
    },
    /// By the start command of a caller.
    Manual,
    /// By the rerun command: based on the run `based_on`, from the step `from_step` on.
    Rerun {
        /// The run that the rerun is based on.
        based_on: RunId,
        /// The first step that runs again.
        from_step: StepId,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum TriggerRepr {
    Schedule { scheduled_for: Timestamp },
    Manual {},
    Rerun { based_on: RunId, from_step: StepId },
}

impl<'de> Deserialize<'de> for Trigger {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Trigger, D::Error> {
        Ok(match TriggerRepr::deserialize(deserializer)? {
            TriggerRepr::Schedule { scheduled_for } => Trigger::Schedule { scheduled_for },
            TriggerRepr::Manual {} => Trigger::Manual,
            TriggerRepr::Rerun {
                based_on,
                from_step,
            } => Trigger::Rerun {
                based_on,
                from_step,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected<T: serde::de::DeserializeOwned + std::fmt::Debug>(json: &str) {
        if let Ok(value) = serde_json::from_str::<T>(json) {
            panic!("{json} was read as {value:?}");
        }
    }

    #[test]
    fn an_actor_is_an_object_with_kind_first() {
        let user = Actor::User {
            name: "alice".to_string(),
        };
        assert_eq!(
            serde_json::to_string(&Actor::Daemon).unwrap(),
            r#"{"kind":"daemon"}"#
        );
        assert_eq!(
            serde_json::to_string(&user).unwrap(),
            r#"{"kind":"user","name":"alice"}"#
        );
        assert_eq!(
            serde_json::from_str::<Actor>(r#"{"name":"alice","kind":"user"}"#).unwrap(),
            user
        );
        assert_eq!(
            serde_json::from_str::<Actor>(r#"{"kind":"daemon"}"#).unwrap(),
            Actor::Daemon
        );
    }

    #[test]
    fn an_actor_reads_exactly_the_members_of_its_variant() {
        for json in [
            r#"{"kind":"daemon","name":"x"}"#,
            r#"{"kind":"token","name":"x"}"#,
            r#"{"kind":"Daemon"}"#,
            r#"{"kind":1}"#,
            r#"{"name":"x"}"#,
            r#"{"kind":"user"}"#,
            r#"{"kind":"user","name":"x","extra":1}"#,
            r#"{"kind":"user","name":"x","name":"y"}"#,
            r#"{"kind":"user","name":5}"#,
            r#""daemon""#,
            "1",
            "null",
        ] {
            rejected::<Actor>(json);
        }
    }

    #[test]
    fn a_trigger_is_written_and_read_by_variant() {
        let schedule = Trigger::Schedule {
            scheduled_for: "2026-12-10T03:00:00Z".parse().unwrap(),
        };
        let rerun = Trigger::Rerun {
            based_on: "2026-12-09T03-00-01Z_ab12".parse().unwrap(),
            from_step: "transform".parse().unwrap(),
        };
        let cases = [
            (
                schedule,
                r#"{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"}"#,
            ),
            (Trigger::Manual, r#"{"kind":"manual"}"#),
            (
                rerun,
                r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"}"#,
            ),
        ];
        for (value, json) in cases {
            assert_eq!(serde_json::to_string(&value).unwrap(), json);
            assert_eq!(serde_json::from_str::<Trigger>(json).unwrap(), value);
        }
    }

    #[test]
    fn a_trigger_reads_exactly_the_members_of_its_variant() {
        for json in [
            r#"{"kind":"manual","scheduled_for":"2026-12-10T03:00:00Z"}"#,
            r#"{"kind":"schedule"}"#,
            r#"{"kind":"run_after"}"#,
            r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12"}"#,
        ] {
            rejected::<Trigger>(json);
        }
        let error = serde_json::from_str::<Trigger>(
            r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"on_failure.0"}"#,
        )
        .unwrap_err();
        assert!(error.to_string().contains("the step id \"on_failure.0\""));
    }

    #[test]
    fn the_schema_has_one_closed_object_per_variant() {
        let schema = serde_json::to_value(schemars::schema_for!(Actor)).unwrap();
        let variants = schema["oneOf"].as_array().unwrap();
        assert_eq!(variants.len(), 2);
        for (variant, kind) in variants.iter().zip(["daemon", "user"]) {
            assert_eq!(variant["type"], "object");
            assert_eq!(variant["additionalProperties"], false);
            assert_eq!(variant["properties"]["kind"]["const"], kind);
        }
    }
}
