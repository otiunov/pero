//! The check in a run, with the scripted engine or with an engine without a checker: the
//! cases 14 to 25 and the case 67 (specification, 6.1). The checker of these cases answers
//! what the test tells it, so neither file of a check needs to exist.

use std::rc::Rc;

use pero_acceptance::within;
use pero_contracts::state::{FailureReason, RunStatus, StepResult, StepStatus};
use pero_engine::{
    CheckError, CheckFailure, CheckVerdict, DETAIL_CHECK_NOT_MADE, DETAIL_CHECK_TIMED_OUT,
};
use pero_state::RunStore;

use crate::kit::{
    CHK, CHK2, CHKHOOK, CHKONE, CHKPAR, CHKR, Instruction, S, Scripted, after_first_launches,
    end_attempt, end_entry, held, just_before, key_of, launched_again, launches_of, limit_after,
    limit_secs, one_attempt, out, pending, put_result, put_schema, quartet, req, result_of,
    scripted, started, write_named, writes_and_launches_after,
};
use crate::support::{
    Event, Fixture, ONE, ONE_RUN, assert_status, at, ended, ending, exited, joined, names, rid_ref,
    start, start_with,
};

/// The failed verdict of the cases 15 and 25.
fn failed_verdict() -> CheckVerdict {
    CheckVerdict::Failed(CheckFailure::of(&CheckError::Mismatch {
        file: "/x/r.json".to_owned(),
        schema: "/x/s.json".to_owned(),
    }))
}

/// The start and the action of case 14 with an engine that has no checker: the two files
/// match, and `a` ends with this code at T0 + 5 s.
async fn without_a_checker(code: i32) -> (Fixture, Result<RunStatus, pero_engine::RunError>) {
    let fx = Fixture::new(CHK).await;
    put_schema(&fx, S);

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    put_result(&fx, r#"{"rows":3}"#);
    end_attempt(&fx, "a", 1, 5, exited(code));
    let answer = ended(run).await;
    (fx, answer)
}

#[tokio::test(flavor = "local")]
async fn case_14_an_engine_without_a_checker() {
    let (fx, answer) = without_a_checker(0).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a failed", "b not_run", "run failed"])
    );
    let state = fx.stored_step("a").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
    assert_eq!(
        attempt.detail.as_deref(),
        Some("the result check could not be made: this engine has no result checker")
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_14_an_engine_without_a_checker_and_an_attempt_that_failed() {
    let (fx, _) = without_a_checker(1).await;

    let state = fx.stored_step("a").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.reason, Some(FailureReason::ExitCode));
    assert_eq!(attempt.detail, None);
}

#[tokio::test(flavor = "local")]
async fn case_15_what_each_answer_records() {
    let rows = vec![
        (
            Instruction::Answer(CheckVerdict::Passed),
            StepStatus::Success,
            None,
            None,
        ),
        (
            Instruction::Answer(failed_verdict()),
            StepStatus::Failed,
            Some(FailureReason::CheckFailed),
            Some("the result file /x/r.json does not match the schema file /x/s.json"),
        ),
        (
            Instruction::refuse("the check process ended without an answer"),
            StepStatus::Failed,
            Some(FailureReason::CheckFailed),
            Some("the result check could not be made: the check process ended without an answer"),
        ),
    ];

    for (row, (instruction, status, reason, detail)) in rows.into_iter().enumerate() {
        // Neither file exists.
        let fx = Fixture::new(CHK).await;
        let bench = scripted(&fx, vec![instruction]);
        let passes = status == StepStatus::Success;

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        end_attempt(&fx, "a", 1, 5, exited(0));
        fx.seen(&format!("a {status}")).await;
        let pending_after_a = fx.clock.pending_sleeps();
        if passes {
            fx.launched("b").await;
            end_attempt(&fx, "b", 1, 6, exited(0));
        }
        let answer = ended(run).await;

        if passes {
            assert_status(answer, RunStatus::Success);
        } else {
            assert_status(answer, RunStatus::Failed);
            assert!(
                fx.names().contains(&"b not_run".to_owned()),
                "row {row}: {:?}",
                fx.names()
            );
        }
        let state = fx.stored_step("a").await;
        assert_eq!(state.status, status, "row {row}");
        let attempt = one_attempt(&state);
        assert_eq!(attempt.reason, reason, "row {row}");
        assert_eq!(attempt.detail.as_deref(), detail, "row {row}");
        assert_eq!(attempt.ended_at, Some(at(5)), "row {row}");
        assert_eq!(attempt.exit_code, Some(0), "row {row}");
        assert_eq!(attempt.signal, None, "row {row}");
        assert_eq!(bench.checker.requests(), vec![req(&fx, "a")], "row {row}");
        assert_eq!(bench.clock.sleeps(), 1, "row {row}: the sleeps counted");
        assert_eq!(
            pending_after_a, 0,
            "row {row}: the pending sleeps after the write of a"
        );
        assert_eq!(
            bench.checker.drops(),
            Vec::<Vec<String>>::new(),
            "row {row}"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_16_the_time_limit() {
    let fx = Fixture::new(CHK).await;
    let bench = scripted(&fx, vec![Instruction::Hold]);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &bench.checker).await;
    let deadline = fx.clock.next_deadline();
    let requests_held = bench.checker.requests();
    let stored_held = fx.stored_step("a").await;

    // One millisecond before the limit: nothing follows.
    fx.clock.set(just_before(limit_after(5)));
    fx.settle().await;
    let events_before = after_first_launches(&fx, &["a"]);
    let pending_before = fx.clock.pending_sleeps();

    fx.clock.set(limit_after(5));
    assert_status(ended(run).await, RunStatus::Failed);

    assert_eq!(deadline, Some(limit_after(5)));
    assert_eq!(requests_held.len(), 1, "the requests at the read");
    assert_eq!(stored_held.status, StepStatus::Running);
    assert_eq!(one_attempt(&stored_held).ended_at, None);
    assert_eq!(
        events_before,
        Vec::<String>::new(),
        "the events after the second `a running`, one millisecond before the limit"
    );
    assert_eq!(pending_before, 1);

    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a failed", "b not_run", "run failed"])
    );
    let state = fx.stored_step("a").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.ended_at, Some(at(5)));
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, Some(FailureReason::CheckFailed));
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_CHECK_TIMED_OUT));
    let drops = bench.checker.drops();
    assert_eq!(drops.len(), 1, "the drops: {drops:?}");
    assert!(
        !drops[0].contains(&"a failed".to_owned()),
        "the events at the drop: {:?}",
        drops[0]
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(bench.clock.sleeps(), 1, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_17_an_answer_that_is_there_at_the_limit_stands() {
    let fx = Fixture::new(CHK).await;
    let bench = scripted(&fx, vec![Instruction::Hold]);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &bench.checker).await;
    // No `await` between the two: both are ready when the run task is polled next.
    bench.checker.answer(CheckVerdict::Passed);
    fx.clock.set(limit_after(5));
    fx.launched("b").await;
    end_attempt(&fx, "b", 1, 5 + limit_secs() + 1, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        after_first_launches(&fx, &["a"])
            .first()
            .map(String::as_str),
        Some("a success")
    );
    let state = fx.stored_step("a").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.reason, None);
    assert_eq!(attempt.detail, None);
    assert_eq!(bench.checker.drops(), Vec::<Vec<String>>::new());
}

#[tokio::test(flavor = "local")]
async fn case_18_a_check_that_ran_out_of_time_is_retried_counted_from_the_end_of_the_attempt() {
    let fx = Fixture::new(CHKR).await;
    let bench = scripted(
        &fx,
        vec![Instruction::Hold, Instruction::Answer(CheckVerdict::Passed)],
    );

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &bench.checker).await;
    fx.clock.set(limit_after(5));
    fx.seen("a waiting_for_retry").await;
    pending(&fx, 1).await;
    let deadline = fx.clock.next_deadline();
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    // Counted from the end of the attempt, and not from the moment the check gave up.
    let waiting = write_named(&fx, "a waiting_for_retry");
    assert_eq!(waiting.retry_at, Some(at(35)));
    assert_eq!(deadline, Some(at(35)), "the deadline that the test read");
    let first = one_attempt(&waiting);
    assert_eq!(first.ended_at, Some(at(5)));
    assert_eq!(first.reason, Some(FailureReason::CheckFailed));
    assert_eq!(first.detail.as_deref(), Some(DETAIL_CHECK_TIMED_OUT));
    let last = fx.stored_step("a").await;
    let [_, second] = last.attempts.as_slice() else {
        panic!("the last state of a has not two attempts: {last:?}");
    };
    assert_eq!(second.started_at, at(35));
    assert_eq!(second.reason, None);
    assert_eq!(bench.checker.requests().len(), 2);
    assert_eq!(bench.checker.drops().len(), 1);
    assert_eq!(bench.clock.sleeps(), 3, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_19_one_check_at_a_time_in_a_run_and_the_limit_counts_from_the_call() {
    let fx = Fixture::new(CHK2).await;
    let bench = scripted(&fx, vec![Instruction::Hold, Instruction::Hold]);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &bench.checker).await;
    end_attempt(&fx, "b", 1, 6, exited(0));
    fx.settle().await;
    let first_requests = bench.checker.requests();
    let first_writes: Vec<String> = after_first_launches(&fx, &["a", "b"])
        .into_iter()
        .filter(|name| name.starts_with("a ") || name.starts_with("b "))
        .collect();

    fx.clock.set(at(12));
    bench.checker.answer(CheckVerdict::Passed);
    fx.seen("a success").await;
    held(&fx, &bench.checker).await;
    let deadline = fx.clock.next_deadline();
    let second_asked = bench.checker.asked();
    bench.checker.answer(CheckVerdict::Passed);
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(first_requests, vec![req(&fx, "a")]);
    assert_eq!(
        first_writes,
        Vec::<String>::new(),
        "the writes of a and of b after their launches while the check of a was held"
    );
    // Counted from the call, at T0 + 12 s, and not from the end of the attempt of b.
    assert_eq!(deadline, Some(limit_after(12)));
    let second_requests: Vec<_> = second_asked
        .iter()
        .map(|call| call.request.clone())
        .collect();
    assert_eq!(second_requests, vec![req(&fx, "a"), req(&fx, "b")]);
    assert!(
        second_asked[1].events.contains(&"a success".to_owned()),
        "the events at the second request: {:?}",
        second_asked[1].events
    );
    assert_eq!(
        after_first_launches(&fx, &["a", "b"]),
        names(&["a success", "b success", "run success"])
    );
    let b = fx.stored_step("b").await;
    assert_eq!(one_attempt(&b).ended_at, Some(at(6)));
    assert_eq!(bench.checker.drops(), Vec::<Vec<String>>::new());
    assert_eq!(bench.clock.sleeps(), 2, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_20_no_start_sequence_while_a_check_is_under_way() {
    let fx = Fixture::new(CHKPAR).await;
    let gate = fx.gate_by_hand();
    let checker = Scripted::new(&fx, vec![Instruction::Hold]);
    let engine = fx.gated(&gate).with_checker(Rc::clone(&checker));

    let run = started(&engine, start()).await;
    gate.grant("run");
    gate.grant("a");
    fx.launched("a").await;
    fx.seen("ask b").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &checker).await;
    let held_events = writes_and_launches_after(&fx, &["a"]);
    gate.grant("b");
    fx.settle().await;
    let granted_events = writes_and_launches_after(&fx, &["a"]);
    let dropped_while_held = fx.count("drop a");

    checker.answer(CheckVerdict::Passed);
    fx.launched("b").await;
    end_attempt(&fx, "b", 1, 6, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        held_events,
        Vec::<String>::new(),
        "the writes and launches after the second `a running` while the check was held"
    );
    assert_eq!(
        granted_events,
        Vec::<String>::new(),
        "the writes and launches after the second `a running`, after the grant of b"
    );
    assert_eq!(dropped_while_held, 0, "`drop a` while the check was held");
    assert_eq!(
        writes_and_launches_after(&fx, &["a"]),
        names(&[
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    assert!(
        fx.index("drop a") > fx.index("a success"),
        "{:?}",
        fx.names()
    );
}

#[tokio::test(flavor = "local")]
async fn case_21_the_permit_is_held_and_the_run_is_not_finished_through_the_check() {
    let fx = Fixture::new(CHKONE).await;
    let gate = fx.gate_at_once();
    let checker = Scripted::new(&fx, vec![Instruction::Hold]);
    let engine = fx.gated(&gate).with_checker(Rc::clone(&checker));

    let run = started(&engine, start()).await;
    let end = ending(run);
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &checker).await;
    fx.settle().await;
    let held_names = fx.names();
    let held_run = fx.stored_run(&rid_ref()).await;
    let held_active = fx.active().await;
    let finished_while_held = end.is_finished();

    fx.clock.set(limit_after(5));
    let answer = joined(end).await;

    assert!(!held_names.contains(&"drop a".to_owned()), "{held_names:?}");
    assert!(
        !held_names.contains(&"drop run".to_owned()),
        "{held_names:?}"
    );
    assert_eq!(held_run.status, RunStatus::Running);
    assert!(held_active.contains(&rid_ref()), "{held_active:?}");
    assert!(
        !finished_while_held,
        "end() answered while the check of a was held"
    );

    assert_status(answer, RunStatus::Failed);
    let failed = write_named(&fx, "a failed");
    assert_eq!(
        one_attempt(&failed).detail.as_deref(),
        Some(DETAIL_CHECK_TIMED_OUT)
    );
    let drops = checker.drops();
    assert_eq!(drops.len(), 1, "the drops: {drops:?}");
    assert!(
        !drops[0].contains(&"a failed".to_owned()),
        "the events at the drop: {:?}",
        drops[0]
    );
    fx.seen("drop a").await;
    assert!(
        fx.index("drop a") > fx.index("a failed"),
        "{:?}",
        fx.names()
    );
    fx.settle().await;
    let last_write = fx
        .events()
        .iter()
        .filter(|event| event.is_write())
        .map(Event::name)
        .next_back();
    assert_eq!(last_write.as_deref(), Some("run failed"));
}

#[tokio::test(flavor = "local")]
async fn case_22_another_run_is_not_held() {
    let fx = Fixture::new(CHKONE).await;
    let bench = scripted(&fx, vec![Instruction::Hold]);

    let first = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(0));
    held(&fx, &bench.checker).await;

    let second = started(&bench.engine, start_with(8)).await;
    let second_id = second.run_ref().run_id;
    // The second launch of a step `a`, with its process written, is that of the second run.
    fx.seen_times("a running", 4).await;
    let result = StepResult {
        run_id: second_id.clone(),
        ..result_of("a", 1, 5, exited(1))
    };
    fx.end_of(&second_id, "a", &result);
    let second_answer = ended(second).await;
    let requests_then = bench.checker.requests();
    let first_a_then = fx.stored_step("a").await;

    bench.checker.answer(CheckVerdict::Passed);
    let first_answer = ended(first).await;

    assert_status(second_answer, RunStatus::Failed);
    assert_eq!(requests_then.len(), 1, "{requests_then:?}");
    assert_eq!(first_a_then.status, StepStatus::Running);
    assert_status(first_answer, RunStatus::Success);
    assert_eq!(bench.checker.requests().len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_23_nothing_for_a_step_without_a_check() {
    let fx = Fixture::new(ONE).await;
    let bench = scripted(&fx, Vec::new());

    // The action of 200 case 14.
    let run = started(&bench.engine, start()).await;
    fx.seen("start a").await;
    fx.end("a", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(fx.names(), names(&ONE_RUN));
    assert_eq!(bench.checker.requests(), Vec::new());
    assert_eq!(bench.clock.sleeps(), 0, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_24_the_line_of_a_check_that_could_not_be_made() {
    let p = DETAIL_CHECK_NOT_MADE;
    assert_eq!(p, "the result check could not be made: ");
    assert_eq!(p.chars().count(), 36);
    // The error of the checker; the `detail`; the number of its characters where the row
    // names one.
    let rows = vec![
        (
            Instruction::refuse(&"a".repeat(988)),
            format!("{p}{}", "a".repeat(988)),
            Some(1_024),
        ),
        (
            Instruction::refuse(&"a".repeat(989)),
            format!("{p}{}...", "a".repeat(988)),
            Some(1_027),
        ),
        (
            Instruction::refuse(&"ü".repeat(2_000)),
            format!("{p}{}...", "ü".repeat(988)),
            Some(1_027),
        ),
        (
            Instruction::refuse("a\u{1b}b\nc"),
            format!("{p}a\u{fffd}b\u{fffd}c"),
            None,
        ),
        (
            Instruction::refuse_because("cannot start the check process", "no such program"),
            format!("{p}cannot start the check process: no such program"),
            None,
        ),
    ];

    for (row, (instruction, detail, characters)) in rows.into_iter().enumerate() {
        if let Some(characters) = characters {
            assert_eq!(
                detail.chars().count(),
                characters,
                "row {row}: the length of the text that the row expects"
            );
        }
        let fx = Fixture::new(CHK).await;
        let bench = scripted(&fx, vec![instruction]);

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        end_attempt(&fx, "a", 1, 5, exited(0));
        assert_status(ended(run).await, RunStatus::Failed);

        let state = fx.stored_step("a").await;
        let attempt = one_attempt(&state);
        assert_eq!(
            attempt.reason,
            Some(FailureReason::CheckFailed),
            "row {row}"
        );
        assert_eq!(
            attempt.detail.as_deref(),
            Some(detail.as_str()),
            "row {row}"
        );
    }
}

/// The start and the action of case 25: the one instruction answers `verdict`; `a` ends with
/// code 0 at T0 + 5 s; the entry `entry` is launched and ends with code 0 at T0 + 6 s.
/// Returns the events after the second `a running`, the requests and the sleeps counted.
async fn closed_by(
    fx: &Fixture,
    verdict: CheckVerdict,
    entry: &str,
    expected: RunStatus,
) -> (Vec<String>, Vec<pero_engine::CheckRequest>, usize) {
    let bench = scripted(fx, vec![Instruction::Answer(verdict)]);

    let run = started(&bench.engine, start()).await;
    fx.launched("a").await;
    end_attempt(fx, "a", 1, 5, exited(0));
    fx.launched(entry).await;
    end_entry(fx, entry, 6);
    assert_status(ended(run).await, expected);

    (
        after_first_launches(fx, &["a"]),
        bench.checker.requests(),
        bench.clock.sleeps(),
    )
}

#[tokio::test(flavor = "local")]
async fn case_25_a_failed_check_fails_the_run_for_its_hooks_and_an_entry_is_never_checked() {
    let fx = Fixture::new(CHKHOOK).await;

    let (events, requests, sleeps) =
        closed_by(&fx, failed_verdict(), "on_failure.0", RunStatus::Failed).await;

    let mut expected = names(&["a failed"]);
    expected.extend(quartet("on_failure.0"));
    expected.extend(names(&["on_failure.0 success", "run failed"]));
    assert_eq!(events, expected);
    let launches = launches_of(&fx, "on_failure.0");
    let [launch] = launches.as_slice() else {
        panic!("not one launch of on_failure.0: {:?}", fx.names());
    };
    assert_eq!(
        launch.env.get("PERO_RUN_STATUS").map(String::as_str),
        Some("failed")
    );
    assert_eq!(
        launch.env.get("PERO_FAILED_STEP").map(String::as_str),
        Some("a")
    );
    let (run, other) = (rid_ref(), key_of("on_success.0"));
    let read = fx.store.step_state(&run, &other);
    match within("a step state of the store", read).await {
        Ok(None) => {}
        other => panic!("the store has a state of on_success.0: {other:?}"),
    }
    // The one request names the output folder of the step, and no entry.
    let [request] = requests.as_slice() else {
        panic!("not one request: {requests:?}");
    };
    assert_eq!(request.output_dir, out(&fx, "a"));
    assert_eq!(sleeps, 1, "the sleeps counted");
}

#[tokio::test(flavor = "local")]
async fn case_25_a_passed_check_and_the_hook_of_a_success() {
    let fx = Fixture::new(CHKHOOK).await;

    let (events, requests, sleeps) = closed_by(
        &fx,
        CheckVerdict::Passed,
        "on_success.0",
        RunStatus::Success,
    )
    .await;

    let mut expected = names(&["a success"]);
    expected.extend(quartet("on_success.0"));
    expected.extend(names(&["on_success.0 success", "run success"]));
    assert_eq!(events, expected);
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(sleeps, 1, "the sleeps counted");
}

/// TC11: a plain test with a runtime of its own, which it drops while the fixture with its
/// engine, its scripted checker and its clock is still alive.
#[test]
fn case_67_a_run_task_that_is_dropped_drops_its_check() {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build_local(Default::default())
    {
        Ok(runtime) => runtime,
        Err(error) => panic!("cannot build the runtime of the test: {error}"),
    };

    let (fx, bench, run, before) = runtime.block_on(async {
        let fx = Fixture::new(CHKONE).await;
        let bench = scripted(&fx, vec![Instruction::Hold]);

        let run = started(&bench.engine, start()).await;
        fx.launched("a").await;
        end_attempt(&fx, "a", 1, 5, exited(0));
        held(&fx, &bench.checker).await;
        fx.settle().await;
        let before = (
            bench.checker.requests(),
            bench.checker.drops(),
            fx.clock.pending_sleeps(),
            fx.names(),
        );
        (fx, bench, run, before)
    });
    let (requests_before, drops_before, pending_before, names_before) = before;

    // The engine, the checker, the clock and the handle of the run task outlive the runtime.
    drop(runtime);

    assert_eq!(requests_before, vec![req(&fx, "a")]);
    assert_eq!(drops_before, Vec::<Vec<String>>::new());
    assert_eq!(pending_before, 1);

    let ends_with_the_second_running = |events: &[String]| {
        events.last().map(String::as_str) == Some("a running")
            && events.iter().filter(|name| *name == "a running").count() == 2
    };
    let drops = bench.checker.drops();
    assert_eq!(drops.len(), 1, "the drops: {drops:?}");
    assert!(
        ends_with_the_second_running(&drops[0]),
        "the events at the drop: {:?}",
        drops[0]
    );
    // No write of `a` and no write of the run followed.
    assert_eq!(fx.names(), names_before);
    assert!(
        ends_with_the_second_running(&names_before),
        "{names_before:?}"
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);

    drop(run);
    drop(bench);
}
