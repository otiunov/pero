//! The functions of the decision, of the list and of the environment: the cases 15 to 17
//! (specification, 4.3 to 4.6, NF2, NF4, NL2, NL3 and CV1).

use std::collections::BTreeMap;

use pero_acceptance::within;
use pero_contracts::Duration;
use pero_contracts::state::{CommandList, RunContext, RunStatus};
use pero_contracts::workflow::Hook;
use pero_engine::{
    Health, NOTIFY_LOOK_BACK, NoHistory, NotifyEvent, RunError, close_environment, notify_commands,
    notify_event, step_environment,
};
use pero_state::{ForeignEntries, HistoryStore, RunQuery, RunScope};

use crate::kit::{Bench, MUTE, NOTE, REPLACE, key_of};
use crate::support::{ONE, context, demo, rid_ref, step_id, w, workflow_of};

#[tokio::test(flavor = "local")]
async fn case_15_the_decision_and_what_stands_beside_it() {
    use Health::{Failing, Ok as Fine};

    // The six rows of NF4, and nothing else.
    assert_eq!(notify_event(None, Failing), Some(NotifyEvent::Failed));
    assert_eq!(notify_event(Some(Fine), Failing), Some(NotifyEvent::Failed));
    assert_eq!(
        notify_event(Some(Failing), Fine),
        Some(NotifyEvent::Recovered)
    );
    assert_eq!(notify_event(Some(Failing), Failing), None);
    assert_eq!(notify_event(Some(Fine), Fine), None);
    assert_eq!(notify_event(None, Fine), None);

    assert_eq!(Health::of(RunStatus::Success), Some(Fine));
    assert_eq!(Health::of(RunStatus::Failed), Some(Failing));
    assert_eq!(Health::of(RunStatus::NeedsAttention), Some(Failing));
    assert_eq!(Health::of(RunStatus::Queued), None);
    assert_eq!(Health::of(RunStatus::Running), None);
    assert_eq!(Health::of(RunStatus::Cancelled), None);

    assert_eq!(NotifyEvent::Failed.list(), CommandList::NotifyFailed);
    assert_eq!(NotifyEvent::Recovered.list(), CommandList::NotifyRecovered);
    assert_eq!(NOTIFY_LOOK_BACK, 16);

    // The history that knows no run answers a query of the form of HS1 with the empty page.
    let query = RunQuery {
        scope: RunScope::Workflow {
            space: demo(),
            workflow: w(),
        },
        active_only: false,
        after: Some(rid_ref()),
        limit: 1,
    };
    let page = match within("the answer of NoHistory", NoHistory.list_runs(&query)).await {
        Ok(page) => page,
        Err(error) => panic!("NoHistory answered with an error: {error:?}"),
    };
    assert_eq!(page.answer.runs, vec![]);
    assert_eq!(page.answer.next, None);
    assert!(!page.cut);
    assert!(page.unlisted.is_empty(), "{:?}", page.unlisted);
    assert_eq!(page.foreign, ForeignEntries::default());

    let unsettled = RunError::Unsettled {
        run: rid_ref(),
        step: key_of("on_success.0"),
    };
    assert_eq!(
        unsettled.to_string(),
        "the command on_success.0 of the run 2026-12-25T03-00-00Z_0007 left no result and its wrapper was not seen to end"
    );
}

/// A command with this text and this timeout, and nothing else.
fn hook(run: &str, timeout: Option<u64>) -> Hook {
    Hook {
        workdir: None,
        run: run.to_owned(),
        timeout: timeout.map(Duration::from_secs),
        secrets: Vec::new(),
    }
}

#[test]
fn case_16_notify_commands() {
    use NotifyEvent::{Failed, Recovered};

    let df = hook("echo df", Some(30));
    let dr = hook("echo dr", Some(30));
    // The entries of the workflow as `check_bytes` reads them: they name no timeout.
    let block = workflow_of(NOTE).notify.expect("NOTE has a notify block");
    let [nf] = block.failed.as_slice() else {
        panic!("NOTE has not one failed command: {block:?}");
    };
    let [nr] = block.recovered.as_slice() else {
        panic!("NOTE has not one recovered command: {block:?}");
    };
    assert_eq!(*nf, hook("echo nf", None));
    assert_eq!(*nr, hook("echo nr", None));

    // A row of the table: the workflow, the event, the defaults and the answer.
    let row = |name: &str, body: &str, event: NotifyEvent, defaults: &[&Hook], answer: &[&Hook]| {
        let defaults: Vec<Hook> = defaults.iter().map(|hook| (*hook).clone()).collect();
        let answer: Vec<Hook> = answer.iter().map(|hook| (*hook).clone()).collect();
        assert_eq!(
            notify_commands(&workflow_of(body), event, &defaults),
            answer,
            "{name}, {event:?}, the defaults {defaults:?}"
        );
    };
    row("ONE", ONE, Failed, &[&df], &[&df]);
    row("ONE", ONE, Failed, &[], &[]);
    row("NOTE", NOTE, Failed, &[&df], &[nf, &df]);
    row("NOTE", NOTE, Recovered, &[&dr], &[nr, &dr]);
    row("NOTE", NOTE, Failed, &[], &[nf]);
    row("REPLACE", REPLACE, Failed, &[&df], &[nf]);
    row("REPLACE", REPLACE, Recovered, &[&dr], &[]);
    row("MUTE", MUTE, Failed, &[&df], &[]);
    row("MUTE", MUTE, Recovered, &[&dr], &[]);
}

/// The text of a list as a step key writes it.
const LISTS: [(CommandList, &str); 5] = [
    (CommandList::OnSuccess, "on_success"),
    (CommandList::OnFailure, "on_failure"),
    (CommandList::Always, "always"),
    (CommandList::NotifyFailed, "notify_failed"),
    (CommandList::NotifyRecovered, "notify_recovered"),
];

#[tokio::test(flavor = "local")]
async fn case_17_close_environment() {
    // The bench gives `RUN` and `STEP(on_failure.0)`; no run is started.
    let b = Bench::new(ONE).await;
    let params = match serde_json::from_str(r#"{"day":3}"#) {
        Ok(params) => params,
        Err(error) => panic!("the parameters of the case are no JSON object: {error}"),
    };
    let context = RunContext {
        vars: BTreeMap::from([("REGION".to_owned(), "eu".to_owned())]),
        params,
        ..context(ONE)
    };
    let run = b.fx.run_files();
    let entry = b.step_files("on_failure.0");
    let a = step_id("a");

    let env = close_environment(
        "/usr/bin:/bin",
        &context,
        &run,
        &entry,
        CommandList::OnFailure,
        RunStatus::Failed,
        Some(&a),
    );

    let expected: BTreeMap<String, String> = [
        ("PATH", "/usr/bin:/bin"),
        ("PERO_RUN_ID", "2026-12-25T03-00-00Z_0007"),
        ("PERO_OUTPUT_DIR", entry.output_dir.as_str()),
        ("PERO_INPUTS_DIR", run.steps_dir.as_str()),
        ("PERO_INTERVAL_START", "2026-12-24T03:00:00.000Z"),
        ("PERO_INTERVAL_END", "2026-12-25T03:00:00.000Z"),
        ("PERO_CONTEXT_FILE", run.context_file.as_str()),
        ("PERO_VAR_REGION", "eu"),
        ("PERO_PARAM_DAY", "3"),
        ("PERO_SPACE", "demo"),
        ("PERO_WORKFLOW", "w"),
        ("PERO_RUN_DIR", run.dir.as_str()),
        ("PERO_EVENT", "on_failure"),
        ("PERO_RUN_STATUS", "failed"),
        ("PERO_FAILED_STEP", "a"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    assert_eq!(expected.len(), 15);
    assert_eq!(env, expected);
    assert_eq!(entry.output_dir, b.out("on_failure.0"));

    // The first nine are what `step_environment` gives for these values.
    let step = step_environment("/usr/bin:/bin", &context, &run, &entry);
    assert_eq!(step.len(), 9);
    for (name, value) in &step {
        assert_eq!(env.get(name), Some(value), "the variable {name}");
    }

    // Without a failed step the variable is there, with the empty text.
    let without = close_environment(
        "/usr/bin:/bin",
        &context,
        &run,
        &entry,
        CommandList::OnFailure,
        RunStatus::Failed,
        None,
    );
    let mut expected_without = expected.clone();
    expected_without.insert("PERO_FAILED_STEP".to_owned(), String::new());
    assert_eq!(without, expected_without);

    for (list, text) in LISTS {
        for (status, status_text) in [
            (RunStatus::Success, "success"),
            (RunStatus::Failed, "failed"),
            (RunStatus::NeedsAttention, "needs_attention"),
        ] {
            let env = close_environment(
                "/usr/bin:/bin",
                &context,
                &run,
                &entry,
                list,
                status,
                Some(&a),
            );
            let mut expected = expected.clone();
            expected.insert("PERO_EVENT".to_owned(), text.to_owned());
            expected.insert("PERO_RUN_STATUS".to_owned(), status_text.to_owned());
            assert_eq!(env, expected, "{text}, {status_text}");
        }
    }
}
