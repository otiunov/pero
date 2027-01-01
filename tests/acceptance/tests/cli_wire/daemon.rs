//! Cases 21 and 22: the four commands against a `pero daemon` process, and the same comparison
//! against the stub engine (specification, RD1 to RD3, D12 and section 8).
//!
//! Both cases use `SHOWS` of `support`: the case asks what answers on the socket itself, then
//! lets `pero` ask, and compares what `pero` shows with the answer that the case got. Case 21
//! asserts no side and compares no text of the daemon, so it holds for the skeleton of today,
//! which serves none of the four commands, and for the daemon of 300, which serves them.
//! Case 22 asserts the side of each row against the stub, so both sides are seen to run.
//!
//! Every row names a request that any daemon answers the same twice: three reads, and a
//! reload of a space that is not there.

use pero_acceptance::Sandbox;

use crate::support::{Side, secret, shows, space, stub, team_seed, var};

/// The four rows of `SHOWS` in both cases: the arguments of `pero`, the API command and the
/// body of its request.
const ROWS: [(&[&str], &str, &str); 4] = [
    (&["status"], "daemon_status", "{}"),
    (
        &["reload", "ghost"],
        "daemon_reload",
        r#"{"space":"ghost"}"#,
    ),
    (
        &["secrets", "ghost"],
        "secret_names",
        r#"{"space":"ghost"}"#,
    ),
    (&["vars", "ghost"], "space_vars", r#"{"space":"ghost"}"#),
];

#[test]
fn case_21_the_four_show_what_a_daemon_process_answers_and_do_not_disturb_it() {
    // A real `pero daemon` process of the build, on an empty spaces root.
    let sb = Sandbox::new();
    let daemon = sb.start_daemon();

    for (args, name, body) in ROWS {
        // Whichever side the row takes: no side is asserted.
        let _side = shows(&sb, args, name, body);
    }

    let end = daemon.terminate();
    assert_eq!(end.code, Some(0), "{end:?}");
    assert!(
        !end.stderr.lines().any(|line| line.starts_with("pero: ")),
        "{end:?}"
    );
}

#[test]
fn case_22_the_same_comparison_takes_both_sides_against_the_stub() {
    let team = space("team");
    let on = stub(
        team_seed()
            .secret(&team, secret("API_TOKEN"))
            .var(&team, var("REGION"), "eu"),
    );

    let expected = [Side::Answer, Side::Error, Side::Error, Side::Error];
    for ((args, name, body), side) in ROWS.into_iter().zip(expected) {
        assert_eq!(shows(&on.sb, args, name, body), side, "{args:?}");
    }
    let team_rows: [(&[&str], &str); 2] = [
        (&["secrets", "team"], "secret_names"),
        (&["vars", "team"], "space_vars"),
    ];
    for (args, name) in team_rows {
        assert_eq!(
            shows(&on.sb, args, name, r#"{"space":"team"}"#),
            Side::Answer,
            "{args:?}"
        );
    }

    on.stop();
}
