//! The documents the daemon keeps per workflow: the last scheduled interval, the paused
//! state, the accepted workflow record and the audit record.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::file::state_file;
use super::text::enum_text;
use super::who::{Actor, Trigger};
use crate::format::FormatVersion;
use crate::hash::ContentHash;
use crate::ids::{RunId, SpaceName, WorkflowName};
use crate::time::{Interval, Timestamp};

/// The last interval that the schedule of a workflow produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LastInterval {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// Its end is the last scheduled time.
    pub interval: Interval,
}

state_file!(LastInterval, "last interval");

/// The pause or the resume that a caller asked for. No file means: the default of the space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PausedState {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// `true` after a pause, `false` after a resume.
    pub paused: bool,
    /// When the pause or the resume was accepted.
    pub changed_at: Timestamp,
    /// Who asked for it.
    pub changed_by: Actor,
}

state_file!(PausedState, "paused state");

/// Through what a workflow was accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AcceptedThrough {
    /// `pero apply`.
    Apply,
    /// A reload of a folder-managed space: the reload command or the periodic check.
    Reload,
    /// The definition built into the binary, for the system space.
    BuiltIn,
}

enum_text!(AcceptedThrough {
    Apply => "apply",
    Reload => "reload",
    BuiltIn => "built_in",
});

/// What the daemon keeps next to the accepted copy of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AcceptedWorkflow {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// The workflow version: 1 for the first accepted file, one more for every accepted
    /// file with a new hash.
    pub version: u32,
    /// The hash of the accepted file.
    pub hash: ContentHash,
    /// When the workflow was accepted.
    pub accepted_at: Timestamp,
    /// The caller of `pero apply` or of the reload command; the daemon for the periodic
    /// check and for a built-in definition.
    pub accepted_by: Actor,
    /// Through what it was accepted.
    pub through: AcceptedThrough,
    /// The root of the source the workflow came from, as an absolute path: the clone of a
    /// folder-managed space, or the clone path that `pero apply` sent. A working directory
    /// that starts with `./` is relative to it. Absent when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_root: Option<String>,
    /// The file the accepted copy was read from, as an absolute path. Present only when the
    /// workflow came from a file of a folder-managed space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_file: Option<String>,
}

state_file!(AcceptedWorkflow, "accepted workflow");

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AuditEvent {
    /// A run was started.
    RunStarted {
        /// The run.
        run_id: RunId,
        /// How it was started.
        trigger: Trigger,
    },
    /// A workflow file was accepted as the version `version`.
    WorkflowAccepted {
        /// The version the file got.
        version: u32,
        /// The hash of the file.
        hash: ContentHash,
        /// Through what it was accepted.
        through: AcceptedThrough,
    },
    /// A workflow was deleted. `version` is its last accepted version.
    WorkflowDeleted {
        /// The last accepted version.
        version: u32,
    },
}

/// One entry of the audit trail of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditRecord {
    /// The format version of the file.
    pub format: FormatVersion,
    /// When it happened.
    pub at: Timestamp,
    /// Who did it.
    pub by: Actor,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// What happened.
    pub event: AuditEvent,
}

state_file!(AuditRecord, "audit record");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StateFile;
    use crate::state::text::assert_texts;

    fn record(event: AuditEvent) -> AuditRecord {
        AuditRecord {
            format: AuditRecord::FORMAT,
            at: "2026-12-08T14:00:00Z".parse().unwrap(),
            by: Actor::Daemon,
            space: "sandbox".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            event,
        }
    }

    #[test]
    fn the_plain_enum_has_its_texts_and_the_documents_their_kinds() {
        assert_texts(AcceptedThrough::ALL, AcceptedThrough::as_str);
        assert_eq!(AcceptedThrough::ALL.len(), 3);
        assert_eq!(LastInterval::KIND, "last interval");
        assert_eq!(PausedState::KIND, "paused state");
        assert_eq!(AcceptedWorkflow::KIND, "accepted workflow");
        assert_eq!(AuditRecord::KIND, "audit record");
    }

    #[test]
    fn an_audit_event_is_written_and_read_by_variant() {
        let cases = [
            (
                AuditEvent::RunStarted {
                    run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
                    trigger: Trigger::Manual,
                },
                r#"{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"manual"}}"#,
            ),
            (
                AuditEvent::WorkflowAccepted {
                    version: 3,
                    hash: ContentHash::of(b"abc"),
                    through: AcceptedThrough::Apply,
                },
                r#"{"kind":"workflow_accepted","version":3,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","through":"apply"}"#,
            ),
            (
                AuditEvent::WorkflowDeleted { version: 3 },
                r#"{"kind":"workflow_deleted","version":3}"#,
            ),
        ];
        for (value, json) in cases {
            assert_eq!(serde_json::to_string(&value).unwrap(), json);
            assert_eq!(serde_json::from_str::<AuditEvent>(json).unwrap(), value);
            let document = record(value);
            assert_eq!(
                AuditRecord::from_json(&document.to_json().unwrap()).unwrap(),
                document
            );
        }
        for json in [
            r#"{"kind":"workflow_deleted","version":3,"hash":"x"}"#,
            r#"{"kind":"workflow_deleted"}"#,
            r#"{"kind":"paused"}"#,
            r#"{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"manual","x":1}}"#,
        ] {
            assert!(serde_json::from_str::<AuditEvent>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn an_accepted_workflow_leaves_out_the_source_when_there_is_none() {
        let accepted = AcceptedWorkflow {
            format: AcceptedWorkflow::FORMAT,
            space: "system".parse().unwrap(),
            workflow: "prune".parse().unwrap(),
            version: 1,
            hash: ContentHash::of(b"abc"),
            accepted_at: "2026-12-08T14:00:00Z".parse().unwrap(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::BuiltIn,
            source_root: None,
            source_file: None,
        };
        let json = r#"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"#;
        assert_eq!(serde_json::to_string(&accepted).unwrap(), json);
        assert_eq!(
            AcceptedWorkflow::from_json(json.as_bytes()).unwrap(),
            accepted
        );
        let wrong = json.replace(r#""version":1"#, r#""version":"1""#);
        assert!(AcceptedWorkflow::from_json(wrong.as_bytes()).is_err());
    }

    #[test]
    fn a_paused_state_and_a_last_interval_read_back() {
        let paused = PausedState {
            format: PausedState::FORMAT,
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            paused: true,
            changed_at: "2026-12-10T09:30:00Z".parse().unwrap(),
            changed_by: Actor::User {
                name: "alice".to_string(),
            },
        };
        let bytes = paused.to_json().unwrap();
        assert_eq!(PausedState::from_json(&bytes).unwrap(), paused);
        let text = String::from_utf8(bytes).unwrap();
        let wrong = text.replace("true", "\"yes\"");
        assert!(PausedState::from_json(wrong.as_bytes()).is_err());

        let last = LastInterval {
            format: LastInterval::FORMAT,
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            interval: Interval::new(
                "2026-12-09T03:00:00Z".parse().unwrap(),
                "2026-12-10T03:00:00Z".parse().unwrap(),
            )
            .unwrap(),
        };
        let text = String::from_utf8(last.to_json().unwrap()).unwrap();
        assert!(text.contains(
            "  \"interval\": {\n    \"start\": \"2026-12-09T03:00:00.000Z\",\n    \"end\": \"2026-12-10T03:00:00.000Z\"\n  }\n}\n"
        ));
        assert_eq!(LastInterval::from_json(text.as_bytes()).unwrap(), last);
    }
}
