//! Cases 1 to 6: the three builders, `RunSeed`, `StepSeed` and `AttemptSeed` (specification,
//! RS1 to RS6 and 5.2).
//!
//! These cases call the builders alone and give the result to no stub, so they also call them
//! with values that no daemon would write. A document of a builder is compared as JSON with a
//! text of `values`, or member by member with what the statement says; no test writes a
//! literal of a state document.

use std::fmt::Debug;

use pero_api::stub::{AttemptSeed, RunSeed, Seed, StepSeed};
use pero_contracts::ContentHash;
use pero_contracts::state::{FailureReason, NotRunReason, RunRequestKind, RunStatus, StepStatus};
use pero_contracts::workflow::ParamValue;
use serde_json::{Number, Value, json};

use crate::seeds::{
    LINUX, N1, XR_CANCEL_AT, XR_RESUME_AT, XR_STARTED_AT, day, first, n1, now_q, pa, pa_fetch,
    pa_hook, pa_load, pa_start, q1, r_pa, r_pb, r_xr, s1, sys, text, xr, xr_attempt, xr_fetch,
    xr_start, xr_transform, xr_transform_start,
};
use crate::support::{assert_doc, doc, key, step, ts};
use crate::values::{
    RC_NEW_PA, RC_PB, RC_S1, RC_XR, RS_NEW_PA, RS_PB, RS_S1, RS_XR, SS_PA, SS_PB, SS_XR, YM2, YM2C,
    YM3, YML, YMN,
};

/// The six statuses of a run.
const STATUSES: [RunStatus; 6] = [
    RunStatus::Queued,
    RunStatus::Running,
    RunStatus::NeedsAttention,
    RunStatus::Success,
    RunStatus::Failed,
    RunStatus::Cancelled,
];

/// `r` of the cases 1 to 3: `RunSeed::new(&PA, 7, YML, Failed, FIRST)`.
fn r() -> RunSeed {
    RunSeed::new(&pa(), 7, YML, RunStatus::Failed, first())
}

/// What no function changes after `new` (RS2): the interval, the version, the hash and the
/// text of `r`.
#[track_caller]
fn assert_kept(what: &str, run: &RunSeed) {
    assert_eq!(run.context().interval, first(), "{what}: the interval");
    assert_eq!(run.context().workflow_version, 7, "{what}: the version");
    assert_eq!(
        run.context().workflow_hash,
        ContentHash::of(YML.as_bytes()),
        "{what}: the hash"
    );
    assert_eq!(run.yaml(), YML, "{what}: the text");
    assert_eq!(run.run_ref(), pa(), "{what}: the address");
}

/// The trigger, who started the run and its `run_attempt`, the three members that `manual`
/// and `rerun` set together.
#[track_caller]
fn assert_started(what: &str, run: &RunSeed, trigger: Value, by: &str, run_attempt: u32) {
    assert_eq!(doc(&run.context().trigger), trigger, "{what}: the trigger");
    assert_eq!(
        doc(&run.context().started_by),
        json!({"kind": "user", "name": by}),
        "{what}: who started the run"
    );
    assert_eq!(run.context().run_attempt, run_attempt, "{what}");
}

#[test]
fn case_01_a_new_run_is_a_scheduled_run_with_the_documents_of_rs1() {
    let run = r();
    // `started_at` is the second of the run id; no `ended_at`; `requests` is empty.
    assert_doc("the run state of a new run", run.state(), RS_NEW_PA);
    // The version 7, the hash of `YML`, the trigger `schedule` with `scheduled_for` equal to
    // the end of `FIRST`, started by the daemon, `run_attempt` 1, and three empty members.
    assert_doc("the run context of a new run", run.context(), RC_NEW_PA);
    assert_eq!(run.yaml(), YML);
    assert!(run.step_states().is_empty(), "{:?}", run.step_states());
    assert_eq!(run.run_ref(), pa());

    for status in STATUSES {
        let run = RunSeed::new(&pa(), 7, YML, status, first());
        assert_eq!(run.state().status, status);
        assert_eq!(run.state().ended_at, None, "{status}");
    }

    let system = RunSeed::new(&s1(), 1, YM3, RunStatus::Running, sys());
    assert_doc("the run state of a new run of S1", system.state(), RS_S1);
    assert_doc(
        "the run context of a new run of S1",
        system.context(),
        RC_S1,
    );

    // A text that is no workflow is taken as it is.
    let odd = RunSeed::new(&pa(), 1, "x", RunStatus::Failed, first());
    assert_eq!(odd.yaml(), "x");
    assert_eq!(odd.context().workflow_hash, ContentHash::of(b"x"));
}

#[test]
fn case_02_the_setters_of_a_run_set_their_members_and_the_last_shape_decides() {
    let before = r();

    let run = r().status(RunStatus::Success);
    assert_eq!(run.state().status, RunStatus::Success);
    assert_eq!(run.context(), before.context());
    assert_kept("status", &run);

    let at = ts("2026-12-09T02:00:01.250Z");
    let run = r().started_at(at);
    assert_eq!(run.state().started_at, at);
    assert_eq!(run.context().started_at, at);
    assert_eq!(run.run_ref(), pa());
    assert_kept("started_at", &run);

    let end = ts("2026-12-09T02:04:10.000Z");
    let run = r().ended_at(end);
    assert_eq!(run.state().ended_at, Some(end));
    assert_eq!(run.context(), before.context());
    assert_kept("ended_at", &run);

    let run = r().manual("alice");
    assert_started("manual", &run, json!({"kind": "manual"}), "alice", 1);
    assert_kept("manual", &run);

    let rerun = json!({
        "kind": "rerun",
        "based_on": "2026-12-24T02-00-00Z_n1gh",
        "from_step": "transform",
    });
    let run = r().rerun("alice", &n1(), &step("transform"), 2);
    assert_started("rerun", &run, rerun, "alice", 2);
    assert_kept("rerun", &run);

    // The last of several decides all three.
    let run = r()
        .rerun("alice", &n1(), &step("transform"), 2)
        .manual("bob");
    assert_started("rerun, manual", &run, json!({"kind": "manual"}), "bob", 1);
    assert_kept("rerun, manual", &run);

    let run = r().manual("bob").rerun("carol", &n1(), &step("fetch"), 3);
    assert_started(
        "manual, rerun",
        &run,
        json!({
            "kind": "rerun",
            "based_on": "2026-12-24T02-00-00Z_n1gh",
            "from_step": "fetch",
        }),
        "carol",
        3,
    );
    assert_kept("manual, rerun", &run);

    // The state of a run is none of the business of the two: its status and its times stay.
    assert_eq!(run.state(), before.state());
}

#[test]
fn case_03_parameters_and_variables_are_set_by_name_and_the_later_call_wins() {
    let run = r_pb();
    assert_doc("the run state of R_PB", run.state(), RS_PB);
    // `params` is `{"full_refresh":false,"region":"us"}`, `overridden` is `["region"]`, and
    // `vars` holds the two variables.
    assert_doc("the run context of R_PB", run.context(), RC_PB);

    // A later call takes the place of an earlier one.
    let run = r()
        .given_param("region", text("us"))
        .default_param("region", text("eu"));
    assert_eq!(run.context().params.get("region"), Some(&json!("eu")));
    assert!(!run.context().overridden.contains("region"));
    assert_eq!(run.context().params.len(), 1);

    let run = r()
        .default_param("region", text("eu"))
        .given_param("region", text("us"));
    assert_eq!(run.context().params.get("region"), Some(&json!("us")));
    assert!(run.context().overridden.contains("region"));
    assert_eq!(run.context().overridden.len(), 1);

    let run = r().var("BUCKET", "a").var("BUCKET", "b");
    assert_eq!(doc(&run.context().vars), json!({"BUCKET": "b"}));

    // A number stays the number that was given.
    let run = r().given_param("count", ParamValue::Number(3.into()));
    assert_eq!(doc(&run.context().params), json!({"count": 3}));
    assert_eq!(
        serde_json::to_string(&run.context().params).unwrap(),
        r#"{"count":3}"#
    );
    assert_eq!(doc(&run.context().overridden), json!(["count"]));

    let half = match Number::from_f64(2.5) {
        Some(half) => half,
        None => panic!("2.5 is no JSON number"),
    };
    let run = r().default_param("ratio", ParamValue::Number(half));
    assert_eq!(
        serde_json::to_string(&run.context().params).unwrap(),
        r#"{"ratio":2.5}"#
    );
    assert!(run.context().overridden.is_empty());

    let run = r().default_param("full_refresh", ParamValue::Bool(true));
    assert_eq!(doc(&run.context().params), json!({"full_refresh": true}));

    // The three setters leave the state, and each leaves the members of the two others.
    let run = r()
        .var("BUCKET", "a")
        .given_param("region", text("us"))
        .default_param("full_refresh", ParamValue::Bool(false));
    assert_eq!(run.state(), r().state());
    assert_eq!(doc(&run.context().vars), json!({"BUCKET": "a"}));
    assert_eq!(
        doc(&run.context().params),
        json!({"full_refresh": false, "region": "us"})
    );
    assert_eq!(doc(&run.context().overridden), json!(["region"]));
    assert_kept("the parameters and the variables", &run);
}

#[test]
fn case_04_requests_stand_in_the_order_of_the_calls_and_steps_in_the_order_of_their_keys() {
    let run = r_xr();
    // The cancel request before the resume request.
    assert_doc("the run state of R_XR", run.state(), RS_XR);
    assert_doc("the run context of R_XR", run.context(), RC_XR);
    // The state of `fetch` before that of `transform`, each with the format 1 and the run id
    // of `XR`.
    assert_doc("the step states of R_XR", &run.step_states(), SS_XR);

    // The requests stand in the order of the calls: the resume request first, though its time
    // is later.
    let cancel = json!({
        "kind": "cancel",
        "by": {"kind": "user", "name": "alice"},
        "at": XR_CANCEL_AT,
    });
    let resume = json!({
        "kind": "resume",
        "by": {"kind": "user", "name": "carol"},
        "at": XR_RESUME_AT,
    });
    let swapped = xr_start()
        .request(RunRequestKind::Resume, "carol", ts(XR_RESUME_AT))
        .request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT));
    assert_eq!(
        doc(&swapped.state().requests),
        json!([resume.clone(), cancel.clone()])
    );
    // The same request given twice stands twice.
    let twice = xr_start()
        .request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT))
        .request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT));
    assert_eq!(
        doc(&twice.state().requests),
        json!([cancel.clone(), cancel.clone()])
    );
    assert_eq!(
        doc(&r_xr().state().requests),
        json!([cancel.clone(), resume.clone()])
    );

    // `step` replaces by key: one state for `fetch`, the second.
    let replaced = xr_start()
        .step(StepSeed::new(step("fetch"), StepStatus::Waiting))
        .step(StepSeed::new(step("fetch"), StepStatus::Reused).reused_from(&n1()));
    assert_eq!(
        doc(&replaced.step_states()),
        json!([{
            "format": 1,
            "run_id": "2026-12-25T02-59-58Z_cccc",
            "step": "fetch",
            "status": "reused",
            "reused_from": N1,
            "attempts": [],
        }])
    );

    // The order of calls with different keys does not matter.
    let backwards = pa_start().step(pa_hook()).step(pa_load()).step(pa_fetch());
    assert_doc(
        "the step states of R_PA, set in the other order",
        &backwards.step_states(),
        SS_PA,
    );
    assert_doc("the step states of R_PA", &r_pa().step_states(), SS_PA);
    assert_eq!(backwards, r_pa());

    // The command of the hook stands after the two steps.
    assert_doc("the step states of R_PB", &r_pb().step_states(), SS_PB);
}

/// The first step state of `r` with this one step, as JSON.
#[track_caller]
fn state_of(seed: StepSeed) -> Value {
    let states = r().step(seed).step_states();
    assert_eq!(states.len(), 1, "{states:?}");
    doc(&states[0])
}

/// The one attempt of a step `fetch` of `r` that has this attempt, as JSON.
#[track_caller]
fn attempt_of(seed: AttemptSeed) -> Value {
    let state = state_of(StepSeed::new(step("fetch"), StepStatus::Running).attempt(seed));
    match state["attempts"].as_array().map(Vec::as_slice) {
        Some([attempt]) => attempt.clone(),
        _ => panic!("the step has not one attempt: {state}"),
    }
}

#[test]
fn case_05_a_step_and_an_attempt_hold_what_their_setters_were_given() {
    const PA_ID: &str = "2026-12-09T02-00-01Z_aaaa";
    let at = "2026-12-09T02:00:02.000Z";
    let end = "2026-12-09T02:02:00.000Z";

    assert_eq!(
        state_of(StepSeed::new(step("fetch"), StepStatus::Waiting)),
        json!({"format": 1, "run_id": PA_ID, "step": "fetch", "status": "waiting", "attempts": []})
    );
    assert_eq!(
        state_of(StepSeed::new(key("on_failure.0"), StepStatus::Success)),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "on_failure.0",
            "status": "success",
            "attempts": [],
        })
    );

    // `not_run`, `reused_from` and `retry_at` set their member and leave the status.
    assert_eq!(
        state_of(StepSeed::new(step("load"), StepStatus::NotRun).not_run(NotRunReason::Cancelled)),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "load",
            "status": "not_run",
            "not_run": {"kind": "cancelled"},
            "attempts": [],
        })
    );
    assert_eq!(
        state_of(StepSeed::new(step("load"), StepStatus::Waiting).not_run(
            NotRunReason::StepFailed {
                step: step("fetch")
            }
        )),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "load",
            "status": "waiting",
            "not_run": {"kind": "step_failed", "step": "fetch"},
            "attempts": [],
        })
    );
    assert_eq!(
        state_of(StepSeed::new(step("fetch"), StepStatus::Waiting).reused_from(&n1())),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "fetch",
            "status": "waiting",
            "reused_from": N1,
            "attempts": [],
        })
    );
    assert_eq!(
        state_of(StepSeed::new(step("fetch"), StepStatus::Failed).retry_at(ts(at))),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "fetch",
            "status": "failed",
            "retry_at": at,
            "attempts": [],
        })
    );
    // A second call of one replaces the first.
    assert_eq!(
        state_of(
            StepSeed::new(step("fetch"), StepStatus::WaitingForRetry)
                .retry_at(ts(end))
                .retry_at(ts(at))
        )["retry_at"],
        json!(at)
    );

    // The pairs of `env` as a map, where a later pair of the same name takes the place of an
    // earlier one.
    let invoked = |env: &[(&str, &str)]| {
        state_of(
            StepSeed::new(step("fetch"), StepStatus::Running).invocation(
                "uv run fetch.py",
                "/srv/pero/apps",
                "etl-1",
                env,
            ),
        )
    };
    assert_eq!(
        invoked(&[("A", "1"), ("B", "2"), ("A", "3")])["invocation"],
        json!({
            "command": "uv run fetch.py",
            "workdir": "/srv/pero/apps",
            "machine": "etl-1",
            "env": {"A": "3", "B": "2"},
        })
    );
    assert_eq!(
        invoked(&[])["invocation"],
        json!({
            "command": "uv run fetch.py",
            "workdir": "/srv/pero/apps",
            "machine": "etl-1",
            "env": {},
        })
    );
    // A second call replaces the command, the folder, the machine and the variables together.
    assert_eq!(
        state_of(
            StepSeed::new(step("fetch"), StepStatus::Running)
                .invocation("first", "/one", "m-1", &[("A", "1"), ("B", "2")])
                .invocation("second", "/two", "m-2", &[("C", "3")])
        ),
        json!({
            "format": 1,
            "run_id": PA_ID,
            "step": "fetch",
            "status": "running",
            "invocation": {
                "command": "second",
                "workdir": "/two",
                "machine": "m-2",
                "env": {"C": "3"},
            },
            "attempts": [],
        })
    );

    // `attempt` keeps the order of the calls, whatever the numbers.
    let two = state_of(
        StepSeed::new(step("fetch"), StepStatus::Running)
            .attempt(AttemptSeed::new(2, ts(at)))
            .attempt(AttemptSeed::new(1, ts(at))),
    );
    assert_eq!(
        two["attempts"],
        json!([{"number": 2, "started_at": at}, {"number": 1, "started_at": at}])
    );

    // An attempt is its number and its start, and nothing else.
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at))),
        json!({"number": 1, "started_at": at})
    );
    // Each setter adds its member.
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).ended_at(ts(end))),
        json!({"number": 1, "started_at": at, "ended_at": end})
    );
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).exit_code(3)),
        json!({"number": 1, "started_at": at, "exit_code": 3})
    );
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).signal(15)),
        json!({"number": 1, "started_at": at, "signal": 15})
    );
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).reason(FailureReason::Timeout)),
        json!({"number": 1, "started_at": at, "reason": "timeout"})
    );
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).detail("killed by the signal 9")),
        json!({"number": 1, "started_at": at, "detail": "killed by the signal 9"})
    );
    let start = format!("{LINUX}:8412345");
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).process(4242, start.clone())),
        json!({"number": 1, "started_at": at, "process": {"pid": 4242, "start": start}})
    );
    // All of them at once: the attempt of `SS_XR`.
    assert_eq!(
        attempt_of(xr_attempt()),
        json!({
            "number": 1,
            "started_at": "2026-12-25T02:59:58.500Z",
            "ended_at": "2026-12-25T02:59:59.250Z",
            "signal": 9,
            "reason": "signal",
            "detail": "killed by the signal 9",
            "process": {"pid": 5151, "start": format!("{LINUX}:9000001")},
        })
    );
    // A second call of one replaces the first.
    assert_eq!(
        attempt_of(AttemptSeed::new(1, ts(at)).exit_code(1).exit_code(0)),
        json!({"number": 1, "started_at": at, "exit_code": 0})
    );
    assert_eq!(
        attempt_of(
            AttemptSeed::new(1, ts(at))
                .ended_at(ts(at))
                .ended_at(ts(end))
                .signal(9)
                .signal(15)
                .reason(FailureReason::Signal)
                .reason(FailureReason::Stopped)
                .detail("first")
                .detail("second")
                .process(1, "a")
                .process(2, "b")
        ),
        json!({
            "number": 1,
            "started_at": at,
            "ended_at": end,
            "signal": 15,
            "reason": "stopped",
            "detail": "second",
            "process": {"pid": 2, "start": "b"},
        })
    );
}

/// The bounds of the three builder types (5.2).
fn is_a_value<T: Clone + Debug + PartialEq + Eq + Send + Sync + 'static>() {}

/// The bounds of the seed, as case 13 of 154 takes them (154, V1).
fn is_a_seed<T: Clone + Debug + PartialEq + Eq + Default + Send + Sync + 'static>() {}

#[test]
fn case_06_two_builder_values_are_equal_exactly_when_they_were_given_the_same_values() {
    is_a_value::<AttemptSeed>();
    is_a_value::<StepSeed>();
    is_a_value::<RunSeed>();
    is_a_seed::<Seed>();

    // Built twice by the same calls.
    assert_eq!(r_xr(), r_xr());
    // A clone equals its origin.
    let run = r_xr();
    assert_eq!(run.clone(), run);

    // Built with its calls in another order where they set different members: `var` before
    // `rerun`, `started_at` last, the steps in the other order. The two requests keep their
    // order, which is part of the value.
    let reordered = RunSeed::new(&xr(), 4, YMN, RunStatus::Running, day())
        .var("BUCKET", "exports")
        .step(xr_transform())
        .given_param("region", text("us"))
        .request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT))
        .default_param("full_refresh", ParamValue::Bool(false))
        .rerun("alice", &n1(), &step("transform"), 2)
        .request(RunRequestKind::Resume, "carol", ts(XR_RESUME_AT))
        .step(xr_fetch())
        .started_at(ts(XR_STARTED_AT));
    assert_eq!(reordered, r_xr());

    // Not equal to `R_XR`.
    let cancel = |run: RunSeed| run.request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT));
    let resume = |run: RunSeed| run.request(RunRequestKind::Resume, "carol", ts(XR_RESUME_AT));
    let steps = |run: RunSeed| run.step(xr_fetch()).step(xr_transform());
    assert_eq!(steps(resume(cancel(xr_start()))), r_xr());
    let others = [
        ("another status", r_xr().status(RunStatus::Queued)),
        (
            "another started_at",
            r_xr().started_at(ts("2026-12-25T02:59:58.750Z")),
        ),
        ("one more request", cancel(r_xr())),
        (
            "its two requests in the other order",
            steps(cancel(resume(xr_start()))),
        ),
        (
            "another retry_at of transform",
            r_xr().step(xr_transform_start("2026-12-25T03:01:59.250Z").attempt(xr_attempt())),
        ),
        (
            "one more attempt",
            r_xr()
                .step(xr_transform().attempt(AttemptSeed::new(2, ts("2026-12-25T02:59:59.750Z")))),
        ),
    ];
    for (what, other) in &others {
        assert_ne!(other, &r_xr(), "R_XR with {what}");
    }

    // Another copy is another run.
    assert_ne!(
        RunSeed::new(&q1(), 3, YM2, RunStatus::Queued, now_q()),
        RunSeed::new(&q1(), 3, YM2C, RunStatus::Queued, now_q())
    );
    assert_eq!(
        RunSeed::new(&q1(), 3, YM2, RunStatus::Queued, now_q()),
        RunSeed::new(&q1(), 3, YM2, RunStatus::Queued, now_q())
    );

    // Attempts.
    let (at, end) = (
        ts("2026-12-09T02:00:02.000Z"),
        ts("2026-12-09T02:02:00.000Z"),
    );
    assert_eq!(
        AttemptSeed::new(1, at).exit_code(0).ended_at(end),
        AttemptSeed::new(1, at).ended_at(end).exit_code(0)
    );
    assert_ne!(
        AttemptSeed::new(1, at).exit_code(0).ended_at(end),
        AttemptSeed::new(2, at).exit_code(0).ended_at(end)
    );
    let attempt = AttemptSeed::new(1, at).exit_code(0).ended_at(end);
    assert_eq!(attempt.clone(), attempt);

    // Steps: a step id and the step key of its text name the same command.
    assert_eq!(
        StepSeed::new(step("fetch"), StepStatus::Waiting),
        StepSeed::new(key("fetch"), StepStatus::Waiting)
    );
    assert_ne!(
        StepSeed::new(step("fetch"), StepStatus::Waiting),
        StepSeed::new(step("load"), StepStatus::Waiting)
    );
    // The same two attempts in another order are another step.
    let (one, two) = (
        AttemptSeed::new(1, at).ended_at(end).exit_code(1),
        AttemptSeed::new(2, end),
    );
    let in_order = StepSeed::new(step("fetch"), StepStatus::Running)
        .attempt(one.clone())
        .attempt(two.clone());
    let swapped = StepSeed::new(step("fetch"), StepStatus::Running)
        .attempt(two)
        .attempt(one);
    assert_ne!(in_order, swapped);
    assert_eq!(in_order.clone(), in_order);
}
