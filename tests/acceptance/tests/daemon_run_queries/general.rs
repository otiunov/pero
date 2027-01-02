//! Cases 1 to 5: the surface of the value, that it writes nothing, keeps nothing, calls six
//! methods of the store and is ready at its first poll outside a runtime.

use std::rc::Rc;

use pero_access::AccessMap;
use pero_api::queries::RunQueries;
use pero_contracts::api::{
    ErrorCode, Handle, RunDetail, RunListRequest, RunLogRequest, RunShowRequest,
};
use pero_contracts::state::{RunStatus, StepStatus};
use pero_state::{FileStore, HistoryStore, ListRunsError, RunPage, RunQuery};

use crate::support::{
    ALICE, AnswerExt, BOB, Call, ID, ListRequestExt, LogRequestExt, Recording, Scene, Script, Tree,
    Users, YAML, ask, att, clean, context, e6, exists, fetch, got, hook, item, items, line_of,
    list, listed, load, log_of, map, page, query, r, ready, show, spaces_scope, state, step,
    summary, tb, told, transform, value,
};

/// The function of G1: it takes a backend of the three queries.
fn serves<B>(_: &B)
where
    B: Handle<RunListRequest> + Handle<RunShowRequest> + Handle<RunLogRequest>,
{
}

/// A backend of the list alone.
fn lists<B: Handle<RunListRequest>>(_: &B) {}

/// A store that implements `HistoryStore` and nothing else.
struct HistoryOnly;

impl HistoryStore for HistoryOnly {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        panic!("the store of case 1 was asked for {query:?}");
    }
}

/// The names of the entries in which two trees differ.
fn changed(before: &Tree, after: &Tree) -> Vec<String> {
    before
        .keys()
        .chain(after.keys())
        .filter(|name| before.get(*name) != after.get(*name))
        .cloned()
        .collect()
}

#[test]
fn case_1_the_surface() {
    // (a) The three queries over a file store and over a scripted store.
    let scene = Scene::new();
    let over_files: RunQueries<FileStore, Users, AccessMap> =
        RunQueries::new(Rc::clone(&scene.fs), Rc::new(Users::new()), Rc::new(map()));
    serves(&over_files);
    let over_script: RunQueries<Script, Users, Recording> = RunQueries::new(
        Rc::new(Script::new()),
        Rc::new(Users::new()),
        Rc::new(Recording::admits(&[])),
    );
    serves(&over_script);

    // (b) Neither `Clone` nor `Debug` asks anything of the parts.
    let plain = RunQueries::new(Rc::new(()), Rc::new(()), Rc::new(()));
    let copy = plain.clone();
    assert_eq!(format!("{plain:?}"), "RunQueries { .. }");
    assert_eq!(format!("{copy:?}"), "RunQueries { .. }");

    // (c) A store that only lists serves the list.
    let only_lists = RunQueries::new(Rc::new(HistoryOnly), Rc::new(Users::new()), Rc::new(map()));
    lists(&only_lists);

    // (d) The path of the type.
    let _named: pero_api::queries::RunQueries<(), (), ()> = plain;
}

#[test]
fn case_2_nothing_is_written_and_nothing_is_created() {
    let scene = Scene::both();
    let v = scene.value();
    let before = scene.tree();
    let _ = ask(&v, &BOB, list());
    let _ = ask(&v, &BOB, show(&r(0)));
    let _ = ask(&v, &BOB, log_of(&r(0), &fetch()));
    let _ = ask(&v, &BOB, show(&r(9)));
    let _ = ask(&v, &BOB, log_of(&r(0), &fetch()).attempt(1).after(10));
    let after = scene.tree();
    assert!(
        before == after,
        "the five commands changed {:?}",
        changed(&before, &after)
    );

    // A temporary folder without a data root.
    let bare = Scene::new();
    let v = bare.value();
    let no_run = format!("the workflow portal-export of the space team has no run {ID}");
    ask(&v, &BOB, list())
        .is("the list without a data root", &listed(Vec::new(), None))
        .silent("the list without a data root");
    ask(&v, &BOB, show(&r(0)))
        .refused("run_show without a data root", ErrorCode::NotFound, &no_run)
        .silent("run_show without a data root");
    ask(&v, &BOB, log_of(&r(0), &fetch()))
        .refused("run_log without a data root", ErrorCode::NotFound, &no_run)
        .silent("run_log without a data root");
    assert!(
        !exists(bare.tmp.root()),
        "the three commands created the data root {}",
        bare.tmp.root()
    );
}

#[test]
fn case_3_nothing_is_kept() {
    let scene = Scene::both();
    let users = Rc::new(Users::new());
    let access = Rc::new(map());
    let v = RunQueries::new(Rc::clone(&scene.fs), Rc::clone(&users), Rc::clone(&access));
    let run = r(0);

    // The list follows the files.
    let team = || list().space("team");
    let first = ask(&v, &ALICE, team()).success("the list, first");
    let second = ask(&v, &ALICE, team()).success("the list, second");
    assert_eq!(first, second, "two lists over unchanged files");
    scene.made(&r(5), RunStatus::Running);
    let third = ask(&v, &ALICE, team()).success("the list after r(5) was made");
    assert_eq!(
        third.runs.first(),
        Some(&summary(&r(5), RunStatus::Running)),
        "the list after r(5) was made starts with r(5)"
    );
    scene.write_state(&state(&r(5), RunStatus::Success));
    let fourth = ask(&v, &ALICE, team()).success("the list after r(5) ended");
    let ended = summary(&r(5), RunStatus::Success);
    assert!(ended.ended_at.is_some());
    assert_eq!(
        fourth.runs.first(),
        Some(&ended),
        "the list after r(5) ended has it with the status success and its ended_at"
    );

    // The view follows the files.
    let first = ask(&v, &ALICE, show(&run)).success("the view, first");
    let second = ask(&v, &ALICE, show(&run)).success("the view, second");
    assert_eq!(first, second, "two views over unchanged files");
    scene.put_step(&run, &step(&run, &transform(), StepStatus::Waiting, &[]));
    let third = ask(&v, &ALICE, show(&run)).success("the view with a waiting state");
    assert_eq!(
        second, third,
        "a waiting step with a state reads as one without"
    );
    scene.put_step(
        &run,
        &step(&run, &transform(), StepStatus::Running, &[att(1, false)]),
    );
    let fourth = ask(&v, &ALICE, show(&run)).success("the view with a running step");
    let view = fourth
        .steps
        .iter()
        .find(|view| view.step == transform())
        .unwrap();
    assert_eq!(
        view.attempts,
        vec![att(1, false)],
        "the view after the step started has its attempt"
    );

    // The log follows the file.
    let whole = got(3, items![e1@0, e2@45, e3@97, e4@131, e5@176], 214);
    ask(&v, &ALICE, log_of(&run, &fetch())).is("the log, first", &whole);
    ask(&v, &ALICE, log_of(&run, &fetch())).is("the log, second", &whole);
    scene.append(&run, &fetch(), 3, &line_of(&e6()));
    let longer = ask(&v, &ALICE, log_of(&run, &fetch())).success("the log after a line was added");
    assert_eq!(longer.entries.last(), Some(&item(e6(), 214)));
    assert_eq!(longer.next.get(), 244);

    // A clone and a second value over the same parts answer as the first.
    let copy = v.clone();
    let again = RunQueries::new(Rc::clone(&scene.fs), Rc::clone(&users), Rc::clone(&access));
    let lists = ask(&v, &ALICE, team()).success("the list of the value");
    let views = ask(&v, &ALICE, show(&run)).success("the view of the value");
    let logs = ask(&v, &ALICE, log_of(&run, &fetch())).success("the log of the value");
    ask(&copy, &ALICE, team()).is("the list of the clone", &lists);
    ask(&copy, &ALICE, show(&run)).is("the view of the clone", &views);
    ask(&copy, &ALICE, log_of(&run, &fetch())).is("the log of the clone", &logs);
    ask(&again, &ALICE, team()).is("the list of the second value", &lists);
    ask(&again, &ALICE, show(&run)).is("the view of the second value", &views);
    ask(&again, &ALICE, log_of(&run, &fetch())).is("the log of the second value", &logs);

    // Nothing holds the store after the values are gone.
    drop(v);
    drop(copy);
    drop(again);
    assert_eq!(Rc::strong_count(&scene.fs), 1);
}

#[test]
fn case_4_only_six_methods_of_the_store() {
    let run = r(0);
    let c = context(&run, YAML);
    let request = log_of(&run, &fetch());
    let script = Rc::new(
        Script::new()
            .list(Ok(page(vec![summary(&run, RunStatus::Success)], None)))
            .state(Ok(Some(state(&run, RunStatus::Success))))
            .context(Ok(Some(c.clone())))
            .copy(Ok(YAML.to_vec()))
            .steps(Ok(Vec::new()))
            .state(Ok(Some(state(&run, RunStatus::Success))))
            .log(Ok(clean(got(1, items![e1@0], 45)))),
    );
    let v = value(&script);
    ask(&v, &ALICE, list().space("team")).success("the list");
    ask(&v, &ALICE, show(&run)).success("the view");
    ask(&v, &ALICE, request.clone()).success("the log");
    assert_eq!(
        script.calls(),
        vec![
            Call::ListRuns(query(spaces_scope(&["team"]))),
            Call::RunState(run.clone()),
            Call::RunContext(run.clone()),
            Call::WorkflowCopy(c),
            Call::StepStates(run.clone()),
            Call::RunState(run.clone()),
            Call::ReadLog(request),
        ]
    );
    script.spent("case 4");
}

/// The seven requests of case 5, by `BOB`, over both scenes, with the answers of the table.
/// Case 5 polls it once; case 57 awaits it on a runtime.
pub async fn seven_requests(scene: &Scene) {
    let v = scene.value();
    let run = r(0);
    let r0 = RunStatus::Running;

    let all = vec![
        summary(&r(4), RunStatus::Running),
        summary(&r(3), RunStatus::Success),
        summary(&tb(2), RunStatus::Failed),
        summary(&r(2), RunStatus::Success),
        summary(&crate::support::ob(1), RunStatus::Queued),
        summary(&r(1), RunStatus::Success),
        summary(&run, r0),
    ];
    told(&v, &BOB, list())
        .await
        .is("the list without a space", &listed(all, None));

    told(&v, &BOB, list().space("team").active(true)).await.is(
        "the list of team with active: true",
        &listed(
            vec![summary(&r(4), RunStatus::Running), summary(&run, r0)],
            None,
        ),
    );

    let workflow = pero_workflow::parse_bytes(YAML).unwrap();
    let steps = vec![
        step(
            &run,
            &fetch(),
            StepStatus::Running,
            &[att(1, true), att(2, true), att(3, false)],
        ),
        step(&run, &hook(), StepStatus::Success, &[att(1, true)]),
    ];
    told(&v, &BOB, show(&run)).await.is(
        "run_show of r(0)",
        &RunDetail::new(&state(&run, r0), &context(&run, YAML), &workflow, steps),
    );

    told(&v, &BOB, show(&r(9))).await.refused(
        "run_show of r(9)",
        ErrorCode::NotFound,
        "the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000",
    );

    told(&v, &BOB, log_of(&run, &fetch())).await.is(
        "run_log of fetch",
        &got(3, items![e1@0, e2@45, e3@97, e4@131, e5@176], 214),
    );

    told(&v, &BOB, log_of(&run, &fetch()).attempt(1).after(0))
        .await
        .is(
            "run_log of fetch, attempt: 1, after: 0",
            &got(1, items![e1@0, e2@45, e3@97], 131).ended(),
        );

    told(&v, &BOB, log_of(&run, &load())).await.refused(
        "run_log of load",
        ErrorCode::NotFound,
        "the step load of the run 2026-12-10T03-00-00Z_0000 has no state",
    );
}

#[test]
fn case_5_ready_at_the_first_poll_outside_a_runtime() {
    let scene = Scene::both();
    ready(seven_requests(&scene));
}
