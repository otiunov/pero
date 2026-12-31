//! Test cases 11 to 17: where the settings of a cleanup come from (WS1, WS2, WS5, WH4).

use crate::step::step_with_the_size_rule;
use crate::support::{
    NOW_TEXT, SWEPT0, aged, assert_reported, base, base_and_f, cleaned, dir, head, log_of, os, r,
    report_of, sandbox, text,
};

/// `F2` of the test cases: `S.write_config("other.toml", OTHER, "keep_runs = \"1d\"\n")`.
const F2_LINES: &str = "keep_runs = \"1d\"\n";

#[test]
fn case_11_the_option_wins_over_the_variable_that_names_a_file() {
    let (s, f) = base_and_f();
    let other = s.below("other");
    base(&other);
    let f2 = s.write_config("other.toml", &other, F2_LINES);

    // `CLEANED(ROOT)` holds everything else as before: nothing below `OTHER` changed.
    cleaned(
        s.call()
            .front(&["--config", text(&f)])
            .env("PERO_CONFIG", &f2)
            .run(),
        s.data_root(),
    );
}

#[test]
fn case_12_the_variable_names_the_file_and_a_setting_variable_overrides_it() {
    let (s, _f) = base_and_f();
    let other = s.below("other");
    base(&other);
    let f2 = s.write_config("other.toml", &other, F2_LINES);

    let output = s
        .call()
        .env("PERO_CONFIG", &f2)
        .env("PERO_DAEMON_KEEP_RUNS", "95d")
        .run()
        .changed(&[&dir(&other, &r(0))], &[]);
    assert_reported(
        &output,
        &report_of(
            head(&other, NOW_TEXT, "none", "95d", "none"),
            &[SWEPT0, &aged(1, 1, 0), "freed: <n> bytes"],
        ),
    );
}

#[test]
fn case_13_the_variables_alone_give_the_settings_when_no_file_is_named() {
    let s = sandbox();
    let root = s.data_root();
    base(root);

    let output = s
        .call()
        .env("PERO_DAEMON_SPACES_ROOT", s.spaces_root())
        .env("PERO_DAEMON_APPS_ROOT", s.apps_root())
        .env("PERO_DAEMON_DATA_ROOT", root)
        .env("PERO_DAEMON_KEEP_LOGS", "30d")
        .run()
        .changed(&[&log_of(root, &r(0)), &log_of(root, &r(20))], &[]);
    assert_reported(
        &output,
        &report_of(
            head(root, NOW_TEXT, "30d", "none", "none"),
            &[SWEPT0, &aged(3, 0, 2), "freed: <n> bytes"],
        ),
    );
}

#[test]
fn case_14_a_setting_variable_overrides_the_file() {
    let (s, f) = base_and_f();
    let other = s.below("other");
    base(&other);

    // `CLEANED(OTHER)` holds everything else as before: nothing below `ROOT` changed.
    cleaned(
        s.call()
            .front(&["--config", text(&f)])
            .env("PERO_DAEMON_DATA_ROOT", &other)
            .run(),
        &other,
    );
}

#[test]
fn case_15_a_file_that_is_named_by_its_name_alone_is_read_in_the_working_directory() {
    let (s, _f) = base_and_f();

    // The working directory of the process is `TMP`.
    cleaned(
        s.call().front(&["--config", "pero.toml"]).run(),
        s.data_root(),
    );
}

#[test]
fn case_16_without_the_step_flag_the_variables_of_a_step_change_nothing() {
    let (s, f) = base_and_f();
    let other = s.below("other");
    base(&other);

    cleaned(
        s.call()
            .front(&["--config", text(&f)])
            .env("PERO_VAR_PRUNE_DATA_ROOT", &other)
            .env("PERO_VAR_PRUNE_KEEP_RUNS", "1s")
            .env("PERO_VAR_PRUNE_FROB", "1")
            .run(),
        s.data_root(),
    );
}

#[test]
fn case_17_a_variable_whose_value_is_not_utf_8_breaks_nothing() {
    let junk = os(&[0x61, 0xFF]);

    // (a)
    let (s, f) = base_and_f();
    cleaned(
        s.call()
            .front(&["--config", text(&f)])
            .env("PERO_JUNK", &junk)
            .run(),
        s.data_root(),
    );

    // (b): the call of case 18, and what case 18 expects.
    let s = sandbox();
    base(s.data_root());
    step_with_the_size_rule(&s, s.call().env("PERO_JUNK", &junk));
}
