//! The cases 62 and 63: the rest.

use pero_engine::Adoption;

use crate::kit::{Rig, adopt_of};
use crate::steps::a_chain_that_is_cancelled;
use crate::support::{CHAIN, at, rid_ref};

// ------------------------------------------------------------------ case 62

#[tokio::test(flavor = "local")]
async fn case_62_nothing_follows_a_cancelled_run() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    a_chain_that_is_cancelled(&rig, &engine, &engine).await;
    let merged = rig.merged();

    rig.fx.settle().await;
    // The run ended at T0 + 20 s; the clock is moved by one hour.
    rig.fx.clock.set(at(20 + 3600));
    rig.fx.settle().await;

    assert_eq!(rig.merged(), merged);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    let answer = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(answer, Ok(Adoption::NotActive)), "{answer:?}");
}

// ------------------------------------------------------------------ case 63

#[tokio::test(flavor = "local")]
async fn case_63_a_clone_of_the_engine() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let (starter, canceller) = (engine.clone(), engine.clone());
    drop(engine);

    a_chain_that_is_cancelled(&rig, &starter, &canceller).await;
}
