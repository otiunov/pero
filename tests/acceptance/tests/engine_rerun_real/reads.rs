//! Case 58: a real command reads a file of a reused step through the link of the new run
//! (specification, LK1, LK5 and NR8). Every command ends by itself at once.

use std::fs;
use std::path::Path;

use pero_acceptance::{t0, within};
use pero_contracts::Duration;
use pero_contracts::state::{Actor, RunStatus, StepStatus};
use pero_engine::Rerun;
use pero_state::RunStore;

use crate::support::{Real, key, rid_ref, step_id};

/// `READS` of the test cases: `a` writes a file into its output folder, and `b`, which needs
/// `a`, copies that file from the inputs of its run into its own output folder.
const READS: &str = "steps:\n  - id: a\n    run: 'echo made > \"$PERO_OUTPUT_DIR/made.txt\"'\n  - id: b\n    needs: [a]\n    run: 'cat \"$PERO_INPUTS_DIR/a/output/made.txt\" > \"$PERO_OUTPUT_DIR/copy.txt\"'\n";

#[tokio::test(flavor = "local")]
async fn case_58_a_real_command_reads_a_file_of_a_reused_step() {
    let real = Real::new(READS).await;
    // The base is a real run of the engine: the run `RID`, which ends `success`.
    match real.run_to_its_end().await {
        Ok(status) => assert_eq!(status, RunStatus::Success, "the status of the base"),
        Err(error) => panic!("the base ended with an error: {error:?}"),
    }
    let base = rid_ref();

    // The clock of the engine is set to T0 + 1 s, so the new run gets another id.
    let Some(later) = t0().checked_add(Duration::from_secs(1)) else {
        panic!("T0 + 1 s is no timestamp");
    };
    real.clock.set(later);
    let engine = real.engine();
    let alice = Actor::User {
        name: "alice".to_owned(),
    };
    let rerun = Rerun::new(base.clone(), step_id("b"), alice, 7);
    let run = match within("the answer of rerun", engine.rerun(rerun)).await {
        Ok(run) => run,
        Err(error) => panic!("rerun failed: {error:?}"),
    };
    let new = run.run_ref();
    assert_ne!(new.run_id, base.run_id);
    match within("the end of the new run", run.end()).await {
        Ok(status) => assert_eq!(status, RunStatus::Success, "the status of the new run"),
        Err(error) => panic!("the new run ended with an error: {error:?}"),
    }

    // The state of `a` in the new run is `reused` from `RID`, with no attempt.
    let a_key = key("a");
    let read = real.store.step_state(&new, &a_key);
    let a = match within("the state of the reused step", read).await {
        Ok(Some(state)) => state,
        other => panic!("the store has no state of the step a of the new run: {other:?}"),
    };
    assert_eq!(a.status, StepStatus::Reused);
    assert_eq!(a.reused_from, Some(base.run_id.clone()));
    assert!(a.attempts.is_empty(), "{a:?}");

    // `OUT(new, a)` is a symbolic link, and LK1 gives its text: `OUT(RID, a)`.
    let place = real.store.step_files(&new, &a_key).output_dir;
    let is_link = match fs::symlink_metadata(&place) {
        Ok(found) => found.file_type().is_symlink(),
        Err(error) => panic!("cannot look at {place}: {error}"),
    };
    assert!(is_link, "{place} is no symbolic link");
    match fs::read_link(&place) {
        Ok(target) => assert_eq!(
            target,
            Path::new(&real.store.step_files(&base, &a_key).output_dir)
        ),
        Err(error) => panic!("cannot read the link {place}: {error}"),
    }

    // The real command read the file of the reused step through `PERO_INPUTS_DIR`.
    let copy = format!(
        "{}/copy.txt",
        real.store.step_files(&new, &key("b")).output_dir
    );
    match fs::read(&copy) {
        Ok(bytes) => assert_eq!(bytes, b"made\n"),
        Err(error) => panic!("cannot read the file {copy}: {error}"),
    }
}
