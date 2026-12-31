//! Test cases 18 to 22: the cleanup as a step, `pero prune --step` (WS3, WS4, WR2, WO1, WO3,
//! WO6).

use pero_acceptance::{PruneCall, PruneSandbox};

use crate::support::{
    NOW_TEXT, SWEPT0, aged, assert_reported, base, base_and_f, cleaned, dir, fails_with, head,
    log_of, os, r, report_of, sandbox, step_vars,
};

/// What `pero prune --step` says when its data root has no variable.
const NO_DATA_ROOT: &str = "the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune \
                            --step runs only as a step of the built-in cleanup workflow";

/// The call of case 18, added to a call that may carry more variables, and what case 18
/// expects of it. The sandbox holds `BASE(ROOT)`.
pub fn step_with_the_size_rule(s: &PruneSandbox, call: PruneCall<'_>) {
    let root = s.data_root();
    let output = step_vars(call.behind(&["--step"]), root)
        .env("PERO_VAR_PRUNE_MAX_SIZE_MB", "100")
        .run()
        .changed(&[&dir(root, &r(0)), &log_of(root, &r(20))], &[]);
    assert_reported(
        &output,
        &report_of(
            head(root, NOW_TEXT, "30d", "90d", "104857600"),
            &[
                SWEPT0,
                &aged(3, 1, 1),
                "by size: limit=104857600 before=<b> visited=0 runs=0 freed=0 after=<b> met=yes \
                 active=0 unfinished=0 blocked=0 unusable=0",
                "freed: <n> bytes",
            ],
        ),
    );
}

#[test]
fn case_18_a_step_takes_its_settings_from_its_variables() {
    let s = sandbox();
    base(s.data_root());
    step_with_the_size_rule(&s, s.call());
}

#[test]
fn case_19_a_step_loads_no_configuration() {
    let s = sandbox();
    let root = s.data_root();
    let other = s.below("other");
    base(root);
    base(&other);
    // Nothing is at `TMP/missing.toml`, and `PERO_DAEMON_FROB` names no setting.
    let missing = s.below("missing.toml");

    // `CLEANED(OTHER)` holds everything else as before: nothing below `ROOT` changed.
    cleaned(
        step_vars(s.call().behind(&["--step"]), &other)
            .env("PERO_CONFIG", &missing)
            .env("PERO_DAEMON_DATA_ROOT", root)
            .env("PERO_DAEMON_FROB", "1")
            .env("PERO_VAR_REGION", "eu")
            .run(),
        &other,
    );
}

#[test]
fn case_20_a_step_without_rules_removes_nothing() {
    let s = sandbox();
    let root = s.data_root();
    base(root);

    let output = s
        .call()
        .behind(&["--step"])
        .env("PERO_VAR_PRUNE_DATA_ROOT", root)
        .run()
        .unchanged();
    assert_reported(
        &output,
        &report_of(
            head(root, NOW_TEXT, "none", "none", "none"),
            &[SWEPT0, "freed: 0 bytes"],
        ),
    );
}

#[test]
fn case_21_a_step_without_its_data_root_does_not_fall_back_to_the_configuration() {
    let (s, f) = base_and_f();
    let root = s.data_root();

    // (a)
    let output = s
        .call()
        .behind(&["--step"])
        .env("PERO_CONFIG", &f)
        .run()
        .unchanged();
    fails_with(&output, NO_DATA_ROOT);

    // (b)
    let output = s
        .call()
        .behind(&["--step"])
        .env("PERO_VAR_PRUNE_KEEP_LOGS", "30d")
        .env("PERO_VAR_PRUNE_KEEP_RUNS", "90d")
        .env("PERO_VAR_PRUNE_MAX_SIZE_MB", "100")
        .env("PERO_DAEMON_DATA_ROOT", root)
        .run()
        .unchanged();
    fails_with(&output, NO_DATA_ROOT);
}

#[test]
fn case_22_a_step_variable_that_is_refused_fails_the_step() {
    let s = sandbox();
    let root = s.data_root();
    base(root);

    // One more pair, which replaces the pair of the same name.
    let parts: [(&str, &[u8], &str); 6] = [
        (
            "PERO_VAR_PRUNE_FROB",
            b"1",
            "the step variable \"PERO_VAR_PRUNE_FROB\" is none of the variables of pero prune",
        ),
        (
            "PERO_VAR_PRUNE_KEEP_LOGS",
            b"",
            "the step variable PERO_VAR_PRUNE_KEEP_LOGS is set and empty: a rule that is not set \
             has no variable",
        ),
        (
            "PERO_VAR_PRUNE_KEEP_LOGS",
            b"soon",
            "the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not a duration: duration \
             \"soon\" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or \
             1d",
        ),
        (
            "PERO_VAR_PRUNE_KEEP_RUNS",
            b"0s",
            "the value \"0s\" of the step variable PERO_VAR_PRUNE_KEEP_RUNS is a duration of \
             zero: a rule that is not set has no variable",
        ),
        (
            "PERO_VAR_PRUNE_MAX_SIZE_MB",
            b"0",
            "the value \"0\" of the step variable PERO_VAR_PRUNE_MAX_SIZE_MB is not a whole \
             number from 1 to 4294967295",
        ),
        (
            "PERO_VAR_PRUNE_KEEP_LOGS",
            &[0xFF],
            "the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not valid UTF-8",
        ),
    ];
    for (name, value, error) in parts {
        let output = s
            .call()
            .behind(&["--step"])
            .env("PERO_VAR_PRUNE_DATA_ROOT", root)
            .env("PERO_VAR_PRUNE_KEEP_RUNS", "90d")
            .env(name, os(value))
            .run()
            .unchanged();
        fails_with(&output, error);
    }
}
