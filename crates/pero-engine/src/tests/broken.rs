//! Failures of the engine itself: a store that refuses a write, a run that is stuck, and
//! what the log of the daemon says about them.

use std::collections::BTreeMap;
use std::sync::{Mutex, Once, PoisonError};

use pero_contracts::RunId;
use pero_contracts::state::{Actor, RunStatus, StepStatus};
use pero_contracts::workflow::Workflow;

use super::support::{Bench, TOKEN_VALUE, demo, interval, key, names, rid, start, t0, w};
use crate::{RunError, RunStart};

/// Z1, point 2: in a broken run, an attempt that fails afterwards is written and marks
/// nothing, and an attempt that is lost afterwards does not write the run state.
#[tokio::test(flavor = "local")]
async fn in_a_broken_run_a_later_failure_marks_nothing_and_a_later_loss_writes_no_run_state() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [b]}\n  - {id: d, run: echo d}\n",
    )
    .await;
    bench.store.refuse("a success");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("d running", 2).await;

    bench.launcher.end("a", 0);
    bench.events.seen("a success").await;
    bench.launcher.end("b", 1);
    bench.events.seen("b failed").await;
    bench.launcher.end_without("d");
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("a")));
    assert_eq!(
        bench.events.after("a success"),
        names(&["b failed", "d lost"])
    );
    assert_eq!(bench.step("b").await.status, StepStatus::Failed);
    assert_eq!(bench.step("c").await.status, StepStatus::Waiting);
    assert_eq!(bench.step("d").await.status, StepStatus::Lost);
    assert_eq!(bench.run().await.status, RunStatus::Running);
    assert_eq!(bench.files_active().await, [rid()]);
}

/// G4: the run permit of a broken run is dropped when its task ends, and the permit of the
/// attempt whose write failed is dropped as well.
#[tokio::test(flavor = "local")]
async fn a_broken_run_drops_its_run_permit() {
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
    bench.store.refuse("a success");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    gate.grant("a");
    bench.events.seen_times("a running", 2).await;
    assert_eq!(bench.events.count("drop run"), 0);

    bench.launcher.end("a", 0);
    assert!(matches!(
        run.end().await,
        Err(RunError::WriteStepState { .. })
    ));
    let after = bench.events.after("a success");
    assert_eq!(after.iter().filter(|event| *event == "drop run").count(), 1);
    assert_eq!(after.iter().filter(|event| *event == "drop a").count(), 1);
    assert_eq!(after.len(), 2);
}

/// G4: the run permit of a run whose first write is refused is dropped too.
#[tokio::test(flavor = "local")]
async fn a_run_that_breaks_at_its_first_write_drops_its_run_permit() {
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
    bench.store.refuse("run running");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    assert!(matches!(
        run.end().await,
        Err(RunError::WriteRunState { .. })
    ));
    assert_eq!(
        bench.events.names(),
        names(&["create", "ask run", "run running", "drop run"])
    );
}

/// Z1 point 2: the store refuses the write that names the process of an attempt. The run
/// is broken, and the attempt runs all the same: it is awaited, and the one write of its
/// end is still tried.
#[tokio::test(flavor = "local")]
async fn an_attempt_whose_process_write_is_refused_is_still_awaited() {
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
    bench.store.refuse_after("a running", 1);
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    // The refused write left the first state: an open attempt without a process.
    assert_eq!(bench.step("a").await.attempts[0].process, None);

    bench.launcher.end("a", 0);
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("a")));
    assert_eq!(
        bench.events.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a success",
        ])
    );
    assert_eq!(bench.step("a").await.status, StepStatus::Success);
    assert_eq!(bench.run().await.status, RunStatus::Running);
}

fn unchecked(json: &str) -> Workflow {
    serde_json::from_str(json).unwrap()
}

/// Case 80 (Z4): a step that needs a step the workflow does not have waits for ever. The
/// run is broken with `Stuck`, after everything that could run has run.
#[tokio::test(flavor = "local")]
async fn case_80_a_step_that_nothing_can_start_ends_the_run_as_stuck() {
    let json = r#"{"format":1,"name":"w","defaults":{"timeout":"1m"},"steps":[{"id":"a","run":"echo a"},{"id":"b","run":"echo b","needs":["ghost"]}]}"#;
    assert!(pero_workflow::check_bytes(json.as_bytes()).result.is_err());
    let bench = Bench::bare();
    bench.launcher.auto(&[]);
    let accepted = Bench::unchecked(json, unchecked(json));
    let run = bench
        .engine()
        .create(start(), BTreeMap::new(), accepted)
        .await
        .unwrap();
    let error = run.end().await.unwrap_err();

    assert!(matches!(&error, RunError::Stuck { run } if *run == rid()));
    assert_eq!(
        error.to_string(),
        "the run 2026-12-25T03-00-00Z_0007 has a step that waits and nothing that could start it"
    );
    assert_eq!(bench.events.names().last().unwrap(), "a success");
    assert_eq!(bench.step("b").await.status, StepStatus::Waiting);
    assert_eq!(bench.run().await.status, RunStatus::Running);
    assert_eq!(bench.files_active().await, [rid()]);
}

/// Case 80 (Z4): two steps that need each other. Nothing starts.
#[tokio::test(flavor = "local")]
async fn case_80_steps_that_need_each_other_end_the_run_as_stuck() {
    let json = r#"{"format":1,"name":"w","defaults":{"timeout":"1m"},"steps":[{"id":"a","run":"echo a","needs":["b"]},{"id":"b","run":"echo b","needs":["a"]}]}"#;
    let bench = Bench::bare();
    let accepted = Bench::unchecked(json, unchecked(json));
    let run = bench
        .engine()
        .create(start(), BTreeMap::new(), accepted)
        .await
        .unwrap();
    assert!(matches!(run.end().await, Err(RunError::Stuck { .. })));
    assert_eq!(bench.events.names(), names(&["create", "run running"]));
}

// ---------------------------------------------------------------------- the log

/// The logger of the test program: it keeps every line of every test.
pub(super) struct Recorder {
    lines: Mutex<Vec<(log::Level, String)>>,
}

impl Recorder {
    /// The lines that name this run id, with their levels, in the order they were logged.
    pub(super) fn lines_of(&self, id: &str) -> Vec<(log::Level, String)> {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        lines
            .iter()
            .filter(|(_, line)| line.contains(id))
            .cloned()
            .collect()
    }
}

pub(super) static RECORDER: Recorder = Recorder {
    lines: Mutex::new(Vec::new()),
};

impl log::Log for Recorder {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        lines.push((record.level(), record.args().to_string()));
    }

    fn flush(&self) {}
}

pub(super) fn record_the_log() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&RECORDER).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// Case 79 (I1, I2, Z1): a run with a secret, an error of a wait, a lost attempt and two
/// refused writes logs no secret value, no command text and no control character; the
/// broken run is logged once at `error`, and the later failure at `warn`.
#[tokio::test(flavor = "local")]
async fn case_79_the_log_names_the_run_and_holds_nothing_secret() {
    record_the_log();
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo hidden-command, secrets: [TOKEN]}\n  - {id: b, run: echo hidden-command}\n",
    )
    .await;
    bench.launcher.fail_wait("a");
    bench.store.refuse("a lost");
    bench.store.refuse("b success");
    // An entropy that no other test uses: the lines of this run are found by its id.
    let by = Actor::User {
        name: "alice".to_owned(),
    };
    let run = bench
        .engine()
        .start_run(RunStart::manual(demo(), w(), by, interval(), 79))
        .await
        .unwrap();
    let id = RunId::new(t0(), 79).to_string();
    assert_eq!(run.run_ref().run_id.to_string(), id);

    bench.events.seen_times("b running", 2).await;
    assert_eq!(bench.events.count("fetch"), 1);
    assert_eq!(bench.launcher.launch("a").mask, [TOKEN_VALUE]);
    bench.launcher.end_without("a");
    bench.events.seen("a lost").await;
    bench.launcher.end("b", 0);
    assert!(matches!(
        run.end().await,
        Err(RunError::WriteStepState { step, .. }) if step == key("a")
    ));

    let lines: Vec<(log::Level, String)> = RECORDER
        .lines
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, line)| line.contains(&id))
        .cloned()
        .collect();
    for (_, line) in &lines {
        assert!(!line.contains(TOKEN_VALUE), "{line}");
        assert!(!line.contains("hidden-command"), "{line}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
        assert!(
            line.contains("of the workflow w in the space demo"),
            "{line}"
        );
    }
    let at_level = |level: log::Level| -> Vec<&str> {
        lines
            .iter()
            .filter(|(found, _)| *found == level)
            .map(|(_, line)| line.as_str())
            .collect()
    };

    let info = at_level(log::Level::Info);
    assert_eq!(info.len(), 1, "{info:?}");
    assert!(info[0].ends_with("created from version 1"), "{info:?}");

    let errors = at_level(log::Level::Error);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("is broken")
            && errors[0].contains("cannot write the state of the step a"),
        "{errors:?}"
    );

    let warnings = at_level(log::Level::Warn);
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(
        warnings[0].contains("step a, attempt 1")
            && warnings[0].contains("the wait broke\u{fffd}in two lines"),
        "{warnings:?}"
    );
    assert!(
        warnings[1].ends_with("step a, attempt 1: the attempt is lost"),
        "{warnings:?}"
    );
    assert!(
        warnings[2].contains("cannot write the state of the step b"),
        "{warnings:?}"
    );
}

/// I1: the end of a run is logged at `info`, with its status.
#[tokio::test(flavor = "local")]
async fn the_end_of_a_run_is_logged() {
    record_the_log();
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
    bench.launcher.auto(&[]);
    let by = Actor::Daemon;
    let run = bench
        .engine()
        .start_run(RunStart::manual(demo(), w(), by, interval(), 80))
        .await
        .unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    let id = RunId::new(t0(), 80).to_string();
    let lines = RECORDER.lines.lock().unwrap();
    let ended = format!("run {id} of the workflow w in the space demo: ended as success");
    assert!(
        lines
            .iter()
            .any(|(level, line)| *level == log::Level::Info && *line == ended),
        "{ended}"
    );
}
