//! Kept answers: the cases 13 to 19, 23, 64 and 65.

use std::rc::Rc;

use pero_access::{AccessError, AuthenticationError, Authenticator, Identity, admit};
use pero_contracts::api::{ApiError, ErrorCode};
use pero_contracts::state::Actor;

use crate::support::{
    ADMINISTRATOR, ALICE, BOB, DAEMON, Fault, MEMBER, after, alice, g, identity_of, local, map,
    none, scope, space, start, ts, world,
};

#[tokio::test(flavor = "local")]
async fn case_13_an_answer_is_used_for_less_than_60_seconds_after_its_own_lookup() {
    let (clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);

    // (a)
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 1);

    // (b) The answer of the first lookup, although the user database has changed.
    users.set(ALICE, "alice", ["staff"]);
    after(&clock, 59);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 1);

    // (c)
    after(&clock, 1);
    assert_eq!(
        identity_of(auth.authenticate(&local(ALICE)).await),
        Identity::new("alice", ["staff"])
    );
    assert_eq!(users.calls(), 2);

    // (d) The second answer counts from its own lookup.
    after(&clock, 59);
    assert_eq!(
        identity_of(auth.authenticate(&local(ALICE)).await),
        Identity::new("alice", ["staff"])
    );
    assert_eq!(users.calls(), 2);

    // (e)
    after(&clock, 1);
    assert_eq!(
        identity_of(auth.authenticate(&local(ALICE)).await),
        Identity::new("alice", ["staff"])
    );
    assert_eq!(users.calls(), 3);
}

#[tokio::test(flavor = "local")]
async fn case_14_an_answer_from_the_future_of_the_clock_is_not_used() {
    let (clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);
    after(&clock, 600);

    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 1);

    // One millisecond before the time of that lookup.
    clock.set(ts("2026-12-25T03:09:59.999Z"));
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 2);

    // The answer of the second lookup is used.
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 2);
}

#[tokio::test(flavor = "local")]
async fn case_15_no_such_user_is_an_answer_and_is_kept_too() {
    // (a)
    let (clock, users, auth) = world();
    match auth.authenticate(&local(ALICE)).await {
        Err(AuthenticationError::UnknownUser { uid: 1001 }) => {}
        other => panic!("not UnknownUser of 1001: {other:?}"),
    }

    users.set(ALICE, "alice", none());
    after(&clock, 59);
    match auth.authenticate(&local(ALICE)).await {
        Err(AuthenticationError::UnknownUser { uid: 1001 }) => {}
        other => panic!("not UnknownUser of 1001 at 59 s: {other:?}"),
    }
    assert_eq!(users.calls(), 1);

    after(&clock, 1);
    assert_eq!(
        identity_of(auth.authenticate(&local(ALICE)).await).name(),
        "alice"
    );
    assert_eq!(users.calls(), 2);

    // (b)
    let (clock, users, auth) = world();
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "uid:501"
    );

    users.set(DAEMON, "pero", none());
    after(&clock, 59);
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "uid:501"
    );

    after(&clock, 1);
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await),
        Identity::owner("pero", none())
    );
}

#[tokio::test(flavor = "local")]
async fn case_16_a_failure_is_not_kept() {
    let (_clock, users, auth) = world();

    // (a)
    users.fault(ALICE, Fault::Lookup);
    for _ in 0..2 {
        match auth.authenticate(&local(ALICE)).await {
            Err(AuthenticationError::Lookup { uid: 1001, .. }) => {}
            other => panic!("not Lookup of 1001: {other:?}"),
        }
    }
    assert_eq!(users.calls(), 2);

    users.set(ALICE, "alice", ["eng"]);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 3);

    // (b) The clock does not move.
    users.fault(DAEMON, Fault::Lookup);
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "uid:501"
    );

    users.set(DAEMON, "pero", none());
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "pero"
    );
}

#[tokio::test(flavor = "local")]
async fn case_17_a_user_that_is_removed_is_known_for_less_than_60_seconds_more() {
    let (clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);
    users.set(DAEMON, "pero", ["pero"]);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "pero"
    );

    users.remove(ALICE);
    users.remove(DAEMON);

    after(&clock, 59);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await).name(),
        "pero"
    );

    after(&clock, 1);
    match auth.authenticate(&local(ALICE)).await {
        Err(AuthenticationError::UnknownUser { uid: 1001 }) => {}
        other => panic!("not UnknownUser of 1001 at 60 s: {other:?}"),
    }
    assert_eq!(
        identity_of(auth.authenticate(&local(DAEMON)).await),
        Identity::owner("uid:501", none())
    );
}

#[tokio::test(flavor = "local")]
async fn case_18_a_level_that_a_group_gave_ends_less_than_60_seconds_after_the_user_left_it() {
    let (clock, users, auth) = world();
    let map = map(&[], &[("team", &[(g("eng"), MEMBER)])]);
    users.set(ALICE, "alice", ["eng"]);

    // (a)
    match admit(&auth, &map, &local(ALICE), &start("team")).await {
        Ok(admitted) => assert_eq!(admitted.scope, scope(&[("team", MEMBER)])),
        Err(error) => panic!("alice, in the group eng, is refused: {error:?}"),
    }

    // (b) alice leaves the group.
    users.set(ALICE, "alice", ["staff"]);
    after(&clock, 59);
    if let Err(error) = admit(&auth, &map, &local(ALICE), &start("team")).await {
        panic!("alice is refused at 59 s: {error:?}");
    }

    // (c)
    after(&clock, 1);
    match admit(&auth, &map, &local(ALICE), &start("team")).await {
        Err(AccessError::NotVisible { space: hidden }) => assert_eq!(hidden, space("team")),
        other => panic!("not NotVisible at 60 s: {other:?}"),
    }
    assert_eq!(users.calls(), 2);
}

#[tokio::test(flavor = "local")]
async fn case_19_the_age_of_an_answer_counts_from_the_start_of_its_lookup() {
    let (clock, users, auth) = world();
    let auth = Rc::new(auth);
    users.set(ALICE, "alice", ["eng"]);
    let (started, release) = users.close_gate();

    let task = tokio::task::spawn_local({
        let auth = Rc::clone(&auth);
        async move { auth.authenticate(&local(ALICE)).await }
    });
    assert_eq!(started.next().await, ALICE);

    // The lookup is held across one second of the clock and no more.
    after(&clock, 1);
    release
        .send(())
        .expect("the held lookup still waits for its message");
    let answer = task.await.expect("the task of the held lookup returns");
    users.open_gate();
    assert_eq!(identity_of(answer), alice());
    assert_eq!(users.calls(), 1);

    // 59 s after the start of the lookup, which is 58 s after its end.
    after(&clock, 58);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 1);

    // 60 s after the start, 59 s after the end.
    after(&clock, 1);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    assert_eq!(users.calls(), 2);
}

#[tokio::test(flavor = "local")]
async fn case_23_nothing_waits_on_the_clock_while_no_call_is_in_flight() {
    let (clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);

    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());
    // bob is no user.
    match auth.authenticate(&local(BOB)).await {
        Err(AuthenticationError::UnknownUser { uid: 1002 }) => {}
        other => panic!("not UnknownUser of 1002: {other:?}"),
    }

    after(&clock, 3600);
    assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());

    // Every call has returned.
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(clock.next_deadline(), None);
}

/// Fails unless the result is the failure of a lookup of `ALICE` with that fault.
fn assert_the_failure(fault: Fault, result: Result<Identity, AuthenticationError>, when: &str) {
    match (fault, result) {
        (Fault::Lookup, Err(AuthenticationError::Lookup { uid: 1001, .. })) => {}
        (
            Fault::Panic,
            Err(AuthenticationError::LookupStopped {
                uid: 1001,
                source: Some(cause),
            }),
        ) => assert!(cause.is_panic(), "{when}"),
        (fault, other) => panic!("not the failure of the fault {fault:?}, {when}: {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_64_a_kept_answer_that_ran_out_never_stands_in_for_a_failed_lookup() {
    let texts = [
        (Fault::Lookup, "the user id 1001 could not be looked up"),
        (
            Fault::Panic,
            "the lookup of the user id 1001 did not finish",
        ),
    ];
    for (fault, text) in texts {
        let (clock, users, auth) = world();
        let map = map(&[], &[("team", &[(g("eng"), MEMBER)])]);
        users.set(ALICE, "alice", ["eng"]);
        assert_eq!(identity_of(auth.authenticate(&local(ALICE)).await), alice());

        // The user database fails from now on.
        users.fault(ALICE, fault);

        // (a) The kept answer is used and the user database is not asked.
        after(&clock, 59);
        assert_eq!(
            identity_of(auth.authenticate(&local(ALICE)).await),
            alice(),
            "{fault:?}"
        );
        match admit(&auth, &map, &local(ALICE), &start("team")).await {
            Ok(admitted) => assert_eq!(admitted.scope, scope(&[("team", MEMBER)]), "{fault:?}"),
            Err(error) => panic!("alice is refused at 59 s, {fault:?}: {error:?}"),
        }
        assert_eq!(users.calls(), 1, "{fault:?}");

        // (b) The answer that ran out is never used, and a failure is not kept.
        after(&clock, 1);
        assert_the_failure(
            fault,
            auth.authenticate(&local(ALICE)).await,
            "at 60 s, the first call",
        );
        assert_eq!(users.calls(), 2, "{fault:?}");
        assert_the_failure(
            fault,
            auth.authenticate(&local(ALICE)).await,
            "at 60 s, the second call",
        );
        assert_eq!(users.calls(), 3, "{fault:?}");

        // (c)
        match admit(&auth, &map, &local(ALICE), &start("team")).await {
            Err(error) => {
                assert_eq!(error.code(), ErrorCode::Internal, "{fault:?}");
                assert_eq!(
                    ApiError::from(error),
                    ApiError::new(ErrorCode::Internal, text),
                    "{fault:?}"
                );
            }
            Ok(admitted) => panic!("alice is admitted at 60 s, {fault:?}: {admitted:?}"),
        }
        assert_eq!(users.calls(), 4, "{fault:?}");

        // (d)
        after(&clock, 3600);
        assert_the_failure(
            fault,
            auth.authenticate(&local(ALICE)).await,
            "an hour later",
        );
        assert_eq!(users.calls(), 5, "{fault:?}");

        // (e) The user database answers again.
        users.set(ALICE, "alice", ["staff"]);
        assert_eq!(
            identity_of(auth.authenticate(&local(ALICE)).await),
            Identity::new("alice", ["staff"]),
            "{fault:?}"
        );
        assert_eq!(users.calls(), 6, "{fault:?}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_65_an_owner_whose_lookup_fails_is_let_in_without_the_answer_that_ran_out() {
    for fault in [Fault::Lookup, Fault::Panic] {
        let (clock, users, auth) = world();
        let m = map(&[], &[("demo", &[])]);
        users.set(DAEMON, "pero", ["pero"]);
        assert_eq!(
            identity_of(auth.authenticate(&local(DAEMON)).await),
            Identity::owner("pero", ["pero"])
        );

        users.fault(DAEMON, fault);

        // (a)
        after(&clock, 59);
        assert_eq!(
            identity_of(auth.authenticate(&local(DAEMON)).await),
            Identity::owner("pero", ["pero"]),
            "{fault:?}"
        );
        assert_eq!(users.calls(), 1, "{fault:?}");

        // (b) Without the name and the groups of the answer that ran out.
        after(&clock, 1);
        assert_eq!(
            identity_of(auth.authenticate(&local(DAEMON)).await),
            Identity::owner("uid:501", none()),
            "{fault:?}"
        );
        assert_eq!(users.calls(), 2, "{fault:?}");
        assert_eq!(
            identity_of(auth.authenticate(&local(DAEMON)).await),
            Identity::owner("uid:501", none()),
            "{fault:?}"
        );
        assert_eq!(users.calls(), 3, "{fault:?}");

        // (c)
        match admit(&auth, &m, &local(DAEMON), &start("demo")).await {
            Ok(admitted) => {
                assert_eq!(
                    admitted.identity,
                    Identity::owner("uid:501", none()),
                    "{fault:?}"
                );
                assert_eq!(
                    admitted.scope,
                    scope(&[("demo", ADMINISTRATOR)]),
                    "{fault:?}"
                );
                assert_eq!(
                    admitted.identity.actor(),
                    Actor::User {
                        name: "uid:501".to_owned()
                    },
                    "{fault:?}"
                );
            }
            Err(error) => panic!("the user of the daemon is refused, {fault:?}: {error:?}"),
        }
        assert_eq!(users.calls(), 4, "{fault:?}");

        // (d)
        users.set(DAEMON, "pero", ["pero"]);
        assert_eq!(
            identity_of(auth.authenticate(&local(DAEMON)).await),
            Identity::owner("pero", ["pero"]),
            "{fault:?}"
        );
        assert_eq!(users.calls(), 5, "{fault:?}");
    }
}
