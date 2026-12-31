//! The surface: the cases 1 to 6 (GN1, GN2, TS1 to TS3, and ST7 (5) and DL5 for the system
//! space).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::Path;
use std::rc::Rc;

use pero_access::Admitted;
use pero_config::{Config, Environment, Pool, PoolOwner, SecretProvider, SecretsError, Spaces};
use pero_contracts::api::{
    AccessLevel, ApplyOutcome, ManagedBy, WorkflowApplyResponse, WorkflowDeleteResponse,
};
use pero_contracts::state::{AcceptedThrough, Actor};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName};
use pero_contracts::{SharedClock, Timestamp};
use pero_preflight::{
    Applied, ApplyError, CheckEnvironment, DeleteError, TargetSpace, apply_workflow,
    delete_workflow,
};
use pero_state::{FileStore, NewVersion, WorkflowStore};

use crate::support::{
    Names, Scene, Tmp, Y1, Y2, alice, assert_outcome, caller, create_folder, delete_request, dev,
    duration, export, h2, ok, request, secret, space, t, two_o_clock, user, write_file,
};

#[test]
fn case_1_every_name_is_imported_from_the_crate_root() {
    // The two `use` lines of the case.
    #[allow(unused_imports)]
    use pero_preflight::{
        Applied, ApplyError, DeleteError, TargetSpace, apply_workflow, delete_workflow,
    };
    #[allow(unused_imports)]
    use pero_preflight::{
        CheckEnvironment, EnvironmentCheck, FileReport, MAX_FINDINGS, MESSAGE_CHARS,
        check_environment, check_file,
    };

    fn a_value<T: Debug + Clone + PartialEq + Eq>() {}
    fn an_error<T: Debug + std::error::Error>() {}
    fn named<T: ?Sized>() {}

    // Section 5.2: the derives of the two value types, and the two errors.
    a_value::<TargetSpace>();
    a_value::<Applied>();
    an_error::<ApplyError>();
    an_error::<DeleteError>();
    let _ = apply_workflow::<FileStore, Names>;
    let _ = delete_workflow::<FileStore>;

    // The items of 220 are where they were.
    named::<CheckEnvironment<'static>>();
    named::<EnvironmentCheck>();
    named::<FileReport>();
    let _ = check_environment;
    let _ = check_file;
    let _: usize = MAX_FINDINGS;
    let _: usize = MESSAGE_CHARS;
}

/// The generic function of case 2: it asks of `S` and `P` nothing but the two traits.
async fn through<S: WorkflowStore, P: SecretProvider>(
    store: &S,
    secrets: &P,
    clock: &SharedClock,
    admitted: &Admitted,
    target: &TargetSpace,
    at: Timestamp,
) -> (
    Result<Applied, ApplyError>,
    Result<WorkflowDeleteResponse, DeleteError>,
) {
    let applied = apply_workflow(
        store,
        secrets,
        clock,
        admitted,
        target,
        request(&dev(), Y1, None, None),
    )
    .await;
    let deleted = delete_workflow(store, admitted, target, delete_request(), at).await;
    (applied, deleted)
}

#[tokio::test(flavor = "local")]
async fn case_2_the_functions_ask_nothing_of_the_store_and_the_provider_but_the_traits() {
    let scene = Scene::new();
    // `REC` borrows the `FileStore` and holds a `RefCell`; `NONE` holds a `RefCell`.
    let rec = scene.rec();
    let none = Names::none();

    let (applied, deleted) = through(&rec, &none, &scene.clock, &alice(), &scene.dev, t(4)).await;

    let applied = ok(applied, "the apply of Y1");
    assert_outcome(&applied, ApplyOutcome::Created, 1, "the apply of Y1");
    let deleted = ok(deleted, "the delete");
    assert_eq!(deleted.deleted.version, 1, "the deleted version");
}

#[tokio::test(flavor = "local")]
async fn case_3_a_call_with_an_rc_of_the_store_runs_in_a_local_task() {
    let scene = Scene::new();
    let store: Rc<FileStore> = Rc::new(scene.tmp.store());
    let clock = scene.clock.clone();
    let alice = alice();
    let target = scene.dev.clone();

    let task = tokio::task::spawn_local(async move {
        let none = Names::none();
        apply_workflow(
            &*store,
            &none,
            &clock,
            &alice,
            &target,
            request(&dev(), Y1, None, None),
        )
        .await
    });

    let answer = match task.await {
        Ok(answer) => answer,
        Err(error) => panic!("the task of the case did not return: {error}"),
    };
    let applied = ok(answer, "the apply in the task");
    assert_outcome(&applied, ApplyOutcome::Created, 1, "the apply in the task");
}

/// `LAB`, the configuration of the cases 4 and 5.
struct Lab {
    tmp: Tmp,
    config: Config,
    spaces: Spaces,
}

/// The space file of `lab`, in which `TMP` stands for the path of `TMP`.
const LAB_FILE: &str = "managed_by = \"api\"
apps_root = \"TMP/apps-lab\"

[vars]
REGION = \"eu\"

[pools]
db = 2

[[notify.failed]]
workdir = \"hooks\"
run = \"./page.sh\"
timeout = \"2m\"

[[notify.recovered]]
run = \"echo recovered\"
timeout = \"30s\"
";

fn lab() -> Lab {
    let tmp = Tmp::new();
    create_folder(&tmp.at("spaces"));
    create_folder(&tmp.at("spaces.d"));
    write_file(&tmp.at("pero.toml"), "path = \"/opt/x:/bin\"\n");
    write_file(
        &tmp.at("spaces.d/lab.toml"),
        LAB_FILE.replace("TMP", tmp.path()),
    );

    let spaces_root = tmp.at("spaces");
    let apps_root = tmp.at("apps-main");
    let environment = Environment::new([
        ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
        ("PERO_DAEMON_APPS_ROOT", apps_root.as_str()),
        ("PERO_DAEMON_DATA_ROOT", "/x/data"),
        ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
    ]);
    let main_file = tmp.at("pero.toml");
    let config = match Config::load(Some(Path::new(&main_file)), &environment) {
        Ok(config) => config,
        Err(error) => panic!("the main file of LAB must load: {error:?}"),
    };
    let spaces = match Spaces::load(&config) {
        Ok(spaces) => spaces,
        Err(error) => panic!("the spaces of LAB must load: {error:?}"),
    };
    Lab {
        tmp,
        config,
        spaces,
    }
}

impl Lab {
    fn space(&self) -> &pero_config::Space {
        match self.spaces.get(&space("lab")) {
            Some(space) => space,
            None => panic!("LAB has no space lab"),
        }
    }

    /// `LAB_VALUE`.
    fn value(&self) -> TargetSpace {
        let region: VarName = match "REGION".parse() {
            Ok(name) => name,
            Err(error) => panic!("REGION is no variable name: {error:?}"),
        };
        let db: PoolName = match "db".parse() {
            Ok(name) => name,
            Err(error) => panic!("db is no pool name: {error:?}"),
        };
        TargetSpace {
            name: space("lab"),
            managed_by: ManagedBy::Api,
            vars: BTreeMap::from([(region, "eu".to_owned())]),
            pools: BTreeMap::from([(
                db,
                Pool {
                    owner: PoolOwner::Space(space("lab")),
                    limit: 2,
                },
            )]),
            apps_roots: vec![self.tmp.at("apps-lab"), self.tmp.at("apps-main")],
            path: "/opt/x:/bin".to_owned(),
            notify_failed: vec![Hook {
                workdir: Some("hooks".to_owned()),
                run: "./page.sh".to_owned(),
                timeout: Some(duration("2m")),
                secrets: vec![],
            }],
            notify_recovered: vec![Hook {
                workdir: None,
                run: "echo recovered".to_owned(),
                timeout: Some(duration("30s")),
                secrets: vec![],
            }],
        }
    }
}

#[test]
fn case_4_of_takes_the_eight_values_of_a_space_from_the_configuration() {
    let lab = lab();
    let config = &lab.config;
    let space = lab.space();

    let target = TargetSpace::of(config, space);

    assert_eq!(target, lab.value(), "the value is LAB_VALUE");

    // Member by member, what TS1 names.
    assert_eq!(target.name, *space.name(), "name");
    assert_eq!(target.managed_by, space.managed_by(), "managed_by");
    assert_eq!(target.vars, *space.vars(), "vars");
    assert_eq!(target.pools, *space.pools(), "pools");
    assert_eq!(target.apps_roots, space.apps_roots(), "apps_roots");
    assert_eq!(target.path, config.path(), "path");
    assert_eq!(target.notify_failed, space.notify_failed(), "notify_failed");
    assert_eq!(
        target.notify_recovered,
        space.notify_recovered(),
        "notify_recovered"
    );

    let clone = target.clone();
    assert_eq!(clone, target, "a clone equals the value");
    let other = TargetSpace {
        path: "/bin".to_owned(),
        ..target.clone()
    };
    assert_ne!(other, target, "a clone with another path differs");
}

/// Compares two environments member by member: `secrets` by `is_ok` and by the set.
fn assert_same_environment(found: &CheckEnvironment<'_>, of: &CheckEnvironment<'_>, what: &str) {
    assert_eq!(found.space, of.space, "{what}: space");
    assert_eq!(found.vars, of.vars, "{what}: vars");
    assert_eq!(found.pools, of.pools, "{what}: pools");
    assert_eq!(found.apps_roots, of.apps_roots, "{what}: apps_roots");
    assert_eq!(found.path, of.path, "{what}: path");
    assert_eq!(
        found.notify_failed, of.notify_failed,
        "{what}: notify_failed"
    );
    assert_eq!(
        found.notify_recovered, of.notify_recovered,
        "{what}: notify_recovered"
    );
    assert_eq!(found.source_root, of.source_root, "{what}: source_root");
    assert_eq!(
        found.secrets.is_ok(),
        of.secrets.is_ok(),
        "{what}: secrets, by is_ok"
    );
    assert_eq!(
        found.secrets.ok(),
        of.secrets.ok(),
        "{what}: secrets, by the set"
    );
}

#[test]
fn case_5_environment_is_the_environment_that_the_configuration_gives() {
    let lab = lab();
    let config = &lab.config;
    let space = lab.space();
    let target = TargetSpace::of(config, space);
    let names: BTreeSet<SecretName> = [secret("TOKEN")].into_iter().collect();
    let error = SecretsError::UnknownSpace {
        space: crate::support::space("lab"),
    };

    let found = target.environment(Ok(&names), Some("/src"));
    let of = CheckEnvironment::of(config, space, Ok(&names), Some("/src"));
    assert_same_environment(&found, &of, "with the names and a source root");
    // What the comparison rests on: the two arguments are in the answer.
    assert_eq!(found.source_root, Some("/src"));
    assert_eq!(found.secrets.ok(), Some(&names));
    assert_eq!(found.space, &target.name);

    let found = target.environment(Err(&error), None);
    let of = CheckEnvironment::of(config, space, Err(&error), None);
    assert_same_environment(&found, &of, "with the error and no source root");
    assert_eq!(found.source_root, None);
    match found.secrets {
        // TS2: `secrets` is the argument.
        Err(given) => assert!(
            std::ptr::eq(given, &error),
            "secrets: expected the error that was given, got {given:?}"
        ),
        Ok(set) => panic!("secrets: expected the error that was given, got {set:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_6_the_system_space_is_served_through_a_value_built_by_hand() {
    let scene = Scene::new();
    let system = space("system");
    // `SYS`: `DEV` with the name `system`.
    let sys = TargetSpace {
        name: system.clone(),
        ..scene.tmp.dev()
    };
    let root = caller("root", &[("system", AccessLevel::Administrator)]);
    let names = Names::unknown(system.clone());

    let built_in = NewVersion {
        space: system.clone(),
        workflow: export(),
        yaml: Y1.to_owned(),
        accepted_at: two_o_clock(),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::BuiltIn,
        source_root: None,
        source_file: None,
    };
    let start = ok(
        scene.store.accept_workflow(&built_in, None).await,
        "the built-in record of the start",
    );
    assert_eq!(start.accepted.version, 1, "the built-in record");

    scene.at(0);
    let applied = ok(
        apply_workflow(
            &scene.store,
            &names,
            &scene.clock,
            &root,
            &sys,
            request(&system, Y2, None, None),
        )
        .await,
        "the apply to the system space",
    );
    let response: &WorkflowApplyResponse = &applied.response;
    assert_eq!(response.outcome, ApplyOutcome::Replaced, "{response:?}");
    assert_eq!(response.space, system);
    assert_eq!(response.workflow, export());
    assert_eq!(response.accepted.version, 2, "accepted.version");
    assert_eq!(response.accepted.hash, h2(), "accepted.hash");
    assert_eq!(response.accepted.accepted_at, t(0), "accepted.accepted_at");
    assert_eq!(
        response.accepted.accepted_by,
        user("root"),
        "accepted.accepted_by"
    );
    assert_eq!(
        response.accepted.through,
        AcceptedThrough::Apply,
        "accepted.through"
    );
    let Some(previous) = &response.previous else {
        panic!("the apply names no previous version: {response:?}");
    };
    assert_eq!(previous.version, 1, "previous.version");
    assert_eq!(previous.accepted_by, Actor::Daemon, "previous.accepted_by");
    assert_eq!(
        previous.through,
        AcceptedThrough::BuiltIn,
        "previous.through"
    );
    assert_eq!(
        names.asked().as_slice(),
        std::slice::from_ref(&system),
        "the calls of names (CK1)"
    );

    let deleted = ok(
        delete_workflow(
            &scene.store,
            &root,
            &sys,
            pero_contracts::api::WorkflowDeleteRequest {
                space: system.clone(),
                workflow: export(),
            },
            t(4),
        )
        .await,
        "the delete in the system space",
    );
    assert_eq!(deleted.deleted.version, 2, "deleted.version");

    let record = ok(
        scene.store.accepted_record(&system, &export()).await,
        "accepted_record",
    );
    assert_eq!(record, None, "afterwards the workflow does not exist");
}
