//! Cases 28 to 33: the requests and the output of the four commands, through `Canned`
//! (specification, RUN1, RUN2, RUN4, RUN5, CNV1 to CNV6, RER1, RER2, RES1, RES2, CAN1 to CAN3,
//! ALL3, SEC2, 5.3 and 5.4).
//!
//! Every case serves the `Canned` dispatch of `support`: the answer of a command is a body of
//! the test cases, and the record of the requests shows what a command sent, in which order.
//! The comparison of a request is one of JSON values: the number `3` and the number `3.0` are
//! different values, and so are `250` and `"250"`.

use pero_api::cli::{
    CancelArgs, OutputArgs, ParamArgs, RerunArgs, ResumeArgs, RunArgs, cancel, rerun, resume, run,
};
use pero_contracts::api::{
    RunCancelRequest, RunRerunRequest, RunResumeRequest, RunStartRequest, WorkflowShowRequest,
};

use crate::kit::{
    CANCEL_NEW, LIVE, LOST, R, R_ODD, RESUME_NEW, SHOW, W, W_ODD, addr, json, new_line, r_asked,
    rerun_body, start,
};
use crate::support::{Canned, On, assert_safe_lines, canned, parsed, reads, space, workflow};

/// `canned` with the status 200 and this body for each of these commands.
fn serving(answers: &[(&str, &str)]) -> On {
    canned(answers.iter().fold(Canned::new(), |canned, (name, body)| {
        canned.answer(name, 200, *body)
    }))
}

/// `canned` with `workflow_show` → 200 and this body, and `run_start` → 200 `R`.
fn serving_a_start(definitions: &str) -> On {
    reads::<WorkflowShowRequest>(definitions);
    reads::<RunStartRequest>(R);
    serving(&[("workflow_show", definitions), ("run_start", R)])
}

#[tokio::test(flavor = "local")]
async fn case_28_run_without_a_param_sends_the_one_start_request_of_152() {
    reads::<RunStartRequest>(R);
    let on = serving(&[("run_start", R)]);

    // The arguments are built as a literal: `RunArgs` has exactly these four public fields.
    let called = on
        .call(
            run,
            RunArgs {
                space: space("demo"),
                workflow: workflow("export"),
                output: OutputArgs { json: false },
                params: ParamArgs::default(),
            },
        )
        .await;

    called.assert_ok(&new_line());
    // No member `params`, and no `workflow_show`.
    on.assert_requests(&[("run_start", SHOW)]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_29_run_with_params_asks_the_definitions_and_sends_each_value_in_its_type() {
    let on = serving_a_start(W);

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&[
                "demo",
                "export",
                "--param",
                "limit=1e3",
                "--param",
                "full_refresh=false",
                "--param",
                "ghost=true",
                "--param",
                "label=250",
                "--param",
                "region=250",
            ]),
        )
        .await;

    called.assert_ok(&new_line());
    on.assert_requests(&[
        ("workflow_show", SHOW),
        (
            "run_start",
            &start(
                r#"{"full_refresh":false,"ghost":"true","label":"250","limit":1000.0,"region":"250"}"#,
            ),
        ),
    ]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_30_the_rows_of_the_conversion() {
    // The comparison of the requests tells these apart.
    assert_ne!(json("3"), json("3.0"));
    assert_ne!(json("1000"), json("1000.0"));
    assert_ne!(json("250"), json(r#""250""#));

    // The argument of `--param`, and the `params` of the start request that it gives.
    let rows = [
        // A number text is sent as the JSON number that `serde_json` reads from it.
        ("limit=250", r#"{"limit":250}"#),
        ("limit=-3", r#"{"limit":-3}"#),
        ("limit=0", r#"{"limit":0}"#),
        ("limit=0.5", r#"{"limit":0.5}"#),
        ("limit=3", r#"{"limit":3}"#),
        ("limit=3.0", r#"{"limit":3.0}"#),
        ("limit=2.50", r#"{"limit":2.5}"#),
        ("limit=1E3", r#"{"limit":1000.0}"#),
        (
            "limit=18446744073709551615",
            r#"{"limit":18446744073709551615}"#,
        ),
        // Every other text of a number is sent as a text.
        ("limit=007", r#"{"limit":"007"}"#),
        ("limit=+5", r#"{"limit":"+5"}"#),
        ("limit=.5", r#"{"limit":".5"}"#),
        ("limit=5.", r#"{"limit":"5."}"#),
        ("limit=0x10", r#"{"limit":"0x10"}"#),
        ("limit=1_000", r#"{"limit":"1_000"}"#),
        ("limit=NaN", r#"{"limit":"NaN"}"#),
        ("limit=1e999", r#"{"limit":"1e999"}"#),
        ("limit=", r#"{"limit":""}"#),
        ("limit= 250", r#"{"limit":" 250"}"#),
        ("limit=250 ", r#"{"limit":"250 "}"#),
        ("limit=true", r#"{"limit":"true"}"#),
        ("limit=abc", r#"{"limit":"abc"}"#),
        // A boolean is exactly `true` or `false`.
        ("full_refresh=true", r#"{"full_refresh":true}"#),
        ("full_refresh=false", r#"{"full_refresh":false}"#),
        ("full_refresh=True", r#"{"full_refresh":"True"}"#),
        ("full_refresh=TRUE", r#"{"full_refresh":"TRUE"}"#),
        ("full_refresh=1", r#"{"full_refresh":"1"}"#),
        ("full_refresh=yes", r#"{"full_refresh":"yes"}"#),
        ("full_refresh=", r#"{"full_refresh":""}"#),
        ("full_refresh= true", r#"{"full_refresh":" true"}"#),
        ("full_refresh=true ", r#"{"full_refresh":"true "}"#),
        // A text and a choice are sent as they are given, and a choice is not compared.
        ("label=250", r#"{"label":"250"}"#),
        ("label=true", r#"{"label":"true"}"#),
        ("label=", r#"{"label":""}"#),
        ("label= a b ", r#"{"label":" a b "}"#),
        ("region=us", r#"{"region":"us"}"#),
        ("region=asia", r#"{"region":"asia"}"#),
        ("region=250", r#"{"region":"250"}"#),
        ("region= us", r#"{"region":" us"}"#),
        // A name that the workflow does not declare.
        ("ghost=250", r#"{"ghost":"250"}"#),
        ("ghost=true", r#"{"ghost":"true"}"#),
    ];
    assert_eq!(rows.len(), 41);

    for (given, params) in rows {
        let on = serving_a_start(W);

        let called = on
            .call(
                run,
                parsed::<RunArgs>(&["demo", "export", "--param", given]),
            )
            .await;

        // The conversion refuses nothing: every row is a success of the command.
        if let Err(error) = &called.result {
            panic!("{given:?}: the command failed: {error:?}");
        }
        assert_eq!(called.text, new_line(), "{given:?}");
        assert_eq!(called.writes, 1, "{given:?}");
        // A failure of this comparison shows the row by its expected `params`.
        on.assert_requests(&[("workflow_show", SHOW), ("run_start", &start(params))]);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_31_the_type_of_a_param_is_the_one_of_the_definition() {
    // `definition` declares `limit` as a number, and `yaml` declares it as a string.
    let on = serving_a_start(W_ODD);

    let called = on
        .call(
            run,
            parsed::<RunArgs>(&["demo", "export", "--param", "limit=250"]),
        )
        .await;

    if let Err(error) = &called.result {
        panic!("the command failed: {error:?}");
    }
    on.assert_requests(&[
        ("workflow_show", SHOW),
        ("run_start", &start(r#"{"limit":250}"#)),
    ]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_32_rerun_resume_and_cancel_send_one_request_and_name_the_run_of_the_answer() {
    reads::<RunRerunRequest>(R);
    reads::<RunResumeRequest>(R);
    reads::<RunCancelRequest>(R);
    let on = serving(&[("run_rerun", R), ("run_resume", R), ("run_cancel", R)]);

    // The run id of each text is the one of the answer and not the one of the arguments.
    let called = on
        .call(
            rerun,
            parsed::<RerunArgs>(&["demo", "export", LOST, "--from", "load"]),
        )
        .await;
    called.assert_ok(&new_line());
    let called = on
        .call(resume, parsed::<ResumeArgs>(&["demo", "export", LOST]))
        .await;
    called.assert_ok(RESUME_NEW);
    let called = on
        .call(cancel, parsed::<CancelArgs>(&["demo", "export", LIVE]))
        .await;
    called.assert_ok(CANCEL_NEW);

    on.assert_requests(&[
        ("run_rerun", &rerun_body(LOST, "load")),
        ("run_resume", &addr(LOST)),
        ("run_cancel", &addr(LIVE)),
    ]);
    on.stop();

    // A cancel that was already asked for: one request and a success, whatever
    // `cancel_requested` the answer has.
    let asked = r_asked();
    assert!(reads::<RunCancelRequest>(&asked).run.cancel_requested);

    let on = serving(&[("run_cancel", &asked)]);
    let called = on
        .call(cancel, parsed::<CancelArgs>(&["demo", "export", LIVE]))
        .await;
    called.assert_ok(CANCEL_NEW);
    on.assert_requests(&[("run_cancel", &addr(LIVE))]);
    on.stop();

    let on = serving(&[("run_cancel", &asked)]);
    let called = on
        .call(
            cancel,
            parsed::<CancelArgs>(&["demo", "export", LIVE, "--json"]),
        )
        .await;
    called.assert_ok(&format!("{asked}\n"));
    on.assert_requests(&[("run_cancel", &addr(LIVE))]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_33_the_output_with_json_is_the_answer_and_no_output_holds_a_value_of_a_param() {
    /// The made-up text of a parameter that no output may hold.
    const VALUE: &str = "not-for-the-output";
    let labelled = start(r#"{"label":"not-for-the-output"}"#);

    for body in [R, R_ODD] {
        reads::<WorkflowShowRequest>(W);
        reads::<RunStartRequest>(body);
        let on = serving(&[
            ("workflow_show", W),
            ("run_start", body),
            ("run_rerun", body),
            ("run_resume", body),
            ("run_cancel", body),
        ]);
        // “`B` and one line feed”: character for character the body as the test cases write
        // it, so for `R_ODD` the three escapes stay six characters each.
        let answer = format!("{body}\n");
        let mut texts = Vec::new();

        // With `--json`.
        let called = on
            .call(run, parsed::<RunArgs>(&["demo", "export", "--json"]))
            .await;
        called.assert_ok(&answer);
        texts.push(called.text);
        let called = on
            .call(
                run,
                parsed::<RunArgs>(&[
                    "demo",
                    "export",
                    "--param",
                    "label=not-for-the-output",
                    "--json",
                ]),
            )
            .await;
        called.assert_ok(&answer);
        texts.push(called.text);
        let called = on
            .call(
                rerun,
                parsed::<RerunArgs>(&["demo", "export", LOST, "--from", "load", "--json"]),
            )
            .await;
        called.assert_ok(&answer);
        texts.push(called.text);
        let called = on
            .call(
                resume,
                parsed::<ResumeArgs>(&["demo", "export", LOST, "--json"]),
            )
            .await;
        called.assert_ok(&answer);
        texts.push(called.text);
        let called = on
            .call(
                cancel,
                parsed::<CancelArgs>(&["demo", "export", LIVE, "--json"]),
            )
            .await;
        called.assert_ok(&answer);
        texts.push(called.text);

        // The text has no unsafe character but its line feed.
        for text in &texts {
            assert_safe_lines(text, 1);
        }

        // Without `--json`: the run id of the answer, and nothing of the name of `R_ODD`.
        let called = on
            .call(
                run,
                parsed::<RunArgs>(&["demo", "export", "--param", "label=not-for-the-output"]),
            )
            .await;
        called.assert_ok(&new_line());
        texts.push(called.text);
        let called = on.call(run, parsed::<RunArgs>(&["demo", "export"])).await;
        called.assert_ok(&new_line());
        texts.push(called.text);
        let called = on
            .call(
                rerun,
                parsed::<RerunArgs>(&["demo", "export", LOST, "--from", "load"]),
            )
            .await;
        called.assert_ok(&new_line());
        texts.push(called.text);
        let called = on
            .call(resume, parsed::<ResumeArgs>(&["demo", "export", LOST]))
            .await;
        called.assert_ok(RESUME_NEW);
        texts.push(called.text);
        let called = on
            .call(cancel, parsed::<CancelArgs>(&["demo", "export", LIVE]))
            .await;
        called.assert_ok(CANCEL_NEW);
        texts.push(called.text);

        assert_eq!(texts.len(), 10);
        for text in &texts {
            assert!(!text.contains(VALUE), "{text:?}");
        }

        // `--json` changes no request, a start without a parameter asks no `workflow_show`,
        // and the value of the parameter is in the `run_start` request.
        on.assert_requests(&[
            ("run_start", SHOW),
            ("workflow_show", SHOW),
            ("run_start", &labelled),
            ("run_rerun", &rerun_body(LOST, "load")),
            ("run_resume", &addr(LOST)),
            ("run_cancel", &addr(LIVE)),
            ("workflow_show", SHOW),
            ("run_start", &labelled),
            ("run_start", SHOW),
            ("run_rerun", &rerun_body(LOST, "load")),
            ("run_resume", &addr(LOST)),
            ("run_cancel", &addr(LIVE)),
        ]);
        on.stop();
    }
}
