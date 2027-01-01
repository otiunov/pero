//! Secrets and the environment of a step: the cases 45 to 51 (specification, 4.5, 5.4 and
//! 5.6).

use std::collections::BTreeMap;
use std::fs;
use std::io;

use pero_contracts::state::RunStatus;
use pero_contracts::workflow::{ParamName, ParamValue};
use pero_engine::{
    EngineSettings, StartRunError, StepStartError, base_environment, error_line, is_reserved,
    param_text, step_environment,
};

use crate::support::{
    API_KEY_VALUE, Event, Fixture, ONE, PARAMS, SECRET, TEXT, TOKEN_VALUE, assert_status, demo,
    ended, exited, holds, one_step_run, rid_ref, secret_name, start, started, w, wd,
};

/// A map of texts as a test writes it.
fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

/// `map` with more entries.
fn with(mut map: BTreeMap<String, String>, pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    for (name, value) in pairs {
        map.insert((*name).to_owned(), (*value).to_owned());
    }
    map
}

/// The JSON value that `serde_json` reads from this text.
fn json(text: &str) -> serde_json::Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text:?} is no JSON: {error}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_45_a_step_gets_its_secrets_and_nothing_else_holds_them() {
    let fx = Fixture::new(SECRET).await;
    fx.provider
        .set(&[("TOKEN", TOKEN_VALUE), ("API_KEY", API_KEY_VALUE)]);
    fx.provider.watch(&fx.step_files("a").output_dir);

    let run = started(&fx.engine(), start()).await;
    fx.launched("b").await;
    fx.end("a", 5, exited(0));
    fx.seen("a success").await;
    fx.end("b", 6, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    // One fetch, after the output folder of `a` exists and before `a running`.
    let fetches: Vec<Event> = fx
        .events()
        .into_iter()
        .filter(|event| matches!(event, Event::Fetch { .. }))
        .collect();
    let [
        Event::Fetch {
            space,
            names: asked,
            watched,
        },
    ] = fetches.as_slice()
    else {
        panic!("not one fetch: {:?}", fx.names());
    };
    assert_eq!(*space, demo());
    assert_eq!(*asked, vec![secret_name("TOKEN"), secret_name("API_KEY")]);
    assert_eq!(
        *watched,
        Some(true),
        "the output folder of a was no folder when the provider was called"
    );
    assert!(fx.index("fetch") < fx.index("a running"));

    let a = fx.launch("a");
    assert_eq!(
        a.env,
        with(
            fx.env("a"),
            &[("API_KEY", API_KEY_VALUE), ("TOKEN", TOKEN_VALUE)]
        )
    );
    assert_eq!(
        a.mask,
        vec![API_KEY_VALUE.to_owned(), TOKEN_VALUE.to_owned()]
    );
    let b = fx.launch("b");
    assert_eq!(b.env, fx.env("b"));
    assert_eq!(b.mask, Vec::<String>::new());

    // The invocation holds the environment without the secrets, in every write.
    for state in fx.step_writes("a") {
        let invocation = state
            .invocation
            .expect("every state of a has an invocation");
        assert_eq!(invocation.env, fx.env("a"));
    }
    let stored = fx.stored_step("a").await.invocation;
    assert_eq!(stored.map(|invocation| invocation.env), Some(fx.env("a")));

    let debug = format!("{a:?}");
    assert!(!debug.contains(TOKEN_VALUE), "{debug}");
    assert!(!debug.contains(API_KEY_VALUE), "{debug}");
    assert!(!debug.contains("echo a"), "{debug}");
    assert!(debug.contains("TOKEN"), "{debug}");
    assert!(debug.contains("API_KEY"), "{debug}");

    // No file below the data root holds either value.
    let tree = fx.data_tree();
    assert!(!tree.is_empty());
    for (name, content) in tree {
        for value in [TOKEN_VALUE, API_KEY_VALUE] {
            assert!(!name.contains(value), "the name of {name}");
            if let Some(bytes) = &content {
                assert!(!holds(bytes, value.as_bytes()), "the file {name}");
            }
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_46_a_step_without_secrets_does_not_ask() {
    let fx = Fixture::new(ONE).await;

    let answer = one_step_run(&fx, &fx.engine()).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(fx.count("fetch"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_47_variables_parameters_and_the_interval() {
    let fx = Fixture::with_space_file("[vars]\nREGION = \"eu\"\nBUCKET = \"main\"\n");
    fx.accept(PARAMS, None).await;
    let param = |name: &str| ParamName::new(name).expect("a parameter name");
    let limit: serde_json::Number = "2.5".parse().expect("a JSON number");
    let given = BTreeMap::from([
        (param("region"), ParamValue::String("us".to_owned())),
        (param("limit"), ParamValue::Number(limit)),
    ]);

    let _run = started(&fx.engine(), start().params(given)).await;
    fx.seen("start a").await;

    let context = fx.stored_context(&rid_ref()).await;
    assert_eq!(context.vars, map(&[("BUCKET", "main"), ("REGION", "eu")]));
    let expected = with(
        fx.env("a"),
        &[
            ("PERO_PARAM_FULL", "false"),
            ("PERO_PARAM_LIMIT", "2.5"),
            ("PERO_PARAM_REGION", "us"),
            ("PERO_VAR_BUCKET", "main"),
            ("PERO_VAR_REGION", "eu"),
        ],
    );
    assert_eq!(fx.launch("a").env, expected);
    let (held, _) = fx.at_launch("a");
    let invocation = held.and_then(|state| state.invocation);
    assert_eq!(
        invocation.map(|invocation| invocation.env),
        Some(expected.clone())
    );
    assert_eq!(
        step_environment(
            "/usr/bin:/bin",
            &context,
            &fx.run_files(),
            &fx.step_files("a")
        ),
        expected
    );
}

#[tokio::test(flavor = "local")]
async fn case_48_an_empty_path() {
    let fx = Fixture::new(ONE).await;
    let engine = fx.engine_with(EngineSettings::new("", "testhost"));

    let _run = started(&engine, start()).await;
    fx.seen("start a").await;

    let launch = fx.launch("a");
    assert_eq!(launch.env.get("PATH").map(String::as_str), Some(""));
    assert_eq!(launch.env, with(fx.env("a"), &[("PATH", "")]));
}

#[tokio::test(flavor = "local")]
async fn case_49_the_functions_of_the_environment() {
    assert_eq!(
        base_environment("/bin", &map(&[("A", "1"), ("B_2", "")])),
        map(&[("PATH", "/bin"), ("PERO_VAR_A", "1"), ("PERO_VAR_B_2", "")])
    );

    for (value, text) in [
        (r#""eu""#, "eu"),
        (r#""a b\"c""#, "a b\"c"),
        (r#""""#, ""),
        ("3", "3"),
        ("2.5", "2.5"),
        ("true", "true"),
        ("false", "false"),
        ("null", "null"),
        ("1e3", "1000.0"),
        ("1000", "1000"),
    ] {
        assert_eq!(param_text(&json(value)), text, "the JSON value {value}");
    }

    for name in ["PATH", "PERO_", "PERO_RUN_ID", "PERO_X"] {
        assert!(is_reserved(name), "{name}");
    }
    for name in ["PATHS", "MY_PATH", "PERO", "XPERO_A", "TOKEN"] {
        assert!(!is_reserved(name), "{name}");
    }

    let taken = StartRunError::IdsTaken {
        space: demo(),
        workflow: w(),
        tried: 16,
    };
    assert_eq!(
        error_line(&taken),
        "no free run id for the workflow w of the space demo after 16 tries"
    );
    let output = StepStartError::OutputDir {
        path: "/x".to_owned(),
        source: io::Error::other("first\tsecond"),
    };
    assert_eq!(
        error_line(&output),
        "cannot create the output folder /x: first\u{fffd}second"
    );
}

#[tokio::test(flavor = "local")]
async fn case_50_a_command_text_is_passed_as_it_is() {
    let fx = Fixture::new(TEXT).await;

    let _run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;

    let command = "printf 'a\tb'; echo ü";
    assert_eq!(fx.launch("a").command, command);
    let (held, _) = fx.at_launch("a");
    let invocation = held.and_then(|state| state.invocation);
    assert_eq!(
        invocation.map(|invocation| invocation.command),
        Some(command.to_owned())
    );
}

#[tokio::test(flavor = "local")]
async fn case_51_a_source_root_with_a_control_character() {
    let fx = Fixture::bare();
    let root = format!("{}/cl\u{1b}one", fx.root);
    if let Err(error) = fs::create_dir_all(format!("{root}/s")) {
        panic!(
            "case 51 cannot run: the file system refuses a folder whose name holds the control character U+001B: {error}"
        );
    }
    fx.accept(&wd("./s"), Some(&root)).await;

    let _run = started(&fx.engine(), start()).await;
    fx.launched("a").await;

    let launch = fx.launch("a");
    assert_eq!(launch.workdir, format!("{root}/s"));
    let stored = fx.stored_step("a").await.invocation;
    assert_eq!(
        stored.map(|invocation| invocation.workdir),
        Some(format!("{root}/s"))
    );
    assert_eq!(fx.stored_context(&rid_ref()).await.source_root, Some(root));
    let marker = format!("{}/cl", fx.root);
    for (name, value) in &launch.env {
        assert!(!value.contains(&marker), "the variable {name}");
    }
}
