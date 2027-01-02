//! Unit tests of the stubs and of the start of the daemon: cases 69, 71, 73 to 80 and 82 of
//! 020-skeleton, and cases 74 and 75 of 150-api-server, of which 74 replaces case 72 of 020. Cases 68, 70 and 81 are next to their code, in `logger`, `settings` and
//! `engine`. Cases 38 to 49 and 74 of 233-ops-wire-prune follow, and the cases 31 to 37 of
//! 166-cli-wire follow them. The cases 28 to 32 of 175-mcp-wire are at the end of the file;
//! its case 33 is the line `mcp` in the list of case 37 of 166-cli-wire.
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
        source_root: None,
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
fn the_top_level_command_has_its_commands_and_refuses_a_wrong_usage() {
    let cli = Cli::try_parse_from(["pero", "prune"]).unwrap();
    assert!(matches!(cli.command, Commands::Prune(_)));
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
                .any(|line| line == "Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>"),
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
        (vec!["pero", "prune", "extra"], 2, true),
        (vec!["pero", "prune", "--frob"], 2, true),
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
            log_stop: None,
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
            log_stop: None,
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

// The unit cases of 233-ops-wire-prune. None of them calls the cleanup, starts a process or
// reads a variable of its process: the variables are pairs that the test builds, and every
// path is below a temporary folder of the test or is a text at which nothing is looked.

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn pairs(vars: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    vars.iter()
        .map(|(name, value)| (OsString::from(name), OsString::from(value)))
        .collect()
}

/// A value that is not valid UTF-8.
fn bytes(value: &[u8]) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(value.to_vec())
}

fn parsed(args: &[&str]) -> Cli {
    match crate::parse(&os(args)) {
        Ok(cli) => cli,
        Err(error) => panic!("expected a command for {args:?}, found {error}"),
    }
}

/// The answer of `parse` to arguments that it does not accept.
fn answer(args: &[&str]) -> clap::Error {
    match crate::parse(&os(args)) {
        Ok(cli) => panic!("expected an answer of the parser for {args:?}, found {cli:?}"),
        Err(error) => error,
    }
}

/// The text of a wrong usage, which has the exit code 2 and goes to standard error.
fn wrong_usage(args: &[&str]) -> String {
    let error = answer(args);
    assert_eq!(error.exit_code(), 2, "{args:?}");
    assert!(error.use_stderr(), "{args:?}");
    let text = error.render().to_string();
    assert!(
        text.lines().any(|line| line.starts_with("Usage: ")),
        "{args:?}: {text}"
    );
    text
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|found| found == line)
}

fn now() -> Timestamp {
    "2027-03-20T03:00:00.000Z".parse().unwrap()
}

fn days(days: u64) -> pero_contracts::Duration {
    pero_contracts::Duration::from_secs(days * 86_400)
}

/// Polls the future once and fails the test when it is not ready.
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match future.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

const TWICE: &str = "error: the argument '--config <FILE>' cannot be used multiple times";
const STEP: &str = "error: the argument '--config <FILE>' cannot be used with '--step': a step takes its settings from its variables";
const NO_HOME: &str = "the setting spaces_root is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set spaces_root in the configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT";
const NO_DATA_ROOT_VAR: &str = "the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune --step runs only as a step of the built-in cleanup workflow";
const USAGE_PRUNE: &str = "Usage: pero prune [OPTIONS]";
const USAGE_RUN: &str = "Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>";
const USAGE_DAEMON: &str = "Usage: pero daemon [OPTIONS]";
const USAGE_PERO: &str = "Usage: pero [OPTIONS] <COMMAND>";

/// Case 38 (WC2).
#[test]
fn prune_and_the_option_config_are_parsed_in_both_places() {
    let step = |cli: &Cli| match cli.command {
        Commands::Prune(args) => args.step,
        ref other => panic!("expected Prune, found {other:?}"),
    };
    let cli = parsed(&["pero", "prune"]);
    assert_eq!(cli.config, None);
    assert!(matches!(
        cli.command,
        Commands::Prune(pero_ops::PruneArgs { step: false })
    ));
    let cli = parsed(&["pero", "prune", "--step"]);
    assert_eq!(cli.config, None);
    assert!(step(&cli));

    for args in [
        ["pero", "--config", "a.toml", "prune"].as_slice(),
        &["pero", "prune", "--config", "a.toml"],
        &["pero", "--config=a.toml", "prune"],
        &["pero", "prune", "--config=a.toml"],
    ] {
        let cli = parsed(args);
        assert_eq!(cli.config, Some(PathBuf::from("a.toml")), "{args:?}");
        assert!(!step(&cli), "{args:?}");
    }

    let cli = parsed(&["pero", "daemon"]);
    assert_eq!(cli.config, None);
    assert!(matches!(cli.command, Commands::Daemon));
    let cli = parsed(&["pero", "run", "demo", "hello"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Run(args) => {
            assert_eq!(args.space.as_str(), "demo");
            assert_eq!(args.workflow.as_str(), "hello");
        }
        other => panic!("expected Run, found {other:?}"),
    }
}

/// Case 39 (WC3, WC9).
#[test]
fn the_wrong_usages_that_the_parser_finds_show_a_usage() {
    for args in [
        ["pero", "prune", "extra"].as_slice(),
        &["pero", "prune", "--frob"],
        &["pero", "prune", "--step=yes"],
        &["pero", "prune", "--step", "--step"],
        &["pero", "--config", "a", "--config", "b", "prune"],
        &["pero", "prune", "--config", "a", "--config", "b"],
        &["pero", "--config", "a"],
    ] {
        wrong_usage(args);
    }
    for args in [
        ["pero", "prune", "--config"].as_slice(),
        &["pero", "prune", "--config", ""],
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, USAGE_PRUNE), "{args:?}: {text}");
    }
    let text = wrong_usage(&["pero", "--config"]);
    assert!(has_line(&text, USAGE_PERO), "{text}");
}

/// Case 40 (WC4, section 5.3).
#[test]
fn the_option_config_is_counted_and_refused_when_it_is_given_twice() {
    for (args, count) in [
        (["pero"].as_slice(), 0),
        (&["pero", "--config", "a", "prune"], 1),
        (&["pero", "--config=a", "prune", "--config=b"], 2),
        (&["pero", "prune", "--config", "--config"], 2),
        (&["pero", "--config", "a", "run", "--", "--config", "b"], 1),
        (&["pero", "--configx", "--conf", "-config", "config"], 0),
        (&["--config"], 0),
    ] {
        assert_eq!(crate::config_count(&os(args)), count, "{args:?}");
    }

    for (args, usage) in [
        (
            ["pero", "--config", "a", "prune", "--config", "b"].as_slice(),
            USAGE_PRUNE,
        ),
        (&["pero", "--config=a", "prune", "--config=b"], USAGE_PRUNE),
        (
            &["pero", "--config", "a", "daemon", "--config", "b"],
            USAGE_DAEMON,
        ),
        (
            &[
                "pero", "--config", "a", "run", "demo", "hello", "--config", "b",
            ],
            USAGE_RUN,
        ),
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, TWICE), "{args:?}: {text}");
        assert!(has_line(&text, usage), "{args:?}: {text}");
    }
}

/// Case 41 (WC5, section 5.3).
#[test]
fn the_option_config_is_refused_with_a_command_that_reads_no_configuration() {
    let prune = |step| Commands::Prune(pero_ops::PruneArgs { step });
    assert!(crate::reads_config(&prune(false)));
    assert!(crate::reads_config(&prune(true)));
    assert!(!crate::reads_config(&Commands::Daemon));
    assert!(!crate::reads_config(
        &parsed(&["pero", "run", "demo", "hello"]).command
    ));
    assert!(!crate::reads_config(&parsed(&["pero", "wrapper"]).command));

    let message = |name: &str| {
        format!(
            "error: the argument '--config <FILE>' cannot be used with the command '{name}': the command reads no configuration file"
        )
    };
    for (args, name, usage) in [
        (
            ["pero", "--config", "a", "daemon"].as_slice(),
            "daemon",
            USAGE_DAEMON,
        ),
        (&["pero", "daemon", "--config", "a"], "daemon", USAGE_DAEMON),
        (
            &["pero", "--config", "a", "run", "demo", "hello"],
            "run",
            USAGE_RUN,
        ),
        (
            &["pero", "run", "demo", "hello", "--config=a"],
            "run",
            USAGE_RUN,
        ),
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, &message(name)), "{args:?}: {text}");
        assert!(has_line(&text, usage), "{args:?}: {text}");
    }
    let text = wrong_usage(&["pero", "--config", "a", "wrapper"]);
    assert!(has_line(&text, &message("wrapper")), "{text}");
    assert!(
        text.lines()
            .any(|line| line.starts_with("Usage: pero wrapper")),
        "{text}"
    );
}

/// Case 42 (WC6, WC7).
#[test]
fn the_option_config_is_refused_with_step_after_the_other_refusals() {
    for args in [
        ["pero", "--config", "a", "prune", "--step"].as_slice(),
        &["pero", "prune", "--step", "--config", "a"],
        &["pero", "prune", "--config=a", "--step"],
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, STEP), "{args:?}: {text}");
        assert!(has_line(&text, USAGE_PRUNE), "{args:?}: {text}");
    }

    let text = wrong_usage(&["pero", "--config", "a", "prune", "--step", "--config", "b"]);
    assert!(has_line(&text, TWICE), "{text}");
    assert!(!has_line(&text, STEP), "{text}");

    let args = ["pero", "--config", "a", "prune", "--step", "extra"];
    let plain = Cli::try_parse_from(args).unwrap_err();
    assert_eq!(wrong_usage(&args), plain.render().to_string());
}

/// Case 43 (WC1, WC9). The lists of the unchanged answers, with the two of this task, are
/// compared in `the_other_answers_of_the_parser_are_unchanged`.
#[test]
fn a_refused_name_shows_the_usage_of_run_and_the_helps_name_prune() {
    for args in [
        ["pero", "run", "Demo", "hello"].as_slice(),
        &["pero", "--config", "a", "run", "Demo", "hello"],
        &["pero", "--config=a", "run", "Demo", "hello"],
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, USAGE_RUN), "{args:?}: {text}");
        assert!(!has_line(&text, USAGE_PERO), "{args:?}: {text}");
    }

    let help = |args: &[&str]| {
        let error = answer(args);
        assert_eq!(error.exit_code(), 0, "{args:?}");
        assert!(!error.use_stderr(), "{args:?}");
        let text = error.render().to_string();
        assert!(!text.contains("wrapper"), "{args:?}: {text}");
        text
    };
    let text = help(&["pero", "--help"]);
    for part in [
        "daemon",
        "run",
        "prune",
        "Removes what the retention rules no longer keep",
        "--config <FILE>",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    for args in [
        ["pero", "prune", "--help"].as_slice(),
        &["pero", "help", "prune"],
    ] {
        let text = help(args);
        for part in [USAGE_PRUNE, "--step", "--config <FILE>"] {
            assert!(text.contains(part), "{args:?}: {part}: {text}");
        }
    }
}

/// A temporary folder of a test of `prune::settings`, with its path resolved once.
struct Folder {
    _temp: tempfile::TempDir,
    root: PathBuf,
}

impl Folder {
    fn new() -> Folder {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        Folder { _temp: temp, root }
    }

    fn path(&self, name: &str) -> String {
        self.root.join(name).to_str().unwrap().to_owned()
    }

    /// Writes a configuration file with the three roots and these lines.
    fn config(&self, name: &str, data: &str, lines: &str) -> PathBuf {
        let text = format!(
            "spaces_root = \"{}\"\napps_root = \"{}\"\ndata_root = \"{}\"\n{lines}",
            self.path("spaces"),
            self.path("apps"),
            self.path(data),
        );
        let file = self.root.join(name);
        std::fs::write(&file, text).unwrap();
        file
    }

    /// `a.toml` of case 44.
    fn a(&self) -> PathBuf {
        self.config(
            "a.toml",
            "data",
            "keep_logs = \"30d\"\nkeep_runs = \"90d\"\nmax_size_mb = 100\n",
        )
    }

    /// The settings that `a.toml` gives.
    fn settings_of_a(&self) -> pero_ops::PruneSettings {
        pero_ops::PruneSettings {
            data_root: self.path("data"),
            keep_logs: Some(days(30)),
            keep_runs: Some(days(90)),
            max_size_bytes: Some(104_857_600),
        }
    }
}

/// Case 44 (WS1, WS2, WS5).
#[test]
fn without_step_the_settings_are_those_of_the_configuration() {
    let folder = Folder::new();
    let a = folder.a();
    let b = folder.config("b.toml", "other", "keep_runs = \"1d\"\n");
    let b_text = b.to_str().unwrap().to_owned();
    let other = folder.path("other");
    let before = tree(&folder.root);
    let from_a = folder.settings_of_a();
    let settings =
        |config: Option<&Path>, vars: &[(OsString, OsString)]| match crate::prune::settings(
            false, config, vars,
        ) {
            Ok(settings) => settings,
            Err(error) => panic!("expected settings, found {}", chain(&error)),
        };

    // (a) The file of the option.
    assert_eq!(settings(Some(&a), &[]), from_a);
    // (b) The file that `PERO_CONFIG` names.
    assert_eq!(
        settings(None, &pairs(&[("PERO_CONFIG", &b_text)])),
        pero_ops::PruneSettings {
            data_root: other.clone(),
            keep_logs: None,
            keep_runs: Some(days(1)),
            max_size_bytes: None,
        }
    );
    // (c) The option wins.
    assert_eq!(
        settings(Some(&a), &pairs(&[("PERO_CONFIG", &b_text)])),
        from_a
    );
    // (d) A variable of the daemon overrides the file.
    assert_eq!(
        settings(
            Some(&a),
            &pairs(&[
                ("PERO_DAEMON_KEEP_RUNS", "95d"),
                ("PERO_DAEMON_DATA_ROOT", &other),
            ])
        ),
        pero_ops::PruneSettings {
            data_root: other.clone(),
            keep_runs: Some(days(95)),
            ..from_a.clone()
        }
    );
    // (e) The variables of a step change nothing, and neither does a value that is not
    // UTF-8 in a variable that nothing reads.
    let mut vars = pairs(&[
        ("PERO_VAR_PRUNE_DATA_ROOT", &other),
        ("PERO_VAR_PRUNE_KEEP_RUNS", "1s"),
        ("PERO_VAR_PRUNE_FROB", "1"),
    ]);
    vars.push((OsString::from("PERO_JUNK"), bytes(&[0x61, 0xff])));
    assert_eq!(settings(Some(&a), &vars), from_a);
    // (f) Of a name that stands twice, the last pair counts.
    assert_eq!(
        settings(
            Some(&a),
            &pairs(&[
                ("PERO_DAEMON_DATA_ROOT", &folder.path("first")),
                ("PERO_DAEMON_DATA_ROOT", &other),
            ])
        ),
        pero_ops::PruneSettings {
            data_root: other,
            ..from_a
        }
    );
    assert_eq!(tree(&folder.root), before);
}

/// Case 45 (WS1, WS4, WT5).
#[test]
fn without_step_a_root_that_is_not_set_is_the_default_below_home_and_a_refusal_is_the_error() {
    let folder = Folder::new();
    let home = folder.path("home");
    let missing = folder.root.join("missing.toml");
    let refused = |config: Option<&Path>, vars: &[(&str, &str)]| match crate::prune::settings(
        false,
        config,
        &pairs(vars),
    ) {
        Ok(settings) => panic!("expected a refusal, found {settings:?}"),
        Err(error) => {
            assert!(matches!(error, crate::CommandError::Config(_)), "{error:?}");
            chain(&error)
        }
    };

    // (a)
    let settings = crate::prune::settings(false, None, &pairs(&[("HOME", &home)])).unwrap();
    assert_eq!(
        settings,
        pero_ops::PruneSettings {
            data_root: format!("{home}/.pero/data"),
            keep_logs: None,
            keep_runs: None,
            max_size_bytes: None,
        }
    );
    // (b) and (c)
    assert_eq!(refused(None, &[]), NO_HOME);
    assert_eq!(refused(None, &[("HOME", "")]), NO_HOME);
    // (d)
    let text = refused(Some(&missing), &[("HOME", &home)]);
    let expected = format!(
        "cannot read the configuration file {}: ",
        folder.path("missing.toml")
    );
    assert!(text.starts_with(&expected), "{text}");
    // (e)
    assert_eq!(
        refused(None, &[("HOME", &home), ("PERO_DAEMON_FROB", "1")]),
        "the environment variable PERO_DAEMON_FROB names no setting"
    );
    assert!(tree(&folder.root).is_empty());
}

/// Case 46 (WS3, WS4, WR2).
#[test]
fn with_step_the_settings_are_those_of_the_step_variables_and_nothing_else() {
    let folder = Folder::new();
    let a = folder.a();
    let data = folder.path("data");
    let missing = folder.root.join("missing.toml");
    let before = tree(&folder.root);
    let refused =
        |config: Option<&Path>, vars: &[(OsString, OsString)]| match crate::prune::settings(
            true, config, vars,
        ) {
            Ok(settings) => panic!("expected a refusal, found {settings:?}"),
            Err(error) => {
                assert!(
                    matches!(error, crate::CommandError::StepVars(_)),
                    "{error:?}"
                );
                chain(&error)
            }
        };

    // (a)
    let settings = crate::prune::settings(
        true,
        None,
        &pairs(&[
            ("PERO_VAR_PRUNE_DATA_ROOT", &data),
            ("PERO_VAR_PRUNE_KEEP_LOGS", "30d"),
            ("PERO_VAR_PRUNE_KEEP_RUNS", "90d"),
            ("PERO_VAR_PRUNE_MAX_SIZE_MB", "100"),
        ]),
    )
    .unwrap();
    assert_eq!(settings, folder.settings_of_a());
    // (b) Nothing of the configuration is looked at: not the file of the option, not
    // `PERO_CONFIG`, not a variable of the daemon, not `HOME`.
    let missing_text = folder.path("missing.toml");
    let settings = crate::prune::settings(
        true,
        Some(&missing),
        &pairs(&[
            ("PERO_VAR_PRUNE_DATA_ROOT", &data),
            ("PERO_CONFIG", &missing_text),
            ("PERO_DAEMON_FROB", "1"),
            ("PERO_DAEMON_DATA_ROOT", &folder.path("other")),
            ("HOME", ""),
        ]),
    )
    .unwrap();
    assert_eq!(
        settings,
        pero_ops::PruneSettings {
            data_root: data.clone(),
            keep_logs: None,
            keep_runs: None,
            max_size_bytes: None,
        }
    );
    // (c) No fallback to the configuration.
    assert_eq!(
        refused(Some(&a), &pairs(&[("HOME", &folder.path("home"))])),
        NO_DATA_ROOT_VAR
    );
    // (d)
    let mut vars = pairs(&[("PERO_VAR_PRUNE_DATA_ROOT", &data)]);
    vars.push((OsString::from("PERO_VAR_PRUNE_KEEP_LOGS"), bytes(&[0xff])));
    assert_eq!(
        refused(None, &vars),
        "the value of the step variable PERO_VAR_PRUNE_KEEP_LOGS is not valid UTF-8"
    );
    assert_eq!(tree(&folder.root), before);
}

/// Case 47 (WX1).
#[test]
fn the_home_folder_is_the_last_pair_named_home_when_it_is_utf8_and_not_empty() {
    let home = |vars: &[(OsString, OsString)]| crate::prune::home(vars);
    assert_eq!(home(&[]), None);
    assert_eq!(home(&pairs(&[("HOME", "")])), None);
    assert_eq!(home(&pairs(&[("HOME", "/h")])), Some("/h".to_owned()));
    assert_eq!(
        home(&pairs(&[("HOME", "relative")])),
        Some("relative".to_owned())
    );
    assert_eq!(
        home(&[(OsString::from("HOME"), bytes(&[0x2f, 0xff]))]),
        None
    );
    assert_eq!(
        home(&pairs(&[("HOME", "/a"), ("HOME", "/b")])),
        Some("/b".to_owned())
    );
    assert_eq!(home(&pairs(&[("HOME", "/a"), ("HOME", "")])), None);
    assert_eq!(home(&pairs(&[("home", "/a"), ("HOMER", "/b")])), None);
}

/// Case 48 (WX2).
#[test]
fn the_context_holds_the_time_the_system_the_user_and_the_home_folder() {
    let with_home = crate::prune::context(now(), Some("/h".to_owned()));
    let expected = pero_ops::PruneContext {
        now: now(),
        platform: pero_platform::Platform::current(),
        user: pero_platform::current_uid(),
        home: Some("/h".to_owned()),
        daemon_log: pero_ops::DaemonLogLimits::default(),
    };
    assert_eq!(with_home, expected);
    assert_eq!(with_home.daemon_log.max_bytes, 16_777_216);
    assert_eq!(with_home.daemon_log.keep_bytes, 4_194_304);
    assert_eq!(
        crate::prune::context(now(), None),
        pero_ops::PruneContext {
            home: None,
            ..expected
        }
    );
}

/// Case 49 (section 5.6, WO2, WO3).
#[test]
fn the_errors_of_the_libraries_keep_their_texts() {
    let error = crate::CommandError::from(pero_ops::StepVarsError::Missing {
        variable: "PERO_VAR_PRUNE_DATA_ROOT",
    });
    assert_eq!(chain(&error), NO_DATA_ROOT_VAR);

    let error = crate::CommandError::from(pero_ops::CleanupError::from(
        pero_ops::RootError::NotOwner {
            path: "/d".to_owned(),
            owner: 501,
            user: 502,
        },
    ));
    assert_eq!(
        chain(&error),
        "the data root /d belongs to the user 501, and the cleanup runs as the user 502: run it as the user of the daemon"
    );

    let config = pero_config::Config::load(None, &pero_config::Environment::default()).unwrap_err();
    assert_eq!(chain(&crate::CommandError::from(config)), NO_HOME);
}

/// Case 74 (WR5, section 5.6). Both calls carry `step: true` and nothing else: a build that
/// had lost its gate would stop at the step variable that is not set, with another text,
/// and would clean nothing.
#[test]
fn in_a_test_build_the_command_prune_refuses_and_reads_nothing() {
    let args = pero_ops::PruneArgs { step: true };
    let text = "pero prune does not run in a test build of the binary";

    let error = ready(crate::prune::run(args, None, now())).unwrap_err();
    assert!(matches!(error, crate::CommandError::TestBuild), "{error:?}");
    assert_eq!(chain(&error), text);

    let clock: SharedClock = Arc::new(ManualClock::new(now()));
    let error = ready(crate::command(Commands::Prune(args), None, clock)).unwrap_err();
    assert!(matches!(error, crate::CommandError::TestBuild), "{error:?}");
    assert_eq!(chain(&error), text);
}

// The unit cases 31 to 37 of 166-cli-wire. None of them reads a variable of its process,
// starts a process or opens a socket, and none calls `command` with a client command: what
// a client command does is seen by the acceptance target `cli_wire`.

const USAGE_STATUS: &str = "Usage: pero status [OPTIONS]";
const USAGE_RELOAD: &str = "Usage: pero reload [OPTIONS] [SPACE]";
const USAGE_SECRETS: &str = "Usage: pero secrets [OPTIONS] <SPACE>";
const USAGE_VARS: &str = "Usage: pero vars [OPTIONS] <SPACE>";

/// The lines of the help of section 5.3 of the specification of 166-cli-wire, by command.
const HELP_LINES: [(&str, &str); 5] = [
    (
        "status",
        "Shows the daemon: its version, its load and the spaces that you see",
    ),
    (
        "reload",
        "Makes the daemon read the workflow files of folder-managed spaces now",
    ),
    (
        "secrets",
        "Lists the names of the secrets that a step of a space may name",
    ),
    ("vars", "Lists the variables of a space"),
    (
        "run",
        "Starts a run of a workflow and prints its run id, or with --json the answer of the daemon",
    ),
];

/// The full usage of one of the four client commands of 166-cli-wire.
fn usage_of(name: &str) -> &'static str {
    match name {
        "status" => USAGE_STATUS,
        "reload" => USAGE_RELOAD,
        "secrets" => USAGE_SECRETS,
        "vars" => USAGE_VARS,
        other => panic!("the test has no usage for the command {other}"),
    }
}

/// The names of the commands of the binary in the order of the help, the hidden ones
/// included. One name to a line, in one text literal that the formatter does not repack: a
/// task that wires a command adds its name on a line of its own, at the place that AD3 of
/// the specification of 166-cli-wire gives it.
const COMMAND_NAMES: &str = "\
daemon
status
reload
secrets
vars
run
prune
mcp
wrapper
";

/// The text of a help, which has the exit code 0 and goes to standard output.
fn help_text(args: &[&str]) -> String {
    let error = answer(args);
    assert_eq!(error.exit_code(), 0, "{args:?}");
    assert!(!error.use_stderr(), "{args:?}");
    let text = error.render().to_string();
    assert!(!text.contains("wrapper"), "{args:?}: {text}");
    text
}

/// Case 31 of 166-cli-wire (CM1, CM2).
#[test]
fn the_four_client_commands_parse_into_their_variants() {
    let cli = parsed(&["pero", "status"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Status(args) => assert!(!args.output.json),
        other => panic!("expected Status, found {other:?}"),
    }
    let cli = parsed(&["pero", "status", "--json"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Status(args) => assert!(args.output.json),
        other => panic!("expected Status, found {other:?}"),
    }

    let cli = parsed(&["pero", "reload"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Reload(args) => {
            assert_eq!(args.space, None);
            assert!(!args.output.json);
        }
        other => panic!("expected Reload, found {other:?}"),
    }
    let cli = parsed(&["pero", "reload", "team", "--json"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Reload(args) => {
            assert_eq!(args.space, Some(SpaceName::new("team").unwrap()));
            assert!(args.output.json);
        }
        other => panic!("expected Reload, found {other:?}"),
    }

    let cli = parsed(&["pero", "secrets", "team"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Secrets(args) => {
            assert_eq!(args.space.as_str(), "team");
            assert!(!args.output.json);
        }
        other => panic!("expected Secrets, found {other:?}"),
    }
    let cli = parsed(&["pero", "secrets", "--json", "team"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Secrets(args) => {
            assert_eq!(args.space.as_str(), "team");
            assert!(args.output.json);
        }
        other => panic!("expected Secrets, found {other:?}"),
    }

    let cli = parsed(&["pero", "vars", "team"]);
    assert_eq!(cli.config, None);
    match cli.command {
        Commands::Vars(args) => {
            assert_eq!(args.space.as_str(), "team");
            assert!(!args.output.json);
        }
        other => panic!("expected Vars, found {other:?}"),
    }
}

/// Case 32 of 166-cli-wire (WU1, WU3, WU4).
#[test]
fn a_wrong_usage_of_the_four_shows_the_usage_of_its_command() {
    for args in [
        ["pero", "status", "extra"].as_slice(),
        &["pero", "status", "--json=yes"],
        &["pero", "status", "--json", "--json"],
        &["pero", "status", "--frob"],
        &["pero", "reload", "team", "archive"],
        &["pero", "reload", "Team"],
        &["pero", "secrets"],
        &["pero", "secrets", "Team"],
        &["pero", "secrets", "team", "archive"],
        &["pero", "vars"],
        &["pero", "vars", ""],
        &["pero", "vars", "--json"],
        &["pero", "vars", "team", "--frob"],
    ] {
        let text = wrong_usage(args);
        let usage = format!("Usage: pero {}", args[1]);
        assert!(
            text.lines().any(|line| line.starts_with(&usage)),
            "{args:?}: {text}"
        );
        assert!(
            text.lines().next().unwrap().starts_with("error: "),
            "{args:?}: {text}"
        );
    }

    // A value that the parser of a space refuses gets the full usage of its command.
    for (args, refused, usage) in [
        (
            ["pero", "reload", "Team"].as_slice(),
            "'Team'",
            USAGE_RELOAD,
        ),
        (&["pero", "secrets", "Team"], "'Team'", USAGE_SECRETS),
        (&["pero", "vars", ""], "''", USAGE_VARS),
    ] {
        let text = wrong_usage(args);
        assert!(text.contains(refused), "{args:?}: {text}");
        assert!(has_line(&text, usage), "{args:?}: {text}");
    }

    // An answer that has a usage of its own, and a help, is the text of `clap`, unchanged.
    for (args, code, stderr) in [
        (["pero", "status", "extra"].as_slice(), 2, true),
        (&["pero", "reload", "team", "archive"], 2, true),
        (&["pero", "secrets"], 2, true),
        (&["pero", "vars", "team", "--frob"], 2, true),
        (&["pero", "status", "--help"], 0, false),
        (&["pero", "help", "vars"], 0, false),
    ] {
        let ours = answer(args);
        let plain = match Cli::try_parse_from(args) {
            Ok(cli) => panic!("expected an answer of the parser for {args:?}, found {cli:?}"),
            Err(error) => error,
        };
        assert_eq!(ours.exit_code(), code, "{args:?}");
        assert_eq!(ours.use_stderr(), stderr, "{args:?}");
        assert_eq!(ours.render().to_string(), plain.render().to_string());
    }
}

/// Case 33 of 166-cli-wire (CF1, CF2). Task 300 gives the client commands the configuration
/// and changes this case; until then `--config` with one of the four is a wrong usage, and
/// this is the only test that holds it.
#[test]
fn the_four_read_no_configuration_and_refuse_the_option_config() {
    for (args, name) in [
        (["pero", "status"].as_slice(), "status"),
        (&["pero", "reload"], "reload"),
        (&["pero", "secrets", "team"], "secrets"),
        (&["pero", "vars", "team"], "vars"),
    ] {
        let command = parsed(args).command;
        let is_the_command = match name {
            "status" => matches!(command, Commands::Status(_)),
            "reload" => matches!(command, Commands::Reload(_)),
            "secrets" => matches!(command, Commands::Secrets(_)),
            "vars" => matches!(command, Commands::Vars(_)),
            other => panic!("the test has no variant for the command {other}"),
        };
        assert!(is_the_command, "{args:?}: {command:?}");
        assert!(!crate::reads_config(&command), "{args:?}");

        let message = format!(
            "error: the argument '--config <FILE>' cannot be used with the command '{name}': the command reads no configuration file"
        );
        // In front of the command, and behind it.
        let mut front = vec!["pero", "--config", "a"];
        front.extend_from_slice(&args[1..]);
        let mut behind = args.to_vec();
        behind.extend_from_slice(&["--config", "a"]);
        for args in [front, behind] {
            let text = wrong_usage(&args);
            assert!(has_line(&text, &message), "{args:?}: {text}");
            assert!(has_line(&text, usage_of(name)), "{args:?}: {text}");
        }
    }
}

/// Case 34 of 166-cli-wire (CF3).
#[test]
fn the_option_config_twice_with_one_of_the_four_is_refused_with_its_usage() {
    for (args, usage) in [
        (
            ["pero", "--config", "a", "status", "--config", "b"].as_slice(),
            USAGE_STATUS,
        ),
        (
            &["pero", "--config", "a", "reload", "team", "--config=b"],
            USAGE_RELOAD,
        ),
        (
            &["pero", "--config=a", "secrets", "team", "--config", "b"],
            USAGE_SECRETS,
        ),
        (
            &["pero", "vars", "--config", "a", "team", "--config", "b"],
            USAGE_VARS,
        ),
    ] {
        let text = wrong_usage(args);
        assert!(has_line(&text, TWICE), "{args:?}: {text}");
        assert!(has_line(&text, usage), "{args:?}: {text}");
    }
}

/// Case 35 of 166-cli-wire (HP1, HP2, HP3, HP4).
#[test]
fn the_helps_name_the_four_and_run_with_their_lines() {
    let text = help_text(&["pero", "--help"]);
    for (name, line) in HELP_LINES {
        let found = text.lines().any(|found| {
            let found = found.trim_start();
            found
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(' ') && rest.trim() == line)
        });
        assert!(found, "{name}: {text}");
    }

    for (name, line) in HELP_LINES {
        if name == "run" {
            continue;
        }
        for args in [["pero", name, "--help"].as_slice(), &["pero", "help", name]] {
            let text = help_text(args);
            assert_eq!(text.lines().next(), Some(line), "{args:?}: {text}");
            assert!(has_line(&text, usage_of(name)), "{args:?}: {text}");
            assert!(
                text.lines().any(|found| found.contains("--json")
                    && found.contains(
                        "Print the answer of the daemon as one line of JSON, for a script"
                    )),
                "{args:?}: {text}"
            );
        }
    }

    let text = help_text(&["pero", "run", "--help"]);
    let (_, line) = HELP_LINES[4];
    assert_eq!(text.lines().next(), Some(line), "{text}");
    for args in [["pero", "--help"].as_slice(), &["pero", "run", "--help"]] {
        let text = help_text(args);
        assert!(
            !text
                .lines()
                .any(|found| found.trim_end().ends_with("and prints its run id")),
            "{args:?}: {text}"
        );
    }
}

/// Case 36 of 166-cli-wire (EL1, EL3, EL4).
#[test]
fn the_error_line_is_one_line_that_a_terminal_may_show() {
    use pero_api::cli::{CliError, VERSION, safe_text};
    use pero_api::client::ClientError;
    use pero_contracts::api::ResponseError;

    let api = |message: &str| {
        ClientError::Response(ResponseError::Api(ApiError::new(
            ErrorCode::NotFound,
            message,
        )))
    };

    // (a) An error without an unsafe character: the line of before this task.
    let plain = daemon::DaemonError::DataRoot {
        path: PathBuf::from("/x/data"),
        source: std::io::Error::other("no such folder"),
    };
    // (b) The version that a daemon names.
    let version = crate::CommandError::from(CliError::OtherVersion {
        daemon: "9.9\u{1b}[31m".to_owned(),
        client: VERSION,
        error: Box::new(api("no command frob")),
    });
    // (c) The message of an error of the daemon.
    let message = crate::CommandError::from(CliError::Client(api("a\nb \\ c\u{202e}")));
    // (d) A path in an error of a library.
    let cleanup = crate::CommandError::from(pero_ops::CleanupError::from(
        pero_ops::RootError::NotOwner {
            path: "/d\u{1b}".to_owned(),
            owner: 501,
            user: 502,
        },
    ));

    let lines = [
        crate::error_line(&plain),
        crate::error_line(&version),
        crate::error_line(&message),
        crate::error_line(&cleanup),
    ];
    assert_eq!(
        lines[0],
        "pero: cannot create the data root /x/data: no such folder\n"
    );
    assert_eq!(lines[0], format!("pero: {}\n", chain(&plain)));
    let end = format!(
        "the daemon has the version 9.9\\u{{1b}}[31m and this pero has the version {VERSION}, so the daemon has to be restarted\n"
    );
    assert_eq!(lines[1], format!("pero: no command frob: {end}"));
    assert_eq!(lines[2], "pero: a\\nb \\ c\\u{202e}\n");
    assert_eq!(
        lines[3],
        "pero: the data root /d\\u{1b} belongs to the user 501, and the cleanup runs as the user 502: run it as the user of the daemon\n"
    );

    // The line feed at the end is the only unsafe character of a line.
    for line in &lines {
        let text = line
            .strip_suffix('\n')
            .unwrap_or_else(|| panic!("the line has no line feed at its end: {line:?}"));
        assert!(text.starts_with("pero: "), "{line:?}");
        assert!(!text.contains('\n'), "{line:?}");
        assert!(!text.contains('\u{1b}'), "{line:?}");
        assert!(!text.contains('\u{202e}'), "{line:?}");
        assert_eq!(safe_text(text), text, "{line:?}");
    }
}

/// Case 37 of 166-cli-wire (CM6, CM1).
#[test]
fn the_commands_stand_in_the_order_of_the_help_and_only_the_wrapper_is_hidden() {
    use clap::CommandFactory;

    let command = Cli::command();
    let mut names = String::new();
    let mut hidden = Vec::new();
    for sub in command.get_subcommands() {
        names.push_str(sub.get_name());
        names.push('\n');
        if sub.is_hide_set() {
            hidden.push(sub.get_name().to_owned());
        }
        assert_eq!(sub.get_all_aliases().count(), 0, "{}", sub.get_name());
    }
    assert_eq!(names, COMMAND_NAMES);
    assert_eq!(hidden, ["wrapper"]);
}

// The unit cases 28 to 32 of 175-mcp-wire; its case 33 is the line `mcp` of `COMMAND_NAMES`
// above. None of them reads a variable of its process, starts a process or opens a socket,
// and none calls `command` with `Commands::Mcp`, which would read the standard input of the
// test program: what the command does is seen by the acceptance target `mcp_wire`.

/// The line of `mcp` in the help, and the first line of its own help.
const LINE_MCP: &str =
    "Serves the commands of the daemon to an agent as MCP tools, over standard input and output";
const USAGE_MCP: &str = "Usage: pero mcp [OPTIONS]";

/// Case 28 of 175-mcp-wire (MW1).
#[test]
fn the_command_mcp_parses_into_its_variant() {
    let cli = parsed(&["pero", "mcp"]);
    assert_eq!(cli.config, None);
    assert!(matches!(cli.command, Commands::Mcp(_)), "{:?}", cli.command);
}

/// Case 29 of 175-mcp-wire (MC1, MC2, MC3). Task 300 gives the client commands the
/// configuration and changes this case; until then `--config` with `mcp` is a wrong usage,
/// and this is the only test that holds it.
#[test]
fn mcp_reads_no_configuration_and_refuses_the_option_config() {
    assert!(!crate::reads_config(&Commands::Mcp(
        pero_api::mcp::McpArgs {}
    )));

    let message = "error: the argument '--config <FILE>' cannot be used with the command 'mcp': the command reads no configuration file";
    for args in [
        ["pero", "--config", "/etc/pero.toml", "mcp"].as_slice(),
        &["pero", "mcp", "--config", "/etc/pero.toml"],
        &["pero", "mcp", "--config=/etc/pero.toml"],
    ] {
        let text = wrong_usage(args);
        assert_eq!(text.lines().next(), Some(message), "{args:?}: {text}");
        assert!(has_line(&text, USAGE_MCP), "{args:?}: {text}");
    }

    let text = wrong_usage(&["pero", "--config", "a", "mcp", "--config", "b"]);
    assert_eq!(text.lines().next(), Some(TWICE), "{text}");
    assert!(has_line(&text, USAGE_MCP), "{text}");
}

/// Case 30 of 175-mcp-wire (MU1, MU3).
#[test]
fn an_argument_behind_mcp_is_a_wrong_usage_with_the_text_of_the_parser() {
    for (args, refused) in [
        (["pero", "mcp", "extra"].as_slice(), "extra"),
        (&["pero", "mcp", "--json"], "--json"),
        (&["pero", "mcp", "-x"], "-x"),
        (&["pero", "mcp", "help"], "help"),
        (&["pero", "mcp", "--version"], "--version"),
        (&["pero", "mcp", "--socket", "x"], "--socket"),
        (&["pero", "mcp", "--", "x"], "x"),
    ] {
        let text = wrong_usage(args);
        let first = format!("error: unexpected argument '{refused}' found");
        assert_eq!(
            text.lines().next(),
            Some(first.as_str()),
            "{args:?}: {text}"
        );
        assert!(has_line(&text, USAGE_MCP), "{args:?}: {text}");
        assert!(
            !text.lines().any(|line| line.starts_with("pero: ")),
            "{args:?}: {text}"
        );
        let plain = match Cli::try_parse_from(args) {
            Ok(cli) => panic!("expected an answer of the parser for {args:?}, found {cli:?}"),
            Err(error) => error,
        };
        assert_eq!(text, plain.render().to_string(), "{args:?}");
    }
}

/// Case 31 of 175-mcp-wire (MH1, MH2, MH3). `help_text` holds the exit code 0, the stream
/// and that no help names the wrapper.
#[test]
fn the_helps_name_mcp_with_its_line() {
    let text = help_text(&["pero", "--help"]);
    let found = text.lines().any(|found| {
        found
            .trim_start()
            .strip_prefix("mcp")
            .is_some_and(|rest| rest.starts_with(' ') && rest.trim() == LINE_MCP)
    });
    assert!(found, "{text}");

    for args in [
        ["pero", "mcp", "--help"].as_slice(),
        &["pero", "mcp", "-h"],
        &["pero", "help", "mcp"],
    ] {
        let text = help_text(args);
        assert_eq!(text.lines().next(), Some(LINE_MCP), "{args:?}: {text}");
        assert!(has_line(&text, USAGE_MCP), "{args:?}: {text}");
    }
}

/// Case 32 of 175-mcp-wire (ME2, ME3, section 5.2).
#[test]
fn the_errors_of_the_bridge_are_one_line_each() {
    use pero_api::mcp::McpError;

    let input = crate::CommandError::from(McpError::Input(std::io::Error::other("the pipe broke")));
    assert!(matches!(input, crate::CommandError::Mcp(_)), "{input:?}");
    assert_eq!(
        crate::error_line(&input),
        "pero: cannot read the input: the pipe broke\n"
    );

    let output = crate::CommandError::from(McpError::Output(std::io::Error::other("nobody reads")));
    assert_eq!(
        crate::error_line(&output),
        "pero: cannot write the output: nobody reads\n"
    );

    // A line feed in the cause is written as two characters, so the line stays one line.
    let unsafe_cause = crate::CommandError::from(McpError::Output(std::io::Error::other("a\nb")));
    let line = crate::error_line(&unsafe_cause);
    assert_eq!(line, "pero: cannot write the output: a\\nb\n");
    assert_eq!(line.matches('\n').count(), 1, "{line:?}");
    assert!(line.ends_with('\n'), "{line:?}");
}
