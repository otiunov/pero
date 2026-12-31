//! Case 83: the reload behind the real server, on a socket (specification, RL1, RL12, RL14 and
//! SF3).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. What a call in the test
//! process cannot show: that the stub with its folders crosses to the server thread, that the
//! served clone sees a folder that the test puts in place on its own thread, and that the
//! caller is the peer of the connection. So the seed names the user id of the test itself,
//! whatever it is, the user id 0 included.
//!
//! The test starts no process and sends no signal. It waits only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness. The only socket
//! is the Unix socket of the `Sandbox`, in its temporary folder.

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::{FolderSeed, Seed};
use pero_contracts::api::{AccessLevel, ManagedBy, command_path};
use pero_platform::current_uid;

use crate::expect::{assert_files, removed};
use crate::seeds::s1_record;
use crate::support::{
    Answer, S, assert_is, assert_json, fu, path, rec, refused_request, secret, space, start, t1,
    var,
};
use crate::values::{N2, N3};

/// The answer of the first reload, which the contract and the seed fix whole.
const FIRST: &str = r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]},{"space":"team","file":"/srv/pero/spaces/team/portal/pero/other.yaml","outcome":"rejected","findings":[{"layer":"file","message":"cannot read /srv/pero/spaces/team/portal/pero/other.yaml: permission denied"}]}]}"#;

/// `SERVED` of the test cases: the user of the test under the name `me`, a member of `team`,
/// which has its variable and its secret, the record of S1, and the folder of row 37.
fn served_seed(me: u32) -> Seed {
    let team = space("team");
    let other = path("P/pero/other.yaml");
    Seed::new()
        .user(me, "me")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "me", AccessLevel::Member)
        .var(&team, var("NIGHTLY_BUCKET"), "nightly-exports")
        .secret(&team, secret("REPORT_KEY"))
        .workflow(s1_record(), N2)
        .folder(
            &team,
            FolderSeed::new(S)
                .file(path("P/pero/nightly.yaml"), N3)
                .unreadable(other.clone(), fu(&other)),
        )
}

#[test]
fn case_83_the_reload_is_served_by_the_real_server_and_sees_a_folder_put_in_place() {
    let sb = Sandbox::new();
    let started = start(served_seed(current_uid()));
    // The test keeps the stub and the clock, and the server gets a clone of each.
    let served_stub = started.stub.clone();
    let served = Served::start(
        sb.socket(),
        SocketAccess::Owner,
        started.clock.clone(),
        Limits::default(),
        move || Commands::new(served_stub),
    );
    let post = |name: &str, body: &str| -> Answer {
        let answer = http_request(
            sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.as_bytes(),
        );
        (answer.status, answer.body)
    };

    let expected: serde_json::Value = match serde_json::from_str(FIRST) {
        Ok(value) => value,
        Err(error) => panic!("the answer of the case is no JSON: {error}"),
    };
    assert_json(
        "daemon_reload of team on the socket",
        &post("daemon_reload", r#"{"space":"team"}"#),
        &expected,
    );
    // On the thread of the test, while the server runs: the name that the seed gives the peer
    // of the connection is recorded.
    assert_eq!(
        started.accepted("team", "nightly"),
        Some(rec(
            "team",
            "nightly",
            3,
            N3,
            t1(),
            "me",
            "P/pero/nightly.yaml"
        ))
    );

    // The served clone sees the folder that the test puts in place on its own thread.
    started.set_folder("team", FolderSeed::new(S));
    assert_files(
        "daemon_reload without a space on the socket, after set_folder",
        &post("daemon_reload", "{}"),
        &[removed("P/pero/nightly.yaml", "nightly", 3)],
    );

    assert_is(
        "daemon_reload with the body [] on the socket",
        &post("daemon_reload", "[]"),
        &refused_request("[]"),
    );

    served.stop();
}
