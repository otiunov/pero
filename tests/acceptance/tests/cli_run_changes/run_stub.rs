//! Cases 11 to 17: `pero run` against the stub engine (specification, RUN1 to RUN4, CNV1 to
//! CNV5, PAR1, PAR6, 5.3, 5.4 and 5.5).
//!
//! The command runs in the test process, with a `Client` on the socket of a `Sandbox`. What a
//! case rests on is frozen by 159: the parameters and the `overridden` names of a started run
//! (ST5), who started it (CC3), and that an answer with an error changed nothing (CG3). A
//! message of the stub is the message that the same server gives to the same request. Every
//! case that sends a faulty parameter sends exactly one.

use std::collections::BTreeSet;

use pero_api::cli::{RunArgs, run};
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, ErrorCode};
use pero_contracts::state::Trigger;

use crate::kit::{
    LIVE, SHOW, api, demo, full, json, listed, live, named, names, nobody, one_json_line,
    params_of, run_id, shown, start, succeeded, tester, the_one_listed,
};
use crate::support::{On, parsed, space, stub, workflow};

#[tokio::test(flavor = "local")]
async fn case_11_run_with_four_params_starts_a_run_with_the_typed_values() {
    let on = stub(demo(AccessLevel::Member));

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&[
                "demo",
                "export",
                "--param",
                "limit=250",
                "--param",
                "full_refresh=true",
                "--param",
                "region=us",
                "--param",
                "label=a=b",
            ]),
        )
        .await;

    succeeded(&called);
    let new = the_one_listed(&on);
    called.assert_ok(&format!("{new}\n"));
    let detail = shown(&on, new.as_str());
    assert_eq!(
        params_of(&detail),
        json(r#"{"full_refresh":true,"label":"a=b","limit":250,"region":"us"}"#)
    );
    assert_eq!(
        detail.overridden,
        names(&["full_refresh", "label", "limit", "region"])
    );
    assert_eq!(detail.run.trigger, Trigger::Manual);
    assert_eq!(detail.run.started_by, tester());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_12_run_with_json_and_a_param_prints_the_answer_on_one_line() {
    let on = stub(demo(AccessLevel::Member));

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&["demo", "export", "--json", "--param", "limit=0.5"]),
        )
        .await;

    let answer = one_json_line(&called);
    assert_eq!(answer.run.space, space("demo"));
    assert_eq!(answer.run.workflow, workflow("export"));
    assert_eq!(the_one_listed(&on), answer.run.run_id);
    let detail = shown(&on, answer.run.run_id.as_str());
    assert_eq!(
        params_of(&detail),
        json(r#"{"full_refresh":false,"label":"plain","limit":0.5,"region":"eu"}"#)
    );
    assert_eq!(detail.overridden, names(&["limit"]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_13_run_without_a_param_starts_a_run_with_the_defaults() {
    let on = stub(demo(AccessLevel::Member));

    let called = on.call(run, parsed::<RunArgs>(&["demo", "export"])).await;

    succeeded(&called);
    let new = the_one_listed(&on);
    called.assert_ok(&format!("{new}\n"));
    let detail = shown(&on, new.as_str());
    assert_eq!(
        params_of(&detail),
        json(r#"{"full_refresh":false,"label":"plain","limit":10,"region":"eu"}"#)
    );
    assert_eq!(detail.overridden, names(&[]));
    assert_eq!(detail.run.started_by, tester());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_14_an_empty_value_is_sent_as_the_empty_text() {
    let on = stub(demo(AccessLevel::Member));

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&["demo", "export", "--param", "label="]),
        )
        .await;

    succeeded(&called);
    let new = the_one_listed(&on);
    called.assert_ok(&format!("{new}\n"));
    let detail = shown(&on, new.as_str());
    assert_eq!(detail.params.get("label"), Some(&json(r#""""#)));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_15_the_daemon_judges_a_value_and_a_name_and_the_command_fails_with_its_message() {
    // The argument of `--param`, and the `params` of the start request that it gives.
    let rows = [
        ("ghost=1", r#"{"ghost":"1"}"#),
        ("limit=abc", r#"{"limit":"abc"}"#),
        ("limit=", r#"{"limit":""}"#),
        ("limit= 250", r#"{"limit":" 250"}"#),
        ("full_refresh=yes", r#"{"full_refresh":"yes"}"#),
        ("full_refresh=True", r#"{"full_refresh":"True"}"#),
        ("region=asia", r#"{"region":"asia"}"#),
        ("region=", r#"{"region":""}"#),
    ];

    for (given, params) in rows {
        let on = stub(demo(AccessLevel::Member));

        let called = on
            .call(
                run,
                parsed::<RunArgs>(&["demo", "export", "--param", given]),
            )
            .await;

        let error = called.assert_failed_silently();
        assert_eq!(api(error), ErrorCode::Invalid, "{given:?}");
        assert_eq!(
            called.line(),
            on.msg("run_start", &start(params)),
            "{given:?}"
        );
        assert!(listed(&on).is_empty(), "{given:?}");
        on.stop();
    }
}

/// One row of case 16: on a new stub of the seed, `run` with these arguments fails with this
/// code, nothing written, and with the message that the server gives to this request. Returns
/// the server, for what the row says of it afterwards.
async fn start_fails(seed: Seed, args: &[&str], code: ErrorCode, name: &str, body: &str) -> On {
    let on = stub(seed);

    let called = on.call(run, parsed::<RunArgs>(args)).await;

    let error = called.assert_failed_silently();
    assert_eq!(api(error), code, "{args:?}");
    assert_eq!(called.line(), on.msg(name, body), "{args:?}");
    on
}

#[tokio::test(flavor = "local")]
async fn case_16_the_other_errors_of_a_start_are_the_messages_of_the_daemon() {
    let one = start(r#"{"limit":1}"#);

    // (a) A space that the caller does not see: the first request fails.
    let on = start_fails(
        demo(AccessLevel::Member),
        &["ghost", "export", "--param", "limit=1"],
        ErrorCode::NotFound,
        "workflow_show",
        &named("ghost", "export"),
    )
    .await;
    on.stop();

    // (b) A workflow without an accepted version.
    let on = start_fails(
        demo(AccessLevel::Member),
        &["demo", "ghost", "--param", "limit=1"],
        ErrorCode::NotFound,
        "workflow_show",
        &named("demo", "ghost"),
    )
    .await;
    on.stop();

    // (c) A reader may ask `workflow_show` and may not start.
    let on = start_fails(
        demo(AccessLevel::Reader),
        &["demo", "export", "--param", "limit=1"],
        ErrorCode::Forbidden,
        "run_start",
        &one,
    )
    .await;
    assert!(listed(&on).is_empty());
    on.stop();

    // (d) A caller that the daemon does not know.
    let on = start_fails(
        nobody(),
        &["demo", "export", "--param", "limit=1"],
        ErrorCode::Unauthenticated,
        "workflow_show",
        SHOW,
    )
    .await;
    on.stop();

    // (e) The limit on parallel runs: one seeded run is running.
    let on = start_fails(
        demo(AccessLevel::Member).run(live()),
        &["demo", "export", "--param", "limit=1"],
        ErrorCode::Conflict,
        "run_start",
        &one,
    )
    .await;
    assert_eq!(listed(&on), BTreeSet::from([run_id(LIVE)]));
    on.stop();

    // (f) A reader, without a parameter: the one request is refused.
    let on = start_fails(
        demo(AccessLevel::Reader),
        &["demo", "export"],
        ErrorCode::Forbidden,
        "run_start",
        SHOW,
    )
    .await;
    assert!(listed(&on).is_empty());
    on.stop();

    // (g) A caller that the daemon does not know, without a parameter.
    let on = start_fails(
        nobody(),
        &["demo", "export"],
        ErrorCode::Unauthenticated,
        "run_start",
        SHOW,
    )
    .await;
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_17_a_start_that_finds_no_free_run_id_fails_with_internal() {
    let on = stub(full(demo(AccessLevel::Member)));

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&["demo", "export", "--param", "limit=1"]),
        )
        .await;

    let error = called.assert_failed_silently();
    assert_eq!(api(error), ErrorCode::Internal);
    // The case asks the server nothing more.
    on.stop();
}
