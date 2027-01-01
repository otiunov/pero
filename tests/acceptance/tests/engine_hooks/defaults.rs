//! The list of a notification, with the default commands of the space: the cases 21 to 23
//! (specification, 5.6 and NF3).

use pero_contracts::Duration;
use pero_contracts::state::{RunStatus, StateFile};

use crate::kit::{
    Bench, HOOK_TOKEN_202, MUTE, NOTE, REPLACE, SPACE_N, SPACE_S, assert_look_back,
    assert_start_failed, started,
};
use crate::support::{
    Event, Fixture, ONE, assert_status, demo, ended, exited, holds, rid_ref, secret_name, start,
};

#[tokio::test(flavor = "local")]
async fn case_21_the_default_commands_of_the_space_extend_the_list() {
    let b = Bench::with_space_file(SPACE_N, NOTE).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    let answer = b.run_out(run, &[]).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(b.launched_entries(), ["notify_failed.0", "notify_failed.1"]);
    let own = b.launch("notify_failed.0");
    assert_eq!(own.command, "echo nf");
    assert_eq!(own.timeout, Some(Duration::from_secs(60)));
    let default = b.launch("notify_failed.1");
    assert_eq!(default.command, "echo df");
    assert_eq!(default.timeout, Some(Duration::from_secs(30)));
    for launch in [&own, &default] {
        assert_eq!(launch.grace, Duration::from_secs(60), "{}", launch.step);
        assert_eq!(launch.workdir, b.apps(), "{}", launch.step);
        assert_eq!(
            launch.env.get("PERO_EVENT").map(String::as_str),
            Some("notify_failed"),
            "{}",
            launch.step
        );
    }
    assert_eq!(own.env, b.henv("notify_failed.0", "failed", "a"));
    assert_eq!(default.env, b.henv("notify_failed.1", "failed", "a"));
}

#[tokio::test(flavor = "local")]
async fn case_21_second_form_the_default_recovered_command_follows_that_of_the_workflow() {
    let b = Bench::with_space_file(SPACE_N, NOTE).await;
    b.earlier(3600, RunStatus::Failed).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    let answer = b.run_out(run, &[]).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(
        b.launched_entries(),
        ["notify_recovered.0", "notify_recovered.1"]
    );
    let own = b.launch("notify_recovered.0");
    assert_eq!(own.command, "echo nr");
    assert_eq!(own.timeout, Some(Duration::from_secs(60)));
    let default = b.launch("notify_recovered.1");
    assert_eq!(default.command, "echo dr");
    assert_eq!(default.timeout, Some(Duration::from_secs(30)));
    assert_eq!(default.env, b.henv("notify_recovered.1", "success", ""));
}

/// A row of case 22: the space file SPACE_N, the recording history, this workflow and,
/// where the row has one, the earlier run `P(3600, failed)`; `a` ends with this code and
/// every entry that is launched ends with code 0. Returns the bench for what the row
/// expects of its launches; the entries that were launched and the number of queries are
/// compared here.
async fn a_list(body: &str, earlier: bool, code: i32, launched: &[&str], queries: usize) -> Bench {
    let b = Bench::with_space_file(SPACE_N, body).await;
    if earlier {
        b.earlier(3600, RunStatus::Failed).await;
    }

    let run = started(&b.engine_recording(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(code));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    let status = if code == 0 {
        RunStatus::Success
    } else {
        RunStatus::Failed
    };
    assert_status(answer, status);
    assert_eq!(b.launched_entries(), launched);
    assert_eq!(
        assert_look_back(&b.history, &rid_ref()),
        queries,
        "the number of queries"
    );
    b
}

#[tokio::test(flavor = "local")]
async fn case_22_row_1_replaced_a_failure_runs_the_command_of_the_workflow_alone() {
    let b = a_list(REPLACE, false, 1, &["notify_failed.0"], 1).await;

    let launch = b.launch("notify_failed.0");
    assert_eq!(launch.command, "echo nf");
    assert_eq!(launch.timeout, Some(Duration::from_secs(60)));
    assert_eq!(b.stored_in(&rid_ref(), "notify_failed.1").await, None);
}

#[tokio::test(flavor = "local")]
async fn case_22_row_2_replaced_a_recovery_runs_nothing_and_reads_nothing() {
    a_list(REPLACE, true, 0, &[], 0).await;
}

#[tokio::test(flavor = "local")]
async fn case_22_row_3_muted_a_failure() {
    a_list(MUTE, false, 1, &[], 0).await;
}

#[tokio::test(flavor = "local")]
async fn case_22_row_4_muted_a_recovery() {
    a_list(MUTE, true, 0, &[], 0).await;
}

#[tokio::test(flavor = "local")]
async fn case_22_row_5_a_workflow_without_the_block_gets_the_default_command() {
    let b = a_list(ONE, false, 1, &["notify_failed.0"], 1).await;

    let launch = b.launch("notify_failed.0");
    assert_eq!(launch.command, "echo df");
    assert_eq!(launch.timeout, Some(Duration::from_secs(30)));
    assert_eq!(launch.workdir, b.apps());
}

#[tokio::test(flavor = "local")]
async fn case_22_row_6_a_workflow_without_the_block_that_succeeds_first() {
    a_list(ONE, false, 0, &[], 1).await;
}

#[tokio::test(flavor = "local")]
async fn case_23_a_default_command_runs_in_the_space_of_the_run() {
    let fx = Fixture::with_space_file(SPACE_S);
    let ops = fx.folder("src/ops");
    let source_root = format!("{}/src", fx.root);
    let b = Bench::accepted_in(fx, ONE, Some(&source_root)).await;
    b.fx.provider.set(&[("HOOK_TOKEN", HOOK_TOKEN_202)]);

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    b.launched_now("notify_failed.0").await;
    b.end("notify_failed.0", 6, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    let launch = b.launch("notify_failed.0");
    assert_eq!(launch.command, "echo df");
    assert_eq!(launch.workdir, ops);
    assert_eq!(launch.timeout, Some(Duration::from_secs(45)));
    let env = b.henv("notify_failed.0", "failed", "a");
    let mut with_secret = env.clone();
    with_secret.insert("HOOK_TOKEN".to_owned(), HOOK_TOKEN_202.to_owned());
    assert_eq!(launch.env, with_secret);
    assert_eq!(launch.mask, vec![HOOK_TOKEN_202.to_owned()]);

    // The provider was asked once, for the space of the run.
    let fetches: Vec<_> =
        b.fx.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Fetch { space, names, .. } => Some((space, names)),
                _ => None,
            })
            .collect();
    assert_eq!(fetches, vec![(demo(), vec![secret_name("HOOK_TOKEN")])]);

    // The value is in no document of a write.
    let mut writes = 0;
    for event in b.fx.events() {
        let document = match &event {
            Event::Run { state, .. } => state.to_json().expect("a run state can be written"),
            Event::Step { state, .. } => state.to_json().expect("a step state can be written"),
            _ => continue,
        };
        writes += 1;
        assert!(
            !holds(&document, HOOK_TOKEN_202.as_bytes()),
            "the document of the write {:?} holds the secret value",
            event.name()
        );
    }
    assert!(writes > 0);
    let stored = b.stored("notify_failed.0").await.invocation;
    assert_eq!(stored.map(|invocation| invocation.env), Some(env));
    for (name, content) in b.fx.data_tree() {
        if let Some(bytes) = &content {
            assert!(!holds(bytes, HOOK_TOKEN_202.as_bytes()), "the file {name}");
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_23_second_form_no_source_root() {
    let fx = Fixture::with_space_file(SPACE_S);
    // The folder is there, so only the missing source root can fail the lookup.
    fx.folder("src/ops");
    let b = Bench::accepted_in(fx, ONE, None).await;
    b.fx.provider.set(&[("HOOK_TOKEN", HOOK_TOKEN_202)]);

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_start_failed(&b.stored("notify_failed.0").await, 5);
    assert_eq!(b.launched_entries(), Vec::<String>::new());
    assert_eq!(b.fx.count("fetch"), 0);
}
