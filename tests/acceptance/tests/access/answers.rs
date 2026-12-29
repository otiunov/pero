//! The answers of the API, and a daemon with no mapping at all: the cases 50 to 52 and 54.

use pero_access::{AccessError, Admitted, Identity, admit};
use pero_contracts::api::{ApiError, ErrorCode};
use pero_platform::UserError;

use crate::support::{
    ADMINISTRATOR, ALICE, AWAY, BOB, DAEMON, Fault, Fixed, MEMBER, bob, chain, local, map, now,
    sample, scope, start, status, u, world,
};

/// The refusal of a result of `admit`; an admitted caller fails the test.
fn refusal(result: Result<Admitted, AccessError>, who: &str) -> AccessError {
    match result {
        Err(error) => error,
        Ok(admitted) => panic!("{who} is admitted: {admitted:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_50_every_refusal_has_its_error_kind_its_status_and_its_text() {
    let (_clock, users, auth) = world();
    users.set(BOB, "bob", ["eng"]);
    users.fault(1003, Fault::Lookup);
    users.fault(1004, Fault::Panic);
    users.fault(1005, Fault::NameNotUtf8);
    let sample = sample();

    let expected = [
        (
            BOB,
            "team",
            ErrorCode::Forbidden,
            403,
            "run_start needs the level member in the space team, and the caller has the level reader",
        ),
        (
            BOB,
            "alice-dev",
            ErrorCode::NotFound,
            404,
            "no space alice-dev is visible to the caller",
        ),
        (
            BOB,
            "nowhere",
            ErrorCode::NotFound,
            404,
            "no space nowhere is visible to the caller",
        ),
        // Who is calling is asked before the space.
        (
            1009,
            "nowhere",
            ErrorCode::Unauthenticated,
            401,
            "no user has the user id 1009",
        ),
        (
            1003,
            "team",
            ErrorCode::Internal,
            500,
            "the user id 1003 could not be looked up",
        ),
        (
            1004,
            "team",
            ErrorCode::Internal,
            500,
            "the lookup of the user id 1004 did not finish",
        ),
        (
            1005,
            "nowhere",
            ErrorCode::Internal,
            500,
            "the user id 1005 could not be looked up",
        ),
    ];
    for (uid, space_name, code, status, text) in expected {
        let who = format!("the user id {uid} in {space_name}");
        let error = refusal(
            admit(&auth, &sample, &local(uid), &start(space_name)).await,
            &who,
        );
        assert_eq!(error.code(), code, "{who}");
        assert_eq!(error.to_string(), text, "{who}");

        let answer = ApiError::from(error);
        assert_eq!(answer.status(), status, "{who}");
        assert_eq!(answer, ApiError::new(code, text), "{who}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_51_the_cause_of_a_failed_lookup_is_in_the_chain_and_not_in_the_answer() {
    let (_clock, users, auth) = world();
    users.fault(1003, Fault::Lookup);

    let error = refusal(
        admit(&auth, &sample(), &local(1003), &start("team")).await,
        "the user id 1003",
    );

    // The second text is the one that `pero-platform` gives its own error, `cannot look up
    // the user with id 1003`, read from a value of it and not written out.
    let text_of_the_cause = UserError::Lookup {
        uid: 1003,
        source: std::io::Error::other(AWAY),
    }
    .to_string();
    assert_eq!(
        chain(&error),
        [
            "the user id 1003 could not be looked up".to_owned(),
            text_of_the_cause,
            AWAY.to_owned(),
        ]
    );

    let answer = ApiError::from(error);
    assert!(
        !answer.message.contains("directory"),
        "the answer holds the cause: {}",
        answer.message
    );
}

#[test]
fn case_52_the_answer_does_not_tell_a_space_that_is_not_there_from_one_that_is_hidden() {
    // `with` holds the space `ghost`, `without` does not: the maps of case 34.
    let with = map(&[], &[("ghost", &[(u("alice"), MEMBER)])]);
    let without = map(&[], &[("team", &[(u("alice"), MEMBER)])]);

    let answers = [with, without].map(|m| {
        let fixed = Fixed::new(Ok(bob()));
        let error = refusal(
            now(admit(&fixed, &m, &local(7), &start("ghost"))),
            "bob in ghost",
        );
        ApiError::from(error)
    });

    assert_eq!(answers[0], answers[1]);
    assert_eq!(
        answers[0],
        ApiError::new(
            ErrorCode::NotFound,
            "no space ghost is visible to the caller"
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_54_a_daemon_without_any_configuration_of_access_serves_its_owners_only() {
    let (_clock, users, auth) = world();
    users.set(DAEMON, "pero", ["pero"]);
    users.set(0, "root", ["wheel"]);
    users.set(ALICE, "alice", ["eng", "pero"]);
    // As a daemon without any configuration of access has it.
    let m = map(&[], &[("demo", &[])]);

    assert!(!m.names_other_than("pero"));

    // The user of the daemon: this is what the frozen tests of 020 need.
    match admit(&auth, &m, &local(DAEMON), &start("demo")).await {
        Ok(admitted) => assert_eq!(
            admitted,
            Admitted {
                identity: Identity::owner("pero", ["pero"]),
                scope: scope(&[("demo", ADMINISTRATOR)]),
            }
        ),
        Err(error) => panic!("the user of the daemon is refused: {error:?}"),
    }

    // The user id 0.
    match admit(&auth, &m, &local(0), &start("demo")).await {
        Ok(admitted) => assert_eq!(
            admitted,
            Admitted {
                identity: Identity::owner("root", ["wheel"]),
                scope: scope(&[("demo", ADMINISTRATOR)]),
            }
        ),
        Err(error) => panic!("the user id 0 is refused: {error:?}"),
    }

    // alice, who is in the group of the user of the daemon.
    let error = refusal(
        admit(&auth, &m, &local(ALICE), &start("demo")).await,
        "alice in demo",
    );
    assert_eq!(
        ApiError::from(error),
        ApiError::new(
            ErrorCode::NotFound,
            "no space demo is visible to the caller"
        )
    );
    match admit(&auth, &m, &local(ALICE), &status()).await {
        Ok(admitted) => assert_eq!(admitted.scope, scope(&[])),
        Err(error) => panic!("alice is refused daemon_status: {error:?}"),
    }

    // A user id without a user.
    let error = refusal(
        admit(&auth, &m, &local(1009), &start("demo")).await,
        "the user id 1009",
    );
    assert_eq!(error.code(), ErrorCode::Unauthenticated);
}
