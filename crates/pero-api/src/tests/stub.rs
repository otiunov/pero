//! Unit tests of the stub engine: the cases 60 to 63 of 154-api-stub, and the statements of
//! its specification that the frozen acceptance tests leave open.
//!
//! They wait for nothing (T5): a command is polled once and must be complete. No test uses a
//! socket, a file or a runtime. Every name of a secret is made up, and no test has a value of
//! one.

use std::error::Error;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_access::{AccessMapError, Subject};
use pero_contracts::api::{
    AccessLevel, COMMANDS, Caller, ErrorCode, ManagedBy, StepLoad, command_path, route,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState};
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{ContentHash, ManualClock, SpaceName, WorkflowName};

use super::{err, t0};
use crate::server::{Commands, Dispatch};
use crate::stub::{DEFAULT_STEPS, DEFAULT_VERSION, Seed, SeedError, Stub};

const ALICE: u32 = 1001;
const BOB: u32 = 1002;
const CAROL: u32 = 1003;
/// A user id that no seed of these tests has.
const NOBODY: u32 = 1999;

/// A workflow file with a schedule.
const PORTAL: &str = "format: 1\nname: portal-export\nschedule:\n  cron: \"0 3 * * *\"\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n    timeout: 10m\n";
/// A workflow file without a schedule.
const ADHOC: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";
/// A text that is no workflow file.
const BROKEN: &str = "format: 1\nname: adhoc-report\nsteps: [\n";

/// A request that reads for the commands that name a workflow.
const R: &str = r#"{"space":"team","workflow":"portal-export"}"#;
/// A request that reads for the commands that name a run.
const RUN: &str =
    r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_k7f2"}"#;

/// The eleven commands that the stub does not serve (N1), each with a request that reads.
const NOT_SERVED: [(&str, &str); 11] = [
    ("run_start", R),
    (
        "run_rerun",
        r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_k7f2","from_step":"fetch"}"#,
    ),
    ("run_resume", RUN),
    ("run_cancel", RUN),
    ("run_list", "{}"),
    ("run_show", RUN),
    (
        "run_log",
        r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_k7f2","step":"fetch"}"#,
    ),
    ("workflow_check", r#"{"space":"team","yaml":"x"}"#),
    ("workflow_apply", r#"{"space":"team","yaml":"x"}"#),
    ("workflow_delete", R),
    ("daemon_reload", "{}"),
];

/// The eight commands that the stub serves, each with a request that reads.
const SERVED: [(&str, &str); 8] = [
    ("workflow_list", "{}"),
    ("workflow_show", R),
    ("workflow_schema", "{}"),
    ("workflow_pause", R),
    ("workflow_resume", R),
    ("daemon_status", "{}"),
    ("secret_names", r#"{"space":"team"}"#),
    ("space_vars", r#"{"space":"team"}"#),
];

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

/// The record of a workflow whose accepted copy has this text.
fn record(space: &str, workflow: &str, yaml: &str) -> AcceptedWorkflow {
    serde_json::from_str(&format!(
        r#"{{"format":1,"space":"{space}","workflow":"{workflow}","version":1,"hash":"{}","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{{"kind":"daemon"}},"through":"reload"}}"#,
        ContentHash::of(yaml.as_bytes())
    ))
    .unwrap()
}

fn paused(space: &str, workflow: &str) -> PausedState {
    serde_json::from_str(&format!(
        r#"{{"format":1,"space":"{space}","workflow":"{workflow}","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{{"kind":"user","name":"carol"}}}}"#
    ))
    .unwrap()
}

/// A seed with a parent and a child, three users and two workflows.
fn base() -> Seed {
    let team = space("team");
    let sandbox = space("sandbox");
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Reader)
        .var(&team, VarName::new("BUCKET").unwrap(), "exports")
        .secret(&team, SecretName::new("PORTAL_TOKEN").unwrap())
        .pool(
            &team,
            PoolName::new("db").unwrap(),
            StepLoad {
                limit: 4,
                running: 0,
                waiting: 0,
            },
        )
        .space(&sandbox, ManagedBy::Api)
        .parent(&sandbox, &team)
        .workflow(record("team", "portal-export", PORTAL), PORTAL)
        .paused(paused("team", "portal-export"))
        .workflow(record("sandbox", "adhoc-report", ADHOC), ADHOC)
}

fn start(seed: Seed) -> Stub {
    Stub::new(seed, Arc::new(ManualClock::new(t0()))).unwrap()
}

fn refused(seed: Seed) -> SeedError {
    match Stub::new(seed, Arc::new(ManualClock::new(t0()))) {
        Ok(_) => panic!("the seed is accepted"),
        Err(error) => error,
    }
}

/// The answer of a command, which must be complete at the first poll of its future (G5).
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

/// Case 60 (N1, N2, G3, G5).
#[test]
fn a_command_that_is_not_served_is_unavailable_for_every_caller() {
    let stub = start(base());
    for (name, body) in NOT_SERVED {
        let expected = err(
            ErrorCode::Unavailable,
            &format!("the stub engine does not serve the command {name}"),
        );
        assert_eq!(expected.0, 503);
        assert_eq!(call(&stub, ALICE, name, body), expected, "{name}");
        assert_eq!(call(&stub, NOBODY, name, body), expected, "{name}");
    }
    assert_eq!(stub.snapshot(), base());
}

/// Case 61 (N2, G2).
#[test]
fn a_command_that_is_not_served_still_reads_its_request_first() {
    let stub = start(base());
    for (name, _) in NOT_SERVED {
        let expected = err(
            ErrorCode::BadRequest,
            &format!("the request of {name} is not valid: expected a JSON object"),
        );
        assert_eq!(call(&stub, ALICE, name, "[]"), expected, "{name}");
    }
    assert_eq!(stub.snapshot(), base());
}

/// Case 62 (G1, N1). A task that serves one more command changes the two lists.
#[test]
fn the_table_of_commands_is_the_served_and_the_unserved_commands() {
    let stub = start(base());
    let mut served = Vec::new();
    let mut unserved = Vec::new();
    for info in COMMANDS {
        let body = SERVED
            .iter()
            .chain(&NOT_SERVED)
            .find(|(name, _)| *name == info.name)
            .unwrap_or_else(|| panic!("no request for the command {}", info.name))
            .1;
        match call(&stub, CAROL, info.name, body).0 {
            200 => served.push(info.name),
            503 => unserved.push(info.name),
            status => panic!("the command {} answers {status}", info.name),
        }
    }
    assert_eq!(served, SERVED.map(|(name, _)| name));
    assert_eq!(unserved, NOT_SERVED.map(|(name, _)| name));
    assert_eq!((served.len(), unserved.len()), (8, 11));
}

/// Case 63 (5.3): the message of every variant, and which of them have a source.
#[test]
fn the_messages_of_a_refused_seed() {
    let team = space("team");
    let parse = pero_workflow::parse(BROKEN).unwrap_err();
    let parse_text = parse.to_string();
    let recorded = ContentHash::of(b"a");
    let found = ContentHash::of(b"b");
    let cases: [(SeedError, String, Option<String>); 7] = [
        (
            SeedError::NoSpace {
                space: team.clone(),
            },
            "the seed names the space team and does not define it".to_owned(),
            None,
        ),
        (
            SeedError::OwnParent {
                space: team.clone(),
            },
            "the space team is seeded as its own parent".to_owned(),
            None,
        ),
        (
            SeedError::ParentHasParent {
                space: space("dev"),
                parent: team.clone(),
            },
            "the parent team of the space dev has a parent itself".to_owned(),
            None,
        ),
        (
            SeedError::Access {
                source: AccessMapError::EmptyAdministrator,
            },
            "the administrators and the grants of the seed are refused".to_owned(),
            Some("an administrator has an empty name".to_owned()),
        ),
        (
            SeedError::Workflow {
                space: team.clone(),
                workflow: workflow("adhoc-report"),
                source: parse,
            },
            "the file seeded for the workflow adhoc-report of the space team does not read"
                .to_owned(),
            Some(parse_text),
        ),
        (
            SeedError::Hash {
                space: team.clone(),
                workflow: workflow("adhoc-report"),
                recorded,
                found,
            },
            format!(
                "the record seeded for the workflow adhoc-report of the space team has the hash {recorded}, and its file has the hash {found}"
            ),
            None,
        ),
        (
            SeedError::Name {
                space: team,
                workflow: workflow("adhoc-report"),
                found: workflow("other-name"),
            },
            "the record seeded for the workflow adhoc-report of the space team has a file that names the workflow other-name"
                .to_owned(),
            None,
        ),
    ];
    for (error, message, source) in cases {
        assert_eq!(error.to_string(), message);
        assert_eq!(error.source().map(ToString::to_string), source, "{message}");
    }
}

/// The messages of case 63 as `Stub::new` gives them, each from a seed.
#[test]
fn a_refused_seed_names_what_is_wrong() {
    let team = space("team");
    let seed = || Seed::new().space(&team, ManagedBy::Folder);

    let error = refused(seed().grant(&team, "alice", AccessLevel::Administrator));
    assert_eq!(
        error.to_string(),
        "the administrators and the grants of the seed are refused"
    );
    match error {
        SeedError::Access { source } => assert_eq!(
            source,
            AccessMapError::AdministratorGrant {
                space: team.clone(),
                subject: Subject::user("alice"),
            }
        ),
        other => panic!("expected Access, found {other:?}"),
    }

    let error = refused(seed().workflow(record("team", "adhoc-report", BROKEN), BROKEN));
    assert_eq!(
        error.source().map(ToString::to_string),
        Some(pero_workflow::parse(BROKEN).unwrap_err().to_string())
    );
    assert!(matches!(error, SeedError::Workflow { .. }), "{error:?}");

    let error = refused(seed().workflow(record("team", "other-name", ADHOC), ADHOC));
    assert_eq!(
        error.to_string(),
        "the record seeded for the workflow other-name of the space team has a file that names the workflow adhoc-report"
    );
}

/// S6, step 2, “the least such space”: the gap that the acceptance tests name, where case 7
/// has one such space only.
#[test]
fn of_two_spaces_that_are_their_own_parent_the_least_is_named() {
    let a = space("a");
    let b = space("b");
    let seed = Seed::new()
        .space(&a, ManagedBy::Folder)
        .space(&b, ManagedBy::Folder)
        .parent(&b, &b)
        .parent(&a, &a);
    match refused(seed) {
        SeedError::OwnParent { space } => assert_eq!(space, a),
        other => panic!("expected OwnParent, found {other:?}"),
    }
}

/// S6, step 5, “in the order of its space and then its name”: the gap that the acceptance
/// tests name, where in case 10 the first space also has the first name. Here the workflow of
/// the first space has the later name, and its fault is the one that is reported.
#[test]
fn the_workflows_of_a_seed_are_checked_by_their_space_and_then_by_their_name() {
    let a = space("a");
    let b = space("b");
    // The record of `portal-export` in `a` has the hash of another text than its file.
    let wrong_hash = record("a", "portal-export", PORTAL);
    // The file of `adhoc-report` in `b` does not read.
    let unread = record("b", "adhoc-report", BROKEN);
    let seed = Seed::new()
        .space(&a, ManagedBy::Folder)
        .space(&b, ManagedBy::Folder)
        .workflow(unread, BROKEN)
        .workflow(wrong_hash.clone(), ADHOC);
    match refused(seed) {
        SeedError::Hash {
            space,
            workflow: name,
            recorded,
            found,
        } => {
            assert_eq!((space, name), (a.clone(), workflow("portal-export")));
            assert_eq!(recorded, wrong_hash.hash);
            assert_eq!(found, ContentHash::of(ADHOC.as_bytes()));
        }
        other => panic!("expected Hash, found {other:?}"),
    }

    // Within one space the order is the one of the names.
    let seed = Seed::new()
        .space(&a, ManagedBy::Folder)
        .workflow(wrong_hash, ADHOC)
        .workflow(record("a", "adhoc-report", BROKEN), BROKEN);
    match refused(seed) {
        SeedError::Workflow {
            space,
            workflow: name,
            ..
        } => assert_eq!((space, name), (a, workflow("adhoc-report"))),
        other => panic!("expected Workflow, found {other:?}"),
    }
}

/// S4 with S6, step 1, as design review 1, finding 4 reads them: the spaces that a seed names
/// are part of its value, and a value that equals the default changes nothing for a space
/// that the seed already names.
#[test]
fn a_space_that_is_only_named_is_part_of_the_seed() {
    let ghost = space("ghost");
    let named = Seed::new().schedules_on(&ghost, true);
    assert_ne!(named, Seed::new());
    match refused(named) {
        SeedError::NoSpace { space } => assert_eq!(space, ghost),
        other => panic!("expected NoSpace, found {other:?}"),
    }

    let defined = Seed::new().space(&ghost, ManagedBy::Api);
    assert_eq!(defined.clone().schedules_on(&ghost, true), defined);
    assert_eq!(
        Seed::new()
            .schedules_on(&ghost, true)
            .space(&ghost, ManagedBy::Api),
        defined
    );
    assert_eq!(start(defined.clone()).snapshot(), defined);
}

/// S1 and V3 for the seed that sets nothing, and 5.4: a printed stub shows nothing of its
/// state.
#[test]
fn a_new_seed_has_the_defaults_and_a_printed_stub_shows_no_state() {
    let stub = start(Seed::new().user(ALICE, "alice"));
    let (status, body) = call(&stub, ALICE, "daemon_status", "{}");
    assert_eq!(status, 200);
    let expected = format!(
        r#"{{"version":"{DEFAULT_VERSION}","steps":{{"limit":{},"running":0,"waiting":0}},"spaces":[]}}"#,
        DEFAULT_STEPS.limit
    );
    assert_eq!(String::from_utf8(body).unwrap(), expected);
    assert_eq!(DEFAULT_STEPS.limit, 8);

    let printed = format!("{:?}", start(base()));
    assert!(printed.starts_with("Stub"), "{printed}");
    for hidden in ["alice", "team", "PORTAL_TOKEN", "exports", "portal-export"] {
        assert!(!printed.contains(hidden), "{printed}");
    }
}

/// W7 and G3 next to each other: a refused pause records nothing, a pause of a paused workflow
/// records nothing, and a resume records the time of the clock and the name of the caller.
#[test]
fn a_resume_is_recorded_once_and_a_refusal_never() {
    let clock = ManualClock::new(t0());
    let stub = Stub::new(base(), Arc::new(clock.clone())).unwrap();
    let team = space("team");
    let portal = workflow("portal-export");

    // A reader, a workflow that the space does not have, and a workflow that is paused.
    assert_eq!(call(&stub, BOB, "workflow_resume", R).0, 403);
    let missing = r#"{"space":"team","workflow":"adhoc-report"}"#;
    assert_eq!(
        call(&stub, ALICE, "workflow_resume", missing),
        err(
            ErrorCode::NotFound,
            "the workflow adhoc-report has no accepted version in the space team"
        )
    );
    assert_eq!(call(&stub, ALICE, "workflow_pause", R).0, 200);
    assert_eq!(stub.snapshot(), base());

    assert_eq!(call(&stub, ALICE, "workflow_resume", R).0, 200);
    let recorded = stub
        .snapshot()
        .paused_state(&team, &portal)
        .cloned()
        .unwrap();
    assert!(!recorded.paused);
    assert_eq!(recorded.changed_at, t0());
    assert_eq!(
        serde_json::to_string(&recorded.changed_by).unwrap(),
        r#"{"kind":"user","name":"alice"}"#
    );
    // Asking again for what the last command set keeps that record.
    assert_eq!(call(&stub, CAROL, "workflow_resume", R).0, 200);
    assert_eq!(
        stub.snapshot().paused_state(&team, &portal),
        Some(&recorded)
    );
}
