//! Cases 26 to 29: `run_resume` (specification, RE1 to RE5, CA3, CC3, CG3 and CG5 to CG7;
//! 013, section 7; 016, B32).
//!
//! No test resumes a run twice. The message of a `conflict` and of a `not_found` is checked
//! for its form and for the run id that it names.

use pero_contracts::state::RunRequestKind::{Cancel, Resume};

use crate::seeds::{dead, l, none, r_l, rq, six, st};
use crate::support::{
    BOB, CAROL, addr_of, assert_conflict_naming, assert_json, assert_not_found_naming, assert_ok,
    start, t,
};
use crate::values::{S_L, d_l_cr, d_l_r, run_of, s_l_c, s_st};

#[test]
fn case_26_a_resume_adds_one_request_and_the_run_still_needs_attention() {
    let s = start(rq());
    s.at(7);

    // The status of the answer is still `needs_attention`.
    assert_json("run_resume(bob, L)", &s.run_resume(BOB, &l()), &run_of(S_L));
    // The request, with its caller and the time of the clock.
    assert_json("show(bob, L)", &s.show(BOB, &l()), &d_l_r());
    s.assert_state(&rq().run(r_l().request(Resume, "bob", t(7))));
}

#[test]
fn case_27_a_run_that_has_a_cancel_request_is_resumed() {
    let s = start(rq());

    // A cancel of a run that needs attention is recorded.
    s.at(9);
    assert_json(
        "run_cancel(carol, L)",
        &s.run_cancel(CAROL, &l()),
        &run_of(&s_l_c()),
    );
    // The resume after it too, and its answer keeps `cancel_requested` true.
    s.at(11);
    assert_json(
        "run_resume(bob, L)",
        &s.run_resume(BOB, &l()),
        &run_of(&s_l_c()),
    );
    // The two requests in the order of the calls, each with its caller and its time.
    assert_json("show(bob, L)", &s.show(BOB, &l()), &d_l_cr());
    s.assert_state(
        &rq().run(
            r_l()
                .request(Cancel, "carol", t(9))
                .request(Resume, "bob", t(11)),
        ),
    );
}

#[test]
fn case_28_only_a_run_that_needs_attention_is_resumed() {
    let s = start(six());

    // `queued`, `running`, `success`, `failed` and `cancelled`.
    for k in [0, 1, 3, 4, 5] {
        let address = st(k).run_ref();
        assert_conflict_naming(
            &format!("run_resume(bob, ST({k}))"),
            &s.run_resume(BOB, &address),
            address.run_id.as_str(),
        );
    }
    s.assert_unchanged();

    assert_json(
        "run_resume(bob, ST(2))",
        &s.run_resume(BOB, &st(2).run_ref()),
        &run_of(&s_st(2)),
    );
}

#[test]
fn case_29_a_resume_of_an_address_without_a_run_is_not_found() {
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
            &format!("run_resume(bob, {}/{})", address.workflow, address.run_id),
            &s.run_resume(BOB, address),
            address.run_id.as_str(),
        );
    }
    s.assert_unchanged();

    // The command needs no record of the workflow: the run of a deleted workflow is resumed.
    assert_ok(
        "delete(bob, sandbox, wide)",
        &s.delete(BOB, "sandbox", "wide"),
    );
    assert_ok(
        "run_resume(bob, ST(2)), after the delete of its workflow",
        &s.run_resume(BOB, &st(2).run_ref()),
    );
}
