//! Helpers shared by the test modules of this task: the conventions, the named documents and
//! the document sets of `test-cases.md`.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::num::NonZeroU32;

use jsonschema::Validator;
use pero_contracts::workflow::{
    Hook, ParamName, ParamValue, PoolName, SecretName, Step, StepSettings, VarName, Workflow,
    workflow_schema,
};
use pero_contracts::{Duration, FormatVersion, StepId, WorkflowName};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// `MIN` of the test cases: the smallest document.
pub const MIN: &str = "format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n";

/// `EXPECTING` of the test cases.
pub const EXPECTING: &str = "expected a parameter value: a string, a number or a boolean";

/// `EXAMPLE` of the test cases: the text of the specification, section 3.2. It ends with one
/// line feed.
pub const EXAMPLE: &str = r#"format: 1
name: portal-export
description: Daily data export from the portal
vars: [PORTAL_API_URL]

params:
  full_refresh:
    type: bool
    default: false
    description: Reload all data
  region:
    type: choice
    choices: [eu, us]
    default: eu

schedule:
  cron: "0 3 * * *"
  timezone: Europe/Warsaw
  enabled: true

concurrency:
  max_runs: 1
  on_overlap: skip

defaults:
  timeout: 10m
  retries:
    attempts: 3
    delay: 30s
    backoff: 2

steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json

  - id: decide
    needs: [fetch]
    workdir: tasks/portal
    run: uv run decide.py
    timeout: 1m

  - id: scrape
    needs: [decide]
    workdir: tasks/agent
    run: npx scrape-agent
    timeout: 30m
    retries:
      attempts: 1
    grace: 2m
    pool: browsers
    safe_to_restart: false

  - id: publish
    needs: [scrape]
    workdir: ./publish
    run: uv run publish.py --region $PERO_PARAM_REGION

on_success:
  - run: ./archive_files.sh
on_failure:
  - run: ./quarantine_files.sh
always:
  - run: ./cleanup.sh
    timeout: 5m

notify:
  mode: extend
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
    - run: ./start_investigation_agent.sh
  recovered:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
"#;

/// `NULLS` of the test cases.
pub const NULLS: &str = r"format: 1
name: w
description:
schedule: ~
concurrency: null
defaults:
notify:
steps:
  - id: a
    run: echo
    workdir:
    timeout: ~
    retries:
    grace: null
    pool:
    probe:
    check:
    safe_to_restart:
";

/// `SCALARS` of the test cases.
pub const SCALARS: &str = r"format: 1
name: 2026
steps:
  - id: 123
    run: true
    workdir: 1.50
    probe: no
    pool: 7
    needs: [1, 2]
    check:
      file: 0x10
      schema: 1e3
";

/// `LITERAL` of the test cases.
pub const LITERAL: &str = r"format: 1
name: w
steps:
  - id: a
    run: |
      set -e
      uv run a.py
";

/// `FOLDED` of the test cases.
pub const FOLDED: &str = r"format: 1
name: w
steps:
  - id: a
    run: >-
      uv run a.py
      --all
";

/// `T(line, …)` of the test cases: `MIN` followed by the lines, as top-level lines.
pub fn t(lines: &[&str]) -> String {
    let mut text = MIN.to_string();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// `S(line, …)` of the test cases: `MIN` followed by the lines, which continue the one step.
pub fn s(lines: &[&str]) -> String {
    let mut text = MIN.to_string();
    for line in lines {
        text.push_str("    ");
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// The document set `LATER`: ten documents, in the order of `LATER_FIELDS`.
pub fn later_documents() -> Vec<String> {
    vec![
        t(&["run_after: {workflows: [portal-export]}"]),
        t(&["schedule: {cron: \"0 3 * * *\", catchup: false}"]),
        t(&["schedule: {cron: \"0 3 * * *\", max_catchup: 7}"]),
        s(&["when: {step: decide, key: route, equals: full}"]),
        s(&["trigger: any_success"]),
        s(&["start: ./start_job.sh"]),
        s(&["poll: {run: ./check_job.sh, interval: 60s}"]),
        s(&["image: \"python:3.13\""]),
        s(&["compose: {file: compose.yml, service: main}"]),
        t(&["notify: {stalled: [{run: ./notify_slack.sh}]}"]),
    ]
}

/// The document set `VALID`: seventeen documents.
pub fn valid_documents() -> Vec<String> {
    vec![
        MIN.to_string(),
        EXAMPLE.to_string(),
        "{format: 1, name: w, steps: []}".to_string(),
        NULLS.to_string(),
        t(&[
            "vars: []",
            "params: {}",
            "on_success: []",
            "on_failure: []",
            "always: []",
        ]),
        t(&["concurrency: {}", "notify: {}", "defaults: {}"]),
        t(&["concurrency: {max_runs: 4294967295, on_overlap: queue}"]),
        t(&[
            "notify: {mode: replace, failed: [], recovered: [{run: ./y.sh, workdir: hooks, timeout: 1m, secrets: [S]}]}",
        ]),
        t(&[
            "schedule: {cron: x, timezone: ~, enabled: ~}",
            "defaults: {timeout: ~, retries: {attempts: ~, delay: ~, backoff: ~}}",
        ]),
        t(&[
            "params: {limit: {type: number, default: 100}, ratio: {type: number, default: 0.5}, label: {type: string, default: \"2026\"}, dry: {type: bool, default: true, description: Change nothing}}",
        ]),
        t(&["params: {p: {type: bool, default: eu}}"]),
        t(&["params: {p: {type: choice, choices: [a, a], default: b}}"]),
        s(&[
            "timeout: 0s",
            "grace: 0s",
            "retries: {attempts: 2, delay: 1d, backoff: 3}",
        ]),
        s(&[
            "needs: [nope]",
            "secrets: [A, A]",
            "workdir: /etc",
            "probe: \"\"",
        ]),
        t(&["schedule: {cron: not a cron, timezone: Mars/Olympus, enabled: false}"]),
        "{format: 1, name: \"null\", steps: [{id: \"null\", run: \"null\", workdir: \"~\"}]}"
            .to_string(),
        LITERAL.to_string(),
    ]
}

/// The document set `INVALID`: sixty-three documents, the last ten being `LATER`.
pub fn invalid_documents() -> Vec<String> {
    let mut documents = vec![
        // 1 to 10: an unknown field in each of the ten file types.
        t(&["timout: 1m"]),
        s(&["timout: 1m"]),
        t(&["schedule: {cron: x, zone: UTC}"]),
        t(&["concurrency: {max: 1}"]),
        t(&["defaults: {grace: 1m}"]),
        t(&["defaults: {retries: {tries: 3}}"]),
        s(&["check: {file: a, schema: b, mode: x}"]),
        t(&["on_success: [{run: x, retries: {attempts: 2}}]"]),
        t(&["notify: {failed: [{run: x, needs: [a]}]}"]),
        t(&["params: {p: {type: string, default: x, required: true}}"]),
        // 11 to 20: a missing required field.
        "{name: w, steps: []}".to_string(),
        "{format: 1, steps: []}".to_string(),
        "{format: 1, name: w}".to_string(),
        "{format: 1, name: w, steps: [{run: echo}]}".to_string(),
        "{format: 1, name: w, steps: [{id: a}]}".to_string(),
        t(&["schedule: {enabled: true}"]),
        t(&["on_success: [{workdir: hooks}]"]),
        s(&["check: {schema: s.json}"]),
        t(&["params: {p: {default: x}}"]),
        t(&["params: {p: {type: string}}"]),
        // 21 to 23: the format version.
        "{format: 2, name: w, steps: []}".to_string(),
        "{format: 0, name: w, steps: []}".to_string(),
        "{format: \"1\", name: w, steps: []}".to_string(),
        // 24 to 30: names.
        "{format: 1, name: Portal, steps: []}".to_string(),
        "{format: 1, name: w, steps: [{id: Fetch data, run: echo}]}".to_string(),
        s(&["needs: [a.b]"]),
        s(&["pool: Browsers"]),
        s(&["secrets: [portal_token]"]),
        t(&["vars: [9LIVES]"]),
        t(&["params: {Region: {type: string, default: x}}"]),
        // 31 to 33: durations.
        s(&["timeout: 30"]),
        s(&["timeout: 1h30m"]),
        t(&["defaults: {retries: {delay: 0.5s}}"]),
        // 34 to 38: whole numbers from 1.
        s(&["retries: {attempts: 0}"]),
        s(&["retries: {backoff: 1.5}"]),
        t(&["concurrency: {max_runs: 0}"]),
        t(&["concurrency: {max_runs: -1}"]),
        t(&["concurrency: {max_runs: 4294967296}"]),
        // 39 to 41: enum values.
        t(&["concurrency: {on_overlap: wait}"]),
        t(&["notify: {mode: append}"]),
        t(&["params: {p: {type: boolean, default: true}}"]),
        // 42 and 43: parameter values.
        t(&["params: {p: {type: string, default: ~}}"]),
        t(&["params: {p: {type: string, default: [a]}}"]),
        // 44 to 51: null and wrong shapes.
        t(&["vars:"]),
        s(&["needs: ~"]),
        t(&["vars: PORTAL"]),
        "{format: 1, name: w, steps: {a: {run: echo}}}".to_string(),
        s(&["retries: [3, 30s, 2]"]),
        t(&["on_success: [./a.sh]"]),
        s(&["safe_to_restart: \"true\""]),
        "{format: 1, name: ~, steps: []}".to_string(),
        // 52 and 53: a root that is not a mapping.
        "- a\n- b\n".to_string(),
        "hello\n".to_string(),
    ];
    // 54 to 63.
    documents.extend(later_documents());
    documents
}

/// The document set `UNCHECKED`: twenty-four documents, which show the points of R14.
pub fn unchecked_documents() -> Vec<String> {
    vec![
        "{format: 1, name: w, steps: []}".to_string(),
        "{format: 1, name: w, steps: [{id: a, run: echo}, {id: a, run: echo}]}".to_string(),
        s(&["needs: [nope]"]),
        s(&["needs: [a]"]),
        s(&["needs: [b, b]"]),
        "{format: 1, name: w, steps: [{id: a, run: \"\"}]}".to_string(),
        "{format: 1, name: w, steps: [{id: a, run: \"  \"}]}".to_string(),
        s(&["probe: \"\""]),
        s(&["timeout: 0s"]),
        s(&["workdir: /etc"]),
        s(&["workdir: ../x"]),
        s(&["workdir: \"\""]),
        s(&["check: {file: /etc/passwd, schema: ../s.json}"]),
        s(&["secrets: [A, A]"]),
        t(&["vars: [A, A]"]),
        t(&["schedule: {cron: not a cron, timezone: Mars/Olympus}"]),
        t(&["schedule: {cron: \"\"}"]),
        t(&["params: {p: {type: bool, default: eu}}"]),
        t(&["params: {p: {type: string, choices: [a], default: a}}"]),
        t(&["params: {p: {type: choice, default: a}}"]),
        t(&["params: {p: {type: choice, choices: [a, a], default: b}}"]),
        t(&["on_success: [{run: \"\", timeout: 0s}]"]),
        t(&["description: \"\""]),
        t(&["on_failure: [{run: x}]"]),
    ]
}

/// `read(text)` of the test cases, for a document that must read.
pub fn read(text: &str) -> Workflow {
    match serde_saphyr::from_str::<Workflow>(text) {
        Ok(workflow) => workflow,
        Err(error) => panic!("the document did not read: {error}\n{text}"),
    }
}

/// The `Display` text of the error of `read(text)`, for a document that must fail.
pub fn read_error(text: &str) -> String {
    match serde_saphyr::from_str::<Workflow>(text) {
        Ok(workflow) => panic!("the document was read, expected an error: {workflow:?}\n{text}"),
        Err(error) => error.to_string(),
    }
}

/// Checks that `read(text)` fails with `expected` in the `Display` text of the error.
pub fn assert_fails_with(text: &str, expected: &str) {
    let message = read_error(text);
    assert!(
        message.contains(expected),
        "the error does not contain {expected:?}: {message}\n{text}"
    );
}

/// The message of the error that reading `json` as a `T` gives.
pub fn json_error<T>(json: &str) -> String
where
    T: DeserializeOwned + Debug,
{
    match serde_json::from_str::<T>(json) {
        Ok(value) => panic!("{json} was read as {value:?}, expected an error"),
        Err(error) => error.to_string(),
    }
}

/// The message of the error that reading `yaml` as a `T` gives.
pub fn yaml_error<T>(yaml: &str) -> String
where
    T: DeserializeOwned + Debug,
{
    match serde_saphyr::from_str::<T>(yaml) {
        Ok(value) => panic!("{yaml:?} was read as {value:?}, expected an error"),
        Err(error) => error.to_string(),
    }
}

/// `MINV` of the test cases: the value that `MIN` reads to, with every field named.
pub fn minv() -> Workflow {
    Workflow {
        format: FormatVersion::V1,
        name: workflow_name("w"),
        description: None,
        vars: Vec::new(),
        params: BTreeMap::new(),
        schedule: None,
        concurrency: None,
        defaults: None,
        steps: vec![step("a", "echo")],
        on_success: Vec::new(),
        on_failure: Vec::new(),
        always: Vec::new(),
        notify: None,
    }
}

/// A step with this id and command, and every other field `None` or empty.
pub fn step(id: &str, run: &str) -> Step {
    Step {
        id: step_id(id),
        needs: Vec::new(),
        workdir: None,
        run: run.to_string(),
        timeout: None,
        retries: None,
        grace: None,
        secrets: Vec::new(),
        pool: None,
        probe: None,
        check: None,
        safe_to_restart: None,
    }
}

/// A command with this text, and every other field `None` or empty.
pub fn hook(run: &str) -> Hook {
    Hook {
        workdir: None,
        run: run.to_string(),
        timeout: None,
        secrets: Vec::new(),
    }
}

pub fn workflow_name(value: &str) -> WorkflowName {
    WorkflowName::new(value).unwrap()
}

pub fn step_id(value: &str) -> StepId {
    StepId::new(value).unwrap()
}

pub fn pool(value: &str) -> PoolName {
    PoolName::new(value).unwrap()
}

pub fn param(value: &str) -> ParamName {
    ParamName::new(value).unwrap()
}

pub fn var(value: &str) -> VarName {
    VarName::new(value).unwrap()
}

pub fn secret(value: &str) -> SecretName {
    SecretName::new(value).unwrap()
}

/// `secs(n)` of the test cases.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// `nz(n)` of the test cases.
pub fn nz(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

/// `num("…")` of the test cases: the number that the JSON text names.
pub fn num(json: &str) -> ParamValue {
    ParamValue::Number(serde_json::from_str(json).unwrap())
}

/// `text("…")` of the test cases.
pub fn text(value: &str) -> ParamValue {
    ParamValue::String(value.to_string())
}

/// `settings(t, a, d, b, g, r)` of the test cases.
pub fn settings(
    timeout: Option<Duration>,
    attempts: u32,
    delay: u64,
    backoff: u32,
    grace: u64,
    safe_to_restart: bool,
) -> StepSettings {
    StepSettings {
        timeout,
        attempts: nz(attempts),
        delay: secs(delay),
        backoff: nz(backoff),
        grace: secs(grace),
        safe_to_restart,
    }
}

/// The JSON value of a YAML document.
pub fn json_value(text: &str) -> Value {
    match serde_saphyr::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => panic!("the document has no JSON value: {error}\n{text}"),
    }
}

/// `schema` of the test cases: the workflow schema as a JSON value.
pub fn schema() -> Value {
    serde_json::to_value(workflow_schema()).unwrap()
}

/// A validator for `schema`, which may be any JSON Schema.
pub fn validator(schema: &Value) -> Validator {
    match jsonschema::validator_for(schema) {
        Ok(validator) => validator,
        Err(error) => panic!("the schema is not a valid JSON Schema: {error}\n{schema}"),
    }
}

/// A validator for the workflow schema: `validator.is_valid(&value)` is “passes the schema”.
pub fn workflow_validator() -> Validator {
    validator(&schema())
}

/// What `iter_errors` reports for `value`, one text for each error.
pub fn schema_errors(validator: &Validator, value: &Value) -> Vec<String> {
    validator
        .iter_errors(value)
        .map(|error| error.to_string())
        .collect()
}

/// The schema that `schemars::schema_for!(T)` gives, as a JSON value.
pub fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap()
}

/// The keys of a JSON object, sorted.
pub fn sorted_keys(value: &Value) -> Vec<&str> {
    let Some(object) = value.as_object() else {
        panic!("not a JSON object: {value}");
    };
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// The items of a JSON array of strings, sorted.
pub fn sorted_strings(value: &Value) -> Vec<&str> {
    let Some(items) = value.as_array() else {
        panic!("not a JSON array: {value}");
    };
    let mut texts: Vec<&str> = items
        .iter()
        .map(|item| match item.as_str() {
            Some(text) => text,
            None => panic!("not a JSON string: {item}"),
        })
        .collect();
    texts.sort_unstable();
    texts
}
