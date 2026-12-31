//! Cases 14 to 17: `max_runs` and `on_overlap` of the accepted definition, for a start
//! (specification, LM2, ID2 and CG3; 013, section 7; 5.7).
//!
//! The cases keep to the states that LM2 names: every unfinished run of the workflow that is
//! started is a seeded run that is `running`, one seeded `queued` run beside `max_runs`
//! running ones, or a run that a command of the stub created. No workflow that is started
//! here has a run that needs attention. The message of a `conflict` is checked for its form
//! and for the workflow that it names.

use pero_contracts::state::RunStatus::{Cancelled, Failed, Queued, Running, Success};

use crate::seeds::{ch, n1, r_p, u};
use crate::support::{BOB, assert_conflict_naming, assert_json, start, ts};
use crate::values::{I0, I1, I2, S_N1, run_of, s_n1_at, s_n4, s_new};

#[test]
fn case_14_one_run_at_once_by_default_and_only_an_unfinished_run_of_the_workflow_counts() {
    // The default: one run, and no queue.
    let s = start(ch().run(u("adhoc-report", 0, Running)));
    assert_conflict_naming(
        "run_start(bob, sandbox, adhoc-report), beside a running run",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        "adhoc-report",
    );
    s.assert_unchanged();
    // A run of another workflow takes no place.
    assert_json(
        "run_start(bob, sandbox, typed), beside a running run of adhoc-report",
        &s.run_start(BOB, "sandbox", "typed"),
        &run_of(&s_n4()),
    );

    // Finished runs of the workflow, and running runs of another workflow and of another
    // space, take no place.
    let s = start(
        ch().run(u("adhoc-report", 0, Success))
            .run(u("adhoc-report", 1, Failed))
            .run(u("adhoc-report", 2, Cancelled))
            .run(u("wide", 0, Running))
            .run(r_p()),
    );
    assert_json(
        "run_start(bob, sandbox, adhoc-report), beside three finished runs",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );
}

#[test]
fn case_15_two_runs_at_once_without_a_queue() {
    // One run of two.
    let s = start(ch().run(u("pair", 0, Running)));
    assert_json(
        "run_start(bob, sandbox, pair), beside one running run",
        &s.run_start(BOB, "sandbox", "pair"),
        &run_of(&s_new("pair", I0)),
    );

    // Two runs of two: the next would be skipped. The finished run takes no place.
    let s = start(
        ch().run(u("pair", 0, Running))
            .run(u("pair", 1, Running))
            .run(u("pair", 2, Success)),
    );
    assert_conflict_naming(
        "run_start(bob, sandbox, pair), beside two running runs",
        &s.run_start(BOB, "sandbox", "pair"),
        "pair",
    );
    s.assert_unchanged();
}

#[test]
fn case_16_two_runs_at_once_and_a_queue_of_one() {
    // Two runs of two: the queue is free.
    let s = start(ch().run(u("wide", 0, Running)).run(u("wide", 1, Running)));
    assert_json(
        "run_start(bob, sandbox, wide), beside two running runs",
        &s.run_start(BOB, "sandbox", "wide"),
        &run_of(&s_new("wide", I0)),
    );

    // Two runs of two, and the queue of one is taken.
    let s = start(
        ch().run(u("wide", 0, Running))
            .run(u("wide", 1, Running))
            .run(u("wide", 2, Queued)),
    );
    assert_conflict_naming(
        "run_start(bob, sandbox, wide), beside two running runs and a queued one",
        &s.run_start(BOB, "sandbox", "wide"),
        "wide",
    );
    s.assert_unchanged();
}

#[test]
fn case_17_the_runs_that_the_stub_created_take_their_places() {
    let s = start(ch());

    // One run at once: the second start is turned down, and nothing changes, the entropy
    // included.
    assert_json(
        "the first run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );
    let before = s.snapshot();
    assert_conflict_naming(
        "the second run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        "adhoc-report",
    );
    s.assert_state(&before);
    s.assert_state(&ch().run(n1()).entropy(1));

    // Two runs at once, no queue.
    for (number, run_id) in [("first", I1), ("second", I2)] {
        assert_json(
            &format!("the {number} run_start(bob, sandbox, pair)"),
            &s.run_start(BOB, "sandbox", "pair"),
            &run_of(&s_new("pair", run_id)),
        );
    }
    assert_conflict_naming(
        "the third run_start(bob, sandbox, pair)",
        &s.run_start(BOB, "sandbox", "pair"),
        "pair",
    );

    // Two runs at once and a queue of one.
    for (number, run_id) in [
        ("first", "2026-12-25T03-00-00Z_0003"),
        ("second", "2026-12-25T03-00-00Z_0004"),
        ("third", "2026-12-25T03-00-00Z_0005"),
    ] {
        assert_json(
            &format!("the {number} run_start(bob, sandbox, wide)"),
            &s.run_start(BOB, "sandbox", "wide"),
            &run_of(&s_new("wide", run_id)),
        );
    }
    assert_conflict_naming(
        "the fourth run_start(bob, sandbox, wide)",
        &s.run_start(BOB, "sandbox", "wide"),
        "wide",
    );

    // A finished run takes no place: the test ends the first run, and the workflow starts
    // again.
    s.set_run(
        n1().status(Success)
            .ended_at(ts("2026-12-25T03:00:30.000Z")),
    );
    assert_json(
        "run_start(bob, sandbox, adhoc-report), after its first run has ended",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(&s_n1_at("2026-12-25T03-00-00Z_0006")),
    );
}
