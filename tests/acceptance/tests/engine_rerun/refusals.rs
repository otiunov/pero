//! The cases 9 to 20: the refusals of a rerun and the bases that are accepted
//! (specification, 5.1 and 5.2).
//!
//! For every refusal here: nothing was written, `is_alive` was never asked, and no gate was
//! asked. The engine has the recording gate in the mode *at once*, so a request to the gate
//! would stand in the list of events.

use std::fs;
use std::path::Path;

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_engine::RerunError;
use pero_state::{FileStore, RunStore};

use crate::kit::{Adopting, Kit, KitGate, remove_file, write_file};
use crate::rig::{
    Base, assert_steps, base, base_id, base_of_case_1, not_run, not_run_cancelled,
    refused_and_nothing_written, rerun,
};
use crate::support::{CHAIN, demo, key, space, step_id, w};

/// The engine of a refusal: the recording gate in the mode *at once*.
fn gated(kit: &Kit) -> Adopting<KitGate, FileStore> {
    kit.engine_gated(&kit.gate_at_once())
}

/// `rerun(B, x)`, which is refused: nothing was written, and `is_alive` was never asked.
async fn refusal(kit: &Kit, base: &RunRef, x: &str) -> RerunError {
    let error = refused_and_nothing_written(kit, &gated(kit), base, x).await;
    assert_eq!(kit.launcher.all_questions(), 0);
    error
}

/// Bytes that are no JSON.
const NO_JSON: &[u8] = b"this is no JSON";

// ------------------------------------------------------------------ cases 9 to 13

#[tokio::test(flavor = "local")]
async fn case_09_a_run_of_a_space_that_is_not_known() {
    let kit = Kit::accepted(CHAIN).await;
    let other = RunRef {
        space: space("other"),
        workflow: w(),
        run_id: base_id(60),
    };

    let error = refusal(&kit, &other, "b").await;

    assert!(
        matches!(&error, RerunError::UnknownSpace { space: named } if *named == space("other")),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_10_no_accepted_version() {
    let kit = Kit::bare();
    let base = base_of_case_1(&kit).seed(&kit).await;

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(
            &error,
            RerunError::NoWorkflow { space, workflow } if *space == demo() && *workflow == w()
        ),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "the workflow w has no accepted version in the space demo"
    );
}

#[tokio::test(flavor = "local")]
async fn case_11_an_accepted_workflow_that_does_not_read() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    kit.fx.store.fail_accepted("/gone");

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(
            &error,
            RerunError::ReadWorkflow { space, workflow, .. }
                if *space == demo() && *workflow == w()
        ),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_12_a_run_that_never_was() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base(60);

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(&error, RerunError::NoRun { run } if *run == base),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the workflow w of the space demo has no run {}",
            base.run_id
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_13_a_run_that_the_cleanup_has_moved_aside() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    // The name that 113 PR3 gives a run that is moved aside: `.<run id>.removed` in the
    // same folder.
    let folder = kit.fx.store.run_files(&base).dir;
    let Some(parent) = Path::new(&folder).parent() else {
        panic!("the run folder {folder} has no parent");
    };
    let parked = parent.join(format!(".{}.removed", base.run_id));
    if let Err(error) = fs::rename(&folder, &parked) {
        panic!("cannot move the run folder {folder} aside: {error}");
    }

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(&error, RerunError::NoRun { run } if *run == base),
        "{error:?}"
    );
}

// ------------------------------------------------------------------ case 14

/// The answer of case 14: `NoStep` with `w` and `x`, and its text.
fn assert_no_step(error: &RerunError) {
    assert!(
        matches!(
            error,
            RerunError::NoStep { workflow, step } if *workflow == w() && *step == step_id("x")
        ),
        "{error:?}"
    );
    assert_eq!(error.to_string(), "the workflow w has no step x");
}

#[tokio::test(flavor = "local")]
async fn case_14_a_step_that_the_workflow_does_not_have() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;

    let error = refusal(&kit, &base, "x").await;

    assert_no_step(&error);
}

#[tokio::test(flavor = "local")]
async fn case_14_a_step_that_the_workflow_does_not_have_and_a_base_that_runs() {
    let kit = Kit::accepted(CHAIN).await;
    // The base of case 1 with the run status `running`.
    let base = Base::new(60, CHAIN, RunStatus::Running)
        .states(vec![
            kit.success("a", 1),
            kit.failed("b", 1),
            not_run("c", "b"),
        ])
        .seed(&kit)
        .await;

    let error = refusal(&kit, &base, "x").await;

    assert_no_step(&error);
}

// ------------------------------------------------------------------ case 15

/// A form of case 15: the base of `CHAIN` with this status, which is not finished.
async fn a_base_that_is_not_finished(status: RunStatus) {
    let kit = Kit::accepted(CHAIN).await;
    let base = Base::new(60, CHAIN, status).seed(&kit).await;

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(
            &error,
            RerunError::NotFinished { run, status: found } if *run == base && *found == status
        ),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the run {} of the workflow w is not finished and cannot be the base of a rerun",
            base.run_id
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_15_a_base_that_is_queued() {
    a_base_that_is_not_finished(RunStatus::Queued).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_a_base_that_is_running() {
    a_base_that_is_not_finished(RunStatus::Running).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_a_base_that_needs_attention() {
    a_base_that_is_not_finished(RunStatus::NeedsAttention).await;
}

// ------------------------------------------------------------------ cases 16 and 17

#[tokio::test(flavor = "local")]
async fn case_16_a_cancelled_run_is_a_base() {
    let kit = Kit::accepted(CHAIN).await;
    let base = Base::new(60, CHAIN, RunStatus::Cancelled)
        .states(vec![
            kit.success("a", 1),
            not_run_cancelled("b"),
            not_run_cancelled("c"),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_17_a_base_without_a_context() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    remove_file(&kit.fx.store.run_files(&base).context_file);

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(&error, RerunError::NoContext { run } if *run == base),
        "{error:?}"
    );
}

// ------------------------------------------------------------------ case 18

/// A form of case 18: the base of case 1, with bytes that are no JSON in the document that
/// `broken` names.
async fn a_document_of_the_base_that_does_not_read(broken: impl FnOnce(&Kit, &RunRef) -> String) {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    write_file(&broken(&kit, &base), NO_JSON);

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(&error, RerunError::ReadBase { run, .. } if *run == base),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_18_a_run_state_of_the_base_that_does_not_read() {
    a_document_of_the_base_that_does_not_read(|kit, base| kit.run_json(base)).await;
}

#[tokio::test(flavor = "local")]
async fn case_18_a_context_of_the_base_that_does_not_read() {
    a_document_of_the_base_that_does_not_read(|kit, base| {
        kit.fx.store.run_files(base).context_file
    })
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_18_a_step_state_of_the_base_that_does_not_read() {
    a_document_of_the_base_that_does_not_read(|kit, base| {
        let step = kit.fx.store.step_files(base, &key("a"));
        format!("{}/state.json", step.dir)
    })
    .await;
}

// ------------------------------------------------------------------ cases 19 and 20

#[tokio::test(flavor = "local")]
async fn case_19_a_base_with_the_largest_run_attempt() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit)
        .context(|context| context.run_attempt = u32::MAX)
        .seed(&kit)
        .await;

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(&error, RerunError::LastAttempt { run } if *run == base),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the run {} of the workflow w has the largest run attempt and cannot be the base of a rerun",
            base.run_id
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_20_no_run_is_answered_before_no_step() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base(60);

    let error = refusal(&kit, &base, "x").await;

    assert!(
        matches!(&error, RerunError::NoRun { run } if *run == base),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_20_not_finished_is_answered_before_the_largest_run_attempt() {
    let kit = Kit::accepted(CHAIN).await;
    let base = Base::new(60, CHAIN, RunStatus::Running)
        .context(|context| context.run_attempt = u32::MAX)
        .seed(&kit)
        .await;

    let error = refusal(&kit, &base, "b").await;

    assert!(
        matches!(
            &error,
            RerunError::NotFinished { run, status: RunStatus::Running } if *run == base
        ),
        "{error:?}"
    );
}
