//! Cases 48 to 52: how YAML scalars reach the fields (specification, Y1 to Y4).

use pero_contracts::workflow::{ResultCheck, Schedule};

use crate::support::{
    FOLDED, LITERAL, SCALARS, pool, read, read_error, s, step_id, t, valid_documents, workflow_name,
};

#[test]
fn case_48_a_text_field_holds_a_plain_scalar_exactly_as_written() {
    let w = read(SCALARS);

    assert_eq!(w.name, workflow_name("2026"));
    assert_eq!(w.steps.len(), 1);
    let step = &w.steps[0];
    assert_eq!(step.id, step_id("123"));
    assert_eq!(step.run, "true");
    assert_eq!(step.workdir.as_deref(), Some("1.50"));
    assert_eq!(step.probe.as_deref(), Some("no"));
    assert_eq!(step.pool, Some(pool("7")));
    assert_eq!(step.needs, [step_id("1"), step_id("2")]);
    assert_eq!(
        step.check,
        Some(ResultCheck {
            file: "0x10".to_string(),
            schema: "1e3".to_string(),
        })
    );
}

#[test]
fn case_49_every_text_field_takes_a_number_or_a_boolean_as_its_text() {
    let w = read(&t(&[
        "description: 12",
        "schedule: {cron: 5, timezone: 0}",
        "params: {p: {type: choice, choices: [1, true, x], default: x, description: false}}",
        "on_success: [{run: 0, workdir: 1}]",
    ]));

    assert_eq!(w.description.as_deref(), Some("12"));
    assert_eq!(
        w.schedule,
        Some(Schedule {
            cron: "5".to_string(),
            timezone: Some("0".to_string()),
            enabled: None,
        })
    );
    assert_eq!(w.params["p"].choices, ["1", "true", "x"]);
    assert_eq!(w.params["p"].description.as_deref(), Some("false"));
    assert_eq!(w.on_success[0].run, "0");
    assert_eq!(w.on_success[0].workdir.as_deref(), Some("1"));

    let q = read("{format: 1, name: \"w\", steps: [{id: 'a', run: \"echo \\\"hi\\\"\"}]}");
    assert_eq!(q.name, workflow_name("w"));
    assert_eq!(q.steps[0].id, step_id("a"));
    assert_eq!(q.steps[0].run, "echo \"hi\"");
    assert_eq!(q.steps[0].run.chars().count(), 9);
}

#[test]
fn case_50_null_is_not_text_and_a_quoted_null_is() {
    let failing = [
        "{format: 1, name: ~, steps: []}".to_string(),
        "{format: 1, name: null, steps: []}".to_string(),
        "format: 1\nname:\nsteps: []\n".to_string(),
        "{format: 1, name: w, steps: [{id: a, run: ~}]}".to_string(),
        "{format: 1, name: w, steps: [{id: ~, run: echo}]}".to_string(),
        // `MIN` with its last line replaced by `    run:`.
        "format: 1\nname: w\nsteps:\n  - id: a\n    run:\n".to_string(),
        s(&["needs: [~]"]),
        s(&["secrets: [~]"]),
        t(&["vars: [~]"]),
        t(&["schedule: {cron: ~}"]),
        s(&["check: {file: ~, schema: s.json}"]),
    ];
    for document in &failing {
        read_error(document);
    }

    let n = read(&valid_documents()[15]);
    assert_eq!(n.name, workflow_name("null"));
    assert_eq!(n.steps[0].id, step_id("null"));
    assert_eq!(n.steps[0].run, "null");
    assert_eq!(n.steps[0].workdir.as_deref(), Some("~"));
}

#[test]
fn case_51_a_block_scalar_is_text_with_the_line_breaks_of_yaml() {
    assert_eq!(read(LITERAL).steps[0].run, "set -e\nuv run a.py\n");
    assert_eq!(read(FOLDED).steps[0].run, "uv run a.py --all");
}

#[test]
fn case_52_a_boolean_field_reads_true_and_false_and_no_text() {
    assert_eq!(
        read(&s(&["safe_to_restart: true"])).steps[0].safe_to_restart,
        Some(true)
    );
    assert_eq!(
        read(&s(&["safe_to_restart: false"])).steps[0].safe_to_restart,
        Some(false)
    );
    assert_eq!(
        read(&t(&["schedule: {cron: x, enabled: false}"]))
            .schedule
            .unwrap()
            .enabled,
        Some(false)
    );
    assert_eq!(
        read(&t(&["schedule: {cron: x, enabled: true}"]))
            .schedule
            .unwrap()
            .enabled,
        Some(true)
    );

    let failing = [
        s(&["safe_to_restart: \"true\""]),
        s(&["safe_to_restart: 1"]),
        s(&["safe_to_restart: maybe"]),
        s(&["safe_to_restart: [true]"]),
        t(&["schedule: {cron: x, enabled: 0}"]),
        t(&["schedule: {cron: x, enabled: 'false'}"]),
    ];
    for document in &failing {
        read_error(document);
    }
}
