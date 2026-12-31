//! The documents of one command of a run: the step state and the step result.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use super::file::state_file;
use super::step_key::StepKey;
use super::text::enum_text;
use crate::format::FormatVersion;
use crate::ids::{RunId, StepId};
use crate::time::Timestamp;

/// The status of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    /// The step has not started.
    Waiting,
    /// An attempt runs.
    Running,
    /// The step succeeded.
    Success,
    /// The step failed and has no attempt left.
    Failed,
    /// The condition of the step was not met. Nothing in the first version sets it.
    Skipped,
    /// The step did not run; `StepState::not_run` says why.
    NotRun,
    /// An attempt failed and the next one is due at `StepState::retry_at`.
    WaitingForRetry,
    /// The process is gone and left no step result.
    Lost,
    /// The step did not run in this run: it reuses the output of an earlier run.
    Reused,
}

enum_text!(StepStatus {
    Waiting => "waiting",
    Running => "running",
    Success => "success",
    Failed => "failed",
    Skipped => "skipped",
    NotRun => "not_run",
    WaitingForRetry => "waiting_for_retry",
    Lost => "lost",
    Reused => "reused",
});

/// Why an attempt failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FailureReason {
    /// The command exited with a code other than 0.
    ExitCode,
    /// A signal ended the command, and neither the timeout nor a stop request sent it.
    Signal,
    /// The timeout of the step passed and the command was stopped.
    Timeout,
    /// The command exited with 0 and the result check failed.
    CheckFailed,
    /// The command was stopped on request: a cancel of the run.
    Stopped,
    /// The command could not be started.
    StartFailed,
    /// The process is gone and left no step result.
    Lost,
}

enum_text!(FailureReason {
    ExitCode => "exit_code",
    Signal => "signal",
    Timeout => "timeout",
    CheckFailed => "check_failed",
    Stopped => "stopped",
    StartFailed => "start_failed",
    Lost => "lost",
});

/// Why a step has the status `NotRun`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NotRunReason {
    /// A step that this step needs, directly or through other steps, failed. `step` is the
    /// step that failed.
    StepFailed {
        /// The step that failed.
        step: StepId,
    },
    /// The run was cancelled before the step started.
    Cancelled,
}

// Read through a private copy whose variants all have braces, so that a member next to the
// tag of `cancelled` is rejected: see the note in `who.rs`.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum NotRunReasonRepr {
    StepFailed { step: StepId },
    Cancelled {},
}

impl<'de> Deserialize<'de> for NotRunReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<NotRunReason, D::Error> {
        Ok(match NotRunReasonRepr::deserialize(deserializer)? {
            NotRunReasonRepr::StepFailed { step } => NotRunReason::StepFailed { step },
            NotRunReasonRepr::Cancelled {} => NotRunReason::Cancelled,
        })
    }
}

/// A process that can be found again after a restart of the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessRef {
    /// The process id.
    pub pid: u32,
    /// The start of the process as the platform module gives it, as text. It is opaque:
    /// the text is kept as it is and is not checked, and two values are only compared for
    /// equality, on the machine that wrote them.
    pub start: String,
}

/// What an attempt was started with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Invocation {
    /// The exact command, as it is given to `sh`.
    pub command: String,
    /// The working directory the step resolved to, as an absolute path.
    pub workdir: String,
    /// The host name of the machine.
    pub machine: String,
    /// Every environment variable given to the command whose value is not a secret.
    pub env: BTreeMap<String, String>,
}

/// One attempt to run the command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    /// 1 for the first attempt of the step in this run, then 2, 3 and so on.
    pub number: u32,
    /// When the daemon started the attempt.
    pub started_at: Timestamp,
    /// When the attempt ended; for a lost attempt, when the daemon found it lost.
    /// Absent while the attempt runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    /// The exit code, when the command exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// The number of the signal, when a signal ended the command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// Why the attempt failed. Absent while it runs and when it succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FailureReason>,
    /// One line that says more about the failure, for example which check failed or why the
    /// command could not be started. Never a secret value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The process the daemon started for the attempt. It stays after the attempt ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<ProcessRef>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: the log stops
    /// before the end of the output, and the rest of the output is in no log. The daemon
    /// copies it from `StepResult::log_stop` when it records the end of the attempt. Absent
    /// while the attempt runs, for an attempt that ended without a step result, and when the
    /// wrapper did not give the log up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_stop: Option<LogStopCause>,
}

/// The state of one command of a run: a step, or a command of a hook or of a notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepState {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The run.
    pub run_id: RunId,
    /// The command of the run.
    pub step: StepKey,
    /// The status of the step.
    pub status: StepStatus,
    /// Present with the status `NotRun`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_run: Option<NotRunReason>,
    /// Present with the status `Reused`: the run whose step folder holds the output that
    /// this step reuses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reused_from: Option<RunId>,
    /// Present with the status `WaitingForRetry`: when the next attempt is due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<Timestamp>,
    /// What the latest attempt was started with. Absent until the first attempt starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invocation: Option<Invocation>,
    /// The attempts, oldest first. Only the last one can be without `ended_at`.
    /// For a command of a hook or of a notification, every start of the command within the
    /// run is one attempt.
    pub attempts: Vec<Attempt>,
}

state_file!(StepState, "step state");

/// How the command ended, as the wrapper saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Exit {
    /// The command exited with this code.
    Exited {
        /// The exit code.
        code: i32,
    },
    /// The signal with this number ended the command.
    Signaled {
        /// The number of the signal.
        signal: i32,
    },
    /// The wrapper could not start the command. `error` says why, in one line.
    NotStarted {
        /// Why the command could not be started.
        error: String,
    },
}

/// Why the wrapper stopped the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StopCause {
    /// The timeout of the step passed.
    Timeout,
    /// The daemon asked the wrapper to stop the command.
    Requested,
}

enum_text!(StopCause {
    Timeout => "timeout",
    Requested => "requested",
});

/// Why the wrapper gave up the log of an attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LogStopCause {
    /// A write to the log failed, for example on a full disk.
    WriteFailed,
}

enum_text!(LogStopCause { WriteFailed => "write_failed" });

/// What the wrapper reports about one attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepResult {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The run.
    pub run_id: RunId,
    /// The command of the run.
    pub step: StepKey,
    /// The number of the attempt: `Attempt::number`.
    pub attempt: u32,
    /// When the wrapper started the command, or tried to.
    pub started_at: Timestamp,
    /// When the command had ended.
    pub ended_at: Timestamp,
    /// How the command ended.
    pub exit: Exit,
    /// Present when the wrapper stopped the command: it sent the termination signal and,
    /// after the wait, killed the process group. Absent when the command ended by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopCause>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: from then on
    /// it wrote nothing more to the log, so the log stops before the end of the output and
    /// the rest of the output is in no log. Absent when the wrapper did not give the log up,
    /// and when the attempt has no log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_stop: Option<LogStopCause>,
}

state_file!(StepResult, "step result");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::text::assert_texts;
    use crate::state::{CommandList, StateFile};

    const STATE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"on_failure.0","status":"failed","invocation":{"command":"./quarantine_files.sh","workdir":"/srv/pero/apps/hooks","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:23:00.500Z","signal":9,"reason":"timeout","detail":"the timeout of 10m passed","process":{"pid":5003,"start":"linux:2b0e8f6c:8484051"}}]}"#;

    fn state() -> StepState {
        StepState {
            format: StepState::FORMAT,
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
            step: StepKey::Entry {
                list: CommandList::OnFailure,
                index: 0,
            },
            status: StepStatus::Failed,
            not_run: None,
            reused_from: None,
            retry_at: None,
            invocation: Some(Invocation {
                command: "./quarantine_files.sh".to_string(),
                workdir: "/srv/pero/apps/hooks".to_string(),
                machine: "etl-1".to_string(),
                env: BTreeMap::new(),
            }),
            attempts: vec![Attempt {
                number: 1,
                started_at: "2026-12-10T03:12:00Z".parse().unwrap(),
                ended_at: Some("2026-12-10T03:23:00.500Z".parse().unwrap()),
                exit_code: None,
                signal: Some(9),
                reason: Some(FailureReason::Timeout),
                detail: Some("the timeout of 10m passed".to_string()),
                process: Some(ProcessRef {
                    pid: 5003,
                    start: "linux:2b0e8f6c:8484051".to_string(),
                }),
                log_stop: None,
            }],
        }
    }

    /// The attempt of `state()` with the member `log_stop`, and its text.
    fn given_up() -> (Attempt, String) {
        let mut attempt = state().attempts.remove(0);
        attempt.log_stop = Some(LogStopCause::WriteFailed);
        let text = serde_json::to_string(&attempt).unwrap();
        (attempt, text)
    }

    #[test]
    fn an_attempt_writes_the_log_stop_last_and_reads_it_back() {
        let (attempt, text) = given_up();
        assert!(
            text.ends_with(r#""start":"linux:2b0e8f6c:8484051"},"log_stop":"write_failed"}"#),
            "{text}"
        );
        assert_eq!(text.matches("log_stop").count(), 1);
        assert_eq!(serde_json::from_str::<Attempt>(&text).unwrap(), attempt);

        // Without a process it is still the last member.
        let bare = Attempt {
            process: None,
            ..attempt
        };
        let text = serde_json::to_string(&bare).unwrap();
        assert!(
            text.ends_with(r#""detail":"the timeout of 10m passed","log_stop":"write_failed"}"#),
            "{text}"
        );
        assert_eq!(serde_json::from_str::<Attempt>(&text).unwrap(), bare);

        // Without the member the text is that of before.
        assert!(!STATE.contains("log_stop"));
        assert_eq!(state().attempts[0].log_stop, None);
    }

    #[test]
    fn the_log_stop_of_an_attempt_is_read_strictly() {
        let (attempt, text) = given_up();
        let member = r#""log_stop":"write_failed""#;
        assert_eq!(text.matches(member).count(), 1);

        let absent =
            serde_json::from_str::<Attempt>(&text.replacen(member, r#""log_stop":null"#, 1))
                .unwrap();
        assert_eq!(absent.log_stop, None);
        assert_eq!(
            Attempt {
                log_stop: Some(LogStopCause::WriteFailed),
                ..absent
            },
            attempt
        );

        for to in [
            r#""log_stop":"capped""#,
            r#""log_stop":5"#,
            r#""log_stop":"write_failed","log_stop":"write_failed""#,
            r#""log_stop":null,"log_stop":"write_failed""#,
            r#""log_stopped":"write_failed""#,
        ] {
            rejected::<Attempt>(&text.replacen(member, to, 1));
        }
    }

    fn rejected<T: serde::de::DeserializeOwned + std::fmt::Debug>(json: &str) {
        if let Ok(value) = serde_json::from_str::<T>(json) {
            panic!("{json} was read as {value:?}");
        }
    }

    #[test]
    fn a_key_that_occurs_twice_in_env_keeps_the_last_value() {
        assert!(STATE.contains(r#""env":{}"#));
        let text = STATE.replace(r#""env":{}"#, r#""env":{"X":"1","X":"2"}"#);
        let value = StepState::from_json(text.as_bytes()).unwrap();
        let env = value.invocation.unwrap().env;
        assert_eq!(env.len(), 1);
        assert_eq!(env["X"], "2");
    }

    #[test]
    fn the_plain_enums_have_their_texts() {
        assert_texts(StepStatus::ALL, StepStatus::as_str);
        assert_texts(FailureReason::ALL, FailureReason::as_str);
        assert_texts(StopCause::ALL, StopCause::as_str);
        assert_texts(LogStopCause::ALL, LogStopCause::as_str);
        assert_eq!(StepStatus::ALL.len(), 9);
        assert_eq!(FailureReason::ALL.len(), 7);
        assert_eq!(StopCause::ALL.len(), 2);
        assert_eq!(LogStopCause::ALL.len(), 1);
        const TEXT: &str = LogStopCause::WriteFailed.as_str();
        assert_eq!(TEXT, "write_failed");
    }

    #[test]
    fn a_step_state_is_written_in_the_declared_order_and_reads_back() {
        assert_eq!(serde_json::to_string(&state()).unwrap(), STATE);
        assert_eq!(StepState::from_json(STATE.as_bytes()).unwrap(), state());
        assert_eq!(
            StepState::from_json(&state().to_json().unwrap()).unwrap(),
            state()
        );
        assert_eq!(StepState::KIND, "step state");
        assert_eq!(StepResult::KIND, "step result");
    }

    #[test]
    fn a_step_state_is_read_strictly_at_every_level() {
        for (from, to) in [
            (r#""env":{}"#, r#""env":{},"extra":1"#),
            (r#""pid":5003"#, r#""pid":5003,"extra":1"#),
            (r#""number":1"#, r#""number":1,"extra":1"#),
            (r#""number":1"#, r#""number":1.0"#),
            (r#""number":1"#, r#""number":-1"#),
            (r#""number":1"#, r#""number":4294967296"#),
            (r#""signal":9"#, r#""signal":2147483648"#),
            (r#""pid":5003"#, r#""pid":"5003""#),
            (r#""start":"linux:2b0e8f6c:8484051""#, r#""start":8484051"#),
            (r#""start":"linux:2b0e8f6c:8484051""#, r#""start":null"#),
            (r#""env":{}"#, r#""env":null"#),
            (r#""env":{}"#, r#""env":{"X":1}"#),
            (r#""status":"failed""#, r#""status":"Failed""#),
            (r#""step":"on_failure.0""#, r#""step":"on_failure.x""#),
            (r#","attempts":["#, r#","other":["#),
        ] {
            assert_eq!(STATE.matches(from).count(), 1, "{from}");
            let changed = STATE.replacen(from, to, 1);
            assert!(StepState::from_json(changed.as_bytes()).is_err(), "{to}");
        }
    }

    #[test]
    fn the_start_of_a_process_is_kept_as_it_is() {
        for start in ["", "  x  ", "démarrage"] {
            let process = ProcessRef {
                pid: 0,
                start: start.to_string(),
            };
            let json = serde_json::to_string(&process).unwrap();
            assert_eq!(serde_json::from_str::<ProcessRef>(&json).unwrap(), process);
        }
        rejected::<ProcessRef>(r#"{"pid":1}"#);
        rejected::<ProcessRef>(r#"{"pid":1,"start":true}"#);
    }

    #[test]
    fn the_reason_of_a_step_that_did_not_run_is_read_strictly() {
        let failed = NotRunReason::StepFailed {
            step: "fetch".parse().unwrap(),
        };
        assert_eq!(
            serde_json::to_string(&failed).unwrap(),
            r#"{"kind":"step_failed","step":"fetch"}"#
        );
        assert_eq!(
            serde_json::from_str::<NotRunReason>(r#"{"step":"fetch","kind":"step_failed"}"#)
                .unwrap(),
            failed
        );
        assert_eq!(
            serde_json::to_string(&NotRunReason::Cancelled).unwrap(),
            r#"{"kind":"cancelled"}"#
        );
        assert_eq!(
            serde_json::from_str::<NotRunReason>(r#"{"kind":"cancelled"}"#).unwrap(),
            NotRunReason::Cancelled
        );
        rejected::<NotRunReason>(r#"{"kind":"cancelled","step":"a"}"#);
        rejected::<NotRunReason>(r#"{"kind":"step_failed"}"#);
        rejected::<NotRunReason>(r#""cancelled""#);
    }

    #[test]
    fn an_exit_is_written_and_read_by_variant() {
        let cases = [
            (Exit::Exited { code: 0 }, r#"{"kind":"exited","code":0}"#),
            (
                Exit::Signaled { signal: 9 },
                r#"{"kind":"signaled","signal":9}"#,
            ),
            (
                Exit::NotStarted {
                    error: "No such file or directory (os error 2)".to_string(),
                },
                r#"{"kind":"not_started","error":"No such file or directory (os error 2)"}"#,
            ),
        ];
        for (value, json) in cases {
            assert_eq!(serde_json::to_string(&value).unwrap(), json);
            assert_eq!(serde_json::from_str::<Exit>(json).unwrap(), value);
        }
        assert_eq!(
            serde_json::from_str::<Exit>(r#"{"kind":"exited","code":-2147483648}"#).unwrap(),
            Exit::Exited { code: i32::MIN }
        );
        rejected::<Exit>(r#"{"kind":"exited","code":0,"signal":9}"#);
        rejected::<Exit>(r#"{"kind":"exited","code":2147483648}"#);
        rejected::<Exit>(r#"{"kind":"exited","code":1.5}"#);
        rejected::<Exit>(r#"{"kind":"exited"}"#);
        rejected::<Exit>(r#"{"code":0}"#);
    }

    #[test]
    fn a_step_result_leaves_out_the_stop_cause() {
        let result = StepResult {
            format: StepResult::FORMAT,
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
            step: "fetch".parse().unwrap(),
            attempt: 1,
            started_at: "2026-12-10T03:01:05.300Z".parse().unwrap(),
            ended_at: "2026-12-10T03:11:06Z".parse().unwrap(),
            exit: Exit::Exited { code: 0 },
            stop: None,
            log_stop: None,
        };
        let json = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0}}"#;
        assert_eq!(serde_json::to_string(&result).unwrap(), json);
        assert_eq!(StepResult::from_json(json.as_bytes()).unwrap(), result);

        let stopped = StepResult {
            stop: Some(StopCause::Requested),
            ..result
        };
        let text = String::from_utf8(stopped.to_json().unwrap()).unwrap();
        assert!(text.ends_with("  },\n  \"stop\": \"requested\"\n}\n"));

        let given_up = StepResult {
            log_stop: Some(LogStopCause::WriteFailed),
            ..stopped
        };
        let bytes = given_up.to_json().unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(
            text.ends_with(
                "  },\n  \"stop\": \"requested\",\n  \"log_stop\": \"write_failed\"\n}\n"
            )
        );
        assert_eq!(StepResult::from_json(&bytes).unwrap(), given_up);
    }

    #[test]
    fn a_step_result_with_the_log_stop_twice_is_not_read() {
        let once = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0},"log_stop":"write_failed"}"#;
        assert_eq!(
            StepResult::from_json(once.as_bytes()).unwrap().log_stop,
            Some(LogStopCause::WriteFailed)
        );
        for first in [r#""write_failed""#, "null"] {
            let twice = once.replacen(
                r#""log_stop":"#,
                &format!(r#""log_stop":{first},"log_stop":"#),
                1,
            );
            assert_eq!(twice.matches("log_stop").count(), 2);
            assert!(StepResult::from_json(twice.as_bytes()).is_err(), "{twice}");
        }
    }

    #[test]
    fn the_schemas_are_closed_and_inline_the_step_key() {
        let state = serde_json::to_value(schemars::schema_for!(StepState)).unwrap();
        assert_eq!(state["additionalProperties"], false);
        assert_eq!(state["properties"]["step"]["type"], "string");
        assert!(state["properties"]["step"]["pattern"].is_string());

        let process = serde_json::to_value(schemars::schema_for!(ProcessRef)).unwrap();
        assert_eq!(process["properties"]["start"]["type"], "string");
        assert!(process["properties"]["start"].get("pattern").is_none());

        let result = serde_json::to_value(schemars::schema_for!(StepResult)).unwrap();
        assert!(result["properties"]["log_stop"].is_object());
        let required = result["required"].as_array().unwrap();
        assert!(required.iter().any(|name| name == "exit"));
        assert!(!required.iter().any(|name| name == "log_stop"));

        let exit = serde_json::to_value(schemars::schema_for!(Exit)).unwrap();
        let variants = exit["oneOf"].as_array().unwrap();
        assert_eq!(variants.len(), 3);
        for variant in variants {
            assert_eq!(variant["additionalProperties"], false);
        }
    }
}
