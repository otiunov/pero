//! Retries with a real wrapper: the cases 26 and 27 (specification, RT4, DL3, WT1, WT3 to
//! WT5 and WT8).

use std::collections::BTreeMap;

use pero_acceptance::{StateDocs, poll_until, within};
use pero_contracts::Duration;
use pero_contracts::api::{LogItem, RunLogRequest};
use pero_contracts::state::{FailureReason, RunStatus, StepResult, StepStatus};
use pero_contracts::step_log::LogEntry;
use pero_engine::RunError;
use pero_state::{LogStore, RunStore};

use crate::support::{Real, key, rid_ref};

/// The workflow of case 26 after `HEAD`: the command of `a` counts its attempts in a file of
/// its output folder and succeeds at the third, and `b` copies that file.
const THIRD_TIME: &str = "steps:\n  - id: a\n    retries: {attempts: 3}\n    run: n=$(cat \"$PERO_OUTPUT_DIR/n\" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > \"$PERO_OUTPUT_DIR/n\"; echo \"try $n\"; test $n -ge 3\n  - id: b\n    needs: [a]\n    run: cat \"$PERO_INPUTS_DIR/a/output/n\" > \"$PERO_OUTPUT_DIR/copy\"\n";

/// The workflow of case 27 after `HEAD`: the command of `a` fails with the code 3 the first
/// time and succeeds when it finds the file that it left.
const SECOND_TIME: &str = "steps:\n  - id: a\n    retries: {attempts: 2, delay: 30s}\n    run: test -f \"$PERO_OUTPUT_DIR/seen\" || { touch \"$PERO_OUTPUT_DIR/seen\"; exit 3; }\n";

/// The result of the attempt `n` of the step `x` that the store reads.
async fn result_of(real: &Real, x: &str, n: u32) -> StepResult {
    let (run, step) = (rid_ref(), key(x));
    let read = real.store.step_result(&run, &step, n);
    match within("the result of the attempt", read).await {
        Ok(Some(result)) => result,
        other => panic!("the store has no result of the attempt {n} of the step {x}: {other:?}"),
    }
}

/// The texts of the entries of the log of the attempt `n` of the step `x`, read through the
/// store.
async fn log_texts_of(real: &Real, x: &str, n: u32) -> Vec<String> {
    let run = rid_ref();
    let request = RunLogRequest {
        space: run.space,
        workflow: run.workflow,
        run_id: run.run_id,
        step: key(x),
        attempt: Some(n),
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    };
    let read = match within("the log of the attempt", real.store.read_log(&request)).await {
        Ok(read) => read,
        Err(error) => {
            panic!("the store cannot read the log of the attempt {n} of the step {x}: {error:?}")
        }
    };
    assert!(
        !read.cut,
        "the log of the attempt {n} of the step {x} was not read to its end"
    );
    assert!(!read.answer.more);
    read.answer
        .entries
        .into_iter()
        .map(|LogItem { entry, .. }| match entry {
            LogEntry::Line(line) => line.text,
            LogEntry::Gap(gap) => {
                panic!("the log of the attempt {n} of the step {x} has a gap: {gap:?}")
            }
        })
        .collect()
}

/// Fails unless the run ended with `Ok` of `success`.
fn assert_success(answer: Result<RunStatus, RunError>) {
    match answer {
        Ok(status) => assert_eq!(status, RunStatus::Success),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_26_a_command_that_succeeds_at_its_third_attempt() {
    let real = Real::new(THIRD_TIME).await;

    // No clock is moved: the step has no delay, and both clocks show T0.
    let answer = real.run_to_its_end().await;

    assert_success(answer);
    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Success);
    assert_eq!(a.retry_at, None);
    assert_eq!(a.attempts.len(), 3, "{a:?}");
    for (attempt, n) in a.attempts.iter().zip(1_u32..) {
        assert_eq!(attempt.number, n);
        assert!(attempt.process.is_some(), "attempt {n}: {attempt:?}");
        if n < 3 {
            assert_eq!(attempt.exit_code, Some(1), "attempt {n}");
            assert_eq!(attempt.reason, Some(FailureReason::ExitCode), "attempt {n}");
        } else {
            assert_eq!(attempt.exit_code, Some(0), "attempt {n}");
            assert_eq!(attempt.reason, None, "attempt {n}");
        }
        // Every attempt has a result and a log of its own.
        assert_eq!(result_of(&real, "a", n).await.attempt, n);
        assert_eq!(
            log_texts_of(&real, "a", n).await,
            vec![format!("try {n}")],
            "the log of attempt {n}"
        );
    }
    // The output folder was kept from attempt to attempt, and `b` found it.
    assert_eq!(real.output("a", "n"), b"3\n");
    assert_eq!(real.output("b", "copy"), b"3\n");
    assert_eq!(real.stored_step("b").await.status, StepStatus::Success);
    assert_eq!(real.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_27_the_wait_between_two_attempts() {
    let real = Real::new(SECOND_TIME).await;

    let run = real.started(BTreeMap::new()).await;
    let end = tokio::task::spawn_local(run.end());
    // A real wrapper brings this state, so the test polls for it. The probe cannot await,
    // and the documents of the data root are read without the store.
    let run_id = rid_ref().run_id;
    poll_until("the state waiting_for_retry of the step a", || {
        StateDocs::read(real.sandbox.data_root())
            .step(&run_id, "a")
            .filter(|state| state.status == StepStatus::WaitingForRetry)
            .map(|_| ())
    })
    .await;
    let waiting = real.stored_step("a").await;
    within(
        "one pending sleep of the clock of the engine",
        real.clock.wait_for_pending(1),
    )
    .await;

    assert_eq!(waiting.status, StepStatus::WaitingForRetry);
    assert_eq!(waiting.attempts.len(), 1, "{waiting:?}");
    let first = waiting.attempts[0].clone();
    assert_eq!(first.number, 1);
    assert_eq!(first.exit_code, Some(3));
    assert_eq!(first.reason, Some(FailureReason::ExitCode));
    let ended_at = first.ended_at.expect("the attempt has ended");
    let retry_at = waiting.retry_at.expect("a step that waits has a retry_at");
    assert_eq!(
        Some(retry_at),
        ended_at.checked_add(Duration::from_secs(30))
    );
    assert_eq!(real.clock.pending_sleeps(), 1);
    assert_eq!(real.clock.next_deadline(), Some(retry_at));
    assert!(
        !end.is_finished(),
        "end() answered while the step waits for its retry"
    );

    // First the clock of the wrappers, then that of the engine, to the same moment.
    real.sandbox.clock().set(retry_at);
    real.clock.set(retry_at);
    let answer = match within("the answer of the task that awaits the end", end).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits the end of the run failed: {error}"),
    };

    assert_success(answer);
    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Success);
    assert_eq!(a.retry_at, None);
    assert_eq!(a.attempts.len(), 2, "{a:?}");
    assert_eq!(a.attempts[0], first);
    let second = &a.attempts[1];
    assert_eq!(second.number, 2);
    assert_eq!(second.started_at, retry_at);
    assert_eq!(second.exit_code, Some(0));
    assert_eq!(second.reason, None);
    assert_eq!(real.clock.pending_sleeps(), 0);
}
