//! The workflow file, format 1: the types a file is read into, and what an absent field means.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::de::{Deserialize, Deserializer, Error as _};

use super::names::{ParamName, PoolName, SecretName, VarName};
use super::params::ParamDef;
use crate::{Duration, FormatVersion, StepId, WorkflowName};

/// The format version of a workflow file that this version of Pero reads.
pub const WORKFLOW_FORMAT: FormatVersion = FormatVersion::V1;

/// How long a step has to finish after the termination signal, when it sets no `grace`.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(60);

/// Reads the `format` field: a format version that this version of Pero reads.
fn deserialize_format<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<FormatVersion, D::Error> {
    let format = FormatVersion::deserialize(deserializer)?;
    format
        .check_supported(WORKFLOW_FORMAT)
        .map_err(D::Error::custom)?;
    Ok(format)
}

/// A workflow: what one YAML file defines.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// The version of the file format. Required, and must be `1`.
    #[serde(deserialize_with = "deserialize_format")]
    #[schemars(extend("maximum" = 1))]
    pub format: FormatVersion,
    /// The name of the workflow, unique within its space. Required.
    pub name: WorkflowName,
    /// What the workflow does, for people and agents. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The space variables that the workflow needs. The preflight check verifies that each
    /// exists. When absent, the workflow needs none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vars: Vec<VarName>,
    /// The parameters of the workflow, by name. A step receives each as the environment
    /// variable `PERO_PARAM_` plus the name in upper case. When absent, there are none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<ParamName, ParamDef>,
    /// When the workflow runs by itself. When absent, it runs only when it is started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    /// Parallel runs of this workflow. When absent, one run at a time, and an extra run is
    /// skipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concurrency: Option<Concurrency>,
    /// Settings for all steps. When absent, the built-in defaults apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<Defaults>,
    /// The steps of the workflow. Required.
    pub steps: Vec<Step>,
    /// Commands run after a run that succeeded. When absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_success: Vec<Hook>,
    /// Commands run after a run that failed. When absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_failure: Vec<Hook>,
    /// Commands run after every run. When absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub always: Vec<Hook>,
    /// Notifications, sent on a change of state. When absent, the default notifications of
    /// the space apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<Notify>,
}

impl Workflow {
    /// How many runs of the workflow may be in progress at once: `concurrency.max_runs`, or 1.
    pub fn max_runs(&self) -> NonZeroU32 {
        self.concurrency
            .as_ref()
            .and_then(|concurrency| concurrency.max_runs)
            .unwrap_or(NonZeroU32::MIN)
    }

    /// What happens to a run that is due while `max_runs` runs are in progress:
    /// `concurrency.on_overlap`, or [`OnOverlap::Skip`].
    pub fn on_overlap(&self) -> OnOverlap {
        self.concurrency
            .as_ref()
            .and_then(|concurrency| concurrency.on_overlap)
            .unwrap_or(OnOverlap::Skip)
    }

    /// How the `notify` block relates to the default notifications of the space:
    /// `notify.mode`, or [`NotifyMode::Extend`].
    pub fn notify_mode(&self) -> NotifyMode {
        self.notify
            .as_ref()
            .and_then(|notify| notify.mode)
            .unwrap_or(NotifyMode::Extend)
    }

    /// The settings of `step` with `defaults` and the built-in defaults applied.
    ///
    /// Every setting resolves by itself: the value of the step, then the one of `defaults`,
    /// then the built-in default. Only the two arguments are used: `step` need not be one of
    /// `self.steps`.
    pub fn step_settings(&self, step: &Step) -> StepSettings {
        let defaults = self.defaults.as_ref();
        let own = step.retries;
        let shared = defaults.and_then(|defaults| defaults.retries);
        StepSettings {
            timeout: step
                .timeout
                .or_else(|| defaults.and_then(|defaults| defaults.timeout)),
            attempts: own
                .and_then(|retries| retries.attempts)
                .or_else(|| shared.and_then(|retries| retries.attempts))
                .unwrap_or(NonZeroU32::MIN),
            delay: own
                .and_then(|retries| retries.delay)
                .or_else(|| shared.and_then(|retries| retries.delay))
                .unwrap_or(Duration::ZERO),
            backoff: own
                .and_then(|retries| retries.backoff)
                .or_else(|| shared.and_then(|retries| retries.backoff))
                .unwrap_or(NonZeroU32::MIN),
            grace: step.grace.unwrap_or(DEFAULT_GRACE),
            safe_to_restart: step.safe_to_restart.unwrap_or(false),
        }
    }

    /// The timeout of a hook or notification command with `defaults` applied: its own, then
    /// `defaults.timeout`, then `None`.
    pub fn hook_timeout(&self, hook: &Hook) -> Option<Duration> {
        hook.timeout
            .or_else(|| self.defaults.as_ref().and_then(|defaults| defaults.timeout))
    }
}

/// When a workflow runs by itself.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// A cron expression. Required.
    pub cron: String,
    /// The time zone in which the expression is read. When absent, the zone of the space, or
    /// UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Whether the schedule is on. It is not the pause, which is kept outside the file. When
    /// absent, `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl Schedule {
    /// Whether the schedule is on: `enabled`, or `true` when the field is absent.
    pub fn is_enabled(&self) -> bool {
        self.enabled.unwrap_or(true)
    }
}

/// Parallel runs of one workflow.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Concurrency {
    /// How many runs of the workflow may be in progress at once: a whole number from 1. When
    /// absent, `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub max_runs: Option<NonZeroU32>,
    /// What happens to a run that is due while `max_runs` runs are in progress: `skip` or
    /// `queue`. When absent, `skip`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_overlap: Option<OnOverlap>,
}

/// What happens to a run that is due while the allowed number of runs is in progress.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum OnOverlap {
    /// The run is skipped.
    Skip,
    /// The run waits in a queue of one.
    Queue,
}

/// Settings for all steps of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    /// The timeout of every step, hook command and notification command that sets none, as
    /// a duration such as `30s`, `10m`, `3h` or `1d`. When absent, each sets its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<Duration>,
    /// The retry settings of every step that does not set them. When absent, the built-in
    /// defaults apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<Retries>,
}

/// Retry settings, in `defaults` and in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Retries {
    /// How many times the command may run in all, the first run included: a whole number
    /// from 1, where `1` means no retry. When absent, `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub attempts: Option<NonZeroU32>,
    /// The wait before the second attempt, as a duration such as `30s`. When absent, `0s`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay: Option<Duration>,
    /// The multiplier that grows the delay from one retry to the next: a whole number from
    /// 1. When absent, `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub backoff: Option<NonZeroU32>,
}

/// One step of a workflow: a command run through `sh`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// The id of the step, unique in the workflow. Required.
    pub id: StepId,
    /// The steps that must succeed before this one starts. When absent, it depends on no
    /// step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<StepId>,
    /// The working directory: relative to the apps root, or to the workflow's own source
    /// when it starts with `./`. When absent, the apps root itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workdir: Option<String>,
    /// The command, run through `sh`. Required.
    pub run: String,
    /// After this time the step is stopped and counts as failed, as a duration such as
    /// `30s`, `10m`, `3h` or `1d`. When absent, `defaults.timeout`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<Duration>,
    /// The retry settings of this step. Each field that is set here wins over
    /// `defaults.retries`. When absent, `defaults.retries`, field by field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<Retries>,
    /// How long the step has to finish after the termination signal, before its process
    /// group is killed, as a duration. When absent, `60s`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grace: Option<Duration>,
    /// The secrets that the step receives. When absent, it receives none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secrets: Vec<SecretName>,
    /// The pool of the step. The pool and its limit are defined in the space settings. When
    /// absent, no pool: only the global limit applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<PoolName>,
    /// A command that only `pero check` runs, to test what the step needs. When absent, no
    /// probe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe: Option<String>,
    /// The result check. When absent, the result is not checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<ResultCheck>,
    /// Whether the daemon may run the step again by itself when the step was lost. When
    /// absent, `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safe_to_restart: Option<bool>,
}

/// The result check of a step: a file the step must have written, and the schema it must
/// match.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResultCheck {
    /// The file that the step must have written, relative to its output folder. Required.
    pub file: String,
    /// The JSON Schema that the file must match, relative to the working directory of the
    /// step. Required.
    pub schema: String,
}

/// One command of a hook or of a notification event.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    /// The working directory, as for a step. When absent, the apps root itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workdir: Option<String>,
    /// The command, run through `sh`. Required.
    pub run: String,
    /// After this time the command is stopped, as a duration such as `30s` or `5m`. When
    /// absent, `defaults.timeout`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<Duration>,
    /// The secrets that the command receives. When absent, it receives none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secrets: Vec<SecretName>,
}

/// Notifications, sent on a change of state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Notify {
    /// Whether the commands below are added to the default notifications of the space
    /// (`extend`) or take their place (`replace`). When absent, `extend`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<NotifyMode>,
    /// Commands run on the first failure, not on the failures that follow it. When absent,
    /// none of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<Hook>,
    /// Commands run once, when the workflow succeeds again after a failure. When absent,
    /// none of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recovered: Vec<Hook>,
}

/// How the `notify` block of a workflow relates to the default notifications of the space.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum NotifyMode {
    /// The commands are added to the default notifications of the space.
    Extend,
    /// The commands take the place of the default notifications of the space.
    Replace,
}

/// The settings of one step after `defaults` and the built-in defaults were applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepSettings {
    /// The timeout; `None` when neither the step nor `defaults` sets one.
    pub timeout: Option<Duration>,
    /// How many times the command may run in all, the first run included.
    pub attempts: NonZeroU32,
    /// The wait before the second attempt.
    pub delay: Duration,
    /// The multiplier that grows the delay from one retry to the next.
    pub backoff: NonZeroU32,
    /// How long the step has to finish after the termination signal.
    pub grace: Duration,
    /// Whether the daemon may run the step again by itself when the step was lost.
    pub safe_to_restart: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: &str = "format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n";

    fn read(text: &str) -> Workflow {
        match serde_saphyr::from_str(text) {
            Ok(workflow) => workflow,
            Err(error) => panic!("the document does not read: {error}\n{text}"),
        }
    }

    fn error(text: &str) -> String {
        match serde_saphyr::from_str::<Workflow>(text) {
            Ok(_) => panic!("the document reads:\n{text}"),
            Err(error) => error.to_string(),
        }
    }

    fn with(lines: &str) -> String {
        format!("{MIN}{lines}")
    }

    fn nz(number: u32) -> NonZeroU32 {
        NonZeroU32::new(number).unwrap()
    }

    fn secs(number: u64) -> Duration {
        Duration::from_secs(number)
    }

    #[test]
    fn the_smallest_document_reads_and_fills_in_nothing() {
        let workflow = read(MIN);
        let step = Step {
            id: "a".parse().unwrap(),
            needs: Vec::new(),
            workdir: None,
            run: "echo".to_owned(),
            timeout: None,
            retries: None,
            grace: None,
            secrets: Vec::new(),
            pool: None,
            probe: None,
            check: None,
            safe_to_restart: None,
        };
        assert_eq!(
            workflow,
            Workflow {
                format: WORKFLOW_FORMAT,
                name: "w".parse().unwrap(),
                description: None,
                vars: Vec::new(),
                params: BTreeMap::new(),
                schedule: None,
                concurrency: None,
                defaults: None,
                steps: vec![step],
                on_success: Vec::new(),
                on_failure: Vec::new(),
                always: Vec::new(),
                notify: None,
            }
        );
        assert_eq!(
            serde_json::to_string(&workflow).unwrap(),
            r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}"#
        );
    }

    #[test]
    fn a_full_document_reads_and_its_json_form_reads_back() {
        let text = "\
format: 1
name: portal-export
description: Daily export
vars: [PORTAL_API_URL]
params:
  region: {type: choice, choices: [eu, us], default: eu}
schedule: {cron: \"0 3 * * *\", timezone: Europe/Warsaw, enabled: false}
concurrency: {max_runs: 2, on_overlap: queue}
defaults:
  timeout: 600s
  retries: {attempts: 3, delay: 30s, backoff: 2}
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
    check: {file: result.json, schema: schemas/fetch.schema.json}
  - id: scrape
    needs: [fetch]
    run: npx scrape-agent
    timeout: 30m
    retries: {attempts: 1}
    grace: 2m
    pool: browsers
    safe_to_restart: true
on_success: [{run: ./archive.sh}]
on_failure: [{run: ./quarantine.sh}]
always: [{run: ./cleanup.sh, timeout: 5m}]
notify:
  mode: replace
  failed: [{workdir: hooks, run: ./slack.sh, secrets: [SLACK_WEBHOOK]}]
  recovered: [{run: ./slack.sh}]
";
        let workflow = read(text);
        assert_eq!(workflow.name.as_str(), "portal-export");
        assert_eq!(workflow.vars[0].as_str(), "PORTAL_API_URL");
        assert!(workflow.params.contains_key("region"));
        let schedule = workflow.schedule.as_ref().unwrap();
        assert_eq!(schedule.cron, "0 3 * * *");
        assert!(!schedule.is_enabled());
        assert_eq!(workflow.max_runs(), nz(2));
        assert_eq!(workflow.on_overlap(), OnOverlap::Queue);
        assert_eq!(workflow.notify_mode(), NotifyMode::Replace);
        assert_eq!(
            workflow.steps[1].pool.as_ref().unwrap().as_str(),
            "browsers"
        );
        assert_eq!(
            workflow.steps[0].check,
            Some(ResultCheck {
                file: "result.json".to_owned(),
                schema: "schemas/fetch.schema.json".to_owned(),
            })
        );
        assert_eq!(workflow.hook_timeout(&workflow.always[0]), Some(secs(300)));
        assert_eq!(
            workflow.hook_timeout(&workflow.on_success[0]),
            Some(secs(600))
        );

        let json = serde_json::to_string(&workflow).unwrap();
        assert!(json.starts_with(r#"{"format":1,"name":"portal-export","description""#));
        assert!(json.contains(r#""defaults":{"timeout":"10m""#));
        assert!(json.contains(r#""on_overlap":"queue""#));
        assert_eq!(serde_json::from_str::<Workflow>(&json).unwrap(), workflow);
    }

    #[test]
    fn only_format_1_reads() {
        let body = "name: w\nsteps: []\n";
        assert!(
            error(&format!("format: 2\n{body}"))
                .contains("format version 2 is newer than this version of Pero reads (up to 1)")
        );
        assert!(
            error(&format!("format: 0\n{body}"))
                .contains("format version 0 is not valid: versions start at 1")
        );
        assert!(error(body).contains("missing field `format`"));
        for value in ["\"1\"", "1.0", "v1", "-1", "4294967296", "~", "[1]"] {
            error(&format!("format: {value}\n{body}"));
        }
        assert!(serde_json::from_str::<Workflow>(r#"{"format":2,"name":"w","steps":[]}"#).is_err());
    }

    #[test]
    fn unknown_and_later_wave_fields_fail_in_every_block() {
        for (document, field) in [
            (with("run_after: other\n"), "run_after"),
            (with("schedule: {cron: x, catchup: true}\n"), "catchup"),
            (with("concurrency: {limit: 1}\n"), "limit"),
            (with("defaults: {grace: 1m}\n"), "grace"),
            (with("defaults: {retries: {jitter: 1}}\n"), "jitter"),
            (with("    when: always\n"), "when"),
            (with("    check: {file: a, schema: b, mode: x}\n"), "mode"),
            (with("always: [{run: x, id: a}]\n"), "id"),
            (with("notify: {stalled: [{run: x}]}\n"), "stalled"),
            (
                with("params: {p: {type: string, default: a, min: 1}}\n"),
                "min",
            ),
        ] {
            let message = error(&document);
            assert!(
                message.contains(&format!("unknown field `{field}`")),
                "{message}"
            );
        }
    }

    #[test]
    fn null_means_absent_for_a_block_and_fails_for_a_list() {
        let workflow = read(&with("description: ~\nschedule:\nnotify: null\n"));
        assert_eq!(workflow, read(MIN));

        let empty = read(&with("concurrency: {}\nvars: []\nparams: {}\n"));
        assert_eq!(
            empty.concurrency,
            Some(Concurrency {
                max_runs: None,
                on_overlap: None,
            })
        );
        assert_ne!(empty, workflow);
        assert!(
            serde_json::to_string(&empty)
                .unwrap()
                .contains(r#""concurrency":{}"#)
        );

        for lines in [
            "vars:\n",
            "vars: PORTAL\n",
            "params: ~\n",
            "on_success: ~\n",
        ] {
            error(&with(lines));
        }
    }

    #[test]
    fn a_value_is_checked_as_it_is_read() {
        for (lines, expected) in [
            ("concurrency: {max_runs: 0}\n", ""),
            ("concurrency: {max_runs: \"2\"}\n", ""),
            (
                "concurrency: {on_overlap: Skip}\n",
                "unknown variant `Skip`",
            ),
            ("notify: {mode: add}\n", "unknown variant `add`"),
            ("defaults: {timeout: 30}\n", "duration \"30\" is malformed"),
            ("    pool: Browsers\n", "the pool name \"Browsers\""),
            ("    secrets: [token]\n", "the secret name \"token\""),
            ("vars: [url]\n", "the variable name \"url\""),
            (
                "params: {Region: {type: string, default: a}}\n",
                "the parameter name \"Region\"",
            ),
            ("    needs: [B]\n", "the step id \"B\""),
            ("    retries: 3\n", ""),
            ("on_success: [./a.sh]\n", ""),
            ("schedule: {timezone: UTC}\n", "missing field `cron`"),
            ("    safe_to_restart: \"true\"\n", ""),
        ] {
            let message = error(&with(lines));
            assert!(message.contains(expected), "{lines}: {message}");
        }
    }

    #[test]
    fn a_text_field_holds_a_scalar_as_written() {
        let workflow = read(
            "format: 1\nname: 2026\nsteps:\n  - id: 123\n    run: true\n    workdir: 1.50\n    probe: no\n",
        );
        assert_eq!(workflow.name.as_str(), "2026");
        let step = &workflow.steps[0];
        assert_eq!(step.id.as_str(), "123");
        assert_eq!(step.run, "true");
        assert_eq!(step.workdir.as_deref(), Some("1.50"));
        assert_eq!(step.probe.as_deref(), Some("no"));

        error("format: 1\nname: w\nsteps:\n  - id: a\n    run: ~\n");
    }

    #[test]
    fn the_built_in_defaults() {
        let workflow = read(MIN);
        assert_eq!(workflow.max_runs(), nz(1));
        assert_eq!(workflow.on_overlap(), OnOverlap::Skip);
        assert_eq!(workflow.notify_mode(), NotifyMode::Extend);
        assert_eq!(
            workflow.step_settings(&workflow.steps[0]),
            StepSettings {
                timeout: None,
                attempts: nz(1),
                delay: Duration::ZERO,
                backoff: nz(1),
                grace: DEFAULT_GRACE,
                safe_to_restart: false,
            }
        );
        let hook: Hook = serde_saphyr::from_str("run: x\n").unwrap();
        assert_eq!(workflow.hook_timeout(&hook), None);
        let schedule: Schedule = serde_saphyr::from_str("cron: x\n").unwrap();
        assert!(schedule.is_enabled());
        assert_eq!(DEFAULT_GRACE.as_secs(), 60);
        assert_eq!(WORKFLOW_FORMAT.get(), 1);
    }

    #[test]
    fn step_settings_resolve_field_by_field() {
        let workflow = read(&with(
            "defaults:\n  timeout: 10m\n  retries: {attempts: 3, delay: 30s, backoff: 2}\n",
        ));
        assert_eq!(
            workflow.step_settings(&workflow.steps[0]),
            StepSettings {
                timeout: Some(secs(600)),
                attempts: nz(3),
                delay: secs(30),
                backoff: nz(2),
                grace: DEFAULT_GRACE,
                safe_to_restart: false,
            }
        );

        // A step that is not in the workflow, with values that equal the built-in defaults.
        let other: Step = serde_saphyr::from_str(
            "id: b\nrun: x\ntimeout: 0s\nretries: {attempts: 1, delay: 0s}\ngrace: 0s\nsafe_to_restart: true\n",
        )
        .unwrap();
        assert_eq!(
            workflow.step_settings(&other),
            StepSettings {
                timeout: Some(Duration::ZERO),
                attempts: nz(1),
                delay: Duration::ZERO,
                backoff: nz(2),
                grace: Duration::ZERO,
                safe_to_restart: true,
            }
        );
    }
}
