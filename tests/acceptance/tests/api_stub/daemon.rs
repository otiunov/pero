//! Cases 43 to 55: `daemon_status`, `secret_names` and `space_vars` in every cell of their
//! rows of the daemon table of 016 (specification, Q1 to Q10, with X2, X3, G4 and V3).

use pero_api::stub::{DEFAULT_VERSION, Seed};
use pero_contracts::api::{
    DaemonStatus, DaemonStatusRequest, SpaceStatus, daemon_version, decode_response,
};

use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, FRANK, SPACES, Started, USERS, assert_exactly,
    assert_is, base, base_level, inherit, json, load, no_space, ok_json, only_dave, plain, show,
    start,
};
use crate::values::{ST_ALICE, ST_BOB, ST_CAROL, ST_DAVE, ST_ERIN, ST_I_CAROL, ST_I_FRANK};

/// The status that an answer with the status 200 holds.
#[track_caller]
fn status_of(what: &str, answer: &Answer) -> DaemonStatus {
    assert_eq!(answer.0, 200, "{what}: {}", show(answer));
    match decode_response::<DaemonStatusRequest>(answer.0, &answer.1) {
        Ok(status) => status,
        Err(error) => panic!("{what}: the answer is no status of the daemon: {error}"),
    }
}

/// The request of `secret_names` and of `space_vars` for a space.
fn of_space(name: &str) -> String {
    format!(r#"{{"space":"{name}"}}"#)
}

/// The answers of `secret_names` for `BASE`, which depend on the space alone (cases 49, 51).
fn base_secrets(name: &str) -> &'static str {
    match name {
        // The first text of 016, Ex24: the secret of the child is not in it.
        "team" => r#"{"space":"team","secrets":["PORTAL_TOKEN","S3_KEY"]}"#,
        "sandbox" => r#"{"space":"sandbox","secrets":["PORTAL_TOKEN","REPORT_KEY","S3_KEY"]}"#,
        "archive" => r#"{"space":"archive","secrets":[]}"#,
        "system" => r#"{"space":"system","secrets":[]}"#,
        other => panic!("BASE has no space {other}"),
    }
}

/// The answers of `space_vars` for `BASE`, which depend on the space alone (cases 52, 54).
fn base_vars(name: &str) -> &'static str {
    match name {
        // The third text of 016, Ex24.
        "team" => {
            r#"{"space":"team","vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}"#
        }
        // Its own `BUCKET`, a variable with an empty value, and the variable of the parent.
        "sandbox" => {
            r#"{"space":"sandbox","vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"}}"#
        }
        "archive" => r#"{"space":"archive","vars":{}}"#,
        "system" => r#"{"space":"system","vars":{}}"#,
        other => panic!("BASE has no space {other}"),
    }
}

/// The answers of `secret_names` for `INHERIT` (case 50).
const INHERIT_SECRETS: [(&str, &str); 4] = [
    ("prod", r#"{"space":"prod","secrets":["DB_PASSWORD"]}"#),
    (
        "dev",
        r#"{"space":"dev","secrets":["DB_PASSWORD","DEV_TOKEN"]}"#,
    ),
    ("lab", r#"{"space":"lab","secrets":["DB_PASSWORD"]}"#),
    ("other", r#"{"space":"other","secrets":[]}"#),
];

/// The answers of `space_vars` for `INHERIT` (case 53).
const INHERIT_VARS: [(&str, &str); 4] = [
    (
        "prod",
        r#"{"space":"prod","vars":{"BUCKET":"prod-bucket","REGION":"eu"}}"#,
    ),
    (
        "dev",
        r#"{"space":"dev","vars":{"BUCKET":"prod-bucket","REGION":"us"}}"#,
    ),
    (
        "lab",
        r#"{"space":"lab","vars":{"BUCKET":"prod-bucket","REGION":"eu"}}"#,
    ),
    (
        "other",
        r#"{"space":"other","vars":{"BUCKET":"default","REGION":"eu"}}"#,
    ),
];

/// The calls of the cases 45, 50 and 53 on one stub of `INHERIT`, each with its expected
/// bytes. `after` is called after every call.
fn inherit_calls(started: &Started, after: impl Fn(&str)) {
    for (uid, user, expected) in [(CAROL, "carol", ST_I_CAROL), (FRANK, "frank", ST_I_FRANK)] {
        let what = format!("daemon_status by {user}");
        assert_exactly(&what, &started.call(uid, "daemon_status", "{}"), expected);
        after(&what);
    }
    for (command, table) in [
        ("secret_names", INHERIT_SECRETS),
        ("space_vars", INHERIT_VARS),
    ] {
        for (name, expected) in table {
            let what = format!("{command} of {name} by carol");
            assert_exactly(
                &what,
                &started.call(CAROL, command, &of_space(name)),
                expected,
            );
            after(&what);
        }
        // `frank` is a reader of `dev` and has no level in its parent: the same bytes.
        let (_, of_dev) = table[1];
        let what = format!("{command} of dev by frank");
        assert_exactly(
            &what,
            &started.call(FRANK, command, &of_space("dev")),
            of_dev,
        );
        after(&what);
    }
}

/// The cells `not_found`, `invalid` and `conflict` of `secret_names` and of `space_vars`
/// (cases 51 and 54): a success with the bytes of the space, or a space that is not visible.
fn assert_a_success_or_a_hidden_space(command: &str, expected: fn(&str) -> &'static str) {
    let started = start(base());
    for (uid, user) in USERS {
        for name in SPACES {
            let what = format!("{command} of {name} by {user}");
            let answer = started.call(uid, command, &of_space(name));
            assert!(
                answer.0 != 409 && answer.0 != 422,
                "{what}: {}",
                show(&answer)
            );
            if base_level(uid, name).is_some() {
                assert_exactly(&what, &answer, expected(name));
            } else {
                assert_is(&what, &answer, &no_space(name));
            }
        }
    }
    started.assert_unchanged();
}

// ---------------------------------------------------------------------------------------
// daemon_status
// ---------------------------------------------------------------------------------------

#[test]
fn case_43_daemon_status_shows_the_spaces_of_the_caller_with_what_they_inherit() {
    let started = start(base());
    // The first value of 016, Ex22: `sandbox` names its parent and shows the two pools of
    // `team` with the numbers of `team`.
    assert_exactly(
        "daemon_status by bob",
        &started.call(BOB, "daemon_status", "{}"),
        ST_BOB,
    );
    started.assert_unchanged();
}

#[test]
fn case_44_daemon_status_has_the_level_of_the_caller_and_hides_a_parent_without_one() {
    let started = start(base());
    let statuses = [
        // Four spaces with the level `administrator`, `system` among them.
        (CAROL, "carol", ST_CAROL),
        (ALICE, "alice", ST_ALICE),
        // `sandbox` alone, without the member `parent`, with the time zone and the pools that
        // it takes from `team`.
        (ERIN, "erin", ST_ERIN),
        (DAVE, "dave", ST_DAVE),
    ];
    for (uid, user, expected) in statuses {
        assert_exactly(
            &format!("daemon_status by {user}"),
            &started.call(uid, "daemon_status", "{}"),
            expected,
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_45_a_space_takes_its_zone_and_its_pools_from_the_nearest_that_has_them() {
    let started = start(inherit());
    // `dev` has the zone of `prod`, its own pool `browsers`, the pool `db` of `prod` and the
    // pool `gpu` of the daemon; `lab` has its own zone and the pools `browsers` and `db` of
    // `prod`; `other` has `UTC` and the two pools of the daemon; `prod` has `schedules_on`
    // false, and its children have `true`.
    assert_exactly(
        "daemon_status by carol",
        &started.call(CAROL, "daemon_status", "{}"),
        ST_I_CAROL,
    );
    // `dev` without `parent`.
    assert_exactly(
        "daemon_status by frank",
        &started.call(FRANK, "daemon_status", "{}"),
        ST_I_FRANK,
    );
    started.assert_unchanged();
}

#[test]
fn case_46_a_space_with_nothing_set_has_the_defaults() {
    let started = start(plain());
    let status = status_of(
        "daemon_status by carol",
        &started.call(CAROL, "daemon_status", "{}"),
    );
    assert_eq!(status.version, DEFAULT_VERSION);
    assert_eq!(status.steps, load(8, 0, 0));
    let expected: SpaceStatus = match serde_json::from_str(
        r#"{"space":"plain","level":"administrator","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}}"#,
    ) {
        Ok(expected) => expected,
        Err(error) => panic!("the expected space is no status of a space: {error}"),
    };
    assert_eq!(status.spaces, [expected]);
    started.assert_unchanged();
}

#[test]
fn case_47_the_version_and_the_global_load_are_the_same_for_every_caller() {
    let started = start(base());
    for (uid, user) in USERS {
        let what = format!("daemon_status by {user}");
        let with_object = started.call(uid, "daemon_status", "{}");
        let without_body = started.call(uid, "daemon_status", "");
        assert_is(&format!("{what} with no body"), &without_body, &with_object);

        let body = ok_json(&what, &with_object);
        assert_eq!(
            daemon_version(&with_object.1),
            Some("0.1.0".to_owned()),
            "{what}"
        );
        assert_eq!(body.get("version"), Some(&json(r#""0.1.0""#)), "{what}");
        assert_eq!(
            body.get("steps"),
            Some(&json(r#"{"limit":8,"running":3,"waiting":2}"#)),
            "{what}"
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_48_daemon_status_is_a_success_with_exactly_the_spaces_of_the_caller() {
    /// One call: the status 200, and one entry for every expected space and no other.
    fn assert_spaces(started: &Started, uid: u32, user: &str, expected: &[&str]) {
        let what = format!("daemon_status by {user}");
        let status = status_of(&what, &started.call(uid, "daemon_status", "{}"));
        let found: Vec<&str> = status
            .spaces
            .iter()
            .map(|entry| entry.space.as_str())
            .collect();
        assert_eq!(found, expected, "{what}");
    }

    let started = start(base());
    for (uid, user) in USERS {
        // In the order of the names, as `DaemonStatus::new` gives them (Q1).
        let mut expected: Vec<&str> = SPACES
            .into_iter()
            .filter(|name| base_level(uid, name).is_some())
            .collect();
        expected.sort_unstable();
        assert_spaces(&started, uid, user, &expected);

        // Each with the level of the caller in it (Q2).
        let status = status_of(user, &started.call(uid, "daemon_status", "{}"));
        for entry in &status.spaces {
            assert_eq!(
                Some(entry.level),
                base_level(uid, entry.space.as_str()),
                "the level of {user} in {}",
                entry.space
            );
        }
    }
    started.assert_unchanged();

    let started = start(inherit());
    assert_spaces(&started, CAROL, "carol", &["dev", "lab", "other", "prod"]);
    assert_spaces(&started, FRANK, "frank", &["dev"]);
    started.assert_unchanged();

    let started = start(plain());
    assert_spaces(&started, CAROL, "carol", &["plain"]);
    started.assert_unchanged();

    let started = start(only_dave());
    assert_spaces(&started, DAVE, "dave", &[]);
    started.assert_unchanged();
}

// ---------------------------------------------------------------------------------------
// secret_names
// ---------------------------------------------------------------------------------------

#[test]
fn case_49_secret_names_answers_the_names_of_the_parent_and_of_the_space() {
    let started = start(base());
    let calls = [
        (BOB, "team"),
        (BOB, "sandbox"),
        // `erin` has no level in the parent, and gets the same bytes.
        (ERIN, "sandbox"),
        (BOB, "archive"),
    ];
    for (uid, name) in calls {
        assert_exactly(
            &format!("secret_names of {name} by the user id {uid}"),
            &started.call(uid, "secret_names", &of_space(name)),
            base_secrets(name),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_50_secret_names_of_a_parent_of_its_children_and_of_a_space_alone() {
    let started = start(inherit());
    for (name, expected) in INHERIT_SECRETS {
        assert_exactly(
            &format!("secret_names of {name} by carol"),
            &started.call(CAROL, "secret_names", &of_space(name)),
            expected,
        );
    }
    let (_, of_dev) = INHERIT_SECRETS[1];
    assert_exactly(
        "secret_names of dev by frank",
        &started.call(FRANK, "secret_names", &of_space("dev")),
        of_dev,
    );
    started.assert_unchanged();
}

#[test]
fn case_51_secret_names_is_a_success_or_a_hidden_space_for_every_caller() {
    assert_a_success_or_a_hidden_space("secret_names", base_secrets);
}

// ---------------------------------------------------------------------------------------
// space_vars
// ---------------------------------------------------------------------------------------

#[test]
fn case_52_space_vars_answers_the_variables_where_the_nearer_one_wins() {
    let started = start(base());
    let calls = [
        (BOB, "team"),
        (BOB, "sandbox"),
        // `erin` has no level in the parent, and gets the same bytes.
        (ERIN, "sandbox"),
        (BOB, "archive"),
    ];
    for (uid, name) in calls {
        assert_exactly(
            &format!("space_vars of {name} by the user id {uid}"),
            &started.call(uid, "space_vars", &of_space(name)),
            base_vars(name),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_53_space_vars_of_the_daemon_of_a_parent_and_of_a_space() {
    let started = start(inherit());
    for (name, expected) in INHERIT_VARS {
        assert_exactly(
            &format!("space_vars of {name} by carol"),
            &started.call(CAROL, "space_vars", &of_space(name)),
            expected,
        );
    }
    let (_, of_dev) = INHERIT_VARS[1];
    assert_exactly(
        "space_vars of dev by frank",
        &started.call(FRANK, "space_vars", &of_space("dev")),
        of_dev,
    );
    started.assert_unchanged();
}

#[test]
fn case_54_space_vars_is_a_success_or_a_hidden_space_for_every_caller() {
    assert_a_success_or_a_hidden_space("space_vars", base_vars);
}

#[test]
fn case_55_the_read_commands_of_the_daemon_change_nothing() {
    let started = start(inherit());
    let seed: Seed = inherit();
    inherit_calls(&started, |what| {
        assert_eq!(started.stub.snapshot(), seed, "after {what}");
    });
    assert_exactly(
        "daemon_status by carol after every call",
        &started.call(CAROL, "daemon_status", "{}"),
        ST_I_CAROL,
    );
    started.assert_unchanged();
}
