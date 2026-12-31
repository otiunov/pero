//! Unit tests of `daemon_reload` of the stub engine: the cases 84 to 91 of 155-api-stub-reload,
//! which hold what the stub only shows, and three tests for what no frozen acceptance case of
//! that task can see. The cases 92 to 94 are in `stub.rs`.
//!
//! They wait for nothing (UT5): a command is polled once and must be complete. No test uses a
//! socket, a file or a runtime, and none reads a time. Every name of a secret is made up. The
//! seeds and the texts are those of the test cases of the task, written again here; no text
//! names a time zone.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{AccessLevel, Caller, ManagedBy, RunRef, command_path, route};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, PausedState, RunStatus};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{
    Clock, ContentHash, FormatVersion, Interval, ManualClock, Sleep, SpaceName, Timestamp,
    WorkflowName,
};
use serde_json::{Value, json};

use crate::server::{Commands, Dispatch};
use crate::stub::{FolderSeed, RunSeed, SPACES_ROOT, Seed, SeedError, Stub};

const ALICE: u32 = 1001;
const BOB: u32 = 1002;
const CAROL: u32 = 1003;
const DAVE: u32 = 1004;
/// A user id that no seed of these tests has.
const NOBODY: u32 = 1999;

const N2: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py\n    timeout: 10m\n";
/// Its step has the working directory `./loader`: a finding of layer 2 without a source root.
const N3: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, second draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    workdir: ./loader\n    run: uv run load.py\n    timeout: 10m\n";
const N4: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, third draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py --all\n    timeout: 20m\n";
const R1: &str = "format: 1\nname: report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n    secrets: [REPORT_KEY]\n";
const R2: &str = "format: 1\nname: report\ndescription: Wide\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n    secrets: [REPORT_KEY]\n";
const E1: &str = "format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n";

/// The folder of `team`, and two source roots in it.
const S: &str = "/srv/pero/spaces/team";
const P: &str = "/srv/pero/spaces/team/portal";
const Q: &str = "/srv/pero/spaces/team/billing";
/// The folder of `archive`.
const A: &str = "/srv/pero/spaces/archive";
/// A root outside every folder.
const OLD: &str = "/srv/pero/old/team/portal";

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn t0() -> Timestamp {
    time("2026-12-08T14:00:00.000Z")
}

fn t1() -> Timestamp {
    time("2026-12-20T09:00:00.000Z")
}

fn t2() -> Timestamp {
    time("2026-12-20T09:05:00.000Z")
}

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

fn user(name: &str) -> Actor {
    Actor::User {
        name: name.to_owned(),
    }
}

/// `P/pero/<name>`.
fn p(name: &str) -> String {
    format!("{P}/pero/{name}")
}

/// `Q/pero/<name>`.
fn q(name: &str) -> String {
    format!("{Q}/pero/{name}")
}

/// The path without its last two names.
fn root(file: &str) -> String {
    let (above, _) = file.rsplit_once('/').unwrap();
    above.rsplit_once('/').unwrap().0.to_owned()
}

/// `rec` of the test cases: a record that a reload accepted from this file.
fn rec(
    space_name: &str,
    name: &str,
    version: u32,
    text: &str,
    at: Timestamp,
    by: &str,
    file: &str,
) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space(space_name),
        workflow: workflow(name),
        version,
        hash: ContentHash::of(text.as_bytes()),
        accepted_at: at,
        accepted_by: user(by),
        through: AcceptedThrough::Reload,
        source_root: Some(root(file)),
        source_file: Some(file.to_owned()),
    }
}

/// The record of the start S1.
fn s1() -> AcceptedWorkflow {
    rec("team", "nightly", 2, N2, t0(), "alice", &p("nightly.yaml"))
}

/// The record that the start S2 adds to S1.
fn s2() -> AcceptedWorkflow {
    rec("team", "report", 5, R1, t0(), "alice", &p("report.yaml"))
}

/// `ROW` of the test cases without a record and without a folder: three members of `team`,
/// which has the variable and the secret that the texts name unless `lacks` names one.
fn row(lacks: Option<&str>) -> Seed {
    let team = space("team");
    let mut seed = Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Member)
        .grant(&team, "carol", AccessLevel::Member);
    if lacks != Some("NIGHTLY_BUCKET") {
        let name = VarName::new("NIGHTLY_BUCKET").unwrap();
        seed = seed.var(&team, name, "nightly-exports");
    }
    if lacks != Some("REPORT_KEY") {
        seed = seed.secret(&team, SecretName::new("REPORT_KEY").unwrap());
    }
    seed
}

/// The folder of `team` with these files.
fn files(files: &[(&str, &str)]) -> FolderSeed {
    files
        .iter()
        .fold(FolderSeed::new(S), |folder, (path, text)| {
            folder.file(*path, *text)
        })
}

fn start(seed: Seed) -> (Stub, ManualClock) {
    let clock = ManualClock::new(t1());
    let stub = Stub::new(seed, Arc::new(clock.clone())).unwrap();
    (stub, clock)
}

fn refused(seed: Seed) -> SeedError {
    match Stub::new(seed, Arc::new(ManualClock::new(t1()))) {
        Ok(_) => panic!("the seed is accepted"),
        Err(error) => error,
    }
}

/// The answer of a command, which must be complete at the first poll of its future.
fn call(stub: &Stub, uid: u32, name: &str, body: &str) -> (u16, Vec<u8>) {
    let info = route("POST", &command_path(name)).unwrap();
    let commands = Commands::new(stub.clone());
    let caller = Caller::Local { uid };
    let future = pin!(commands.dispatch(info, &caller, body.as_bytes()));
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("the command {name} waits"),
    }
}

/// A reload of one space, or of the spaces of the caller: the status and the body as JSON.
fn reload(stub: &Stub, uid: u32, space: Option<&str>) -> (u16, Value) {
    let body = match space {
        Some(space) => json!({ "space": space }).to_string(),
        None => "{}".to_owned(),
    };
    let (status, bytes) = call(stub, uid, "daemon_reload", &body);
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// The `files` of a reload that is answered 200.
fn reloaded(stub: &Stub, uid: u32, space: Option<&str>) -> Value {
    let (status, body) = reload(stub, uid, space);
    assert_eq!(status, 200, "{body}");
    body["files"].clone()
}

fn check(stub: &Stub, uid: u32, space: &str, yaml: &str, source_root: Option<&str>) -> Value {
    let mut body = json!({ "space": space, "yaml": yaml });
    if let Some(source_root) = source_root {
        body["source_root"] = json!(source_root);
    }
    let (status, bytes) = call(stub, uid, "workflow_check", &body.to_string());
    assert_eq!(status, 200);
    serde_json::from_slice(&bytes).unwrap()
}

fn text(value: &str) -> Value {
    serde_json::from_str(value).unwrap()
}

/// `PLAIN` of the test cases: no call of `folder`, and a record in the form of the seeds of 154.
fn plain() -> Seed {
    let team = space("team");
    let mut record = s1();
    record.source_root = None;
    record.source_file = None;
    Seed::new()
        .user(ALICE, "alice")
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .space(&space("archive"), ManagedBy::Folder)
        .space(&space("sandbox"), ManagedBy::Api)
        .grant(&team, "alice", AccessLevel::Member)
        .workflow(record, N2)
}

/// Case 84 (RL4; 5.1 and 5.4): the entry of a folder that the seed does not state, whole.
#[test]
fn a_folder_that_is_not_stated_has_the_default_path_and_one_finding() {
    assert_eq!(SPACES_ROOT, "/srv/pero/spaces");
    let (stub, _) = start(plain());
    let (status, body) = reload(&stub, ALICE, Some("team"));
    assert_eq!(status, 200);
    assert_eq!(
        body,
        text(
            r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team","outcome":"rejected","findings":[{"layer":"file","message":"the seed of the stub states no folder for the space team"}]}]}"#
        )
    );
    let (status, body) = reload(&stub, CAROL, None);
    assert_eq!(status, 200);
    assert_eq!(
        body,
        text(
            r#"{"files":[{"space":"archive","file":"/srv/pero/spaces/archive","outcome":"rejected","findings":[{"layer":"file","message":"the seed of the stub states no folder for the space archive"}]},{"space":"team","file":"/srv/pero/spaces/team","outcome":"rejected","findings":[{"layer":"file","message":"the seed of the stub states no folder for the space team"}]}]}"#
        )
    );
    // Nothing of the spaces changed, the record without a `source_file` among it.
    assert_eq!(stub.snapshot(), plain());
}

/// Case 85 (RL7; 5.4): the finding of step 2, in the answer of row 23 and in row 8.
#[test]
fn a_file_of_a_name_that_several_files_have_lists_the_others() {
    let folder = files(&[
        (&p("nightly.yaml"), E1),
        (&q("a.yaml"), N3),
        (&q("b.yaml"), N4),
    ]);
    let (stub, _) = start(row(None).workflow(s1(), N2).folder(&space("team"), folder));
    let (status, body) = reload(&stub, BOB, Some("team"));
    assert_eq!(status, 200);
    assert_eq!(
        body,
        text(
            r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team/billing/pero/a.yaml","workflow":"nightly","outcome":"rejected","version":2,"findings":[{"layer":"environment","message":"the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/b.yaml"}]},{"space":"team","file":"/srv/pero/spaces/team/billing/pero/b.yaml","workflow":"nightly","outcome":"rejected","version":2,"findings":[{"layer":"environment","message":"the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/a.yaml"}]},{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"report-eu","outcome":"accepted","version":1,"findings":[]}]}"#
        )
    );

    // Row 8: three files of one name, in a space that lacks the secret that they name, so
    // that a second check would show.
    let folder = files(&[
        (&p("nightly.yaml"), N2),
        (&p("a.yaml"), R1),
        (&p("b.yaml"), R1),
        (&q("a.yaml"), R2),
    ]);
    let seed = row(Some("REPORT_KEY"))
        .workflow(s1(), N2)
        .folder(&space("team"), folder);
    let (stub, _) = start(seed.clone());
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed.as_array().unwrap().len(), 3);
    assert_eq!(listed[0]["file"], q("a.yaml"));
    assert_eq!(
        listed[0]["findings"],
        text(
            r#"[{"layer":"environment","message":"the workflow report is also defined in /srv/pero/spaces/team/portal/pero/a.yaml"},{"layer":"environment","message":"the workflow report is also defined in /srv/pero/spaces/team/portal/pero/b.yaml"}]"#
        )
    );
    assert_eq!(stub.snapshot(), seed);
}

/// Case 86 (RL10; 156, 5.4): the findings of the rest of layer 2 are those of the check of the
/// stub, and a reload passes a source root.
#[test]
fn the_rest_of_layer_2_is_the_check_of_the_stub_with_a_source_root() {
    let team = space("team");
    // Row 3.
    let folder = files(&[(&p("nightly.yaml"), N3)]);
    let seed = row(Some("NIGHTLY_BUCKET"))
        .workflow(s1(), N2)
        .folder(&team, folder.clone());
    let (stub, _) = start(seed.clone());
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(
        listed,
        text(
            r#"[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"rejected","version":2,"findings":[{"layer":"environment","message":"the space team has no variable NIGHTLY_BUCKET"}]}]"#
        )
    );
    assert_eq!(stub.snapshot(), seed);

    // Row 18.
    let seed = row(Some("REPORT_KEY"))
        .workflow(s1(), N2)
        .folder(&team, files(&[(&p("nightly.yaml"), R1)]));
    let (stub, _) = start(seed.clone());
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(
        listed[0]["findings"],
        text(
            r#"[{"layer":"environment","step":"report","message":"the secret REPORT_KEY is not defined in the space team"}]"#
        )
    );
    assert_eq!(listed[0]["workflow"], "report");
    assert_eq!(listed[0].get("version"), None);
    assert_eq!(stub.snapshot(), seed);

    // Row 2: without a source root `N3` has a finding for its working directory, and the
    // reload accepts it.
    let (stub, _) = start(row(None).workflow(s1(), N2).folder(&team, folder));
    let report = check(&stub, BOB, "team", N3, None);
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["step"], "load");
    assert!(
        report["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("working directory")
    );
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed[0]["outcome"], "accepted");
    assert_eq!(listed[0]["version"], 3);
}

/// Design review 1, finding 1 (RL8 and RL10; 016, B39): the rest of layer 2 gets the root of
/// the file and not the root of the record. `N3` has a finding exactly when no root is passed,
/// so each part starts from a state in which the record has no root to pass.
#[test]
fn the_rest_of_layer_2_gets_the_root_of_the_file_and_not_the_root_of_the_record() {
    let team = space("team");
    let nightly = workflow("nightly");
    let folder = files(&[(&p("nightly.yaml"), N3)]);

    // Step 3 (b): the record has the bytes and the path of the file and lacks a root. With
    // the root of the record the file would be rejected; with its own root the record follows.
    let mut record = rec("team", "nightly", 2, N3, t0(), "alice", &p("nightly.yaml"));
    record.source_root = None;
    let seed = row(None)
        .workflow(record.clone(), N3)
        .folder(&team, folder.clone());
    let (stub, _) = start(seed);
    assert_eq!(reloaded(&stub, BOB, Some("team")), json!([]));
    let snapshot = stub.snapshot();
    record.source_root = Some(P.to_owned());
    assert_eq!(snapshot.accepted_workflow(&team, &nightly), Some(&record));

    // Step 3 (c) with other bytes: the record has no root either, and the file is accepted
    // with its own.
    let mut record = s1();
    record.source_root = None;
    let seed = row(None).workflow(record, N2).folder(&team, folder.clone());
    let (stub, _) = start(seed);
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed[0]["outcome"], "accepted", "{listed}");
    let expected = rec("team", "nightly", 3, N3, t1(), "bob", &p("nightly.yaml"));
    let snapshot = stub.snapshot();
    assert_eq!(snapshot.accepted_workflow(&team, &nightly), Some(&expected));

    // Step 3 (c) for a workflow that has no record at all.
    let (stub, _) = start(row(None).folder(&team, folder.clone()));
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed[0]["outcome"], "accepted", "{listed}");
    assert_eq!(listed[0]["version"], 1);
    let snapshot = stub.snapshot();
    let found = snapshot.accepted_workflow(&team, &nightly).unwrap();
    assert_eq!(found.source_root.as_deref(), Some(P));

    // And a record whose root is another one does not lend it to the file: the folder that
    // the report of a check names for the step is under the root of the file.
    let mut record = s1();
    record.source_root = Some(OLD.to_owned());
    let (stub, _) = start(row(None).workflow(record, N2).folder(&team, folder));
    let report = check(&stub, BOB, "team", N3, Some(P));
    assert_eq!(report["commands"][0]["workdir"], format!("{P}/loader"));
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed[0]["outcome"], "accepted", "{listed}");
    let snapshot = stub.snapshot();
    let found = snapshot.accepted_workflow(&team, &nightly).unwrap();
    assert_eq!(found.source_root.as_deref(), Some(P));
}

/// Case 87 (RL13; 5.4): a file whose workflow has no next version is rejected.
#[test]
fn a_file_whose_workflow_has_no_next_version_is_rejected() {
    let team = space("team");
    let last = rec(
        "team",
        "nightly",
        u32::MAX,
        N2,
        t0(),
        "alice",
        &p("nightly.yaml"),
    );
    let seed = row(None)
        .workflow(last.clone(), N2)
        .folder(&team, files(&[(&p("nightly.yaml"), N3)]));
    let (stub, _) = start(seed.clone());
    let expected = text(
        r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"rejected","version":4294967295,"findings":[{"layer":"environment","message":"the workflow nightly of the space team has the version 4294967295, and there is no next one"}]}]}"#,
    );
    assert_eq!(reload(&stub, BOB, Some("team")), (200, expected.clone()));
    assert_eq!(stub.snapshot(), seed);
    assert_eq!(reload(&stub, BOB, Some("team")), (200, expected));
    assert_eq!(stub.snapshot(), seed);

    // The accepted bytes need no next version.
    let seed = row(None)
        .workflow(last, N2)
        .folder(&team, files(&[(&p("nightly.yaml"), N2)]));
    let (stub, _) = start(seed.clone());
    assert_eq!(reloaded(&stub, BOB, Some("team")), json!([]));
    assert_eq!(stub.snapshot(), seed);

    // The last version of a name that was removed counts in the same way.
    let seed = row(None)
        .workflow(s1(), N2)
        .removed(&team, &workflow("report"), u32::MAX)
        .folder(
            &team,
            files(&[(&p("nightly.yaml"), N2), (&q("report.yaml"), R1)]),
        );
    let (stub, _) = start(seed.clone());
    assert_eq!(
        reloaded(&stub, BOB, Some("team")),
        text(
            r#"[{"space":"team","file":"/srv/pero/spaces/team/billing/pero/report.yaml","workflow":"report","outcome":"rejected","findings":[{"layer":"environment","message":"the workflow report of the space team has the version 4294967295, and there is no next one"}]}]"#
        )
    );
    assert_eq!(stub.snapshot(), seed);
}

/// The paused state `PR` of case 88: `report` of `team`, paused by `alice` at `T0`.
fn pr() -> PausedState {
    PausedState {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("report"),
        paused: true,
        changed_at: t0(),
        changed_by: user("alice"),
    }
}

/// Case 88 (RL15; D14): a removal keeps the paused state and the last version.
#[test]
fn a_removal_keeps_the_paused_state_and_the_count_of_versions() {
    let team = space("team");
    let report = workflow("report");
    let folder = files(&[(&p("nightly.yaml"), N2)]);
    let seed = row(None)
        .workflow(s1(), N2)
        .workflow(s2(), R1)
        .paused(pr())
        .folder(&team, folder.clone());
    let (stub, clock) = start(seed);
    assert_eq!(
        reloaded(&stub, BOB, Some("team")),
        text(
            r#"[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/report.yaml","workflow":"report","outcome":"removed","version":5,"findings":[]}]"#
        )
    );
    let expected = row(None)
        .workflow(s1(), N2)
        .paused(pr())
        .folder(&team, folder)
        .removed(&team, &report, 5);
    assert_eq!(stub.snapshot(), expected);
    assert_eq!(stub.snapshot().paused_state(&team, &report), Some(&pr()));

    // The same bytes return as the next version, by the caller and at the time of that reload.
    let folder = files(&[(&p("nightly.yaml"), N2), (&p("report.yaml"), R1)]);
    stub.set_folder(&team, folder).unwrap();
    clock.set(t2());
    assert_eq!(
        reloaded(&stub, CAROL, Some("team")),
        text(
            r#"[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/report.yaml","workflow":"report","outcome":"accepted","version":6,"findings":[]}]"#
        )
    );
    let snapshot = stub.snapshot();
    assert_eq!(
        snapshot.accepted_workflow(&team, &report),
        Some(&rec(
            "team",
            "report",
            6,
            R1,
            t2(),
            "carol",
            &p("report.yaml")
        ))
    );
    let body = json!({ "space": "team", "workflow": "report" }).to_string();
    let (status, bytes) = call(&stub, BOB, "workflow_show", &body);
    assert_eq!(status, 200);
    let shown: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(shown["summary"]["schedule"]["paused"], true);
    assert_eq!(
        shown["summary"]["schedule"]["changed"],
        text(r#"{"at":"2026-12-08T14:00:00.000Z","by":{"kind":"user","name":"alice"}}"#)
    );
}

/// The task brief, fault 2 of the acceptance step (RL15): a reload that accepts a file, makes
/// a record follow a file and rejects a file changes no paused state of its space.
#[test]
fn a_reload_that_accepts_a_file_keeps_every_paused_state() {
    let team = space("team");
    let (nightly, report) = (workflow("nightly"), workflow("report"));
    let paused_nightly = PausedState {
        workflow: nightly.clone(),
        changed_by: user("bob"),
        ..pr()
    };
    // A paused state of a name that has no record stays too.
    let paused_gone = PausedState {
        workflow: workflow("gone"),
        paused: false,
        ..pr()
    };
    // `nightly` is accepted as the next version, and the record of `report` follows its file
    // to another source.
    let folder = files(&[(&p("nightly.yaml"), N3), (&q("report.yaml"), R1)]);
    let seed = row(None)
        .workflow(s1(), N2)
        .workflow(s2(), R1)
        .paused(pr())
        .paused(paused_nightly.clone())
        .paused(paused_gone.clone())
        .folder(&team, folder);
    let (stub, _) = start(seed);
    let listed = reloaded(&stub, BOB, Some("team"));
    assert_eq!(listed.as_array().unwrap().len(), 1, "{listed}");
    assert_eq!(listed[0]["outcome"], "accepted");
    assert_eq!(listed[0]["version"], 3);

    let snapshot = stub.snapshot();
    let found = snapshot.accepted_workflow(&team, &report).unwrap();
    assert_eq!(found.source_file, Some(q("report.yaml")));
    assert_eq!(found.version, 5);
    assert_eq!(
        snapshot.paused_state(&team, &nightly),
        Some(&paused_nightly)
    );
    assert_eq!(snapshot.paused_state(&team, &report), Some(&pr()));
    assert_eq!(
        snapshot.paused_state(&team, &workflow("gone")),
        Some(&paused_gone)
    );
    // The accepted version is shown as paused, with the change that the seed stated.
    let body = json!({ "space": "team", "workflow": "nightly" }).to_string();
    let (status, bytes) = call(&stub, BOB, "workflow_show", &body);
    assert_eq!(status, 200);
    let shown: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(shown["summary"]["accepted"]["version"], 3);
    assert_eq!(shown["summary"]["schedule"]["paused"], true);
    assert_eq!(shown["summary"]["schedule"]["changed"]["by"]["name"], "bob");
}

/// Case 89 (RL15; 151, the note for 155): the runs of a removed workflow stay.
#[test]
fn a_removal_keeps_the_runs_of_the_workflow() {
    let team = space("team");
    let address = RunRef {
        space: team.clone(),
        workflow: workflow("report"),
        run_id: "2026-12-09T02-00-01Z_aaaa".parse().unwrap(),
    };
    let day = Interval::new(
        time("2026-12-08T00:00:00.000Z"),
        time("2026-12-09T00:00:00.000Z"),
    )
    .unwrap();
    let run = RunSeed::new(&address, 5, R1, RunStatus::Queued, day);
    let seed = row(None)
        .workflow(s1(), N2)
        .workflow(s2(), R1)
        .paused(pr())
        .run(run.clone())
        .folder(&team, files(&[(&p("nightly.yaml"), N2)]));
    let (stub, _) = start(seed);
    let list = json!({ "space": "team", "workflow": "report" }).to_string();
    let show = json!({
        "space": "team",
        "workflow": "report",
        "run_id": "2026-12-09T02-00-01Z_aaaa",
    })
    .to_string();
    let listed = call(&stub, BOB, "run_list", &list);
    let shown = call(&stub, BOB, "run_show", &show);
    assert_eq!((listed.0, shown.0), (200, 200));

    let files = reloaded(&stub, BOB, Some("team"));
    assert_eq!(files[0]["outcome"], "removed");
    assert_eq!(files[0]["workflow"], "report");
    assert_eq!(call(&stub, BOB, "run_list", &list), listed);
    assert_eq!(call(&stub, BOB, "run_show", &show), shown);
    assert_eq!(stub.snapshot().run_seed(&address), Some(&run));
}

/// The task brief, fault 3 of the acceptance step (RL5): the entry of a folder that is marked
/// with `cannot_be_read` names the path of that folder, which here is not the path that the
/// stub gives a folder that is not stated.
#[test]
fn a_folder_that_cannot_be_read_is_listed_under_its_own_path() {
    let team = space("team");
    let own = "/mnt/clones/team-workflows";
    assert_ne!(own, format!("{SPACES_ROOT}/team"));
    let folder = FolderSeed::new(own)
        .file(format!("{own}/portal/pero/nightly.yaml"), N3)
        .unreadable(format!("{own}/billing"), ["cannot look into billing"])
        .cannot_be_read(["cannot list the folder", "no source was found"]);
    let seed = row(None).workflow(s1(), N2).folder(&team, folder);
    let (stub, _) = start(seed.clone());
    let expected = text(
        r#"{"files":[{"space":"team","file":"/mnt/clones/team-workflows","outcome":"rejected","findings":[{"layer":"file","message":"cannot list the folder"},{"layer":"file","message":"no source was found"}]}]}"#,
    );
    assert_eq!(reload(&stub, BOB, Some("team")), (200, expected.clone()));
    assert_eq!(reload(&stub, BOB, None), (200, expected));
    assert_eq!(stub.snapshot(), seed);
}

/// Case 90 (SC2): of two faults of a seed, the first by the order of the checks is returned.
#[test]
fn the_checks_of_a_folder_are_made_in_their_order() {
    let team = space("team");
    let archive = space("archive");
    let m = ["cannot read it"];
    let none: [&str; 0] = [];
    let with = |folder: FolderSeed| row(None).workflow(s1(), N2).folder(&team, folder);

    // 1 before 2.
    let seed = row(None)
        .space(&space("sandbox"), ManagedBy::Api)
        .folder(&space("sandbox"), FolderSeed::new("relative"));
    match refused(seed) {
        SeedError::NotFolderManaged { space } => assert_eq!(space.as_str(), "sandbox"),
        other => panic!("another variant: {other}"),
    }

    // 2 before 3.
    let folder = FolderSeed::new("/srv/pero/spaces/team/").file("/elsewhere/pero/a.yaml", N2);
    match refused(with(folder)) {
        SeedError::FolderPath { space, folder } => {
            assert_eq!(
                (space, folder.as_str()),
                (team.clone(), "/srv/pero/spaces/team/")
            );
        }
        other => panic!("another variant: {other}"),
    }

    // 3 before 4, and the least path of two.
    let folder = FolderSeed::new(S)
        .file(format!("{S}/nightly.yaml"), N2)
        .file("/elsewhere/pero/a.yaml", N2);
    match refused(with(folder)) {
        SeedError::FolderEntry { path, .. } => assert_eq!(path, "/elsewhere/pero/a.yaml"),
        other => panic!("another variant: {other}"),
    }
    let folder = FolderSeed::new(S)
        .file("/b/pero/x.yaml", N2)
        .file("/a/pero/x.yaml", N2);
    match refused(with(folder)) {
        SeedError::FolderEntry { path, .. } => assert_eq!(path, "/a/pero/x.yaml"),
        other => panic!("another variant: {other}"),
    }

    // 4 before 5, and the least path of two.
    let folder = FolderSeed::new(S)
        .file(format!("{P}/nightly.yaml"), N2)
        .unreadable(format!("{Q}/pero"), none);
    match refused(with(folder)) {
        SeedError::NoWorkflowFile { path, .. } => assert_eq!(path, format!("{P}/nightly.yaml")),
        other => panic!("another variant: {other}"),
    }
    let folder = FolderSeed::new(S)
        .file(format!("{P}/nightly.yaml"), N2)
        .file(format!("{Q}/nightly.yaml"), N2);
    match refused(with(folder)) {
        SeedError::NoWorkflowFile { path, .. } => assert_eq!(path, format!("{Q}/nightly.yaml")),
        other => panic!("another variant: {other}"),
    }

    // 5: the folder as a whole first, then the least unreadable path; and 5 before 6.
    let folder = FolderSeed::new(S)
        .unreadable(format!("{P}/pero"), none)
        .cannot_be_read(none);
    match refused(with(folder)) {
        SeedError::NoFinding { path, .. } => assert_eq!(path, S),
        other => panic!("another variant: {other}"),
    }
    let folder = FolderSeed::new(S)
        .unreadable(format!("{P}/pero"), none)
        .unreadable(format!("{Q}/pero"), none);
    match refused(with(folder)) {
        SeedError::NoFinding { path, .. } => assert_eq!(path, format!("{Q}/pero")),
        other => panic!("another variant: {other}"),
    }
    let folder = FolderSeed::new(S)
        .unreadable(format!("{P}/pero"), none)
        .file(p("nightly.yaml"), N2);
    match refused(with(folder)) {
        SeedError::NoFinding { path, .. } => assert_eq!(path, format!("{P}/pero")),
        other => panic!("another variant: {other}"),
    }

    // 6: the least path that lies below an unreadable one, and that one.
    let folder = FolderSeed::new(S)
        .unreadable(P, m)
        .unreadable(format!("{P}/pero"), m)
        .file(p("nightly.yaml"), N2);
    match refused(with(folder)) {
        SeedError::BelowUnreadable {
            path, unreadable, ..
        } => assert_eq!((path, unreadable.as_str()), (format!("{P}/pero"), P)),
        other => panic!("another variant: {other}"),
    }

    // 6 before 7, and the least workflow of two.
    let mut nightly = s1();
    nightly.source_file = None;
    let mut report = s2();
    report.source_file = None;
    let folder = FolderSeed::new(S)
        .unreadable(P, m)
        .file(p("nightly.yaml"), N2);
    let seed = row(None)
        .workflow(nightly.clone(), N2)
        .folder(&team, folder);
    assert!(matches!(refused(seed), SeedError::BelowUnreadable { .. }));
    let seed = row(None)
        .workflow(report, R1)
        .workflow(nightly, N2)
        .folder(&team, FolderSeed::new(S));
    match refused(seed) {
        SeedError::NoSourceFile { space, workflow } => {
            assert_eq!((space, workflow.as_str()), (team.clone(), "nightly"));
        }
        other => panic!("another variant: {other}"),
    }

    // The spaces in their order: the fault of `archive` comes before the one of `team`.
    let seed = row(None)
        .space(&archive, ManagedBy::Folder)
        .folder(&archive, FolderSeed::new("archive"))
        .folder(
            &team,
            FolderSeed::new(S).file(format!("{S}/nightly.yaml"), N2),
        );
    match refused(seed) {
        SeedError::FolderPath { space, folder } => {
            assert_eq!((space, folder.as_str()), (archive, "archive"));
        }
        other => panic!("another variant: {other}"),
    }
}

/// A clock that counts how often the time is read, and gives the time of a `ManualClock`.
struct Counting {
    time: ManualClock,
    reads: AtomicUsize,
}

impl Clock for Counting {
    fn now(&self) -> Timestamp {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.time.now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        self.time.sleep_until(deadline)
    }
}

/// `ACCESS` of the test cases.
fn access() -> Seed {
    let (team, archive, sandbox) = (space("team"), space("archive"), space("sandbox"));
    let report_key = || SecretName::new("REPORT_KEY").unwrap();
    let applied = AcceptedWorkflow {
        format: FormatVersion::V1,
        space: sandbox.clone(),
        workflow: workflow("report"),
        version: 4,
        hash: ContentHash::of(R1.as_bytes()),
        accepted_at: t0(),
        accepted_by: user("bob"),
        through: AcceptedThrough::Apply,
        source_root: None,
        source_file: None,
    };
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(1005, "erin")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .space(&archive, ManagedBy::Folder)
        .space(&sandbox, ManagedBy::Api)
        .parent(&sandbox, &team)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Member)
        .grant(&team, "erin", AccessLevel::Reader)
        .grant(&archive, "bob", AccessLevel::Reader)
        .grant(&archive, "erin", AccessLevel::Reader)
        .grant(&sandbox, "bob", AccessLevel::Member)
        .var(
            &team,
            VarName::new("NIGHTLY_BUCKET").unwrap(),
            "nightly-exports",
        )
        .secret(&team, report_key())
        .secret(&archive, report_key())
        .workflow(s1(), N2)
        .workflow(applied, R1)
        .folder(&team, files(&[(&p("nightly.yaml"), N3)]))
        .folder(
            &archive,
            FolderSeed::new(A).file(format!("{A}/pero/report.yaml"), R1),
        )
}

/// Case 91 (RL12): an admitted reload reads the clock exactly once, and nothing else of a
/// reload reads it.
#[test]
fn an_admitted_reload_reads_the_clock_once() {
    let (team, archive) = (space("team"), space("archive"));
    let clock = Arc::new(Counting {
        time: ManualClock::new(t1()),
        reads: AtomicUsize::new(0),
    });
    let stub = Stub::new(access(), clock.clone()).unwrap();
    let reads = || clock.reads.load(Ordering::SeqCst);
    assert_eq!(reads(), 0);

    // One read for a reload that accepts a file in each of two spaces.
    let listed = reloaded(&stub, CAROL, None);
    assert_eq!(listed.as_array().unwrap().len(), 2, "{listed}");
    assert_eq!(listed[0]["space"], "archive");
    assert_eq!(listed[0]["outcome"], "accepted");
    assert_eq!(listed[1]["space"], "team");
    assert_eq!(listed[1]["outcome"], "accepted");
    assert_eq!(reads(), 1);
    let snapshot = stub.snapshot();
    let in_team = snapshot.accepted_workflow(&team, &workflow("nightly"));
    let in_archive = snapshot.accepted_workflow(&archive, &workflow("report"));
    assert_eq!(in_team.unwrap().accepted_at, t1());
    assert_eq!(in_archive.unwrap().accepted_at, t1());
    assert_eq!(in_archive.unwrap().accepted_by, user("carol"));
    assert_eq!(in_archive.unwrap().source_root.as_deref(), Some(A));

    // One for a reload that accepts nothing, and one for a space that is not read at all.
    assert_eq!(reloaded(&stub, CAROL, None), json!([]));
    assert_eq!(reads(), 2);
    assert_eq!(reloaded(&stub, CAROL, Some("sandbox")), json!([]));
    assert_eq!(reads(), 3);

    // None for a call that is answered with an error, and none for `set_folder`.
    assert_eq!(reload(&stub, DAVE, Some("team")).0, 404);
    assert_eq!(reload(&stub, NOBODY, None).0, 401);
    assert_eq!(call(&stub, CAROL, "daemon_reload", "[]").0, 400);
    stub.set_folder(&team, FolderSeed::new(S)).unwrap();
    assert_eq!(reads(), 3);
    assert_eq!(
        stub.snapshot().folder_seed(&team),
        Some(&FolderSeed::new(S))
    );
}
