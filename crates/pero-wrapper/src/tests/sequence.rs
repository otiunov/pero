//! The wait and the stop sequence, scripted: cases 30 to 48 and 25 of 120-wrapper-run, and
//! cases 10 to 33 of 122-wrapper-grace-group with the four tests that its design review 1
//! asked for (finding F2).
//!
//! The sequence runs against a scripted shell, a recorder in the place of the system and a
//! `ManualClock`: no process is started, nothing is sent, and no function of the platform
//! that looks at a process or at a group is called. The scripted id is P.
//!
//! The scripted shell ends inside the call that signals it, so the notification of its end
//! is already waiting at the first look. A script therefore gives the answers of its shell
//! and of its group by the time of the clock, and no test asserts how many looks a moment
//! took. The one exact number is zero.

use std::cell::{Cell, RefCell};
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_contracts::state::{Exit, StateFile, StepResult, StopCause};
use pero_contracts::{Clock, Duration, ManualClock, Timestamp};
use pero_platform::{Pid, ProcessError, ProcessGroupError, Signal};
use tokio::task::JoinHandle;

use crate::command::{result, supervise};
use crate::sequence::Events;
use crate::shell::{GroupLookError, LookError, NotSent, Shell, SignalGate, To};
use crate::{StepStart, WrapperError};

use super::support::{
    Answer, KILL_GROUP, KILL_PROCESS, Notify, P, Recorder, TERMINATE_GROUP, after, key,
    manual_clock, run_id, secs, settle, t0,
};
use super::trace;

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

/// What the look at the shell answers, by the time of the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// Whether the shell has ended.
    Tells,
    /// Cannot tell, at every look.
    Fails,
    /// Cannot tell while the clock reads less than this time; then it tells.
    FailsBefore(Timestamp),
    /// It tells while the clock reads less than this time; cannot tell from then on.
    FailsFrom(Timestamp),
    /// Cannot tell while the shell runs; it tells from the moment the shell has ended.
    FailsWhileRunning,
    /// The refusal of the product for a shell without a usable id.
    NoUsableId,
}

/// What the look at the group answers, by the time of the clock.
#[derive(Debug, Clone, Copy)]
pub(super) enum Group {
    /// No member, at every look.
    NoMember,
    /// A member, at every look.
    Member,
    /// A member while the clock reads less than this time; no member from then on.
    MemberBefore(Timestamp),
    /// Cannot tell, at every look, with this error over P.
    CannotTell(fn(Pid) -> ProcessGroupError),
    /// Cannot tell, with `Unsettled`, while the clock reads less than this time; no member
    /// from then on.
    CannotTellBefore(Timestamp),
}

/// The bound of a scripted shell: no script of a test comes near this many looks at the
/// shell, looks at the group or tries of the collection. A sequence that looks again
/// without waiting for anything passes it within a moment, and the look beyond it panics,
/// so such a fault fails its test and does not run, and grow, without an end.
const MAX_LOOKS: usize = 10_000;

/// The events that a scripted shell notes in the trace of its test.
const SHELL_LOOK: &str = "shell?";
const GROUP_LOOK: &str = "group?";
const COLLECT: &str = "collect";

fn sent(to: To, signal: Signal) -> String {
    format!("send {signal:?} to {to:?}")
}

fn unsettled(group: Pid) -> ProcessGroupError {
    ProcessGroupError::Unsettled { group, lists: 16 }
}

#[derive(Debug)]
pub(super) struct State {
    ended: Option<ExitStatus>,
    ends_on: EndsOn,
    look: Look,
    group: Group,
    /// How often the shell was asked whether it has ended, without collecting.
    looks: usize,
    /// How often the collection was tried.
    collections: usize,
    /// What the recorder held at each look at the group.
    group_looks: Vec<Vec<String>>,
    /// How often the shell or its group was looked at after the collection.
    looked_after_collection: usize,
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

impl State {
    /// How often the shell was asked whether it has ended, without collecting.
    pub(super) fn looks(&self) -> usize {
        self.looks
    }

    /// How often the group was asked whether it has a member.
    pub(super) fn group_looks(&self) -> usize {
        self.group_looks.len()
    }

    /// The two assertions of every case that runs a stop (GK4, GW9): every look at the
    /// group was made while the recorder held exactly the termination signal, so none came
    /// before it and none after a kill; and nothing was asked of the shell or of its group,
    /// and nothing was sent, after the collection.
    pub(super) fn assert_discipline(&self) {
        for held in &self.group_looks {
            assert_eq!(held, &[TERMINATE_GROUP], "a look at the group");
        }
        assert_eq!(self.looked_after_collection, 0);
        assert_eq!(self.asked_after_collection, []);
    }
}

/// The shell of the script: it ends when the script says so and notifies of its end as the
/// system does. Its signals go through the gate of the product, over the scripted id, to
/// the recorder, and the gate of the product decides whether its group may be looked at.
pub(super) struct ScriptedShell {
    state: Rc<RefCell<State>>,
    gate: SignalGate,
    child: Notify,
    clock: ManualClock,
    recorder: Recorder,
}

impl Shell for ScriptedShell {
    fn has_ended(&mut self) -> Result<bool, LookError> {
        trace::note(SHELL_LOOK);
        let mut state = self.state.borrow_mut();
        state.looks += 1;
        assert!(
            state.looks <= MAX_LOOKS,
            "the sequence spins: it looked at the shell more than {MAX_LOOKS} times"
        );
        if state.collected {
            state.looked_after_collection += 1;
        }
        let now = self.clock.now();
        let fails = match state.look {
            Look::Tells => false,
            Look::Fails => true,
            Look::FailsBefore(time) => now < time,
            Look::FailsFrom(time) => now >= time,
            Look::FailsWhileRunning => state.ended.is_none(),
            Look::NoUsableId => return Err(LookError::NoUsableId),
        };
        if fails {
            Err(LookError::System(ProcessError::NotPermitted {
                pid: Pid::new(P).unwrap(),
            }))
        } else {
            Ok(state.ended.is_some())
        }
    }

    fn group_has_member(&mut self) -> Result<bool, GroupLookError> {
        trace::note(GROUP_LOOK);
        let mut state = self.state.borrow_mut();
        assert!(
            state.group_looks.len() < MAX_LOOKS,
            "the sequence spins: it looked at the group more than {MAX_LOOKS} times"
        );
        state.group_looks.push(self.recorder.records());
        if state.collected {
            state.looked_after_collection += 1;
        }
        let group = self.gate.group_to_look_at()?;
        let now = self.clock.now();
        match state.group {
            Group::NoMember => Ok(false),
            Group::Member => Ok(true),
            Group::MemberBefore(time) => Ok(now < time),
            Group::CannotTell(error) => Err(GroupLookError::System(error(group))),
            Group::CannotTellBefore(time) if now < time => {
                Err(GroupLookError::System(unsettled(group)))
            }
            Group::CannotTellBefore(_) => Ok(false),
        }
    }

    fn try_collect(&mut self) -> std::io::Result<Option<ExitStatus>> {
        trace::note(COLLECT);
        let mut state = self.state.borrow_mut();
        state.collections += 1;
        assert!(
            state.collections <= MAX_LOOKS,
            "the sequence spins: it tried to collect the shell more than {MAX_LOOKS} times"
        );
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
        trace::note(sent(to, signal));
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
    pub(super) look: Look,
    /// A script that says nothing about its group answers "no member".
    pub(super) group: Group,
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
    /// Whether the sequence asked for a signal, or looked at the shell or at its group,
    /// after the collection (S8, K4; GW9).
    pub(super) fn asked_after_collection(&self) -> bool {
        let state = self.state.borrow();
        !state.asked_after_collection.is_empty() || state.looked_after_collection > 0
    }
}

impl Script {
    pub(super) fn new() -> Script {
        Script {
            timeout: None,
            grace: secs(60),
            ended: None,
            ends_on: EndsOn::Nothing,
            look: Look::Tells,
            group: Group::NoMember,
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
    pub(super) fn parts(self, clock: &ManualClock) -> Parts {
        let state = Rc::new(RefCell::new(State {
            ended: self.ended,
            ends_on: self.ends_on,
            look: self.look,
            group: self.group,
            looks: 0,
            collections: 0,
            group_looks: Vec::new(),
            looked_after_collection: 0,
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
            clock: clock.clone(),
            recorder: self.recorder.clone(),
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
        } = self.parts(clock);
        let task_clock = trace::NotingClock(clock.clone());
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
            // The step result of an attempt without a log, as `run_with` builds it.
            .map(|outcome| result(&step.document, &outcome, false))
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

    /// The sequence has not ended and sleeps on the clock until `wake`, and on nothing
    /// else.
    async fn sleeps_until(&self, clock: &ManualClock, wake: Timestamp) {
        self.sleeps(clock).await;
        assert!(!self.task.is_finished());
        assert_eq!(clock.next_deadline(), Some(wake));
    }

    /// The sequence has not ended and does not sleep on the clock: it waits for a
    /// notification.
    async fn waits_without_the_clock(&self, clock: &ManualClock) {
        settle().await;
        assert!(
            !self.task.is_finished(),
            "the sequence ended; recorded: {:?}",
            self.records()
        );
        assert_eq!(clock.pending_sleeps(), 0);
    }

    fn looks(&self) -> usize {
        self.state.borrow().looks()
    }

    fn group_looks(&self) -> usize {
        self.state.borrow().group_looks()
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
        // GK4, GW9; 120 S8, K4.
        self.state.borrow().assert_discipline();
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
const THREE: [&str; 3] = [TERMINATE_GROUP, KILL_GROUP, KILL_PROCESS];
const TWO: [&str; 2] = [TERMINATE_GROUP, KILL_GROUP];

/// Case 30 (S1, S12, E1), and case 32 of 122 (GR4, GD10): the group would answer "a
/// member", and it is not asked.
#[tokio::test(flavor = "local")]
async fn a_shell_that_exits_is_reported_and_nothing_is_sent() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(exited(0)),
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);
    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!((scene.looks(), scene.group_looks()), (0, 0));
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
}

/// Case 31 (E1, E7), and case 32 of 122 (GR4, GD10).
#[tokio::test(flavor = "local")]
async fn a_shell_that_a_signal_ended_is_reported_without_a_stop() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(signaled(13)),
        group: Group::Member,
        ..Script::new()
    }
    .start(&clock);
    let result = scene.result().await;
    assert!(scene.records().is_empty());
    assert_eq!((scene.looks(), scene.group_looks()), (0, 0));
    assert_eq!(result.exit, Exit::Signaled { signal: 13 });
    assert_eq!(result.stop, None);
}

/// Case 32 (T2, T3, T6, S2, S10), and case 10 of 122 (GW2, GW3, GW8, GW10): the group is
/// asked before the last kill.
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
    assert!(scene.group_looks() >= 1);
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.started_at, t0());
    assert_eq!(result.ended_at, after(60));
}

/// Case 33 (S3, S4, S10), and case 19 of 122 (GD3, GW7, GK4, GN3): the group would
/// answer "a member", and it is not asked, neither while the shell runs nor after the kill.
#[tokio::test(flavor = "local")]
async fn the_grace_passes_and_the_group_and_the_shell_are_killed() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        group: Group::Member,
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
    assert_eq!(scene.group_looks(), 0);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
}

/// Case 34 (S5), and case 19 of 122 (GW11).
#[tokio::test(flavor = "local")]
async fn a_grace_of_zero_kills_without_a_wait() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(0),
        ends_on: EndsOn::KillProcess,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    // The clock is not moved again: the sequence ends without a wait on it.
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(scene.group_looks(), 0);
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.ended_at, after(60));
}

/// Case 35 (S2), and case 19 of 122.
#[tokio::test(flavor = "local")]
async fn the_grace_counts_from_the_termination_signal() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(600));
    scene.sleeps(&clock).await;
    assert_eq!(clock.next_deadline(), Some(after(610)));

    clock.set(after(610));
    assert_eq!(scene.result().await.ended_at, after(610));
    assert_eq!(scene.records(), FOUR);
    assert_eq!(scene.group_looks(), 0);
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

/// Case 37 (R5, S10), and case 11 of 122 (GW3, GW10).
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
    assert!(scene.group_looks() >= 1);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0());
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

/// Code review 1 of 120, finding 2 (S3, S5), and case 21 of 122 (GW3, GW6, GD8): a shell
/// that has ended and a grace that has passed are found at one look. The shell is asked
/// first, so the kill of the shell is not sent: the one kill is the last kill, whether the
/// group is empty or has a member.
#[tokio::test(flavor = "local")]
async fn a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed() {
    for group in [Group::NoMember, Group::Member] {
        let clock = manual_clock();
        let mut scene = Script {
            group,
            ..Script::with_limits()
        }
        .start(&clock);

        clock.set(after(60));
        scene.sleeps_until(&clock, after(70)).await;
        assert_eq!(scene.records(), [TERMINATE_GROUP]);

        // Both before the wrapper looks again.
        clock.set(after(70));
        scene.end(exited(0));
        let result = scene.result().await;
        assert_eq!(scene.records(), TWO);
        assert_eq!(result.exit, Exit::Exited { code: 0 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert_eq!(result.ended_at, after(70));
    }
}

/// Case 39 (S1, E1), and case 32 of 122 (GR4, GD10).
#[tokio::test(flavor = "local")]
async fn a_shell_that_has_ended_at_the_look_ended_by_itself() {
    let clock = manual_clock();
    let mut scene = Script {
        ended: Some(exited(0)),
        group: Group::Member,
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
    // The end was found by the collection, not by the look that does not collect, and the
    // group was not asked.
    assert_eq!((scene.looks(), scene.group_looks()), (0, 0));
}

/// Case 40 (R7, Q5), and case 19 of 122.
#[tokio::test(flavor = "local")]
async fn a_second_request_changes_nothing() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        group: Group::Member,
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
    assert_eq!(scene.group_looks(), 0);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, after(10));
}

/// Case 41 (T3), and case 19 of 122 (GR3).
#[tokio::test(flavor = "local")]
async fn the_deadline_is_not_looked_at_once_a_stop_has_begun() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(120),
        ends_on: EndsOn::KillProcess,
        group: Group::Member,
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
    assert_eq!(scene.group_looks(), 0);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, after(120));
}

/// Case 42 (S7, S8; GW9).
#[tokio::test(flavor = "local")]
async fn a_collection_that_is_not_ready_waits_for_the_next_notification() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        // Twice: the first collection after the last kill says "not ended", the notification of
        // the end, which is still kept, makes the wrapper try again, and only then it has
        // to wait for a new one.
        not_ready: 2,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    settle().await;
    // Seen as ended, its group killed once, and not collected yet.
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert!(!scene.task.is_finished());

    scene.child.fire();
    let result = scene.result().await;
    assert_eq!(scene.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
}

/// Case 23 of 122 (GW12, GW6, GW7, GW10 list 3), in the place of case 43 of 120: a system
/// that cannot describe the shell. The wait lasts the whole grace, and the end of the shell
/// is learned from the collection only after the kill.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_is_waited_for_until_the_grace_has_passed() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        look: Look::Fails,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
    assert_eq!(scene.group_looks(), 0);
}

/// Case 24 of 122 (GW12, GW7, GW10 list 3), in the place of case 44 of 120.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_and_dies_of_the_kill_gets_the_kill_once() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        look: Look::Fails,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;

    clock.set(after(70));
    let result = scene.result().await;
    // The look was asked again: it is not given up after its first error.
    assert!(scene.looks() > 1);
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.ended_at, after(70));
    assert_eq!(scene.group_looks(), 0);
}

/// Case 45 (S11; GW14).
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
async fn a_collection_that_fails_after_the_last_kill_sends_nothing_more() {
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

/// Case 25 (K3, S11, X4), and case 31 of 122 (GW13): no process is started.
#[tokio::test(flavor = "local")]
async fn nothing_is_sent_for_a_shell_without_a_usable_id() {
    for raw in [None, Some(0), Some(2_147_483_648)] {
        let recorder = Recorder::new();
        let gate = SignalGate::new(raw, recorder.sender());
        assert_eq!(gate.pid(), None);
        for (to, signal) in BOTH {
            assert!(matches!(gate.send(to, signal), Err(NotSent::NoUsableId)));
        }
        assert!(matches!(
            gate.group_to_look_at(),
            Err(GroupLookError::NoUsableId)
        ));
        assert!(recorder.records().is_empty());

        // The stop sequence passes over every signal that is not sent and comes down to
        // waiting for the shell.
        let clock = manual_clock();
        let mut scene = Script {
            raw,
            // As the shell of the product answers without an id: with its refusal, not
            // with an error of the system.
            look: Look::NoUsableId,
            group: Group::Member,
            ..Script::with_limits()
        }
        .start(&clock);
        clock.set(after(60));
        scene.sleeps_until(&clock, after(70)).await;
        assert_eq!(scene.group_looks(), 0);
        clock.set(after(70));
        scene.waits_without_the_clock(&clock).await;

        scene.end(signaled(15));
        let result = scene.result().await;
        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert!(scene.records().is_empty());
        assert_eq!(scene.group_looks(), 0);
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

// The cases of 122-wrapper-grace-group. Unless a case says otherwise the step has the
// limits, and the clock is first set to T0 + 60 s, which begins the stop with `timeout`.

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// Case 12 (GW4, GW3, GE2).
#[tokio::test(flavor = "local")]
async fn a_member_that_outlives_the_shell_is_polled_until_the_group_is_empty() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::MemberBefore(after(62)),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(61));
    scene.sleeps_until(&clock, after(62)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(62));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.ended_at, after(62));
}

/// Case 13 (GW4, GW6, GD8, GW10 list 1).
#[tokio::test(flavor = "local")]
async fn a_member_that_never_ends_is_polled_every_second_and_killed_when_the_grace_has_passed() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    for second in 61..=69 {
        clock.set(after(second));
        scene.sleeps_until(&clock, after(second + 1)).await;
        assert_eq!(scene.records(), [TERMINATE_GROUP]);
    }

    clock.set(after(70));
    let result = scene.result().await;
    // No kill of the shell process: the shell has ended.
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
}

/// Case 14 (GW3, GW6).
#[tokio::test(flavor = "local")]
async fn a_clock_that_jumps_to_the_end_of_the_grace_ends_the_wait_for_the_group() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.ended_at, after(70));
}

/// Case 15 (GW11, GW6).
#[tokio::test(flavor = "local")]
async fn a_grace_of_zero_kills_the_group_of_an_ended_shell_without_a_wait() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(0),
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(result.ended_at, after(60));
}

/// Case 16 (GW1, GW4): the poll counts from the look, and the wake is the smaller of the
/// poll and the end of the grace.
#[tokio::test(flavor = "local")]
async fn the_poll_counts_from_the_look_and_never_passes_the_end_of_the_grace() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(at("2026-12-25T03:01:00.500Z"));
    scene
        .sleeps_until(&clock, at("2026-12-25T03:01:01.500Z"))
        .await;

    clock.set(at("2026-12-25T03:01:10.200Z"));
    scene
        .sleeps_until(&clock, at("2026-12-25T03:01:10.500Z"))
        .await;

    clock.set(at("2026-12-25T03:01:10.500Z"));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.ended_at, at("2026-12-25T03:01:10.500Z"));
}

/// Case 17 (GW12, GD5): an error that passes is no answer, and the next look gets one.
#[tokio::test(flavor = "local")]
async fn a_group_that_cannot_be_told_once_is_asked_again_at_the_next_look() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::CannotTellBefore(after(61)),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(61));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.ended_at, after(61));
}

/// Case 18 (GW12, GW6, GD5): "cannot tell" is never "empty", for each variant of the
/// error, built by hand over P.
#[tokio::test(flavor = "local")]
async fn a_group_that_can_never_be_told_is_waited_for_until_the_grace_has_passed() {
    let variants: [fn(Pid) -> ProcessGroupError; 5] = [
        |group| ProcessGroupError::Read {
            group,
            path: "/proc".into(),
            source: std::io::Error::other("scripted"),
        },
        |group| ProcessGroupError::Malformed {
            group,
            path: "/proc/1/stat".into(),
        },
        |group| ProcessGroupError::Foreign {
            group,
            path: "/proc/self".into(),
        },
        |group| ProcessGroupError::Os {
            group,
            source: std::io::Error::other("scripted"),
        },
        unsettled,
    ];
    for variant in variants {
        let clock = manual_clock();
        let mut scene = Script {
            ends_on: EndsOn::Terminate,
            group: Group::CannotTell(variant),
            ..Script::with_limits()
        }
        .start(&clock);

        clock.set(after(60));
        scene.sleeps_until(&clock, after(61)).await;

        clock.set(after(65));
        scene.sleeps_until(&clock, after(66)).await;
        assert_eq!(scene.records(), [TERMINATE_GROUP]);

        clock.set(after(70));
        let result = scene.result().await;
        assert_eq!(scene.records(), TWO);
        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert_eq!(result.ended_at, after(70));
    }
}

/// Case 20 (GW4 with both rules for the wake, GW5, GE3 row 2).
#[tokio::test(flavor = "local")]
async fn a_shell_that_ends_within_the_grace_turns_the_wait_into_a_poll_of_its_group() {
    let clock = manual_clock();
    let mut scene = Script {
        group: Group::MemberBefore(after(64)),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(scene.group_looks(), 0);

    clock.set(after(63));
    scene.end(exited(0));
    scene.sleeps_until(&clock, after(64)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(64));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(64));
}

/// Case 22 (GR1, GW5): a second stop request sends nothing, causes no look and changes no
/// wake.
#[tokio::test(flavor = "local")]
async fn a_second_request_during_the_wait_for_the_group_causes_no_look() {
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(10),
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::new()
    }
    .start(&clock);

    scene.request_stop();
    scene.sleeps_until(&clock, after(1)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    let looks = (scene.looks(), scene.group_looks());

    scene.request_stop();
    scene.sleeps_until(&clock, after(1)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!((scene.looks(), scene.group_looks()), looks);

    clock.set(after(10));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, after(10));
}

/// Case 25 (GW12): an error of the look at the shell that passes.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_once_is_asked_again_at_the_next_look() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        look: Look::FailsBefore(after(61)),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(scene.group_looks(), 0);

    clock.set(after(61));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.ended_at, after(61));
    assert!(scene.group_looks() >= 1);
}

/// Case 26 (GW6, GW7): the look cannot tell at the end of the grace.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_at_the_end_of_the_grace_is_killed() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        look: Look::FailsFrom(after(70)),
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(scene.group_looks(), 0);
}

/// Case 27 (GW8, GW9): the last kill is sent once, also when the collection is not ready.
#[tokio::test(flavor = "local")]
async fn the_last_kill_is_sent_once_when_the_collection_is_not_ready() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::MemberBefore(after(61)),
        not_ready: 1,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;

    clock.set(after(61));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), TWO);

    scene.child.fire();
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
}

/// Case 28 (GW8, GW9; 120 E6): nothing collects the shell before the last kill, and an
/// error of the collection after it ends the sequence.
#[tokio::test(flavor = "local")]
async fn a_collection_that_fails_is_met_only_after_the_last_kill() {
    let clock = manual_clock();
    let mut scene = Script {
        group: Group::MemberBefore(after(61)),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps(&clock).await;

    // From now on the collection fails. The shell ends within the grace.
    scene.state.borrow_mut().collect_fails = true;
    scene.end(exited(0));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(61));
    let error = scene.outcome().await.unwrap_err();
    assert!(matches!(error, WrapperError::Wait { .. }));
    assert_eq!(scene.records(), TWO);
    assert_eq!(clock.pending_sleeps(), 0);
}

/// Case 29 (GW14; 120 S11): signals that the system refuses change nothing of the wait.
#[tokio::test(flavor = "local")]
async fn signals_that_the_system_refuses_do_not_change_the_wait_for_the_group() {
    let clock = manual_clock();
    let mut scene = Script {
        recorder: Recorder::answering(Answer::Error),
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(63));
    scene.end(exited(0));
    scene.sleeps_until(&clock, after(64)).await;

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(70));
}

/// Case 30 (GW14, GW7, GW10 list 2): "no such process" decides nothing.
#[tokio::test(flavor = "local")]
async fn no_such_process_does_not_end_the_wait() {
    let clock = manual_clock();
    let mut scene = Script {
        recorder: Recorder::answering(Answer::NoSuchProcess),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);

    scene.end(signaled(9));
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
}

/// Case 33 (GK2, GD9): no process is started. The decision of the type that holds the
/// shell allows the look at the group for a held shell with a usable id, for exactly that
/// id, and refuses it otherwise. It never reaches the sender.
#[test]
fn the_group_is_looked_at_only_for_a_held_shell_with_a_usable_id() {
    let recorder = Recorder::new();
    let mut gate = SignalGate::new(Some(P), recorder.sender());
    assert_eq!(gate.group_to_look_at().unwrap(), Pid::new(P).unwrap());

    gate.mark_collected();
    assert!(matches!(
        gate.group_to_look_at(),
        Err(GroupLookError::Collected)
    ));

    for raw in [None, Some(0), Some(2_147_483_648)] {
        let gate = SignalGate::new(raw, recorder.sender());
        assert!(matches!(
            gate.group_to_look_at(),
            Err(GroupLookError::NoUsableId)
        ));
    }
    assert!(recorder.records().is_empty());
}

/// Design review 1 of 122, finding F2 (a), first row (GW7): after the kill the system
/// cannot describe the shell and the collection says "not ended", so the wrapper waits for
/// the next notification.
#[tokio::test(flavor = "local")]
async fn after_the_kill_a_shell_that_cannot_be_described_is_waited_for() {
    let clock = manual_clock();
    let mut scene = Script {
        look: Look::Fails,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);

    scene.end(signaled(9));
    let result = scene.result().await;
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.ended_at, after(70));
    assert_eq!(scene.group_looks(), 0);
}

/// Finding F2 (a), second row (GW7, GW10 list 2): as above, and the look tells from the
/// moment the shell has ended, so the last kill is sent.
#[tokio::test(flavor = "local")]
async fn after_the_kill_a_shell_that_is_then_seen_as_ended_gets_the_last_kill() {
    let clock = manual_clock();
    let mut scene = Script {
        look: Look::FailsWhileRunning,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);

    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);

    scene.end(signaled(9));
    let result = scene.result().await;
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.ended_at, after(70));
    assert_eq!(scene.group_looks(), 0);
}

/// Finding F2 (b) (GW7; 120 E6): after the kill the system cannot describe the shell and
/// the collection fails. The shell counts as collected, and nothing more is sent.
#[tokio::test(flavor = "local")]
async fn after_the_kill_a_collection_that_fails_ends_the_sequence() {
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        look: Look::Fails,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;

    // From now on the collection fails.
    scene.state.borrow_mut().collect_fails = true;
    clock.set(after(70));
    let error = scene.outcome().await.unwrap_err();
    assert!(matches!(error, WrapperError::Wait { .. }));
    assert_eq!(scene.records(), THREE);
}

/// Finding F2 (c) (GW12, GW4): the look at the shell cannot tell and later says "not
/// ended", so the wake goes from the poll back to the end of the grace.
#[tokio::test(flavor = "local")]
async fn a_shell_that_can_be_described_again_and_runs_is_waited_for_until_the_grace_ends() {
    let clock = manual_clock();
    let scene = Script {
        look: Look::FailsBefore(after(61)),
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;

    clock.set(after(61));
    scene.sleeps_until(&clock, after(70)).await;
    assert_eq!(scene.records(), [TERMINATE_GROUP]);
    assert_eq!(scene.group_looks(), 0);
    scene.state.borrow().assert_discipline();
}

// Design review 1 and code review 1 of 122, finding F1: the order of the reads of the
// clock, the looks, the signals and the log lines of the sequence (GW2, GW3, GW8, GW12,
// GE4), read from the trace of the test.

const GRACE_LINE: &str =
    "log WARN: the grace of the step hello has passed: its process group is killed";

/// The trace of the stop from its beginning: the read of the clock of GW1, the termination
/// signal, and what follows them. What the wait before the stop noted is dropped.
fn from_the_stop(trace: Vec<String>) -> Vec<String> {
    let terminate = sent(To::Group, Signal::Terminate);
    let at = trace
        .iter()
        .position(|event| *event == terminate)
        .expect("the termination signal was not sent");
    assert!(at > 0, "nothing was read before the termination signal");
    trace[at - 1..].to_vec()
}

/// The stop begins as GW1 says, and everything after it is one look or more, each exactly
/// `look`: nothing is asserted about how many looks the moment took.
fn assert_looks(trace: &[String], look: &[String]) {
    let begin = [trace::NOW.to_owned(), sent(To::Group, Signal::Terminate)];
    assert_eq!(trace[..2], begin, "the beginning of the stop: {trace:?}");
    let looks = &trace[2..];
    assert!(!looks.is_empty(), "no look followed the termination signal");
    for one in looks.chunks(look.len()) {
        assert_eq!(one, look, "a look of the wait: {trace:?}");
    }
}

fn lines(trace: &[String]) -> Vec<&str> {
    trace
        .iter()
        .filter(|event| event.starts_with("log "))
        .map(String::as_str)
        .collect()
}

/// GW1, GW2, GW4: at a look the shell is asked first, then, only for an ended shell, its
/// group, and the clock is read last; then the wrapper sleeps.
#[tokio::test(flavor = "local")]
async fn at_a_look_the_clock_is_read_after_the_shell_and_its_group() {
    // A shell that has ended, with a member in its group.
    trace::start();
    let clock = manual_clock();
    let scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_looks(
        &from_the_stop(trace::take()),
        &[
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
    );
    // The poll, when its time has come, is one more such look.
    clock.set(after(61));
    scene.sleeps_until(&clock, after(62)).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(62)),
        ]
    );
    drop(scene);

    // A shell that runs: its group is not asked.
    trace::start();
    let clock = manual_clock();
    let scene = Script {
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    assert_looks(
        &from_the_stop(trace::take()),
        &[
            SHELL_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(70)),
        ],
    );

    // A shell that cannot be described: its group is not asked either.
    trace::start();
    let clock = manual_clock();
    let scene = Script {
        look: Look::Fails,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    let trace: Vec<String> = from_the_stop(trace::take())
        .into_iter()
        .filter(|event| !event.starts_with("log "))
        .collect();
    assert_looks(
        &trace,
        &[
            SHELL_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
    );
}

/// GW3 (order), GW8, GE4: a look that finds the group empty ends the wait before the clock
/// is read, also when the grace has passed at that look. Nothing stands between that look,
/// the last kill and the collection, and the line of the grace is not written.
#[tokio::test(flavor = "local")]
async fn an_empty_group_ends_the_wait_before_the_clock_is_read() {
    // The shell ends within the grace, and at the very end of the grace.
    for second in [63, 70] {
        trace::start();
        let clock = manual_clock();
        let mut scene = Script::with_limits().start(&clock);
        clock.set(after(60));
        scene.sleeps_until(&clock, after(70)).await;
        trace::take();

        clock.set(after(second));
        scene.end(exited(0));
        let result = scene.result().await;
        assert_eq!(
            trace::take(),
            [
                SHELL_LOOK.to_owned(),
                GROUP_LOOK.to_owned(),
                sent(To::Group, Signal::Kill),
                COLLECT.to_owned(),
                // The end of the step, read after the collection.
                trace::NOW.to_owned(),
            ]
        );
        assert_eq!(result.ended_at, after(second));
    }

    // A member that has gone when its poll comes, at the end of the grace.
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        grace: secs(1),
        ends_on: EndsOn::Terminate,
        group: Group::MemberBefore(after(61)),
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    trace::take();
    clock.set(after(61));
    scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            sent(To::Group, Signal::Kill),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );
}

/// GE4 with the ruling of design review 1, F1, and GW6, GW8: when the grace has passed the
/// signals are sent first and the line is written after them, once, on both branches.
#[tokio::test(flavor = "local")]
async fn the_line_of_the_grace_follows_the_signals_and_is_written_once() {
    // The shell has ended and a member is left: the last kill, then the line.
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_eq!(lines(&trace::take()), [""; 0]);

    clock.set(after(70));
    scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            sent(To::Group, Signal::Kill),
            GRACE_LINE.to_owned(),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );

    // The shell runs: the two kills, then the line, and no second line at the last kill.
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::KillProcess,
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    assert_eq!(lines(&trace::take()), [""; 0]);

    clock.set(after(70));
    scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            trace::NOW.to_owned(),
            sent(To::Group, Signal::Kill),
            sent(To::Process, Signal::Kill),
            GRACE_LINE.to_owned(),
            // After the kill: no clock, and no look at the group.
            SHELL_LOOK.to_owned(),
            sent(To::Group, Signal::Kill),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );
}

/// GW12, GE4: the first error of the look at the group is logged, with the text of the
/// error and of its source, and later errors of the same stop are not.
#[tokio::test(flavor = "local")]
async fn a_group_that_cannot_be_told_is_logged_once_in_a_stop() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::CannotTell(|group| ProcessGroupError::Read {
            group,
            path: "/proc".into(),
            source: std::io::Error::other("scripted"),
        }),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    for second in 61..=69 {
        clock.set(after(second));
        scene.sleeps_until(&clock, after(second + 1)).await;
    }
    clock.set(after(70));
    scene.result().await;
    // Ten looks at least, each with an error.
    assert!(scene.group_looks() >= 10);
    assert_eq!(
        lines(&trace::take()),
        [
            "log WARN: cannot see whether the process group of the step hello has a member: \
             cannot read /proc to look at process group 2147483647: scripted",
            GRACE_LINE,
        ]
    );

    // An error without a source.
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::CannotTell(unsettled),
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    clock.set(after(70));
    scene.result().await;
    assert_eq!(
        lines(&trace::take()),
        [
            "log WARN: cannot see whether the process group of the step hello has a member: \
             cannot tell whether process group 2147483647 has members: the processes kept \
             changing during 16 lists",
            GRACE_LINE,
        ]
    );
}

/// GW12, GE4: the first error of the look at the shell is logged, and later errors of the
/// same stop are not, before the kill and after it.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_is_logged_once_in_a_stop() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        look: Look::Fails,
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    for second in 61..=69 {
        clock.set(after(second));
        scene.sleeps_until(&clock, after(second + 1)).await;
    }
    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    // A notification that finds nothing new: one more look that fails.
    scene.child.fire();
    scene.waits_without_the_clock(&clock).await;
    scene.end(signaled(9));
    scene.result().await;
    assert!(scene.looks() >= 12);
    assert_eq!(
        lines(&trace::take()),
        [
            "log WARN: cannot see whether the shell of the step hello has ended: \
             not permitted to look at process 2147483647",
            GRACE_LINE,
        ]
    );
}

/// GE4: a stop that ends with an empty group within the grace writes no line.
#[tokio::test(flavor = "local")]
async fn a_stop_that_finds_its_group_empty_writes_no_line() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        group: Group::MemberBefore(after(62)),
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    clock.set(after(61));
    scene.sleeps_until(&clock, after(62)).await;
    clock.set(after(62));
    scene.result().await;
    assert_eq!(lines(&trace::take()), [""; 0]);
}

// Code review 2 of 122, finding F5: the wait after the kill of GW6, read from the trace.

const SHELL_LINE: &str = "log WARN: cannot see whether the shell of the step hello has ended: \
                          not permitted to look at process 2147483647";

/// GW7, GW8, GW10 list 2: after the kill the wrapper waits for the end of a shell that the
/// system can describe without a limit. It reads no clock, however much time has passed,
/// and the last kill follows only a look that has seen the shell as ended.
#[tokio::test(flavor = "local")]
async fn after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script::with_limits().start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);
    trace::take();

    // Far past another grace, a notification that finds the shell still running.
    clock.set(after(3_600));
    scene.child.fire();
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);
    assert_eq!(trace::take(), [SHELL_LOOK.to_owned()]);

    scene.end(signaled(9));
    let result = scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            sent(To::Group, Signal::Kill),
            COLLECT.to_owned(),
            // The end of the step, read after the collection.
            trace::NOW.to_owned(),
        ]
    );
    assert_eq!(scene.records(), FOUR);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(scene.group_looks(), 0);
}

/// GW7, GW12, GE4, GW10 list 3: a shell that the system cannot describe only after the
/// kill. The first error of the look is logged then, once; at each look the collection
/// stands in, no clock is read, and no last kill is sent.
#[tokio::test(flavor = "local")]
async fn a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        look: Look::FailsFrom(after(71)),
        ..Script::with_limits()
    }
    .start(&clock);
    clock.set(after(60));
    scene.sleeps_until(&clock, after(70)).await;
    // The look at the end of the grace still tells: the two kills and the line follow.
    clock.set(after(70));
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(scene.records(), THREE);
    assert_eq!(lines(&trace::take()), [GRACE_LINE]);

    clock.set(after(71));
    scene.child.fire();
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            SHELL_LINE.to_owned(),
            COLLECT.to_owned(),
        ]
    );

    // One more notification that finds nothing new: no second line.
    scene.child.fire();
    scene.waits_without_the_clock(&clock).await;
    assert_eq!(trace::take(), [SHELL_LOOK.to_owned(), COLLECT.to_owned()]);

    scene.end(signaled(9));
    let result = scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(scene.group_looks(), 0);
}

// Code review 3 of 122, finding F8: the two lines of "cannot tell" are counted apart
// (GW12, GE4), so a stop in which both looks fail writes each of them, once.

const UNSETTLED_LINE: &str = "log WARN: cannot see whether the process group of the step hello has a \
                              member: cannot tell whether process group 2147483647 has members: \
                              the processes kept changing during 16 lists";

/// The trace of the first moment of a stop: the stop begins as GW1 says, the first look is
/// exactly `first`, and every look that the same moment took after it is exactly `again`.
fn assert_first_looks(trace: &[String], first: &[String], again: &[String]) {
    let begin = [trace::NOW.to_owned(), sent(To::Group, Signal::Terminate)];
    assert_eq!(trace[..2], begin, "the beginning of the stop: {trace:?}");
    let looks = &trace[2..];
    assert!(looks.len() >= first.len(), "the first look: {trace:?}");
    assert_eq!(&looks[..first.len()], first, "the first look: {trace:?}");
    for one in looks[first.len()..].chunks(again.len()) {
        assert_eq!(one, again, "a later look of the same moment: {trace:?}");
    }
}

/// GW12, GE4: the look at the shell fails first and is logged; when the look at the group
/// fails later in the same stop, its line is written too, once.
#[tokio::test(flavor = "local")]
async fn the_line_of_the_group_is_written_in_a_stop_that_logged_the_line_of_the_shell() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        look: Look::FailsBefore(after(61)),
        group: Group::CannotTell(unsettled),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_first_looks(
        &from_the_stop(trace::take()),
        &[
            SHELL_LOOK.to_owned(),
            SHELL_LINE.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
        &[
            SHELL_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
    );

    clock.set(after(61));
    scene.sleeps_until(&clock, after(62)).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            UNSETTLED_LINE.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(62)),
        ]
    );

    clock.set(after(62));
    scene.sleeps_until(&clock, after(63)).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(63)),
        ]
    );

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            sent(To::Group, Signal::Kill),
            GRACE_LINE.to_owned(),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );
    assert_eq!(scene.records(), TWO);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.ended_at, after(70));
}

/// GW12, GE4: the look at the group fails first and is logged; when the look at the shell
/// fails later in the same stop, its line is written too, once.
#[tokio::test(flavor = "local")]
async fn the_line_of_the_shell_is_written_in_a_stop_that_logged_the_line_of_the_group() {
    trace::start();
    let clock = manual_clock();
    let mut scene = Script {
        ends_on: EndsOn::Terminate,
        look: Look::FailsFrom(after(62)),
        group: Group::CannotTell(unsettled),
        ..Script::with_limits()
    }
    .start(&clock);

    clock.set(after(60));
    scene.sleeps_until(&clock, after(61)).await;
    assert_first_looks(
        &from_the_stop(trace::take()),
        &[
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            UNSETTLED_LINE.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
        &[
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(61)),
        ],
    );

    clock.set(after(61));
    scene.sleeps_until(&clock, after(62)).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            GROUP_LOOK.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(62)),
        ]
    );

    clock.set(after(62));
    scene.sleeps_until(&clock, after(63)).await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            SHELL_LINE.to_owned(),
            trace::NOW.to_owned(),
            trace::sleep(after(63)),
        ]
    );

    clock.set(after(70));
    let result = scene.result().await;
    assert_eq!(
        trace::take(),
        [
            SHELL_LOOK.to_owned(),
            trace::NOW.to_owned(),
            sent(To::Group, Signal::Kill),
            sent(To::Process, Signal::Kill),
            GRACE_LINE.to_owned(),
            SHELL_LOOK.to_owned(),
            COLLECT.to_owned(),
            trace::NOW.to_owned(),
        ]
    );
    assert_eq!(scene.records(), THREE);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.ended_at, after(70));
}
