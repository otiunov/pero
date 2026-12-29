//! The real system: the cases 24 to 26, the three cases of kind I.
//!
//! These are the only tests of the target that ask the user database of the machine. They
//! only read it, through `pero_platform::user_by_uid` and through `SystemUsers`, for the user
//! that runs the test, for the user id 0 and for user ids near 4 000 000 000 that nobody has.
//! Every expected value is read at run time from `pero_platform::user_by_uid`, the witness
//! that 014 tests against the system, so the tests hold on every machine, as any user, the
//! user id 0 included, with or without an entry for the user in the user database. The clock
//! is a `ManualClock` at `T0`, and no test waits for time.

use pero_access::{
    AuthenticationError, Authenticator, Identity, LocalUsers, SystemUsers, UserLookup,
};

use crate::support::{clock, identity_of, local, none, shared};

/// `me` of the test cases: the user that runs the test.
fn me() -> u32 {
    pero_platform::current_uid()
}

/// `absent(x)` of the test cases: the first of the sixteen user ids `4 000 000 000 − 7919·n`,
/// for `n` from 0 to 15, that is not `x` and that no user has.
fn absent(x: u32) -> u32 {
    let found = (0..16u32)
        .map(|n| 4_000_000_000 - 7919 * n)
        .find(|uid| *uid != x && matches!(pero_platform::user_by_uid(*uid), Ok(None)));
    match found {
        Some(uid) => uid,
        None => panic!(
            "each of the sixteen user ids from 4000000000 down in steps of 7919 is {x}, has a user or cannot be looked up"
        ),
    }
}

/// `expected(uid, owner)` of the test cases, read from `pero_platform::user_by_uid(uid)`: for
/// a user, its name and groups, with the owner mark or without it; for anything else,
/// `uid:<uid>` without groups for an owner, and no identity for another caller.
fn expected(uid: u32, owner: bool) -> Option<Identity> {
    match pero_platform::user_by_uid(uid) {
        Ok(Some(user)) if owner => Some(Identity::owner(user.name, user.groups)),
        Ok(Some(user)) => Some(Identity::new(user.name, user.groups)),
        _ if owner => Some(Identity::owner(format!("uid:{uid}"), none())),
        _ => None,
    }
}

/// `expected(uid, true)`: an owner always has an identity.
fn expected_owner(uid: u32) -> Identity {
    match expected(uid, true) {
        Some(identity) => identity,
        None => panic!("an owner has an identity, whatever the user database says"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_24_the_user_of_the_test_and_the_user_id_0_are_owners_of_its_daemon() {
    let me = me();
    let auth = LocalUsers::new(shared(&clock()), me);

    assert_eq!(auth.daemon_uid(), me);

    let mine = identity_of(auth.authenticate(&local(me)).await);
    assert!(mine.is_owner());
    assert_eq!(mine, expected_owner(me));

    let of_root = identity_of(auth.authenticate(&local(0)).await);
    assert!(of_root.is_owner());
    assert_eq!(of_root, expected_owner(0));
}

#[tokio::test(flavor = "local")]
async fn case_25_the_daemon_of_a_user_id_that_nobody_has() {
    let me = me();
    let a = absent(me);
    let auth = LocalUsers::new(shared(&clock()), a);

    // The user of the test is no owner of this daemon, unless it is the user id 0.
    let mine = auth.authenticate(&local(me)).await;
    match expected(me, me == 0) {
        Some(identity) => {
            assert_eq!(identity.is_owner(), me == 0);
            assert_eq!(identity_of(mine), identity);
        }
        // No owner, and the system has no user for `me`. Should the user database fail for
        // `me`, the failure is what the call returns (N6).
        None => match (pero_platform::user_by_uid(me), mine) {
            (Ok(None), Err(AuthenticationError::UnknownUser { uid })) => assert_eq!(uid, me),
            (Err(_), Err(AuthenticationError::Lookup { uid, .. })) => assert_eq!(uid, me),
            (system, other) => panic!(
                "the system answers {system:?} for the user id {me}, and the call returns {other:?}"
            ),
        },
    }

    let nobody = absent(a);
    match auth.authenticate(&local(nobody)).await {
        Err(AuthenticationError::UnknownUser { uid }) => assert_eq!(uid, nobody),
        other => panic!("not UnknownUser of {nobody}: {other:?}"),
    }

    assert_eq!(
        identity_of(auth.authenticate(&local(a)).await),
        Identity::owner(format!("uid:{a}"), none())
    );
}

#[test]
fn case_26_the_user_database_of_the_system_is_the_one_of_the_platform_module() {
    let me = me();
    for uid in [me, 0, absent(me)] {
        let through_the_crate = match SystemUsers.user_by_uid(uid) {
            Ok(user) => user,
            Err(error) => panic!("SystemUsers fails for the user id {uid}: {error}"),
        };
        let of_the_platform = match pero_platform::user_by_uid(uid) {
            Ok(user) => user,
            Err(error) => panic!("pero_platform::user_by_uid fails for the user id {uid}: {error}"),
        };
        assert_eq!(through_the_crate, of_the_platform, "the user id {uid}");
    }
}
