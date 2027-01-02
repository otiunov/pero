//! Case 57: on a runtime.

use pero_contracts::state::RunStatus;

use crate::general::seven_requests;
use crate::list::walk;
use crate::log::end_search_attempts;
use crate::support::{BOB, Scene};
use crate::twin::grids_on_a_runtime;

#[tokio::test(flavor = "local")]
async fn case_57_on_a_runtime_over_both_scenes() {
    // (a) In both scenes `r(0)` is `running`.
    let scene = Scene::both_async().await;
    seven_requests(&scene).await;
    walk(&scene, RunStatus::Running).await;
    end_search_attempts(&scene, &BOB).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_on_a_runtime_the_stub_and_the_value_answer_alike() {
    // (b)
    grids_on_a_runtime().await;
}
