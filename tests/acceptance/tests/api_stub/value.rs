//! Cases 13 and 14: the stub as a value, and that no command of it waits (specification, V1
//! to V4, G1 and G5).

use std::fmt::Debug;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{Seed, SeedError, Stub};
use pero_contracts::api::{Backend, COMMANDS, Caller, command_path, route};

use crate::support::{
    ALICE, Answer, CAROL, R, SERVED, assert_is, base, call_on, chain, recorded, show, start,
};

/// The bounds of the stub (V1, G1).
fn is_a_shared_backend<T: Clone + Send + Sync + 'static + Backend>() {}

/// The bounds of the seed (V1).
fn is_a_value<T: Clone + Debug + PartialEq + Eq + Default + Send + Sync + 'static>() {}

/// The bounds of the error of a seed (V1).
fn is_an_error<T: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn case_13_the_stub_is_a_shared_value_whose_snapshot_is_its_state() {
    is_a_shared_backend::<Stub>();
    is_a_value::<Seed>();
    is_an_error::<SeedError>();

    let started = start(base());
    let stub = &started.stub;

    // The name of the type, and nothing of the state (5.4).
    let printed = format!("{stub:?}");
    assert!(printed.contains("Stub"), "{printed}");
    for seeded in ["portal-export", "alice", "PORTAL_TOKEN", "Europe/Warsaw"] {
        assert!(!printed.contains(seeded), "{printed}");
    }

    // V3: right after `new`, the snapshot is the seed.
    assert_eq!(stub.snapshot(), base());

    // V2: what a command changed through one clone is the state of every clone.
    started.at(100);
    let other = stub.clone();
    let resumed = call_on(stub, ALICE, "workflow_resume", R);
    assert_eq!(resumed.0, 200, "{}", show(&resumed));
    assert_eq!(other.snapshot(), stub.snapshot());
    assert_ne!(stub.snapshot(), base());
    assert_ne!(other.snapshot(), base());

    // V4: a snapshot is a seed, and a stub of it answers as the stub does now.
    let copy = match Stub::new(stub.snapshot(), Arc::new(started.clock.clone())) {
        Ok(copy) => copy,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    let from_stub = call_on(stub, CAROL, "workflow_list", "{}");
    let from_copy = call_on(&copy, CAROL, "workflow_list", "{}");
    assert_eq!(from_stub.0, 200, "{}", show(&from_stub));
    assert_is("workflow_list of the copy", &from_copy, &from_stub);

    // The state: as in case 34.
    let expected = base().paused(recorded("team", "portal-export", false, 100, "alice"));
    started.assert_state(&expected);
    assert_eq!(copy.snapshot(), expected);
}

#[test]
fn case_14_every_served_command_is_complete_at_the_first_poll() {
    let started = start(base());

    // The eight commands in the order of `COMMANDS`: the pause comes before the resume.
    let places: Vec<usize> = SERVED
        .iter()
        .map(
            |(name, _)| match COMMANDS.iter().position(|info| info.name == *name) {
                Some(place) => place,
                None => panic!("{name} is no command of the table"),
            },
        )
        .collect();
    assert!(places.is_sorted_by(|a, b| a < b), "{places:?}");

    for (name, request) in SERVED {
        let info = match route("POST", &command_path(name)) {
            Ok(info) => info,
            Err(error) => panic!("{name} is no command of the table: {error}"),
        };
        let commands = Commands::new(started.stub.clone());
        let caller = Caller::Local { uid: CAROL };
        let mut future = pin!(commands.dispatch(info, &caller, request.as_bytes()));
        let mut context = Context::from_waker(Waker::noop());
        let answer: Answer = match future.as_mut().poll(&mut context) {
            Poll::Ready(answer) => answer,
            Poll::Pending => panic!("{name} is pending after its first poll"),
        };
        assert_eq!(answer.0, 200, "{name}: {}", show(&answer));
    }

    // The pause records nothing, because the workflow is paused, and the resume after it
    // records, at the time of the clock, which stayed at `T(0)`.
    started.assert_state(&base().paused(recorded("team", "portal-export", false, 0, "carol")));
}
