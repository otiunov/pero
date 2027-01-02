//! The close of a run: what the acceptance tests cannot reach from outside (the unit cases
//! 32 to 37 of the task 202), and the rules that the acceptance test author asked a unit
//! test for: the six faults that survive the frozen tests (`notes.md` of the task).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use pero_contracts::RunId;
use pero_contracts::api::{RunListResponse, RunRef, RunSummary};
use pero_contracts::state::{
    Actor, Exit, FailureReason, LogStopCause, RunStatus, StateFile, StepResult, StepState,
    StepStatus, Trigger,
};
use pero_contracts::workflow::Workflow;
use pero_state::{
    ForeignEntries, HistoryStore, ListRunsError, RunPage, RunQuery, RunScope, UnlistedRun,
    UnlistedRunError,
};

use super::broken::{RECORDER, record_the_log};
use super::support::{
    Bench, TOKEN_VALUE, at, demo, interval, key, names, rid, run_of, start, t0, w,
};
use crate::notify::{LookBack, failed_step, look_back};
use crate::{DETAIL_NO_RESULT, Health, NOTIFY_LOOK_BACK, RunError, RunStart};

const HOOKS: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";
const PAIR: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\nnotify:\n  failed:\n    - {run: echo nf}\n";
/// One step, the failure hook, and one command for each event.
const NOTE: &str = "steps:\n  - {id: a, run: echo a}\non_failure:\n  - {run: echo bad}\nnotify:\n  failed:\n    - {run: echo nf}\n  recovered:\n    - {run: echo nr}\n";
/// Two commands of the `failed` notification.
const TWICE: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  failed:\n    - {run: echo nf0}\n    - {run: echo nf1}\n";

const EARLIER_1: &str = "2026-12-25T02-00-00Z_0007";
const EARLIER_2: &str = "2026-12-25T01-00-00Z_0007";
const EARLIER_3: &str = "2026-12-25T00-00-00Z_0007";
const EARLIER_4: &str = "2026-12-24T23-00-00Z_0007";

// ---------------------------------------------------------------------- the history

pub(super) fn summary(id: &str, status: RunStatus) -> RunSummary {
    RunSummary {
        space: demo(),
        workflow: w(),
        run_id: id.parse().unwrap(),
        status,
        started_at: t0(),
        ended_at: None,
        cancel_requested: false,
        trigger: Trigger::Manual,
        started_by: Actor::Daemon,
        interval: interval(),
        workflow_version: 1,
    }
}

/// A page with these runs that is not cut and names nothing unlisted.
pub(super) fn page(runs: Vec<RunSummary>, next: Option<&str>) -> RunPage {
    RunPage {
        answer: RunListResponse {
            runs,
            next: next.map(run_of),
        },
        cut: false,
        unlisted: Vec::new(),
        foreign: ForeignEntries::default(),
    }
}

/// A page without a run that ended because the store had examined enough addresses.
pub(super) fn cut_page(next: &str) -> RunPage {
    RunPage {
        cut: true,
        ..page(Vec::new(), Some(next))
    }
}

/// A page without a run that names the address `unlisted` as one it could not list.
fn unlisted_page(unlisted: &str, next: &str) -> RunPage {
    RunPage {
        unlisted: vec![UnlistedRun {
            run: run_of(unlisted),
            error: UnlistedRunError::NoRunState {
                path: "/data/runs/state.json".to_owned(),
            },
        }],
        ..page(Vec::new(), Some(next))
    }
}

/// A history that answers from a script and records its queries. When the script is over
/// it answers with the empty page, or, when it is endless, with a page without a run that
/// always has a `next`.
#[derive(Default)]
pub(super) struct ScriptHistory {
    script: RefCell<VecDeque<Result<RunPage, ListRunsError>>>,
    endless: Cell<bool>,
    pub(super) queries: RefCell<Vec<RunQuery>>,
}

impl ScriptHistory {
    pub(super) fn new(script: Vec<Result<RunPage, ListRunsError>>) -> Rc<ScriptHistory> {
        Rc::new(ScriptHistory {
            script: RefCell::new(script.into()),
            endless: Cell::new(false),
            queries: RefCell::default(),
        })
    }

    fn endless() -> Rc<ScriptHistory> {
        let history = ScriptHistory::new(Vec::new());
        history.endless.set(true);
        history
    }

    /// `after` of every query, in the order of the calls.
    pub(super) fn afters(&self) -> Vec<Option<RunRef>> {
        let queries = self.queries.borrow();
        queries.iter().map(|query| query.after.clone()).collect()
    }
}

impl HistoryStore for ScriptHistory {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        self.queries.borrow_mut().push(query.clone());
        if let Some(answer) = self.script.borrow_mut().pop_front() {
            return answer;
        }
        if self.endless.get() {
            Ok(page(Vec::new(), Some(EARLIER_1)))
        } else {
            Ok(page(Vec::new(), None))
        }
    }
}

fn refs(ids: &[&str]) -> Vec<Option<RunRef>> {
    ids.iter().map(|id| Some(run_of(id))).collect()
}

// ---------------------------------------------------------------------- case 32

/// Case 32, first form (CU1): an entry of a finish close without a result whose wait
/// failed is written `lost`, and the run is then broken: nothing more starts and nothing
/// is finished.
#[tokio::test(flavor = "local")]
async fn case_32_an_entry_whose_wait_fails_without_a_result_holds_the_finished_state_back() {
    let bench = Bench::new(HOOKS).await;
    bench.launcher.at_once("a");
    bench.launcher.fail_wait("on_success.0");
    // It must not start; if it does, the test fails on the events and does not hang.
    bench.launcher.at_once("always.0");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("on_success.0 running", 2).await;
    bench.clock.set(at(6));
    bench.launcher.end_without("on_success.0");

    let error = run.end().await.unwrap_err();
    assert!(
        matches!(&error, RunError::Unsettled { run, step } if *run == rid() && *step == key("on_success.0")),
        "{error:?}"
    );
    assert_eq!(
        bench.events.after("start on_success.0"),
        names(&["on_success.0 running", "on_success.0 lost"])
    );
    let state = bench.step("on_success.0").await;
    assert_eq!(state.status, StepStatus::Lost);
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::Lost));
    assert_eq!(state.attempts[0].detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(state.attempts[0].ended_at, Some(at(6)));
    assert_eq!(state.retry_at, None);
    assert_eq!(bench.launcher.launched(), names(&["a", "on_success.0"]));
    let stored = bench.run().await;
    assert_eq!(stored.status, RunStatus::Running);
    assert_eq!(stored.ended_at, None);
    assert_eq!(bench.files_active().await, [rid()]);
}

/// Case 32, second form (200 E1): with a result in place the result decides, whatever the
/// wait answered.
#[tokio::test(flavor = "local")]
async fn case_32_an_entry_whose_wait_fails_with_a_result_is_an_entry_like_any_other() {
    let bench = Bench::new(HOOKS).await;
    bench.launcher.at_once("a");
    bench.launcher.fail_wait("on_success.0");
    bench.launcher.at_once("always.0");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("on_success.0 running", 2).await;
    bench.launcher.end("on_success.0", 0);

    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.step("on_success.0").await.status, StepStatus::Success);
    assert_eq!(bench.step("always.0").await.status, StepStatus::Success);
    assert_eq!(
        bench.launcher.launched(),
        names(&["a", "on_success.0", "always.0"])
    );
    assert_eq!(bench.events.names().last().unwrap(), "run success");
    assert!(bench.files_active().await.is_empty());
}

/// Case 32, third form (CU2): in an attention close such an entry is written `lost` and
/// the close goes on, because nothing is finished there.
#[tokio::test(flavor = "local")]
async fn case_32_an_entry_whose_wait_fails_does_not_stop_an_attention_close() {
    let bench = Bench::new(PAIR).await;
    bench.launcher.at_once("b");
    bench.launcher.fail_wait("on_failure.0");
    bench.launcher.at_once("notify_failed.0");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen("b success").await;
    bench.launcher.end_without("a");
    bench.events.seen_times("on_failure.0 running", 2).await;
    bench.launcher.end_without("on_failure.0");

    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);
    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&[
            "on_failure.0 waiting",
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 lost",
            "notify_failed.0 waiting",
            "notify_failed.0 running",
            "start notify_failed.0",
            "notify_failed.0 running",
            "notify_failed.0 success",
        ])
    );
    assert_eq!(bench.step("on_failure.0").await.status, StepStatus::Lost);
    let stored = bench.run().await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.ended_at, None);
    assert_eq!(bench.events.count("run needs_attention"), 1);
}

// ---------------------------------------------------------------------- case 33

/// Case 33 (CE5): an entry without a timeout does not start, and the entry after it does.
/// The workflow value is one that the check of the format refuses.
#[tokio::test(flavor = "local")]
async fn case_33_an_entry_without_a_timeout_does_not_start() {
    let json = r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo a","timeout":"1m"}],"on_success":[{"run":"echo x","workdir":"nope","secrets":["PERO_X"]},{"run":"echo y","timeout":"1m"}]}"#;
    assert!(pero_workflow::check_bytes(json.as_bytes()).result.is_err());
    let workflow: Workflow = serde_json::from_str(json).unwrap();
    assert_eq!(workflow.hook_timeout(&workflow.on_success[0]), None);

    let bench = Bench::bare();
    bench.launcher.auto(&[]);
    let accepted = Bench::unchecked(json, workflow);
    let run = bench
        .engine()
        .create(start(), BTreeMap::new(), accepted)
        .await
        .unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    // The check for the timeout is the first: no lookup, no fetch, no state `running`.
    assert_eq!(
        bench.events.after("a success"),
        names(&[
            "on_success.0 waiting",
            "on_success.0 failed",
            "on_success.1 waiting",
            "on_success.1 running",
            "start on_success.1",
            "on_success.1 running",
            "on_success.1 success",
            "run success",
        ])
    );
    let state = bench.step("on_success.0").await;
    assert_eq!(state.status, StepStatus::Failed);
    assert_eq!(state.invocation, None);
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::StartFailed));
    assert_eq!(
        state.attempts[0].detail.as_deref(),
        Some("the step on_success.0 has no timeout")
    );
    assert_eq!(state.attempts[0].ended_at, Some(t0()));
    assert_eq!(bench.launcher.launched(), names(&["a", "on_success.1"]));
}

// ---------------------------------------------------------------------- case 34

/// Case 34 (HS2, HS3): a page without a run, a page that was cut, a page whose run says
/// nothing and a page that names an unlisted run are each followed by a query with
/// `after` = the `next` of that page; the first run that says something ends the look-back.
#[tokio::test(flavor = "local")]
async fn case_34_the_look_back_passes_over_pages_that_say_nothing() {
    let history = ScriptHistory::new(vec![
        Ok(page(Vec::new(), Some(EARLIER_1))),
        Ok(cut_page(EARLIER_2)),
        Ok(page(
            vec![summary(EARLIER_3, RunStatus::Cancelled)],
            Some(EARLIER_3),
        )),
        Ok(unlisted_page(EARLIER_4, EARLIER_4)),
        Ok(page(
            vec![summary("2026-12-24T22-00-00Z_0007", RunStatus::Failed)],
            Some("2026-12-24T22-00-00Z_0007"),
        )),
    ]);
    let found = look_back(history.as_ref(), &rid()).await;
    assert!(
        matches!(found, LookBack::Before(Some(Health::Failing))),
        "{found:?}"
    );
    assert_eq!(
        history.afters(),
        refs(&[
            "2026-12-25T03-00-00Z_0007",
            EARLIER_1,
            EARLIER_2,
            EARLIER_3,
            EARLIER_4
        ])
    );
    // HS1: the form of every query.
    for query in history.queries.borrow().iter() {
        assert_eq!(
            query.scope,
            RunScope::Workflow {
                space: demo(),
                workflow: w()
            }
        );
        assert!(!query.active_only);
        assert_eq!(query.limit, 1);
    }
}

/// Case 34 (HS2): each kind of page that says nothing, alone before a run that succeeded.
/// A look-back that stops at one of them answers `None` and not `Ok`.
#[tokio::test(flavor = "local")]
async fn case_34_each_page_that_says_nothing_is_passed_over() {
    let pages = [
        ("no run", page(Vec::new(), Some(EARLIER_1))),
        ("cut", cut_page(EARLIER_1)),
        ("unlisted", unlisted_page(EARLIER_1, EARLIER_1)),
        (
            "running",
            page(
                vec![summary(EARLIER_1, RunStatus::Running)],
                Some(EARLIER_1),
            ),
        ),
        (
            "queued",
            page(vec![summary(EARLIER_1, RunStatus::Queued)], Some(EARLIER_1)),
        ),
    ];
    for (what, first) in pages {
        let history = ScriptHistory::new(vec![
            Ok(first),
            Ok(page(vec![summary(EARLIER_2, RunStatus::Success)], None)),
        ]);
        let found = look_back(history.as_ref(), &rid()).await;
        assert!(
            matches!(found, LookBack::Before(Some(Health::Ok))),
            "{what}: {found:?}"
        );
        assert_eq!(
            history.afters(),
            refs(&["2026-12-25T03-00-00Z_0007", EARLIER_1]),
            "{what}"
        );
    }
}

/// Case 34 (HS3, HS4, HS5): the end of the list, an error and the bound.
#[tokio::test(flavor = "local")]
async fn case_34_the_look_back_ends_at_the_end_of_the_list_at_an_error_and_at_its_bound() {
    // A page without a run and without a `next`: one query.
    let history = ScriptHistory::new(Vec::new());
    let found = look_back(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookBack::Before(None)), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);

    // A run that says nothing on the last page of the list.
    let history = ScriptHistory::new(vec![Ok(page(
        vec![summary(EARLIER_1, RunStatus::Cancelled)],
        None,
    ))]);
    let found = look_back(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookBack::Before(None)), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);

    // An error ends it, also after pages that were passed over; no call follows it.
    let history = ScriptHistory::new(vec![
        Ok(page(Vec::new(), Some(EARLIER_1))),
        Err(ListRunsError::NotAFolder {
            path: "/data/runs".to_owned(),
        }),
        Ok(page(vec![summary(EARLIER_2, RunStatus::Failed)], None)),
    ]);
    let found = look_back(history.as_ref(), &rid()).await;
    assert!(
        matches!(found, LookBack::Failed(ListRunsError::NotAFolder { .. })),
        "{found:?}"
    );
    assert_eq!(history.queries.borrow().len(), 2);

    // No look-back makes more than `NOTIFY_LOOK_BACK` queries.
    let history = ScriptHistory::endless();
    let found = look_back(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookBack::Bound), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 16);
    assert_eq!(NOTIFY_LOOK_BACK, 16);
}

/// HS3, through the engine: a page without a run, a page that was cut and a page that
/// names an unlisted run stand before a failed run. The look-back passes over all three,
/// so a failing run finds the workflow failing and does not notify.
#[tokio::test(flavor = "local")]
async fn a_failure_behind_pages_that_say_nothing_silences_the_notification() {
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[("a", 1)]);
    let history = ScriptHistory::new(vec![
        Ok(page(Vec::new(), Some(EARLIER_1))),
        Ok(cut_page(EARLIER_2)),
        Ok(unlisted_page(EARLIER_3, EARLIER_3)),
        Ok(page(
            vec![summary(EARLIER_4, RunStatus::Failed)],
            Some(EARLIER_4),
        )),
    ]);
    let engine = bench.engine().with_history(Rc::clone(&history));
    let run = engine.start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    // The hook runs whatever the history says; the notification is silenced.
    assert_eq!(bench.launcher.launched(), names(&["a", "on_failure.0"]));
    assert_eq!(
        history.afters(),
        refs(&["2026-12-25T03-00-00Z_0007", EARLIER_1, EARLIER_2, EARLIER_3])
    );
}

/// The same pages before a run that succeeded, each kind alone: a look-back that stops at
/// the page reports no recovery.
#[tokio::test(flavor = "local")]
async fn a_recovery_is_reported_across_each_page_that_says_nothing() {
    let pages = [
        ("no run", page(Vec::new(), Some(EARLIER_1))),
        ("cut", cut_page(EARLIER_1)),
        ("unlisted", unlisted_page(EARLIER_1, EARLIER_1)),
    ];
    for (what, first) in pages {
        let bench = Bench::new(NOTE).await;
        bench.launcher.auto(&[]);
        let history = ScriptHistory::new(vec![
            Ok(first),
            Ok(page(vec![summary(EARLIER_2, RunStatus::Failed)], None)),
        ]);
        let engine = bench.engine().with_history(Rc::clone(&history));
        let run = engine.start_run(start()).await.unwrap();
        assert_eq!(run.end().await.unwrap(), RunStatus::Success, "{what}");
        assert_eq!(
            bench.launcher.launched(),
            names(&["a", "notify_recovered.0"]),
            "{what}"
        );
        assert_eq!(history.queries.borrow().len(), 2, "{what}");
    }
}

// ---------------------------------------------------------------------- NF5

/// NF5: the look-back is made once per close, not once for every command of the
/// notification, and after the hooks.
#[tokio::test(flavor = "local")]
async fn the_look_back_is_made_once_for_a_notification_with_two_commands() {
    let bench = Bench::new(TWICE).await;
    bench.launcher.auto(&[("a", 1)]);
    let history = ScriptHistory::new(Vec::new());
    let engine = bench.engine().with_history(Rc::clone(&history));
    let run = engine.start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(
        bench.launcher.launched(),
        names(&["a", "notify_failed.0", "notify_failed.1"])
    );
    assert_eq!(bench.launcher.launch("notify_failed.1").command, "echo nf1");
    assert_eq!(history.queries.borrow().len(), 1);
    assert_eq!(history.afters(), refs(&["2026-12-25T03-00-00Z_0007"]));
}

// ---------------------------------------------------------------------- CL7

/// CL7: a write that the store refuses inside an attention close breaks the run. The
/// answer is the error, not `Ok(NeedsAttention)`, and no further entry starts.
#[tokio::test(flavor = "local")]
async fn a_write_refused_inside_an_attention_close_breaks_the_run() {
    for refused in [
        "on_failure.0 waiting",
        "on_failure.0 running",
        "on_failure.0 success",
    ] {
        let bench = Bench::new(NOTE).await;
        bench.launcher.at_once("on_failure.0");
        bench.launcher.at_once("notify_failed.0");
        bench.store.refuse(refused);
        let run = bench.engine().start_run(start()).await.unwrap();
        bench.events.seen_times("a running", 2).await;
        bench.launcher.end_without("a");

        let error = run.end().await.unwrap_err();
        assert!(
            matches!(&error, RunError::WriteStepState { step, .. } if *step == key("on_failure.0")),
            "{refused}: {error:?}"
        );
        assert_eq!(bench.events.names().last().unwrap(), refused, "{refused}");
        assert_eq!(bench.events.count("start notify_failed.0"), 0, "{refused}");
        assert_eq!(
            bench.events.count("notify_failed.0 waiting"),
            0,
            "{refused}"
        );
        assert_eq!(bench.run().await.status, RunStatus::NeedsAttention);
    }
}

/// CL7: the same for a write of a notification entry, the last list of the close.
#[tokio::test(flavor = "local")]
async fn a_refused_write_of_a_notification_entry_breaks_a_run_that_needs_attention() {
    let bench = Bench::new(NOTE).await;
    bench.launcher.at_once("on_failure.0");
    bench.launcher.at_once("notify_failed.0");
    bench.store.refuse("notify_failed.0 success");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end_without("a");
    let error = run.end().await.unwrap_err();
    assert!(
        matches!(&error, RunError::WriteStepState { step, .. } if *step == key("notify_failed.0")),
        "{error:?}"
    );
}

/// CL7: the second `running` write of an entry is refused, so the run is broken while the
/// entry runs. The entry is awaited, the write of its end is tried once, no further entry
/// starts, no finished state is written, and the answer is the first error.
#[tokio::test(flavor = "local")]
async fn the_end_of_an_entry_is_written_in_a_run_that_is_already_broken() {
    let bench = Bench::new(HOOKS).await;
    bench.launcher.at_once("a");
    bench.launcher.at_once("always.0");
    // The first `running` write passes, the one with the process is refused.
    bench.store.refuse_after("on_success.0 running", 1);
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("on_success.0 running", 2).await;
    // Nothing goes on until the entry ends: the run task waits for it.
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
    assert_eq!(bench.events.names().last().unwrap(), "on_success.0 running");
    bench.clock.set(at(6));
    bench.launcher.end("on_success.0", 0);

    let error = run.end().await.unwrap_err();
    assert!(
        matches!(&error, RunError::WriteStepState { step, .. } if *step == key("on_success.0")),
        "{error:?}"
    );
    assert_eq!(
        bench.events.after("start on_success.0"),
        names(&["on_success.0 running", "on_success.0 success"])
    );
    assert_eq!(bench.events.count("on_success.0 success"), 1);
    assert_eq!(
        *bench.store.results_read.borrow(),
        names(&["a 1", "on_success.0 1"])
    );
    let state = bench.step("on_success.0").await;
    assert_eq!(state.status, StepStatus::Success);
    assert_eq!(state.attempts[0].ended_at, Some(at(6)));
    assert_eq!(bench.run().await.status, RunStatus::Running);
    assert_eq!(bench.files_active().await, [rid()]);
}

// ---------------------------------------------------------------------- case 35

fn step_state(id: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: rid().run_id,
        step: key(id),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// Case 35 (CV2): the first lost step in the order of the file, also when a failed step
/// stands before it; the first failed step when none is lost; nothing otherwise.
#[test]
fn case_35_the_failed_step() {
    use StepStatus::{Failed, Lost, NotRun, Running, Success, Waiting, WaitingForRetry};
    let told = |statuses: &[(&str, StepStatus)]| {
        let steps: Vec<StepState> = statuses
            .iter()
            .map(|(id, status)| step_state(id, *status))
            .collect();
        failed_step(&steps).map(|step| step.as_str().to_owned())
    };
    assert_eq!(
        told(&[("a", Success), ("b", Failed), ("c", Lost), ("d", Lost)]).as_deref(),
        Some("c")
    );
    assert_eq!(
        told(&[("z", Lost), ("a", Failed)]).as_deref(),
        Some("z"),
        "the order of the file, not that of the ids"
    );
    assert_eq!(
        told(&[("a", Success), ("b", NotRun), ("c", Failed), ("d", Failed)]).as_deref(),
        Some("c")
    );
    assert_eq!(
        told(&[
            ("a", Success),
            ("b", NotRun),
            ("c", Waiting),
            ("d", Running),
            ("e", WaitingForRetry)
        ]),
        None
    );
    assert_eq!(told(&[]), None);
}

// ---------------------------------------------------------------------- case 36

const LOGGED: &str = "steps:\n  - {id: a, run: echo hidden-command}\non_failure:\n  - {run: echo hidden-command, secrets: [TOKEN]}\n  - {run: echo hidden-command, workdir: nope}\nnotify:\n  failed:\n    - {run: echo hidden-command}\n    - {run: echo hidden-command}\n";

fn start_with(entropy: u32) -> RunStart {
    RunStart::manual(demo(), w(), Actor::Daemon, interval(), entropy)
}

/// Case 36 (CI1, CI2, CI3): one line at `warn` for every attempt of an entry that ends
/// with a reason, one at `info` when a notification fires, one at `warn` for a look-back
/// that ends with an error; and no line holds a command text, a secret value or a detail.
#[tokio::test(flavor = "local")]
async fn case_36_the_lines_of_the_log() {
    record_the_log();
    let bench = Bench::new(LOGGED).await;
    bench.launcher.auto(&[("a", 1), ("on_failure.0", 3)]);
    let history = ScriptHistory::new(vec![Err(ListRunsError::NotAFolder {
        path: "/data/runs\nx".to_owned(),
    })]);
    let engine = bench.engine().with_history(Rc::clone(&history));
    // An entropy that no other test uses: the lines of this run are found by its id.
    let run = engine.start_run(start_with(361)).await.unwrap();
    let id = RunId::new(t0(), 361).to_string();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(bench.events.count("fetch"), 1);
    assert_eq!(bench.launcher.launch("on_failure.0").mask, [TOKEN_VALUE]);

    let lines = RECORDER.lines_of(&id);
    let named = format!("run {id} of the workflow w in the space demo");
    for (_, line) in &lines {
        assert!(line.starts_with(&named), "{line}");
        assert!(!line.contains(TOKEN_VALUE), "{line}");
        assert!(!line.contains("hidden-command"), "{line}");
        // The detail of the start failure names the working directory.
        assert!(!line.contains("working directory"), "{line}");
        assert!(!line.contains("nope"), "{line}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }
    let at_level = |level: log::Level| -> Vec<&str> {
        lines
            .iter()
            .filter(|(found, _)| *found == level)
            .map(|(_, line)| line.as_str())
            .collect()
    };
    let warnings = at_level(log::Level::Warn);
    assert_eq!(
        warnings,
        [
            format!("{named}, step on_failure.0, attempt 1: ended with the reason exit_code"),
            format!("{named}, step on_failure.1, attempt 1: ended with the reason start_failed"),
            format!(
                "{named}: cannot read the run history, the notification is decided as for a first run: the entry /data/runs\u{fffd}x is not a folder"
            ),
        ]
    );
    let info = at_level(log::Level::Info);
    assert_eq!(
        info,
        [
            format!("{named}: created from version 1"),
            format!("{named}: the notification notify_failed fires with 2 commands"),
            format!("{named}: ended as failed"),
        ]
    );
    assert!(at_level(log::Level::Error).is_empty());
}

/// Case 36 (CI2): a look-back that ends at its bound is logged at `warn`; one that finds
/// the end of the list, and an entry that succeeds, log nothing at `warn`.
#[tokio::test(flavor = "local")]
async fn case_36_a_look_back_that_ends_at_its_bound_is_logged() {
    record_the_log();
    let warnings = |id: &str| -> Vec<String> {
        RECORDER
            .lines_of(id)
            .into_iter()
            .filter(|(level, _)| *level == log::Level::Warn)
            .map(|(_, line)| line)
            .collect()
    };

    let bench = Bench::new(TWICE).await;
    bench.launcher.auto(&[("a", 1)]);
    let history = ScriptHistory::endless();
    let engine = bench.engine().with_history(Rc::clone(&history));
    let run = engine.start_run(start_with(362)).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    let id = RunId::new(t0(), 362).to_string();
    assert_eq!(history.queries.borrow().len(), 16);
    assert_eq!(
        warnings(&id),
        [format!(
            "run {id} of the workflow w in the space demo: no earlier run with an outcome within 16 pages of the run history, the notification is decided as for a first run"
        )]
    );
    // HS4: the answer is "none before", so the failure notifies.
    assert_eq!(
        bench.launcher.launched(),
        names(&["a", "notify_failed.0", "notify_failed.1"])
    );

    let bench = Bench::new(TWICE).await;
    bench.launcher.auto(&[("a", 1)]);
    let run = bench.engine().start_run(start_with(363)).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    let id = RunId::new(t0(), 363).to_string();
    assert!(warnings(&id).is_empty(), "{:?}", warnings(&id));
}

// ---------------------------------------------------------------------- case 37

/// Case 37 (CE6, 200 E2): the result of an entry is read once, also when its wait failed,
/// and the log stop of its result is recorded in the attempt.
#[tokio::test(flavor = "local")]
async fn case_37_the_result_of_an_entry_is_read_once_and_its_log_stop_is_recorded() {
    let bench = Bench::new(HOOKS).await;
    bench.launcher.at_once("a");
    bench.launcher.fail_wait("on_success.0");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("on_success.0 running", 2).await;
    bench.clock.set(at(6));
    let result = StepResult {
        log_stop: Some(LogStopCause::WriteFailed),
        ..bench
            .launcher
            .result("on_success.0", Exit::Exited { code: 0 })
    };
    bench.launcher.end_with("on_success.0", &result);
    bench.events.seen_times("always.0 running", 2).await;
    bench.launcher.end_without("always.0");
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    assert_eq!(
        *bench.store.results_read.borrow(),
        names(&["a 1", "on_success.0 1", "always.0 1"])
    );
    let state = bench.step("on_success.0").await;
    assert_eq!(state.status, StepStatus::Success);
    assert_eq!(state.attempts[0].log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(state.attempts[0].ended_at, Some(at(6)));
    // CU3: without a result, after a wait that answered `Ok`, the entry is only lost.
    assert_eq!(bench.step("always.0").await.status, StepStatus::Lost);
}

/// Case 37 (CE6, 200 A8): the permit of an entry is given back after the last write of a
/// start that failed, and before the gate is asked for the next entry.
#[tokio::test(flavor = "local")]
async fn case_37_the_permit_of_an_entry_that_cannot_start_is_given_back_after_its_last_write() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok, workdir: nope}\n  - {run: echo ok2}\n",
    )
    .await;
    bench.launcher.auto(&[]);
    let gate = bench.gate();
    // Every request finds its grant waiting.
    for what in ["run", "a", "on_success.0", "on_success.1"] {
        gate.grant(what);
    }
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(
        bench.events.after("a success"),
        names(&[
            "drop a",
            "ask on_success.0",
            "on_success.0 waiting",
            "on_success.0 failed",
            "drop on_success.0",
            "ask on_success.1",
            "on_success.1 waiting",
            "on_success.1 running",
            "start on_success.1",
            "on_success.1 running",
            "on_success.1 success",
            "drop on_success.1",
            "run success",
            "drop run",
        ])
    );
}
