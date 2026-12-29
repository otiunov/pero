//! Who is who: the cases 6 to 12 and 55.

use std::error::Error;

use pero_access::{AuthenticationError, Authenticator, Identity};
use pero_contracts::state::Actor;
use pero_platform::UserError;

use crate::support::{
    ALICE, AWAY, BOB, BROKEN_NAME, DAEMON, FAULTS, Fault, auth_of, identity_of, local, none, now,
    world,
};

#[tokio::test(flavor = "local")]
async fn case_06_a_user_has_its_name_and_groups_and_the_lookup_is_on_another_thread() {
    let (_clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng", "staff"]);
    users.set(BOB, "bob", none());

    let alice = identity_of(auth.authenticate(&local(ALICE)).await);
    assert_eq!(alice, Identity::new("alice", ["eng", "staff"]));
    assert!(!alice.is_owner());

    let bob = identity_of(auth.authenticate(&local(BOB)).await);
    assert_eq!(bob, Identity::new("bob", none()));

    assert_eq!(users.asked(), [ALICE, BOB]);
    let this_thread = std::thread::current().id();
    let threads = users.threads();
    assert_eq!(threads.len(), 2);
    assert!(
        threads.iter().all(|thread| *thread != this_thread),
        "a lookup ran on the thread of the test"
    );
}

#[tokio::test(flavor = "local")]
async fn case_07_the_user_of_the_daemon_and_the_user_id_0_are_owners() {
    let (clock, users, auth) = world();
    users.set(DAEMON, "pero", ["pero"]);
    users.set(0, "root", ["wheel"]);

    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await),
        Identity::owner("pero", ["pero"])
    );
    assert_eq!(
        identity_of(auth.authenticate(&local(0)).await),
        Identity::owner("root", ["wheel"])
    );
    assert_eq!(auth.daemon_uid(), 501);

    // The daemon of the user id 0: the user 501 is a user like any other.
    let of_root = auth_of(&clock, 0, &users);
    assert_eq!(of_root.daemon_uid(), 0);
    let root = identity_of(of_root.authenticate(&local(0)).await);
    assert!(root.is_owner());
    assert_eq!(root, Identity::owner("root", ["wheel"]));
    let pero = identity_of(of_root.authenticate(&local(DAEMON)).await);
    assert!(!pero.is_owner());
    assert_eq!(pero, Identity::new("pero", ["pero"]));
}

#[tokio::test(flavor = "local")]
async fn case_08_a_user_id_without_a_user_is_an_unknown_user() {
    let (_clock, users, auth) = world();

    match auth.authenticate(&local(ALICE)).await {
        Err(error @ AuthenticationError::UnknownUser { uid: 1001 }) => {
            assert_eq!(error.to_string(), "no user has the user id 1001");
            assert!(error.source().is_none());
        }
        other => panic!("not UnknownUser of 1001: {other:?}"),
    }
    assert_eq!(users.calls(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_09_a_lookup_that_fails_is_returned_with_its_cause() {
    let (_clock, users, auth) = world();
    users.fault(1003, Fault::Lookup);
    users.fault(1004, Fault::NameNotUtf8);
    users.fault(1005, Fault::Groups);

    // The text that `pero-platform` gives its own error, `cannot look up the user with id
    // 1003`, read from a value of it and not written out.
    let text_of_the_cause = UserError::Lookup {
        uid: 1003,
        source: std::io::Error::other(AWAY),
    }
    .to_string();

    match auth.authenticate(&local(1003)).await {
        Err(error @ AuthenticationError::Lookup { .. }) => {
            assert_eq!(error.to_string(), "the user id 1003 could not be looked up");
            assert_eq!(
                error.source().map(ToString::to_string),
                Some(text_of_the_cause)
            );
            match error {
                AuthenticationError::Lookup {
                    uid: 1003,
                    source: UserError::Lookup { uid: 1003, source },
                } => assert_eq!(source.to_string(), AWAY),
                other => panic!("not Lookup of 1003 with the cause Lookup of 1003: {other:?}"),
            }
        }
        other => panic!("not Lookup: {other:?}"),
    }

    match auth.authenticate(&local(1004)).await {
        Err(error @ AuthenticationError::Lookup { .. }) => {
            assert_eq!(error.to_string(), "the user id 1004 could not be looked up");
            match error {
                AuthenticationError::Lookup {
                    uid: 1004,
                    source: UserError::NameNotUtf8 { uid: 1004, name },
                } => assert_eq!(name, BROKEN_NAME),
                other => panic!("not Lookup of 1004 with the cause NameNotUtf8: {other:?}"),
            }
        }
        other => panic!("not Lookup: {other:?}"),
    }

    match auth.authenticate(&local(1005)).await {
        Err(AuthenticationError::Lookup {
            uid: 1005,
            source: UserError::Groups { name, .. },
        }) => assert_eq!(name, "alice"),
        other => panic!("not Lookup of 1005 with the cause Groups: {other:?}"),
    }
}

/// Fails unless the result is `LookupStopped` of `ALICE` whose cause is a panic.
fn assert_stopped_by_a_panic(result: Result<Identity, AuthenticationError>) {
    match result {
        Err(error @ AuthenticationError::LookupStopped { .. }) => {
            assert_eq!(
                error.to_string(),
                "the lookup of the user id 1001 did not finish"
            );
            assert!(error.source().is_some(), "the cause is not kept");
            match error {
                AuthenticationError::LookupStopped {
                    uid: 1001,
                    source: Some(cause),
                } => assert!(cause.is_panic()),
                other => panic!("not LookupStopped of 1001 with a cause: {other:?}"),
            }
        }
        other => panic!("not LookupStopped: {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_10_a_lookup_that_panics_did_not_finish_and_the_value_works_afterwards() {
    let (_clock, users, auth) = world();
    users.fault(ALICE, Fault::Panic);
    users.set(BOB, "bob", none());

    assert_stopped_by_a_panic(auth.authenticate(&local(ALICE)).await);

    assert_eq!(
        identity_of(auth.authenticate(&local(BOB)).await),
        Identity::new("bob", none())
    );

    // The failure is not kept: the user database is asked again.
    assert_stopped_by_a_panic(auth.authenticate(&local(ALICE)).await);
    assert_eq!(users.calls(), 3);
}

#[tokio::test(flavor = "local")]
async fn case_11_an_owner_without_a_user_is_let_in_under_its_user_id() {
    let (clock, users, auth) = world();

    let daemon = identity_of(auth.authenticate(&local(DAEMON)).await);
    assert_eq!(daemon, Identity::owner("uid:501", none()));
    assert!(daemon.is_owner());
    assert!(daemon.groups().is_empty());
    assert_eq!(
        daemon.actor(),
        Actor::User {
            name: "uid:501".to_owned()
        }
    );

    assert_eq!(
        identity_of(auth.authenticate(&local(0)).await),
        Identity::owner("uid:0", none())
    );

    let of_the_last = auth_of(&clock, u32::MAX, &users);
    assert_eq!(
        identity_of(of_the_last.authenticate(&local(u32::MAX)).await),
        Identity::owner("uid:4294967295", none())
    );
}

#[tokio::test(flavor = "local")]
async fn case_12_an_owner_is_never_refused_whatever_the_lookup_does() {
    for fault in FAULTS {
        let (_clock, users, auth) = world();
        users.fault(DAEMON, fault);
        users.fault(0, fault);

        match auth.authenticate(&local(DAEMON)).await {
            Ok(identity) => assert_eq!(
                identity,
                Identity::owner("uid:501", none()),
                "the fault {fault:?}"
            ),
            Err(error) => panic!("the user of the daemon is refused, {fault:?}: {error:?}"),
        }
        match auth.authenticate(&local(0)).await {
            Ok(identity) => assert_eq!(
                identity,
                Identity::owner("uid:0", none()),
                "the fault {fault:?}"
            ),
            Err(error) => panic!("the user id 0 is refused, {fault:?}: {error:?}"),
        }
    }
}

// A plain test: there is no runtime, so no lookup can be started.
#[test]
fn case_55_outside_a_runtime_no_lookup_is_made_and_an_owner_is_let_in() {
    let (_clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);
    users.set(DAEMON, "pero", ["pero"]);

    match now(auth.authenticate(&local(ALICE))) {
        Err(
            error @ AuthenticationError::LookupStopped {
                uid: 1001,
                source: None,
            },
        ) => assert!(error.source().is_none()),
        other => panic!("not LookupStopped of 1001 without a cause: {other:?}"),
    }

    assert_eq!(
        identity_of(now(auth.authenticate(&local(DAEMON)))),
        Identity::owner("uid:501", none())
    );

    assert_eq!(users.calls(), 0);
}
