//! Unit tests of 167-cli-run-changes: the unit cases 39 to 43 of its test cases.
//!
//! The acceptance target `cli_run_changes` holds the command lines, the requests and the
//! texts of the four commands. These tests hold what is private to the crate or what that
//! target does not count: the conversion as a function, the parser of one `--param`,
//! `ParamArgs` on a command of its own, the number of writes, a writer that fails, and the
//! order of the two requests of `pero run`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;
use std::rc::Rc;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Args, FromArgMatches};
use pero_contracts::api::{Caller, CommandInfo, ErrorCode, WorkflowDetail};
use pero_contracts::workflow::{ParamName, ParamType, ParamValue};
use pero_contracts::{RunId, StepId};

use super::{bounded, chain, err, run_response, space, start, t0, workflow};
use crate::cli::run_changes::{Param, ParamError, value_of};
use crate::cli::{
    CancelArgs, CliError, OutputArgs, ParamArgs, RerunArgs, ResumeArgs, RunArgs, VERSION, cancel,
    rerun, resume, run,
};
use crate::client::Client;
use crate::server::Dispatch;

/// A `Dispatch` that answers each command with the status and the body that the test gave
/// for it, and records the name and the body of every request.
#[derive(Default)]
struct Canned {
    answers: BTreeMap<&'static str, (u16, Vec<u8>)>,
    calls: RefCell<Vec<(&'static str, Vec<u8>)>>,
}

impl Canned {
    fn answer(mut self, name: &'static str, status: u16, body: impl AsRef<[u8]>) -> Canned {
        self.answers.insert(name, (status, body.as_ref().to_vec()));
        self
    }

    fn error(self, name: &'static str, code: ErrorCode) -> Canned {
        let (status, body) = err(code, "the request was refused");
        self.answer(name, status, body)
    }

    fn names(&self) -> Vec<&'static str> {
        self.calls.borrow().iter().map(|(name, _)| *name).collect()
    }

    /// The body of the request at this place, as a JSON value.
    fn body(&self, index: usize) -> serde_json::Value {
        serde_json::from_slice(&self.calls.borrow()[index].1).unwrap()
    }
}

impl Dispatch for Canned {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        _caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        self.calls.borrow_mut().push((command.name, body.to_vec()));
        match self.answers.get(command.name) {
            Some(answer) => answer.clone(),
            None => err(ErrorCode::Internal, "nothing is canned for the command"),
        }
    }
}

/// A writer that keeps the bytes and counts the calls of `write`.
#[derive(Default)]
struct Counting {
    bytes: Vec<u8>,
    writes: usize,
}

impl Write for Counting {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.writes += 1;
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A writer that refuses every write, and counts how often it was asked.
#[derive(Default)]
struct Refusing {
    asked: usize,
}

impl Write for Refusing {
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<usize> {
        self.asked += 1;
        Err(std::io::Error::other("the writer of the test refuses"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A workflow with one parameter of each type: `full_refresh`, `label`, `limit`, `region`.
const SHOWN: &str = r#"{"summary":{"space":"demo","workflow":"hello","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/hello.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"hello","params":{"full_refresh":{"type":"bool","default":false},"label":{"type":"string","default":"plain"},"limit":{"type":"number","default":10},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"}]},"yaml":"not read by the command\n"}"#;

/// A workflow whose definition has no parameter at all.
const SHOWN_WITHOUT_PARAMS: &str = r#"{"summary":{"space":"demo","workflow":"hello","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/hello.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"hello","steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"}]},"yaml":"not read by the command\n"}"#;

/// A body that reads as the answer of none of the commands.
const STRANGE: &str = r#"{"added_later":true}"#;

/// A status that names another version than this pero.
const OTHER: &str = r#"{"version":"9.9.9-other"}"#;

/// A status that names the version of this pero.
fn same() -> String {
    format!(
        r#"{{"version":"{VERSION}","steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#
    )
}

fn answered() -> Vec<u8> {
    serde_json::to_vec(&run_response()).unwrap()
}

/// A server that answers every request of the four commands with a success.
fn canned() -> Canned {
    Canned::default()
        .answer("workflow_show", 200, SHOWN)
        .answer("run_start", 200, answered())
        .answer("run_rerun", 200, answered())
        .answer("run_resume", 200, answered())
        .answer("run_cancel", 200, answered())
}

fn name(text: &str) -> ParamName {
    ParamName::new(text).unwrap()
}

/// The run that the arguments name. It is not the run of the answer.
fn named() -> RunId {
    RunId::new(t0(), 1)
}

/// The five ways to call the four functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Run,
    RunWithParam,
    Rerun,
    Resume,
    Cancel,
}

const ACTIONS: [Action; 5] = [
    Action::Run,
    Action::RunWithParam,
    Action::Rerun,
    Action::Resume,
    Action::Cancel,
];

impl Action {
    /// The requests of the action when every one is answered.
    fn requests(self) -> &'static [&'static str] {
        match self {
            Action::Run => &["run_start"],
            Action::RunWithParam => &["workflow_show", "run_start"],
            Action::Rerun => &["run_rerun"],
            Action::Resume => &["run_resume"],
            Action::Cancel => &["run_cancel"],
        }
    }

    /// What the action writes for a person when the answer is `run_response()`.
    fn text(self) -> String {
        let run_id = run_response().run.run_id;
        match self {
            Action::Run | Action::RunWithParam | Action::Rerun => format!("{run_id}\n"),
            Action::Resume => format!("resume requested for the run {run_id}\n"),
            Action::Cancel => format!("cancel requested for the run {run_id}\n"),
        }
    }
}

async fn act(
    action: Action,
    json: bool,
    client: &Client,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let output = OutputArgs { json };
    match action {
        Action::Run | Action::RunWithParam => {
            let mut params = ParamArgs::default();
            if action == Action::RunWithParam {
                params.values.insert(name("limit"), "250".to_owned());
            }
            let args = RunArgs {
                space: space(),
                workflow: workflow(),
                output,
                params,
            };
            bounded("the command run", run(args, client, out)).await
        }
        Action::Rerun => {
            let args = RerunArgs {
                space: space(),
                workflow: workflow(),
                run_id: named(),
                from: StepId::new("fetch").unwrap(),
                output,
            };
            bounded("the command rerun", rerun(args, client, out)).await
        }
        Action::Resume => {
            let args = ResumeArgs {
                space: space(),
                workflow: workflow(),
                run_id: named(),
                output,
            };
            bounded("the command resume", resume(args, client, out)).await
        }
        Action::Cancel => {
            let args = CancelArgs {
                space: space(),
                workflow: workflow(),
                run_id: named(),
                output,
            };
            bounded("the command cancel", cancel(args, client, out)).await
        }
    }
}

/// What a text is sent as.
#[derive(Debug, Clone, Copy)]
enum Sent {
    /// A JSON number that `serde_json` writes as this text.
    Number(&'static str),
    /// A JSON number with a fraction, whose text the test does not fix.
    Fraction,
    /// The text itself, as a JSON string.
    Text,
}

/// Every text of the list of case 39, with what it is sent as for the type `number`.
const TEXTS: [(&str, Sent); 38] = [
    // The rows of the two tables of 5.3.
    ("250", Sent::Number("250")),
    ("-3", Sent::Number("-3")),
    ("0", Sent::Number("0")),
    ("0.5", Sent::Number("0.5")),
    ("3", Sent::Number("3")),
    ("3.0", Sent::Number("3.0")),
    ("1e3", Sent::Number("1000.0")),
    ("1E3", Sent::Number("1000.0")),
    ("2.50", Sent::Number("2.5")),
    ("-0", Sent::Number("-0.0")),
    ("18446744073709551615", Sent::Number("18446744073709551615")),
    ("18446744073709551616", Sent::Fraction),
    ("007", Sent::Text),
    ("+5", Sent::Text),
    (".5", Sent::Text),
    ("5.", Sent::Text),
    ("0x10", Sent::Text),
    ("1_000", Sent::Text),
    ("NaN", Sent::Text),
    ("Infinity", Sent::Text),
    ("1e999", Sent::Text),
    (" 250", Sent::Text),
    ("250 ", Sent::Text),
    ("", Sent::Text),
    // The rows that case 39 adds.
    ("-9223372036854775809", Sent::Fraction),
    ("-9223372036854775808", Sent::Number("-9223372036854775808")),
    ("1e-7", Sent::Number("1e-7")),
    ("1.0e0", Sent::Number("1.0")),
    ("0.30000000000000004", Sent::Number("0.30000000000000004")),
    ("\u{661}\u{662}", Sent::Text),
    ("-", Sent::Text),
    ("1 2", Sent::Text),
    ("250\n", Sent::Text),
    ("\t250", Sent::Text),
    // Texts of the other types.
    ("true", Sent::Text),
    ("false", Sent::Text),
    ("True", Sent::Text),
    ("abc", Sent::Text),
];

fn as_text(text: &str) -> ParamValue {
    ParamValue::String(text.to_owned())
}

/// Case 39 (CNV1 to CNV5, 5.3): the conversion, as a function without an error.
#[test]
fn the_conversion_gives_each_text_the_value_of_its_type_and_refuses_nothing() {
    for (text, sent) in TEXTS {
        let value = value_of(Some(ParamType::Number), text.to_owned());
        match (sent, &value) {
            (Sent::Number(written), ParamValue::Number(number)) => {
                assert_eq!(serde_json::to_string(number).unwrap(), written, "{text:?}");
                // What is sent is what a daemon reads from the text in a request body.
                assert_eq!(
                    serde_json::from_str::<ParamValue>(text).unwrap(),
                    value,
                    "{text:?}"
                );
            }
            (Sent::Fraction, ParamValue::Number(number)) => {
                assert!(number.is_f64(), "{text:?}: {number}");
            }
            (Sent::Text, ParamValue::String(kept)) => assert_eq!(kept, text),
            (expected, found) => panic!("{text:?}: expected {expected:?}, found {found:?}"),
        }

        // For a boolean only the two words are no text.
        let expected = match text {
            "true" => ParamValue::Bool(true),
            "false" => ParamValue::Bool(false),
            other => as_text(other),
        };
        assert_eq!(
            value_of(Some(ParamType::Bool), text.to_owned()),
            expected,
            "{text:?}"
        );

        // A string, a choice and a name without a definition keep every text.
        for kind in [Some(ParamType::String), Some(ParamType::Choice), None] {
            assert_eq!(
                value_of(kind, text.to_owned()),
                as_text(text),
                "{kind:?} {text:?}"
            );
        }
    }

    // A whole number and the same number with a fraction are two values.
    let number = |text: &str| value_of(Some(ParamType::Number), text.to_owned());
    assert_ne!(number("3"), number("3.0"));
    assert_eq!(number("1e3"), number("1000.0"));
    assert_ne!(number("1e3"), number("1000"));
    match number("-9223372036854775808") {
        ParamValue::Number(whole) => assert!(whole.is_i64()),
        other => panic!("expected a whole number, found {other:?}"),
    }
    // Spaces around the two words of a boolean make a text of them.
    for text in [" true", "true ", "TRUE", "1", "yes"] {
        assert_eq!(
            value_of(Some(ParamType::Bool), text.to_owned()),
            as_text(text)
        );
    }
}

/// Case 40 (PAR1 to PAR3, 5.2): the parser of one `--param`.
#[test]
fn one_param_is_split_at_its_first_equals_sign_and_nothing_is_trimmed() {
    let read = |argument: &str| argument.parse::<Param>();
    let param = |name_text: &str, value: &str| Param {
        name: name(name_text),
        value: value.to_owned(),
    };

    assert_eq!(read("a=b").unwrap(), param("a", "b"));
    assert_eq!(read("a==b").unwrap(), param("a", "=b"));
    assert_eq!(read("a=").unwrap(), param("a", ""));
    assert_eq!(read("label=a=b").unwrap(), param("label", "a=b"));
    assert_eq!(read("a= b ").unwrap(), param("a", " b "));
    assert_eq!(
        read("a=\u{e9}, \u{1d11e}").unwrap(),
        param("a", "\u{e9}, \u{1d11e}")
    );

    // The name is not trimmed and is checked as it stands.
    let empty = ParamName::new("").unwrap_err();
    for argument in ["=", "=x"] {
        let error = read(argument).unwrap_err();
        assert_eq!(error, ParamError::Name(empty.clone()), "{argument:?}");
        assert_eq!(error.to_string(), empty.to_string(), "{argument:?}");
    }
    for (argument, bad_name) in [(" a=1", " a"), ("a =1", "a "), ("Limit=5", "Limit")] {
        let expected = ParamName::new(bad_name).unwrap_err();
        assert_eq!(
            read(argument).unwrap_err().to_string(),
            expected.to_string(),
            "{argument:?}"
        );
    }

    // An argument without `=` holds no value; the reason is compared whole.
    for (argument, reason) in [
        (
            "abc",
            "the parameter \"abc\" has no '=': a parameter is given as NAME=VALUE",
        ),
        (
            "",
            "the parameter \"\" has no '=': a parameter is given as NAME=VALUE",
        ),
        (
            "a b",
            "the parameter \"a b\" has no '=': a parameter is given as NAME=VALUE",
        ),
    ] {
        let error = read(argument).unwrap_err();
        assert_eq!(
            error,
            ParamError::NoEquals {
                argument: argument.to_owned()
            }
        );
        assert_eq!(error.to_string(), reason);
    }
}

/// The matches of a command that has the option of `ParamArgs` and nothing else.
fn matches_of(arguments: &[&str]) -> clap::ArgMatches {
    let command = ParamArgs::augment_args(clap::Command::new("pero"));
    let line = std::iter::once("pero").chain(arguments.iter().copied());
    command.try_get_matches_from(line).unwrap()
}

/// Case 41 (PAR4, PAR5, 5.2): `ParamArgs` on a command that it built itself.
#[test]
fn param_args_collects_the_occurrences_and_refuses_a_name_that_stands_twice() {
    let none = ParamArgs::from_arg_matches(&matches_of(&[])).unwrap();
    assert_eq!(none, ParamArgs::default());
    assert!(none.values.is_empty());

    let three = ["--param", "b=2", "--param=a=1", "--param", "c="];
    let expected = BTreeMap::from([
        (name("a"), "1".to_owned()),
        (name("b"), "2".to_owned()),
        (name("c"), String::new()),
    ]);
    let read = ParamArgs::from_arg_matches(&matches_of(&three)).unwrap();
    assert_eq!(read.values, expected);
    let mut matches = matches_of(&three);
    let read = ParamArgs::from_arg_matches_mut(&mut matches).unwrap();
    assert_eq!(read.values, expected);

    // An update replaces the values that were there, and does not add to them.
    let mut args = ParamArgs {
        values: BTreeMap::from([(name("old"), "kept?".to_owned())]),
    };
    args.update_from_arg_matches(&matches_of(&three)).unwrap();
    assert_eq!(args.values, expected);
    let mut args = ParamArgs {
        values: BTreeMap::from([(name("old"), "kept?".to_owned())]),
    };
    let mut matches = matches_of(&["--param", "z=9"]);
    args.update_from_arg_matches_mut(&mut matches).unwrap();
    assert_eq!(args.values, BTreeMap::from([(name("z"), "9".to_owned())]));
    // The command for an update has the same option.
    let command = ParamArgs::augment_args_for_update(clap::Command::new("pero"));
    let matches = command
        .try_get_matches_from(["pero", "--param", "a=1"])
        .unwrap();
    assert_eq!(
        ParamArgs::from_arg_matches(&matches).unwrap().values,
        BTreeMap::from([(name("a"), "1".to_owned())])
    );

    // A name twice: with other values, with the same value, and not as neighbours.
    for (arguments, twice) in [
        (vec!["--param", "limit=1", "--param", "limit=2"], "limit"),
        (vec!["--param", "limit=1", "--param", "limit=1"], "limit"),
        (
            vec!["--param", "a=1", "--param", "b=2", "--param", "a=3"],
            "a",
        ),
    ] {
        let results = [
            ParamArgs::from_arg_matches(&matches_of(&arguments)),
            ParamArgs::from_arg_matches_mut(&mut matches_of(&arguments)),
        ];
        for result in results {
            let error = result.unwrap_err();
            assert_eq!(error.kind(), ErrorKind::ArgumentConflict, "{arguments:?}");
            assert_eq!(error.exit_code(), 2);
            assert!(error.use_stderr());
            let text = format!("--param {twice}=<VALUE>");
            for kind in [ContextKind::InvalidArg, ContextKind::PriorArg] {
                match error.get(kind) {
                    Some(ContextValue::String(found)) => assert_eq!(*found, text, "{kind:?}"),
                    other => panic!("{kind:?}: expected a text, found {other:?}"),
                }
            }
            assert!(error.get(ContextKind::Usage).is_none());
            let rendered = error.render().to_string();
            assert!(
                rendered.contains(&format!(
                    "the argument '--param {twice}=<VALUE>' cannot be used multiple times"
                )),
                "{rendered}"
            );
            // The error holds no value of the parameter.
            for value in ["=1", "=2", "=3"] {
                assert!(!rendered.contains(value), "{rendered}");
            }
        }
        // An update that fails leaves what was there.
        let mut args = ParamArgs {
            values: BTreeMap::from([(name("old"), "kept".to_owned())]),
        };
        assert!(
            args.update_from_arg_matches(&matches_of(&arguments))
                .is_err()
        );
        assert_eq!(
            args.values,
            BTreeMap::from([(name("old"), "kept".to_owned())])
        );
    }
}

/// Case 42 (ALL1; 152, G5): a writer that refuses every write.
#[tokio::test(flavor = "local")]
async fn a_writer_that_fails_gives_the_output_error_of_every_command() {
    let dispatch = Rc::new(canned());
    let served = start(Rc::clone(&dispatch)).await;
    for json in [false, true] {
        for action in ACTIONS {
            let what = format!("{action:?}, json {json}");
            let before = dispatch.names().len();
            let mut out = Refusing::default();
            let result = act(action, json, &served.client(), &mut out).await;
            match result {
                Err(error @ CliError::Output(_)) => assert_eq!(
                    chain(&error),
                    "cannot write the output: the writer of the test refuses",
                    "{what}"
                ),
                other => panic!("{what}: expected Output, found {other:?}"),
            }
            assert_eq!(out.asked, 1, "{what}");
            // The write came after the last request, and nothing was sent again.
            assert_eq!(dispatch.names()[before..], *action.requests(), "{what}");
        }
    }
    served.stop().await;
}

/// Case 42 (ALL1; 152, G2): one write for every success.
#[tokio::test(flavor = "local")]
async fn every_command_writes_once_when_it_succeeds() {
    let dispatch = Rc::new(canned());
    let served = start(Rc::clone(&dispatch)).await;
    for json in [false, true] {
        for action in ACTIONS {
            let what = format!("{action:?}, json {json}");
            let before = dispatch.names().len();
            let mut out = Counting::default();
            act(action, json, &served.client(), &mut out).await.unwrap();
            let text = String::from_utf8(out.bytes).unwrap();
            assert_eq!(out.writes, 1, "{what}: {text:?}");
            let expected = if json {
                format!("{}\n", serde_json::to_string(&run_response()).unwrap())
            } else {
                action.text()
            };
            assert_eq!(text, expected, "{what}");
            // The run of the text is the run of the answer, not the run of the arguments.
            assert!(!text.contains(named().as_str()), "{what}");
            assert_eq!(dispatch.names()[before..], *action.requests(), "{what}");
        }
    }
    served.stop().await;
}

/// The ways a request fails in the cases 34 to 37, as the answers of the failing request and
/// of `daemon_status`, and whether the version of the daemon is asked.
#[derive(Debug, Clone, Copy)]
enum Failure {
    /// Case 34: an error that no version explains.
    Refused,
    /// Case 35: `unknown_command` from a daemon of another version.
    UnknownFromOther,
    /// Case 36: `bad_request` from a daemon of this version.
    BadFromSame,
    /// Case 37, row i: an answer that does not read, from a daemon of another version.
    StrangeFromOther,
    /// Case 37, row ii: an answer that does not read, from a daemon of this version.
    StrangeFromSame,
}

const FAILURES: [Failure; 5] = [
    Failure::Refused,
    Failure::UnknownFromOther,
    Failure::BadFromSame,
    Failure::StrangeFromOther,
    Failure::StrangeFromSame,
];

/// Case 42 (ALL1; 152, G2): no write for a failure, at every place where a request of the
/// four functions can fail.
#[tokio::test(flavor = "local")]
async fn a_command_that_fails_writes_nothing_and_sends_nothing_more() {
    // The six situations: the action, and which of its requests fails.
    let situations = [
        (Action::Run, 0),
        (Action::RunWithParam, 0),
        (Action::RunWithParam, 1),
        (Action::Rerun, 0),
        (Action::Resume, 0),
        (Action::Cancel, 0),
    ];
    for (action, failing) in situations {
        for failure in FAILURES {
            for json in [false, true] {
                let what = format!("{action:?}, request {failing}, {failure:?}, json {json}");
                let request = action.requests()[failing];
                let dispatch =
                    match failure {
                        Failure::Refused => canned().error(request, ErrorCode::Conflict).answer(
                            "daemon_status",
                            200,
                            OTHER,
                        ),
                        Failure::UnknownFromOther => canned()
                            .error(request, ErrorCode::UnknownCommand)
                            .answer("daemon_status", 200, OTHER),
                        Failure::BadFromSame => canned()
                            .error(request, ErrorCode::BadRequest)
                            .answer("daemon_status", 200, same()),
                        Failure::StrangeFromOther => canned().answer(request, 200, STRANGE).answer(
                            "daemon_status",
                            200,
                            OTHER,
                        ),
                        Failure::StrangeFromSame => canned().answer(request, 200, STRANGE).answer(
                            "daemon_status",
                            200,
                            same(),
                        ),
                    };
                let dispatch = Rc::new(dispatch);
                let served = start(Rc::clone(&dispatch)).await;
                let mut out = Counting::default();
                let error = act(action, json, &served.client(), &mut out)
                    .await
                    .unwrap_err();
                assert_eq!((out.writes, out.bytes.len()), (0, 0), "{what}");

                let mut expected = action.requests()[..=failing].to_vec();
                match failure {
                    Failure::Refused => {
                        assert!(matches!(error, CliError::Client(_)), "{what}: {error:?}");
                        assert_eq!(chain(&error), "the request was refused", "{what}");
                    }
                    Failure::BadFromSame => {
                        assert!(matches!(error, CliError::Client(_)), "{what}: {error:?}");
                        assert_eq!(chain(&error), "the request was refused", "{what}");
                        expected.push("daemon_status");
                    }
                    Failure::UnknownFromOther | Failure::StrangeFromOther => {
                        match &error {
                            CliError::OtherVersion { daemon, client, .. } => {
                                assert_eq!((daemon.as_str(), *client), ("9.9.9-other", VERSION));
                            }
                            other => panic!("{what}: expected OtherVersion, found {other:?}"),
                        }
                        expected.push("daemon_status");
                    }
                    Failure::StrangeFromSame => {
                        assert!(
                            matches!(error, CliError::Unreadable { .. }),
                            "{what}: {error:?}"
                        );
                        expected.push("daemon_status");
                    }
                }
                assert_eq!(dispatch.names(), expected, "{what}");
                served.stop().await;
            }
        }
    }
}

/// Case 43 (RUN2, RUN3, CNV2): the two requests of `pero run` with a parameter.
#[tokio::test(flavor = "local")]
async fn run_asks_the_definitions_first_and_stops_when_they_do_not_come() {
    let args = |values: &[(&str, &str)]| RunArgs {
        space: space(),
        workflow: workflow(),
        output: OutputArgs::default(),
        params: ParamArgs {
            values: values
                .iter()
                .map(|(param, text)| (name(param), (*text).to_owned()))
                .collect(),
        },
    };
    let address = serde_json::json!({"space": "demo", "workflow": "hello"});

    // `workflow_show` first, `run_start` second, each value in the type of its definition.
    let dispatch = Rc::new(canned());
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    let given = args(&[
        ("limit", "250"),
        ("full_refresh", "true"),
        ("label", "250"),
        ("region", "us"),
        ("ghost", "true"),
    ]);
    bounded("the command run", run(given, &served.client(), &mut out))
        .await
        .unwrap();
    assert_eq!(dispatch.names(), ["workflow_show", "run_start"]);
    assert_eq!(dispatch.body(0), address);
    assert_eq!(
        dispatch.body(1),
        serde_json::json!({
            "space": "demo",
            "workflow": "hello",
            "params": {
                "full_refresh": true,
                "ghost": "true",
                "label": "250",
                "limit": 250,
                "region": "us",
            },
        })
    );
    assert_eq!(out.writes, 1);
    served.stop().await;

    // Without a parameter: the one request of 152, with no member `params`.
    let dispatch = Rc::new(canned());
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    bounded(
        "the command run",
        run(args(&[]), &served.client(), &mut out),
    )
    .await
    .unwrap();
    assert_eq!(dispatch.names(), ["run_start"]);
    assert_eq!(dispatch.body(0), address);
    served.stop().await;

    // A workflow whose definition has no parameter at all: the value is sent as a text.
    assert!(
        serde_json::from_str::<WorkflowDetail>(SHOWN_WITHOUT_PARAMS)
            .unwrap()
            .definition
            .params
            .is_empty()
    );
    let dispatch = Rc::new(canned().answer("workflow_show", 200, SHOWN_WITHOUT_PARAMS));
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    bounded(
        "the command run",
        run(args(&[("x", "1")]), &served.client(), &mut out),
    )
    .await
    .unwrap();
    assert_eq!(dispatch.names(), ["workflow_show", "run_start"]);
    assert_eq!(
        dispatch.body(1),
        serde_json::json!({"space": "demo", "workflow": "hello", "params": {"x": "1"}})
    );
    served.stop().await;

    // An answer of `workflow_show` that is no answer ends the command before `run_start`.
    let dispatch = Rc::new(canned().answer("workflow_show", 503, "this is no JSON"));
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    let error = bounded(
        "the command run",
        run(args(&[("limit", "1")]), &served.client(), &mut out),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CliError::Unreadable { .. }), "{error:?}");
    // The version is asked once, and nothing is canned for it.
    assert_eq!(dispatch.names(), ["workflow_show", "daemon_status"]);
    assert_eq!(out.writes, 0);
    served.stop().await;
}
