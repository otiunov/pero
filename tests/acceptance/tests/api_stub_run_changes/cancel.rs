//! Cases 30 to 34: `run_cancel` (specification, CA1 to CA6, CC3, CG3, CG5 and CG6; 013,
//! section 7 and A21; 020, A19; 016, B32).
//!
//! The message of a `conflict` and of a `not_found` is checked for its form and for the run
//! id that it names.

use pero_contracts::state::RunRequestKind::Cancel;

use crate::seeds::{dead, e, l, none, p, r_l, r_p, rq, six, st};
use crate::support::{
    ALICE, BOB, CAROL, Started, addr_of, assert_conflict_naming, assert_json,
    assert_not_found_naming, assert_ok, start, t,
};
use crate::values::{S_P_C, d_p_c, run_of, s_st_c};

/// The steps of case 30, which case 31 goes on from: the cancel of `P` by `alice` at `T(9)`
/// in a stub of `RQ`, with every assertion of the case.
fn cancel_of_p() -> Started {
    let s = start(rq());
    s.at(9);

    // The status of the answer is still `running`.
    assert_json(
        "run_cancel(alice, P)",
        &s.run_cancel(ALICE, &p()),
        &run_of(S_P_C),
    );
    // The request, with its caller and the time of the clock.
    assert_json("show(alice, P)", &s.show(ALICE, &p()), &d_p_c());
    s.assert_state(&rq().run(r_p().request(Cancel, "alice", t(9))));
    s
}

#[test]
fn case_30_a_cancel_adds_one_request_and_the_run_keeps_its_status() {
    cancel_of_p();
}

#[test]
fn case_31_a_second_cancel_is_answered_with_success_and_records_nothing() {
    let s = cancel_of_p();
    let before = s.snapshot();
    s.at(20);

    // Whoever calls, and whenever (013, A21).
    for (name, uid) in [("carol", CAROL), ("alice", ALICE)] {
        assert_json(
            &format!("the second run_cancel of P, by {name}"),
            &s.run_cancel(uid, &p()),
            &run_of(S_P_C),
        );
    }
    // One request, of `alice`, at `T(9)`.
    s.assert_state(&before);
    assert_json(
        "show(alice, P), after the second cancel",
        &s.show(ALICE, &p()),
        &d_p_c(),
    );
}

#[test]
fn case_32_every_unfinished_run_is_cancelled_and_no_finished_one() {
    let s = start(six());
    s.at(9);

    // `queued`, `running` and `needs_attention`.
    for k in 0..=2_u8 {
        assert_json(
            &format!("run_cancel(bob, ST({k}))"),
            &s.run_cancel(BOB, &st(usize::from(k)).run_ref()),
            &run_of(&s_st_c(k)),
        );
    }
    // `success`, `failed` and `cancelled`.
    for k in 3..=5 {
        let address = st(k).run_ref();
        assert_conflict_naming(
            &format!("run_cancel(bob, ST({k}))"),
            &s.run_cancel(BOB, &address),
            address.run_id.as_str(),
        );
    }

    let expected = (0..=2).fold(six(), |seed, k| {
        seed.run(st(k).request(Cancel, "bob", t(9)))
    });
    s.assert_state(&expected);
}

#[test]
fn case_33_a_finished_run_that_has_a_cancel_request_is_a_conflict() {
    let s = start(rq());
    assert_conflict_naming(
        "run_cancel(bob, E)",
        &s.run_cancel(BOB, &e()),
        e().run_id.as_str(),
    );
    s.assert_unchanged();
}

#[test]
fn case_34_a_cancel_of_an_address_without_a_run_is_not_found() {
    let s = start(six().run(r_l()));
    let l_id = l().run_id;

    let addresses = [
        // An address that no seed has.
        none(),
        // The unusable address.
        dead(),
        // The run id of a run of another workflow.
        addr_of("sandbox", "wide", l_id.clone()),
        // A workflow that the seed does not know.
        addr_of("sandbox", "ghost", l_id),
    ];
    for address in &addresses {
        assert_not_found_naming(
            &format!("run_cancel(bob, {}/{})", address.workflow, address.run_id),
            &s.run_cancel(BOB, address),
            address.run_id.as_str(),
        );
    }
    s.assert_unchanged();

    // The command needs no record of the workflow: the run of a deleted workflow is
    // cancelled.
    assert_ok(
        "delete(bob, sandbox, wide)",
        &s.delete(BOB, "sandbox", "wide"),
    );
    assert_json(
        "run_cancel(bob, ST(1)), after the delete of its workflow",
        &s.run_cancel(BOB, &st(1).run_ref()),
        &run_of(&s_st_c(1)),
    );
}
