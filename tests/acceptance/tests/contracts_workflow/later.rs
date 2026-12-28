//! Cases 59 to 62: the later-wave fields (specification, L1 to L3).

use pero_contracts::workflow::{LATER_FIELDS, LaterField, LaterPlace, later_field};

use crate::support::{assert_fails_with, json_value, later_documents, workflow_validator};

#[test]
fn case_59_the_table_holds_the_ten_later_wave_fields_in_order() {
    let row = |place: LaterPlace, name: &'static str, feature: &'static str| LaterField {
        place,
        name,
        feature,
    };
    let expected = [
        row(
            LaterPlace::Workflow,
            "run_after",
            "running after another workflow",
        ),
        row(LaterPlace::Schedule, "catchup", "catch-up"),
        row(LaterPlace::Schedule, "max_catchup", "catch-up"),
        row(LaterPlace::Step, "when", "branching"),
        row(LaterPlace::Step, "trigger", "branching"),
        row(LaterPlace::Step, "start", "start and poll steps"),
        row(LaterPlace::Step, "poll", "start and poll steps"),
        row(LaterPlace::Step, "image", "containers"),
        row(LaterPlace::Step, "compose", "containers"),
        row(LaterPlace::Notify, "stalled", "the stalled notification"),
    ];

    assert_eq!(LATER_FIELDS.len(), 10);
    for (index, (entry, expected)) in LATER_FIELDS.iter().zip(&expected).enumerate() {
        assert_eq!(entry, expected, "entry {}", index + 1);
    }

    for entry in LATER_FIELDS {
        assert_eq!(later_field(entry.name), Some(entry), "{}", entry.name);
    }
}

#[test]
fn case_60_no_first_version_field_and_no_other_spelling_is_in_the_table() {
    let first_version = [
        "format",
        "name",
        "description",
        "vars",
        "params",
        "schedule",
        "concurrency",
        "defaults",
        "steps",
        "on_success",
        "on_failure",
        "always",
        "notify",
        "cron",
        "timezone",
        "enabled",
        "max_runs",
        "on_overlap",
        "timeout",
        "retries",
        "attempts",
        "delay",
        "backoff",
        "id",
        "needs",
        "workdir",
        "run",
        "grace",
        "secrets",
        "pool",
        "probe",
        "check",
        "safe_to_restart",
        "file",
        "schema",
        "mode",
        "failed",
        "recovered",
        "type",
        "choices",
        "default",
    ];
    let other = [
        "", "When", "WHEN", "when ", " when", "catch_up", "runafter", "timout", "é",
    ];

    for name in first_version.iter().chain(&other) {
        assert_eq!(later_field(name), None, "{name:?}");
    }
}

#[test]
fn case_61_a_later_wave_field_at_its_place_fails_the_types_and_the_schema() {
    let documents = later_documents();
    assert_eq!(documents.len(), LATER_FIELDS.len());

    let validator = workflow_validator();
    for (document, entry) in documents.iter().zip(LATER_FIELDS) {
        assert_fails_with(document, &format!("unknown field `{}`", entry.name));
        assert!(
            !validator.is_valid(&json_value(document)),
            "the schema accepts the field {}:\n{document}",
            entry.name
        );
    }
}

#[test]
fn case_62_the_steps_of_the_draft_that_use_later_wave_fields_fail() {
    assert_fails_with(
        "{format: 1, name: w, steps: [{id: transform, needs: [decide], workdir: tasks/remote, start: ./start_job.sh, poll: {run: ./check_job.sh, interval: 60s}, timeout: 3h}]}",
        "unknown field `start`",
    );
    assert_fails_with(
        "{format: 1, name: w, steps: [{id: wipe, when: {param: full_refresh, equals: true}, run: uv run wipe.py}]}",
        "unknown field `when`",
    );
    assert_fails_with(
        "{format: 1, name: w, steps: [{id: publish, needs: [scrape], trigger: any_success, run: uv run publish.py}]}",
        "unknown field `trigger`",
    );
}
