//! The way of a command: the cases 45 to 49.

use std::error::Error;

use pero_access::{AccessError, Admitted, AuthenticationError, Authenticator, Identity, admit};
use pero_contracts::SpaceName;
use pero_contracts::api::{AccessLevel, Command};
use pero_contracts::state::Actor;
use pero_platform::UserError;

use crate::support::{
    ADMINISTRATOR, ALICE, AWAY, BOB, Checked, Fixed, MEMBER, READER, Recording, SAMPLE_SPACES,
    alice, bob, list, list_in, local, none, now, reload, reload_in, sample, scope, space, start,
    status, world,
};

#[tokio::test(flavor = "local")]
async fn case_45_a_caller_with_the_level_is_admitted_with_its_identity_and_its_scope() {
    let (_clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);

    match admit(&auth, &sample(), &local(ALICE), &start("team")).await {
        Ok(admitted) => {
            assert_eq!(
                admitted,
                Admitted {
                    identity: alice(),
                    scope: scope(&[("team", MEMBER)]),
                }
            );
            assert_eq!(
                admitted.identity.actor(),
                Actor::User {
                    name: "alice".to_owned()
                }
            );
        }
        Err(error) => panic!("alice is refused: {error:?}"),
    }
}

/// The three errors of authentication of case 46, each built anew: none can be copied.
fn errors_of_authentication() -> [AuthenticationError; 3] {
    [
        AuthenticationError::UnknownUser { uid: 7 },
        AuthenticationError::Lookup {
            uid: 7,
            source: UserError::Lookup {
                uid: 7,
                source: std::io::Error::other(AWAY),
            },
        },
        AuthenticationError::LookupStopped {
            uid: 7,
            source: None,
        },
    ]
}

#[test]
fn case_46_a_caller_without_an_identity_is_refused_before_the_check() {
    for (inner, twin) in errors_of_authentication()
        .into_iter()
        .zip(errors_of_authentication())
    {
        // The text and the source of the inner error, read from its twin.
        let text = twin.to_string();
        let source = twin.source().map(ToString::to_string);

        let fixed = Fixed::new(Err(inner));
        let recording = Recording::new(Ok(scope(&[])));
        match now(admit(&fixed, &recording, &local(7), &start("team"))) {
            Err(error @ AccessError::Authentication(_)) => {
                assert_eq!(error.to_string(), text);
                assert_eq!(error.source().map(ToString::to_string), source, "{text}");
            }
            other => panic!("not Authentication for the error {text:?}: {other:?}"),
        }
        assert_eq!(fixed.calls(), 1, "{text}");
        assert!(recording.checked().is_empty(), "{text}");
    }
}

/// The way of one request with `Fixed(Ok(alice))` and `Recording(Ok({}))`, both new: how
/// often the authenticator was called, and the calls of the authorizer.
fn way_of<C: Command>(request: &C) -> (usize, Vec<Checked>) {
    let fixed = Fixed::new(Ok(alice()));
    let recording = Recording::new(Ok(scope(&[])));
    match now(admit(&fixed, &recording, &local(7), request)) {
        Ok(admitted) => assert_eq!(
            admitted,
            Admitted {
                identity: alice(),
                scope: scope(&[]),
            },
            "{}",
            C::NAME
        ),
        Err(error) => panic!("{} is refused: {error:?}", C::NAME),
    }
    (fixed.calls(), recording.checked())
}

/// One call of the check with `alice`.
fn with_alice(space_name: Option<&str>, level: AccessLevel) -> Vec<Checked> {
    vec![(alice(), space_name.map(space), level)]
}

#[test]
fn case_47_the_check_gets_the_identity_the_space_of_the_request_and_the_level_of_the_command() {
    assert_eq!(
        way_of(&start("team")),
        (1, with_alice(Some("team"), MEMBER))
    );
    assert_eq!(way_of(&list()), (1, with_alice(None, READER)));
    assert_eq!(
        way_of(&list_in("prod")),
        (1, with_alice(Some("prod"), READER))
    );
    assert_eq!(way_of(&reload()), (1, with_alice(None, MEMBER)));
    assert_eq!(
        way_of(&reload_in("team")),
        (1, with_alice(Some("team"), MEMBER))
    );
    assert_eq!(way_of(&status()), (1, with_alice(None, READER)));
}

/// `admit` of one request with `Fixed(Ok(bob))`, new for the call, and SAMPLE.
fn bob_sends<C: Command>(request: &C) -> Result<Admitted, AccessError> {
    let fixed = Fixed::new(Ok(bob()));
    now(admit(&fixed, &sample(), &local(7), request))
}

/// The space of `AccessError::NotVisible`; every other result fails the test.
fn not_visible(result: Result<Admitted, AccessError>) -> SpaceName {
    match result {
        Err(AccessError::NotVisible { space }) => space,
        other => panic!("not NotVisible: {other:?}"),
    }
}

#[test]
fn case_48_the_refusals_of_the_check_become_the_refusals_of_the_command() {
    assert_eq!(
        not_visible(bob_sends(&start("alice-dev"))),
        space("alice-dev")
    );
    assert_eq!(not_visible(bob_sends(&start("nowhere"))), space("nowhere"));

    match bob_sends(&start("team")) {
        Err(AccessError::Forbidden {
            command,
            space: refused,
            level,
            needed,
        }) => {
            assert_eq!(command, "run_start");
            assert_eq!(refused, space("team"));
            assert_eq!(level, READER);
            assert_eq!(needed, MEMBER);
        }
        other => panic!("not Forbidden: {other:?}"),
    }

    match bob_sends(&reload_in("team")) {
        Err(AccessError::Forbidden { command, .. }) => assert_eq!(command, "daemon_reload"),
        other => panic!("not Forbidden: {other:?}"),
    }

    // A reader may list.
    if let Err(error) = bob_sends(&list_in("team")) {
        panic!("bob, a reader, may not list: {error:?}");
    }
}

/// `admit` with SAMPLE; a refusal fails the test.
async fn admitted<N: Authenticator, C: Command>(auth: &N, uid: u32, request: &C) -> Admitted {
    match admit(auth, &sample(), &local(uid), request).await {
        Ok(admitted) => admitted,
        Err(error) => panic!("the user id {uid} is refused {}: {error:?}", C::NAME),
    }
}

#[tokio::test(flavor = "local")]
async fn case_49_a_request_without_a_space_is_admitted_with_the_spaces_of_the_caller() {
    let (_clock, users, auth) = world();
    users.set(ALICE, "alice", ["eng"]);
    users.set(BOB, "bob", ["eng"]);
    users.set(1006, "eve", ["guests"]);
    users.set(1007, "carol", none());

    assert_eq!(
        admitted(&auth, BOB, &list()).await.scope,
        scope(&[("prod", READER), ("team", READER)])
    );

    let of_bob = admitted(&auth, BOB, &reload()).await;
    assert_eq!(of_bob.scope, scope(&[]));
    assert_eq!(of_bob.identity, bob());

    assert_eq!(
        admitted(&auth, ALICE, &reload()).await.scope,
        scope(&[("alice-dev", MEMBER), ("team", MEMBER)])
    );

    // A caller with a level nowhere is admitted.
    let of_eve = admitted(&auth, 1006, &status()).await;
    assert_eq!(of_eve.scope, scope(&[]));
    assert_eq!(of_eve.identity, Identity::new("eve", ["guests"]));

    // Without `system`.
    assert_eq!(
        admitted(&auth, ALICE, &status()).await.scope,
        scope(&[("alice-dev", MEMBER), ("prod", READER), ("team", MEMBER)])
    );

    // Five spaces, `system` among them, each with `administrator`.
    let every_space: Vec<_> = SAMPLE_SPACES
        .iter()
        .map(|name| (*name, ADMINISTRATOR))
        .collect();
    let of_carol = admitted(&auth, 1007, &status()).await;
    assert_eq!(of_carol.scope, scope(&every_space));
    assert_eq!(of_carol.scope.level(&space("system")), Some(ADMINISTRATOR));
}
