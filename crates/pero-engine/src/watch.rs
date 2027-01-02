//! The watch of an attempt that an earlier daemon left open, and the two rules that decide
//! about a lost attempt: the time after which an attempt nobody can ask about is lost, and
//! whether the daemon starts a step again after a loss.
//!
//! A watch is a loop inside the run task: a look at the result, a question about the
//! wrapper, one sleep of the clock. It holds no thread, no task and no handle of a process.

use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::{Attempt, FailureReason, ProcessRef, StepKey, StepResult};
use pero_contracts::{Duration, SharedClock};
use pero_state::{ReadStateError, RunStore};

use crate::environment::error_line;
use crate::launch::StepLauncher;

/// How long the engine waits between two looks at an attempt that it watches.
pub const WATCH_POLL: Duration = Duration::from_secs(2);

/// The room that the time rule adds to the timeout, the grace and the log drain: for the
/// last look of the wrapper at the process group and for the write of the result.
pub const LOST_ROOM: Duration = Duration::from_secs(5);

/// After how long an open attempt without a process and without a result is lost:
/// `timeout` + `grace` + `pero_wrapper::LOG_DRAIN` + `LOST_ROOM`, in whole seconds, and
/// `u64::MAX` seconds when the sum is larger.
pub fn lost_after(timeout: Duration, grace: Duration) -> Duration {
    let secs = timeout
        .as_secs()
        .saturating_add(grace.as_secs())
        .saturating_add(pero_wrapper::LOG_DRAIN.as_secs())
        .saturating_add(LOST_ROOM.as_secs());
    Duration::from_secs(secs)
}

/// How many waits of `WATCH_POLL` the time rule lets pass for such an attempt: the seconds
/// of `lost_after(timeout, grace)` divided by the seconds of `WATCH_POLL`, rounded up.
pub fn waits_until_lost(timeout: Duration, grace: Duration) -> u64 {
    lost_after(timeout, grace)
        .as_secs()
        .div_ceil(WATCH_POLL.as_secs())
}

/// Whether the daemon starts a step again after an attempt of it was lost. `earlier` are
/// the attempts of the step before the lost one, oldest first; `certain` says that the
/// loss is certain: the wrapper is known to have ended.
pub fn restart_after_loss(earlier: &[Attempt], safe_to_restart: bool, certain: bool) -> bool {
    safe_to_restart
        && certain
        && earlier
            .last()
            .is_none_or(|before| before.reason != Some(FailureReason::Lost))
}

/// Whether a look of a watch found a result: the answer of `RunStore::step_result` says
/// that the file is there, whether or not it reads. A refusal of the storage says nothing
/// about a result, and neither do the two answers that are for the workflow copy.
pub(crate) fn finds_result(read: &Result<Option<StepResult>, ReadStateError>) -> bool {
    match read {
        Ok(Some(_))
        | Err(ReadStateError::Document { .. })
        | Err(ReadStateError::Misplaced { .. }) => true,
        Ok(None)
        | Err(ReadStateError::Storage(_))
        | Err(ReadStateError::CopyMissing { .. })
        | Err(ReadStateError::CopyHash { .. }) => false,
    }
}

/// Why a watch ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WatchEnd {
    /// A look found a result.
    Result,
    /// The system says that the wrapper is gone.
    Gone,
    /// The time rule: the process could not be asked for as many waits as the rule names.
    TimeUp,
    /// The process cannot be asked and no time is known for the command.
    NotKnown,
}

impl WatchEnd {
    /// Whether a loss that follows this end is certain: the wrapper has ended. A count of
    /// waits says nothing certain about a wrapper, and neither does an attempt of which
    /// nothing is known.
    pub(crate) fn is_certain(self) -> bool {
        match self {
            WatchEnd::Result | WatchEnd::Gone => true,
            WatchEnd::TimeUp | WatchEnd::NotKnown => false,
        }
    }
}

/// The count of the time rule for one watch: the waits that have completed since the first
/// look that could not ask a process.
#[derive(Debug)]
pub(crate) struct TimeRule {
    /// `waits_until_lost` of the command; `None` when no timeout is known for it.
    limit: Option<u64>,
    /// Whether a blind look has been made.
    counting: bool,
    waits: u64,
}

impl TimeRule {
    pub(crate) fn new(limit: Option<u64>) -> TimeRule {
        TimeRule {
            limit,
            counting: false,
            waits: 0,
        }
    }

    /// A look that could not ask a process. The answer is the end of the watch, when this
    /// look ends it. The first such look never ends a watch that has a time.
    pub(crate) fn blind_look(&mut self) -> Option<WatchEnd> {
        let Some(limit) = self.limit else {
            return Some(WatchEnd::NotKnown);
        };
        if self.counting && self.waits >= limit {
            return Some(WatchEnd::TimeUp);
        }
        self.counting = true;
        None
    }

    /// One wait of the watch has completed.
    pub(crate) fn waited(&mut self) {
        if self.counting {
            self.waits = self.waits.saturating_add(1);
        }
    }
}

/// One attempt that the run task watches or settles.
pub(crate) struct Watch<S, L> {
    pub(crate) store: Rc<S>,
    pub(crate) launcher: Rc<L>,
    pub(crate) clock: SharedClock,
    pub(crate) run: RunRef,
    pub(crate) key: StepKey,
    /// The number of the attempt.
    pub(crate) number: u32,
    /// The wrapper process that the state of the attempt names.
    pub(crate) process: Option<ProcessRef>,
    /// `waits_until_lost` with the times of the command; `None` when no timeout is known.
    pub(crate) limit: Option<u64>,
}

impl<S: RunStore, L: StepLauncher> Watch<S, L> {
    /// Watches an open attempt until a look finds a result, the wrapper is gone, or the
    /// time is up.
    pub(crate) async fn watch(self) -> WatchEnd {
        self.look_until_ended(true).await
    }

    /// Waits until the wrapper of an attempt that was recorded as lost is gone or its time
    /// is up. No result is read: the record stays as it is. The answer says which of the
    /// two it was: only `Gone` says that the wrapper has ended.
    pub(crate) async fn settle(self) -> WatchEnd {
        self.look_until_ended(false).await
    }

    async fn look_until_ended(self, reads: bool) -> WatchEnd {
        let mut rule = TimeRule::new(self.limit);
        let mut storage_logged = false;
        let mut liveness_logged = false;
        loop {
            if reads {
                let read = self
                    .store
                    .step_result(&self.run, &self.key, self.number)
                    .await;
                if finds_result(&read) {
                    return WatchEnd::Result;
                }
                if let Err(error) = &read
                    && !storage_logged
                {
                    storage_logged = true;
                    log::warn!(
                        "run {} of the workflow {} in the space {}, step {}, attempt {}: the storage refused the read of the result, the attempt is watched on: {}",
                        self.run.run_id,
                        self.run.workflow,
                        self.run.space,
                        self.key,
                        self.number,
                        error_line(error)
                    );
                }
            }

            let blind = match &self.process {
                None => true,
                Some(process) => match self.launcher.is_alive(process) {
                    Ok(false) => return WatchEnd::Gone,
                    Ok(true) => false,
                    Err(error) => {
                        if !liveness_logged {
                            liveness_logged = true;
                            log::warn!(
                                "run {} of the workflow {} in the space {}, step {}, attempt {}: cannot tell whether the wrapper still runs: {}",
                                self.run.run_id,
                                self.run.workflow,
                                self.run.space,
                                self.key,
                                self.number,
                                error_line(&error)
                            );
                        }
                        true
                    }
                },
            };
            if blind && let Some(end) = rule.blind_look() {
                return end;
            }

            // The one sleep of a watch. The time rule counts these waits and never
            // compares two readings of the clock.
            self.clock.sleep(WATCH_POLL).await;
            rule.waited();
        }
    }
}

#[cfg(test)]
mod tests {
    use pero_contracts::ContentHash;
    use pero_contracts::state::StateFile;
    use pero_state::StorageError;

    use super::*;
    use crate::attempt::open;
    use crate::tests::support::{at, key, rid, t0};

    fn secs(secs: u64) -> Duration {
        Duration::from_secs(secs)
    }

    /// Case 49.
    #[test]
    fn case_49_lost_after_and_waits_until_lost_at_their_edges() {
        assert_eq!(WATCH_POLL, secs(2));
        assert_eq!(LOST_ROOM, secs(5));
        assert_eq!(lost_after(secs(60), secs(60)), secs(126));
        assert_eq!(waits_until_lost(secs(60), secs(60)), 63);
        assert_eq!(lost_after(secs(0), secs(0)), secs(6));
        assert_eq!(waits_until_lost(secs(0), secs(0)), 3);
        // An odd sum is rounded up.
        assert_eq!(lost_after(secs(1), secs(0)), secs(7));
        assert_eq!(waits_until_lost(secs(1), secs(0)), 4);
        assert_eq!(waits_until_lost(secs(10), secs(4)), 10);

        let half = u64::MAX.div_ceil(2);
        for (timeout, grace) in [
            (u64::MAX, 60),
            (u64::MAX - 3, 0),
            (u64::MAX - 6, 0),
            (0, u64::MAX),
            (u64::MAX, u64::MAX),
            (u64::MAX / 2, u64::MAX / 2),
        ] {
            assert_eq!(lost_after(secs(timeout), secs(grace)), secs(u64::MAX));
            assert_eq!(waits_until_lost(secs(timeout), secs(grace)), half);
        }
        // The largest sum that still fits.
        assert_eq!(lost_after(secs(u64::MAX - 7), secs(0)), secs(u64::MAX - 1));
        assert_eq!(waits_until_lost(secs(u64::MAX - 7), secs(0)), half - 1);
    }

    fn ended(reason: Option<FailureReason>) -> Attempt {
        let mut attempt = open(1, t0());
        attempt.ended_at = Some(at(1));
        attempt.reason = reason;
        attempt
    }

    /// Case 50.
    #[test]
    fn case_50_restart_after_loss_for_every_input() {
        let reasons = [
            Some(FailureReason::Lost),
            Some(FailureReason::ExitCode),
            Some(FailureReason::Timeout),
            None,
        ];
        let mut lists: Vec<Vec<Attempt>> = vec![Vec::new()];
        let mut longer = lists.clone();
        for _ in 0..3 {
            longer = longer
                .iter()
                .flat_map(|list| {
                    reasons.iter().map(|reason| {
                        let mut list = list.clone();
                        list.push(ended(*reason));
                        list
                    })
                })
                .collect();
            lists.extend(longer.iter().cloned());
        }
        assert_eq!(lists.len(), 1 + 4 + 16 + 64);
        for earlier in &lists {
            let last_lost = earlier
                .last()
                .is_some_and(|before| before.reason == Some(FailureReason::Lost));
            for safe in [false, true] {
                for certain in [false, true] {
                    assert_eq!(
                        restart_after_loss(earlier, safe, certain),
                        safe && certain && !last_lost,
                        "{earlier:?} {safe} {certain}"
                    );
                }
            }
        }
    }

    /// Case 53a.
    #[test]
    fn case_53a_what_a_look_found() {
        let result = StepResult {
            format: StepResult::FORMAT,
            run_id: rid().run_id,
            step: key("a"),
            attempt: 1,
            started_at: t0(),
            ended_at: at(1),
            exit: pero_contracts::state::Exit::Exited { code: 0 },
            stop: None,
            log_stop: None,
        };
        assert!(finds_result(&Ok(Some(result))));
        let unreadable = StepResult::from_json(b"{").unwrap_err();
        assert!(finds_result(&Err(ReadStateError::Document {
            path: "result.json".to_owned(),
            source: unreadable,
        })));
        assert!(finds_result(&Err(ReadStateError::Misplaced {
            path: "result.json".to_owned(),
            kind: StepResult::KIND,
        })));

        assert!(!finds_result(&Ok(None)));
        let refused = StorageError::Read {
            path: "result.json".to_owned(),
            source: std::io::Error::other("refused"),
        };
        assert!(!finds_result(&Err(ReadStateError::Storage(refused))));
        assert!(!finds_result(&Err(ReadStateError::CopyMissing {
            path: "workflow.yaml".to_owned(),
        })));
        assert!(!finds_result(&Err(ReadStateError::CopyHash {
            path: "workflow.yaml".to_owned(),
            expected: ContentHash::of(b"a"),
            found: ContentHash::of(b"b"),
        })));
    }

    /// WA4: the count begins at the first blind look, a look that is not blind does not set
    /// it back, and the first blind look never ends the watch.
    #[test]
    fn the_time_rule_counts_the_waits_from_the_first_blind_look() {
        let mut rule = TimeRule::new(Some(3));
        // Waits before the first blind look are not counted.
        rule.waited();
        rule.waited();
        rule.waited();
        rule.waited();
        assert_eq!(rule.blind_look(), None);
        rule.waited();
        assert_eq!(rule.blind_look(), None);
        rule.waited();
        // A look that found the process alive is no call at all: the count goes on.
        rule.waited();
        assert_eq!(rule.blind_look(), Some(WatchEnd::TimeUp));

        let mut rule = TimeRule::new(Some(3));
        assert_eq!(rule.blind_look(), None);
        rule.waited();
        rule.waited();
        assert_eq!(rule.blind_look(), None);
        rule.waited();
        assert_eq!(rule.blind_look(), Some(WatchEnd::TimeUp));

        // A limit of no wait at all still lets the first blind look pass.
        let mut rule = TimeRule::new(Some(0));
        assert_eq!(rule.blind_look(), None);
        assert_eq!(rule.blind_look(), Some(WatchEnd::TimeUp));
    }

    /// WA5: without a time nothing is counted.
    #[test]
    fn a_blind_look_without_a_time_ends_the_watch_not_known() {
        let mut rule = TimeRule::new(None);
        assert_eq!(rule.blind_look(), Some(WatchEnd::NotKnown));
    }

    /// LS1: what is certain.
    #[test]
    fn only_a_result_and_a_wrapper_that_is_gone_make_a_loss_certain() {
        assert!(WatchEnd::Result.is_certain());
        assert!(WatchEnd::Gone.is_certain());
        assert!(!WatchEnd::TimeUp.is_certain());
        assert!(!WatchEnd::NotKnown.is_certain());
    }
}
