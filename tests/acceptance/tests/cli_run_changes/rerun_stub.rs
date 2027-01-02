//! Cases 18 to 21: `pero rerun` against the stub engine (specification, RER1, RER2, 5.4 and
//! 5.5).
//!
//! What a case rests on is frozen by 159: the trigger, the interval and the run attempt of a
//! rerun (RR7), who started it (CC3), that a running base refuses a rerun and a finished one
//! does not (RR6), and that an answer with an error changed nothing (CG3). The base of every
//! accepted rerun is the finished run `DONE`, and no case compares the parameters of a rerun.

use pero_api::cli::{RerunArgs, rerun};
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, ErrorCode};
use pero_contracts::state::Trigger;

use crate::kit::{
    DONE, GONE, LIVE, api, day, demo, done, full, listed, live, nobody, one_json_line, rerun_body,
    rerun_of, run_id, runs, shown, step, succeeded, tester, the_other_listed,
};
use crate::support::{parsed, stub};

#[tokio::test(flavor = "local")]
async fn case_18_rerun_starts_a_new_run_from_the_step_and_prints_its_run_id() {
    let on = stub(demo(AccessLevel::Member).run(done()));

    let called = on
        .call(
            rerun,
            parsed::<RerunArgs>(&["demo", "export", DONE, "--from", "load"]),
        )
        .await;

    succeeded(&called);
    let new = the_other_listed(&on, DONE);
    called.assert_ok(&format!("{new}\n"));
    let detail = shown(&on, new.as_str());
    assert_eq!(
        detail.run.trigger,
        Trigger::Rerun {
            based_on: run_id(DONE),
            from_step: step("load"),
        }
    );
    assert_eq!(detail.run.interval, day());
    assert_eq!(detail.run_attempt, 2);
    assert_eq!(detail.run.started_by, tester());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_19_rerun_with_json_prints_the_answer_on_one_line() {
    let on = stub(demo(AccessLevel::Member).run(done()));

    let called = on
        .call(
            rerun,
            parsed::<RerunArgs>(&["demo", "export", DONE, "--from", "fetch", "--json"]),
        )
        .await;

    let answer = one_json_line(&called);
    assert_ne!(answer.run.run_id, run_id(DONE));
    assert_eq!(the_other_listed(&on, DONE), answer.run.run_id);
    assert_eq!(
        answer.run.trigger,
        Trigger::Rerun {
            based_on: run_id(DONE),
            from_step: step("fetch"),
        }
    );
    assert_eq!(answer.run.started_by, tester());
    on.stop();
}

/// One row of case 20: on a new stub of the seed, `rerun` with these arguments fails with this
/// code, nothing written, and with the message that the server gives to `run_rerun` with this
/// body. With `lists`, the runs that the server lists are the same before and afterwards.
async fn rerun_fails(seed: Seed, args: &[&str], code: ErrorCode, body: &str, lists: bool) {
    let on = stub(seed);
    let before = lists.then(|| listed(&on));

    let called = on.call(rerun, parsed::<RerunArgs>(args)).await;

    let error = called.assert_failed_silently();
    assert_eq!(api(error), code, "{args:?}");
    assert_eq!(called.line(), on.msg("run_rerun", body), "{args:?}");
    if let Some(before) = before {
        assert_eq!(listed(&on), before, "{args:?}");
    }
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_20_the_errors_of_a_rerun_are_the_messages_of_the_daemon() {
    // `TWO`: the finished run and the running one.
    let two = || demo(AccessLevel::Member).run(done()).run(live());

    // (a) A run that does not exist.
    rerun_fails(
        two(),
        &["demo", "export", GONE, "--from", "load"],
        ErrorCode::NotFound,
        &rerun_body(GONE, "load"),
        true,
    )
    .await;
    // (b) A step that the accepted version does not have.
    rerun_fails(
        two(),
        &["demo", "export", DONE, "--from", "ghost"],
        ErrorCode::Invalid,
        &rerun_body(DONE, "ghost"),
        true,
    )
    .await;
    // (c) The base is running.
    rerun_fails(
        two(),
        &["demo", "export", LIVE, "--from", "load"],
        ErrorCode::Conflict,
        &rerun_body(LIVE, "load"),
        true,
    )
    .await;
    // (d) The limit on parallel runs: the base is finished, and one run is running.
    rerun_fails(
        two(),
        &["demo", "export", DONE, "--from", "load"],
        ErrorCode::Conflict,
        &rerun_body(DONE, "load"),
        true,
    )
    .await;
    // (e) A space that the caller does not see.
    rerun_fails(
        two(),
        &["ghost", "export", DONE, "--from", "load"],
        ErrorCode::NotFound,
        &rerun_of("ghost", "export", DONE, "load"),
        true,
    )
    .await;
    // (f) A workflow without an accepted version.
    rerun_fails(
        two(),
        &["demo", "ghost", DONE, "--from", "load"],
        ErrorCode::NotFound,
        &rerun_of("demo", "ghost", DONE, "load"),
        true,
    )
    .await;
    // (g) A reader.
    rerun_fails(
        runs(AccessLevel::Reader),
        &["demo", "export", DONE, "--from", "load"],
        ErrorCode::Forbidden,
        &rerun_body(DONE, "load"),
        true,
    )
    .await;
    // (h) A caller that the daemon does not know: it would be refused the list too.
    rerun_fails(
        nobody(),
        &["demo", "export", DONE, "--from", "load"],
        ErrorCode::Unauthenticated,
        &rerun_body(DONE, "load"),
        false,
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_21_a_rerun_that_finds_no_free_run_id_fails_with_internal() {
    let on = stub(full(demo(AccessLevel::Member).run(done())));

    let called = on
        .call(
            rerun,
            parsed::<RerunArgs>(&["demo", "export", DONE, "--from", "load"]),
        )
        .await;

    let error = called.assert_failed_silently();
    assert_eq!(api(error), ErrorCode::Internal);
    // The case asks the server nothing more.
    on.stop();
}
