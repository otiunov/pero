//! Test cases 7 to 10: the report of a cleanup that the binary ran (WC2, WS1, WX2, WX3, WX5,
//! WO1, WO4, WO6).

use crate::support::{
    NOW_TEXT, SWEPT0, aged, assert_reported, base, base_and_f, cleaned, config_f, day, head,
    log_of, make_root, r, report_of, sandbox, text,
};

#[test]
fn case_07_a_cleanup_reports_and_removes_and_a_second_one_finds_nothing() {
    let (s, f) = base_and_f();
    let root = s.data_root();
    let f = text(&f);

    cleaned(s.call().front(&["--config", f]).run(), root);

    let output = s.call().front(&["--config", f]).run().unchanged();
    assert_reported(
        &output,
        &report_of(
            head(root, NOW_TEXT, "30d", "90d", "none"),
            &[SWEPT0, &aged(2, 0, 0), "freed: 0 bytes"],
        ),
    );
}

#[test]
fn case_08_the_option_is_taken_in_front_of_the_command_and_behind_it() {
    // `pero prune --config F`
    let (s, f) = base_and_f();
    cleaned(
        s.call().behind(&["--config", text(&f)]).run(),
        s.data_root(),
    );

    // `pero --config=<F> prune`
    let (s, f) = base_and_f();
    let with_value = format!("--config={}", text(&f));
    cleaned(s.call().front(&[&with_value]).run(), s.data_root());

    // `pero prune --config=<F>`
    let (s, f) = base_and_f();
    let with_value = format!("--config={}", text(&f));
    cleaned(s.call().behind(&[&with_value]).run(), s.data_root());
}

#[test]
fn case_09_the_time_of_the_cleanup_is_the_time_of_the_test_clock() {
    let s = sandbox();
    let root = s.data_root();
    base(root);
    let f = config_f(&s);
    let f = text(&f);

    // `T0` plus 21 days: nothing is old enough.
    s.clock().set(day(21));
    let output = s.call().front(&["--config", f]).run().unchanged();
    assert_reported(
        &output,
        &report_of(
            head(root, "2026-12-31T03:00:00.000Z", "30d", "90d", "none"),
            &[SWEPT0, &aged(0, 0, 0), "freed: 0 bytes"],
        ),
    );

    // `T0` plus 50 days: the log of the first run is.
    s.clock().set(day(50));
    let output = s
        .call()
        .front(&["--config", f])
        .run()
        .changed(&[&log_of(root, &r(0))], &[]);
    assert_reported(
        &output,
        &report_of(
            head(root, "2027-01-29T03:00:00.000Z", "30d", "90d", "none"),
            &[SWEPT0, &aged(2, 0, 1), "freed: <n> bytes"],
        ),
    );
}

#[test]
fn case_10_an_empty_data_root_without_rules_gives_the_shortest_report() {
    let s = sandbox();
    let root = s.data_root();
    // An empty folder, made by hand.
    make_root(root);
    let f = s.write_config("pero.toml", root, "");

    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    assert_reported(
        &output,
        &report_of(
            head(root, NOW_TEXT, "none", "none", "none"),
            &[SWEPT0, "freed: 0 bytes"],
        ),
    );
}
