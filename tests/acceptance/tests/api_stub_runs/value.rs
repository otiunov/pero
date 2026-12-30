//! Cases 11 to 14: the stub as a value, `Stub::set_run`, and that the runs of a seed change
//! nothing that the commands of 154 and of 156 answer (specification, RV1 to RV4 and RG6;
//! 154, V2 to V4, Q1 and Q10).
//!
//! Two answers of the stub are compared with each other in two places, each under a rule that
//! says that they are equal: a stub and the stub made from its snapshot (154, V4: case 11),
//! and a command of 154 from the stub of a seed and from the stub of the same seed with runs
//! (RG6: case 14). Everywhere else an answer is compared with a text of `values`.

use std::sync::Arc;

use pero_api::stub::{SeedError, Stub};
use pero_contracts::api::RunRef;

use crate::seeds::{
    base, dead, g, misnamed, new_address, nine, q1, q1_c, q1_done, q1_run, r_dead, r_ghost, r_new,
    r_q1, r_xr, runs_u, unread, xr,
};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, NO_RUNS, Started, assert_exactly, assert_is,
    assert_json, assert_page, call_on, chain, list_on, named_body, ok_json, page, record, recorded,
    runs_of, short, show, show_on, space, start, workflow,
};
use crate::values::{AA, D_Q1, D_Q1_C, D_Q1_DONE, D_Q1_RUN, S_Q1_RUN, ST_DAVE, YM2};

#[test]
fn case_11_a_stub_made_from_a_snapshot_answers_as_the_stub_does() {
    let started = start(runs_u());
    let stub = &started.stub;

    // RV1: right after `new`, the snapshot is the seed, with its runs and its mark.
    started.assert_unchanged();
    assert_eq!(stub.snapshot().run_seed(&xr()), Some(&r_xr()));
    assert_eq!(stub.snapshot().run_seed(&dead()), None);

    // A call of `set_run` and a command, both successful.
    started.set_run(q1_run());
    let paused = started.pause(BOB, "sandbox", "adhoc-report");
    assert_eq!(paused.0, 200, "the pause: {}", show(&paused));

    // The copy has the clock of the stub: the clones of a `ManualClock` share one time.
    let copy = match Stub::new(stub.snapshot(), Arc::new(started.clock.clone())) {
        Ok(copy) => copy,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    assert!(
        copy.snapshot() == stub.snapshot(),
        "the snapshot of the copy is not the snapshot of the stub"
    );

    // The same status and the same bytes from the copy and from the stub.
    let lists = [
        (CAROL, "{}"),
        (BOB, "{}"),
        (ERIN, "{}"),
        (DAVE, "{}"),
        (CAROL, r#"{"active":true,"limit":1}"#),
        (
            ALICE,
            r#"{"space":"team","workflow":"portal-export","limit":1}"#,
        ),
    ];
    for (uid, body) in lists {
        let what = format!("run_list with {body} by the user id {uid}");
        let of_stub = list_on(stub, uid, body);
        assert_eq!(of_stub.0, 200, "{what}: {}", show(&of_stub));
        assert_is(
            &format!("{what}, on the copy"),
            &list_on(&copy, uid, body),
            &of_stub,
        );
    }
    let mut shown: Vec<(RunRef, u16)> = nine().into_iter().map(|address| (address, 200)).collect();
    shown.push((dead(), 404));
    for (address, status) in shown {
        let what = format!("run_show of {} by carol", short(&address));
        let of_stub = show_on(stub, CAROL, &address);
        assert_eq!(of_stub.0, status, "{what}: {}", show(&of_stub));
        assert_is(
            &format!("{what}, on the copy"),
            &show_on(&copy, CAROL, &address),
            &of_stub,
        );
    }

    // The state: the snapshot differs from `RUNS_U` by the run of `Q1` and by the paused
    // state of `adhoc-report`, which the pause recorded as 154, W7 says.
    let snapshot = stub.snapshot();
    assert_eq!(snapshot.run_seed(&q1()), Some(&q1_run()));
    assert!(
        snapshot
            .paused_state(&space("sandbox"), &workflow("adhoc-report"))
            .is_some()
    );
    let expected =
        runs_u()
            .seed
            .run(q1_run())
            .paused(recorded("sandbox", "adhoc-report", true, 0, "bob"));
    started.assert_state(&expected);
    assert!(
        copy.snapshot() == expected,
        "the state of the copy is not the expected one"
    );
}

#[test]
fn case_12_set_run_puts_a_run_in_the_place_of_what_the_state_holds_at_its_address() {
    let started = start(runs_u());
    let stub = &started.stub;
    let before = stub.snapshot();

    // 1. The run leaves `queued`. `Started::set_run` holds what RV2 says of every call: it is
    //    `Ok(())`, and the snapshot is the one before it with `.run(run)` applied.
    assert_eq!(
        stub.set_run(q1_run()).map_err(|error| chain(&error)),
        Ok(())
    );
    started.assert_state(&before.clone().run(q1_run()));
    assert_json("Q1 as it runs", &started.show(BOB, &q1()), D_Q1_RUN);
    assert_json(
        "the active runs of sandbox for erin",
        &started.list(ERIN, r#"{"space":"sandbox","active":true}"#),
        &runs_of(&[S_Q1_RUN], None),
    );

    // 2. The run finishes.
    started.set_run(q1_done());
    assert_json("Q1 when it is done", &started.show(BOB, &q1()), D_Q1_DONE);
    assert_exactly(
        "the active runs of erin, when Q1 is done",
        &started.list(ERIN, r#"{"active":true}"#),
        NO_RUNS,
    );

    // 3. Backwards: `set_run` compares the run with nothing that the state holds (RV4).
    started.set_run(r_q1());
    assert_json("Q1 as it was seeded", &started.show(BOB, &q1()), D_Q1);
    started.assert_state(&before);

    // 4. Another copy: the two steps of `YM2C`, both `waiting`, the version 4 and the hash of
    //    `YM2C`. The accepted workflow is not touched.
    started.set_run(q1_c());
    assert_json("Q1 with another copy", &started.show(BOB, &q1()), D_Q1_C);
    let snapshot = stub.snapshot();
    let (sandbox, adhoc) = (space("sandbox"), workflow("adhoc-report"));
    assert_eq!(
        snapshot.accepted_workflow(&sandbox, &adhoc),
        Some(&record(AA))
    );
    assert_eq!(snapshot.workflow_yaml(&sandbox, &adhoc), Some(YM2));

    // 5. A new address.
    started.set_run(r_new());
    assert_page(
        "the newest run of alice",
        &started.list(ALICE, r#"{"limit":1}"#),
        &[new_address()],
        Some(&new_address()),
    );
    assert_eq!(stub.snapshot().run_seed(&new_address()), Some(&r_new()));

    // 6. In the place of a mark: the state then holds the run and no mark at that address.
    let unusable = started.show(ALICE, &dead());
    assert_eq!(unusable.0, 404, "{}", show(&unusable));
    let mid = stub.snapshot();
    assert_eq!(mid.run_seed(&dead()), None);
    started.set_run(r_dead());
    let usable = started.show(ALICE, &dead());
    assert_eq!(
        ok_json("the run in the place of the mark", &usable)["run"]["status"],
        "success",
        "{}",
        show(&usable)
    );
    assert_eq!(stub.snapshot().run_seed(&dead()), Some(&r_dead()));
    started.assert_state(&mid.run(r_dead()));

    // 7. A workflow that the seed does not know, in a space without workflows.
    started.set_run(r_ghost());
    let archived = started.list(BOB, r#"{"space":"archive"}"#);
    assert_page(
        "the runs of archive",
        &archived,
        &[r_ghost().run_ref()],
        None,
    );
    assert_eq!(page("the runs of archive", &archived).runs.len(), 1);

    // 8. The clones share the state.
    let other = stub.clone();
    assert_eq!(
        other.set_run(q1_run()).map_err(|error| chain(&error)),
        Ok(())
    );
    assert_eq!(stub.snapshot().run_seed(&q1()), Some(&q1_run()));
    assert!(
        other.snapshot() == stub.snapshot(),
        "two clones of a stub have two states"
    );

    // The state: what the eight steps put in place, and nothing else.
    started.assert_state(
        &before
            .run(q1_run())
            .run(r_new())
            .run(r_dead())
            .run(r_ghost()),
    );
}

/// After a call of `set_run` that was refused: the snapshot is as before, `Q1` is shown as it
/// was seeded, and the unusable address is still one.
#[track_caller]
fn assert_nothing_changed(what: &str, started: &Started) {
    started.assert_unchanged();
    assert_json(&format!("Q1 after {what}"), &started.show(BOB, &q1()), D_Q1);
    let unusable = started.show(ALICE, &dead());
    assert_eq!(unusable.0, 404, "DEAD after {what}: {}", show(&unusable));
}

#[test]
fn case_13_a_refused_call_of_set_run_changes_nothing() {
    let started = start(runs_u());
    let stub = &started.stub;
    let before = stub.snapshot();

    match stub.set_run(g("ghost")) {
        Err(SeedError::NoSpace { space: found }) => assert_eq!(found, space("ghost")),
        other => panic!("a run in ghost: not NoSpace: {other:?}"),
    }
    assert_nothing_changed("a run in a space that is not defined", &started);

    match stub.set_run(unread(&q1())) {
        Err(SeedError::RunCopy {
            space: found_space,
            workflow: found_workflow,
            run_id,
            ..
        }) => {
            assert_eq!(found_space, space("sandbox"));
            assert_eq!(found_workflow, workflow("adhoc-report"));
            assert_eq!(run_id, q1().run_id);
        }
        other => panic!("a copy that does not read: not RunCopy: {other:?}"),
    }
    assert_nothing_changed("a copy that does not read", &started);

    match stub.set_run(misnamed(&q1())) {
        Err(SeedError::RunName {
            space: found_space,
            workflow: found_workflow,
            run_id,
            found,
        }) => {
            assert_eq!(found_space, space("sandbox"));
            assert_eq!(found_workflow, workflow("adhoc-report"));
            assert_eq!(run_id, q1().run_id);
            assert_eq!(found, workflow("prune"));
        }
        other => panic!("a copy that names prune: not RunName: {other:?}"),
    }
    assert_nothing_changed("a copy that names another workflow", &started);

    // At an address that holds a mark.
    match stub.set_run(unread(&dead())) {
        Err(SeedError::RunCopy { run_id, .. }) => assert_eq!(run_id, dead().run_id),
        other => panic!("a copy that does not read, at DEAD: not RunCopy: {other:?}"),
    }
    assert_nothing_changed("a copy that does not read, at a mark", &started);

    started.assert_state(&before);
    started.assert_unchanged();
}

#[test]
fn case_14_the_runs_of_a_seed_change_nothing_that_the_other_commands_answer() {
    let plain = start(base());
    let full = start(runs_u());

    let team = r#"{"space":"team"}"#;
    let sandbox = r#"{"space":"sandbox"}"#;
    let portal = named_body("team", "portal-export");
    let adhoc = named_body("sandbox", "adhoc-report");
    let prune = named_body("system", "prune");
    let asked: [(u32, &str, &str); 13] = [
        (CAROL, "daemon_status", "{}"),
        (CAROL, "workflow_list", "{}"),
        (CAROL, "workflow_show", &portal),
        (CAROL, "workflow_show", &adhoc),
        (CAROL, "workflow_show", &prune),
        (CAROL, "workflow_schema", "{}"),
        (CAROL, "secret_names", team),
        (CAROL, "secret_names", sandbox),
        (CAROL, "space_vars", team),
        (CAROL, "space_vars", sandbox),
        (BOB, "daemon_status", "{}"),
        (BOB, "workflow_list", "{}"),
        (DAVE, "daemon_status", "{}"),
    ];
    // The same status, which is 200, and the same bytes from both.
    let both = |uid: u32, name: &str, body: &str| -> Answer {
        let what = format!("{name} with {body} by the user id {uid}");
        let of_plain = call_on(&plain.stub, uid, name, body);
        assert_eq!(of_plain.0, 200, "{what}: {}", show(&of_plain));
        let of_full = call_on(&full.stub, uid, name, body);
        assert_is(
            &format!("{what}, with runs in the seed"),
            &of_full,
            &of_plain,
        );
        of_full
    };
    for (uid, name, body) in asked {
        both(uid, name, body);
    }

    // The loads are those of the seed, whatever runs it holds.
    assert_exactly(
        "daemon_status for dave, with runs in the seed",
        &full.call(DAVE, "daemon_status", "{}"),
        ST_DAVE,
    );
    plain.assert_unchanged();
    full.assert_unchanged();

    // A command that changes the state: the same on both.
    both(BOB, "workflow_pause", &adhoc);

    // Each differs from its seed by that pause alone.
    let state = recorded("sandbox", "adhoc-report", true, 0, "bob");
    plain.assert_state(&base().paused(state.clone()));
    full.assert_state(&runs_u().seed.paused(state));
    assert_eq!(full.snapshot().run_seed(&q1()), Some(&r_q1()));
}
