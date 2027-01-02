//! The cases 56, 57 and 59: more of the base and of the engine (specification, BA3, BA7,
//! RR7 and 5.8).

use std::rc::Rc;

use pero_contracts::state::{RunStatus, StepStatus};
use pero_engine::{AdoptError, CheckVerdict};
use pero_state::RunStore;

use crate::check_kit::{CHK2, Instruction, Scripted, req};
use crate::kit::{Kit, adopt_of, write_file};
use crate::rig::{Base, assert_steps, base_id, base_of_case_1, rerun, reused};
use crate::support::{CHAIN, assert_status, ended, rid_ref};

#[tokio::test(flavor = "local")]
async fn case_56_the_workflow_copy_and_the_end_of_the_base_are_not_looked_at() {
    let kit = Kit::accepted(CHAIN).await;
    // The run state of the base has no `ended_at`.
    let base = base_of_case_1(&kit).without_end().seed(&kit).await;
    assert_eq!(kit.fx.stored_run(&base).await.ended_at, None);
    // Bytes that are no workflow in the workflow copy of the base.
    let copy = format!("{}/workflow.yaml", kit.fx.store.run_files(&base).dir);
    write_file(&copy, b"this is no workflow\n");
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_the_engine_holds_the_new_run_from_its_creation() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    let answer = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(answer, Err(AdoptError::Held { .. })), "{answer:?}");

    // The run goes on.
    kit.ends("b", 1, 0).await;
    kit.ends("c", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_59_a_rerun_on_an_engine_with_a_gate_a_history_and_a_checker() {
    let kit = Kit::accepted(CHK2).await;
    let base = Base::new(60, CHK2, RunStatus::Failed)
        .states(vec![kit.success("a", 1), kit.failed("b", 1)])
        .seed(&kit)
        .await;
    // The engine with all three: the gate of the kit that grants at once, the `FileStore`
    // of the fixture as the history, and the scripted checker of task 205 (TR4).
    let checker = Scripted::new(&kit.fx, vec![Instruction::Answer(CheckVerdict::Passed)]);
    let engine = kit
        .engine_gated(&kit.gate_at_once())
        .with_checker(Rc::clone(&checker));

    let run = rerun(&engine, &base, "b").await;
    kit.ends("b", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(kit.stored("a").await, reused("a", &base_id(60)));
    assert_eq!(kit.stored("b").await.status, StepStatus::Success);
    assert_eq!(kit.fx.count("start a"), 0);
    // The checker was asked once, for `b`, with its own output folder in the new run, its
    // working directory and its `check`; it was never asked for `a`.
    assert_eq!(checker.requests(), vec![req(&kit.fx, "b")]);
}
