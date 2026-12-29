//! Unit tests of the stubs and of the start of the daemon: cases 69, 71, 73 to 80 and 82 of
//! 020-skeleton, and cases 74 and 75 of 150-api-server, of which 74 replaces case 72 of 020. Cases 68, 70 and 81 are next to their code, in `logger`, `settings` and
//! `engine`.
//!
//! No test installs a signal handler, and no test sends a signal. A wrapper is a path that
//! does not exist or the fixture script kept in the crate, which ends by itself.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use clap::Parser;
use pero_api::server::{Commands as ApiCommands, Dispatch, workflow_schema_response};
use pero_contracts::api::{
    ApiError, COMMANDS, Caller, ErrorBody, ErrorCode, Handle, RunResponse, RunStartRequest,
    RunSummary, WorkflowSchemaRequest,
};
use pero_contracts::state::{
    Actor, Attempt, FailureReason, Invocation, RunContext, RunState, RunStatus, StateFile, StepKey,
    StepState, StepStatus, Trigger,
};
use pero_contracts::{
    ContentHash, Interval, ManualClock, RunId, SharedClock, SpaceName, StepId, Timestamp,
    WorkflowName,
};
use pero_wrapper::Launcher;

use crate::backend::{Backend, Entropy};
use crate::daemon::{self, Start};
use crate::engine::Engine;
use crate::settings::DaemonSettings;
use crate::{Cli, Commands, chain};

const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";
const MACHINE: &str = "etl-1";
const STEP_PATH: &str = "/usr/bin:/bin";

fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

fn clock() -> SharedClock {
    Arc::new(ManualClock::new(t0()))
}

fn me() -> String {
    pero_platform::user_by_uid(pero_platform::current_uid())
        .unwrap()
        .unwrap()
        .name
}

fn this_user() -> Caller {
    Caller::Local {
        uid: pero_platform::current_uid(),
    }
}

/// A source of randomness that gives these values in turn, and then the last one for ever.
fn entropy(values: &[u32]) -> Entropy {
    let mut values: VecDeque<u32> = values.iter().copied().collect();
    let mut last = 0;
    Box::new(move || {
        if let Some(value) = values.pop_front() {
            last = value;
        }
        Ok(last)
    })
}

/// Every entry below `root`, by its path relative to `root`: the bytes of a file, `None` for
/// a folder. Empty when `root` does not exist.
fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fn walk(root: &Path, dir: &Path, entries: &mut BTreeMap<String, Option<Vec<u8>>>) {
        let Ok(listing) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in listing {
            let path = entry.unwrap().path();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            if path.is_dir() {
                entries.insert(name, None);
                walk(root, &path, entries);
            } else {
                entries.insert(name, Some(std::fs::read(&path).unwrap()));
            }
        }
    }
    let mut entries = BTreeMap::new();
    walk(root, root, &mut entries);
    entries
}

/// A temporary folder with the three roots. The data root does not exist at first.
struct World {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl World {
    fn new() -> World {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        std::fs::create_dir(root.join("spaces")).unwrap();
        std::fs::create_dir(root.join("apps")).unwrap();
        World { _temp: temp, root }
    }

    fn path(&self, name: &str) -> String {
        self.root.join(name).to_str().unwrap().to_owned()
    }

    fn data(&self) -> PathBuf {
        self.root.join("data")
    }

    fn write_workflow(&self, space: &str, name: &str, bytes: &[u8]) {
        let dir = self.root.join("spaces").join(space).join("pero");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.yaml")), bytes).unwrap();
    }

    fn settings(&self) -> DaemonSettings {
        DaemonSettings {
            spaces_root: self.path("spaces"),
            apps_root: self.path("apps"),
            data_root: self.path("data"),
            socket: self.path("pero.sock"),
            path: STEP_PATH.to_owned(),
        }
    }

    /// A launcher on a path that does not exist.
    fn no_wrapper(&self) -> Launcher {
        Launcher::new(self.root.join("no-such-pero"), None)
    }

    fn backend(&self, entropy: Entropy, launcher: Launcher) -> Backend {
        let clock = clock();
        let engine = Engine {
            clock: Arc::clone(&clock),
            launcher,
            apps_root: self.path("apps"),
            path: STEP_PATH.to_owned(),
            machine: MACHINE.to_owned(),
        };
        Backend::new(
            self.path("spaces"),
            self.path("data"),
            clock,
            entropy,
            engine,
        )
    }

    fn run_dir(&self, run_id: &RunId) -> PathBuf {
        self.data().join(format!("runs/demo/hello/{run_id}"))
    }

    fn run_state(&self, run_id: &RunId) -> RunState {
        RunState::from_json(&std::fs::read(self.run_dir(run_id).join("run.json")).unwrap()).unwrap()
    }

    fn step_state(&self, run_id: &RunId) -> StepState {
        let file = self.run_dir(run_id).join("steps/hello/state.json");
        StepState::from_json(&std::fs::read(file).unwrap()).unwrap()
    }
}

fn request(space: &str, workflow: &str) -> RunStartRequest {
    RunStartRequest {
        space: SpaceName::new(space).unwrap(),
        workflow: WorkflowName::new(workflow).unwrap(),
        params: BTreeMap::new(),
    }
}

async fn start(backend: &Backend, space: &str, workflow: &str) -> Result<RunResponse, ApiError> {
    backend.handle(&this_user(), request(space, workflow)).await
}

/// Lets the task of the run that was started last finish.
async fn finish(backend: &Backend) {
    let task = backend.last_run.take().expect("a run was started");
    task.await.unwrap();
}

fn key() -> StepKey {
    StepKey::Step(StepId::new("hello").unwrap())
}

/// The documents of "The run at its creation" of the specification.
fn at_creation(run_id: &RunId, bytes: &[u8]) -> (RunContext, StepState, RunState) {
    let context = RunContext {
        format: RunContext::FORMAT,
        run_id: run_id.clone(),
        space: SpaceName::new("demo").unwrap(),
        workflow: WorkflowName::new("hello").unwrap(),
        workflow_version: 1,
        workflow_hash: ContentHash::of(bytes),
        trigger: Trigger::Manual,
        started_by: Actor::User { name: me() },
        started_at: t0(),
        interval: Interval::new(t0(), t0()).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: Default::default(),
        vars: BTreeMap::new(),
    };
    let step = StepState {
        format: StepState::FORMAT,
        run_id: run_id.clone(),
        step: key(),
        status: StepStatus::Waiting,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    };
    let run = RunState {
        format: RunState::FORMAT,
        run_id: run_id.clone(),
        space: SpaceName::new("demo").unwrap(),
        workflow: WorkflowName::new("hello").unwrap(),
        status: RunStatus::Queued,
        started_at: t0(),
        ended_at: None,
        requests: Vec::new(),
    };
    (context, step, run)
}

fn invocation(world: &World, run_id: &RunId) -> Invocation {
    Invocation {
        command: "echo hello > hello.txt".to_owned(),
        workdir: world.path("apps"),
        machine: MACHINE.to_owned(),
        env: BTreeMap::from([
            ("PATH".to_owned(), STEP_PATH.to_owned()),
            ("PERO_RUN_ID".to_owned(), run_id.to_string()),
        ]),
    }
}

/// Case 69 (M1, M3).
#[test]
fn the_top_level_command_has_three_commands_and_refuses_a_wrong_usage() {
    let cli = Cli::try_parse_from(["pero", "wrapper"]).unwrap();
    assert!(matches!(cli.command, Commands::Wrapper(_)));
    let cli = Cli::try_parse_from(["pero", "daemon"]).unwrap();
    assert!(matches!(cli.command, Commands::Daemon));
    match Cli::try_parse_from(["pero", "run", "demo", "hello"])
        .unwrap()
        .command
    {
        Commands::Run(args) => {
            assert_eq!(args.space.as_str(), "demo");
            assert_eq!(args.workflow.as_str(), "hello");
        }
        other => panic!("expected Run, found {other:?}"),
    }

    assert!(Cli::try_parse_from(["pero", "wrapper", "x"]).is_err());
    assert!(Cli::try_parse_from(["pero", "run", "Demo", "hello"]).is_err());
    assert!(Cli::try_parse_from(["pero", "daemon", "x"]).is_err());
    assert!(Cli::try_parse_from(["pero"]).is_err());
}

/// M3 and section 7: a refused space or workflow name is a wrong usage that shows the
/// refused value and the usage of `run`, on standard error, with the exit code 2.
#[test]
fn a_refused_name_is_a_wrong_usage_that_shows_the_value_and_the_usage() {
    for (args, refused) in [
        (["pero", "run", "Demo", "hello"], "Demo"),
        (["pero", "run", "demo", "Hello"], "Hello"),
        (["pero", "run", "demo", "Hello World"], "Hello World"),
    ] {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let error = match crate::parse(&args) {
            Ok(cli) => panic!("expected a wrong usage, found {cli:?}"),
            Err(error) => error,
        };
        assert_eq!(error.exit_code(), 2, "{args:?}");
        // The whole answer goes to standard error, so standard output stays empty.
        assert!(error.use_stderr(), "{args:?}");
        let text = error.render().to_string();
        assert!(text.contains(&format!("'{refused}'")), "{text}");
        assert!(
            text.lines()
                .any(|line| line == "Usage: pero run <SPACE> <WORKFLOW>"),
            "{text}"
        );
    }
}

/// M3: the answers of `clap` that `parse` leaves as they are keep their exit code and
/// their stream.
#[test]
fn the_other_answers_of_the_parser_are_unchanged() {
    for (args, code, stderr) in [
        (vec!["pero"], 2, true),
        (vec!["pero", "frob"], 2, true),
        (vec!["pero", "--frob"], 2, true),
        (vec!["pero", "run", "demo"], 2, true),
        (vec!["pero", "run", "a", "b", "c"], 2, true),
        (vec!["pero", "daemon", "x"], 2, true),
        (vec!["pero", "wrapper", "x"], 2, true),
        (vec!["pero", "--help"], 0, false),
        (vec!["pero", "--version"], 0, false),
    ] {
        let os: Vec<OsString> = args.iter().map(OsString::from).collect();
        let ours = match crate::parse(&os) {
            Ok(cli) => panic!("expected an answer of the parser, found {cli:?}"),
            Err(error) => error,
        };
        let plain = match Cli::try_parse_from(&os) {
            Ok(cli) => panic!("expected an answer of the parser, found {cli:?}"),
            Err(error) => error,
        };
        assert_eq!(ours.exit_code(), code, "{args:?}");
        assert_eq!(ours.use_stderr(), stderr, "{args:?}");
        assert_eq!(ours.render().to_string(), plain.render().to_string());
        if code == 2 {
            assert!(ours.render().to_string().contains("Usage"), "{args:?}");
        }
    }
}

/// The chain of an error: its text and the text of every source.
#[test]
fn the_chain_of_an_error_names_every_source() {
    let source = std::io::Error::other("no such folder");
    let error = daemon::DaemonError::DataRoot {
        path: PathBuf::from("/x/data"),
        source,
    };
    assert_eq!(
        chain(&error),
        "cannot create the data root /x/data: no such folder"
    );
}

fn parts(world: &World, settings: DaemonSettings) -> Start {
    Start {
        settings,
        clock: clock(),
        launcher: world.no_wrapper(),
        machine: MACHINE.to_owned(),
        entropy: entropy(&[7]),
    }
}

/// Case 71 (D2).
#[tokio::test(flavor = "local")]
async fn a_socket_path_that_exists_ends_the_start_before_anything_is_created() {
    let world = World::new();
    let settings = world.settings();
    std::fs::write(&settings.socket, b"keep").unwrap();

    let error = daemon::start(parts(&world, settings.clone()), std::future::pending())
        .await
        .unwrap_err();
    let expected = format!("cannot listen on the socket {}: ", settings.socket);
    assert!(chain(&error).starts_with(&expected), "{}", chain(&error));
    assert!(!world.data().exists());
    assert_eq!(std::fs::read(&settings.socket).unwrap(), b"keep");
}

/// Case 82 (D2).
#[tokio::test(flavor = "local")]
async fn a_data_root_that_cannot_be_created_ends_the_start_and_removes_the_socket_file() {
    let world = World::new();
    let file = world.root.join("f");
    std::fs::write(&file, b"keep").unwrap();
    let mut settings = world.settings();
    settings.data_root = world.path("f/data");

    let error = daemon::start(parts(&world, settings.clone()), std::future::pending())
        .await
        .unwrap_err();
    let expected = format!("cannot create the data root {}: ", settings.data_root);
    assert!(chain(&error).starts_with(&expected), "{}", chain(&error));
    assert!(!Path::new(&settings.socket).exists());
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
}

/// Design review 2, finding 16 (D2, D5): a stop that is asked for before the first
/// connection is accepted ends the start cleanly.
#[tokio::test(flavor = "local")]
async fn a_shutdown_that_is_complete_already_ends_the_start_cleanly() {
    let world = World::new();
    let settings = world.settings();

    daemon::start(parts(&world, settings.clone()), std::future::ready(()))
        .await
        .unwrap();
    assert!(world.data().is_dir());
    assert!(tree(&world.data()).is_empty());
    assert!(!Path::new(&settings.socket).exists());
}

/// A body that is a valid request of the command with this name.
fn valid_request(name: &str) -> String {
    let run_id = RunId::new(t0(), 7);
    let workflow = r#""space":"demo","workflow":"hello""#;
    match name {
        "run_start" | "workflow_show" | "workflow_delete" | "workflow_pause"
        | "workflow_resume" => format!("{{{workflow}}}"),
        "run_rerun" => format!(r#"{{{workflow},"run_id":"{run_id}","from_step":"hello"}}"#),
        "run_resume" | "run_cancel" | "run_show" => {
            format!(r#"{{{workflow},"run_id":"{run_id}"}}"#)
        }
        "run_log" => format!(r#"{{{workflow},"run_id":"{run_id}","step":"hello"}}"#),
        "run_list" | "workflow_list" | "workflow_schema" | "daemon_status" | "daemon_reload" => {
            "{}".to_owned()
        }
        "workflow_check" | "workflow_apply" => r#"{"space":"demo","yaml":"x"}"#.to_owned(),
        "secret_names" | "space_vars" => r#"{"space":"demo"}"#.to_owned(),
        other => panic!("the test has no request for the command {other}"),
    }
}

/// Case 74 of 150-api-server (K2), which replaces case 72 of 020 (E1): the seventeen
/// commands that the skeleton does not serve are unavailable, after their request is read.
#[tokio::test(flavor = "local")]
async fn the_commands_that_the_skeleton_does_not_serve_are_unavailable_after_their_request_is_read()
{
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let commands = ApiCommands::new(world.backend(entropy(&[7]), world.no_wrapper()));
    let mut seen = 0;
    for info in COMMANDS
        .iter()
        .filter(|info| !matches!(info.name, "run_start" | "workflow_schema"))
    {
        let body = valid_request(info.name);
        let (status, answer) = commands.dispatch(info, &this_user(), body.as_bytes()).await;
        assert_eq!(status, 503, "{}", info.name);
        let error = serde_json::from_slice::<ErrorBody>(&answer).unwrap().error;
        assert_eq!(error.code, ErrorCode::Unavailable);
        assert_eq!(
            error.message,
            format!("the skeleton does not serve the command {}", info.name)
        );
        seen += 1;
    }
    assert_eq!(seen, 17);
    assert_eq!(seen, COMMANDS.len() - 2);

    // A body that is no request of its command is `bad_request` for every command, the two
    // that the skeleton serves included.
    for info in COMMANDS {
        let (status, answer) = commands.dispatch(info, &this_user(), b"[]").await;
        assert_eq!(status, 400, "{}", info.name);
        let error = serde_json::from_slice::<ErrorBody>(&answer).unwrap().error;
        assert_eq!(error.code, ErrorCode::BadRequest);
        assert_eq!(
            error.message,
            format!(
                "the request of {} is not valid: expected a JSON object",
                info.name
            )
        );
    }
    assert!(!world.data().exists());
}

/// Case 75 of 150-api-server (K2): `workflow_schema` is served for a caller that has a
/// user, and a caller without one is unauthenticated as for `run_start`.
#[tokio::test(flavor = "local")]
async fn workflow_schema_is_served_for_a_caller_that_has_a_user() {
    let world = World::new();
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    let uid = [2_147_483_646u32, 2_147_483_645, 2_147_483_644]
        .into_iter()
        .find(|uid| matches!(pero_platform::user_by_uid(*uid), Ok(None)))
        .expect("one of the three user ids has no user");
    let error = backend
        .handle(&Caller::Local { uid }, WorkflowSchemaRequest {})
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Unauthenticated);
    assert_eq!(error.message, format!("no user has the user id {uid}"));

    let response = backend
        .handle(&this_user(), WorkflowSchemaRequest {})
        .await
        .unwrap();
    assert_eq!(response, workflow_schema_response());
    assert!(!world.data().exists());
}

/// Case 73 (E2, E8).
#[tokio::test(flavor = "local")]
async fn a_caller_without_a_user_is_unauthenticated() {
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    let uid = [2_147_483_646u32, 2_147_483_645, 2_147_483_644]
        .into_iter()
        .find(|uid| matches!(pero_platform::user_by_uid(*uid), Ok(None)))
        .expect("one of the three user ids has no user");
    let error = backend
        .handle(&Caller::Local { uid }, request("demo", "hello"))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::Unauthenticated);
    assert_eq!(error.message, format!("no user has the user id {uid}"));
    assert!(!world.data().exists());
}

/// Case 74 (E3, E4, E8).
#[tokio::test(flavor = "local")]
async fn a_space_or_a_workflow_that_is_not_there_is_not_found() {
    let world = World::new();
    world.write_workflow(
        "demo",
        "hello",
        HELLO.replace("name: hello", "name: other").as_bytes(),
    );
    world.write_workflow("demo", "raw", &[0xff, 0xfe]);
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    let error = start(&backend, "nope", "hello").await.unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(error.message, "no space nope is visible to the caller");

    for workflow in ["missing", "hello", "raw"] {
        let error = start(&backend, "demo", workflow).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
        assert_eq!(
            error.message,
            format!("the workflow {workflow} has no accepted version in the space demo")
        );
    }
    assert!(!world.data().exists());
}

/// Case 75 (E5, E8).
#[tokio::test(flavor = "local")]
async fn a_workflow_that_the_stub_cannot_run_is_unavailable() {
    let world = World::new();
    let refused = [
        (
            "two",
            format!("{HELLO}  - id: second\n    run: echo\n    timeout: 1m\n"),
        ),
        ("workdir", format!("{HELLO}    workdir: x\n")),
        (
            "params",
            format!("{HELLO}params: {{region: {{type: string, default: eu}}}}\n"),
        ),
        ("notimeout", HELLO.replace("    timeout: 1m\n", "")),
    ];
    for (name, text) in &refused {
        let text = text.replace("name: hello", &format!("name: {name}"));
        // Each of them reads as a workflow: it is the stub that refuses it.
        pero_workflow::parse(&text).unwrap();
        world.write_workflow("demo", name, text.as_bytes());
    }
    world.write_workflow(
        "demo",
        "hello",
        format!("{HELLO}description: d\n").as_bytes(),
    );
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    for (name, _) in &refused {
        let error = start(&backend, "demo", name).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::Unavailable);
        assert_eq!(
            error.message,
            format!(
                "the skeleton cannot run the workflow {name}: it runs one step with id, run and timeout, and nothing else"
            )
        );
    }
    assert!(!world.data().exists());

    let response = start(&backend, "demo", "hello").await.unwrap();
    assert_eq!(response.run.status, RunStatus::Queued);
    finish(&backend).await;
}

/// Case 76 (E6, E8).
#[tokio::test(flavor = "local")]
async fn a_parameter_that_the_workflow_does_not_have_is_invalid() {
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    let body = br#"{"space":"demo","workflow":"hello","params":{"zone":"a","region":"eu"}}"#;
    let request: RunStartRequest = serde_json::from_slice(body).unwrap();
    assert_eq!(request.params.len(), 2);
    let error = backend.handle(&this_user(), request).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Invalid);
    assert_eq!(error.message, "the workflow hello has no parameter region");
    assert!(!world.data().exists());
}

/// Case 77 (E7, R3).
#[tokio::test(flavor = "local")]
async fn a_run_is_recorded_before_the_answer_and_before_its_task_runs() {
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7]), world.no_wrapper());

    // No await lies between the answer and the look at the data root, so the task of the
    // run has not been polled.
    let response = start(&backend, "demo", "hello").await.unwrap();

    let run_id = RunId::new(t0(), 7);
    let (context, step, run) = at_creation(&run_id, HELLO.as_bytes());
    assert_eq!(response.run, RunSummary::new(&run, &context));
    assert_eq!(response.run.status, RunStatus::Queued);
    assert_eq!(response.run.run_id, run_id);

    let dir = format!("runs/demo/hello/{run_id}");
    let expected = BTreeMap::from([
        ("runs".to_owned(), None),
        ("runs/demo".to_owned(), None),
        ("runs/demo/hello".to_owned(), None),
        (dir.clone(), None),
        (format!("{dir}/steps"), None),
        (format!("{dir}/steps/hello"), None),
        (
            format!("{dir}/workflow.yaml"),
            Some(HELLO.as_bytes().to_vec()),
        ),
        (
            format!("{dir}/context.json"),
            Some(context.to_json().unwrap()),
        ),
        (format!("{dir}/run.json"), Some(run.to_json().unwrap())),
        (
            format!("{dir}/steps/hello/state.json"),
            Some(step.to_json().unwrap()),
        ),
    ]);
    assert_eq!(tree(&world.data()), expected);

    finish(&backend).await;
}

/// Case 78 (E7, E9).
#[tokio::test(flavor = "local")]
async fn a_run_id_that_is_taken_is_drawn_again_and_at_most_16_times() {
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7, 7, 9]), world.no_wrapper());
    let first = start(&backend, "demo", "hello").await.unwrap();
    finish(&backend).await;
    let second = start(&backend, "demo", "hello").await.unwrap();
    finish(&backend).await;
    assert_eq!(first.run.run_id, RunId::new(t0(), 7));
    assert_eq!(second.run.run_id, RunId::new(t0(), 9));

    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let draws = Rc::new(RefCell::new(0));
    let counted = Rc::clone(&draws);
    let always_seven: Entropy = Box::new(move || {
        *counted.borrow_mut() += 1;
        Ok(7)
    });
    let backend = world.backend(always_seven, world.no_wrapper());
    start(&backend, "demo", "hello").await.unwrap();
    finish(&backend).await;
    let before = tree(&world.data());
    let error = start(&backend, "demo", "hello").await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert!(error.message.contains("hello"), "{}", error.message);
    assert_eq!(*draws.borrow(), 1 + 16);
    assert_eq!(tree(&world.data()), before);
}

/// Case 79 (R1, R2).
#[tokio::test(flavor = "local")]
async fn a_wrapper_that_cannot_be_started_fails_the_step_and_the_run() {
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7]), world.no_wrapper());
    let run_id = start(&backend, "demo", "hello").await.unwrap().run.run_id;
    finish(&backend).await;

    let run = world.run_state(&run_id);
    assert_eq!(run.status, RunStatus::Failed);
    assert_eq!(run.ended_at, Some(t0()));

    let step = world.step_state(&run_id);
    assert_eq!(step.status, StepStatus::Failed);
    assert_eq!(step.invocation, Some(invocation(&world, &run_id)));
    assert_eq!(step.attempts.len(), 1);
    let attempt = &step.attempts[0];
    let detail = attempt.detail.clone().expect("the attempt says why");
    assert!(detail.starts_with("cannot start the wrapper "), "{detail}");
    assert_eq!(
        *attempt,
        Attempt {
            number: 1,
            started_at: t0(),
            ended_at: Some(t0()),
            exit_code: None,
            signal: None,
            reason: Some(FailureReason::StartFailed),
            detail: Some(detail),
            process: None,
        }
    );
    assert!(!world.root.join("apps/hello.txt").exists());
}

/// Case 80 (R1, R2, W3).
#[tokio::test(flavor = "local")]
async fn a_wrapper_that_leaves_no_result_loses_the_step_and_the_run_needs_attention() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/silent-wrapper.sh");
    let world = World::new();
    world.write_workflow("demo", "hello", HELLO.as_bytes());
    let backend = world.backend(entropy(&[7]), Launcher::new(script, None));
    let run_id = start(&backend, "demo", "hello").await.unwrap().run.run_id;
    finish(&backend).await;

    let run = world.run_state(&run_id);
    assert_eq!(run.status, RunStatus::NeedsAttention);
    assert_eq!(run.ended_at, None);

    let step = world.step_state(&run_id);
    assert_eq!(step.status, StepStatus::Lost);
    assert_eq!(step.invocation, Some(invocation(&world, &run_id)));
    assert_eq!(step.attempts.len(), 1);
    let attempt = &step.attempts[0];
    let process = attempt
        .process
        .clone()
        .expect("the wrapper process is recorded");
    assert!(process.pid > 0);
    assert!(!process.start.is_empty());
    let detail = attempt.detail.clone().expect("the attempt says why");
    assert!(!detail.is_empty());
    assert!(!detail.contains('\n'), "{detail:?}");
    assert_eq!(
        *attempt,
        Attempt {
            number: 1,
            started_at: t0(),
            ended_at: Some(t0()),
            exit_code: None,
            signal: None,
            reason: Some(FailureReason::Lost),
            detail: Some(detail),
            process: Some(process),
        }
    );
    // The wrapper wrote no result, and the daemon never writes one.
    assert!(
        !world
            .run_dir(&run_id)
            .join("steps/hello/result.json")
            .exists()
    );
}
