//! Cases 44 to 56: the run views (specification, V1 to V7, and L6 for the log answer).

use std::cmp::Ordering;
use std::fmt::Debug;

use pero_contracts::Interval;
use pero_contracts::api::{
    LogItem, RunDetail, RunListResponse, RunLogResponse, RunRef, RunResponse, RunSummary, StepView,
};
use pero_contracts::state::{
    Actor, NotRunReason, RunRequest, RunRequestKind, RunStatus, StepState, StepStatus, Trigger,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::support::{
    EX1, EX2, EX6, EX8_EMPTY, EX10, RUN, ctx, detail, ex1_compact, ex6_ref, ex8_empty, ex8_full,
    ex8_full_text, ex10, ex12, ex12_text, pos, read, rejected, rid, sa, set, sf, sh, sl, space, st,
    step_id, step_key, succeeded, summary, ts, value, wf, without, workflow, written,
    written_pretty,
};

/// The address with this run id, this space and this workflow.
fn address(run_id: &str, space_name: &str, workflow_name: &str) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: rid(run_id),
    }
}

/// The six addresses of section 8 of the specification, in the order that sorting with
/// `list_order` gives: rows 1 to 6 of its table.
fn rows() -> [RunRef; 6] {
    [
        address("2026-12-11T03-00-02Z_aaaa", "z", "z"),
        address("2026-12-10T03-00-02Z_k7f3", "a", "v"),
        address("2026-12-10T03-00-02Z_k7f2", "a", "v"),
        address("2026-12-10T03-00-02Z_k7f2", "a", "w"),
        address("2026-12-10T03-00-02Z_k7f2", "b", "w"),
        address("2025-01-01T00-00-00Z_zzzz", "a", "a"),
    ]
}

#[test]
fn case_44_run_addresses_order_newest_first() {
    let rows = rows();

    assert_eq!(
        written(&rows[2]),
        r#"{"space":"a","workflow":"v","run_id":"2026-12-10T03-00-02Z_k7f2"}"#
    );
    assert_eq!(read::<RunRef>(EX6), ex6_ref());
    assert_eq!(ex6_ref(), address(RUN, "team", "portal-export"));

    // The rows 5, 1, 6, 3, 2, 4.
    let mut list = vec![
        rows[4].clone(),
        rows[0].clone(),
        rows[5].clone(),
        rows[2].clone(),
        rows[1].clone(),
        rows[3].clone(),
    ];
    list.sort_by(RunRef::list_order);
    assert_eq!(list, rows);

    for (first_index, first) in rows.iter().enumerate() {
        for (second_index, second) in rows.iter().enumerate() {
            let forward = first.list_order(second);
            let backward = second.list_order(first);
            assert_eq!(forward, backward.reverse(), "{first:?} {second:?}");
            assert_eq!(forward == Ordering::Equal, first == second);
            // The table is in the order of the list.
            assert_eq!(forward, first_index.cmp(&second_index));
        }
    }
}

#[test]
fn case_45_a_summary_takes_its_members_from_the_state_and_the_context() {
    let summary = RunSummary::new(&st(), &ctx());

    assert_eq!(summary.space, space("team"));
    assert_eq!(summary.workflow, workflow("portal-export"));
    assert_eq!(summary.run_id, rid(RUN));
    assert_eq!(summary.status, RunStatus::Cancelled);
    assert_eq!(summary.started_at, ts("2026-12-10T03:00:02.417Z"));
    assert_eq!(summary.ended_at, Some(ts("2026-12-10T03:07:11Z")));
    assert!(summary.cancel_requested);
    assert_eq!(
        summary.trigger,
        Trigger::Schedule {
            scheduled_for: ts("2026-12-10T03:00:00Z"),
        }
    );
    assert_eq!(summary.started_by, Actor::Daemon);
    assert_eq!(
        summary.interval,
        Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap()
    );
    assert_eq!(summary.workflow_version, 7);
}

#[test]
fn case_46_cancel_requested_follows_the_requests_and_the_context_is_not_compared() {
    let cancel = st().requests[0].clone();
    assert_eq!(cancel.kind, RunRequestKind::Cancel);
    let resume = RunRequest {
        kind: RunRequestKind::Resume,
        ..cancel.clone()
    };

    let mut no_requests = st();
    no_requests.requests.clear();
    assert!(!RunSummary::new(&no_requests, &ctx()).cancel_requested);

    let mut resume_alone = st();
    resume_alone.requests = vec![resume.clone()];
    assert!(!RunSummary::new(&resume_alone, &ctx()).cancel_requested);

    let mut resume_then_cancel = st();
    resume_then_cancel.requests = vec![resume, cancel];
    assert!(RunSummary::new(&resume_then_cancel, &ctx()).cancel_requested);

    assert!(RunSummary::new(&st(), &ctx()).cancel_requested);

    // The names, the run id and the start time of the context are not looked at.
    let mut other_context = ctx();
    other_context.space = space("other");
    other_context.workflow = workflow("else");
    other_context.run_id = rid("2025-01-01T00-00-00Z_zzzz");
    other_context.started_at = ts("2025-01-01T00:00:00Z");

    let summary_of_both = RunSummary::new(&st(), &other_context);
    assert_eq!(summary_of_both.space, space("team"));
    assert_eq!(summary_of_both.workflow, workflow("portal-export"));
    assert_eq!(summary_of_both.run_id, rid(RUN));
    assert_eq!(summary_of_both.started_at, ts("2026-12-10T03:00:02.417Z"));
    assert_eq!(summary_of_both, summary());
}

#[test]
fn case_47_the_address_of_a_summary_names_its_run() {
    let address = summary().run_ref();

    assert_eq!(address.space, space("team"));
    assert_eq!(address.workflow, workflow("portal-export"));
    assert_eq!(address.run_id, rid(RUN));
    assert_eq!(address, ex6_ref());
    assert_eq!(written(&address), EX6);
}

/// The keys of the views, as texts.
fn keys(detail: &RunDetail) -> Vec<String> {
    detail
        .steps
        .iter()
        .map(|view| view.step.to_string())
        .collect()
}

/// The `needs` of the views, as texts.
fn needs(detail: &RunDetail) -> Vec<Vec<String>> {
    detail
        .steps
        .iter()
        .map(|view| view.needs.iter().map(ToString::to_string).collect())
        .collect()
}

/// The view has the status and the members of the state.
fn has_the_members_of(view: &StepView, state: &StepState) {
    assert_eq!(view.step, state.step);
    assert_eq!(view.status, state.status, "{}", state.step);
    assert_eq!(view.not_run, state.not_run, "{}", state.step);
    assert_eq!(view.reused_from, state.reused_from, "{}", state.step);
    assert_eq!(view.retry_at, state.retry_at, "{}", state.step);
    assert_eq!(view.invocation, state.invocation, "{}", state.step);
    assert_eq!(view.attempts, state.attempts, "{}", state.step);
}

/// The view is that of a step without a state.
fn is_waiting(view: &StepView) {
    assert_eq!(view.status, StepStatus::Waiting, "{}", view.step);
    assert_eq!(view.not_run, None, "{}", view.step);
    assert_eq!(view.reused_from, None, "{}", view.step);
    assert_eq!(view.retry_at, None, "{}", view.step);
    assert_eq!(view.invocation, None, "{}", view.step);
    assert!(view.attempts.is_empty(), "{}", view.step);
}

#[test]
fn case_48_a_detail_holds_the_run_and_its_steps_in_the_order_of_the_workflow() {
    let built = RunDetail::new(&st(), &ctx(), &wf(), vec![sh(), sa(), sl(), sf()]);
    let context = ctx();

    assert_eq!(built.run, summary());
    assert_eq!(built.workflow_hash, context.workflow_hash);
    assert_eq!(built.run_attempt, context.run_attempt);
    assert_eq!(built.params, context.params);
    assert_eq!(built.overridden, context.overridden);
    assert_eq!(built.vars, context.vars);
    assert_eq!(built.requests, st().requests);

    assert_eq!(
        keys(&built),
        ["fetch", "load", "report", "archive", "always.0"]
    );
    let expected_needs: [&[&str]; 5] = [&[], &["fetch"], &["load"], &[], &[]];
    assert_eq!(needs(&built), expected_needs);

    has_the_members_of(&built.steps[0], &sf());
    has_the_members_of(&built.steps[1], &sl());
    is_waiting(&built.steps[2]);
    has_the_members_of(&built.steps[3], &sa());
    has_the_members_of(&built.steps[4], &sh());

    assert_eq!(built.steps[0].status, StepStatus::Failed);
    assert_eq!(built.steps[0].attempts.len(), 1);
    assert!(built.steps[0].invocation.is_some());
    assert_eq!(built.steps[1].status, StepStatus::NotRun);
    assert_eq!(built.steps[1].not_run, Some(NotRunReason::Cancelled));
    assert_eq!(built.steps[3].status, StepStatus::Success);
    assert_eq!(built.steps[4].status, StepStatus::Success);

    assert_eq!(built, read::<RunDetail>(EX2));
    assert_eq!(built, detail());
}

#[test]
fn case_49_a_step_without_a_state_is_waiting() {
    let detail = RunDetail::new(&st(), &ctx(), &wf(), vec![]);

    assert_eq!(detail.steps.len(), 3);
    assert_eq!(
        written(&detail.steps),
        concat!(
            r#"[{"step":"fetch","needs":[],"status":"waiting","attempts":[]},"#,
            r#"{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]},"#,
            r#"{"step":"report","needs":["load"],"status":"waiting","attempts":[]}]"#
        )
    );
}

#[test]
fn case_50_the_other_states_follow_the_steps_in_the_order_of_their_keys() {
    let states = vec![
        succeeded("notify_failed.0"),
        succeeded("on_failure.10"),
        succeeded("on_failure.2"),
        succeeded("zeta"),
        succeeded("always.0"),
    ];

    let detail = RunDetail::new(&st(), &ctx(), &wf(), states);

    assert_eq!(
        keys(&detail),
        [
            "fetch",
            "load",
            "report",
            "zeta",
            "on_failure.2",
            "on_failure.10",
            "always.0",
            "notify_failed.0",
        ]
    );
    for view in &detail.steps[..3] {
        is_waiting(view);
    }
    for view in &detail.steps[3..] {
        assert!(view.needs.is_empty(), "{}", view.step);
        assert_eq!(view.status, StepStatus::Success, "{}", view.step);
        assert!(view.attempts.is_empty(), "{}", view.step);
    }
}

#[test]
fn case_51_of_two_states_with_one_key_the_later_one_is_used() {
    let mut copy = sl();
    copy.status = StepStatus::Success;
    copy.not_run = None;

    let detail = RunDetail::new(&st(), &ctx(), &wf(), vec![sl(), copy.clone()]);
    assert_eq!(detail.steps.len(), 3);
    assert_eq!(keys(&detail), ["fetch", "load", "report"]);
    let load = &detail.steps[1];
    assert_eq!(load.status, StepStatus::Success);
    assert_eq!(load.not_run, None);
    assert_eq!(load.needs, [step_id("fetch")]);

    let detail = RunDetail::new(&st(), &ctx(), &wf(), vec![copy, sl()]);
    assert_eq!(detail.steps.len(), 3);
    assert_eq!(keys(&detail), ["fetch", "load", "report"]);
    let load = &detail.steps[1];
    assert_eq!(load.status, StepStatus::NotRun);
    assert_eq!(load.not_run, Some(NotRunReason::Cancelled));
    assert_eq!(load.needs, [step_id("fetch")]);
}

#[test]
fn case_52_the_run_id_of_a_step_state_is_not_looked_at() {
    let mut changed = sf();
    changed.run_id = rid("2025-01-01T00-00-00Z_zzzz");

    let detail = RunDetail::new(&st(), &ctx(), &wf(), vec![changed]);

    let fetch = &detail.steps[0];
    assert_eq!(fetch.step, step_key("fetch"));
    assert_eq!(fetch.status, StepStatus::Failed);
    assert_eq!(fetch.attempts, sf().attempts);
    assert_eq!(fetch.attempts.len(), 1);

    let text = written(&detail);
    assert!(!text.contains("2025-01-01T00-00-00Z_zzzz"), "{text}");
}

#[test]
fn case_53_the_views_and_the_answers_are_written_as_the_examples() {
    // The pretty texts have no line feed at the end.
    assert_eq!(written_pretty(&summary()), EX1);
    assert_eq!(written_pretty(&detail()), EX2);
    assert_eq!(written_pretty(&ex10()), EX10);
    for text in [EX1, EX2, EX10] {
        assert!(!text.ends_with('\n'));
    }

    assert_eq!(written(&ex8_empty()), EX8_EMPTY);
    assert_eq!(written(&ex8_full()), ex8_full_text());
    assert_eq!(written(&ex12()), ex12_text());
    assert_eq!(written(&summary()), ex1_compact());

    assert_eq!(read::<RunSummary>(EX1), summary());
    assert_eq!(read::<RunDetail>(EX2), detail());
    assert_eq!(read::<RunLogResponse>(EX10), ex10());
    assert_eq!(read::<RunListResponse>(EX8_EMPTY), ex8_empty());
    assert_eq!(read::<RunListResponse>(&ex8_full_text()), ex8_full());
    assert_eq!(read::<RunResponse>(&ex12_text()), ex12());
}

/// Reading the text as a `T` is strict: the text itself is read; a copy with an unknown
/// member, a copy without one of the required members and a copy with `null` for one of the
/// lists, sets and maps are rejected.
fn is_read_strictly<T: DeserializeOwned + Debug>(
    text: &str,
    required: &[&str],
    collections: &[&str],
) {
    let _: T = read(text);

    rejected::<T>(&set(text, "x", json!(1)));
    for member in required {
        rejected::<T>(&without(text, member));
    }
    for member in collections {
        assert!(required.contains(member), "{member} is a required member");
        rejected::<T>(&set(text, member, Value::Null));
    }
}

#[test]
fn case_54_the_views_and_the_answers_are_read_strictly() {
    let first_view = value(EX2)["steps"][0].to_string();
    let first_entry = value(EX10)["entries"][0].to_string();
    let list = ex8_full_text();

    is_read_strictly::<RunSummary>(
        EX1,
        &[
            "space",
            "workflow",
            "run_id",
            "status",
            "started_at",
            "cancel_requested",
            "trigger",
            "started_by",
            "interval",
            "workflow_version",
        ],
        &[],
    );
    is_read_strictly::<StepView>(
        &first_view,
        &["step", "needs", "status", "attempts"],
        &["needs", "attempts"],
    );
    is_read_strictly::<RunDetail>(
        EX2,
        &[
            "run",
            "workflow_hash",
            "run_attempt",
            "params",
            "overridden",
            "vars",
            "requests",
            "steps",
        ],
        &["params", "overridden", "vars", "requests", "steps"],
    );
    is_read_strictly::<RunListResponse>(&list, &["runs"], &["runs"]);
    is_read_strictly::<RunLogResponse>(
        EX10,
        &["attempt", "entries", "next", "more", "ended"],
        &["entries"],
    );
    is_read_strictly::<LogItem>(&first_entry, &["position", "entry"], &[]);

    // `null` for an optional member is “no value”.
    let without_end: RunSummary = read(&set(EX1, "ended_at", Value::Null));
    assert_eq!(without_end.ended_at, None);

    let answer: RunListResponse = read(&set(&list, "next", Value::Null));
    assert_eq!(answer.next, None);
    assert_eq!(answer.runs, [summary()]);

    let view: StepView = read(&set(&first_view, "retry_at", Value::Null));
    assert_eq!(view.retry_at, None);
    assert_eq!(view.step, step_key("fetch"));
}

#[test]
fn case_55_the_start_of_a_process_is_any_text_and_is_kept_as_it_is() {
    let first_view = value(EX2)["steps"][0].to_string();
    let path = "attempts[0].process.start";

    for start in ["", "  x  ", "süß:7"] {
        let view: StepView = read(&set(&first_view, path, json!(start)));
        let Some(process) = &view.attempts[0].process else {
            panic!("the attempt has no process: {view:?}");
        };
        assert_eq!(process.start, start);
        assert_eq!(process.pid, 4242);

        let back = value(&written(&view));
        assert_eq!(back["attempts"][0]["process"]["start"], json!(start));
        assert_eq!(back, value(&set(&first_view, path, json!(start))));
    }

    rejected::<StepView>(&set(&first_view, path, json!(8_412_345)));
}

#[test]
fn case_56_an_empty_list_set_or_map_of_an_answer_is_written() {
    let mut empty = detail();
    empty.params.clear();
    empty.overridden.clear();
    empty.vars.clear();
    empty.requests.clear();
    empty.steps.clear();
    let text = written(&empty);
    assert!(
        text.ends_with(
            r#""run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[]}"#
        ),
        "{text}"
    );

    let no_runs = RunListResponse {
        runs: vec![],
        next: None,
    };
    assert_eq!(written(&no_runs), r#"{"runs":[]}"#);

    let no_entries = RunLogResponse {
        attempt: 1,
        entries: vec![],
        next: pos(0),
        more: false,
        ended: false,
    };
    assert_eq!(
        written(&no_entries),
        r#"{"attempt":1,"entries":[],"next":"0","more":false,"ended":false}"#
    );
}
