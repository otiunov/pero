//! The unit tests of the system space: the unit cases 32 to 38, 61 and 62 of the task.
//!
//! Every file of a test lies in a `tempfile::TempDir` that the test made. No test starts a
//! process or waits on real time.

use std::cell::RefCell;
use std::error::Error;

use pero_config::{Config, Environment};
use pero_contracts::api::{CheckFinding, CheckLayer, CheckReport};
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, LastInterval, PausedState, StateFile,
};
use pero_contracts::workflow::{Hook, SecretName, VarName};
use pero_contracts::{ContentHash, SpaceName, Timestamp, WorkflowName};
use pero_state::{
    Acceptance, AcceptedCopy, AuditTrail, ChangeWorkflowError, FileStore, NewVersion,
    ReadWorkflowError, Removal, StorageError, WorkflowStore, WriteWorkflowError,
};

use super::{
    EnsureError, Ensured, Kept, PERO_EXE_VAR, PRUNE_WORKFLOW_NAME, PRUNE_WORKFLOW_YAML,
    SystemVarsError, ensure_built_in, system_notify, system_vars,
};
use crate::prune::step_vars;

const HASH: &str = "sha256:70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba";

const UNREADABLE: &str = "the workflow prune of the space system cannot be read, and the built-in definition was not written over it";
const REFUSED: &str = "the built-in definition of the workflow prune of the space system did not pass the preflight check and was not written";
const NOT_ACCEPTED: &str =
    "the built-in definition of the workflow prune of the space system was not accepted";

const VARS_TEXT: &str = r#"[vars]
BUCKET = "backups"
MY_PRUNE_X = "m"
PERO_EXE = "/bin/false"
PRUNES = "kept"
PRUNE_DATA_ROOT = "/"
PRUNE_EXTRA = "x"
PRUNE_KEEP_RUNS = "1d"
REGION = "eu"
"#;

const NOTIFY_TEXT: &str = r#"[[notify.failed]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN"]

[[notify.failed]]
run = "tell mail"
timeout = "1m"

[[notify.recovered]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN", "CHAT_ROOM"]
"#;

const RULES: [(&str, &str); 3] = [
    ("PERO_DAEMON_KEEP_LOGS", "30d"),
    ("PERO_DAEMON_KEEP_RUNS", "90d"),
    ("PERO_DAEMON_MAX_SIZE_MB", "100"),
];

fn sys() -> SpaceName {
    SpaceName::new("system").unwrap()
}

fn prune_name() -> WorkflowName {
    WorkflowName::new(PRUNE_WORKFLOW_NAME).unwrap()
}

fn t1() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

fn t2() -> Timestamp {
    "2026-12-26T03:00:00.000Z".parse().unwrap()
}

/// A configuration with the three roots as texts, which nothing opens, a main file when
/// `main` names one, and `more` in the environment.
fn config(main: Option<&std::path::Path>, more: &[(&str, &str)]) -> Config {
    let mut pairs = vec![
        ("PERO_DAEMON_SPACES_ROOT", "/srv/pero/spaces"),
        ("PERO_DAEMON_APPS_ROOT", "/srv/pero/apps"),
        ("PERO_DAEMON_DATA_ROOT", "/srv/pero/data"),
    ];
    pairs.extend_from_slice(more);
    Config::load(main, &Environment::new(pairs)).unwrap()
}

/// The configuration of a main file with this text, in a temporary folder of the test.
fn config_of(text: &str, more: &[(&str, &str)]) -> Config {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("pero.toml");
    std::fs::write(&file, text).unwrap();
    config(Some(&file), more)
}

fn pair(key: &str, value: &str) -> (String, String) {
    (key.to_owned(), value.to_owned())
}

fn hook(run: &str, workdir: Option<&str>, secrets: &[&str]) -> Hook {
    Hook {
        workdir: workdir.map(str::to_owned),
        run: run.to_owned(),
        timeout: Some("1m".parse().unwrap()),
        secrets: secrets
            .iter()
            .map(|name| SecretName::new(*name).unwrap())
            .collect(),
    }
}

fn record(hash: ContentHash, through: AcceptedThrough) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: AcceptedWorkflow::FORMAT,
        space: sys(),
        workflow: prune_name(),
        version: 7,
        hash,
        accepted_at: t1(),
        accepted_by: Actor::Daemon,
        through,
        source_root: None,
        source_file: None,
    }
}

fn passing() -> CheckReport {
    CheckReport {
        layers: vec![CheckLayer::File, CheckLayer::Environment],
        findings: Vec::new(),
        commands: Vec::new(),
    }
}

/// One call that `ensure_built_in` made, as the list of a test keeps it.
#[derive(Debug, PartialEq, Eq)]
enum Call {
    Read(SpaceName, WorkflowName),
    Check(Vec<u8>),
    Accept(NewVersion, Option<u32>),
}

/// `FAKE`: a store that answers the read and the accept from the values it was given,
/// writes every call into its list, and fails the test in every other method.
struct Fake {
    calls: RefCell<Vec<Call>>,
    read: RefCell<Option<Result<Option<AcceptedCopy>, ReadWorkflowError>>>,
    accept: RefCell<Option<Result<Acceptance, ChangeWorkflowError>>>,
}

impl Fake {
    fn new(
        read: Result<Option<AcceptedCopy>, ReadWorkflowError>,
        accept: Option<Result<Acceptance, ChangeWorkflowError>>,
    ) -> Fake {
        Fake {
            calls: RefCell::new(Vec::new()),
            read: RefCell::new(Some(read)),
            accept: RefCell::new(accept),
        }
    }

    /// A check that writes its call into the list of the store and returns `report`.
    fn check(&self, report: CheckReport) -> impl FnOnce(&[u8]) -> CheckReport + '_ {
        move |bytes| {
            self.calls.borrow_mut().push(Call::Check(bytes.to_vec()));
            report
        }
    }
}

fn never(_: &[u8]) -> CheckReport {
    panic!("the check was called for a workflow that is not missing")
}

impl WorkflowStore for Fake {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.calls
            .borrow_mut()
            .push(Call::Accept(new.clone(), base_version));
        match self.accept.borrow_mut().take() {
            Some(answer) => answer,
            None => panic!("accept_workflow was called without an answer"),
        }
    }

    async fn remove_workflow(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
        _: Timestamp,
        _: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        panic!("remove_workflow was called")
    }

    async fn accepted_record(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        panic!("accepted_record was called")
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.calls
            .borrow_mut()
            .push(Call::Read(space.clone(), workflow.clone()));
        match self.read.borrow_mut().take() {
            Some(answer) => answer,
            None => panic!("accepted_workflow was called twice"),
        }
    }

    async fn workflow_names(&self, _: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        panic!("workflow_names was called")
    }

    async fn paused_state(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        panic!("paused_state was called")
    }

    async fn write_paused_state(&self, _: &PausedState) -> Result<(), WriteWorkflowError> {
        panic!("write_paused_state was called")
    }

    async fn remove_paused_state(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<(), StorageError> {
        panic!("remove_paused_state was called")
    }

    async fn last_interval(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        panic!("last_interval was called")
    }

    async fn write_last_interval(&self, _: &LastInterval) -> Result<(), WriteWorkflowError> {
        panic!("write_last_interval was called")
    }

    async fn remove_last_interval(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<(), StorageError> {
        panic!("remove_last_interval was called")
    }

    async fn audit_trail(
        &self,
        _: &SpaceName,
        _: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        panic!("audit_trail was called")
    }
}

fn read_call() -> Call {
    Call::Read(sys(), prune_name())
}

// Case 32.
#[test]
fn case_32_the_text_has_the_bytes_and_the_hash_of_the_specification() {
    assert_eq!(PRUNE_WORKFLOW_YAML.len(), 566);
    assert_eq!(
        ContentHash::of(PRUNE_WORKFLOW_YAML.as_bytes()).to_string(),
        HASH
    );
    assert!(PRUNE_WORKFLOW_YAML.is_ascii());
    assert!(!PRUNE_WORKFLOW_YAML.contains('\r'));
    assert!(PRUNE_WORKFLOW_YAML.ends_with("safe_to_restart: true\n"));
    assert!(!PRUNE_WORKFLOW_YAML.ends_with("\n\n"));
}

// Case 33.
#[test]
fn case_33_the_pairs_of_the_daemon_and_the_refused_paths() {
    let plain = config(None, &[]);
    let with_rules = config(None, &RULES);

    // Case 8.
    let vars = system_vars(&plain, "/opt/pero/bin/pero").unwrap();
    assert_eq!(
        vars.pairs,
        vec![
            pair("PERO_EXE", "/opt/pero/bin/pero"),
            pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
        ]
    );
    assert!(vars.reserved.is_empty());

    // Case 9.
    let vars = system_vars(&with_rules, "/opt/pero/bin/pero").unwrap();
    assert_eq!(
        vars.pairs,
        vec![
            pair("PERO_EXE", "/opt/pero/bin/pero"),
            pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
            pair("PRUNE_KEEP_LOGS", "30d"),
            pair("PRUNE_KEEP_RUNS", "90d"),
            pair("PRUNE_MAX_SIZE_MB", "100"),
        ]
    );
    let of_the_step: Vec<(String, String)> = step_vars(&with_rules)
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    assert_eq!(vars.pairs[1..], of_the_step[..]);
    assert!(vars.reserved.is_empty());

    // Case 10, and one more text: a control character above U+007F.
    let empty = system_vars(&plain, "").unwrap_err();
    assert_eq!(empty, SystemVarsError::Empty);
    assert_eq!(empty.to_string(), "the path of the executable is empty");

    let line_feed = system_vars(&plain, "/a\nb").unwrap_err();
    assert_eq!(
        line_feed,
        SystemVarsError::ControlCharacter {
            value: "/a\nb".to_owned()
        }
    );
    assert_eq!(
        line_feed.to_string(),
        "the path of the executable \"/a\\nb\" holds a control character"
    );
    for text in ["/a\u{7f}", "/a\u{85}", "/a\u{9f}b", "a\tb"] {
        assert_eq!(
            system_vars(&plain, text),
            Err(SystemVarsError::ControlCharacter {
                value: text.to_owned()
            }),
            "{text:?}"
        );
    }

    let relative = system_vars(&plain, "pero").unwrap_err();
    assert_eq!(
        relative,
        SystemVarsError::NotAbsolute {
            value: "pero".to_owned()
        }
    );
    assert_eq!(
        relative.to_string(),
        "the path of the executable \"pero\" is not absolute"
    );
    assert_eq!(
        system_vars(&plain, "./pero"),
        Err(SystemVarsError::NotAbsolute {
            value: "./pero".to_owned()
        })
    );

    // Case 11: a path is a text, and nothing is asked of the file system.
    let tmp = tempfile::tempdir().unwrap();
    let nowhere = tmp.path().join("no/such");
    for text in ["/opt/a b/$x/../pe'ro*", nowhere.to_str().unwrap()] {
        let vars = system_vars(&plain, text).unwrap();
        assert_eq!(vars.pairs[0], pair(PERO_EXE_VAR, text));
    }

    // V3, V2: only a control character is refused, so a UTF-8 path with characters outside
    // ASCII is taken unchanged, and the pairs are those of the daemon.
    for text in [
        "/opt/p\u{e9}ro/bin/pero",
        "/Users/\u{6d4b}\u{8bd5}/\u{43f}\u{435}\u{440}\u{43e} \u{1f980}",
    ] {
        let vars = system_vars(&plain, text).unwrap();
        assert_eq!(
            vars.pairs,
            vec![
                pair("PERO_EXE", text),
                pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
            ],
            "{text:?}"
        );
        assert!(vars.reserved.is_empty());
    }
}

// Case 34.
#[tokio::test(flavor = "local")]
async fn case_34_a_missing_workflow_is_read_checked_and_accepted_in_this_order() {
    let accepted = record(ContentHash::of(b"any text"), AcceptedThrough::BuiltIn);
    let fake = Fake::new(
        Ok(None),
        Some(Ok(Acceptance {
            previous: None,
            accepted: accepted.clone(),
            damaged: Some("p".to_owned()),
        })),
    );

    let answer = ensure_built_in(
        &fake,
        &sys(),
        &prune_name(),
        "any text",
        t1(),
        fake.check(passing()),
    )
    .await
    .unwrap();

    assert_eq!(
        answer,
        Ensured::Created {
            accepted,
            damaged: Some("p".to_owned()),
        }
    );
    assert_eq!(
        *fake.calls.borrow(),
        vec![
            read_call(),
            Call::Check(b"any text".to_vec()),
            Call::Accept(
                NewVersion {
                    space: sys(),
                    workflow: prune_name(),
                    yaml: "any text".to_owned(),
                    accepted_at: t1(),
                    accepted_by: Actor::Daemon,
                    through: AcceptedThrough::BuiltIn,
                    source_root: None,
                    source_file: None,
                },
                None,
            ),
        ]
    );
}

// Case 35.
#[tokio::test(flavor = "local")]
async fn case_35_a_version_that_is_there_is_kept_and_named() {
    let text = "any text";
    let other = ContentHash::of(b"another text");
    let copies = [
        (
            record(ContentHash::of(text.as_bytes()), AcceptedThrough::Apply),
            Kept::Current,
        ),
        (
            record(ContentHash::of(text.as_bytes()), AcceptedThrough::BuiltIn),
            Kept::Current,
        ),
        (
            record(other, AcceptedThrough::BuiltIn),
            Kept::EarlierBuiltIn,
        ),
        (record(other, AcceptedThrough::Reload), Kept::Changed),
        (record(other, AcceptedThrough::Apply), Kept::Changed),
    ];
    for (record, what) in copies {
        let fake = Fake::new(
            Ok(Some(AcceptedCopy {
                record: record.clone(),
                yaml: "what the store holds".to_owned(),
            })),
            None,
        );

        let answer = ensure_built_in(&fake, &sys(), &prune_name(), text, t2(), never)
            .await
            .unwrap();

        assert_eq!(
            answer,
            Ensured::Kept {
                accepted: record,
                what
            }
        );
        assert_eq!(*fake.calls.borrow(), vec![read_call()]);
    }
}

// Case 36.
#[tokio::test(flavor = "local")]
async fn case_36_what_cannot_be_read_is_an_error_with_its_cause() {
    let fake = Fake::new(
        Err(ReadWorkflowError::CopyNotText {
            path: "d/v1.yaml".to_owned(),
        }),
        None,
    );

    let error = ensure_built_in(&fake, &sys(), &prune_name(), "any text", t1(), never)
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), UNREADABLE);
    let cause = error.source().unwrap().to_string();
    let of_the_store = ReadWorkflowError::CopyNotText {
        path: "d/v1.yaml".to_owned(),
    };
    assert_eq!(cause, of_the_store.to_string());
    match error {
        EnsureError::Unreadable {
            space,
            workflow,
            source,
        } => {
            assert_eq!(space, sys());
            assert_eq!(workflow, prune_name());
            assert!(matches!(
                *source,
                ReadWorkflowError::CopyNotText { ref path } if path == "d/v1.yaml"
            ));
        }
        other => panic!("not Unreadable: {other:?}"),
    }
    assert_eq!(*fake.calls.borrow(), vec![read_call()]);
}

// Case 37.
#[tokio::test(flavor = "local")]
async fn case_37_a_store_that_does_not_accept_is_an_error_with_its_cause() {
    let fake = Fake::new(
        Ok(None),
        Some(Err(ChangeWorkflowError::VersionOverflow {
            space: sys(),
            workflow: prune_name(),
        })),
    );

    let error = ensure_built_in(
        &fake,
        &sys(),
        &prune_name(),
        "any text",
        t1(),
        fake.check(passing()),
    )
    .await
    .unwrap_err();

    assert_eq!(error.to_string(), NOT_ACCEPTED);
    let of_the_store = ChangeWorkflowError::VersionOverflow {
        space: sys(),
        workflow: prune_name(),
    };
    assert_eq!(
        error.source().unwrap().to_string(),
        of_the_store.to_string()
    );
    match error {
        EnsureError::NotAccepted {
            space,
            workflow,
            source,
        } => {
            assert_eq!(space, sys());
            assert_eq!(workflow, prune_name());
            assert!(matches!(
                *source,
                ChangeWorkflowError::VersionOverflow { .. }
            ));
        }
        other => panic!("not NotAccepted: {other:?}"),
    }
    let calls = fake.calls.borrow();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0], read_call());
    assert_eq!(calls[1], Call::Check(b"any text".to_vec()));
    assert!(matches!(calls[2], Call::Accept(_, None)));
}

// Case 38.
#[tokio::test(flavor = "local")]
async fn case_38_a_file_store_writes_keeps_and_writes_again_after_a_removal() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data");
    std::fs::create_dir(&root).unwrap();
    let store = FileStore::new(root.to_str().unwrap()).unwrap();
    let (space, workflow) = (sys(), prune_name());
    let pass = |bytes: &[u8]| {
        assert_eq!(bytes, PRUNE_WORKFLOW_YAML.as_bytes());
        passing()
    };

    // Case 14.
    let first = ensure_built_in(&store, &space, &workflow, PRUNE_WORKFLOW_YAML, t1(), pass)
        .await
        .unwrap();
    let Ensured::Created {
        accepted: written,
        damaged: None,
    } = first
    else {
        panic!("not Created without a damaged file: {first:?}")
    };
    assert_eq!(written.version, 1);
    assert_eq!(written.hash.to_string(), HASH);
    assert_eq!(written.accepted_at, t1());
    assert_eq!(written.accepted_by, Actor::Daemon);
    assert_eq!(written.through, AcceptedThrough::BuiltIn);
    assert_eq!(written.source_root, None);
    assert_eq!(written.source_file, None);
    let copy = store
        .accepted_workflow(&space, &workflow)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(copy.record, written);
    assert_eq!(copy.yaml, PRUNE_WORKFLOW_YAML);

    // Case 15.
    let second = ensure_built_in(&store, &space, &workflow, PRUNE_WORKFLOW_YAML, t2(), never)
        .await
        .unwrap();
    assert_eq!(
        second,
        Ensured::Kept {
            accepted: written,
            what: Kept::Current,
        }
    );

    // Case 23.
    store
        .remove_workflow(&space, &workflow, t2(), &Actor::Daemon)
        .await
        .unwrap();
    let third = ensure_built_in(&store, &space, &workflow, PRUNE_WORKFLOW_YAML, t2(), pass)
        .await
        .unwrap();
    let Ensured::Created {
        accepted: again,
        damaged: None,
    } = third
    else {
        panic!("not Created without a damaged file: {third:?}")
    };
    assert_eq!(again.version, 2);
    assert_eq!(again.accepted_at, t2());
    assert_eq!(again.through, AcceptedThrough::BuiltIn);
    let fourth = ensure_built_in(&store, &space, &workflow, PRUNE_WORKFLOW_YAML, t2(), never)
        .await
        .unwrap();
    assert_eq!(
        fourth,
        Ensured::Kept {
            accepted: again,
            what: Kept::Current,
        }
    );
}

// Case 61.
#[tokio::test(flavor = "local")]
async fn case_61_a_report_that_does_not_pass_refuses_before_any_write() {
    let finding = |layer| CheckFinding {
        layer,
        step: None,
        message: "the space system has no variable PERO_EXE".to_owned(),
    };
    let all = vec![CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe];
    let reports = [
        // (a) both layers and one finding.
        CheckReport {
            layers: vec![CheckLayer::File, CheckLayer::Environment],
            findings: vec![finding(CheckLayer::Environment)],
            commands: Vec::new(),
        },
        // (b) the layer `file` alone and no finding.
        CheckReport {
            layers: vec![CheckLayer::File],
            findings: Vec::new(),
            commands: Vec::new(),
        },
        // (c) a finding of a further layer refuses too: a report passes only without any.
        CheckReport {
            layers: all,
            findings: vec![finding(CheckLayer::Probe)],
            commands: Vec::new(),
        },
        // E11: a finding of the layer `file` refuses too, also in a report that names both
        // layers, which the real check does not return today.
        CheckReport {
            layers: vec![CheckLayer::File, CheckLayer::Environment],
            findings: vec![finding(CheckLayer::File)],
            commands: Vec::new(),
        },
        // The layer `environment` alone, and no layer at all.
        CheckReport {
            layers: vec![CheckLayer::Environment],
            findings: Vec::new(),
            commands: Vec::new(),
        },
        CheckReport {
            layers: Vec::new(),
            findings: Vec::new(),
            commands: Vec::new(),
        },
    ];
    for report in reports {
        let fake = Fake::new(Ok(None), None);

        let error = ensure_built_in(
            &fake,
            &sys(),
            &prune_name(),
            "any text",
            t1(),
            fake.check(report.clone()),
        )
        .await
        .unwrap_err();

        assert_eq!(error.to_string(), REFUSED);
        assert!(error.source().is_none());
        match error {
            EnsureError::Refused {
                space,
                workflow,
                report: returned,
            } => {
                assert_eq!(space, sys());
                assert_eq!(workflow, prune_name());
                assert_eq!(returned, report);
            }
            other => panic!("not Refused: {other:?}"),
        }
        assert_eq!(
            *fake.calls.borrow(),
            vec![read_call(), Call::Check(b"any text".to_vec())]
        );
    }
}

// Case 62.
#[test]
fn case_62_the_variables_and_the_commands_that_the_system_space_takes() {
    // Case 51: the order of the keys, not of the file, and a value with a `/` unchanged.
    let c = config_of("[vars]\nREGION = \"eu\"\nBUCKET = \"s3://b\"\n", &[]);
    let vars = system_vars(&c, "/opt/pero").unwrap();
    assert_eq!(
        vars.pairs,
        vec![
            pair("PERO_EXE", "/opt/pero"),
            pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
            pair("BUCKET", "s3://b"),
            pair("REGION", "eu"),
        ]
    );
    assert!(vars.reserved.is_empty());

    // Case 52: the names of the daemon are not taken from the main file.
    let c = config_of(VARS_TEXT, &[]);
    let vars = system_vars(&c, "/opt/pero").unwrap();
    assert_eq!(
        vars.pairs,
        vec![
            pair("PERO_EXE", "/opt/pero"),
            pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
            pair("BUCKET", "backups"),
            pair("MY_PRUNE_X", "m"),
            pair("PRUNES", "kept"),
            pair("REGION", "eu"),
        ]
    );
    let reserved: Vec<&str> = vars.reserved.iter().map(VarName::as_str).collect();
    assert_eq!(
        reserved,
        [
            "PERO_EXE",
            "PRUNE_DATA_ROOT",
            "PRUNE_EXTRA",
            "PRUNE_KEEP_RUNS"
        ]
    );

    // V7: of the names around `PERO_EXE` only that key itself belongs to the daemon. A key
    // that begins with its text and goes on, and one that is a part of it, are taken.
    let c = config_of(
        "[vars]\nPERO_EX = \"a\"\nPERO_EXE = \"/bin/false\"\nPERO_EXE_DIR = \"d\"\nPERO_EXECUTABLE = \"e\"\n",
        &[],
    );
    let vars = system_vars(&c, "/opt/pero").unwrap();
    assert_eq!(
        vars.pairs,
        vec![
            pair("PERO_EXE", "/opt/pero"),
            pair("PRUNE_DATA_ROOT", "/srv/pero/data"),
            pair("PERO_EX", "a"),
            pair("PERO_EXECUTABLE", "e"),
            pair("PERO_EXE_DIR", "d"),
        ]
    );
    let reserved: Vec<&str> = vars.reserved.iter().map(VarName::as_str).collect();
    assert_eq!(reserved, ["PERO_EXE"]);

    // With rules, every key still comes once and the rule of the daemon is the value.
    let c = config_of(VARS_TEXT, &RULES);
    let vars = system_vars(&c, "/opt/pero").unwrap();
    let mut keys: Vec<&str> = vars.pairs.iter().map(|(key, _)| key.as_str()).collect();
    assert!(vars.pairs.contains(&pair("PRUNE_KEEP_RUNS", "90d")));
    assert_eq!(keys.len(), 9);
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 9);

    // Case 53 (a).
    let none = system_notify(&[]);
    assert!(none.commands.is_empty());
    assert!(none.with_secrets.is_empty());

    // Case 53 (b).
    let tell = hook("tell failed", None, &[]);
    let chat = hook("tell chat", None, &["CHAT_TOKEN"]);
    let tell_in_tools = hook("tell failed", Some("tools"), &[]);
    let chat_with_two = hook("tell chat", None, &["CHAT_TOKEN", "CHAT_ROOM"]);
    let list = [
        tell.clone(),
        chat.clone(),
        tell_in_tools.clone(),
        chat_with_two,
    ];
    let taken = system_notify(&list);
    assert_eq!(taken.commands, vec![tell, tell_in_tools]);
    assert_eq!(taken.with_secrets, vec![1, 3]);

    // N1, A3: the working directory of a command is not looked at. A command without a
    // secret whose `workdir` starts with `./` is taken, and is no place of `with_secrets`.
    let tell_in_source = hook("tell failed", Some("./tools"), &[]);
    let chat_in_source = hook("tell chat", Some("./tools"), &["CHAT_TOKEN"]);
    let taken = system_notify(&[chat_in_source, tell_in_source.clone()]);
    assert_eq!(taken.commands, vec![tell_in_source]);
    assert_eq!(taken.with_secrets, vec![0]);

    // Case 53 (c).
    let taken = system_notify(&[chat.clone(), chat]);
    assert!(taken.commands.is_empty());
    assert_eq!(taken.with_secrets, vec![0, 1]);

    // Case 53 (d).
    let c = config_of(NOTIFY_TEXT, &[]);
    let failed = system_notify(c.notify_failed());
    assert_eq!(failed.commands.len(), 1);
    assert_eq!(failed.commands[0], c.notify_failed()[1]);
    assert_eq!(failed.commands[0].run, "tell mail");
    assert_eq!(failed.with_secrets, vec![0]);
    let recovered = system_notify(c.notify_recovered());
    assert!(recovered.commands.is_empty());
    assert_eq!(recovered.with_secrets, vec![0]);
}
