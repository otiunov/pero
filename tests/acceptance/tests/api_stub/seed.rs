//! Cases 1 to 12: the seed as a value, its functions and its readers, and the check of a seed
//! by `Stub::new` (specification, S1 to S7, with X1, X4, Q1, W1, W5 and G3 where a case calls
//! the stub).

use pero_access::{AccessMapError, Subject};
use pero_api::stub::{DEFAULT_STEPS, DEFAULT_VERSION, Seed, SeedError};
use pero_contracts::ContentHash;
use pero_contracts::api::{
    AccessLevel, DaemonStatus, DaemonStatusRequest, ManagedBy, decode_response,
};

use crate::support::{
    ALICE, CAROL, DAVE, assert_exactly, assert_is, assert_json, base, base_calls, chain, empty,
    json, list_of, load, more, new_stub, no_user, no_workflow, only_dave, paused, pool, record,
    refused, secret, space, start, var, workflow,
};
use crate::values::{AA, AW, PP, S_PORTAL, YM2, YML};

use AccessLevel::{Administrator, Member, Reader};
use ManagedBy::{Api, Folder};

/// `BROKEN` of case 9: a text that `pero_workflow::parse` refuses.
const BROKEN: &str = "format: 1\nname: adhoc-report\nsteps: [\n";

/// The status that a body with the status 200 holds.
fn status_of(what: &str, answer: &(u16, Vec<u8>)) -> DaemonStatus {
    match decode_response::<DaemonStatusRequest>(answer.0, &answer.1) {
        Ok(status) => status,
        Err(error) => panic!("{what}: the answer is no status of the daemon: {error}"),
    }
}

#[test]
fn case_01_a_new_seed_is_the_default_and_has_no_user_no_space_and_the_default_load() {
    assert_eq!(Seed::new(), Seed::default());

    // No user: also the user id that the next seed has is nobody here.
    let nobody = start(empty());
    assert_is(
        "daemon_status of the empty seed",
        &nobody.call(DAVE, "daemon_status", "{}"),
        &no_user(DAVE),
    );
    nobody.assert_unchanged();

    let dave = start(only_dave());
    let answer = dave.call(DAVE, "daemon_status", "{}");
    assert_eq!(answer.0, 200);
    let status = status_of("daemon_status of a seed with one user", &answer);
    assert_eq!(status.version, DEFAULT_VERSION);
    assert_eq!(status.steps, DEFAULT_STEPS);
    assert_eq!(DEFAULT_STEPS, load(8, 0, 0));
    assert!(status.spaces.is_empty(), "{status:?}");
    assert_exactly(
        "workflow_list of a seed with one user",
        &dave.call(DAVE, "workflow_list", "{}"),
        r#"{"workflows":[]}"#,
    );
    dave.assert_unchanged();
}

#[test]
fn case_02_a_later_call_with_the_same_key_takes_the_place_of_the_earlier_one() {
    let (team, x, y) = (space("team"), space("x"), space("y"));

    // The daemon.
    assert_eq!(
        Seed::new().version("a").version("b"),
        Seed::new().version("b")
    );
    assert_eq!(
        Seed::new().steps(load(1, 0, 0)).steps(load(2, 0, 0)),
        Seed::new().steps(load(2, 0, 0))
    );
    assert_eq!(
        Seed::new().user(7, "a").user(7, "b"),
        Seed::new().user(7, "b")
    );
    assert_eq!(
        Seed::new()
            .daemon_var(var("BUCKET"), "a")
            .daemon_var(var("BUCKET"), "b"),
        Seed::new().daemon_var(var("BUCKET"), "b")
    );
    assert_eq!(
        Seed::new()
            .daemon_pool(pool("db"), load(1, 0, 0))
            .daemon_pool(pool("db"), load(2, 0, 0)),
        Seed::new().daemon_pool(pool("db"), load(2, 0, 0))
    );

    // A space.
    let s = || Seed::new().space(&team, Api);
    assert_eq!(
        s().var(&team, var("BUCKET"), "a")
            .var(&team, var("BUCKET"), "b"),
        s().var(&team, var("BUCKET"), "b")
    );
    assert_eq!(
        s().pool(&team, pool("db"), load(1, 0, 0))
            .pool(&team, pool("db"), load(2, 0, 0)),
        s().pool(&team, pool("db"), load(2, 0, 0))
    );
    assert_eq!(
        s().timezone(&team, "Europe/Warsaw").timezone(&team, "UTC"),
        s().timezone(&team, "UTC")
    );
    assert_eq!(
        s().schedules_on(&team, false).schedules_on(&team, true),
        s().schedules_on(&team, true)
    );
    assert_eq!(
        s().grant(&team, "alice", Reader)
            .grant(&team, "alice", Member),
        s().grant(&team, "alice", Member)
    );
    assert_eq!(
        s().parent(&team, &x).parent(&team, &y),
        s().parent(&team, &y)
    );

    // The two sets: a second call with the same key changes nothing.
    assert_eq!(
        s().secret(&team, secret("S3_KEY"))
            .secret(&team, secret("S3_KEY")),
        s().secret(&team, secret("S3_KEY"))
    );
    assert_eq!(
        Seed::new().administrator("carol").administrator("carol"),
        Seed::new().administrator("carol")
    );

    // `space` for a space that the seed already has sets its mode and leaves its other values.
    assert_eq!(
        Seed::new()
            .space(&team, Folder)
            .timezone(&team, "X")
            .space(&team, Api),
        Seed::new().space(&team, Api).timezone(&team, "X")
    );

    // A workflow and a paused state.
    let portal = workflow("portal-export");
    let aw = record(AW);
    let mut aw2 = aw.clone();
    aw2.version = 8;
    assert_ne!(aw2, aw);
    let seeded = base().workflow(aw2.clone(), YML);
    assert_eq!(seeded.accepted_workflow(&team, &portal), Some(&aw2));

    let pp = paused(PP);
    let mut pp2 = pp.clone();
    pp2.paused = false;
    assert_ne!(pp2, pp);
    let seeded = base().paused(pp2.clone());
    assert_eq!(seeded.paused_state(&team, &portal), Some(&pp2));
}

#[test]
fn case_03_the_order_of_the_calls_does_not_matter() {
    let opposite = base_calls()
        .into_iter()
        .rev()
        .fold(Seed::new(), |seed, call| call(seed));
    assert_eq!(opposite, base());

    // A function may name a space before `space` defines it.
    let (dev, prod) = (space("dev"), space("prod"));
    let early = Seed::new()
        .parent(&dev, &prod)
        .space(&prod, Folder)
        .space(&dev, Api);
    let late = Seed::new()
        .space(&dev, Api)
        .space(&prod, Folder)
        .parent(&dev, &prod);
    assert_eq!(early, late);
    for (what, seed) in [("the parent first", early), ("the parent last", late)] {
        if let Err(error) = new_stub(seed) {
            panic!("{what}: the seed is refused: {}", chain(&error));
        }
    }
}

#[test]
fn case_04_two_seeds_are_equal_exactly_when_they_hold_the_same_values() {
    let team = space("team");
    let s = || Seed::new().space(&team, Api);

    // A default for schedules that was never set is `true`.
    assert_eq!(s().schedules_on(&team, true), s());
    // A time zone that was never set is no value, and neither is a variable.
    assert_ne!(s().timezone(&team, "UTC"), s());
    assert_ne!(s().var(&team, var("BUCKET"), ""), s());
    assert_ne!(s().user(7, "a"), s());
    assert_ne!(Seed::new().space(&team, Folder), s());
    assert_ne!(base(), more());
    let seed = base();
    assert_eq!(seed.clone(), seed);
}

#[test]
fn case_05_the_readers_return_what_workflow_and_paused_set() {
    let (team, sandbox) = (space("team"), space("sandbox"));
    let (portal, adhoc, nope) = (
        workflow("portal-export"),
        workflow("adhoc-report"),
        workflow("nope"),
    );
    let seed = base();

    assert_eq!(seed.accepted_workflow(&team, &portal), Some(&record(AW)));
    assert_eq!(seed.workflow_yaml(&team, &portal), Some(YML));
    assert_eq!(seed.paused_state(&team, &portal), Some(&paused(PP)));

    assert_eq!(seed.accepted_workflow(&sandbox, &adhoc), Some(&record(AA)));
    assert_eq!(seed.workflow_yaml(&sandbox, &adhoc), Some(YM2));
    assert_eq!(seed.paused_state(&sandbox, &adhoc), None);

    // The workflow of another space, and one that no space has.
    for name in [&adhoc, &nope] {
        assert_eq!(seed.accepted_workflow(&team, name), None);
        assert_eq!(seed.workflow_yaml(&team, name), None);
        assert_eq!(seed.paused_state(&team, name), None);
    }

    // A paused state is returned also for a workflow that has no record.
    let alone = Seed::new().paused(paused(PP));
    assert_eq!(alone.paused_state(&team, &portal), Some(&paused(PP)));
    assert_eq!(alone.accepted_workflow(&team, &portal), None);
}

#[test]
fn case_06_a_seed_that_names_a_space_without_defining_it_is_refused() {
    let (team, ghost) = (space("team"), space("ghost"));

    let mut elsewhere = record(AA);
    elsewhere.space = ghost.clone();
    let mut paused_elsewhere = paused(PP);
    paused_elsewhere.space = ghost.clone();

    let seeds = [
        (
            "the first argument of parent",
            Seed::new().space(&team, Folder).parent(&ghost, &team),
        ),
        (
            "the second argument of parent",
            Seed::new().space(&team, Folder).parent(&team, &ghost),
        ),
        ("timezone", Seed::new().timezone(&ghost, "UTC")),
        ("schedules_on", Seed::new().schedules_on(&ghost, true)),
        ("grant", Seed::new().grant(&ghost, "alice", Reader)),
        ("var", Seed::new().var(&ghost, var("BUCKET"), "1")),
        ("secret", Seed::new().secret(&ghost, secret("S3_KEY"))),
        ("pool", Seed::new().pool(&ghost, pool("db"), load(1, 0, 0))),
        ("workflow", Seed::new().workflow(elsewhere, YM2)),
        ("paused", Seed::new().paused(paused_elsewhere)),
    ];
    for (what, seed) in seeds {
        match refused(seed) {
            SeedError::NoSpace { space } => assert_eq!(space, ghost, "{what}"),
            other => panic!("{what}: not NoSpace: {other:?}"),
        }
    }

    // The least name, in the order of `SpaceName`, and not the first call.
    let seed = Seed::new()
        .timezone(&space("c"), "UTC")
        .timezone(&space("b"), "UTC")
        .space(&space("a"), Folder);
    match refused(seed) {
        SeedError::NoSpace { space: least } => assert_eq!(least, space("b")),
        other => panic!("not NoSpace: {other:?}"),
    }
}

#[test]
fn case_07_a_space_that_is_its_own_parent_and_a_parent_with_a_parent_are_refused() {
    let (a, b, c) = (space("a"), space("b"), space("c"));

    match refused(Seed::new().space(&a, Folder).parent(&a, &a)) {
        SeedError::OwnParent { space } => assert_eq!(space, a),
        other => panic!("not OwnParent: {other:?}"),
    }

    let chained = Seed::new()
        .space(&a, Folder)
        .space(&b, Folder)
        .space(&c, Folder)
        .parent(&c, &b)
        .parent(&b, &a);
    match refused(chained) {
        SeedError::ParentHasParent { space, parent } => {
            assert_eq!(space, c);
            assert_eq!(parent, b);
        }
        other => panic!("not ParentHasParent: {other:?}"),
    }

    // Two spaces that name each other: the least space whose parent has one.
    let each_other = Seed::new()
        .space(&a, Folder)
        .space(&b, Folder)
        .parent(&a, &b)
        .parent(&b, &a);
    match refused(each_other) {
        SeedError::ParentHasParent { space, parent } => {
            assert_eq!(space, a);
            assert_eq!(parent, b);
        }
        other => panic!("not ParentHasParent: {other:?}"),
    }
}

#[test]
fn case_08_administrators_and_grants_that_the_access_map_refuses_are_refused() {
    let team = space("team");

    let seeds = [
        (
            Seed::new()
                .space(&team, Folder)
                .grant(&team, "alice", Administrator),
            AccessMapError::AdministratorGrant {
                space: team.clone(),
                subject: Subject::user("alice"),
            },
        ),
        (
            Seed::new().administrator(""),
            AccessMapError::EmptyAdministrator,
        ),
        (
            Seed::new().space(&team, Folder).grant(&team, "", Reader),
            AccessMapError::EmptySubject {
                space: team.clone(),
            },
        ),
    ];
    for (seed, expected) in seeds {
        match refused(seed) {
            SeedError::Access { source } => assert_eq!(source, expected),
            other => panic!("not Access with {expected:?}: {other:?}"),
        }
    }
}

#[test]
fn case_09_a_workflow_whose_file_does_not_read_or_does_not_fit_its_record_is_refused() {
    let (team, sandbox) = (space("team"), space("sandbox"));
    let s = || Seed::new().space(&team, Folder).space(&sandbox, Api);
    let aw = record(AW);

    // The file does not read.
    let parse_error = match pero_workflow::parse(BROKEN) {
        Ok(_) => panic!("BROKEN reads as a workflow"),
        Err(error) => error,
    };
    match refused(s().workflow(record(AA), BROKEN)) {
        SeedError::Workflow {
            space,
            workflow: name,
            source,
        } => {
            assert_eq!(space, sandbox);
            assert_eq!(name, workflow("adhoc-report"));
            assert_eq!(source.to_string(), parse_error.to_string());
        }
        other => panic!("not Workflow: {other:?}"),
    }

    // The file of another workflow: the hash of the record is not the hash of the text.
    match refused(s().workflow(aw.clone(), YM2)) {
        SeedError::Hash {
            space,
            workflow: name,
            recorded,
            found,
        } => {
            assert_eq!(space, team);
            assert_eq!(name, workflow("portal-export"));
            assert_eq!(recorded, aw.hash);
            assert_eq!(found, ContentHash::of(YM2.as_bytes()));
        }
        other => panic!("not Hash: {other:?}"),
    }

    // One byte less: the hash is of the exact bytes of the text.
    let shorter = match YML.strip_suffix('\n') {
        Some(text) => text,
        None => panic!("YML does not end with a line feed"),
    };
    match refused(s().workflow(aw.clone(), shorter)) {
        SeedError::Hash {
            space,
            workflow: name,
            recorded,
            found,
        } => {
            assert_eq!(space, team);
            assert_eq!(name, workflow("portal-export"));
            assert_eq!(recorded, aw.hash);
            assert_eq!(found, ContentHash::of(shorter.as_bytes()));
        }
        other => panic!("not Hash: {other:?}"),
    }

    // The file names another workflow than the record.
    let mut renamed = record(AA);
    renamed.workflow = workflow("other-name");
    match refused(s().workflow(renamed, YM2)) {
        SeedError::Name {
            space,
            workflow: name,
            found,
        } => {
            assert_eq!(space, sandbox);
            assert_eq!(name, workflow("other-name"));
            assert_eq!(found, workflow("adhoc-report"));
        }
        other => panic!("not Name: {other:?}"),
    }
}

#[test]
fn case_10_the_checks_of_a_seed_come_in_their_order() {
    let (team, sandbox, ghost, a) = (space("team"), space("sandbox"), space("ghost"), space("a"));

    // A space that is not defined, before a workflow that does not fit.
    let seed = Seed::new()
        .space(&team, Folder)
        .workflow(record(AW), YM2)
        .timezone(&ghost, "UTC");
    match refused(seed) {
        SeedError::NoSpace { space } => assert_eq!(space, ghost),
        other => panic!("not NoSpace: {other:?}"),
    }

    // The parents, before the access map.
    let seed = Seed::new()
        .space(&a, Folder)
        .parent(&a, &a)
        .administrator("");
    match refused(seed) {
        SeedError::OwnParent { space } => assert_eq!(space, a),
        other => panic!("not OwnParent: {other:?}"),
    }

    // The access map, before the workflows.
    let seed = Seed::new()
        .space(&team, Folder)
        .workflow(record(AW), YM2)
        .administrator("");
    match refused(seed) {
        SeedError::Access { source } => assert_eq!(source, AccessMapError::EmptyAdministrator),
        other => panic!("not Access: {other:?}"),
    }

    // The workflows in the order of their spaces, not of the calls: `sandbox` before `team`.
    let seed = Seed::new()
        .space(&team, Folder)
        .space(&sandbox, Api)
        .workflow(record(AW), YM2)
        .workflow(record(AA), BROKEN);
    match refused(seed) {
        SeedError::Workflow {
            space,
            workflow: name,
            ..
        } => {
            assert_eq!(space, sandbox);
            assert_eq!(name, workflow("adhoc-report"));
        }
        other => panic!("not Workflow: {other:?}"),
    }
}

#[test]
fn case_11_a_seed_with_what_this_task_does_not_check_is_accepted() {
    let (mars, system) = (space("mars"), space("system"));
    // Two user ids with one name, an administrator and a grant whose names no user has, a
    // time zone that does not exist, and a space named `system` with a parent and a grant.
    let seed = Seed::new()
        .user(CAROL, "carol")
        .user(1010, "carol")
        .administrator("carol")
        .administrator("zed")
        .space(&mars, Api)
        .timezone(&mars, "Mars/Olympus")
        .grant(&mars, "nobody", Reader)
        .space(&system, Folder)
        .parent(&system, &mars)
        .grant(&system, "erin", Member);
    let started = start(seed);

    let first = started.call(CAROL, "daemon_status", "{}");
    let second = started.call(1010, "daemon_status", "{}");
    assert_is("the two user ids of carol", &second, &first);
    assert_eq!(first.0, 200);
    let status = status_of("daemon_status of carol", &first);
    let found = match status.spaces.iter().find(|entry| entry.space == mars) {
        Some(entry) => entry,
        None => panic!("the status has no space mars: {status:?}"),
    };
    assert_eq!(found.timezone, "Mars/Olympus");
    started.assert_unchanged();
}

#[test]
fn case_12_a_paused_state_without_a_record_is_kept_and_is_no_workflow() {
    const ORPHAN: &str = r#"{"format":1,"space":"team","workflow":"gone","paused":true,"changed_at":"2026-12-02T08:00:00.000Z","changed_by":{"kind":"user","name":"alice"}}"#;
    const GONE: &str = r#"{"space":"team","workflow":"gone"}"#;

    let started = start(base().paused(paused(ORPHAN)));
    started.at(9);

    assert_json(
        "workflow_list of team",
        &started.call(ALICE, "workflow_list", r#"{"space":"team"}"#),
        &json(&list_of(&[S_PORTAL])),
    );
    for name in ["workflow_show", "workflow_pause", "workflow_resume"] {
        assert_is(
            name,
            &started.call(ALICE, name, GONE),
            &no_workflow("gone", "team"),
        );
    }

    started.assert_unchanged();
    assert_eq!(
        started
            .stub
            .snapshot()
            .paused_state(&space("team"), &workflow("gone")),
        Some(&paused(ORPHAN))
    );
}
