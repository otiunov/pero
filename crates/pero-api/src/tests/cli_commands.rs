//! Unit tests of the client commands of 152-cli: the unit cases 53 to 57 of its test cases.
//!
//! The acceptance target `cli` holds the texts of the commands. These tests hold what that
//! target cannot see: the text functions one character at a time, the width of a column in
//! characters, the number of writes of a command, a writer that fails, and
//! `Client::daemon_version` against every kind of answer.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;
use std::rc::Rc;

use pero_contracts::api::{Caller, CommandInfo, ErrorCode, SpaceVarsRequest, SpaceVarsResponse};
use pero_contracts::workflow::VarName;

use super::{bounded, chain, err, run_response, space, start, workflow};
use crate::cli::text::{json_line, table};
use crate::cli::{
    CliError, OutputArgs, ReloadArgs, RunArgs, SecretsArgs, StatusArgs, VERSION, VarsArgs, reload,
    run, safe_text, secrets, status, vars,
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

    fn names(&self) -> Vec<&'static str> {
        self.calls.borrow().iter().map(|(name, _)| *name).collect()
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

const STATUS: &str = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":2,"waiting":1},"spaces":[{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"UTC","schedules_on":false,"pools":{}},{"space":"team","level":"administrator","managed_by":"folder","timezone":"Europe/Berlin","schedules_on":true,"pools":{"db":{"limit":2,"running":1,"waiting":3}}}]}"#;
const SECRETS: &str = r#"{"space":"team","secrets":["KEY_A","KEY_B"]}"#;
const NO_SECRETS: &str = r#"{"space":"team","secrets":[]}"#;
const VARS: &str = r#"{"space":"team","vars":{"REGION":"eu"}}"#;
const NO_VARS: &str = r#"{"space":"team","vars":{}}"#;
const NO_ENTRIES: &str = r#"{"files":[]}"#;
/// A reload with a rejected entry. Its first entry has a version and names no workflow, the
/// corner of 5.7 that no daemon gives (design review 1, P3-7).
const REJECTED: &str = r#"{"files":[{"space":"team","file":"/srv/x.yaml","outcome":"rejected","version":4,"findings":[{"layer":"file","message":"broken"}]},{"space":"team","file":"/srv/y.yaml","workflow":"y","outcome":"accepted","version":1,"findings":[]}]}"#;
const REJECTED_TEXT: &str = "rejected  team  /srv/x.yaml  version 4 stays\n    broken\naccepted  team  /srv/y.yaml  workflow y, version 1\n1 accepted, 1 rejected, 0 removed\n";

/// A server that answers every command of this slice, with a reload of this body.
fn canned(reload_body: &str) -> Canned {
    Canned::default()
        .answer("daemon_status", 200, STATUS)
        .answer("daemon_reload", 200, reload_body)
        .answer("secret_names", 200, SECRETS)
        .answer("space_vars", 200, VARS)
        .answer(
            "run_start",
            200,
            serde_json::to_vec(&run_response()).unwrap(),
        )
}

/// Runs each of the five commands once, each with a writer of its own.
async fn five<W: Write + Default>(
    client: &Client,
    json: bool,
) -> Vec<(&'static str, Result<(), CliError>, W)> {
    let output = OutputArgs { json };
    let mut results = Vec::new();

    let mut out = W::default();
    let result = bounded(
        "the command status",
        status(StatusArgs { output }, client, &mut out),
    )
    .await;
    results.push(("status", result, out));

    let mut out = W::default();
    let args = ReloadArgs {
        space: None,
        output,
    };
    let result = bounded("the command reload", reload(args, client, &mut out)).await;
    results.push(("reload", result, out));

    let mut out = W::default();
    let args = SecretsArgs {
        space: team(),
        output,
    };
    let result = bounded("the command secrets", secrets(args, client, &mut out)).await;
    results.push(("secrets", result, out));

    let mut out = W::default();
    let args = VarsArgs {
        space: team(),
        output,
    };
    let result = bounded("the command vars", vars(args, client, &mut out)).await;
    results.push(("vars", result, out));

    let mut out = W::default();
    let args = RunArgs {
        space: space(),
        workflow: workflow(),
        output,
        params: crate::cli::ParamArgs::default(),
    };
    let result = bounded("the command run", run(args, client, &mut out)).await;
    results.push(("run", result, out));

    results
}

fn team() -> pero_contracts::SpaceName {
    pero_contracts::SpaceName::new("team").unwrap()
}

/// Every unsafe character of 5.4, written out by the test and not taken from the product.
fn unsafe_characters() -> Vec<char> {
    let ranges = [
        0x0..=0x1f_u32,
        0x7f..=0x9f,
        0x2028..=0x2029,
        0x202a..=0x202e,
        0x2066..=0x2069,
    ];
    ranges
        .into_iter()
        .flatten()
        .map(|code| char::from_u32(code).unwrap())
        .collect()
}

/// Case 53 (5.4): `S`, one character at a time.
#[test]
fn safe_text_escapes_the_unsafe_characters_and_no_other() {
    assert_eq!(unsafe_characters().len(), 76);

    for code in 0x0..=0x9f_u32 {
        let character = char::from_u32(code).unwrap();
        let expected = match code {
            0x0a => "\\n".to_owned(),
            0x0d => "\\r".to_owned(),
            0x09 => "\\t".to_owned(),
            0x00..=0x1f | 0x7f..=0x9f => format!("\\u{{{code:x}}}"),
            _ => character.to_string(),
        };
        assert_eq!(safe_text(&character.to_string()), expected, "U+{code:04X}");
    }
    // The escapes as literals: lower-case digits, no leading zeros.
    assert_eq!(safe_text("\u{0}"), "\\u{0}");
    assert_eq!(safe_text("\u{1b}"), "\\u{1b}");
    assert_eq!(safe_text("\u{7f}"), "\\u{7f}");
    assert_eq!(safe_text("\u{9f}"), "\\u{9f}");
    assert_eq!(safe_text("\u{2028}\u{2029}"), "\\u{2028}\\u{2029}");
    assert_eq!(
        safe_text("\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}"),
        "\\u{202a}\\u{202b}\\u{202c}\\u{202d}\\u{202e}"
    );
    assert_eq!(
        safe_text("\u{2066}\u{2067}\u{2068}\u{2069}"),
        "\\u{2066}\\u{2067}\\u{2068}\\u{2069}"
    );

    // The neighbours of the unsafe ranges stay, and so does everything else.
    for stays in [
        "\u{7e}",
        "\u{a0}",
        "\u{2027}",
        "\u{202f}",
        "\u{2065}",
        "\u{206a}",
        "\\",
        "\\n",
        "\"",
        "'",
        "\u{1d11e}",
        "é = ü",
        "",
    ] {
        assert_eq!(safe_text(stays), stays);
    }
    assert_eq!(
        safe_text("a\nb\\\u{1b}[0m\u{1d11e}"),
        "a\\nb\\\\u{1b}[0m\u{1d11e}"
    );
}

/// Case 54 (5.4, G4): `J`.
#[test]
fn the_json_line_holds_no_unsafe_character_and_reads_back() {
    let every: String = unsafe_characters().into_iter().collect();
    let value = SpaceVarsResponse {
        space: team(),
        vars: BTreeMap::from([
            (VarName::new("EVERY").unwrap(), format!("a{every}b")),
            (
                VarName::new("PLAIN").unwrap(),
                "a \\ \"b\" é \u{1d11e}".to_owned(),
            ),
        ]),
    };
    let line = json_line::<SpaceVarsRequest>(&value).unwrap();
    assert!(line.ends_with('\n'));
    let before = &line[..line.len() - 1];
    for character in unsafe_characters() {
        assert!(
            !before.contains(character),
            "U+{:04X} is in the line",
            u32::from(character)
        );
    }
    assert_eq!(
        serde_json::from_str::<SpaceVarsResponse>(before).unwrap(),
        value
    );
    // What `serde_json` does not escape is written with four lower-case digits.
    assert!(before.contains("\\u007f\\u0080"));
    assert!(before.contains("\\u009f\\u2028\\u2029\\u202a"));
    assert!(before.contains("\\u202e\\u2066"));
    assert!(before.contains("\\u2069b"));

    let one = SpaceVarsResponse {
        space: team(),
        vars: BTreeMap::from([(VarName::new("ONE").unwrap(), "\u{7f}\u{202e}".to_owned())]),
    };
    assert_eq!(
        json_line::<SpaceVarsRequest>(&one).unwrap(),
        "{\"space\":\"team\",\"vars\":{\"ONE\":\"\\u007f\\u202e\"}}\n"
    );

    // A value without an unsafe character is the text of `serde_json` and a line feed.
    let plain = SpaceVarsResponse {
        space: team(),
        vars: BTreeMap::from([(
            VarName::new("PLAIN").unwrap(),
            "a \\ \"b\" é \u{1d11e} \u{a0}".to_owned(),
        )]),
    };
    assert_eq!(
        json_line::<SpaceVarsRequest>(&plain).unwrap(),
        format!("{}\n", serde_json::to_string(&plain).unwrap())
    );
}

fn rows(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

/// Case 55 (5.4): the table.
#[test]
fn a_table_counts_characters_and_ends_no_line_with_a_space() {
    // `é` is two bytes and one character; U+1D11E is four bytes and one character. Counted in
    // bytes the first column would be 20 wide and not 5.
    let mut text = String::new();
    table(
        &mut text,
        &["NAME", "V", "LAST"],
        &rows(&[
            &["é", "1", "x"],
            &[
                "\u{1d11e}\u{1d11e}\u{1d11e}\u{1d11e}\u{1d11e}",
                "22",
                "long cell",
            ],
        ]),
    );
    assert_eq!(
        text,
        "NAME   V   LAST\n\
         é      1   x\n\
         \u{1d11e}\u{1d11e}\u{1d11e}\u{1d11e}\u{1d11e}  22  long cell\n"
    );
    for line in text.lines() {
        assert!(!line.ends_with(' '), "{line:?}");
    }

    // The header can be the widest cell of its column.
    let mut text = String::new();
    table(&mut text, &["MANAGED BY", "X"], &rows(&[&["api", "y"]]));
    assert_eq!(text, "MANAGED BY  X\napi         y\n");

    // One column: the cells alone.
    let mut text = String::new();
    table(&mut text, &["H"], &rows(&[&["a"], &["bbb"]]));
    assert_eq!(text, "H\na\nbbb\n");

    // No rows: nothing, and what was there stays.
    let mut text = String::from("before\n");
    table(&mut text, &["SPACE", "POOL"], &[]);
    assert_eq!(text, "before\n");
}

/// Case 56 (G5): a writer that refuses every write.
#[tokio::test(flavor = "local")]
async fn a_writer_that_fails_gives_the_output_error_of_every_command() {
    for body in [REJECTED, NO_ENTRIES] {
        let served = start(Rc::new(canned(body))).await;
        for json in [false, true] {
            for (name, result, out) in five::<Refusing>(&served.client(), json).await {
                let what = format!("{name}, json {json}, reload {body}");
                // Also a reload with a rejected entry: `Output`, and not `Rejected`.
                match result {
                    Err(error @ CliError::Output(_)) => assert_eq!(
                        chain(&error),
                        "cannot write the output: the writer of the test refuses",
                        "{what}"
                    ),
                    other => panic!("{what}: expected Output, found {other:?}"),
                }
                assert_eq!(out.asked, 1, "{what}");
            }
        }
        served.stop().await;
    }
}

/// Case 56 (G2): a writer that counts.
#[tokio::test(flavor = "local")]
async fn every_command_writes_once_or_not_at_all() {
    let run_id = run_response().run.run_id;

    // Every command has something to say: exactly one write each, with and without `--json`.
    let served = start(Rc::new(canned(REJECTED))).await;
    for json in [false, true] {
        for (name, result, out) in five::<Counting>(&served.client(), json).await {
            let what = format!("{name}, json {json}");
            let text = String::from_utf8(out.bytes).unwrap();
            assert_eq!(out.writes, 1, "{what}: {text:?}");
            assert!(text.ends_with('\n'), "{what}");
            match (name, result) {
                ("reload", Err(CliError::Rejected { rejected, entries })) => {
                    assert_eq!((rejected, entries), (1, 2));
                }
                ("reload", other) => panic!("{what}: expected Rejected, found {other:?}"),
                (_, result) => result.unwrap(),
            }
            let expected = match (name, json) {
                ("reload", false) => REJECTED_TEXT.to_owned(),
                ("reload", true) => format!("{REJECTED}\n"),
                ("status", true) => format!("{STATUS}\n"),
                ("secrets", false) => "KEY_A\nKEY_B\n".to_owned(),
                ("secrets", true) => format!("{SECRETS}\n"),
                ("vars", false) => "REGION=eu\n".to_owned(),
                ("vars", true) => format!("{VARS}\n"),
                ("run", false) => format!("{run_id}\n"),
                ("run", true) => {
                    format!("{}\n", serde_json::to_string(&run_response()).unwrap())
                }
                _ => continue,
            };
            assert_eq!(text, expected, "{what}");
        }
    }
    served.stop().await;

    // A reload without entries asks the status and still writes once; empty lists of secrets
    // and of variables write nothing for a person.
    let dispatch = Rc::new(
        canned(NO_ENTRIES)
            .answer("secret_names", 200, NO_SECRETS)
            .answer("space_vars", 200, NO_VARS),
    );
    let served = start(Rc::clone(&dispatch)).await;
    for (name, result, out) in five::<Counting>(&served.client(), false).await {
        result.unwrap();
        let expected = match name {
            "secrets" | "vars" => 0,
            _ => 1,
        };
        assert_eq!(out.writes, expected, "{name}");
        assert_eq!(out.bytes.is_empty(), expected == 0, "{name}");
    }
    assert_eq!(
        dispatch.names(),
        [
            "daemon_status",
            "daemon_reload",
            "daemon_status",
            "secret_names",
            "space_vars",
            "run_start"
        ]
    );
    served.stop().await;

    // A command that fails has written nothing, with and without `--json`.
    let dispatch = Rc::new(Canned::default().answer("daemon_status", 200, STATUS));
    let served = start(Rc::clone(&dispatch)).await;
    for json in [false, true] {
        for (name, result, out) in five::<Counting>(&served.client(), json).await {
            if name == "status" {
                result.unwrap();
                continue;
            }
            let error = result.unwrap_err();
            assert!(matches!(error, CliError::Client(_)), "{name}: {error:?}");
            assert_eq!(chain(&error), "nothing is canned for the command");
            assert_eq!((out.writes, out.bytes.len()), (0, 0), "{name}");
        }
    }
    // `internal` is no code that a version explains: the version was never asked.
    assert_eq!(
        dispatch.names(),
        [
            "daemon_status",
            "daemon_reload",
            "secret_names",
            "space_vars",
            "run_start",
            "daemon_status",
            "daemon_reload",
            "secret_names",
            "space_vars",
            "run_start"
        ]
    );
    served.stop().await;
}

/// Case 57 (V1): `Client::daemon_version`.
#[tokio::test(flavor = "local")]
async fn daemon_version_reads_the_version_of_a_200_answer_and_nothing_else() {
    let other =
        r#"{"version":"9.9.9-other","steps":"not what this pero reads","added_later":true}"#;
    let cases: [(u16, &str, Option<&str>); 8] = [
        (200, other, Some("9.9.9-other")),
        (200, STATUS, Some("0.9.0-test")),
        (200, r#"["9.9.9-other"]"#, None),
        (200, r#"{"steps":{}}"#, None),
        (200, r#"{"version":"1.0.0","version":"2.0.0"}"#, None),
        (200, r#"{"version":7}"#, None),
        // Another status, with a body that names a version: an error is no status answer.
        (500, other, None),
        (404, r#"{"version":"9.9.9-other"}"#, None),
    ];
    for (status, body, expected) in cases {
        let dispatch = Rc::new(Canned::default().answer("daemon_status", status, body));
        let served = start(Rc::clone(&dispatch)).await;
        let version = bounded(
            "the version of the daemon",
            served.client().daemon_version(),
        )
        .await;
        assert_eq!(version.as_deref(), expected, "{status} {body}");
        // One request, `daemon_status`, with an empty object.
        let calls = dispatch.calls.borrow().clone();
        assert_eq!(
            calls,
            [("daemon_status", b"{}".to_vec())],
            "{status} {body}"
        );
        served.stop().await;
    }

    // Nothing serves the socket: no version, and no error.
    let temp = tempfile::tempdir().unwrap();
    let client = Client::new(temp.path().join("nobody.sock"));
    let version = bounded("the version of no daemon", client.daemon_version()).await;
    assert_eq!(version, None);
}

/// V3 and V4, at the level of the unit: the same version is told from another one as a text.
#[tokio::test(flavor = "local")]
async fn an_unreadable_answer_names_another_version_only_when_the_daemon_has_one() {
    let unreadable = r#"{"space":"team","secrets":[],"added_later":true}"#;
    let same = format!(
        r#"{{"version":"{VERSION}","steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#
    );
    let args = || SecretsArgs {
        space: team(),
        output: OutputArgs::default(),
    };

    let dispatch = Rc::new(
        Canned::default()
            .answer("secret_names", 200, unreadable)
            .answer("daemon_status", 200, same),
    );
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    let error = bounded("the command", secrets(args(), &served.client(), &mut out))
        .await
        .unwrap_err();
    assert!(matches!(error, CliError::Unreadable { .. }), "{error:?}");
    // No source: the text of the cause stands once in the line.
    assert!(std::error::Error::source(&error).is_none());
    let line = chain(&error);
    assert!(line.starts_with("the answer of secret_names with the status 200 is not valid: "));
    assert_eq!(line.matches("added_later").count(), 1, "{line}");
    assert_eq!(dispatch.names(), ["secret_names", "daemon_status"]);
    assert_eq!(out.writes, 0);
    served.stop().await;

    let dispatch = Rc::new(
        Canned::default()
            .answer("secret_names", 200, unreadable)
            .answer("daemon_status", 200, r#"{"version":"9.9.9-other"}"#),
    );
    let served = start(Rc::clone(&dispatch)).await;
    let mut out = Counting::default();
    let error = bounded("the command", secrets(args(), &served.client(), &mut out))
        .await
        .unwrap_err();
    match &error {
        CliError::OtherVersion { daemon, client, .. } => {
            assert_eq!((daemon.as_str(), *client), ("9.9.9-other", VERSION));
        }
        other => panic!("expected OtherVersion, found {other:?}"),
    }
    assert!(std::error::Error::source(&error).is_none());
    let line = chain(&error);
    assert!(line.ends_with(&format!(
        ": the daemon has the version 9.9.9-other and this pero has the version {VERSION}, so the daemon has to be restarted"
    )));
    assert_eq!(line.matches("added_later").count(), 1, "{line}");
    assert_eq!(dispatch.names(), ["secret_names", "daemon_status"]);
    assert_eq!(out.writes, 0);
    served.stop().await;
}

// The tests below close finding P2-1 of code review 1: each holds one statement that a seeded
// fault of that review broke without failing a test.

/// 5.1: `VERSION` is the version of the package, the text that a daemon of the same build
/// names. Every other test takes the constant itself and so passes with any text.
#[test]
fn the_version_of_the_client_is_the_version_of_the_package() {
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    assert!(!VERSION.is_empty());
}

/// V3: the two versions are compared as whole texts. A version that only starts with the
/// version of this pero, or that is only its start, is another version.
#[tokio::test(flavor = "local")]
async fn a_version_that_differs_only_at_its_end_is_another_version() {
    let unreadable = r#"{"space":"team","secrets":[],"added_later":true}"#;
    let longer = format!("{VERSION}0");
    let shorter = VERSION[..VERSION.len() - 1].to_owned();
    for other in [longer, shorter] {
        let status = format!(
            r#"{{"version":"{other}","steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#
        );
        let dispatch = Rc::new(
            Canned::default()
                .answer("secret_names", 200, unreadable)
                .answer("daemon_status", 200, status),
        );
        let served = start(Rc::clone(&dispatch)).await;
        let args = SecretsArgs {
            space: team(),
            output: OutputArgs::default(),
        };
        let mut out = Counting::default();
        let error = bounded("the command", secrets(args, &served.client(), &mut out))
            .await
            .unwrap_err();
        match &error {
            CliError::OtherVersion { daemon, client, .. } => {
                assert_eq!((daemon.as_str(), *client), (other.as_str(), VERSION));
            }
            found => panic!("the daemon names {other:?}: expected OtherVersion, found {found:?}"),
        }
        assert!(chain(&error).ends_with(&format!(
            ": the daemon has the version {other} and this pero has the version {VERSION}, so the daemon has to be restarted"
        )));
        assert_eq!(out.writes, 0);
        served.stop().await;
    }
}

/// 5.5, parts 4 and 5: the rows of both tables are in the order of the answer, not of the
/// names, and the second table has one row for each pool of each space, the pools of a space
/// in the order of their names.
#[tokio::test(flavor = "local")]
async fn the_status_keeps_the_order_of_the_answer_and_writes_the_pools_of_every_space() {
    // `zeta` stands before `alpha`: an answer that `DaemonStatus::new` would not build. Both
    // spaces have pools.
    let body = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":2,"waiting":1},"spaces":[{"space":"zeta","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{"io":{"limit":4,"running":0,"waiting":2}}},{"space":"alpha","level":"reader","managed_by":"api","parent":"zeta","timezone":"Europe/Berlin","schedules_on":false,"pools":{"db":{"limit":2,"running":1,"waiting":3},"cpu":{"limit":1,"running":0,"waiting":0}}}]}"#;
    let served = start(Rc::new(Canned::default().answer(
        "daemon_status",
        200,
        body,
    )))
    .await;
    let mut out = Counting::default();
    bounded(
        "the command status",
        status(StatusArgs::default(), &served.client(), &mut out),
    )
    .await
    .unwrap();
    assert_eq!(out.writes, 1);
    assert_eq!(
        String::from_utf8(out.bytes).unwrap(),
        "daemon version 0.9.0-test\n\
         steps: limit 8, running 2, waiting 1\n\
         \n\
         SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE       SCHEDULES\n\
         zeta   member  folder      -       UTC            on\n\
         alpha  reader  api         zeta    Europe/Berlin  off\n\
         \n\
         SPACE  POOL  LIMIT  RUNNING  WAITING\n\
         zeta   io    4      0        2\n\
         alpha  cpu   1      0        0\n\
         alpha  db    2      1        3\n"
    );
    served.stop().await;
}

/// 5.7 and RL5: an administrator of a folder-managed space counts for `R` as a member does.
#[tokio::test(flavor = "local")]
async fn a_reload_without_entries_by_an_administrator_says_that_nothing_changed() {
    // In `STATUS` the one folder-managed space is `team`, and the caller is its administrator.
    for named in [None, Some(team())] {
        let dispatch = Rc::new(canned(NO_ENTRIES));
        let served = start(Rc::clone(&dispatch)).await;
        let args = ReloadArgs {
            space: named.clone(),
            output: OutputArgs::default(),
        };
        let mut out = Counting::default();
        bounded(
            "the command reload",
            reload(args, &served.client(), &mut out),
        )
        .await
        .unwrap();
        assert_eq!(
            String::from_utf8(out.bytes).unwrap(),
            "nothing changed: every workflow file of the reloaded spaces is accepted as it is\n",
            "named: {named:?}"
        );
        assert_eq!(out.writes, 1);
        assert_eq!(dispatch.names(), ["daemon_reload", "daemon_status"]);
        served.stop().await;
    }
}

/// 5.7, part 4, last sentence: only a rejected entry that names a workflow and has no version
/// says `no accepted version`. An accepted or a removed entry of that form, which no daemon
/// gives, has the workflow alone as its tail.
#[tokio::test(flavor = "local")]
async fn only_a_rejected_entry_says_that_it_has_no_accepted_version() {
    let body = r#"{"files":[{"space":"team","file":"/srv/a.yaml","workflow":"a","outcome":"accepted","findings":[]},{"space":"team","file":"/srv/b.yaml","workflow":"b","outcome":"removed","findings":[]},{"space":"team","file":"/srv/c.yaml","workflow":"c","outcome":"rejected","findings":[]}]}"#;
    let served = start(Rc::new(canned(body))).await;
    let mut out = Counting::default();
    let result = bounded(
        "the command reload",
        reload(ReloadArgs::default(), &served.client(), &mut out),
    )
    .await;
    match result {
        Err(CliError::Rejected { rejected, entries }) => assert_eq!((rejected, entries), (1, 3)),
        other => panic!("expected Rejected, found {other:?}"),
    }
    assert_eq!(
        String::from_utf8(out.bytes).unwrap(),
        "accepted  team  /srv/a.yaml  workflow a\n\
         removed   team  /srv/b.yaml  workflow b\n\
         rejected  team  /srv/c.yaml  workflow c, no accepted version\n\
         1 accepted, 1 rejected, 1 removed\n"
    );
    served.stop().await;
}
