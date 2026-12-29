//! The wait and the stop sequence, scripted: cases 30 to 48 and 25.
//!
//! The sequence runs against a scripted shell, a recorder in the place of the system and a
//! `ManualClock`: no process is started and nothing is sent. The scripted id is P.

use std::cell::{Cell, RefCell};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_contracts::state::{Exit, StateFile, StepResult, StopCause};
use pero_contracts::{Clock, Duration, ManualClock};
use pero_platform::{Pid, ProcessError, Signal};
use tokio::task::JoinHandle;

use crate::command::supervise;
use crate::sequence::Events;
use crate::shell::{LookError, NotSent, Shell, SignalGate, To};
use crate::{StepStart, WrapperError};

use super::support::{
    Answer, KILL_GROUP, KILL_PROCESS, Notify, P, Recorder, TERMINATE_GROUP, after, key,
    manual_clock, run_id, secs, settle, t0,
};

pub(super) fn exited(code: i32) -> ExitStatus {
    ExitStatus::from_raw(code << 8)
}

fn signaled(signal: i32) -> ExitStatus {
    ExitStatus::from_raw(signal)
}

/// What ends the scripted shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EndsOn {
    /// Only the test.
    Nothing,
    /// The termination signal for its group: it dies of the signal 15.
    Terminate,
    /// The kill of its process: it dies of the signal 9.
    KillProcess,
}

#[derive(Debug)]
pub(super) struct State {
    ended: Option<ExitStatus>,
    ends_on: EndsOn,
    /// The look at the shell returns an error.
    look_fails: bool,
    /// How often the shell was asked whether it has ended, without collecting.
    looks: usize,
    /// How often the collection still says "not ended" after the shell has ended.
    not_ready: usize,
    /// The collection returns an error.
    collect_fails: bool,
    /// The collection has returned a status or an error: the id of the shell is free.
    collected: bool,
    /// What the sequence asked to send after the collection. The gate of the product
    /// refuses each of them, so the recorder never shows them.
    asked_after_collection: Vec<(To, Signal)>,
}

/// The shell of the script: it ends when the script says so and notifies of its end as the
/// system does. Its signals go through the gate of the product, over the scripted id, to
/// the recorder.
pub(super) struct ScriptedShell {
    state: Rc<RefCell<State>>,
    gate: SignalGate,
    child: Notify,
}

impl Shell for ScriptedShell {
    fn has_ended(&mut self) -> Result<bool, LookError> {
        let mut state = self.state.borrow_mut();
        state.looks += 1;
        if state.look_fails {
            Err(LookError::System(ProcessError::NotPermitted {
                pid: Pid::new(P).unwrap(),
            }))
        } else {
            Ok(state.ended.is_some())
        }
    }

    fn try_collect(&mut self) -> std::io::Result<Option<ExitStatus>> {
        let mut state = self.state.borrow_mut();
        if state.collect_fails {
            state.collected = true;
            self.gate.mark_collected();
            return Err(std::io::Error::other("scripted"));
        }
        match state.ended {
            Some(_) if state.not_ready > 0 => {
                state.not_ready -= 1;
                Ok(None)
            }
            Some(status) => {
                state.collected = true;
                self.gate.mark_collected();
                Ok(Some(status))
            }
            None => Ok(None),
        }
    }

    fn signal(&mut self, to: To, signal: Signal) -> Result<(), NotSent> {
        let sent = self.gate.send(to, signal);
        let mut state = self.state.borrow_mut();
        if state.collected {
            state.asked_after_collection.push((to, signal));
        }
        let status = match (state.ends_on, to, signal) {
            (EndsOn::Terminate, To::Group, Signal::Terminate) => Some(signaled(15)),
            (EndsOn::KillProcess, To::Process, Signal::Kill) => Some(signaled(9)),
            _ => None,
        };
        if let (None, Some(status)) = (state.ended, status) {
            state.ended = Some(status);
            self.child.fire();
        }
        sent
    }
}

/// The script of one case.
pub(super) struct Script {
    pub(super) timeout: Option<Duration>,
    pub(super) grace: Duration,
    pub(super) ended: Option<ExitStatus>,
    pub(super) ends_on: EndsOn,
    pub(super) look_fails: bool,
    pub(super) not_ready: usize,
    pub(super) collect_fails: bool,
    /// The id that the start of the shell gave.
    pub(super) raw: Option<u32>,
    pub(super) recorder: Recorder,
}

/// What a script is made of, before anything runs: the tests of the capture (task
/// 121-wrapper-logs) run the wait over these parts next to a capture.
pub(super) struct Parts {
    pub(super) state: Rc<RefCell<State>>,
    pub(super) shell: ScriptedShell,
    pub(super) events: Events,
    pub(super) step: StepStart,
    pub(super) child: Notify,
    pub(super) terminate: Notify,
    pub(super) recorder: Recorder,
}

impl Parts {
    /// Whether the sequence asked for a signal after the collection (S8, K4).
    pub(super) fn asked_after_collection(&self) -> bool {
        !self.state.borrow().asked_after_collection.is_empty()
    }
}

impl Script {
    pub(super) fn new() -> Script {
        Script {
            timeout: None,
            grace: secs(60),
            ended: None,
            ends_on: EndsOn::Nothing,
            look_fails: false,
            not_ready: 0,
            collect_fails: false,
            raw: Some(P),
            recorder: Recorder::new(),
        }
    }

    /// Timeout `1m` and grace `10s`, as the examples of the specification have them.
    pub(super) fn with_limits() -> Script {
        Script {
            timeout: Some(secs(60)),
            grace: secs(10),
            ..Script::new()
        }
    }

    /// The scripted shell, its listeners and its step.
    pub(super) fn parts(self) -> Parts {
        let state = Rc::new(RefCell::new(State {
            ended: self.ended,
            ends_on: self.ends_on,
            look_fails: self.look_fails,
            looks: 0,
            not_ready: self.not_ready,
            collect_fails: self.collect_fails,
            collected: false,
            asked_after_collection: Vec::new(),
        }));
        let child = Notify::default();
        let terminate = Notify::default();
        let shell = ScriptedShell {
            state: Rc::clone(&state),
            gate: SignalGate::new(self.raw, self.recorder.sender()),
            child: child.clone(),
        };
        let events = Events {
            terminate: Box::new(terminate.clone()),
            child: Box::new(child.clone()),
        };
        let mut step = StepStart::new(run_id(), key(), 1, "scripted", "/scripted", "/scripted")
            .grace(self.grace);
        if let Some(timeout) = self.timeout {
            step = step.timeout(timeout);
        }
        Parts {
            state,
            shell,
            events,
            step,
            child,
            terminate,
            recorder: self.recorder,
        }
    }

    /// Starts the wrapper's wait over the scripted shell as a task of this thread. The task
    /// does not run before the test awaits something, so what the test does first is found
    /// at the first look.
    fn start(self, clock: &ManualClock) -> Scene {
        let Parts {
            state,
            mut shell,
            mut events,
            step,
            child,
            terminate,
            recorder,
        } = self.parts();
        let task_clock = clock.clone();
        let started_at = clock.now();
        let entered = Rc::new(Cell::new(false));
        let task_entered = Rc::clone(&entered);
        let task = tokio::task::spawn_local(async move {
            task_entered.set(true);
            supervise(
                &step.document,
                started_at,
                &mut shell,
                &task_clock,
                &mut events,
            )
            .await
        });
        Scene {
            state,
            child,
            terminate,
            recorder,
            entered,
            task,
        }
    }
}

/// A running script.
struct Scene {
    state: Rc<RefCell<State>>,
    child: Notify,
    terminate: Notify,
    recorder: Recorder,
    /// Whether the code of the wrapper has begun to run.
    entered: Rc<Cell<bool>>,
    task: JoinHandle<Result<StepResult, WrapperError>>,
}

impl Scene {
    /// The shell ends by itself, and the system notifies of it.
    fn end(&self, status: ExitStatus) {
        self.state.borrow_mut().ended = Some(status);
        self.child.fire();
    }

    /// A stop request arrives.
    fn request_stop(&self) {
        self.terminate.fire();
    }

    /// A stop request arrives as the system delivers it: the process has received the
    /// signal, and the listener shows it only after the runtime has turned once while the
    /// code of the wrapper was already running. No signal is involved.
    fn request_stop_shown_after_a_turn(&self) {
        let entered = Rc::clone(&self.entered);
        let terminate = self.terminate.clone();
        tokio::task::spawn_local(async move {
            while !entered.get() {
                tokio::task::yield_now().await;
            }
            terminate.fire();
        });
    }

    fn records(&self) -> Vec<String> {
        self.recorder.records()
    }

    /// Lets the wrapper run until it sleeps on the clock. A sequence that does not come to
    /// a sleep fails here, where `wait_for_pending` would wait without an end.
    async fn sleeps(&self, clock: &ManualClock) {
        settle().await;
        assert_eq!(
            clock.pending_sleeps(),
            1,
            "the sequence does not sleep on the clock; recorded so far: {:?}",
            self.records()
        );
    }

    fn looks(&self) -> usize {
        self.state.borrow().looks
    }

    /// The outcome of the wrapper. Everything a script does is done when this is called, so
    /// a sequence that is right ends within a few turns of the runtime. One that still waits
    /// then would wait without an end: the test fails here with what was recorded.
    async fn outcome(&mut self) -> Result<StepResult, WrapperError> {
        settle().await;
        assert!(
            self.task.is_finished(),
            "the sequence did not end; recorded so far: {:?}",
            self.records()
        );
        let outcome = (&mut self.task).await.unwrap();
        // S8, K4: from the collection on the sequence asks for no signal.
        assert_eq!(self.state.borrow().asked_after_collection, []);
        outcome
    }

    async fn result(&mut self) -> StepResult {
        let result = self.outcome().await.unwrap();
        assert_eq!(result.format, StepResult::FORMAT);
        assert_eq!(result.run_id, run_id());
        assert_eq!(result.step, key());
        assert_eq!(result.attempt, 1);
        result
    }
}

const FOUR: [&str; 4] = [TERMINATE_GROUP, KILL_GROUP, KILL_PROCESS, KILL_GROUP];

/// Case 30 (S1, S12, E1).
#[tokio::test(flavor = "local")]
async fn a_shell_that_exits_is_reported_and_nothing_is_sent() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(exited(0)),
        ..Script::with_limits()
    }
    .start(&clock);
    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
}

/// Case 31 (E1, E7).
#[tokio::test(flavor = "local")]
async fn a_shell_that_a_signal_ended_is_reported_without_a_stop() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(signaled(13)),
        ..Script::new()
    }
    .start(&clock);
    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!(result.exit, Exit::Signaled { signal: 13 });
    assert_eq!(result.stop, None);
}

/// Case 32 (T2, T3, T6, S2, S6, S10). Interim: with 122-wrapper-grace-group the list of
/// signals of this case changes.
#[tokio::test(flavor = "local")]
async fn the_timeout_stops_a_shell_that_dies_of_the_termination_signal() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        ..Script::with_limits()
    }
    .start(&clock);

    scene.sleeps(&clock).await;
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(60)));

    clock.set(after(59));
    settle().await;
    assert!(scene.records().is_empty());
    assert!(!scene.task.is_finished());

    clock.set(after(60));
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.started_at, t0());
    assert_eq!(result.ended_at, after(60));
}

/// Case 33 (S3, S4, S6, S10).
#[tokio::test(flavor = "local")]
async fn the_grace_passes_and_the_group_and_the_shell_are_killed() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps(&clock).await;
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(70)));
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    // One second before the end of the grace nothing more is sent.
    clock.set(after(69));
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
}

/// Case 34 (S5).
#[tokio::test(flavor = "local")]
async fn a_grace_of_zero_kills_without_a_wait() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(0),
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    // The clock is not moved again: the sequence ends without a wait on it.
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.ended_at, after(60));
}

/// Case 35 (S2).
#[tokio::test(flavor = "local")]
async fn the_grace_counts_from_the_termination_signal() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(600));
    scene.sleeps(&clock).await;
    assert_eq!(clock.next_deadline(), Some(after(610)));

    clock.set(after(610));
    assert_eq!(scene.result().await.ended_at, after(610));
}

/// Case 36 (T2).
#[tokio::test(flavor = "local")]
async fn the_longest_timeout_does_not_overflow() {
    let clock = manual_clock();
    let mut scene = Script {
        timeout: Some(Duration::from_secs(u64::MAX)),
        ..Script::new()
    }
    .start(&clock);
    settle().await;
    assert!(!scene.task.is_finished());

    scene.end(exited(0));
    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!(result.stop, None);
}

/// Case 37 (R5, S10). Interim: with 122-wrapper-grace-group the list of signals of this
/// case changes.
#[tokio::test(flavor = "local")]
async fn a_stop_request_stops_a_step_without_a_timeout() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        ..Script::new()
    }
    .start(&clock);
    settle().await;
    assert!(scene.records().is_empty());
    assert_eq!(clock.pending_sleeps(), 0);

    scene.request_stop();
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));
}

/// Case 38 (R6).
#[tokio::test(flavor = "local")]
async fn a_request_and_a_passed_deadline_at_one_look_give_requested() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        ..Script::with_limits()
    }
    .start(&clock);
    // Both before the wrapper looks for the first time.
    clock.set(after(60));
    scene.request_stop();

    assert_eq!(scene.result().await.stop, Some(StopCause::Requested));
}

/// Code review 1, finding 1 (R5, R6, S1, T4): a request that arrived after the listeners
/// were installed and before the first look is found at the first look. The listener shows
/// it as the listener of the system does, only after a turn of the runtime, and the deadline
/// of a timeout of `0s` has passed from the start, so a request that is found one look late
/// gives `timeout`.
#[tokio::test(flavor = "local")]
async fn a_request_shown_only_after_a_turn_of_the_runtime_is_found_at_the_first_look() {
    let clock = manual_clock();
    let mut scene = Script {
        timeout: Some(secs(0)),
        ends_on: EndsOn::Terminate,
        ..Script::new()
    }
    .start(&clock);
    scene.request_stop_shown_after_a_turn();

    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0());
}

/// The other side: with a timeout of `0s` and no request the first look gives `timeout`
/// (T4), without a sleep on the clock.
#[tokio::test(flavor = "local")]
async fn a_timeout_of_zero_without_a_request_gives_timeout_at_the_first_look() {
    let clock = manual_clock();
    let mut scene = Script {
        timeout: Some(secs(0)),
        ends_on: EndsOn::Terminate,
        ..Script::new()
    }
    .start(&clock);

    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(clock.pending_sleeps(), 0);
}

/// Code review 1, finding 2 (S3, S5): a shell that has ended and a grace that has passed
/// are found at one look. The shell is asked first, so the kill of S4 is not sent: the one
/// kill is the sweep.
#[tokio::test(flavor = "local")]
async fn a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed() {
    let clock = manual_clock();
    let mut scene = Script::with_limits().start(&clock);

    clock.set(after(60));
    scene.sleeps(&clock).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    // Both before the wrapper looks again.
    clock.set(after(70));
    scene.end(exited(0));
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
}

/// Case 39 (S1, E1).
#[tokio::test(flavor = "local")]
async fn a_shell_that_has_ended_at_the_look_ended_by_itself() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(exited(0)),
        ..Script::with_limits()
    }
    .start(&clock);
    // All three are true at the first look: the end of the shell decides.
    clock.set(after(60));
    scene.request_stop();

    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, after(60));
    // The end was found by the collection, not by the look that does not collect.
    assert_eq!(scene.looks(), 0);
}

/// Case 40 (R7, Q5).
#[tokio::test(flavor = "local")]
async fn a_second_request_changes_nothing() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);

    scene.request_stop();
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(10)));

    scene.request_stop();
    clock.set(after(5));
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(10)));

    clock.set(after(10));
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, after(10));
}

/// Case 41 (T3).
#[tokio::test(flavor = "local")]
async fn the_deadline_is_not_looked_at_once_a_stop_has_begun() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(120),
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);

    scene.request_stop();
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(60));
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert!(!scene.task.is_finished());

    clock.set(after(120));
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, after(120));
}

/// Case 42 (S7, S8). Interim: with 122-wrapper-grace-group this script also answers the
/// question about the group.
#[tokio::test(flavor = "local")]
async fn a_collection_that_is_not_ready_waits_for_the_next_notification() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        // Twice: the first collection after the sweep says "not ended", the notification of
        // the end, which is still kept, makes the wrapper try again, and only then it has
        // to wait for a new one.
        not_ready: 2,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    settle().await;
    // Seen as ended and swept once, and not collected yet.
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert!(!scene.task.is_finished());

    scene.child.fire();
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
}

/// Case 43 (S9, S10). Interim: with 122-wrapper-grace-group this script also answers the
/// question about the group.
#[tokio::test(flavor = "local")]
async fn without_the_look_a_shell_that_ends_within_the_grace_is_not_swept() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        look_fails: true,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    // The failing look was asked once and never again.
    assert_eq!(scene.looks(), 1);
}

/// Case 44 (S9, S10).
#[tokio::test(flavor = "local")]
async fn without_the_look_the_grace_passes_and_the_kill_is_sent_once() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        look_fails: true,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps(&clock).await;
    assert_eq!(clock.next_deadline(), Some(after(70)));
    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP, KILL_PROCESS]);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(scene.looks(), 1);
}

/// Case 45 (S11). Interim: with 122-wrapper-grace-group this script also answers the
/// question about the group.
#[tokio::test(flavor = "local")]
async fn a_signal_that_the_system_refuses_does_not_end_the_sequence() {
    let clock = manual_clock();
    let mut scene = Script {
        recorder: Recorder::answering(Answer::Error),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert!(!scene.task.is_finished());

    // The shell ends by itself during the grace.
    clock.set(after(63));
    scene.end(exited(0));
    let result = scene.result().await;
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(63));
}

/// Case 46 (E6). The result file is written by the caller of the function under test, from
/// the `Ok` value only, so an error here means that no result is written.
#[tokio::test(flavor = "local")]
async fn a_collection_that_fails_gives_the_wait_error_and_sends_nothing() {
    let clock = manual_clock();
    let mut scene = Script {
        collect_fails: true,
        ..Script::with_limits()
    }
    .start(&clock);
    // A deadline that has passed and a request: nothing of it is acted on after the error.
    clock.set(after(60));
    scene.request_stop();

    let error = scene.outcome().await.unwrap_err();
    match &error {
        WrapperError::Wait { step, .. } => assert_eq!(step, &key()),
        other => panic!("expected Wait, found {other:?}"),
    }
    assert_eq!(
        error.to_string(),
        "cannot wait for the command of the step hello"
    );
    assert!(scene.records().is_empty());
}

/// Case 46, during a stop: the error of the collection ends the sequence, and nothing is
/// recorded after it.
#[tokio::test(flavor = "local")]
async fn a_collection_that_fails_after_the_sweep_sends_nothing_more() {
    let clock = manual_clock();
    let mut scene = Script::with_limits().start(&clock);
    clock.set(after(60));
    settle().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    // From now on the collection fails. The shell ends within the grace.
    scene.state.borrow_mut().collect_fails = true;
    scene.end(exited(0));
    let error = scene.outcome().await.unwrap_err();
    assert!(matches!(error, WrapperError::Wait { .. }));
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(clock.pending_sleeps(), 0);
}

const BOTH: [(To, Signal); 4] = [
    (To::Group, Signal::Terminate),
    (To::Group, Signal::Kill),
    (To::Process, Signal::Terminate),
    (To::Process, Signal::Kill),
];

/// Case 47 (K4, X4): no process is started.
#[test]
fn nothing_is_sent_for_a_collected_shell() {
    let recorder = Recorder::new();
    let mut gate = SignalGate::new(Some(P), recorder.sender());
    gate.mark_collected();
    for (to, signal) in BOTH {
        assert!(matches!(gate.send(to, signal), Err(NotSent::Collected)));
    }
    assert!(recorder.records().is_empty());
}

/// The other side of case 47: the gate of a held shell does send, to the two targets of the
/// id it was built over and to nothing else.
#[test]
fn the_gate_of_a_held_shell_sends_to_its_group_and_its_process() {
    let recorder = Recorder::new();
    let gate = SignalGate::new(Some(P), recorder.sender());
    assert_eq!(gate.pid(), Some(Pid::new(P).unwrap()));
    gate.send(To::Group, Signal::Terminate).unwrap();
    gate.send(To::Process, Signal::Kill).unwrap();
    assert_eq!(recorder.records(), [TERMINATE_GROUP, KILL_PROCESS]);
}

/// Case 25 (K3, S11, X4): no process is started.
#[tokio::test(flavor = "local")]
async fn nothing_is_sent_for_a_shell_without_a_usable_id() {
    for raw in [None, Some(0), Some(2_147_483_648)] {
        let recorder = Recorder::new();
        let gate = SignalGate::new(raw, recorder.sender());
        assert_eq!(gate.pid(), None);
        for (to, signal) in BOTH {
            assert!(matches!(gate.send(to, signal), Err(NotSent::NoUsableId)));
        }
        assert!(recorder.records().is_empty());

        // The stop sequence passes over every signal that is not sent and comes down to
        // waiting for the shell.
        let clock = manual_clock();
        let mut scene = Script {
            raw,
            // As the shell of the product answers without an id.
            look_fails: true,
            ..Script::with_limits()
        }
        .start(&clock);
        clock.set(after(60));
        scene.sleeps(&clock).await;
        clock.set(after(70));
        settle().await;
        assert!(!scene.task.is_finished());

        scene.end(signaled(15));
        let result = scene.result().await;
        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert!(scene.records().is_empty());
    }
}

/// Case 48 (T1, T5).
#[tokio::test(flavor = "local")]
async fn the_times_of_the_result_are_the_times_of_the_clock() {
    let clock = manual_clock();
    let mut scene = Script::new().start(&clock);
    settle().await;

    clock.advance(secs(5));
    scene.end(exited(0));
    let result = scene.result().await;
    assert_eq!(result.started_at, t0());
    assert_eq!(result.ended_at, after(5));
    assert_eq!(result.exit, Exit::Exited { code: 0 });
}
