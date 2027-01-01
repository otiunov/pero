//! What the frozen support file of task 200 lacks for the cases of this task (specification,
//! TH3 and TH4): the workflow texts, the end of an attempt after the first one, the waits of
//! a test for a pending sleep and for a later launch, and the documents that the cases
//! expect. Everything here is built from the public items of that file.

use std::fs;
use std::path::Path;

use pero_acceptance::within;
use pero_contracts::Timestamp;
use pero_contracts::state::{
    Attempt, Exit, FailureReason, StateFile, StepResult, StepState, StepStatus,
};
use pero_engine::StepLaunch;
use pero_state::{AttemptFiles, RunStore};

use crate::support::{Event, Fixture, at, attempt, key, process, result, rid, rid_ref, step_state};

// ------------------------------------------------------------------ the workflow texts

/// `RETRY2` of the test cases: a second attempt with no delay.
pub const RETRY2: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `RETRY3` of the test cases: three attempts, 30 s, the multiplier 2.
pub const RETRY3: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 3, delay: 30s, backoff: 2}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `WAIT2` of the test cases: a second attempt after 30 s, and a step that needs `a`.
pub const WAIT2: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `SIDE` of the test cases: the `a` of `WAIT2`, and a step that needs nothing.
pub const SIDE: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b}\n";

/// `THREE` of the test cases: the `a` of `WAIT2`, and two steps that need nothing.
pub const THREE: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n";

/// `BOTH` of the test cases: two steps, each with a second attempt after 30 s.
pub const BOTH: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b, retries: {attempts: 2, delay: 30s}}\n";

/// `WDR` of the test cases: the working directory `jobs`.
pub const WDR: &str =
    "steps:\n  - {id: a, run: echo a, workdir: jobs, retries: {attempts: 2, delay: 30s}}\n";

/// `SECR` of the test cases: the secret `TOKEN`.
pub const SECR: &str =
    "steps:\n  - {id: a, run: echo a, secrets: [TOKEN], retries: {attempts: 2, delay: 30s}}\n";

/// `POOLR` of the test cases: the pool `db`.
pub const POOLR: &str =
    "steps:\n  - {id: a, run: echo a, pool: db, retries: {attempts: 2, delay: 30s}}\n";

/// `FAR` of the test cases: the largest delay that the format reads in days.
pub const FAR: &str =
    "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 213503982334601d}}\n";

// ------------------------------------------------------------------ the end of an attempt

/// `ATT(x, n)` of the test cases.
pub fn att(fx: &Fixture, x: &str, n: u32) -> AttemptFiles {
    fx.store.attempt_files(&rid_ref(), &key(x), n)
}

/// The launches of the step `x` of the run `RID`, in their order.
pub fn launches_of(fx: &Fixture, x: &str) -> Vec<StepLaunch> {
    fx.launches()
        .into_iter()
        .filter(|launch| launch.run_id == rid() && launch.step == key(x))
        .collect()
}

/// The result of the attempt `n` of the step `x`: as `result` of the support file, with
/// this number. The engine does not read `started_at` of a result, so T0 serves for every
/// attempt (TH4).
pub fn result_of(x: &str, n: u32, secs: u64, exit: Exit) -> StepResult {
    StepResult {
        attempt: n,
        ..result(x, secs, exit)
    }
}

/// Writes `result` to `ATT(x, n).result_file`, as the wrapper would: the whole file, with
/// one rename. Ends nothing and moves no clock.
///
/// The attempt `n` must be the one that the launcher started last for `x`, and the launcher
/// must have been given that path for it: a wrapper writes where its launch says, and the
/// engine reads where the store says (WT5).
pub fn write_result_of(fx: &Fixture, x: &str, n: u32, result: &StepResult) {
    let Some(launch) = launches_of(fx, x).pop() else {
        panic!("the launcher was not called for the step {x}");
    };
    assert_eq!(
        launch.attempt, n,
        "the number of the attempt of {x} that the launcher started last"
    );
    let result_file = att(fx, x, n).result_file;
    assert_eq!(
        launch.result_file, result_file,
        "the result file that the launcher got for the attempt {n} of {x}"
    );

    let bytes = match result.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("the result of the step {x} cannot be written: {error}"),
    };
    let path = Path::new(&result_file);
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    let temporary = format!("{result_file}.stand-in");
    if let Err(error) = fs::write(&temporary, &bytes) {
        panic!("cannot write the file {temporary}: {error}");
    }
    if let Err(error) = fs::rename(&temporary, path) {
        panic!("cannot move the result to {result_file}: {error}");
    }
}

/// "Attempt `n` of `x` ends with this result at T0 + `secs` s": writes the result, sets the
/// clock and ends the wait of `x` (TH4).
pub fn end_attempt_with(fx: &Fixture, x: &str, n: u32, secs: u64, result: &StepResult) {
    write_result_of(fx, x, n, result);
    fx.end_without(x, secs);
}

/// "Attempt `n` of `x` ends with E at T0 + `secs` s", with no `stop` and no `log_stop`.
pub fn end_attempt(fx: &Fixture, x: &str, n: u32, secs: u64, exit: Exit) {
    end_attempt_with(fx, x, n, secs, &result_of(x, n, secs, exit));
}

// ------------------------------------------------------------------ what a test awaits

/// Waits until the clock of the engine holds `count` pending sleeps (TH5).
pub async fn pending(fx: &Fixture, count: usize) {
    within(
        &format!("{count} pending sleep(s) of the clock"),
        fx.clock.wait_for_pending(count),
    )
    .await;
}

/// Waits until the attempt `n` of the step `x` is launched and the state with its process
/// is written, for a step whose earlier attempts all came to a launch: every such attempt
/// brings two writes `x running`.
pub async fn launched_again(fx: &Fixture, x: &str, n: usize) {
    fx.seen_times(&format!("{x} running"), 2 * n).await;
}

// ------------------------------------------------------------------ the list of events

/// The names of the events after the first launch of each of these steps: after the last of
/// their second writes `x running`.
pub fn after_first_launches(fx: &Fixture, steps: &[&str]) -> Vec<String> {
    let all = fx.names();
    let mut last = 0;
    for x in steps {
        let name = format!("{x} running");
        let second = all
            .iter()
            .enumerate()
            .filter(|(_, event)| **event == name)
            .map(|(index, _)| index)
            .nth(1);
        let Some(second) = second else {
            panic!("the step {x} was not launched: {all:?}");
        };
        last = last.max(second);
    }
    all[last + 1..].to_vec()
}

/// The documents of the writes of this name, in their order: `a waiting_for_retry`.
pub fn writes_named(fx: &Fixture, name: &str) -> Vec<StepState> {
    fx.events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Step { state, .. } if format!("{} {}", state.step, state.status) == name => {
                Some(*state)
            }
            _ => None,
        })
        .collect()
}

/// The one document of the one write of this name.
pub fn write_named(fx: &Fixture, name: &str) -> StepState {
    let mut writes = writes_named(fx, name);
    let Some(write) = writes.pop() else {
        panic!("no write {name:?} in {:?}", fx.names());
    };
    assert!(
        writes.is_empty(),
        "more than one write {name:?} in {:?}",
        fx.names()
    );
    write
}

/// What the store held for the step `x` at every call of the launcher for it, and whether
/// its output folder was a folder then, in the order of the calls.
pub fn at_launches(fx: &Fixture, x: &str) -> Vec<(Option<StepState>, bool)> {
    fx.events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Start {
                launch,
                held,
                output_dir,
            } if launch.run_id == rid() && launch.step == key(x) => {
                Some((held.map(|state| *state), output_dir))
            }
            _ => None,
        })
        .collect()
}

// ------------------------------------------------------------------ expected documents

/// The open attempt number `n` that started at T0 + `started` s and has nothing else.
pub fn open_attempt(n: u32, started: u64) -> Attempt {
    Attempt {
        number: n,
        started_at: at(started),
        ..attempt()
    }
}

/// The attempt number `n` that started at T0 + `started` s, has the process of the stand-in
/// and ended at T0 + `ended` s, with no exit code and no reason.
pub fn closed(n: u32, started: u64, ended: u64) -> Attempt {
    Attempt {
        ended_at: Some(at(ended)),
        process: Some(process()),
        ..open_attempt(n, started)
    }
}

/// The attempt of `closed` whose command exited with this code, which is not 0.
pub fn failed_with(n: u32, started: u64, ended: u64, code: i32) -> Attempt {
    Attempt {
        exit_code: Some(code),
        reason: Some(FailureReason::ExitCode),
        ..closed(n, started, ended)
    }
}

/// The attempt of `closed` whose command exited with 0.
pub fn succeeded(n: u32, started: u64, ended: u64) -> Attempt {
    Attempt {
        exit_code: Some(0),
        ..closed(n, started, ended)
    }
}

/// The attempt number `n` of a start failure before a launch: it ended when it started, at
/// T0 + `secs` s, and has no process.
pub fn start_failure(n: u32, secs: u64, detail: &str) -> Attempt {
    Attempt {
        ended_at: Some(at(secs)),
        reason: Some(FailureReason::StartFailed),
        detail: Some(detail.to_owned()),
        ..open_attempt(n, secs)
    }
}

/// The state of the step `x` with this status, this `retry_at`, the invocation of the step
/// in the fixture and these attempts.
pub fn state_of(
    fx: &Fixture,
    x: &str,
    status: StepStatus,
    retry_at: Option<Timestamp>,
    attempts: Vec<Attempt>,
) -> StepState {
    StepState {
        retry_at,
        invocation: Some(fx.echo(x)),
        attempts,
        ..step_state(x, status)
    }
}

/// The state of the step `x` that waits for its retry until T0 + `retry` s.
pub fn waits(fx: &Fixture, x: &str, retry: u64, attempts: Vec<Attempt>) -> StepState {
    state_of(
        fx,
        x,
        StepStatus::WaitingForRetry,
        Some(at(retry)),
        attempts,
    )
}
