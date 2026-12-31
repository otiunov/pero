//! The documents of a run: its state, what it was started with, and its active marker.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::file::state_file;
use super::text::enum_text;
use super::who::{Actor, Trigger};
use crate::format::FormatVersion;
use crate::hash::ContentHash;
use crate::ids::{RunId, SpaceName, WorkflowName};
use crate::time::{Interval, Timestamp};

/// The status of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    /// The run waits for a free place.
    Queued,
    /// The run is in work.
    Running,
    /// A step is lost and the run waits for a person or an agent.
    NeedsAttention,
    /// The run ended and every step succeeded.
    Success,
    /// The run ended and a step failed.
    Failed,
    /// The run was cancelled.
    Cancelled,
}

enum_text!(RunStatus {
    Queued => "queued",
    Running => "running",
    NeedsAttention => "needs_attention",
    Success => "success",
    Failed => "failed",
    Cancelled => "cancelled",
});

impl RunStatus {
    /// Whether the run is over: `Success`, `Failed` or `Cancelled`.
    pub const fn is_finished(self) -> bool {
        matches!(
            self,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        )
    }
}

/// The kind of a command on a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunRequestKind {
    /// Stop the run.
    Cancel,
    /// Continue a run that needs attention.
    Resume,
}

enum_text!(RunRequestKind {
    Cancel => "cancel",
    Resume => "resume",
});

/// A command on a run that the daemon accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRequest {
    /// Which command.
    pub kind: RunRequestKind,
    /// Who sent the command.
    pub by: Actor,
    /// When the daemon accepted it.
    pub at: Timestamp,
}

/// The state of one run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunState {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The run.
    pub run_id: RunId,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// The status of the run.
    pub status: RunStatus,
    /// When the daemon created the run: the same moment as `RunContext::started_at`.
    /// `run_id.start()` is this moment cut to the second.
    pub started_at: Timestamp,
    /// When the run reached a finished status. Absent before that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    /// The cancel and resume commands the daemon accepted for this run, oldest first.
    /// A cancel request in a run that is not finished means that the run is being stopped.
    /// A resume request names who took the responsibility for running a lost step again.
    pub requests: Vec<RunRequest>,
}

state_file!(RunState, "run state");

/// What a run was started with. Written once; a step gets its path in `PERO_CONTEXT_FILE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunContext {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The run.
    pub run_id: RunId,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// The version of the accepted workflow the run started from. The first version is 1.
    pub workflow_version: u32,
    /// The hash of that workflow file.
    pub workflow_hash: ContentHash,
    /// How the run was started, with the scheduled time of a scheduled run.
    pub trigger: Trigger,
    /// Who started it: the daemon for a scheduled run, the caller otherwise.
    pub started_by: Actor,
    /// The actual start time: when the daemon created the run.
    pub started_at: Timestamp,
    /// The interval the run covers. A rerun has the interval of the run it is based on.
    pub interval: Interval,
    /// 1 for a run that is not a rerun; for a rerun, the number of the run it is based on plus 1.
    pub run_attempt: u32,
    /// The value of every parameter of the workflow, by parameter name: the default, or the
    /// value the caller gave. Values are plain JSON.
    pub params: BTreeMap<String, serde_json::Value>,
    /// The names of the parameters whose value the caller gave.
    pub overridden: BTreeSet<String>,
    /// The variables of the space as the run started, by key, without the `PERO_VAR_` prefix:
    /// those of the daemon, of the parent space and of the space itself. Never a secret.
    pub vars: BTreeMap<String, String>,
    /// The source root the run started with, as an absolute path: `source_root` of the
    /// accepted workflow record that the run was created from, with its text unchanged. A
    /// working directory that starts with `./` is relative to it, for every step of the run,
    /// whatever becomes of the record afterwards. Absent when that record had none: the run
    /// then has no source root, and the record of a later moment is never read in its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_root: Option<String>,
}

state_file!(RunContext, "run context");

/// Marks a run that is not finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActiveRunMarker {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

state_file!(ActiveRunMarker, "active run marker");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StateFile;
    use crate::state::text::assert_texts;

    fn context() -> RunContext {
        RunContext {
            format: RunContext::FORMAT,
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            workflow_version: 7,
            workflow_hash: ContentHash::of(b"abc"),
            trigger: Trigger::Manual,
            started_by: Actor::Daemon,
            started_at: "2026-12-10T03:00:02.417Z".parse().unwrap(),
            interval: Interval::new(
                "2026-12-09T03:00:00Z".parse().unwrap(),
                "2026-12-10T03:00:00Z".parse().unwrap(),
            )
            .unwrap(),
            run_attempt: 1,
            params: BTreeMap::new(),
            overridden: BTreeSet::new(),
            vars: BTreeMap::new(),
            source_root: None,
        }
    }

    #[test]
    fn the_plain_enums_have_their_texts() {
        assert_texts(RunStatus::ALL, RunStatus::as_str);
        assert_texts(RunRequestKind::ALL, RunRequestKind::as_str);
        assert_eq!(RunStatus::ALL.len(), 6);
        assert_eq!(RunStatus::NeedsAttention.to_string(), "needs_attention");
        for text in ["\"Queued\"", "\"needs attention\"", "\"\"", "5", "null"] {
            assert!(serde_json::from_str::<RunStatus>(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_run_is_finished_with_three_statuses() {
        let finished: Vec<RunStatus> = RunStatus::ALL
            .iter()
            .copied()
            .filter(|status| status.is_finished())
            .collect();
        assert_eq!(
            finished,
            [RunStatus::Success, RunStatus::Failed, RunStatus::Cancelled]
        );
    }

    #[test]
    fn the_documents_have_their_kinds() {
        assert_eq!(RunState::KIND, "run state");
        assert_eq!(RunContext::KIND, "run context");
        assert_eq!(ActiveRunMarker::KIND, "active run marker");
        assert_eq!(RunState::FORMAT, FormatVersion::V1);
        assert_eq!(context().format_version(), FormatVersion::V1);
    }

    #[test]
    fn a_run_state_leaves_out_the_end_time_and_keeps_the_empty_list() {
        let state = RunState {
            format: RunState::FORMAT,
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            status: RunStatus::Queued,
            started_at: "2026-12-10T03:00:02.417Z".parse().unwrap(),
            ended_at: None,
            requests: Vec::new(),
        };
        let json = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"queued","started_at":"2026-12-10T03:00:02.417Z","requests":[]}"#;
        assert_eq!(serde_json::to_string(&state).unwrap(), json);
        assert_eq!(RunState::from_json(json.as_bytes()).unwrap(), state);

        let with_null = json.replace(r#""requests""#, r#""ended_at":null,"requests""#);
        assert_eq!(RunState::from_json(with_null.as_bytes()).unwrap(), state);
        let without_list = json.replace(r#","requests":[]"#, "");
        assert!(RunState::from_json(without_list.as_bytes()).is_err());
        let null_list = json.replace("[]", "null");
        assert!(RunState::from_json(null_list.as_bytes()).is_err());
    }

    #[test]
    fn a_context_writes_maps_and_sets_in_key_order() {
        let mut value = context();
        for key in ["region", "limit", "full_refresh"] {
            value.params.insert(key.to_string(), serde_json::json!(key));
            value.overridden.insert(key.to_string());
            value.vars.insert(key.to_string(), String::new());
        }
        let text = String::from_utf8(value.to_json().unwrap()).unwrap();
        let positions: Vec<usize> = ["\"full_refresh\": \"", "\"limit\": \"", "\"region\": \""]
            .iter()
            .map(|name| text.find(name).unwrap())
            .collect();
        assert!(positions.is_sorted());
        assert!(text.contains("\"overridden\": [\n    \"full_refresh\",\n    \"limit\",\n"));
        assert_eq!(RunContext::from_json(text.as_bytes()).unwrap(), value);
    }

    #[test]
    fn a_context_keeps_any_json_value_as_a_parameter() {
        let mut value = context();
        let param = serde_json::json!({"l": [1, "a", null], "b": true, "n": null});
        value.params.insert("p".to_string(), param.clone());
        value
            .params
            .insert("n".to_string(), serde_json::Value::Null);
        let again = RunContext::from_json(&value.to_json().unwrap()).unwrap();
        assert_eq!(again, value);
        assert_eq!(again.params["p"], param);
    }

    #[test]
    fn a_key_that_occurs_twice_in_a_map_keeps_the_last_value() {
        let text = String::from_utf8(context().to_json().unwrap()).unwrap();
        assert!(text.contains("\"params\": {}") && text.contains("\"vars\": {}"));
        let text = text
            .replace("\"params\": {}", r#""params":{"a":1,"a":2}"#)
            .replace("\"vars\": {}", r#""vars":{"X":"1","X":"2"}"#);
        let value = RunContext::from_json(text.as_bytes()).unwrap();
        assert_eq!(value.params.len(), 1);
        assert_eq!(value.params["a"], serde_json::json!(2));
        assert_eq!(value.vars.len(), 1);
        assert_eq!(value.vars["X"], "2");
    }

    #[test]
    fn an_empty_context_writes_empty_maps_inline() {
        let text = String::from_utf8(context().to_json().unwrap()).unwrap();
        assert!(text.ends_with("  \"params\": {},\n  \"overridden\": [],\n  \"vars\": {}\n}\n"));
        assert!(text.starts_with("{\n  \"format\": 1,\n"));
    }

    #[test]
    fn a_context_writes_the_source_root_last_and_reads_it_back() {
        let mut value = context();
        value.source_root = Some("/srv/pero/spaces/team/portal".to_string());
        let bytes = value.to_json().unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(
            text.ends_with(
                "  \"vars\": {},\n  \"source_root\": \"/srv/pero/spaces/team/portal\"\n}\n"
            ),
            "{text}"
        );
        assert_eq!(RunContext::from_json(&bytes).unwrap(), value);

        let without = String::from_utf8(context().to_json().unwrap()).unwrap();
        assert!(!without.contains("source_root"));
        assert_eq!(
            RunContext::from_json(without.as_bytes()).unwrap(),
            context()
        );
    }

    #[test]
    fn a_context_reads_null_as_no_source_root_and_refuses_other_values_and_names() {
        let json = serde_json::to_value(context()).unwrap();
        let read =
            |value: &serde_json::Value| RunContext::from_json(&serde_json::to_vec(value).unwrap());

        let mut with_null = json.clone();
        with_null["source_root"] = serde_json::Value::Null;
        assert_eq!(read(&with_null).unwrap(), context());
        assert_eq!(read(&with_null).unwrap().source_root, None);

        let mut with_number = json.clone();
        with_number["source_root"] = serde_json::json!(5);
        assert!(matches!(
            read(&with_number),
            Err(crate::state::ReadError::Invalid {
                kind: "run context",
                ..
            })
        ));

        let mut near_name = json;
        near_name["sourceRoot"] = serde_json::json!("/srv/pero/spaces/team/portal");
        assert!(matches!(
            read(&near_name),
            Err(crate::state::ReadError::Invalid {
                kind: "run context",
                ..
            })
        ));
    }

    #[test]
    fn a_context_keeps_the_letter_case_of_the_source_root() {
        let root = "/Users/Alice/Src/Portal-EXPORT/\u{c4}\u{df}\u{3a9}";
        let mut value = context();
        value.source_root = Some(root.to_string());

        let line = serde_json::to_string(&value).unwrap();
        assert!(
            line.ends_with(&format!(r#""vars":{{}},"source_root":"{root}"}}"#)),
            "{line}"
        );
        let text = String::from_utf8(value.to_json().unwrap()).unwrap();
        assert!(
            text.ends_with(&format!("  \"source_root\": \"{root}\"\n}}\n")),
            "{text}"
        );

        let from_line: RunContext = serde_json::from_str(&line).unwrap();
        assert_eq!(from_line.source_root.as_deref(), Some(root));
        let from_text = RunContext::from_json(text.as_bytes()).unwrap();
        assert_eq!(from_text.source_root.as_deref(), Some(root));
        assert_eq!(from_text, value);
    }

    #[test]
    fn the_schema_of_a_document_is_a_closed_object() {
        let schema = serde_json::to_value(schemars::schema_for!(RunState)).unwrap();
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false);
        let required: Vec<&str> = schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|name| name.as_str().unwrap())
            .collect();
        assert!(required.contains(&"requests"));
        assert!(!required.contains(&"ended_at"));
        assert!(schema["properties"]["ended_at"].is_object());
        assert_eq!(schema["properties"]["format"]["minimum"], 1);
    }
}
