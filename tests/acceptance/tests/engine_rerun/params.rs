//! The cases 36 to 39: the parameters and the version of the new run (specification, NR4 and
//! NR5).

use pero_acceptance::within;
use pero_contracts::state::RunStatus;
use pero_engine::RerunError;
use pero_state::RunStore;

use crate::kit::Kit;
use crate::rig::{
    Base, PARAMS2, PARAMS3, base_of_case_1, overridden, params, refused_and_nothing_written,
    region_us, rerun,
};
use crate::support::{CHAIN, DIAMOND, PARAMS, hash, text};

/// The base of the cases 36 to 38: `B(60)` of `PARAMS`, `failed`, with `a: failed`; its
/// context has `region` `us` and `overridden` with `region`.
fn base_with_an_override(kit: &Kit) -> Base {
    Base::new(60, PARAMS, RunStatus::Failed)
        .states(vec![kit.failed("a", 1)])
        .context(region_us)
}

#[tokio::test(flavor = "local")]
async fn case_36_a_value_that_the_caller_gave_the_base_is_carried() {
    let kit = Kit::accepted(PARAMS).await;
    let base = base_with_an_override(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;

    let context = kit.fx.stored_context(&run.run_ref()).await;
    assert_eq!(
        context.params,
        params(r#"{"region":"us","limit":3,"full":false}"#)
    );
    assert_eq!(context.overridden, overridden(&["region"]));
}

/// The second form of case 36. Its text is part B of the ruling on the acceptance tests in
/// `tasks/207-engine-rerun-reuse/design-review-2.md`, not `test-cases.md`.
#[tokio::test(flavor = "local")]
async fn case_36_a_carried_value_that_equals_the_current_default_stays_overridden() {
    let kit = Kit::accepted(PARAMS).await;
    // The context of the base has the three defaults of `PARAMS`, and `overridden` with
    // `limit` alone: the caller of the base gave `limit` the value that is also its default.
    let base = Base::new(60, PARAMS, RunStatus::Failed)
        .states(vec![kit.failed("a", 1)])
        .context(|context| {
            context.params = params(r#"{"region":"eu","limit":3,"full":false}"#);
            context.overridden = overridden(&["limit"]);
        })
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;

    // NR4: the value is carried, and its name stays in `overridden`.
    let context = kit.fx.stored_context(&run.run_ref()).await;
    assert_eq!(
        context.params,
        params(r#"{"region":"eu","limit":3,"full":false}"#)
    );
    assert_eq!(context.overridden, overridden(&["limit"]));
}

#[tokio::test(flavor = "local")]
async fn case_37_the_defaults_are_the_current_ones_and_a_dropped_name_is_dropped() {
    let kit = Kit::accepted(PARAMS).await;
    // The context of the base also has `full` true, and `full` in `overridden`.
    let base = base_with_an_override(&kit)
        .context(|context| {
            context.params = params(r#"{"region":"us","limit":3,"full":true}"#);
            context.overridden = overridden(&["region", "full"]);
        })
        .seed(&kit)
        .await;
    kit.fx.accept(PARAMS2, None).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;

    // The name that the current version does not declare is dropped from both.
    let context = kit.fx.stored_context(&run.run_ref()).await;
    assert_eq!(
        context.params,
        params(r#"{"region":"us","limit":5,"mode":"x"}"#)
    );
    assert_eq!(context.overridden, overridden(&["region"]));
}

#[tokio::test(flavor = "local")]
async fn case_38_a_carried_value_that_the_current_version_refuses() {
    let kit = Kit::accepted(PARAMS).await;
    let base = base_with_an_override(&kit).seed(&kit).await;
    kit.fx.accept(PARAMS3, None).await;
    let engine = kit.engine_gated(&kit.gate_at_once());

    let error = refused_and_nothing_written(&kit, &engine, &base, "a").await;

    assert!(
        matches!(
            &error,
            RerunError::Param { run, name, .. } if *run == base && name.to_string() == "region"
        ),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_39_the_version_the_hash_the_copy_and_the_source_root_of_the_moment() {
    // `CHAIN` is accepted without a source root.
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    let source = kit.fx.folder("clone");
    kit.fx.accept(DIAMOND, Some(&source)).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;

    let context = kit.fx.stored_context(&run.run_ref()).await;
    assert_eq!(context.workflow_version, 2);
    assert_eq!(context.workflow_hash, hash(DIAMOND));
    assert_eq!(context.source_root, Some(source));
    let copy = within(
        "the workflow copy of the run",
        kit.fx.store.workflow_copy(&context),
    )
    .await;
    match copy {
        Ok(bytes) => assert_eq!(bytes, text(DIAMOND).into_bytes()),
        Err(error) => panic!("the store cannot read the workflow copy of the run: {error:?}"),
    }
}
