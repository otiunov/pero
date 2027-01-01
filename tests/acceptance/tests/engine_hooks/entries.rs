//! One entry: its settings, a start that fails, and a working directory below the source of
//! the workflow. The cases 5 to 7 (specification, 5.2, 5.3 and 5.8).

use std::path::Path;

use pero_contracts::state::{RunStatus, StateFile, StepStatus};
use pero_contracts::workflow::SecretName;
use pero_contracts::{Duration, SpaceName};

use crate::kit::{
    Bench, RESERVED_HOOK, SET, SRC, TOKEN_202, assert_start_failed, one_attempt, sequence, started,
};
use crate::support::{
    Event, Fixture, assert_status, demo, ended, exited, holds, secret_name, start,
};

/// The `fetch` events: the space and the names of every call of the provider.
fn fetches(b: &Bench) -> Vec<(SpaceName, Vec<SecretName>)> {
    b.fx.events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Fetch { space, names, .. } => Some((space, names)),
            _ => None,
        })
        .collect()
}

/// Fails if the text is in a document of a write of the run, in the `Debug` text of a
/// `StepLaunch`, or in a file below the data root.
fn assert_nowhere(b: &Bench, secret: &str) {
    let mut writes = 0;
    for event in b.fx.events() {
        let document = match &event {
            Event::Create { new, .. } => {
                let mut bytes = new.state.to_json().expect("a run state can be written");
                bytes.extend(new.context.to_json().expect("a context can be written"));
                for step in &new.steps {
                    bytes.extend(step.to_json().expect("a step state can be written"));
                }
                bytes
            }
            Event::Run { state, .. } => state.to_json().expect("a run state can be written"),
            Event::Step { state, .. } => state.to_json().expect("a step state can be written"),
            Event::Start { launch, .. } => {
                let debug = format!("{launch:?}");
                assert!(
                    !debug.contains(secret),
                    "the Debug text of a launch: {debug}"
                );
                continue;
            }
            _ => continue,
        };
        writes += 1;
        assert!(
            !holds(&document, secret.as_bytes()),
            "the document of the write {:?} holds the secret value",
            event.name()
        );
    }
    assert!(writes > 0);
    for (name, content) in b.fx.data_tree() {
        assert!(!name.contains(secret), "the name of {name}");
        if let Some(bytes) = &content {
            assert!(!holds(bytes, secret.as_bytes()), "the file {name}");
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_the_settings_of_an_entry() {
    let b = Bench::new(SET).await;
    let jobs = b.fx.folder("apps/jobs");
    b.fx.provider.set(&[("TOKEN", TOKEN_202)]);

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.launched_now("on_success.0").await;
    b.end("on_success.0", 6, exited(0));
    b.launched_now("on_success.1").await;
    b.end("on_success.1", 7, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    let k = "on_success.0";
    let env = b.henv(k, "success", "");
    let launch = b.launch(k);
    assert_eq!(launch.command, "echo ok");
    assert_eq!(launch.workdir, jobs);
    assert_eq!(launch.timeout, Some(Duration::from_secs(90)));
    assert_eq!(launch.grace, Duration::from_secs(60));
    let mut with_secret = env.clone();
    with_secret.insert("TOKEN".to_owned(), TOKEN_202.to_owned());
    assert_eq!(launch.env, with_secret);
    assert_eq!(launch.mask, vec![TOKEN_202.to_owned()]);

    // One fetch, for the space of the run, as the last check before the `running` write.
    assert_eq!(fetches(&b), vec![(demo(), vec![secret_name("TOKEN")])]);
    let fetch = b.fx.index("fetch");
    assert!(b.fx.index("on_success.0 waiting") < fetch);
    assert!(fetch < b.fx.index("on_success.0 running"));

    // The invocation holds the environment without the secret, in every write.
    let writes = b.writes(k);
    assert_eq!(writes.len(), 4, "{:?}", b.fx.names());
    for state in &writes[1..] {
        let invocation = state
            .invocation
            .as_ref()
            .expect("every state of the entry after the first has an invocation");
        assert_eq!(invocation.workdir, jobs);
        assert_eq!(invocation.env, env);
        assert!(!invocation.env.contains_key("TOKEN"));
    }
    assert_eq!(writes[0].invocation, None);

    let second = b.launch("on_success.1");
    assert_eq!(second.command, "echo ok2");
    assert_eq!(second.timeout, Some(Duration::from_secs(60)));
    assert_eq!(second.workdir, b.apps());
    assert_eq!(second.mask, Vec::<String>::new());
    assert_eq!(second.env, b.henv("on_success.1", "success", ""));

    assert_nowhere(&b, TOKEN_202);
}

/// What the rows of case 6 share: `a` ends with code 0 at T0 + 5 s, `on_success.1` ends with
/// code 0 at T0 + 6 s, the run succeeds, the events of `on_success.0` between `a success`
/// and the quartet of `on_success.1` are `between`, and `on_success.0` is a start failure.
async fn an_entry_that_cannot_start(b: &Bench, between: &[&str]) {
    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.launched_now("on_success.1").await;
    b.end("on_success.1", 6, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    let mut expected = sequence(between);
    expected.extend(sequence(&[
        "*on_success.1",
        "on_success.1 success",
        "run success",
    ]));
    assert_eq!(b.after("a success"), expected);
    assert_start_failed(&b.stored("on_success.0").await, 5);
    let second = b.stored("on_success.1").await;
    assert_eq!(second.status, StepStatus::Success);
    assert_eq!(one_attempt(&second).exit_code, Some(0));
}

/// The first three rows of case 6: the launcher was never called for `on_success.0`, and no
/// state `running` was written for it.
fn assert_never_launched(b: &Bench) {
    assert_eq!(b.launched_entries(), ["on_success.1"]);
    assert_eq!(b.fx.count("on_success.0 running"), 0);
    for state in b.writes("on_success.0") {
        assert_eq!(state.invocation, None, "{state:?}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_06_row_1_no_working_directory() {
    let b = Bench::new(SET).await;
    b.fx.provider.set(&[("TOKEN", TOKEN_202)]);

    an_entry_that_cannot_start(&b, &["on_success.0 waiting", "on_success.0 failed"]).await;

    assert_eq!(b.fx.count("fetch"), 0);
    assert_never_launched(&b);
    assert_eq!(b.stored("on_success.0").await.invocation, None);
    assert!(
        !Path::new(&b.out("on_success.0")).is_dir(),
        "the output folder of on_success.0 is a folder"
    );
}

#[tokio::test(flavor = "local")]
async fn case_06_row_2_the_provider_refuses() {
    let b = Bench::new(SET).await;
    b.fx.folder("apps/jobs");
    b.fx.provider.refuse();

    an_entry_that_cannot_start(
        &b,
        &["on_success.0 waiting", "fetch", "on_success.0 failed"],
    )
    .await;

    assert_never_launched(&b);
    assert_eq!(b.stored("on_success.0").await.invocation, None);
}

#[tokio::test(flavor = "local")]
async fn case_06_row_3_a_reserved_secret_name() {
    let b = Bench::new(RESERVED_HOOK).await;

    an_entry_that_cannot_start(&b, &["on_success.0 waiting", "on_success.0 failed"]).await;

    assert_eq!(b.fx.count("fetch"), 0);
    assert_never_launched(&b);
    let state = b.stored("on_success.0").await;
    let detail = one_attempt(&state).detail.clone().unwrap_or_default();
    assert!(detail.contains("PERO_X"), "{detail}");
}

#[tokio::test(flavor = "local")]
async fn case_06_row_4_the_launcher_refuses() {
    let b = Bench::new(SET).await;
    let jobs = b.fx.folder("apps/jobs");
    b.fx.provider.set(&[("TOKEN", TOKEN_202)]);
    b.fx.launcher.refuse("on_success.0");

    an_entry_that_cannot_start(
        &b,
        &[
            "on_success.0 waiting",
            "fetch",
            "on_success.0 running",
            "start on_success.0",
            "on_success.0 failed",
        ],
    )
    .await;

    let state = b.stored("on_success.0").await;
    let invocation = state
        .invocation
        .as_ref()
        .expect("the invocation of the running write stays");
    assert_eq!(invocation.command, "echo ok");
    assert_eq!(invocation.workdir, jobs);
    assert_eq!(invocation.env, b.henv("on_success.0", "success", ""));
    assert_eq!(one_attempt(&state).process, None);
    assert_eq!(b.launched_entries(), ["on_success.0", "on_success.1"]);
    assert_nowhere(&b, TOKEN_202);
}

#[tokio::test(flavor = "local")]
async fn case_07_a_working_directory_below_the_source_of_the_workflow() {
    let fx = Fixture::bare();
    let hooks = fx.folder("src/hooks");
    let source_root = format!("{}/src", fx.root);
    let b = Bench::accepted_in(fx, SRC, Some(&source_root)).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.launched_now("on_success.0").await;
    b.end("on_success.0", 6, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(b.launch("on_success.0").workdir, hooks);
    let stored = b.stored("on_success.0").await.invocation;
    assert_eq!(stored.map(|invocation| invocation.workdir), Some(hooks));
}

#[tokio::test(flavor = "local")]
async fn case_07_second_form_no_source_root() {
    let b = Bench::new(SRC).await;
    // The folder is there, so only the missing source root can fail the lookup.
    b.fx.folder("src/hooks");

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    assert_start_failed(&b.stored("on_success.0").await, 5);
    assert_eq!(b.launched_entries(), Vec::<String>::new());
    assert_eq!(b.fx.count("start on_success.0"), 0);
}
