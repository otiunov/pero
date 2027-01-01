//! The end of a command: the cases 9 to 13 (specification, 5.3, 5.7, 5.8).

use pero_contracts::RunId;
use pero_contracts::state::{
    Attempt, Exit, FailureReason, LogStopCause, StepKey, StepResult, StopCause,
};
use pero_engine::{DETAIL_BAD_RESULT, DETAIL_NO_RESULT, NoticeCommand, StepLaunch};

use crate::kit::{
    Bench, K0, K1, S_ONE, S_PAIR, START_K0, START_K1, call, commands_of, detail_of, id, key, note,
    opened, report, start_failed,
};
use crate::support::{at, exited, names, process};

/// The attempt of `K0` that started at T0, has the process of the stand-in and ended at
/// T0 + `secs` s, with nothing else.
fn ended(secs: u64) -> Attempt {
    Attempt {
        ended_at: Some(at(secs)),
        process: Some(process()),
        ..opened(0)
    }
}

/// The lost attempt of the cases 10 to 12: started at T0, found lost at T0 + 5 s, with the
/// process, this detail, no exit code and no signal.
fn lost(detail: &str) -> Attempt {
    Attempt {
        reason: Some(FailureReason::Lost),
        detail: Some(detail.to_owned()),
        ..ended(5)
    }
}

/// One row of case 9: on `S_ONE`, `K0` ends at T0 + 5 s with a result that has this exit,
/// this `stop` and this `log_stop`. The one command of the report has this attempt and this
/// answer of `succeeded()`.
async fn the_result_decides(
    exit: Exit,
    stop: Option<StopCause>,
    log_stop: Option<LogStopCause>,
    expected: Attempt,
    succeeded: bool,
) {
    let bench = Bench::with_space_file(S_ONE);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    let launch = bench.launch(K0);
    let result = StepResult {
        stop,
        log_stop,
        ..bench.result(&launch, at(5), exit)
    };
    bench.ends_with_of(&launch, 5, &result);
    let report = report(task).await;

    assert_eq!(report.commands, vec![NoticeCommand::new(key(0), expected)]);
    assert_eq!(report.commands[0].succeeded(), succeeded);
}

#[tokio::test(flavor = "local")]
async fn case_09_row_a_exited_0() {
    let expected = Attempt {
        exit_code: Some(0),
        ..ended(5)
    };
    the_result_decides(exited(0), None, None, expected, true).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_b_exited_3() {
    let expected = Attempt {
        exit_code: Some(3),
        reason: Some(FailureReason::ExitCode),
        ..ended(5)
    };
    the_result_decides(exited(3), None, None, expected, false).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_c_signaled_15() {
    let expected = Attempt {
        signal: Some(15),
        reason: Some(FailureReason::Signal),
        ..ended(5)
    };
    the_result_decides(Exit::Signaled { signal: 15 }, None, None, expected, false).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_d_not_started() {
    let error = "cannot run sh: no such file";
    let expected = Attempt {
        reason: Some(FailureReason::StartFailed),
        detail: Some(error.to_owned()),
        ..ended(5)
    };
    let exit = Exit::NotStarted {
        error: error.to_owned(),
    };
    the_result_decides(exit, None, None, expected, false).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_e_stopped_at_the_timeout() {
    let expected = Attempt {
        signal: Some(15),
        reason: Some(FailureReason::Timeout),
        ..ended(5)
    };
    let exit = Exit::Signaled { signal: 15 };
    the_result_decides(exit, Some(StopCause::Timeout), None, expected, false).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_f_stopped_on_request() {
    let expected = Attempt {
        signal: Some(9),
        reason: Some(FailureReason::Stopped),
        ..ended(5)
    };
    let exit = Exit::Signaled { signal: 9 };
    the_result_decides(exit, Some(StopCause::Requested), None, expected, false).await;
}

#[tokio::test(flavor = "local")]
async fn case_09_row_g_the_log_stop_of_the_result() {
    let expected = Attempt {
        exit_code: Some(0),
        log_stop: Some(LogStopCause::WriteFailed),
        ..ended(5)
    };
    let log_stop = Some(LogStopCause::WriteFailed);
    the_result_decides(exited(0), None, log_stop, expected, true).await;
}

#[tokio::test(flavor = "local")]
async fn case_10_a_command_that_left_no_result_is_lost_and_the_list_goes_on() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.wait_ends(K0, 5);
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(commands[0].attempt, lost(DETAIL_NO_RESULT));
    assert!(commands[1].succeeded(), "{:?}", commands[1]);
    assert_eq!(bench.fx.launched_steps(), [K0, K1]);
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}

#[tokio::test(flavor = "local")]
async fn case_11_form_1_a_wait_that_fails_without_a_result() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    bench.wait_fails(K0, 5);
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    assert_eq!(commands[0].attempt, lost(DETAIL_NO_RESULT));
    assert_eq!(bench.launch(K1).run_id, id(5, 1));
    assert!(commands[1].succeeded(), "{:?}", commands[1]);
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}

#[tokio::test(flavor = "local")]
async fn case_11_form_2_a_wait_that_fails_with_a_result_the_result_decides() {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    let launch = bench.launch(K0);
    bench.put(&launch, &bench.result(&launch, at(4), exited(0)));
    bench.wait_fails(K0, 5);
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    let attempt = &commands[0].attempt;
    assert_eq!(attempt.exit_code, Some(0), "{attempt:?}");
    assert_eq!(attempt.ended_at, Some(at(4)), "{attempt:?}");
    assert_eq!(attempt.reason, None, "{attempt:?}");
}

/// What a row of case 12 puts at the result file of `K0`.
enum Put {
    /// These bytes.
    Bytes(&'static [u8]),
    /// A valid result with `ended_at` T0 + 4 s and `exited` 0 that names this id, this key
    /// and this attempt. `None` for the id is the id of the launch.
    Result {
        run_id: Option<RunId>,
        step: StepKey,
        attempt: u32,
    },
}

/// One row of case 12: on `S_PAIR`, the test puts what the row says at the result file of
/// `K0`, sets the clock to T0 + 5 s and ends the wait of `K0` with `Ok`; `K1` ends with code
/// 0 at T0 + 6 s. Returns the detail of the lost attempt of `K0` and its launch, after it has
/// compared everything else that the case expects.
async fn a_result_that_cannot_be_used(put: Put) -> (String, StepLaunch) {
    let bench = Bench::with_space_file(S_PAIR);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K0).await;
    let launch = bench.launch(K0);
    match put {
        Put::Bytes(bytes) => bench.put_bytes(&launch, bytes),
        Put::Result {
            run_id,
            step,
            attempt,
        } => {
            let result = StepResult {
                run_id: run_id.unwrap_or_else(|| launch.run_id.clone()),
                step,
                attempt,
                ..bench.result(&launch, at(4), exited(0))
            };
            bench.put(&launch, &result);
        }
    }
    bench.wait_ends(K0, 5);
    bench.fx.seen(START_K1).await;
    bench.ends(K1, 6, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    let attempt = &commands[0].attempt;
    let detail = detail_of(attempt).to_owned();
    // Lost at the moment it was found, not at the end that the refused result names.
    assert_eq!(*attempt, lost(&detail));
    assert!(commands[1].succeeded(), "{:?}", commands[1]);
    assert_eq!(bench.fx.launched_steps(), [K0, K1]);
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
    (detail, launch)
}

#[tokio::test(flavor = "local")]
async fn case_12_row_a_bytes_that_are_no_result() {
    let (detail, launch) = a_result_that_cannot_be_used(Put::Bytes(b"{not json")).await;

    assert!(detail.starts_with(DETAIL_BAD_RESULT), "{detail:?}");
    assert!(detail.contains(&launch.result_file), "{detail:?}");
}

#[tokio::test(flavor = "local")]
async fn case_12_row_b_a_result_of_another_id() {
    let put = Put::Result {
        run_id: Some(id(0, 40)),
        step: key(0),
        attempt: 1,
    };

    let (detail, _launch) = a_result_that_cannot_be_used(put).await;

    assert!(detail.starts_with(DETAIL_BAD_RESULT), "{detail:?}");
}

#[tokio::test(flavor = "local")]
async fn case_12_row_c_a_result_of_another_key() {
    let put = Put::Result {
        run_id: None,
        step: key(1),
        attempt: 1,
    };

    let (detail, _launch) = a_result_that_cannot_be_used(put).await;

    assert_eq!(
        detail,
        "the step result cannot be used: the result is of the command notify_failed.1, attempt 1"
    );
}

#[tokio::test(flavor = "local")]
async fn case_12_row_d_a_result_of_another_attempt() {
    let put = Put::Result {
        run_id: None,
        step: key(0),
        attempt: 2,
    };

    let (detail, _launch) = a_result_that_cannot_be_used(put).await;

    assert_eq!(
        detail,
        "the step result cannot be used: the result is of the command notify_failed.0, attempt 2"
    );
}

#[tokio::test(flavor = "local")]
async fn case_13_a_launch_that_is_refused() {
    let bench = Bench::with_space_file(S_PAIR);
    bench.fx.launcher.refuse(K0);
    let engine = bench.engine();

    let task = call(&engine, note());
    bench.fx.seen(START_K1).await;
    assert!(
        !bench.place_exists(&id(0, 0)),
        "the place of K0 is still there when K1 is launched"
    );
    bench.ends(K1, 5, exited(0));
    let report = report(task).await;

    let commands = commands_of(&report, &[key(0), key(1)]);
    let attempt = &commands[0].attempt;
    let detail = detail_of(attempt);
    assert!(
        detail.starts_with("cannot start the wrapper: "),
        "{detail:?}"
    );
    assert!(detail.ends_with("no such program"), "{detail:?}");
    // Started and ended at T0, with the reason `start_failed` and no process.
    assert_eq!(*attempt, start_failed(0, detail));
    assert_eq!(bench.fx.names(), names(&[START_K0, START_K1]));
    assert_eq!(bench.launch(K1).run_id, id(0, 1));
    assert_eq!(
        bench.held(),
        Vec::<String>::new(),
        "COMMANDS after the answer"
    );
}
