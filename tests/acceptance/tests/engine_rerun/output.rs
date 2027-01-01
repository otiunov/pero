//! The cases 40 to 48, 62 and 65: the output of a reused step (specification, 5.5).
//!
//! A case that changes the disk "after the call" does so before the test awaits again: the
//! run task of the new run has done nothing when `rerun` answers (RR3).

use pero_acceptance::within;
use pero_contracts::state::{RunStatus, StepStatus};
use pero_state::{PruneStore, RunRemoval, RunStore};

use crate::kit::{Kit, PAIR, new_run};
use crate::rig::{
    Base, MADE, NEEDS_SECRET, assert_link, base_id, base_of_case_1, base_of_case_4, folder_at,
    head_lk3, link_text, make_folder, make_link, nothing_at, out, out_new, read_text,
    remove_folder, rerun, reused, start_failure,
};
use crate::support::{
    CHAIN, JOIN, POOL, TOKEN_VALUE, assert_status, at, ended, names, rid_ref, run_id, run_of,
    run_state,
};

/// The steps that the launcher was called for, which a case expects to be none.
fn assert_nothing_was_launched(kit: &Kit) {
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
}

// ------------------------------------------------------------------ case 40

#[tokio::test(flavor = "local")]
async fn case_40_the_link_and_the_file_behind_it() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let _run = rerun(&engine, &base, "b").await;
    // RR3: nothing is at the place right after the call.
    assert!(nothing_at(&out_new(&kit, "a")));

    kit.launched("b").await;

    // LK1: a symbolic link whose text is `OUT(B(60), a)`.
    assert_link(&kit, "a", &base);
    // LK5: the file is read through the link, and the environment is that of every run.
    assert_eq!(read_text(&format!("{}/{MADE}", out_new(&kit, "a"))), "a");
    assert_eq!(
        kit.launch("b").env.get("PERO_INPUTS_DIR"),
        Some(&kit.fx.run_files().steps_dir)
    );
}

// ------------------------------------------------------------------ cases 41 to 43

#[tokio::test(flavor = "local")]
async fn case_41_an_origin_that_was_removed_fails_the_step_that_needs_it() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    remove_folder(&kit.fx.store.run_files(&base).dir);
    assert_status(ended(run).await, RunStatus::Failed);

    let attempt = start_failure(&kit, "b", &head_lk3(&kit, "a", &base.run_id)).await;
    assert_eq!(attempt.process, None);
    assert_eq!(kit.stored("c").await.status, StepStatus::NotRun);
    kit.fx.settle().await;
    assert_nothing_was_launched(&kit);
}

#[tokio::test(flavor = "local")]
async fn case_42_the_check_is_made_for_the_steps_that_a_step_names_itself() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_4(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "c").await;
    remove_folder(&out(&kit, &base, "a"));
    // `c` names `b` alone, so it is launched.
    kit.ends("c", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.launches("c").len(), 1);
    // LK1: the link of `a` was made although nothing was at its target any more.
    assert_link(&kit, "a", &base);
}

/// A form of case 43: `JOIN`; the base `failed` with `a: success`, `b: success` and
/// `c: failed`; `rerun(B, c)` answered; the test removes these output folders of the base;
/// the end of the run. `c` is `failed` with `start_failed`, and its `detail` begins with
/// `HEAD_LK3` of the step `named`.
async fn the_first_needed_step_that_fails_decides(removed: &[&str], named: &str) {
    let kit = Kit::accepted(JOIN).await;
    let base = Base::new(60, JOIN, RunStatus::Failed)
        .states(vec![
            kit.success("a", 1),
            kit.success("b", 1),
            kit.failed("c", 1),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "c").await;
    for x in removed {
        remove_folder(&out(&kit, &base, x));
    }
    assert_status(ended(run).await, RunStatus::Failed);

    start_failure(&kit, "c", &head_lk3(&kit, named, &base.run_id)).await;
}

#[tokio::test(flavor = "local")]
async fn case_43_the_second_needed_step_cannot_be_reached() {
    the_first_needed_step_that_fails_decides(&["b"], "b").await;
}

#[tokio::test(flavor = "local")]
async fn case_43_neither_needed_step_can_be_reached() {
    the_first_needed_step_that_fails_decides(&["a", "b"], "a").await;
}

// ------------------------------------------------------------------ case 44

#[tokio::test(flavor = "local")]
async fn case_44_an_adopted_run_whose_origin_does_not_exist() {
    let kit = Kit::bare();
    // Seeded as the frozen case 21 of `engine_adopt` was before its change: the run that
    // `reused_from` names does not exist.
    let origin = run_id("2026-12-24T03-00-00Z_0007");
    let a = reused("a", &origin);
    kit.seed_with(
        &new_run(CHAIN),
        std::slice::from_ref(&a),
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    start_failure(&kit, "b", &head_lk3(&kit, "a", &origin)).await;
    assert_eq!(kit.stored("c").await.status, StepStatus::NotRun);
    assert_eq!(kit.stored("a").await, a);
    // LK1: the link is made whatever is at its target, also nothing.
    assert_link(&kit, "a", &run_of("2026-12-24T03-00-00Z_0007"));
    kit.fx.settle().await;
    assert_nothing_was_launched(&kit);
}

// ------------------------------------------------------------------ cases 45 and 65

#[tokio::test(flavor = "local")]
async fn case_45_a_folder_at_the_place_of_the_link_is_left_and_is_not_read() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    // After the call and before the test awaits anything.
    let place = out_new(&kit, "a");
    make_folder(&place);
    assert_status(ended(run).await, RunStatus::Failed);

    let attempt = start_failure(&kit, "b", &head_lk3(&kit, "a", &base.run_id)).await;
    let detail = attempt.detail.unwrap_or_default();
    assert!(!detail.contains("the link there names"), "{detail:?}");
    // LK2: what stands at the place is left as it is.
    assert!(folder_at(&place));
    kit.fx.settle().await;
    assert_nothing_was_launched(&kit);
}

#[tokio::test(flavor = "local")]
async fn case_65_a_link_with_another_text_is_left_and_is_not_read() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    // After the call and before the test awaits anything: a symbolic link whose text is the
    // run folder of `B(60)`, a folder that opens and is not `OUT(B(60), a)`.
    let place = out_new(&kit, "a");
    let other = kit.fx.store.run_files(&base).dir;
    make_link(&other, &place);
    assert_status(ended(run).await, RunStatus::Failed);

    let attempt = start_failure(&kit, "b", &head_lk3(&kit, "a", &base.run_id)).await;
    // The `detail` holds no word of the system, so it is compared whole.
    assert_eq!(
        attempt.detail,
        Some(format!(
            "{}: the link there names {other}",
            head_lk3(&kit, "a", &base.run_id)
        ))
    );
    // LK2: the link is still the one that the test made.
    assert_eq!(link_text(&place), other);
    kit.fx.settle().await;
    assert_nothing_was_launched(&kit);
}

// ------------------------------------------------------------------ cases 46 and 47

#[tokio::test(flavor = "local")]
async fn case_46_a_step_that_names_no_step_and_an_entry_are_not_checked() {
    let kit = Kit::accepted(PAIR).await;
    let base = Base::new(60, PAIR, RunStatus::Failed)
        .states(vec![kit.success("a", 1), kit.failed("b", 1)])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    remove_folder(&kit.fx.store.run_files(&base).dir);
    // `b` names no step, so it is launched.
    kit.ends("b", 1, 0).await;
    // An entry is not checked.
    kit.ends("always.0", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.launches("b").len(), 1);
    assert_eq!(kit.launches("always.0").len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_47_the_cleanup_removes_the_link_and_leaves_the_folder_it_names() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let engine = kit.engine();
    let run = rerun(&engine, &base, "b").await;
    kit.ends("b", 1, 0).await;
    kit.ends("c", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    let removal = within(
        "the removal of the new run",
        kit.fx.files.remove_run(&rid_ref(), at(86_400)),
    )
    .await;

    assert!(
        matches!(removal, Ok(RunRemoval::Removed { .. })),
        "{removal:?}"
    );
    assert!(nothing_at(&kit.fx.run_files().dir));
    let origin = out(&kit, &base, "a");
    assert!(folder_at(&origin));
    assert_eq!(read_text(&format!("{origin}/{MADE}")), "a");
}

// ------------------------------------------------------------------ case 48

#[tokio::test(flavor = "local")]
async fn case_48_a_rerun_under_a_gate_asks_for_nothing_of_a_reused_step() {
    let kit = Kit::accepted(POOL).await;
    let base = Base::new(60, POOL, RunStatus::Failed)
        .states(vec![
            kit.success("a", 1),
            kit.failed("b", 1),
            kit.success("c", 1),
        ])
        .seed(&kit)
        .await;
    let gate = kit.gate_by_hand();
    let engine = kit.engine_gated(&gate);

    let run = rerun(&engine, &base, "b").await;

    // Before the grant: the run is asked for, and no link is made.
    kit.fx.seen("ask run").await;
    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["create", "ask run"]));
    assert!(nothing_at(&out_new(&kit, "a")));

    gate.grant("run");
    kit.fx.seen("ask b").await;
    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&["create", "ask run", "grant", "run running", "ask b"])
    );
    // LK1: the links are made after the write of `running` and before anything else.
    assert_link(&kit, "a", &base);
    assert_link(&kit, "c", &base);

    gate.grant("b");
    kit.ends("b", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(kit.fx.count("ask a"), 0);
    assert_eq!(kit.fx.count("ask c"), 0);
}

// ------------------------------------------------------------------ case 62

#[tokio::test(flavor = "local")]
async fn case_62_the_check_stands_after_the_output_folder_and_before_the_secrets() {
    let kit = Kit::accepted(NEEDS_SECRET).await;
    kit.fx.provider.set(&[("TOKEN", TOKEN_VALUE)]);
    let base = Base::new(60, NEEDS_SECRET, RunStatus::Failed)
        .states(vec![kit.success("a", 1), kit.failed("b", 1)])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    remove_folder(&out(&kit, &base, "a"));
    assert_status(ended(run).await, RunStatus::Failed);

    start_failure(&kit, "b", &head_lk3(&kit, "a", &base_id(60))).await;
    // The check stands after the output folder of the step.
    assert!(folder_at(&out_new(&kit, "b")));
    kit.fx.settle().await;
    // It stands before the secrets, and nothing is launched.
    assert_eq!(kit.fx.count("fetch"), 0);
    assert_eq!(kit.fx.count("start b"), 0);
}
