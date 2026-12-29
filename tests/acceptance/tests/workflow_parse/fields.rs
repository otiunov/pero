//! Cases 104 to 130: fields (K1 to K5).

use crate::support::{
    A_SINGLE_VALUE, CHECK, COMMAND, CONCURRENCY, DEFAULTS, NOTIFY, NULL_TEXT, PARAM, RETRIES,
    SCHEDULE, ST, WF, assert_fault, assert_fault_text, assert_invalid, at, duplicate, later,
    missing, unknown, w,
};

#[test]
fn case_104_an_unknown_field_of_the_workflow_fails_with_the_fields_of_the_workflow() {
    assert_fault_text(
        w("color: blue\n", ""),
        &unknown(at(3, 1), "color", &WF),
        "line 3, column 1: unknown field \"color\": the fields here are format, name, description, vars, params, schedule, concurrency, defaults, steps, on_success, on_failure, always, notify",
    );
}

#[test]
fn case_105_an_unknown_field_of_a_step_fails_with_the_fields_of_a_step() {
    assert_fault_text(
        w("", "    timout: 1m\n"),
        &unknown(at(6, 5), "timout", &ST),
        "line 6, column 5: unknown field \"timout\": the fields here are id, needs, workdir, run, timeout, retries, grace, secrets, pool, probe, check, safe_to_restart",
    );
}

#[test]
fn case_106_an_unknown_field_of_schedule() {
    assert_fault(
        w("schedule:\n  cron: \"0 3 * * *\"\n  tz: UTC\n", ""),
        &unknown(at(5, 3), "tz", &SCHEDULE),
    );
}

#[test]
fn case_107_an_unknown_field_of_concurrency() {
    assert_fault(
        w("concurrency: {max: 1}\n", ""),
        &unknown(at(3, 15), "max", &CONCURRENCY),
    );
}

#[test]
fn case_108_an_unknown_field_of_defaults() {
    assert_fault(
        w("defaults: {grace: 1m}\n", ""),
        &unknown(at(3, 12), "grace", &DEFAULTS),
    );
}

#[test]
fn case_109_an_unknown_field_of_retries() {
    assert_fault(
        w("", "    retries: {tries: 3}\n"),
        &unknown(at(6, 15), "tries", &RETRIES),
    );
}

#[test]
fn case_110_an_unknown_field_of_check() {
    assert_fault(
        w("", "    check: {file: a, schema: b, mode: x}\n"),
        &unknown(at(6, 33), "mode", &CHECK),
    );
}

#[test]
fn case_111_an_unknown_field_of_a_command() {
    assert_fault(
        w("notify:\n  failed:\n    - run: x\n      id: y\n", ""),
        &unknown(at(6, 7), "id", &COMMAND),
    );
}

#[test]
fn case_112_an_unknown_field_of_notify() {
    assert_fault(
        w("notify: {when: x}\n", ""),
        &unknown(at(3, 10), "when", &NOTIFY),
    );
}

#[test]
fn case_113_an_unknown_field_of_a_parameter() {
    assert_fault(
        w(
            "params:\n  region:\n    type: string\n    required: true\n",
            "",
        ),
        &unknown(at(6, 5), "required", &PARAM),
    );
}

#[test]
fn case_114_the_workflow_version_is_not_a_field() {
    assert_fault(w("version: 3\n", ""), &unknown(at(3, 1), "version", &WF));
}

#[test]
fn case_115_a_later_field_of_a_step() {
    assert_fault_text(
        w("", "    when: x\n"),
        &later(at(6, 5), "when", "branching"),
        "line 6, column 5: the field when belongs to branching, which this version of Pero does not have",
    );
}

#[test]
fn case_116_a_later_field_of_schedule() {
    assert_fault(
        w("schedule:\n  cron: \"0 3 * * *\"\n  catchup: true\n", ""),
        &later(at(5, 3), "catchup", "catch-up"),
    );
}

#[test]
fn case_117_a_later_field_of_the_workflow() {
    assert_fault_text(
        w("run_after:\n  workflows: [a]\n", ""),
        &later(at(3, 1), "run_after", "running after another workflow"),
        "line 3, column 1: the field run_after belongs to running after another workflow, which this version of Pero does not have",
    );
}

#[test]
fn case_118_a_later_field_of_notify() {
    assert_fault(
        w("notify:\n  stalled:\n    - run: echo\n", ""),
        &later(at(4, 3), "stalled", "the stalled notification"),
    );
}

#[test]
fn case_119_a_later_field_at_another_place_or_in_another_case_is_an_unknown_field() {
    assert_fault(w("when: x\n", ""), &unknown(at(3, 1), "when", &WF));
    assert_fault(
        w("", "    catchup: true\n"),
        &unknown(at(6, 5), "catchup", &ST),
    );
    assert_fault(w("", "    When: x\n"), &unknown(at(6, 5), "When", &ST));
}

#[test]
fn case_120_a_later_field_of_a_step_in_a_command_is_an_unknown_field() {
    assert_fault_text(
        w("on_success:\n  - run: echo\n    when: x\n", ""),
        &unknown(at(5, 5), "when", &COMMAND),
        "line 5, column 5: unknown field \"when\": the fields here are workdir, run, timeout, secrets",
    );
}

#[test]
fn case_121_a_missing_name() {
    assert_fault_text(
        "format: 1\nsteps: []\n",
        &missing(at(1, 1), "name"),
        "line 1, column 1: the field name is missing",
    );
}

#[test]
fn case_122_a_missing_run_of_a_step() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\n",
        &missing(at(4, 5), "run"),
    );
}

#[test]
fn case_123_a_missing_cron_fails_at_the_brace_of_a_flow_mapping() {
    assert_fault(w("schedule: {}\n", ""), &missing(at(3, 11), "cron"));
}

#[test]
fn case_124_a_missing_run_of_a_command() {
    assert_fault(w("on_success:\n  - {}\n", ""), &missing(at(4, 5), "run"));
    assert_fault(
        w("on_failure:\n  - timeout: 1m\n", ""),
        &missing(at(4, 5), "run"),
    );
    assert_fault(
        w("notify:\n  failed:\n    - workdir: x\n", ""),
        &missing(at(5, 7), "run"),
    );
}

#[test]
fn case_125_a_key_written_twice_fails_at_the_second_key_with_or_without_quotes() {
    let expected = duplicate(at(3, 1), "name");
    let text = "line 3, column 1: the key \"name\" is written twice";
    assert_fault_text("format: 1\nname: w\nname: v\nsteps: []\n", &expected, text);
    assert_fault_text(
        "format: 1\nname: w\n\"name\": v\nsteps: []\n",
        &expected,
        text,
    );
}

#[test]
fn case_126_a_key_of_a_step_written_twice() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n    run: echo again\n",
        &duplicate(at(6, 5), "run"),
    );
}

#[test]
fn case_127_a_parameter_name_written_twice() {
    assert_fault(
        w(
            "params:\n  a: {type: string, default: x}\n  a: {type: string, default: y}\n",
            "",
        ),
        &duplicate(at(5, 3), "a"),
    );
}

#[test]
fn case_128_a_key_that_looks_like_a_number_or_a_boolean_is_its_text() {
    assert_fault(w("1: x\n", ""), &unknown(at(3, 1), "1", &WF));
    assert_fault(w("true: x\n", ""), &unknown(at(3, 1), "true", &WF));
}

#[test]
fn case_129_a_null_key_fails_as_a_null_text() {
    assert_invalid(w("~: x\n", ""), at(3, 1), NULL_TEXT);
    assert_invalid(w("null: x\n", ""), at(3, 1), NULL_TEXT);
}

#[test]
fn case_130_a_key_that_is_a_list_or_a_mapping_fails() {
    assert_invalid(w("[a]: x\n", ""), at(3, 1), A_SINGLE_VALUE);
    assert_invalid(w("{a: b}: x\n", ""), at(3, 1), A_SINGLE_VALUE);
}
