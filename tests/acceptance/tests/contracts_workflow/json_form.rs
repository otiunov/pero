//! Cases 63 to 65: the JSON form of a workflow (specification, J1 to J4 and R9).

use pero_contracts::workflow::{NotifyMode, OnOverlap, Workflow};

use crate::support::{EXAMPLE, MIN, read, t, valid_documents};

/// The workflow that its own JSON form reads back to.
fn through_json(workflow: &Workflow) -> Workflow {
    let json = serde_json::to_string(workflow).unwrap();
    match serde_json::from_str::<Workflow>(&json) {
        Ok(back) => back,
        Err(error) => panic!("the JSON form did not read back: {error}\n{json}"),
    }
}

#[test]
fn case_63_a_workflow_is_written_in_field_order_without_what_is_absent_or_empty() {
    assert_eq!(
        serde_json::to_string(&read(MIN)).unwrap(),
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}"#
    );

    let full = read(&t(&[
        "description: d",
        "vars: [A]",
        "schedule: {cron: \"0 3 * * *\"}",
        "concurrency: {on_overlap: queue}",
        "defaults: {timeout: 600s}",
        "on_failure: [{secrets: [S], timeout: 1m, run: x, workdir: hooks}]",
        "notify: {recovered: [{run: ./y.sh}], mode: replace}",
        "params: {n: {default: 5, type: number}}",
    ]));
    assert_eq!(
        serde_json::to_string(&full).unwrap(),
        r#"{"format":1,"name":"w","description":"d","vars":["A"],"params":{"n":{"type":"number","default":5}},"schedule":{"cron":"0 3 * * *"},"concurrency":{"on_overlap":"queue"},"defaults":{"timeout":"10m"},"steps":[{"id":"a","run":"echo"}],"on_failure":[{"workdir":"hooks","run":"x","timeout":"1m","secrets":["S"]}],"notify":{"mode":"replace","recovered":[{"run":"./y.sh"}]}}"#
    );

    let empty_blocks = read(&t(&[
        "concurrency: {}",
        "defaults: {retries: {}}",
        "notify: {}",
    ]));
    assert_eq!(
        serde_json::to_string(&empty_blocks).unwrap(),
        r#"{"format":1,"name":"w","concurrency":{},"defaults":{"retries":{}},"steps":[{"id":"a","run":"echo"}],"notify":{}}"#
    );
}

#[test]
fn case_64_the_json_form_reads_back_to_an_equal_workflow() {
    let w = read(EXAMPLE);
    assert_eq!(through_json(&w), w);

    assert_eq!(
        serde_json::to_string(&w.steps[2]).unwrap(),
        r#"{"id":"scrape","needs":["decide"],"workdir":"tasks/agent","run":"npx scrape-agent","timeout":"30m","retries":{"attempts":1},"grace":"2m","pool":"browsers","safe_to_restart":false}"#
    );
    assert_eq!(
        serde_json::to_string(&w.steps[0]).unwrap(),
        r#"{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check","check":{"file":"result.json","schema":"schemas/fetch.schema.json"}}"#
    );
    assert_eq!(
        serde_json::to_string(&w.params).unwrap(),
        r#"{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}}"#
    );
    assert_eq!(
        serde_json::to_string(&w.defaults).unwrap(),
        r#"{"timeout":"10m","retries":{"attempts":3,"delay":"30s","backoff":2}}"#
    );
    assert_eq!(
        serde_json::to_string(&w.schedule).unwrap(),
        r#"{"cron":"0 3 * * *","timezone":"Europe/Warsaw","enabled":true}"#
    );
    assert_eq!(
        serde_json::to_string(&w.concurrency).unwrap(),
        r#"{"max_runs":1,"on_overlap":"skip"}"#
    );

    let min = read(MIN);
    assert_eq!(through_json(&min), min);
    let empty_blocks = read(&valid_documents()[5]);
    assert_eq!(through_json(&empty_blocks), empty_blocks);
}

#[test]
fn case_65_an_enum_value_is_written_and_read_in_lower_case() {
    assert_eq!(serde_json::to_string(&OnOverlap::Skip).unwrap(), "\"skip\"");
    assert_eq!(
        serde_json::to_string(&OnOverlap::Queue).unwrap(),
        "\"queue\""
    );
    assert_eq!(
        serde_json::to_string(&NotifyMode::Extend).unwrap(),
        "\"extend\""
    );
    assert_eq!(
        serde_json::to_string(&NotifyMode::Replace).unwrap(),
        "\"replace\""
    );

    assert_eq!(
        serde_json::from_str::<OnOverlap>("\"queue\"").unwrap(),
        OnOverlap::Queue
    );
    assert_eq!(
        serde_json::from_str::<NotifyMode>("\"replace\"").unwrap(),
        NotifyMode::Replace
    );
    assert!(serde_json::from_str::<OnOverlap>("\"Queue\"").is_err());
    assert!(serde_json::from_str::<NotifyMode>("\"\"").is_err());
}
