//! Unit tests of the stub engine: the cases 60 to 63 of 154-api-stub, the first three of them
//! as case 40 of 151-api-runs rewrites them, the statements of the specification of 154
//! that the frozen acceptance tests leave open, and the cases 39 to 49 of 156-api-stub-apply,
//! which hold what the stub only shows. Of 155-api-stub-reload they hold the cases 92, 93 and
//! 94; its other unit cases are in `stub_reload.rs`. Of 151-api-runs they hold the cases 40, 41, 42 and 59;
//! its other unit cases are in `stub_runs.rs`. Of 158-api-stub-run-log they hold the cases 43,
//! 44 and 45; its other unit cases are in `stub_log.rs`. Of 159-api-stub-run-changes they hold
//! the cases 40 and 41, the first of which takes the place of the cases 60 to 62 of 154; its
//! other unit cases are in `stub_run_changes.rs` and, for its case 42, in `stub_runs.rs`.
//!
//! They wait for nothing (154, T5; 156, UT4): a command is polled once and must be complete.
//! No test uses a socket, a file or a runtime. Every name of a secret is made up, and no test
//! has a value of one. No text that a test expects to pass layer 1 of a check names a time
//! zone, so no test depends on the time zone database of the machine: `YML` names one, and it
//! is only seeded, which reads it with `parse`.

use std::error::Error;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use pero_access::{AccessMapError, Subject};
use pero_contracts::api::{
    AccessLevel, COMMANDS, Caller, ErrorCode, ManagedBy, RunRef, StepLoad, command_path, route,
};
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, PausedState, RunStatus, StepKey, StepStatus,
};
use pero_contracts::step_log::LogEncodeError;
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{
    Clock, ContentHash, Duration, FormatVersion, Interval, ManualClock, Sleep, SpaceName, StepId,
    Timestamp, WorkflowName,
};
use serde_json::Value;

use super::{err, t0};
use crate::server::{Commands, Dispatch};
use crate::stub::{
    APPS_ROOT, AttemptSeed, DEFAULT_STEPS, DEFAULT_VERSION, RunSeed, Seed, SeedError, SeedLogError,
    StepSeed, Stub,
};

const ALICE: u32 = 1001;
const BOB: u32 = 1002;
const CAROL: u32 = 1003;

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

/// A request of `workflow_check` and of `workflow_apply` that reads: `YM2` in `sandbox`.
const FILE: &str = r#"{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}"#;

/// A request of `run_log` that reads: the tail of the log of the step `fetch` of the run of `RUN`.
const LOG: &str = r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_k7f2","step":"fetch"}"#;

/// The nineteen commands of the table, all of which the stub serves (159, UT1 and CG1), each
/// with a request that reads and is answered 200 for an administrator of
/// `with_the_runs(full())` while the walk goes through the list in this order, which is the
/// one of the table of the commands. The start names a workflow that has no unfinished run
/// and is not the workflow of the rerun; the rerun names the finished run of that seed and
/// leaves a `queued` run behind; the resume names its run that needs attention, and the
/// cancel the run of `RUN`, both of a third workflow. The reload is answered 200 with one
/// rejected entry for every folder-managed space of that seed, which states no folder
/// (155, UT1 and RL4). The delete names a workflow that no later request of the list names,
/// the request of `run_show` names the run of `RUN`, and the request of `run_log` the one
/// step of it that has an attempt.
const SERVED: [(&str, &str); 19] = [
    ("run_start", r#"{"space":"system","workflow":"prune"}"#),
    (
        "run_rerun",
        r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base","from_step":"report"}"#,
    ),
    (
        "run_resume",
        r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-24T22-00-00Z_lost"}"#,
    ),
    ("run_cancel", RUN),
    ("run_list", "{}"),
    ("run_show", RUN),
    ("run_log", LOG),
    ("workflow_list", "{}"),
    ("workflow_show", R),
    ("workflow_schema", "{}"),
    ("workflow_check", FILE),
    ("workflow_apply", FILE),
    (
        "workflow_delete",
        r#"{"space":"sandbox","workflow":"adhoc-report"}"#,
    ),
    ("workflow_pause", R),
    ("workflow_resume", R),
    ("daemon_status", "{}"),
    ("daemon_reload", "{}"),
    ("secret_names", r#"{"space":"team"}"#),
    ("space_vars", r#"{"space":"team"}"#),
];

/// The seed with the run that `RUN` names: a queued run of `portal-export` in `team`, whose
/// step `fetch` has one attempt, so that `run_log` has an attempt to answer for (158, LU1).
fn with_a_run(seed: Seed) -> Seed {
    let address = RunRef {
        space: space("team"),
        workflow: workflow("portal-export"),
        run_id: "2026-12-25T03-00-00Z_k7f2".parse().unwrap(),
    };
    let day = Interval::new(
        "2026-12-24T00:00:00.000Z".parse().unwrap(),
        "2026-12-25T00:00:00.000Z".parse().unwrap(),
    )
    .unwrap();
    let fetch = StepSeed::new(StepId::new("fetch").unwrap(), StepStatus::Running)
        .attempt(AttemptSeed::new(1, address.run_id.start()));
    seed.run(RunSeed::new(&address, 1, PORTAL, RunStatus::Queued, day).step(fetch))
}

/// The seed of the walk over the table (159, UT1): the run of `with_a_run`, which the cancel
/// names; a run of the same workflow that needs attention, for the resume; and a finished run
/// of `adhoc-report` in `sandbox`, for the rerun. `prune` in `system` has no run, for the
/// start.
fn with_the_runs(seed: Seed) -> Seed {
    let day = Interval::new(
        "2026-12-04T00:00:00.000Z".parse().unwrap(),
        "2026-12-05T00:00:00.000Z".parse().unwrap(),
    )
    .unwrap();
    let lost = RunRef {
        space: space("team"),
        workflow: workflow("portal-export"),
        run_id: "2026-12-24T22-00-00Z_lost".parse().unwrap(),
    };
    let base = RunRef {
        space: space("sandbox"),
        workflow: workflow("adhoc-report"),
        run_id: "2026-12-05T00-00-00Z_base".parse().unwrap(),
    };
    with_a_run(seed)
        .run(RunSeed::new(
            &lost,
            1,
            PORTAL,
            RunStatus::NeedsAttention,
            day,
        ))
        .run(
            RunSeed::new(&base, 1, ADHOC, RunStatus::Failed, day)
                .ended_at("2026-12-05T00:05:00.000Z".parse().unwrap()),
        )
}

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

/// 159, case 40 (UT1, CG1), which takes the place of the cases 60 to 62 of 154 as 151, 158
/// and 155 had rewritten them: a walk over the table as an administrator, in the order of the
/// table. Every command is answered 200, none 500 and none 503, and the list of the requests
/// names every command of the table once. No command is left that the stub answers
/// `unavailable` (154, N3).
#[test]
fn the_stub_serves_every_command_of_the_table() {
    let names: Vec<&str> = COMMANDS.iter().map(|info| info.name).collect();
    assert_eq!(names, SERVED.map(|(name, _)| name));

    let stub = start(with_the_runs(full()));
    let mut served = Vec::new();
    let mut unserved = Vec::new();
    for info in COMMANDS {
        let body = SERVED
            .iter()
            .find(|(name, _)| *name == info.name)
            .unwrap_or_else(|| panic!("no request for the command {}", info.name))
            .1;
        let (status, bytes) = call(&stub, CAROL, info.name, body);
        match status {
            200 => served.push(info.name),
            503 => unserved.push(info.name),
            status => panic!(
                "the command {} answers {status}: {}",
                info.name,
                String::from_utf8_lossy(&bytes)
            ),
        }
    }
    assert_eq!(served, SERVED.map(|(name, _)| name));
    assert_eq!((served.len(), unserved.len()), (19, 0));
}

/// Case 63 (5.3) with the two variants of 151 (its case 42; RU4, 5.4), the one of 158 (its
/// case 45; LU4) and the seven of 155 (its case 94; UT4): the message of every variant, and
/// which of them have a source.
#[test]
fn the_messages_of_a_refused_seed() {
    let team = space("team");
    let parse = pero_workflow::parse(BROKEN).unwrap_err();
    let parse_text = parse.to_string();
    let copy = pero_workflow::parse(BROKEN).unwrap_err();
    let run_id: pero_contracts::RunId = "2026-12-09T02-00-01Z_aaaa".parse().unwrap();
    let recorded = ContentHash::of(b"a");
    let found = ContentHash::of(b"b");
    let cases: [(SeedError, String, Option<String>); 17] = [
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
            Some(parse_text.clone()),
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
                space: team.clone(),
                workflow: workflow("adhoc-report"),
                found: workflow("other-name"),
            },
            "the record seeded for the workflow adhoc-report of the space team has a file that names the workflow other-name"
                .to_owned(),
            None,
        ),
        (
            SeedError::RunCopy {
                space: team.clone(),
                workflow: workflow("portal-export"),
                run_id: run_id.clone(),
                source: Box::new(copy),
            },
            "the copy seeded for the run 2026-12-09T02-00-01Z_aaaa of the workflow portal-export of the space team does not read"
                .to_owned(),
            Some(parse_text.clone()),
        ),
        (
            SeedError::RunLog {
                space: team.clone(),
                workflow: workflow("portal-export"),
                run_id: "2026-12-10T03-00-00Z_k7f2".parse().unwrap(),
                source: Box::new(SeedLogError::End {
                    step: StepKey::from(StepId::new("fetch").unwrap()),
                    attempt: 1,
                }),
            },
            "the log seeded for the run 2026-12-10T03-00-00Z_k7f2 of the workflow portal-export of the space team is refused"
                .to_owned(),
            Some(
                "the log of the attempt 1 of the step fetch ends beyond the largest position"
                    .to_owned(),
            ),
        ),
        (
            SeedError::RunName {
                space: team.clone(),
                workflow: workflow("portal-export"),
                run_id,
                found: workflow("adhoc-report"),
            },
            "the copy seeded for the run 2026-12-09T02-00-01Z_aaaa of the workflow portal-export of the space team names the workflow adhoc-report"
                .to_owned(),
            None,
        ),
        (
            SeedError::NotFolderManaged {
                space: space("sandbox"),
            },
            "the seed states a folder for the space sandbox, which is not managed through its folder"
                .to_owned(),
            None,
        ),
        (
            SeedError::FolderPath {
                space: team.clone(),
                folder: "/srv/pero/spaces/team/".to_owned(),
            },
            "the folder /srv/pero/spaces/team/ seeded for the space team is not an absolute path of names without a / at its end"
                .to_owned(),
            None,
        ),
        (
            SeedError::FolderEntry {
                space: team.clone(),
                path: "/elsewhere/pero/a.yaml".to_owned(),
            },
            "the path /elsewhere/pero/a.yaml seeded in the folder of the space team is not that folder followed by names"
                .to_owned(),
            None,
        ),
        (
            SeedError::NoWorkflowFile {
                space: team.clone(),
                path: "/srv/pero/spaces/team/portal/nightly.yaml".to_owned(),
            },
            "the file /srv/pero/spaces/team/portal/nightly.yaml seeded for the space team is not in the pero folder of a source"
                .to_owned(),
            None,
        ),
        (
            SeedError::NoFinding {
                space: team.clone(),
                path: "/srv/pero/spaces/team/portal/pero".to_owned(),
            },
            "the seed marks /srv/pero/spaces/team/portal/pero as unreadable in the space team and gives no finding for it"
                .to_owned(),
            None,
        ),
        (
            SeedError::BelowUnreadable {
                space: team.clone(),
                path: "/srv/pero/spaces/team/portal/pero/nightly.yaml".to_owned(),
                unreadable: "/srv/pero/spaces/team/portal".to_owned(),
            },
            "the path /srv/pero/spaces/team/portal/pero/nightly.yaml seeded for the space team lies below /srv/pero/spaces/team/portal, which the seed marks as unreadable"
                .to_owned(),
            None,
        ),
        (
            SeedError::NoSourceFile {
                space: team,
                workflow: workflow("nightly"),
            },
            "the record of the workflow nightly of the space team has no absolute source_file, and the seed states the folder of the space"
                .to_owned(),
            None,
        ),
    ];
    for (error, message, source) in cases {
        assert_eq!(error.to_string(), message);
        assert_eq!(error.source().map(ToString::to_string), source, "{message}");
    }
}

/// 158, case 45 (5.3, LU4): the cause of a refused log is a `SeedLogError`, which the member
/// gives through a dereference; its three messages; and `Entry` alone has a source, the error
/// of `LogEntry::encode`. No message holds the text of an entry: the type holds numbers only.
#[test]
fn the_messages_of_a_refused_log() {
    let fetch = StepKey::from(StepId::new("fetch").unwrap());
    let encode = LogEncodeError::LineFeed { index: 3 };
    let entry = SeedLogError::Entry {
        step: fetch.clone(),
        attempt: 1,
        index: 3,
        source: encode.clone(),
    };
    assert_eq!(
        entry.to_string(),
        "the entry 3 of the log of the attempt 1 of the step fetch cannot be written to a log"
    );
    let cause = entry.source().unwrap();
    assert_eq!(cause.to_string(), encode.to_string());
    assert_eq!(cause.downcast_ref::<LogEncodeError>(), Some(&encode));

    let second = SeedLogError::SecondNote {
        step: "on_failure.0".parse().unwrap(),
        attempt: 2,
        index: 4,
    };
    assert_eq!(
        second.to_string(),
        "the entry 4 of the log of the attempt 2 of the step on_failure.0 is a second note"
    );
    assert!(second.source().is_none());

    let end = SeedLogError::End {
        step: fetch,
        attempt: 1,
    };
    assert_eq!(
        end.to_string(),
        "the log of the attempt 1 of the step fetch ends beyond the largest position"
    );
    assert!(end.source().is_none());

    // The cause of `RunLog` is the `SeedLogError`: as a source, which is the `Box` and so is
    // compared by its text and by its own cause, as for `RunCopy`, and as the member.
    let refused = SeedError::RunLog {
        space: space("team"),
        workflow: workflow("portal-export"),
        run_id: "2026-12-10T03-00-00Z_k7f2".parse().unwrap(),
        source: Box::new(entry.clone()),
    };
    let cause = refused.source().unwrap();
    assert_eq!(cause.to_string(), entry.to_string());
    assert_eq!(
        cause.source().map(ToString::to_string),
        Some(encode.to_string())
    );
    match &refused {
        SeedError::RunLog { source, .. } => assert_eq!(**source, entry),
        other => panic!("another variant: {other}"),
    }
    // What 5.3 says of the sizes, where a pointer has eight bytes.
    if std::mem::size_of::<usize>() == 8 {
        assert_eq!(std::mem::size_of::<SeedLogError>(), 64);
        assert_eq!(std::mem::size_of::<SeedError>(), 112);
    }
}

/// 151, case 59 (RU5, 5.4, D19): the type stays below the size at which the linter reports
/// every function that returns it, in this crate and in every crate that names it. This test
/// is the one place of the code that writes the number.
#[test]
fn a_refused_seed_stays_below_the_size_that_the_linter_reports() {
    let size = std::mem::size_of::<SeedError>();
    assert!(
        size < 128,
        "SeedError has {size} bytes, and at 128 bytes clippy::result_large_err reports every \
         function that returns it: put the large member of the new variant behind a Box, as \
         RunCopy does with its source"
    );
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

// ---------------------------------------------------------------------------------------
// 156-api-stub-apply: the cases 39 to 50 of its test cases. They hold what the stub only
// shows and the frozen acceptance tests leave out: the wording, the paths, the order of the
// findings of one command, the version after a removal and the paused state after a delete.
// ---------------------------------------------------------------------------------------

const DAVE: u32 = 1004;
const ERIN: u32 = 1005;

/// `YML` of the test cases of 156.
const YML: &str = "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2` of the test cases of 156.
const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `YM3` of the test cases of 156.
const YM3: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n";

/// `AW` of the test cases of 156.
const AW: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AA` of the test cases of 156.
const AA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"##;

/// `AS` of the test cases of 156.
const AS: &str = r##"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"##;

/// `PP` of the test cases of 156.
const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `NIGHTLY` of the test cases of 156.
const NIGHTLY: &str = "format: 1\nname: nightly-load\ndescription: Loads the nightly export\nvars: [PORTAL_API_URL, BUCKET]\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    pool: browsers\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\n    secrets: [REPORT_KEY]\n    pool: db\n    probe: uv run load.py --check\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2B` of the test cases of 156.
const YM2B: &str = "format: 1\nname: adhoc-report\ndescription: Second draft\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n";

/// `FAULTS` of the test cases of 156.
const FAULTS: &str = "format: 1\nname: env-faults\nvars: [BUCKET, REGION]\ndefaults:\n  timeout: 5m\nsteps:\n  - id: clean\n    run: echo clean\n    secrets: [REPORT_KEY]\n    pool: db\n  - id: fetch\n    workdir: ./fetcher\n    run: echo fetch\n    secrets: [PORTAL_TOKEN, GHOST_KEY]\n    pool: gpu\non_failure:\n  - run: echo failed\n    secrets: [OTHER_KEY]\n";

/// `UNREAD` of the test cases of 156.
const UNREAD: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timout: 5m\n";

/// `NEVER` of the test cases of 156.
const NEVER: &str = "format: 1\nname: adhoc-report\nschedule:\n  cron: \"0 0 30 2 *\"\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `AX` of the test cases of 156.
const AX: &str = r##"{"format":1,"space":"system","workflow":"adhoc-report","version":57,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T09:00:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply","source_root":"/home/carol/reports"}"##;

/// `PA` of the test cases of 156.
const PA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":false,"changed_at":"2026-12-10T09:45:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `ROOT` of the test cases.
const ROOT: &str = "/home/bob/portal";

/// `DIRS` of case 40: a working directory of every kind. It passes layer 1.
const DIRS: &str = "format: 1\nname: dirs\ndefaults:\n  timeout: 5m\nsteps:\n  - id: a\n    run: echo\n  - id: b\n    workdir: tasks/portal\n    run: echo\n  - id: c\n    workdir: ./loader\n    run: echo\n  - id: d\n    workdir: .\n    run: echo\n  - id: e\n    workdir: \".//app/./x/\"\n    run: echo\n  - id: f\n    workdir: .config\n    run: echo\n  - id: g\n    workdir: \"\"\n    run: echo\n  - id: h\n    workdir: /etc\n    run: echo\n  - id: i\n    workdir: tasks/../etc\n    run: echo\n  - id: j\n    workdir: \"tasks\\tportal\"\n    run: echo\n";

/// `TWICE`: working directories with two faults each, and one with a control character that
/// is not an ASCII one. It passes layer 1.
const TWICE: &str = "format: 1\nname: twice\ndefaults:\n  timeout: 5m\nsteps:\n  - id: k\n    workdir: \"/etc\\tx\"\n    run: echo\n  - id: l\n    workdir: /etc/../x\n    run: echo\n  - id: m\n    workdir: \"a\\t/../b\"\n    run: echo\n  - id: n\n    workdir: \"a\\Nb\"\n    run: echo\n  - id: o\n    workdir: \"./a\\t/../b\"\n    run: echo\n";

/// `HOOKS`: the five lists with one to five entries, so that no two can be taken for each
/// other, and in each kind of list a plain working directory and one under the source. It
/// passes layer 1.
const HOOKS: &str = "format: 1\nname: hooks\ndefaults:\n  timeout: 5m\nsteps:\n  - id: only\n    run: echo\non_success:\n  - run: echo s0\n    workdir: hooks/success\non_failure:\n  - run: echo f0\n    workdir: ./fail\n  - run: echo f1\nalways:\n  - run: echo a0\n  - run: echo a1\n    workdir: hooks/always\n  - run: echo a2\n    workdir: ./always\nnotify:\n  failed:\n    - run: echo nf0\n      workdir: ./notify\n    - run: echo nf1\n    - run: echo nf2\n    - run: echo nf3\n      workdir: notify/failed\n  recovered:\n    - run: echo nr0\n    - run: echo nr1\n      workdir: ./recovered\n    - run: echo nr2\n    - run: echo nr3\n    - run: echo nr4\n      workdir: notify/recovered\n";

/// `SECRETS`: a step and a hook with three secrets each that `sandbox` does not have, in an
/// order that no sorting of the names gives, and one that it has. It passes layer 1.
const SECRETS: &str = "format: 1\nname: secrets\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n    secrets: [MID_KEY, ZED_KEY, PORTAL_TOKEN, ABC_KEY]\non_failure:\n  - run: echo\n    timeout: 1m\n    secrets: [NEXT_KEY, YET_KEY, REPORT_KEY, FIRST_KEY]\n";

/// `CHECKED` of case 42: a program that is not installed and a schema file that does not
/// exist.
const CHECKED: &str = "format: 1\nname: checked\nsteps:\n  - id: only\n    run: no-such-program --flag\n    timeout: 1m\n    check:\n      file: out.json\n      schema: schemas/out.schema.json\n";

/// `PN` of case 46: a paused state of `nightly-load` in `sandbox`, which has no record.
const PN: &str = r#"{"format":1,"space":"sandbox","workflow":"nightly-load","paused":true,"changed_at":"2026-12-03T07:00:00.000Z","changed_by":{"kind":"user","name":"carol"}}"#;

/// The first text of 5.4, for the space `team`.
const TEAM_IS_A_FOLDER: &str =
    "the space team is managed through its folder: its workflows are changed there";

fn step(id: &str) -> StepId {
    StepId::new(id).unwrap()
}

fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

fn secret(name: &str) -> SecretName {
    SecretName::new(name).unwrap()
}

fn pool(name: &str) -> PoolName {
    PoolName::new(name).unwrap()
}

fn load(limit: u32, running: u32, waiting: u32) -> StepLoad {
    StepLoad {
        limit,
        running,
        waiting,
    }
}

fn rec(json: &str) -> AcceptedWorkflow {
    serde_json::from_str(json).unwrap()
}

fn paused_of(json: &str) -> PausedState {
    serde_json::from_str(json).unwrap()
}

/// `T(n)` of the test cases: `t0()` and `n` seconds.
fn t(seconds: u64) -> Timestamp {
    t0().saturating_add(Duration::from_secs(seconds))
}

/// `rec(space, name, version, text, at, by, root)` of the test cases: the record that an
/// apply writes.
fn applied(
    space_name: &str,
    name: &str,
    version: u32,
    text: &str,
    at: Timestamp,
    by: &str,
    root: Option<&str>,
) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space(space_name),
        workflow: workflow(name),
        version,
        hash: ContentHash::of(text.as_bytes()),
        accepted_at: at,
        accepted_by: Actor::User {
            name: by.to_owned(),
        },
        through: AcceptedThrough::Apply,
        source_root: root.map(str::to_owned),
        source_file: None,
    }
}

/// `BASE` of the test cases without its workflows and its paused state.
fn bare() -> Seed {
    use AccessLevel::{Member, Reader};
    use ManagedBy::{Api, Folder};

    let (team, sandbox, archive, system) = (
        space("team"),
        space("sandbox"),
        space("archive"),
        space("system"),
    );
    Seed::new()
        .version("0.1.0")
        .steps(load(8, 3, 2))
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, Folder)
        .timezone(&team, "Europe/Warsaw")
        .grant(&team, "alice", Member)
        .grant(&team, "bob", Reader)
        .var(&team, var("PORTAL_API_URL"), "https://portal.example/api")
        .var(&team, var("BUCKET"), "exports")
        .secret(&team, secret("PORTAL_TOKEN"))
        .secret(&team, secret("S3_KEY"))
        .pool(&team, pool("browsers"), load(2, 2, 1))
        .pool(&team, pool("db"), load(4, 0, 0))
        .space(&sandbox, Api)
        .parent(&sandbox, &team)
        .schedules_on(&sandbox, false)
        .grant(&sandbox, "bob", Member)
        .grant(&sandbox, "erin", Reader)
        .var(&sandbox, var("BUCKET"), "scratch")
        .var(&sandbox, var("NOTE"), "")
        .secret(&sandbox, secret("REPORT_KEY"))
        .space(&archive, Folder)
        .grant(&archive, "bob", Member)
        .space(&system, Api)
}

/// The workflows of `BASE` outside `sandbox`, with the paused state of `portal-export`.
fn with_the_others(seed: Seed) -> Seed {
    seed.workflow(rec(AW), YML)
        .paused(paused_of(PP))
        .workflow(rec(AS), YM3)
}

/// `BASE` of the test cases: the seed of that name of 154, call for call.
fn full() -> Seed {
    with_the_others(bare()).workflow(rec(AA), YM2)
}

/// A stub with a clock that the test moves.
fn started(seed: Seed) -> (Stub, ManualClock) {
    let clock = ManualClock::new(t0());
    let stub = Stub::new(seed, Arc::new(clock.clone())).unwrap();
    (stub, clock)
}

/// The body of `workflow_check` and of `workflow_apply`, written with `serde_json`, so that
/// the text of a file is escaped.
fn file_body(space_name: &str, yaml: &str, root: Option<&str>, base: Option<u32>) -> String {
    let mut body = serde_json::Map::new();
    body.insert("space".to_owned(), space_name.into());
    body.insert("yaml".to_owned(), yaml.into());
    if let Some(root) = root {
        body.insert("source_root".to_owned(), root.into());
    }
    if let Some(base) = base {
        body.insert("base_version".to_owned(), base.into());
    }
    Value::Object(body).to_string()
}

/// An answer with its body as a text, so that a failure shows it.
fn text((status, body): (u16, Vec<u8>)) -> (u16, String) {
    (status, String::from_utf8(body).unwrap())
}

fn check(stub: &Stub, uid: u32, space_name: &str, yaml: &str, root: Option<&str>) -> (u16, String) {
    let body = file_body(space_name, yaml, root, None);
    text(call(stub, uid, "workflow_check", &body))
}

fn apply(
    stub: &Stub,
    uid: u32,
    space_name: &str,
    yaml: &str,
    root: Option<&str>,
    base: Option<u32>,
) -> (u16, String) {
    let body = file_body(space_name, yaml, root, base);
    text(call(stub, uid, "workflow_apply", &body))
}

fn named(space_name: &str, name: &str) -> String {
    serde_json::json!({"space": space_name, "workflow": name}).to_string()
}

fn delete(stub: &Stub, uid: u32, space_name: &str, name: &str) -> (u16, String) {
    text(call(stub, uid, "workflow_delete", &named(space_name, name)))
}

/// The value of an answer with the status 200.
#[track_caller]
fn ok((status, body): (u16, String)) -> Value {
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// The value of a JSON text.
fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// An error as `text` gives it.
fn failure(code: ErrorCode, message: &str) -> (u16, String) {
    text(err(code, message))
}

/// The layers of a report, joined by commas.
fn layers(report: &Value) -> String {
    let layers: Vec<&str> = report["layers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|layer| layer.as_str().unwrap())
        .collect();
    layers.join(",")
}

/// The folder of every command of a report, by its key; `-` for a command without one.
fn folders(report: &Value) -> Vec<(String, String)> {
    report["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|command| {
            (
                command["step"].as_str().unwrap().to_owned(),
                command["workdir"].as_str().unwrap_or("-").to_owned(),
            )
        })
        .collect()
}

/// The space and the name of every workflow of `workflow_list`, as this user sees them.
fn listed(stub: &Stub, uid: u32) -> Vec<(String, String)> {
    let list = ok(text(call(stub, uid, "workflow_list", "{}")));
    list["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|summary| {
            (
                summary["space"].as_str().unwrap().to_owned(),
                summary["workflow"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// The summary of one workflow of a space, from `workflow_list`.
fn summary_of(stub: &Stub, uid: u32, space_name: &str, name: &str) -> Value {
    let body = serde_json::json!({"space": space_name}).to_string();
    let list = ok(text(call(stub, uid, "workflow_list", &body)));
    list["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|summary| summary["workflow"] == name)
        .unwrap_or_else(|| panic!("the list of {space_name} has no workflow {name}"))
        .clone()
}

/// Case 39 (CK2 to CK7, 5.4): four whole reports, the first of them the first report of 016,
/// `Ex19`.
#[test]
fn the_whole_report_of_a_check_and_the_refusal_of_its_apply() {
    let stub = start(full());
    assert_eq!(
        check(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT)),
        (
            200,
            r#"{"layers":["file","environment","probe"],"findings":[],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}"#.to_owned()
        )
    );
    assert_eq!(
        check(&stub, BOB, "sandbox", NIGHTLY, None),
        (
            200,
            r#"{"layers":["file","environment"],"findings":[{"layer":"environment","step":"load","message":"the working directory \"./loader\" is relative to the source of the workflow, and the workflow has no source root"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}"#.to_owned()
        )
    );
    assert_eq!(
        check(&stub, BOB, "archive", NIGHTLY, Some(ROOT)),
        (
            200,
            r#"{"layers":["file","environment"],"findings":[{"layer":"environment","message":"the space archive has no variable PORTAL_API_URL"},{"layer":"environment","message":"the space archive has no variable BUCKET"},{"layer":"environment","step":"fetch","message":"the secret PORTAL_TOKEN is not defined in the space archive"},{"layer":"environment","step":"fetch","message":"the pool browsers is not defined in the space archive"},{"layer":"environment","step":"load","message":"the secret REPORT_KEY is not defined in the space archive"},{"layer":"environment","step":"load","message":"the pool db is not defined in the space archive"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}"#.to_owned()
        )
    );
    assert_eq!(
        check(&stub, BOB, "sandbox", FAULTS, None),
        (
            200,
            r#"{"layers":["file","environment"],"findings":[{"layer":"environment","message":"the space sandbox has no variable REGION"},{"layer":"environment","step":"fetch","message":"the working directory \"./fetcher\" is relative to the source of the workflow, and the workflow has no source root"},{"layer":"environment","step":"fetch","message":"the secret GHOST_KEY is not defined in the space sandbox"},{"layer":"environment","step":"fetch","message":"the pool gpu is not defined in the space sandbox"},{"layer":"environment","step":"on_failure.0","message":"the secret OTHER_KEY is not defined in the space sandbox"}],"commands":[{"step":"clean","workdir":"/srv/pero/apps"},{"step":"fetch"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}"#.to_owned()
        )
    );
    assert_eq!(
        apply(&stub, BOB, "sandbox", FAULTS, None, None),
        failure(
            ErrorCode::Invalid,
            "the workflow file fails the preflight check, finding 1 of 5: the space sandbox has no variable REGION"
        )
    );
    assert_eq!(stub.snapshot(), full());
}

/// Case 40 (CK3, 5.4): the path rule. It is the one test that tells apart a stub that keeps
/// the `/` characters at the end of a source root.
#[test]
fn the_folder_of_a_working_directory_is_made_from_its_text() {
    let stub = start(full());
    let pairs = |folders: &[(&str, &str)]| -> Vec<(String, String)> {
        folders
            .iter()
            .map(|(key, folder)| ((*key).to_owned(), (*folder).to_owned()))
            .collect()
    };
    let refused: Value = serde_json::from_str(
        r#"[{"layer":"environment","step":"g","message":"the working directory is empty: leave it out to run in the apps root itself"},{"layer":"environment","step":"h","message":"the working directory \"/etc\" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./"},{"layer":"environment","step":"i","message":"the working directory \"tasks/../etc\" holds the path component \"..\""},{"layer":"environment","step":"j","message":"the working directory \"tasks\\tportal\" holds a control character"}]"#,
    )
    .unwrap();
    assert_eq!(pero_workflow::check_bytes(DIRS.as_bytes()).findings(), []);

    let report = ok(check(
        &stub,
        BOB,
        "sandbox",
        DIRS,
        Some("/home/bob/portal/"),
    ));
    assert_eq!(layers(&report), "file,environment");
    assert_eq!(report["findings"], refused);
    assert_eq!(
        folders(&report),
        pairs(&[
            ("a", "/srv/pero/apps"),
            ("b", "/srv/pero/apps/tasks/portal"),
            ("c", "/home/bob/portal/loader"),
            ("d", "/home/bob/portal"),
            ("e", "/home/bob/portal/app/x"),
            ("f", "/srv/pero/apps/.config"),
            ("g", "-"),
            ("h", "-"),
            ("i", "-"),
            ("j", "-"),
        ])
    );
    // Every `/` at the end of a source root is left out, however many there are.
    let slashes = ok(check(
        &stub,
        BOB,
        "sandbox",
        DIRS,
        Some("/home/bob/portal///"),
    ));
    assert_eq!(slashes, report);

    let report = ok(check(&stub, BOB, "sandbox", DIRS, Some("/")));
    assert_eq!(report["findings"], refused);
    assert_eq!(
        folders(&report),
        pairs(&[
            ("a", "/srv/pero/apps"),
            ("b", "/srv/pero/apps/tasks/portal"),
            ("c", "/loader"),
            ("d", "/"),
            ("e", "/app/x"),
            ("f", "/srv/pero/apps/.config"),
            ("g", "-"),
            ("h", "-"),
            ("i", "-"),
            ("j", "-"),
        ])
    );
    assert_eq!(ok(check(&stub, BOB, "sandbox", DIRS, Some("//"))), report);

    // Without a source root: one more finding each for `c`, `d` and `e`.
    let report = ok(check(&stub, BOB, "sandbox", DIRS, None));
    let no_root = |key: &str, workdir: &str| {
        serde_json::json!({
            "layer": "environment",
            "step": key,
            "message": format!(
                "the working directory {workdir:?} is relative to the source of the workflow, and the workflow has no source root"
            ),
        })
    };
    let mut expected = vec![
        no_root("c", "./loader"),
        no_root("d", "."),
        no_root("e", ".//app/./x/"),
    ];
    expected.extend(refused.as_array().unwrap().iter().cloned());
    assert_eq!(report["findings"], Value::Array(expected));
    assert_eq!(
        folders(&report),
        pairs(&[
            ("a", "/srv/pero/apps"),
            ("b", "/srv/pero/apps/tasks/portal"),
            ("c", "-"),
            ("d", "-"),
            ("e", "-"),
            ("f", "/srv/pero/apps/.config"),
            ("g", "-"),
            ("h", "-"),
            ("i", "-"),
            ("j", "-"),
        ])
    );

    // A text with two faults is refused for the first of them, in the order: empty, a
    // control character, an absolute path, a part `..` (CK3 (2); code review 1, findings 3 (a)
    // and 8). U+0085 is a control character that is not an ASCII one.
    assert_eq!(pero_workflow::check_bytes(TWICE.as_bytes()).findings(), []);
    let control =
        |workdir: &str| format!("the working directory {workdir:?} holds a control character");
    let twice = [
        ("k", control("/etc\tx")),
        (
            "l",
            "the working directory \"/etc/../x\" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./"
                .to_owned(),
        ),
        ("m", control("a\t/../b")),
        ("n", control("a\u{85}b")),
        ("o", control("./a\t/../b")),
    ];
    for root in [Some(ROOT), None] {
        let report = ok(check(&stub, BOB, "sandbox", TWICE, root));
        assert_eq!(layers(&report), "file,environment");
        let expected: Vec<Value> = twice
            .iter()
            .map(|(key, message)| {
                serde_json::json!({"layer": "environment", "step": key, "message": message})
            })
            .collect();
        assert_eq!(report["findings"], Value::Array(expected), "{root:?}");
        assert_eq!(
            folders(&report),
            pairs(&[("k", "-"), ("l", "-"), ("m", "-"), ("n", "-"), ("o", "-")])
        );
    }
    assert_eq!(
        control("/etc\tx"),
        "the working directory \"/etc\\tx\" holds a control character"
    );

    assert_eq!(APPS_ROOT, "/srv/pero/apps");
    assert_eq!(stub.snapshot(), full());
}

/// CK2 and CK3 for the commands of hooks and notifications (code review 1, finding 2): every
/// entry is reported under the key of its own list, by its position, with the folder of its
/// own working directory, and a directory under the source without a source root is a finding
/// of that entry.
#[test]
fn the_entries_of_the_five_lists_have_their_own_keys_and_their_own_folders() {
    let stub = start(full());
    let pairs = |folders: &[(&str, &str)]| -> Vec<(String, String)> {
        folders
            .iter()
            .map(|(key, folder)| ((*key).to_owned(), (*folder).to_owned()))
            .collect()
    };
    assert_eq!(pero_workflow::check_bytes(HOOKS.as_bytes()).findings(), []);

    let report = ok(check(&stub, BOB, "sandbox", HOOKS, Some(ROOT)));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(report["findings"], json("[]"));
    assert_eq!(
        folders(&report),
        pairs(&[
            ("only", "/srv/pero/apps"),
            ("on_success.0", "/srv/pero/apps/hooks/success"),
            ("on_failure.0", "/home/bob/portal/fail"),
            ("on_failure.1", "/srv/pero/apps"),
            ("always.0", "/srv/pero/apps"),
            ("always.1", "/srv/pero/apps/hooks/always"),
            ("always.2", "/home/bob/portal/always"),
            ("notify_failed.0", "/home/bob/portal/notify"),
            ("notify_failed.1", "/srv/pero/apps"),
            ("notify_failed.2", "/srv/pero/apps"),
            ("notify_failed.3", "/srv/pero/apps/notify/failed"),
            ("notify_recovered.0", "/srv/pero/apps"),
            ("notify_recovered.1", "/home/bob/portal/recovered"),
            ("notify_recovered.2", "/srv/pero/apps"),
            ("notify_recovered.3", "/srv/pero/apps"),
            ("notify_recovered.4", "/srv/pero/apps/notify/recovered"),
        ])
    );

    // Without a source root the four entries under the source have no folder and one finding
    // each, with the key of their own list, in the order of the commands.
    let report = ok(check(&stub, BOB, "sandbox", HOOKS, None));
    assert_eq!(layers(&report), "file,environment");
    let no_root = |key: &str, workdir: &str| {
        serde_json::json!({
            "layer": "environment",
            "step": key,
            "message": format!(
                "the working directory {workdir:?} is relative to the source of the workflow, and the workflow has no source root"
            ),
        })
    };
    assert_eq!(
        report["findings"],
        Value::Array(vec![
            no_root("on_failure.0", "./fail"),
            no_root("always.2", "./always"),
            no_root("notify_failed.0", "./notify"),
            no_root("notify_recovered.1", "./recovered"),
        ])
    );
    assert_eq!(
        folders(&report),
        pairs(&[
            ("only", "/srv/pero/apps"),
            ("on_success.0", "/srv/pero/apps/hooks/success"),
            ("on_failure.0", "-"),
            ("on_failure.1", "/srv/pero/apps"),
            ("always.0", "/srv/pero/apps"),
            ("always.1", "/srv/pero/apps/hooks/always"),
            ("always.2", "-"),
            ("notify_failed.0", "-"),
            ("notify_failed.1", "/srv/pero/apps"),
            ("notify_failed.2", "/srv/pero/apps"),
            ("notify_failed.3", "/srv/pero/apps/notify/failed"),
            ("notify_recovered.0", "/srv/pero/apps"),
            ("notify_recovered.1", "-"),
            ("notify_recovered.2", "/srv/pero/apps"),
            ("notify_recovered.3", "/srv/pero/apps"),
            ("notify_recovered.4", "/srv/pero/apps/notify/recovered"),
        ])
    );
    assert_eq!(stub.snapshot(), full());
}

/// CK4 (3) for the secrets of one command (code review 1, finding 3 (b)): one finding for
/// every secret that the space does not have, in the order of the file, which here is neither
/// the rising nor the falling order of the names. A secret that the space has is between them.
#[test]
fn every_missing_secret_of_a_command_is_a_finding_in_the_order_of_the_file() {
    let stub = start(full());
    assert_eq!(
        pero_workflow::check_bytes(SECRETS.as_bytes()).findings(),
        []
    );
    let missing = |key: &str, name: &str| {
        serde_json::json!({
            "layer": "environment",
            "step": key,
            "message": format!("the secret {name} is not defined in the space sandbox"),
        })
    };
    let report = ok(check(&stub, BOB, "sandbox", SECRETS, None));
    assert_eq!(layers(&report), "file,environment");
    assert_eq!(
        report["findings"],
        Value::Array(vec![
            missing("only", "MID_KEY"),
            missing("only", "ZED_KEY"),
            missing("only", "ABC_KEY"),
            missing("on_failure.0", "NEXT_KEY"),
            missing("on_failure.0", "YET_KEY"),
            missing("on_failure.0", "FIRST_KEY"),
        ])
    );
    assert_eq!(stub.snapshot(), full());
}

/// The lines of a source that are code: a line whose first characters after its indentation
/// are `//` is a comment line and is left out (151, RU3, point 1).
fn code_of(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 151, case 41, the filter itself: a comment line is not searched, with any indentation, and
/// a line of code with a comment at its end is.
#[test]
fn the_search_of_the_source_leaves_out_comment_lines_and_nothing_else() {
    let source = "// std::fs one\n    /// std::fs two\n\t//! std::fs three\nlet a = 1; // std::env\n  let b = \"//\";\n";
    let code = code_of(source);
    assert!(!code.contains("std::fs"), "{code}");
    assert_eq!(code, "let a = 1; // std::env\n  let b = \"//\";");
    assert_eq!(code_of(""), "");
    assert_eq!(code_of("a\n//b\nc"), "a\nc");
}

/// GE6 of 156 and RG7 of 151, as far as a test can hold them (the reading of the reviewer is
/// the check): the code of the module of the stub, without its comment lines, names nothing
/// that reads a file, an environment variable or the time, starts nothing and opens nothing;
/// it reads the clock in five places, the pause of 154, the apply that records a new version,
/// the reload of 155, the run that a command creates and the request that a command records
/// (159, UT3); it calls `check_bytes` in one place; and every `await` is the one on `admit`.
/// The list of files is the folder `stub/` (151, case 52, 158, case 56, 155, case 99 and 159,
/// case 55 compare it with `ls`).
#[test]
fn the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock() {
    let sources = [
        ("mod.rs", code_of(include_str!("../stub/mod.rs"))),
        ("check.rs", code_of(include_str!("../stub/check.rs"))),
        ("change.rs", code_of(include_str!("../stub/change.rs"))),
        ("folder.rs", code_of(include_str!("../stub/folder.rs"))),
        ("list.rs", code_of(include_str!("../stub/list.rs"))),
        ("log.rs", code_of(include_str!("../stub/log.rs"))),
        ("reload.rs", code_of(include_str!("../stub/reload.rs"))),
        ("request.rs", code_of(include_str!("../stub/request.rs"))),
        ("runs.rs", code_of(include_str!("../stub/runs.rs"))),
        ("start.rs", code_of(include_str!("../stub/start.rs"))),
    ];
    let count = |text: &str| -> usize {
        sources
            .iter()
            .map(|(_, source)| source.matches(text).count())
            .sum()
    };
    let count_in = |file: &str, text: &str| -> usize {
        sources
            .iter()
            .filter(|(name, _)| *name == file)
            .map(|(_, source)| source.matches(text).count())
            .sum()
    };
    for forbidden in [
        "std::fs",
        "std::env",
        "std::process",
        "std::thread",
        "std::net",
        "std::time",
        "std::os",
        "tokio",
        "spawn",
        "Command::new",
        "File::",
        "Instant",
        "SystemTime",
        "jiff",
        "Zone",
        "Timetable",
        "validate(",
    ] {
        for (file, source) in &sources {
            assert!(!source.contains(forbidden), "{file} names {forbidden}");
        }
    }
    // The clock is read in five places (159, UT3 and CG5):
    // 1. the pause of 154, `Stub::set_paused` in `mod.rs`;
    // 2. the apply of 156 that records a new version, in `change.rs`;
    // 3. the reload of 155 in `reload.rs`, which reads it in one place (RL12);
    // 4. the run that a command creates, `Stub::create` in `start.rs`, which `run_start` and
    //    `run_rerun` share;
    // 5. the request that a command records, `Stub::record` in `request.rs`, which
    //    `run_resume` and `run_cancel` share.
    // The list, the view and the builders of the runs of 151 add no read of it (RG5, RV5).
    let reads = ["mod.rs", "change.rs", "reload.rs", "start.rs", "request.rs"];
    assert_eq!(count(".now()"), reads.len());
    assert_eq!(count("clock.now()"), reads.len());
    for file in reads {
        assert_eq!(count_in(file, ".now()"), 1, "{file}");
        assert_eq!(count_in(file, "clock.now()"), 1, "{file}");
    }
    // Every command is served: neither the macro of 154, N1 nor its text is left. The two
    // are put together here, so that this file does not hold them either (159, case 55).
    for gone in [concat!("not", "_served"), concat!("does not", " serve")] {
        for (file, source) in &sources {
            assert!(!source.contains(gone), "{file} names {gone}");
        }
    }
    assert_eq!(count_in("list.rs", "clock"), 0);
    assert_eq!(count_in("runs.rs", "clock"), 0);
    // The log of 158 names neither the clock nor the `log` facade (LG5, D9).
    assert_eq!(count_in("log.rs", "clock"), 0);
    for facade in ["debug!(", "info!(", "warn!(", "error!(", "trace!(", "log!("] {
        assert_eq!(count_in("log.rs", facade), 0, "log.rs names {facade}");
    }
    assert_eq!(count("check_bytes("), 1);
    assert_eq!(count_in("check.rs", "check_bytes("), 1);
    // `pero_workflow::parse(` stands in the places that read a text of the seed or of an
    // argument of `set_run`, both in `mod.rs`:
    // 1. `Seed::check`, step 5: the text of every workflow of the seed;
    // 2. `read_copy`: the copy of a run, for `Stub::new` and for `set_run` alike.
    let parses = ["Seed::check", "read_copy"];
    assert_eq!(count("pero_workflow::parse("), parses.len());
    assert_eq!(count_in("mod.rs", "pero_workflow::parse("), parses.len());
    assert_eq!(count("parse("), parses.len());
    // Every `await` of the module is the one on `admit`, before the state is taken: one for
    // every served command, and the one inside `admit`. The number comes from the list of the
    // served commands, so a task that serves one more command writes no number here.
    let admitted = count("self.admit(caller, &request).await?");
    assert_eq!(admitted, SERVED.len());
    assert_eq!(count(".await"), admitted + 1);
}

/// Case 41 (CK7, 5.4): the finding of a probe, and the codes that are not read.
#[test]
fn a_probe_ends_as_the_seed_says_for_its_space_its_workflow_and_its_step() {
    let (sandbox, team) = (space("sandbox"), space("team"));
    let nightly = workflow("nightly-load");
    let seed = full()
        .probe_exit(&sandbox, &nightly, &step("fetch"), 3)
        .probe_exit(&sandbox, &nightly, &step("load"), -1)
        .probe_exit(&sandbox, &workflow("adhoc-report"), &step("report"), 3);
    let stub = start(seed.clone());
    let report = ok(check(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT)));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(
        report["findings"],
        json(
            r#"[{"layer":"probe","step":"fetch","message":"the probe ended with the exit code 3"},{"layer":"probe","step":"load","message":"the probe ended with the exit code -1"}]"#
        )
    );
    // A code for a step that has no probe is not read.
    let report = ok(check(&stub, BOB, "sandbox", YM2, None));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(report["findings"].to_string(), "[]");
    assert_eq!(stub.snapshot(), seed);

    // Neither is a code under another space or under another workflow name.
    let seed = full()
        .probe_exit(&team, &nightly, &step("fetch"), 3)
        .probe_exit(&sandbox, &workflow("other"), &step("fetch"), 3);
    let stub = start(seed);
    let report = ok(check(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT)));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(report["findings"].to_string(), "[]");
}

/// Case 42 (CK5): what layer 2 does not look at.
#[test]
fn a_program_a_schema_file_and_the_zone_of_the_space_are_never_a_finding() {
    let stub = start(full());
    let report = ok(check(&stub, BOB, "sandbox", CHECKED, None));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(report["findings"].to_string(), "[]");

    // A schedule that names no zone, in a space whose zone no system has.
    let stub = start(full().timezone(&space("system"), "Mars/Olympus"));
    let report = ok(check(&stub, CAROL, "system", YM3, None));
    assert_eq!(layers(&report), "file,environment,probe");
    assert_eq!(report["findings"].to_string(), "[]");
}

/// Case 43 (AP1, AP4, DL1, DL2, 5.4): the texts of the refusals.
#[test]
fn the_messages_of_the_refusals_of_an_apply_and_of_a_delete() {
    let stub = start(full());
    let folder = failure(ErrorCode::Conflict, TEAM_IS_A_FOLDER);
    // The text holds nothing of the request but its space.
    assert_eq!(apply(&stub, ALICE, "team", YM2, None, None), folder);
    assert_eq!(apply(&stub, ALICE, "team", UNREAD, None, None), folder);
    assert_eq!(apply(&stub, ALICE, "team", YM2, None, Some(99)), folder);
    assert_eq!(
        apply(&stub, CAROL, "team", NIGHTLY, Some(ROOT), None),
        folder
    );
    assert_eq!(delete(&stub, ALICE, "team", "portal-export"), folder);
    assert_eq!(delete(&stub, ALICE, "team", "ghost"), folder);

    let missing = delete(&stub, BOB, "sandbox", "ghost");
    assert_eq!(
        missing,
        failure(
            ErrorCode::NotFound,
            "the workflow ghost has no accepted version in the space sandbox"
        )
    );
    assert_eq!(
        missing,
        text(call(
            &stub,
            BOB,
            "workflow_show",
            &named("sandbox", "ghost")
        ))
    );

    assert_eq!(
        apply(&stub, BOB, "sandbox", YM2B, None, Some(2)),
        failure(
            ErrorCode::Conflict,
            "the workflow adhoc-report of the space sandbox is not at the version 2: its accepted version is 3"
        )
    );
    assert_eq!(
        apply(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT), Some(1)),
        failure(
            ErrorCode::Conflict,
            "the workflow nightly-load of the space sandbox is not at the version 1: it does not exist"
        )
    );
    assert_eq!(stub.snapshot(), full());
}

/// Case 44 (AP5, AP6): a version without a successor, and the `source_file` of a record that
/// follows its file.
#[test]
fn a_version_without_a_successor_is_a_conflict_and_the_same_file_keeps_its_source_file() {
    let no_next = |name: &str| {
        failure(
            ErrorCode::Conflict,
            &format!(
                "the workflow {name} of the space sandbox has the version 4294967295, and there is no next one"
            ),
        )
    };

    let mut last = rec(AA);
    last.version = u32::MAX;
    let seed = with_the_others(bare()).workflow(last, YM2);
    let stub = start(seed.clone());
    assert_eq!(
        apply(&stub, BOB, "sandbox", YM2B, None, None),
        no_next("adhoc-report")
    );
    assert_eq!(stub.snapshot(), seed);
    // The accepted bytes need no new version.
    let same = ok(apply(&stub, BOB, "sandbox", YM2, None, None));
    assert_eq!(same["outcome"], "unchanged");
    assert_eq!(same["accepted"]["version"], u32::MAX);

    let seed = full().removed(&space("sandbox"), &workflow("nightly-load"), u32::MAX);
    let stub = start(seed.clone());
    assert_eq!(
        apply(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT), None),
        no_next("nightly-load")
    );
    assert_eq!(stub.snapshot(), seed);

    // `AXF` is `AX` with a `source_file`.
    let mut followed = rec(AX);
    followed.source_file = Some("/home/carol/reports/pero/adhoc-report.yaml".to_owned());
    let (stub, clock) = started(full().workflow(followed.clone(), YM2));
    clock.set(t(100));
    let same = ok(apply(&stub, CAROL, "system", YM2, Some("/srv/other"), None));
    assert_eq!(same["outcome"], "unchanged");
    followed.source_root = Some("/srv/other".to_owned());
    assert_eq!(
        stub.snapshot()
            .accepted_workflow(&space("system"), &workflow("adhoc-report")),
        Some(&followed)
    );
    assert_eq!(
        stub.snapshot(),
        full().workflow(followed, YM2),
        "nothing but the source root changed"
    );

    // A new version over such a record has no `source_file` (AP5; code review 1, finding 6).
    let replaced = ok(apply(&stub, CAROL, "system", YM2B, None, None));
    assert_eq!(replaced["outcome"], "replaced");
    assert_eq!(
        stub.snapshot()
            .accepted_workflow(&space("system"), &workflow("adhoc-report")),
        Some(&applied(
            "system",
            "adhoc-report",
            58,
            YM2B,
            t(100),
            "carol",
            None
        ))
    );
}

/// Case 45 (AP5, DL5, DL7, SE2): the version of a name that returns counts on.
#[test]
fn a_removed_version_is_kept_and_counted_on_from() {
    let sandbox = space("sandbox");
    let adhoc = workflow("adhoc-report");
    let nightly = workflow("nightly-load");
    let codes = |seed: Seed| {
        seed.probe_exit(&sandbox, &adhoc, &step("report"), 3)
            .probe_exit(&sandbox, &nightly, &step("fetch"), 3)
    };
    let (stub, clock) = started(codes(full()));

    // Both codes are still there, the one of the deleted workflow too.
    assert_eq!(delete(&stub, BOB, "sandbox", "adhoc-report").0, 200);
    let without = || codes(with_the_others(bare()));
    assert_eq!(stub.snapshot(), without().removed(&sandbox, &adhoc, 3));

    clock.set(t(100));
    let created = ok(apply(&stub, BOB, "sandbox", YM2, None, None));
    assert_eq!(created["outcome"], "created");
    assert_eq!(created["accepted"]["version"], 4);
    assert_eq!(created.get("previous"), None);
    let again = applied("sandbox", "adhoc-report", 4, YM2, t(100), "bob", None);
    // The removed version is still 3.
    assert_eq!(
        stub.snapshot(),
        without().workflow(again, YM2).removed(&sandbox, &adhoc, 3)
    );
    // A second delete makes it 4.
    let deleted = ok(delete(&stub, BOB, "sandbox", "adhoc-report"));
    assert_eq!(deleted["deleted"]["version"], 4);
    assert_eq!(stub.snapshot(), without().removed(&sandbox, &adhoc, 4));

    let stub = start(full().removed(&sandbox, &nightly, 9));
    let created = ok(apply(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT), None));
    assert_eq!(created["outcome"], "created");
    assert_eq!(created["accepted"]["version"], 10);

    // A removed version is not read while the workflow exists.
    let stub = start(full().removed(&sandbox, &adhoc, 9));
    let replaced = ok(apply(&stub, BOB, "sandbox", YM2B, None, None));
    assert_eq!(replaced["outcome"], "replaced");
    assert_eq!(replaced["accepted"]["version"], 4);

    // The removed version is the last one, also when an earlier one was greater (DL5; code
    // review 1, finding 7).
    let stub = start(full().removed(&sandbox, &adhoc, 9));
    assert_eq!(delete(&stub, BOB, "sandbox", "adhoc-report").0, 200);
    assert_eq!(
        stub.snapshot(),
        with_the_others(bare()).removed(&sandbox, &adhoc, 3)
    );
}

/// Case 46 (DL6, AP8): a delete forgets the paused state, and an apply touches none.
#[test]
fn a_delete_forgets_the_paused_state_and_an_apply_takes_over_one_that_was_left() {
    let sandbox = space("sandbox");
    let stub = start(full().paused(paused_of(PA)));
    assert_eq!(delete(&stub, BOB, "sandbox", "adhoc-report").0, 200);
    assert_eq!(
        stub.snapshot()
            .paused_state(&sandbox, &workflow("adhoc-report")),
        None
    );
    assert_eq!(apply(&stub, BOB, "sandbox", YM2, None, None).0, 200);
    // The default of `sandbox`, whose schedules are off.
    assert_eq!(
        summary_of(&stub, BOB, "sandbox", "adhoc-report")["schedule"],
        json(r#"{"paused":true,"active":false}"#)
    );

    // A paused state without a record becomes the one of the workflow that is created.
    let left = paused_of(PN);
    let stub = start(full().paused(left.clone()));
    assert_eq!(
        apply(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT), None).0,
        200
    );
    assert_eq!(
        stub.snapshot()
            .paused_state(&sandbox, &workflow("nightly-load")),
        Some(&left)
    );
    assert_eq!(
        summary_of(&stub, BOB, "sandbox", "nightly-load")["schedule"],
        json(
            r#"{"paused":true,"changed":{"at":"2026-12-03T07:00:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}"#
        )
    );
}

/// Case 47 (SE1 to SE4): the two new functions of the seed.
#[test]
fn the_codes_and_the_removed_versions_of_a_seed() {
    let (a, b) = (space("a"), space("b"));
    let (w, v) = (workflow("w"), workflow("v"));
    let s = step("s");
    assert_eq!(Seed::new(), Seed::default());
    // A code 0 is a value, and so is a removed version 0.
    assert_ne!(Seed::new().probe_exit(&a, &w, &s, 0), Seed::new());
    assert_ne!(Seed::new().removed(&a, &w, 0), Seed::new());

    // The order of the calls does not matter.
    assert_eq!(
        Seed::new()
            .probe_exit(&a, &w, &s, 3)
            .removed(&b, &v, 7)
            .probe_exit(&b, &v, &s, 1)
            .removed(&a, &w, 2),
        Seed::new()
            .removed(&a, &w, 2)
            .probe_exit(&b, &v, &s, 1)
            .removed(&b, &v, 7)
            .probe_exit(&a, &w, &s, 3)
    );
    // A later call with the same key takes the place of the earlier one, and only of it.
    assert_eq!(
        Seed::new()
            .probe_exit(&a, &w, &s, 3)
            .probe_exit(&a, &w, &s, 4),
        Seed::new().probe_exit(&a, &w, &s, 4)
    );
    assert_eq!(
        Seed::new().removed(&a, &w, 3).removed(&a, &w, 4),
        Seed::new().removed(&a, &w, 4)
    );
    for other in [
        Seed::new().probe_exit(&b, &w, &s, 3),
        Seed::new().probe_exit(&a, &v, &s, 3),
        Seed::new().probe_exit(&a, &w, &step("r"), 3),
        Seed::new().probe_exit(&a, &w, &s, 4),
        Seed::new().removed(&a, &w, 3),
    ] {
        assert_ne!(other, Seed::new().probe_exit(&a, &w, &s, 3));
    }
    assert_ne!(
        Seed::new().removed(&a, &w, 3),
        Seed::new().removed(&a, &v, 3)
    );

    // Neither function makes its space a space that the seed names, and `Stub::new` checks
    // neither value.
    let ghost = space("ghost");
    let seed = Seed::new()
        .probe_exit(&ghost, &w, &s, 3)
        .removed(&ghost, &w, 7);
    assert_eq!(start(seed.clone()).snapshot(), seed);
}

/// Case 48 (SE4, AP2; decision D3): a seed may hold a file that layer 1 refuses today, and an
/// apply of it is refused all the same.
#[test]
fn a_seeded_file_that_layer_1_refuses_is_shown_and_deleted_and_never_accepted_again() {
    let mut never = rec(AX);
    never.hash = ContentHash::of(NEVER.as_bytes());
    let seed = full().workflow(never, NEVER);
    let stub = start(seed.clone());
    assert_eq!(
        summary_of(&stub, CAROL, "system", "adhoc-report")["schedule"]["definition"]["cron"],
        "0 0 30 2 *"
    );

    let findings = pero_workflow::check_bytes(NEVER.as_bytes()).findings();
    assert_eq!(findings.len(), 1);
    let first = &findings[0];
    assert_eq!(
        apply(&stub, CAROL, "system", NEVER, None, None),
        failure(
            ErrorCode::Invalid,
            &format!("the workflow file fails the preflight check, finding 1 of 1: {first}")
        )
    );
    assert_eq!(stub.snapshot(), seed);

    assert_eq!(delete(&stub, CAROL, "system", "adhoc-report").0, 200);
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

/// Case 49 (GE4, GE5, GE7): the whole snapshot after each command that changes the state,
/// and how often each command reads the clock.
#[test]
fn a_command_changes_what_its_statement_says_and_reads_the_clock_for_a_new_version_only() {
    let sandbox = space("sandbox");
    let begin = || {
        let clock = Arc::new(Counting {
            time: ManualClock::new(t(100)),
            reads: AtomicUsize::new(0),
        });
        let stub = Stub::new(full(), clock.clone()).unwrap();
        (stub, clock)
    };
    let reads = |clock: &Counting| clock.reads.load(Ordering::SeqCst);
    let base = [
        ("sandbox", "adhoc-report"),
        ("system", "prune"),
        ("team", "portal-export"),
    ];
    let names = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(space_name, name)| ((*space_name).to_owned(), (*name).to_owned()))
            .collect()
    };
    // The stub made from a snapshot is `Ok`, has that snapshot, and lists and shows every
    // workflow with the bytes of the stub: the definition that the state keeps for a
    // workflow is the one that its text reads as.
    let copied = |stub: &Stub| {
        let snapshot = stub.snapshot();
        let copy = Stub::new(snapshot.clone(), Arc::new(ManualClock::new(t0()))).unwrap();
        assert_eq!(copy.snapshot(), snapshot);
        assert_eq!(
            text(call(&copy, CAROL, "workflow_list", "{}")),
            text(call(stub, CAROL, "workflow_list", "{}"))
        );
        for (space_name, name) in listed(stub, CAROL) {
            let request = named(&space_name, &name);
            let shown = text(call(stub, CAROL, "workflow_show", &request));
            assert_eq!(shown.0, 200, "{shown:?}");
            assert_eq!(text(call(&copy, CAROL, "workflow_show", &request)), shown);
        }
    };
    // `workflow_show` gives this text with the definition that `parse` reads from it.
    let shows = |stub: &Stub, space_name: &str, name: &str, yaml: &str| {
        let detail = ok(text(call(
            stub,
            CAROL,
            "workflow_show",
            &named(space_name, name),
        )));
        assert_eq!(detail["yaml"], yaml);
        assert_eq!(
            detail["definition"],
            serde_json::to_value(pero_workflow::parse(yaml).unwrap()).unwrap()
        );
    };

    // The apply of case 16: a workflow is created.
    let (stub, clock) = begin();
    assert_eq!(
        ok(check(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT)))["findings"].to_string(),
        "[]"
    );
    assert_eq!(reads(&clock), 0, "a check reads no time");
    let created = ok(apply(&stub, BOB, "sandbox", NIGHTLY, Some(ROOT), None));
    assert_eq!(created["outcome"], "created");
    assert_eq!(reads(&clock), 1);
    let record = applied(
        "sandbox",
        "nightly-load",
        1,
        NIGHTLY,
        t(100),
        "bob",
        Some(ROOT),
    );
    assert_eq!(stub.snapshot(), full().workflow(record, NIGHTLY));
    assert_eq!(
        listed(&stub, CAROL),
        names(&[base[0], ("sandbox", "nightly-load"), base[1], base[2]])
    );
    shows(&stub, "sandbox", "nightly-load", NIGHTLY);
    copied(&stub);

    // The apply of case 17: a workflow is replaced.
    let (stub, clock) = begin();
    let replaced = ok(apply(&stub, CAROL, "sandbox", YM2B, None, None));
    assert_eq!(replaced["outcome"], "replaced");
    assert_eq!(reads(&clock), 1);
    let record = applied("sandbox", "adhoc-report", 4, YM2B, t(100), "carol", None);
    assert_eq!(
        stub.snapshot(),
        with_the_others(bare()).workflow(record, YM2B)
    );
    assert_eq!(listed(&stub, CAROL), names(&base));
    // The definition is replaced with the record and the text (GE7, AP9; code review 1,
    // finding 1): `YM2B` has a description, and `YM2` has none.
    shows(&stub, "sandbox", "adhoc-report", YM2B);
    assert_ne!(
        pero_workflow::parse(YM2B).unwrap(),
        pero_workflow::parse(YM2).unwrap()
    );
    copied(&stub);
    // And once more with a third text, so that the definition follows every replacement.
    let again = ok(apply(&stub, BOB, "sandbox", YM2, None, None));
    assert_eq!(again["outcome"], "replaced");
    shows(&stub, "sandbox", "adhoc-report", YM2);
    copied(&stub);

    // The apply of case 18: the same file, from another source root.
    let (stub, clock) = begin();
    let same = ok(apply(
        &stub,
        CAROL,
        "sandbox",
        YM2,
        Some("/home/bob/reports-2"),
        None,
    ));
    assert_eq!(same["outcome"], "unchanged");
    assert_eq!(reads(&clock), 0, "the same file reads no time");
    let mut record = rec(AA);
    record.source_root = Some("/home/bob/reports-2".to_owned());
    assert_eq!(
        stub.snapshot(),
        with_the_others(bare()).workflow(record, YM2)
    );
    assert_eq!(listed(&stub, CAROL), names(&base));
    copied(&stub);

    // The delete of case 28.
    let (stub, clock) = begin();
    assert_eq!(delete(&stub, BOB, "sandbox", "adhoc-report").0, 200);
    assert_eq!(reads(&clock), 0, "a delete reads no time");
    assert_eq!(
        stub.snapshot(),
        with_the_others(bare()).removed(&sandbox, &workflow("adhoc-report"), 3)
    );
    assert_eq!(listed(&stub, CAROL), names(&base[1..]));
    copied(&stub);

    // A refusal reads no time either.
    assert_eq!(apply(&stub, BOB, "sandbox", UNREAD, None, None).0, 422);
    assert_eq!(apply(&stub, BOB, "sandbox", YM2, None, Some(3)).0, 409);
    assert_eq!(apply(&stub, ALICE, "team", YM2, None, None).0, 409);
    assert_eq!(reads(&clock), 0);
}
