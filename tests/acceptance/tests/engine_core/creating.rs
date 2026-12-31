//! Creating a run: the cases 1 to 13, 95 and 96 (specification, 5.1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use pero_acceptance::{t0, within};
use pero_contracts::RunId;
use pero_contracts::api::RunSummary;
use pero_contracts::state::{
    Actor, Attempt, RunContext, RunStatus, StateFile, StepStatus, Trigger,
};
use pero_contracts::workflow::{ParamName, ParamValue};
use pero_engine::{RUN_ID_TRIES, RunStart, StartRunError, error_line};
use pero_state::{CreateRunError, RunStore};
use pero_workflow::check_bytes;

use crate::support::{
    Event, Fixture, ONE, ONE_RUN, PARAMS, alice, assert_status, at, context, demo, ended,
    ended_attempt, exited, interval, names, refused, rid_ref, run_of, run_state, space, start,
    started, text, w, waiting, workflow_of,
};

/// A parameter name.
fn param(name: &str) -> ParamName {
    match ParamName::new(name) {
        Ok(param) => param,
        Err(error) => panic!("{name:?} is no parameter name: {error}"),
    }
}

/// A number as a parameter value.
fn number(text: &str) -> ParamValue {
    match text.parse() {
        Ok(number) => ParamValue::Number(number),
        Err(error) => panic!("{text:?} is no JSON number: {error}"),
    }
}

/// A map of parameter values as a JSON text gives it.
fn params(json: &str) -> BTreeMap<String, serde_json::Value> {
    match serde_json::from_str(json) {
        Ok(map) => map,
        Err(error) => panic!("{json:?} is no JSON object: {error}"),
    }
}

/// The context that the store holds for the run of the fixture after a `start_run` with
/// these parameter values.
async fn context_with(given: BTreeMap<ParamName, ParamValue>) -> RunContext {
    let fx = Fixture::new(PARAMS).await;
    let run = started(&fx.engine(), start().params(given)).await;
    fx.stored_context(&run.run_ref()).await
}

#[tokio::test(flavor = "local")]
async fn case_01_a_run_is_created() {
    let fx = Fixture::new(ONE).await;
    let run = started(&fx.engine(), start()).await;

    // R9: the creation is the only thing that has happened.
    assert_eq!(fx.names(), names(&["create"]));

    let state = run_state(RunStatus::Queued, None);
    let context = context(ONE);
    assert_eq!(*run.summary(), RunSummary::new(&state, &context));
    assert_eq!(run.summary().status, RunStatus::Queued);
    assert_eq!(run.run_ref(), rid_ref());

    assert_eq!(fx.stored_run(&rid_ref()).await, state);
    assert_eq!(fx.stored_context(&rid_ref()).await, context);
    assert_eq!(fx.stored_steps(&rid_ref()).await, vec![waiting("a")]);
    let copy = within(
        "the workflow copy of the run",
        fx.store.workflow_copy(&context),
    )
    .await
    .expect("the store reads the workflow copy of the run");
    assert_eq!(copy, text(ONE).into_bytes());
    assert_eq!(fx.active().await, vec![rid_ref()]);

    // V6: the context file holds the bytes of `to_json()` of the context.
    let file = fs::read(fx.run_files().context_file).expect("the context file is there");
    assert_eq!(file, context.to_json().expect("the context can be written"));

    // The documents that `create_run` was given are those that the store holds.
    let events = fx.events();
    let Some(Event::Create { new, failed }) = events.first() else {
        panic!("the first event is not the creation: {:?}", fx.names());
    };
    assert!(!failed);
    assert_eq!(new.state, state);
    assert_eq!(new.context, context);
    assert_eq!(new.steps, vec![waiting("a")]);
    assert_eq!(new.workflow, text(ONE).into_bytes());
}

#[tokio::test(flavor = "local")]
async fn case_02_an_unknown_space() {
    let fx = Fixture::new(ONE).await;
    let before = fx.data_tree();

    let other = RunStart::manual(space("other"), w(), alice(), interval(), 7);
    let error = refused(&fx.engine(), other).await;

    assert!(
        matches!(&error, StartRunError::UnknownSpace { space: named } if *named == space("other")),
        "{error:?}"
    );
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
    assert_eq!(fx.data_tree(), before);
}

#[tokio::test(flavor = "local")]
async fn case_03_no_accepted_version() {
    let fx = Fixture::bare();

    let error = refused(&fx.engine(), start()).await;

    assert!(
        matches!(
            &error,
            StartRunError::NoWorkflow { space, workflow } if *space == demo() && *workflow == w()
        ),
        "{error:?}"
    );
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_04_an_accepted_copy_that_is_not_valid() {
    let body = "steps: []\n";
    let fx = Fixture::new(body).await;

    let error = refused(&fx.engine(), start()).await;

    let expected = match check_bytes(text(body).as_bytes()).result {
        Ok(_) => panic!("the text of case 4 passes the check"),
        Err(error) => error.to_string(),
    };
    assert_eq!(expected, "fault 1 of 1: the workflow has no steps");
    match error {
        StartRunError::Workflow {
            space,
            workflow,
            version,
            source,
        } => {
            assert_eq!(space, demo());
            assert_eq!(workflow, w());
            assert_eq!(version, 1);
            assert_eq!(source.to_string(), expected);
        }
        other => panic!("not StartRunError::Workflow: {other:?}"),
    }
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_05_parameters_take_their_defaults() {
    let context = context_with(BTreeMap::new()).await;

    assert_eq!(
        context.params,
        params(r#"{"full":false,"limit":3,"region":"eu"}"#)
    );
    assert_eq!(context.overridden, BTreeSet::new());
}

#[tokio::test(flavor = "local")]
async fn case_06_parameters_that_the_caller_gave() {
    let given = BTreeMap::from([
        (param("region"), ParamValue::String("us".to_owned())),
        (param("limit"), number("2.5")),
    ]);

    let context = context_with(given).await;

    assert_eq!(
        context.params,
        params(r#"{"full":false,"limit":2.5,"region":"us"}"#)
    );
    assert_eq!(
        context.overridden,
        BTreeSet::from(["limit".to_owned(), "region".to_owned()])
    );
}

#[tokio::test(flavor = "local")]
async fn case_07_a_parameter_that_the_workflow_does_not_have() {
    let fx = Fixture::new(PARAMS).await;
    let given = BTreeMap::from([
        (param("zzz"), number("1")),
        (param("aaa"), number("1")),
        (param("region"), number("5")),
    ]);

    let error = refused(&fx.engine(), start().params(given)).await;

    assert!(
        matches!(
            &error,
            StartRunError::UnknownParam { workflow, name }
                if *workflow == w() && *name == param("aaa")
        ),
        "{error:?}"
    );
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_08_a_value_of_the_wrong_type() {
    let fx = Fixture::new(PARAMS).await;
    let value = ParamValue::String("many".to_owned());
    let given = BTreeMap::from([(param("limit"), value.clone())]);

    let error = refused(&fx.engine(), start().params(given)).await;

    let declared = workflow_of(PARAMS);
    let expected = match declared.params[&param("limit")].check_value(&value) {
        Ok(()) => panic!("the parameter limit accepts a text"),
        Err(error) => error.to_string(),
    };
    match error {
        StartRunError::ParamValue {
            workflow,
            name,
            source,
        } => {
            assert_eq!(workflow, w());
            assert_eq!(name, param("limit"));
            assert_eq!(source.to_string(), expected);
        }
        other => panic!("not StartRunError::ParamValue: {other:?}"),
    }
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_09_a_text_with_a_nul() {
    let fx = Fixture::new(PARAMS).await;
    let given = BTreeMap::from([(param("region"), ParamValue::String("a\0b".to_owned()))]);

    let error = refused(&fx.engine(), start().params(given)).await;

    assert!(
        matches!(
            &error,
            StartRunError::ParamNul { workflow, name }
                if *workflow == w() && *name == param("region")
        ),
        "{error:?}"
    );
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_10_a_run_of_the_schedule() {
    let fx = Fixture::new(ONE).await;

    let scheduled = RunStart::scheduled(demo(), w(), t0(), interval(), 7);
    let run = started(&fx.engine(), scheduled).await;

    let expected = RunContext {
        trigger: Trigger::Schedule {
            scheduled_for: t0(),
        },
        started_by: Actor::Daemon,
        ..context(ONE)
    };
    assert_eq!(run.run_ref(), rid_ref());
    assert_eq!(fx.stored_context(&rid_ref()).await, expected);
}

#[tokio::test(flavor = "local")]
async fn case_11_a_run_id_that_is_taken() {
    let fx = Fixture::new(ONE).await;
    let gate = fx.gate_by_hand();
    let engine = fx.gated(&gate);

    let first = started(&engine, start()).await;
    let second = started(&engine, start()).await;

    assert_eq!(first.run_ref(), run_of("2026-12-25T03-00-00Z_0007"));
    assert_eq!(second.run_ref(), run_of("2026-12-25T03-00-00Z_0008"));
    for run in [&first, &second] {
        assert_eq!(run.summary().status, RunStatus::Queued);
        assert_eq!(
            fx.stored_run(&run.run_ref()).await.status,
            RunStatus::Queued
        );
    }
    let calls: Vec<(String, bool)> = fx
        .events()
        .iter()
        .filter(|event| event.is_write())
        .map(|event| (event.name(), event.failed()))
        .collect();
    assert_eq!(
        calls,
        vec![
            ("create".to_owned(), false),
            ("create".to_owned(), true),
            ("create".to_owned(), false),
        ]
    );
}

#[tokio::test(flavor = "local")]
async fn case_12_no_free_run_id() {
    let fx = Fixture::new(ONE).await;
    let gate = fx.gate_by_hand();
    let engine = fx.gated(&gate);

    let mut ids = Vec::new();
    for _ in 0..16 {
        ids.push(started(&engine, start()).await.run_ref().run_id);
    }
    let error = refused(&engine, start()).await;

    let expected: Vec<RunId> = (7..23).map(|entropy| RunId::new(t0(), entropy)).collect();
    assert_eq!(ids, expected);
    assert_eq!(
        ids.last().map(RunId::as_str),
        Some("2026-12-25T03-00-00Z_000m")
    );
    assert!(
        matches!(
            &error,
            StartRunError::IdsTaken { space, workflow, tried: 16 }
                if *space == demo() && *workflow == w()
        ),
        "{error:?}"
    );
    assert_eq!(RUN_ID_TRIES, 16);
}

#[tokio::test(flavor = "local")]
async fn case_13_the_store_refuses_the_creation() {
    let fx = Fixture::new(ONE).await;
    fx.store.fail_create();
    let gate = fx.gate_at_once();

    let error = refused(&fx.gated(&gate), start()).await;

    match error {
        StartRunError::Create {
            space,
            workflow,
            source,
        } => {
            assert_eq!(space, demo());
            assert_eq!(workflow, w());
            assert!(
                matches!(*source, CreateRunError::ContextMismatch { .. }),
                "{source:?}"
            );
        }
        other => panic!("not StartRunError::Create: {other:?}"),
    }
    // A run task that was started by mistake works only when the test gives way to the
    // runtime (design review 2, finding 4).
    fx.settle().await;
    assert_eq!(fx.names(), names(&["create"]));
}

#[tokio::test(flavor = "local")]
async fn case_95_a_record_that_does_not_read() {
    let fx = Fixture::new(ONE).await;
    let before = fx.data_tree();
    fx.store.fail_accepted("/gone");

    let error = refused(&fx.engine(), start()).await;

    assert!(
        matches!(
            &error,
            StartRunError::ReadWorkflow { space, workflow, .. }
                if *space == demo() && *workflow == w()
        ),
        "{error:?}"
    );
    assert_eq!(
        error_line(&error),
        "cannot read the accepted workflow w of the space demo: the accepted copy /gone is missing"
    );
    fx.settle().await;
    assert_eq!(fx.names(), names(&[]));
    assert_eq!(fx.data_tree(), before);
}

#[tokio::test(flavor = "local")]
async fn case_96_the_source_root_is_written_with_the_run_and_stays() {
    let fx = Fixture::bare();
    let clone = fx.folder("clone");
    fx.accept(ONE, Some(&clone)).await;

    let run = started(&fx.engine(), start()).await;
    // Before the run task has worked (design review 2, finding 4).
    let first = fx.stored_context(&rid_ref()).await;
    fx.seen("start a").await;
    fx.end("a", 5, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
    let second = fx.stored_context(&rid_ref()).await;

    assert_eq!(first.source_root, Some(clone.clone()));
    assert_eq!(second.source_root, Some(clone.clone()));
    let events = fx.events();
    let Some(Event::Create { new, .. }) = events.first() else {
        panic!("the first event is not the creation: {:?}", fx.names());
    };
    assert_eq!(new.context.source_root, Some(clone.clone()));
    assert_eq!(
        new.context,
        RunContext {
            source_root: Some(clone),
            ..context(ONE)
        }
    );

    // Everything else is as in case 14: a step without a `./` working directory runs in the
    // apps root, whatever the source root is.
    assert_eq!(fx.names(), names(&ONE_RUN));
    assert_eq!(fx.launch("a").workdir, format!("{}/apps", fx.root));
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt(
            "a",
            StepStatus::Success,
            Attempt {
                exit_code: Some(0),
                ..ended_attempt(5)
            }
        )
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Success, Some(at(5)))
    );
}
