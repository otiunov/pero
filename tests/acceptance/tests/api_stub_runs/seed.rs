//! Cases 7 to 10: the runs of a seed and the two steps that they add to the check of a seed
//! (specification, RS7 to RS10; 154, 5.6).
//!
//! A test names the variant of `SeedError` that it expects and treats every other result as a
//! failure with a wildcard arm. No test matches the enum exhaustively: a later task may add a
//! variant.

use std::error::Error;

use pero_api::stub::{RunSeed, Seed, SeedError};
use pero_contracts::api::{ManagedBy, RunRef};
use pero_contracts::state::RunStatus;

use crate::seeds::{
    E, base, day, dead, e1, e2, e3, empty, g, line, misnamed, pa, pb, q1, q1_run, r_e1, r_e2, r_q1,
    r_xr, runs, runs_u, times, unread, xr,
};
use crate::support::{
    CAROL, Listed, addr, assert_accepted, chain, record, refused_seed, show, space, start, workflow,
};
use crate::values::{AA, UNREAD, YM2, YM2A};

#[test]
fn case_07_a_seed_holds_a_run_a_mark_or_nothing_at_an_address() {
    assert_eq!(empty().run_seed(&xr()), None);

    let seed = base().run(r_q1());
    assert_eq!(seed.run_seed(&q1()), Some(&r_q1()));
    // The run id of `Q1` under another workflow of its space and under its workflow in
    // another space, and another run id of its workflow.
    assert_eq!(seed.run_seed(&e1()), None);
    assert_eq!(
        seed.run_seed(&addr("team", "adhoc-report", q1().run_id.as_str())),
        None
    );
    assert_eq!(
        seed.run_seed(&addr("sandbox", "zeta-wf", q1().run_id.as_str())),
        None
    );

    // A later call takes the place of an earlier one, whichever of the two it was.
    assert_eq!(
        base().run(r_q1()).run(q1_run()).run_seed(&q1()),
        Some(&q1_run())
    );
    assert_eq!(base().run(r_q1()).unusable_run(&q1()).run_seed(&q1()), None);
    assert_eq!(
        base().unusable_run(&q1()).run(r_q1()).run_seed(&q1()),
        Some(&r_q1())
    );

    // Runs with one run id do not touch each other.
    let both = base().run(r_e1()).run(r_e2());
    assert_eq!(both.run_seed(&e1()), Some(&r_e1()));
    assert_eq!(both.run_seed(&e2()), Some(&r_e2()));

    // Equality: the order of the calls does not matter.
    assert_eq!(
        base().run(r_e1()).run(r_q1()),
        base().run(r_q1()).run(r_e1())
    );
    let team = space("team");
    assert_eq!(
        empty().run(r_xr()).space(&team, ManagedBy::Folder),
        empty().space(&team, ManagedBy::Folder).run(r_xr())
    );
    // A run and a mark are part of the value.
    assert_ne!(base().run(r_q1()), base());
    assert_ne!(base().unusable_run(&q1()), base());
    assert_ne!(base().unusable_run(&q1()), base().run(r_q1()));
    assert_ne!(base().run(r_q1()), base().run(q1_run()));
    // An address holds a run or a mark, never both: the later call leaves nothing of the
    // earlier one.
    assert_eq!(
        base().run(r_q1()).unusable_run(&q1()),
        base().unusable_run(&q1())
    );
    assert_eq!(base().unusable_run(&q1()).run(r_q1()), base().run(r_q1()));
    assert_eq!(
        base().unusable_run(&q1()).unusable_run(&q1()),
        base().unusable_run(&q1())
    );
    assert_eq!(base().run(r_q1()).run(r_q1()), base().run(r_q1()));
    // No stub is started.
}

/// `Stub::new` refuses the seed with `NoSpace` and this space.
#[track_caller]
fn assert_no_space(what: &str, seed: Seed, expected: &str) {
    match refused_seed(seed) {
        SeedError::NoSpace { space: found } => assert_eq!(found, space(expected), "{what}"),
        other => panic!("{what}: not NoSpace: {}", chain(&other)),
    }
}

/// `Stub::new` refuses the seed with `Hash` for `adhoc-report` of `sandbox`: the record `AA`
/// with the text `YM2A`.
#[track_caller]
fn assert_hash_of_adhoc(what: &str, seed: Seed) {
    match refused_seed(seed) {
        SeedError::Hash {
            space: found_space,
            workflow: found_workflow,
            ..
        } => {
            assert_eq!(found_space, space("sandbox"), "{what}");
            assert_eq!(found_workflow, workflow("adhoc-report"), "{what}");
        }
        other => panic!("{what}: not Hash: {}", chain(&other)),
    }
}

#[test]
fn case_08_a_run_in_a_space_that_is_not_defined_is_refused_after_the_steps_of_154() {
    assert_no_space("EMPTY with R_XR", empty().run(r_xr()), "team");
    assert_no_space("a run in ghost", base().run(g("ghost")), "ghost");
    assert_no_space(
        "an unusable address in ghost",
        base().unusable_run(&addr("ghost", "portal-export", E)),
        "ghost",
    );
    // The least such space, in the order of `SpaceName`, a run or an unusable address alike.
    assert_no_space(
        "runs in zeta and alpha and an unusable address in beta",
        base()
            .run(g("zeta"))
            .run(g("alpha"))
            .unusable_run(&addr("beta", "x", E)),
        "alpha",
    );
    assert_no_space(
        "a run in beta and an unusable address in aaa",
        base().run(g("beta")).unusable_run(&addr("aaa", "x", E)),
        "aaa",
    );

    // The steps of 154 come first.
    assert_hash_of_adhoc(
        "a run in ghost and a record with another text",
        base().run(g("ghost")).workflow(record(AA), YM2A),
    );
    let archive = space("archive");
    match refused_seed(base().run(g("ghost")).parent(&archive, &archive)) {
        SeedError::OwnParent { space: found } => assert_eq!(found, archive),
        other => panic!("not OwnParent: {}", chain(&other)),
    }
    // A run names its space for step 6 only: step 1 finds `zzz`, though `aaa` is less.
    assert_no_space(
        "a run in aaa and a parent zzz",
        base().run(g("aaa")).parent(&archive, &space("zzz")),
        "zzz",
    );

    // A run in a space without workflows.
    assert_accepted("a run in archive", base().run(g("archive")));
}

/// `Stub::new` refuses the seed with `RunCopy` at this address, and its source is the error
/// with which `pero_workflow::parse` refuses `UNREAD` in the test.
#[track_caller]
fn assert_run_copy(what: &str, seed: Seed, address: &RunRef) {
    let unread_error = match pero_workflow::parse(UNREAD) {
        Ok(_) => panic!("UNREAD reads, and the case needs a text that does not"),
        Err(error) => error,
    };
    let error = refused_seed(seed);
    match &error {
        SeedError::RunCopy {
            space: found_space,
            workflow: found_workflow,
            run_id,
            source,
        } => {
            assert_eq!(found_space, &address.space, "{what}");
            assert_eq!(found_workflow, &address.workflow, "{what}");
            assert_eq!(run_id, &address.run_id, "{what}");
            assert_eq!(source.to_string(), unread_error.to_string(), "{what}");
        }
        other => panic!("{what}: not RunCopy: {}", chain(other)),
    }
    assert!(error.source().is_some(), "{what}: {}", chain(&error));
}

/// `Stub::new` refuses the seed with `RunName` at this address and this name of the copy.
#[track_caller]
fn assert_run_name(what: &str, seed: Seed, address: &RunRef, found_name: &str) {
    match refused_seed(seed) {
        SeedError::RunName {
            space: found_space,
            workflow: found_workflow,
            run_id,
            found,
        } => {
            assert_eq!(found_space, address.space, "{what}");
            assert_eq!(found_workflow, address.workflow, "{what}");
            assert_eq!(run_id, address.run_id, "{what}");
            assert_eq!(found, workflow(found_name), "{what}");
        }
        other => panic!("{what}: not RunName: {}", chain(&other)),
    }
}

#[test]
fn case_09_a_run_whose_copy_does_not_read_or_names_another_workflow_is_refused() {
    assert_run_copy(
        "a copy that does not read",
        base().run(unread(&pa())),
        &pa(),
    );
    assert_run_name(
        "a copy that names another workflow",
        base().run(RunSeed::new(&pa(), 1, YM2, RunStatus::Queued, day())),
        &pa(),
        "adhoc-report",
    );

    // The order of the runs: the space first, then the workflow, then the run id, rising,
    // which is not the list order.
    assert_run_name(
        "the space first",
        base().run(unread(&e3())).run(misnamed(&e2())),
        &e2(),
        "prune",
    );
    assert_run_name(
        "then the workflow",
        base().run(unread(&pa())).run(misnamed(&e3())),
        &e3(),
        "prune",
    );
    assert_run_copy(
        "then the run id, rising",
        base().run(misnamed(&pb())).run(unread(&pa())),
        &pa(),
    );
    // The order of the calls plays no part.
    assert_run_copy(
        "then the run id, rising, with the calls in the other order",
        base().run(unread(&pa())).run(misnamed(&pb())),
        &pa(),
    );

    // Step 6 comes before step 7.
    match refused_seed(base().run(unread(&pa())).run(g("ghost"))) {
        SeedError::NoSpace { space: found } => assert_eq!(found, space("ghost")),
        other => panic!("not NoSpace: {}", chain(&other)),
    }
    // The steps of 154 come before both.
    match refused_seed(base().run(unread(&pa())).workflow(record(AA), YM2A)) {
        SeedError::Hash {
            space: found_space,
            workflow: found_workflow,
            ..
        } => {
            assert_eq!(found_space, space("sandbox"));
            assert_eq!(found_workflow, workflow("adhoc-report"));
        }
        other => panic!("not Hash: {}", chain(&other)),
    }

    // An unusable address has no copy.
    assert_accepted("an unusable address", base().unusable_run(&pa()));
}

#[test]
fn case_10_a_seed_with_what_the_two_steps_do_not_check_is_accepted() {
    let seeds: [(&str, Listed); 4] = [
        // Runs of four workflows without a record; `E1` with another version and text than
        // the record; four runs with one run id; a rerun based on a run that the seed does
        // not hold, with a step reused from it; requests of both kinds.
        ("RUNS", runs()),
        // An unusable address beside the runs of its workflow, and one of a workflow that the
        // seed does not know, in a space without workflows.
        (
            "RUNS_U with an unusable address in archive",
            runs_u().unusable_run(&addr("archive", "ghost-wf", E)),
        ),
        // Ten runs of one workflow, several of them running.
        ("LINE(qanrfcaaqq)", line("qanrfcaaqq")),
        // No run at all.
        ("LINE(u×5)", line(&times('u', 5))),
    ];
    for (what, seed) in seeds {
        let started = start(seed);
        let answer = started.list(CAROL, "{}");
        assert_eq!(answer.0, 200, "{what}: {}", show(&answer));
        started.assert_unchanged();
    }
    // The mark of `RUNS_U` is where the seed says.
    assert_eq!(runs_u().seed.run_seed(&dead()), None);
    assert_ne!(runs_u().seed, runs().seed);
}
