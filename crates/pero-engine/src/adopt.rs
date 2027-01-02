//! The adoption of a run after a restart: the engine takes a run that has a marker and
//! gives it a run task again, from the documents of the run alone.
//!
//! `adopt` reads and the run task writes: until it answers, `adopt` has asked no gate, no
//! provider, no launcher and no history, and has written nothing but the one state of a
//! run that it found finished. The workflow of an adopted run is the copy in its folder,
//! and its source root, variables and parameters are those of its context; the accepted
//! record of the workflow is not read.
//!
//! A run that is found with a cancel request is adopted like every other, and its run task
//! cancels it from its first turn. The one exception to the first paragraph is such a run
//! whose workflow copy or step states cannot be taken up: `adopt` gives it up, which asks
//! the processes of its step states to stop and writes the run state as cancelled.

use pero_config::SecretProvider;
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{RunStatus, StepKey, StepState, StepStatus};
use pero_contracts::workflow::Workflow;
use pero_state::{HistoryStore, RunStore, Take, WorkflowStore};

use crate::cancel::Documents;
use crate::checker::ResultChecker;
use crate::engine::{Engine, StartedRun};
use crate::error::AdoptError;
use crate::gate::Gate;
use crate::held::{Hold, has_cancel_request};
use crate::launch::StepLauncher;
use crate::run::Plan;

/// What `Engine::adopt` did.
#[derive(Debug)]
pub enum Adoption {
    /// The run has a run task again.
    Driven(StartedRun),
    /// The run was found finished with its marker still there. The engine wrote the state
    /// again, and the store removed the marker. It is also the answer, with `cancelled`,
    /// for a run with a cancel request whose workflow copy or step states could not be
    /// taken up: the engine gave the run up and wrote it as cancelled.
    Finished(RunStatus),
    /// The run has no marker: it is finished, or it never existed.
    NotActive,
    /// The marker was left by a creation that did not complete, and the store removed it.
    Leftover,
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Takes a run that has a marker and drives it again from its documents. Must be
    /// called on the local runtime.
    ///
    /// When this returns `Ok(Adoption::Driven(_))`, the run task has done nothing yet.
    /// After an error the run keeps its marker and this engine does not hold it; a later
    /// call starts from the beginning.
    pub async fn adopt(&self, run: &RunRef) -> Result<Adoption, AdoptError> {
        // The note in the list goes away with `hold`, at every answer but `Driven`.
        let Some(hold) = Hold::take(&self.held, run) else {
            return Err(AdoptError::Held { run: run.clone() });
        };

        match self.store.take_run(run).await {
            Ok(Take::Taken | Take::Owned) => {}
            Ok(Take::NotActive) => return Ok(Adoption::NotActive),
            Ok(Take::Leftover) => return Ok(Adoption::Leftover),
            Err(source) => {
                return Err(AdoptError::Take {
                    run: run.clone(),
                    source: Box::new(source),
                });
            }
        }

        let read = |source| AdoptError::Read {
            run: run.clone(),
            source: Box::new(source),
        };
        let Some(state) = self.store.run_state(run).await.map_err(read)? else {
            return Err(AdoptError::NoRunState { run: run.clone() });
        };

        // A finished run loses its marker whatever else is wrong with it: nothing more is
        // read, and its space need not be configured.
        if matches!(
            state.status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        ) {
            return match self.store.write_run_state(&state).await {
                Ok(()) => Ok(Adoption::Finished(state.status)),
                Err(source) => Err(AdoptError::Write {
                    run: run.clone(),
                    source: Box::new(source),
                }),
            };
        }

        // A run with a cancel request is adopted also when its space is not configured:
        // its run task cancels it and needs nothing of the space.
        let requested = has_cancel_request(&state);
        if !requested && self.spaces.get(&run.space).is_none() {
            return Err(AdoptError::UnknownSpace { run: run.clone() });
        }

        let Some(context) = self.store.run_context(run).await.map_err(read)? else {
            return Err(AdoptError::NoContext { run: run.clone() });
        };

        let (workflow, steps, entries) = if requested {
            // Such a run is never refused for its workflow copy or its step states: what
            // cannot be taken up is given up, so that the run does not keep its marker.
            match self.documents(run, &context).await {
                Documents::Usable {
                    workflow,
                    steps,
                    entries,
                } => (*workflow, steps, entries),
                Documents::Unusable { reason, states } => {
                    return match self.give_up(run, state, &states, &reason).await {
                        Ok(_) => Ok(Adoption::Finished(RunStatus::Cancelled)),
                        Err(source) => Err(AdoptError::Write {
                            run: run.clone(),
                            source: Box::new(source),
                        }),
                    };
                }
            }
        } else {
            let bytes = self.store.workflow_copy(&context).await.map_err(read)?;
            let workflow = match pero_workflow::check_bytes(&bytes).result {
                Ok(workflow) => workflow,
                Err(source) => {
                    return Err(AdoptError::Workflow {
                        run: run.clone(),
                        source: Box::new(source),
                    });
                }
            };

            let states = self.store.step_states(run).await.map_err(read)?;
            if let Some(step) = first_unusable(&workflow, &states) {
                return Err(AdoptError::StepState {
                    run: run.clone(),
                    step,
                });
            }
            let (steps, entries) = sorted(&workflow, states);
            (workflow, steps, entries)
        };

        log::info!(
            "run {} of the workflow {} in the space {}: adopted, found as {}",
            run.run_id,
            run.workflow,
            run.space,
            state.status
        );
        let summary = RunSummary::new(&state, &context);
        let plan = Plan {
            run: run.clone(),
            workflow,
            context,
            state,
            steps,
            entries,
        };
        let task = self.spawn(plan, Some(hold), None);
        Ok(Adoption::Driven(StartedRun { summary, task }))
    }
}

/// Whether a state is one that the engine writes: `running` exactly when its last attempt
/// is open.
fn can_be_taken_up(state: &StepState) -> bool {
    let open = state
        .attempts
        .last()
        .is_some_and(|attempt| attempt.ended_at.is_none());
    open == (state.status == StepStatus::Running)
}

/// The first command whose state cannot be taken up: the steps of the workflow in the
/// order of the file, then the entries in the order of their keys. A step of the workflow
/// needs a state. A state of a step that the workflow does not have is not looked at.
pub(crate) fn first_unusable(workflow: &Workflow, states: &[StepState]) -> Option<StepKey> {
    for step in &workflow.steps {
        let key = StepKey::Step(step.id.clone());
        match states.iter().find(|state| state.step == key) {
            Some(state) if can_be_taken_up(state) => {}
            _ => return Some(key),
        }
    }
    states
        .iter()
        .filter(|state| matches!(state.step, StepKey::Entry { .. }) && !can_be_taken_up(state))
        .map(|state| &state.step)
        .min()
        .cloned()
}

/// The states of a run as its run task holds them: those of the steps in the order of the
/// workflow file, and those of the entries in the order of their keys. A state of a step
/// that the workflow does not have is left out: it takes no part in anything.
pub(crate) fn sorted(
    workflow: &Workflow,
    states: Vec<StepState>,
) -> (Vec<StepState>, Vec<StepState>) {
    let mut steps: Vec<(usize, StepState)> = Vec::new();
    let mut entries = Vec::new();
    for state in states {
        match &state.step {
            StepKey::Step(id) => {
                if let Some(place) = workflow.steps.iter().position(|step| step.id == *id) {
                    steps.push((place, state));
                }
            }
            StepKey::Entry { .. } => entries.push(state),
        }
    }
    steps.sort_by_key(|(place, _)| *place);
    entries.sort_by(|one, other| one.step.cmp(&other.step));
    (steps.into_iter().map(|(_, state)| state).collect(), entries)
}

#[cfg(test)]
mod tests {
    use pero_contracts::state::{Actor, RunRequest, RunRequestKind, StateFile};
    use pero_state::{FileStore, NewRun};

    use super::*;
    use crate::attempt::open;
    use crate::tests::support::{Bench, HEAD, at, key, rid, t0};

    fn workflow(body: &str) -> Workflow {
        pero_workflow::check_bytes(format!("{HEAD}{body}").as_bytes())
            .result
            .unwrap()
    }

    const CHAIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c, needs: [b]}\non_success:\n  - {run: echo ok}\nalways:\n  - {run: echo end}\n";

    fn state(x: &str, status: StepStatus) -> StepState {
        StepState {
            format: StepState::FORMAT,
            run_id: rid().run_id,
            step: key(x),
            status,
            not_run: None,
            reused_from: None,
            retry_at: None,
            invocation: None,
            attempts: Vec::new(),
        }
    }

    fn with_open(mut state: StepState) -> StepState {
        state.attempts.push(open(1, t0()));
        state
    }

    fn with_ended(mut state: StepState) -> StepState {
        let mut attempt = open(1, t0());
        attempt.ended_at = Some(at(1));
        attempt.exit_code = Some(0);
        state.attempts.push(attempt);
        state
    }

    /// Case 51: the three refusals.
    #[test]
    fn case_51_the_three_refusals() {
        let workflow = workflow(CHAIN);
        let good = vec![
            with_ended(state("a", StepStatus::Success)),
            with_open(state("b", StepStatus::Running)),
            state("c", StepStatus::Waiting),
        ];
        assert_eq!(first_unusable(&workflow, &good), None);

        // A step of the workflow has no state.
        assert_eq!(first_unusable(&workflow, &good[..2]), Some(key("c")));
        assert_eq!(first_unusable(&workflow, &[]), Some(key("a")));

        // A state is `running` and has no open attempt: none at all, or an ended one.
        let mut states = good.clone();
        states[1] = state("b", StepStatus::Running);
        assert_eq!(first_unusable(&workflow, &states), Some(key("b")));
        states[1] = with_ended(state("b", StepStatus::Running));
        assert_eq!(first_unusable(&workflow, &states), Some(key("b")));

        // A state has an open attempt and another status than `running`.
        for status in [
            StepStatus::Waiting,
            StepStatus::WaitingForRetry,
            StepStatus::Success,
            StepStatus::Failed,
            StepStatus::Lost,
            StepStatus::NotRun,
            StepStatus::Reused,
        ] {
            let mut states = good.clone();
            states[2] = with_open(state("c", status));
            assert_eq!(first_unusable(&workflow, &states), Some(key("c")));
        }
    }

    /// Case 51: the order over steps and entries.
    #[test]
    fn case_51_the_first_in_the_order_of_the_file_and_then_of_the_keys() {
        let workflow = workflow(CHAIN);
        // The states come in another order than the file, and two of them are refused.
        let states = vec![
            state("c", StepStatus::Running),
            with_open(state("always.0", StepStatus::Success)),
            with_open(state("on_success.0", StepStatus::Failed)),
            state("a", StepStatus::Waiting),
        ];
        // `b` has no state, and it stands before `c` in the file.
        assert_eq!(first_unusable(&workflow, &states), Some(key("b")));

        // With every step good, the first entry in the order of the keys is named.
        let mut states = vec![
            with_open(state("on_success.0", StepStatus::Failed)),
            with_open(state("always.0", StepStatus::Success)),
            state("a", StepStatus::Waiting),
            state("b", StepStatus::Waiting),
            state("c", StepStatus::Waiting),
        ];
        let first = key("always.0").min(key("on_success.0"));
        assert_eq!(first_unusable(&workflow, &states), Some(first));

        // An entry is not needed: only a state that is there is checked, also one whose
        // key names no command of the workflow.
        states.clear();
        states.extend([
            state("a", StepStatus::Waiting),
            state("b", StepStatus::Waiting),
            state("c", StepStatus::Waiting),
            with_ended(state("on_failure.7", StepStatus::Success)),
        ]);
        assert_eq!(first_unusable(&workflow, &states), None);
        states.push(state("on_failure.8", StepStatus::Running));
        assert_eq!(
            first_unusable(&workflow, &states),
            Some(key("on_failure.8"))
        );
    }

    /// Case 51: a state of a step that the workflow does not have.
    #[test]
    fn case_51_a_state_of_a_step_that_the_workflow_does_not_have() {
        let workflow = workflow(CHAIN);
        let states = vec![
            state("a", StepStatus::Waiting),
            state("b", StepStatus::Waiting),
            state("c", StepStatus::Waiting),
            // Neither of these could be taken up, and neither is looked at.
            state("zz", StepStatus::Running),
            with_open(state("yy", StepStatus::Lost)),
            with_ended(state("always.0", StepStatus::Success)),
        ];
        assert_eq!(first_unusable(&workflow, &states), None);

        let (steps, entries) = sorted(&workflow, states);
        let keys = |states: &[StepState]| -> Vec<StepKey> {
            states.iter().map(|state| state.step.clone()).collect()
        };
        assert_eq!(keys(&steps), vec![key("a"), key("b"), key("c")]);
        assert_eq!(keys(&entries), vec![key("always.0")]);
    }

    /// The states reach the run task in the order of the file, whatever order the store
    /// gave them in, and the entries in the order of their keys.
    #[test]
    fn the_states_are_sorted_by_the_file_and_the_entries_by_their_keys() {
        let workflow = workflow(CHAIN);
        let states = vec![
            state("on_success.0", StepStatus::Waiting),
            state("c", StepStatus::Waiting),
            state("always.1", StepStatus::Waiting),
            state("a", StepStatus::Waiting),
            state("always.0", StepStatus::Waiting),
            state("b", StepStatus::Waiting),
        ];
        let (steps, entries) = sorted(&workflow, states);
        let keys = |states: &[StepState]| -> Vec<StepKey> {
            states.iter().map(|state| state.step.clone()).collect()
        };
        assert_eq!(keys(&steps), vec![key("a"), key("b"), key("c")]);
        let mut expected = vec![key("on_success.0"), key("always.1"), key("always.0")];
        expected.sort();
        assert_eq!(keys(&entries), expected);
    }

    /// The texts of `AdoptError`: each starts in lower case, has no full stop at the end
    /// and names the run; the value stays small, because every cause is boxed.
    #[test]
    fn the_texts_of_the_adopt_errors_name_the_run() {
        let run = rid();
        let refused = || pero_state::StorageError::Read {
            path: "markers".to_owned(),
            source: std::io::Error::other("refused"),
        };
        let errors = [
            AdoptError::Held { run: run.clone() },
            AdoptError::Take {
                run: run.clone(),
                source: Box::new(refused()),
            },
            AdoptError::UnknownSpace { run: run.clone() },
            AdoptError::Read {
                run: run.clone(),
                source: Box::new(pero_state::ReadStateError::Storage(refused())),
            },
            AdoptError::NoRunState { run: run.clone() },
            AdoptError::NoContext { run: run.clone() },
            AdoptError::StepState {
                run: run.clone(),
                step: key("on_failure.0"),
            },
            AdoptError::Write {
                run: run.clone(),
                source: Box::new(pero_state::WriteStateError::NotOwned { run: run.clone() }),
            },
        ];
        for error in &errors {
            let text = error.to_string();
            assert!(text.contains(run.run_id.to_string().as_str()), "{text}");
            assert!(text.starts_with(char::is_lowercase), "{text}");
            assert!(!text.ends_with('.'), "{text}");
        }
        assert_eq!(
            errors[6].to_string(),
            format!(
                "the state of the step on_failure.0 of the run {} cannot be taken up",
                run.run_id
            )
        );
        assert_eq!(
            errors[2].to_string(),
            format!("the space demo of the run {} is not known", run.run_id)
        );
        assert!(
            size_of::<AdoptError>() <= 128,
            "{}",
            size_of::<AdoptError>()
        );
    }

    /// Case 75 of 204 (AP1, AP5): `adopt` refuses no run for its request. A run with a
    /// cancel request and without a context answers `NoContext`, as a run without the
    /// request does, and keeps its marker: only a run whose run state and context read is
    /// given up.
    #[tokio::test(flavor = "local")]
    async fn case_75_a_run_with_a_cancel_request_and_no_context_answers_no_context() {
        let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n").await;
        let text = format!("{HEAD}steps:\n  - {{id: a, run: echo a}}\n");
        let check = pero_workflow::check_bytes(text.as_bytes());

        // The run as an earlier daemon left it: created and written through a store value
        // of its own, which is dropped, so the store of the bench does not own the run.
        let mut run_state = pero_contracts::state::RunState {
            format: pero_contracts::state::RunState::FORMAT,
            run_id: rid().run_id,
            space: rid().space,
            workflow: rid().workflow,
            status: RunStatus::Queued,
            started_at: t0(),
            ended_at: None,
            requests: Vec::new(),
        };
        let context = pero_contracts::state::RunContext {
            format: pero_contracts::state::RunContext::FORMAT,
            run_id: rid().run_id,
            space: rid().space,
            workflow: rid().workflow,
            workflow_version: 1,
            workflow_hash: check.hash,
            trigger: pero_contracts::state::Trigger::Manual,
            started_by: Actor::Daemon,
            started_at: t0(),
            interval: crate::tests::support::interval(),
            run_attempt: 1,
            params: Default::default(),
            overridden: Default::default(),
            vars: Default::default(),
            source_root: None,
        };
        let seeding = FileStore::new(format!("{}/data", bench.root)).unwrap();
        let new = NewRun {
            state: run_state.clone(),
            context,
            workflow: text.into_bytes(),
            steps: vec![state("a", StepStatus::Waiting)],
        };
        seeding.create_run(&new).await.unwrap();
        run_state.status = RunStatus::Running;
        run_state.requests.push(RunRequest {
            kind: RunRequestKind::Cancel,
            by: Actor::Daemon,
            at: at(50),
        });
        seeding.write_run_state(&run_state).await.unwrap();
        drop(seeding);
        std::fs::remove_file(bench.files.run_files(&rid()).context_file).unwrap();

        let engine = bench.engine();
        let answer = engine.adopt(&rid()).await;
        assert!(
            matches!(answer, Err(AdoptError::NoContext { .. })),
            "{answer:?}"
        );
        // AD11: the run keeps its marker, nothing was written, and the engine does not
        // hold it. The request is as it was found: no second one.
        assert_eq!(bench.files_active().await, vec![rid()]);
        assert!(bench.events.names().is_empty());
        assert!(!engine.held.holds(&rid()));
        assert_eq!(bench.run().await.requests.len(), 1);

        // Without the request the same run answers `NoContext`.
        run_state.requests.clear();
        bench.files.write_run_state(&run_state).await.unwrap();
        let answer = engine.adopt(&rid()).await;
        assert!(
            matches!(answer, Err(AdoptError::NoContext { .. })),
            "{answer:?}"
        );
        assert!(!engine.held.holds(&rid()));
    }
}
