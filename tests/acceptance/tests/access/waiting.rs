//! Waiting: the cases 20 to 22. Each holds a lookup at the gate of the user database of the
//! test, on the thread of the lookup. `release` is a local of the body of each test: a body
//! that fails drops it, and the gate then lets the held lookup through.

use std::collections::BTreeSet;
use std::rc::Rc;

use pero_access::Authenticator;

use crate::support::{ALICE, BOB, alice, bob, identity_of, local, world};

#[tokio::test(flavor = "local")]
async fn case_20_the_thread_of_the_runtime_is_free_while_a_lookup_waits() {
    let (_clock, users, auth) = world();
    let auth = Rc::new(auth);
    users.set(ALICE, "alice", ["eng"]);
    users.set(BOB, "bob", ["eng"]);
    assert_eq!(identity_of(auth.authenticate(&local(BOB)).await), bob());
    let (started, release) = users.close_gate();

    let task = tokio::task::spawn_local({
        let auth = Rc::clone(&auth);
        async move { auth.authenticate(&local(ALICE)).await }
    });
    assert_eq!(started.next().await, ALICE);

    // The lookup of alice waits at the gate, and another call is served meanwhile.
    assert_eq!(identity_of(auth.authenticate(&local(BOB)).await), bob());
    tokio::task::yield_now().await;
    assert!(
        !task.is_finished(),
        "the call returned while its lookup was held"
    );

    release
        .send(())
        .expect("the held lookup still waits for its message");
    let answer = task.await.expect("the task of the held lookup returns");
    assert_eq!(identity_of(answer), alice());
    assert_eq!(users.calls(), 2);
}

#[tokio::test(flavor = "local")]
async fn case_21_the_lookups_of_two_user_ids_run_at_the_same_time() {
    let (_clock, users, auth) = world();
    let auth = Rc::new(auth);
    users.set(ALICE, "alice", ["eng"]);
    users.set(BOB, "bob", ["eng"]);
    let (started, release) = users.close_gate();

    let of_alice = tokio::task::spawn_local({
        let auth = Rc::clone(&auth);
        async move { auth.authenticate(&local(ALICE)).await }
    });
    let of_bob = tokio::task::spawn_local({
        let auth = Rc::clone(&auth);
        async move { auth.authenticate(&local(BOB)).await }
    });

    // Both lookups reach the gate before any of them is let through.
    let first = started.next().await;
    let second = started.next().await;
    assert_eq!(
        BTreeSet::from([first, second]),
        BTreeSet::from([ALICE, BOB])
    );

    users.open_gate();
    for _ in 0..2 {
        release
            .send(())
            .expect("the held lookups still wait for their messages");
    }
    let answer = of_alice.await.expect("the task of alice returns");
    assert_eq!(identity_of(answer), alice());
    let answer = of_bob.await.expect("the task of bob returns");
    assert_eq!(identity_of(answer), bob());
}

#[tokio::test(flavor = "local")]
async fn case_22_a_call_that_is_dropped_while_its_lookup_runs_leaves_the_value_usable() {
    let (_clock, users, auth) = world();
    let auth = Rc::new(auth);
    users.set(ALICE, "alice", ["eng"]);
    let (started, release) = users.close_gate();

    let task = tokio::task::spawn_local({
        let auth = Rc::clone(&auth);
        async move { auth.authenticate(&local(ALICE)).await }
    });
    assert_eq!(started.next().await, ALICE);

    task.abort();
    match task.await {
        Err(error) => assert!(
            error.is_cancelled(),
            "the task did not end as cancelled: {error}"
        ),
        Ok(answer) => panic!("the task returned although it was aborted: {answer:?}"),
    }

    users.open_gate();
    release
        .send(())
        .expect("the held lookup still waits for its message");

    // How many lookups were made is not compared.
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
}
