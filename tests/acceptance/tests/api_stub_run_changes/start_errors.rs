//! Cases 12 and 13: a start of a workflow that the space does not have, and a start with a
//! parameter value that does not fit (specification, ST1 to ST3 and CG3; 013, B5; 016, B32;
//! 011, D10).
//!
//! A message of the stub is checked for its form and for the one value that the case names,
//! and never compared with a text. No request of these cases has two faulty parameters.

use pero_contracts::state::RunStatus;

use crate::seeds::{all, b, ch, r_b, r_p, u};
use crate::support::{
    ALICE, BOB, assert_invalid_naming, assert_not_found_naming, assert_ok, start,
};

#[test]
fn case_12_a_workflow_without_a_record_in_the_space_is_not_found() {
    let s = start(all());
    assert_not_found_naming(
        "run_start(bob, sandbox, ghost)",
        &s.run_start(BOB, "sandbox", "ghost"),
        "ghost",
    );
    // A workflow of another space.
    assert_not_found_naming(
        "run_start(alice, team, adhoc-report)",
        &s.run_start(ALICE, "team", "adhoc-report"),
        "adhoc-report",
    );
    // The workflow is looked up before the parameters.
    assert_not_found_naming(
        "run_start(bob, sandbox, ghost, extra 1)",
        &s.run_start_with(BOB, "sandbox", "ghost", r#"{"extra":1}"#),
        "ghost",
    );
    s.assert_unchanged();

    // A workflow that was deleted, whose runs stay (016, B32).
    assert_ok(
        "delete(bob, sandbox, adhoc-report)",
        &s.delete(BOB, "sandbox", "adhoc-report"),
    );
    let before = s.snapshot();
    assert_not_found_naming(
        "run_start(bob, sandbox, adhoc-report), after the delete",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        "adhoc-report",
    );
    s.assert_state(&before);
    assert_ok("show(bob, B), after the delete", &s.show(BOB, &b()));
    s.assert_run(&r_b());
}

#[test]
fn case_13_a_parameter_that_does_not_fit_is_invalid_before_the_limit_is_looked_at() {
    // `adhoc-report` and `portal-export` are at their limit of one run.
    let s = start(
        ch().run(u("adhoc-report", 0, RunStatus::Running))
            .run(r_p()),
    );

    let in_sandbox: [(&str, &str, &str); 4] = [
        // A name that the workflow does not declare.
        ("typed", r#"{"ghost":true}"#, "ghost"),
        // No value is converted: a text is no number, and a number is no text.
        ("typed", r#"{"count":"250"}"#, "count"),
        ("typed", r#"{"label":5}"#, "label"),
        // A workflow that declares no parameter and is at its limit: `invalid` comes before
        // `conflict`.
        ("adhoc-report", r#"{"extra":1}"#, "extra"),
    ];
    for (name, params, named) in in_sandbox {
        assert_invalid_naming(
            &format!("run_start(bob, sandbox, {name}, {params})"),
            &s.run_start_with(BOB, "sandbox", name, params),
            named,
        );
    }

    let in_team: [(&str, &str); 4] = [
        // A text that is none of the choices.
        (r#"{"region":"mars"}"#, "region"),
        // A text is no boolean.
        (r#"{"full_refresh":"yes"}"#, "full_refresh"),
        // A number is no choice.
        (r#"{"region":5}"#, "region"),
        (r#"{"ghost":"x"}"#, "ghost"),
    ];
    for (params, named) in in_team {
        assert_invalid_naming(
            &format!("run_start(alice, team, portal-export, {params})"),
            &s.run_start_with(ALICE, "team", "portal-export", params),
            named,
        );
    }
    s.assert_unchanged();
}
