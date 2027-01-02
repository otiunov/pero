//! Cases 13 to 24: `run_list`.

use std::rc::Rc;

use pero_api::queries::RunQueries;
use pero_contracts::api::{
    AccessLevel, Caller, ErrorCode, RunListRequest, RunListResponse, RunRef, RunSummary,
};
use pero_contracts::state::RunStatus;
use pero_state::{
    ForeignEntries, ListRunsError, RunPage, RunQuery, StorageError, UnlistedRun, UnlistedRunError,
};
use tokio::task::JoinError;

use crate::support::{
    ALICE, BOB, CAROL, Call, DAVE, ListRequestExt, Recording, Records, Scene, Script, Told, Users,
    ask, at, chain, error_record, folder, heard, info_record, join_error, list, listed, ob, page,
    query, r, ready, spaces_scope, staged_io, summary, tb, told, value, warn_record,
    workflow_scope, write,
};

use RunStatus::{Failed, Queued, Running, Success};

/// `ALL` of the test cases: the seven runs of `HISTORY` in the order of the run list, with
/// `r(0)` in this status.
pub fn all(r0: RunStatus) -> Vec<RunSummary> {
    vec![
        summary(&r(4), Running),
        summary(&r(3), Success),
        summary(&tb(2), Failed),
        summary(&r(2), Success),
        summary(&ob(1), Queued),
        summary(&r(1), Success),
        summary(&r(0), r0),
    ]
}

/// `TEAM` of the test cases: `ALL` without the space `ops`.
fn team(r0: RunStatus) -> Vec<RunSummary> {
    all(r0)
        .into_iter()
        .filter(|run| run.space.as_str() == "team")
        .collect()
}

/// One row of the table of case 13.
struct QueryRow {
    label: &'static str,
    caller: Caller,
    /// The scope that a `Recording` answers, when the row names one and not `MAP`.
    recording: Option<Vec<(&'static str, AccessLevel)>>,
    request: RunListRequest,
    query: RunQuery,
}

fn row(label: &'static str, caller: Caller, request: RunListRequest, query: RunQuery) -> QueryRow {
    QueryRow {
        label,
        caller,
        recording: None,
        request,
        query,
    }
}

/// The table of case 13.
fn query_rows() -> Vec<QueryRow> {
    let both = || query(spaces_scope(&["ops", "team"]));
    let only_team = || query(spaces_scope(&["team"]));
    vec![
        row("BOB, nothing set", BOB, list(), both()),
        row("CAROL, nothing set", CAROL, list(), both()),
        row("ALICE, nothing set", ALICE, list(), only_team()),
        row("DAVE, nothing set", DAVE, list(), query(spaces_scope(&[]))),
        QueryRow {
            label: "ALICE with a Recording, nothing set",
            caller: ALICE,
            recording: Some(vec![
                ("alpha", AccessLevel::Reader),
                ("beta", AccessLevel::Administrator),
                ("gamma", AccessLevel::Member),
            ]),
            request: list(),
            query: query(spaces_scope(&["alpha", "beta", "gamma"])),
        },
        row(
            "ALICE, space: team",
            ALICE,
            list().space("team"),
            only_team(),
        ),
        row(
            "ALICE, space: team, workflow: billing",
            ALICE,
            list().space("team").workflow("billing"),
            query(workflow_scope("team", "billing")),
        ),
        row(
            "ALICE, space: team, workflow: gone",
            ALICE,
            list().space("team").workflow("gone"),
            query(workflow_scope("team", "gone")),
        ),
        row(
            "BOB, active: true",
            BOB,
            list().active(true),
            RunQuery {
                active_only: true,
                ..both()
            },
        ),
        row("BOB, active: false", BOB, list().active(false), both()),
        row(
            "BOB, limit: 1",
            BOB,
            list().limit(1),
            RunQuery { limit: 1, ..both() },
        ),
        row(
            "BOB, limit: 500",
            BOB,
            list().limit(500),
            RunQuery {
                limit: 500,
                ..both()
            },
        ),
        row(
            "ALICE, space: team, after: r(2)",
            ALICE,
            list().space("team").after(&r(2)),
            RunQuery {
                after: Some(r(2)),
                ..only_team()
            },
        ),
        row(
            "ALICE, space: team, after: ob(1)",
            ALICE,
            list().space("team").after(&ob(1)),
            RunQuery {
                after: Some(ob(1)),
                ..only_team()
            },
        ),
    ]
}

/// Sends the request of a row to a value over a store that answers one page without runs,
/// and gives the calls of the store and the answer.
#[track_caller]
fn asked(row: &QueryRow) -> (Vec<Call>, Told<RunListResponse>) {
    let script = Rc::new(Script::new().list(Ok(page(Vec::new(), None))));
    let told = match &row.recording {
        None => ask(&value(&script), &row.caller, row.request.clone()),
        Some(levels) => {
            let v = RunQueries::new(
                Rc::clone(&script),
                Rc::new(Users::new()),
                Rc::new(Recording::admits(levels)),
            );
            ask(&v, &row.caller, row.request.clone())
        }
    };
    (script.calls(), told)
}

#[test]
fn case_13_the_query() {
    for row in query_rows() {
        let (calls, _) = asked(&row);
        assert_eq!(
            calls.first(),
            Some(&Call::ListRuns(row.query.clone())),
            "{}",
            row.label
        );
    }
}

#[test]
fn case_14_one_call_also_for_no_space() {
    for row in query_rows() {
        let (calls, told) = asked(&row);
        assert_eq!(
            calls,
            vec![Call::ListRuns(row.query.clone())],
            "{}",
            row.label
        );
        told.is(row.label, &listed(Vec::new(), None));
    }
}

/// The pages of case 15. They are built twice: once for the store and once for the answer
/// that the case expects.
fn pages() -> Vec<(&'static str, RunPage)> {
    vec![
        (
            "(a) two summaries and next the second",
            page(
                vec![summary(&r(4), Running), summary(&r(3), Success)],
                Some(r(3)),
            ),
        ),
        (
            "(b) cut, no runs and a next",
            RunPage {
                cut: true,
                ..page(Vec::new(), Some(r(2)))
            },
        ),
        (
            "(c) three summaries and next the first",
            page(
                vec![
                    summary(&r(4), Running),
                    summary(&r(3), Success),
                    summary(&r(2), Success),
                ],
                Some(r(4)),
            ),
        ),
        (
            "(d) a summary of a run of another space",
            page(vec![summary(&ob(1), Queued)], None),
        ),
        (
            "(e) one summary, two unlisted runs and four foreign entries",
            RunPage {
                unlisted: vec![
                    UnlistedRun {
                        run: r(3),
                        error: UnlistedRunError::NoRunState {
                            path: "/staged/3/run.json".to_owned(),
                        },
                    },
                    UnlistedRun {
                        run: r(1),
                        error: UnlistedRunError::NoRunContext {
                            path: "/staged/1/context.json".to_owned(),
                        },
                    },
                ],
                foreign: ForeignEntries {
                    count: 4,
                    first: Some("/staged/runs/team/portal-export/notes.txt".to_owned()),
                },
                ..page(vec![summary(&r(4), Running)], None)
            },
        ),
    ]
}

#[test]
fn case_15_the_page_is_sent_as_it_is() {
    for ((label, staged), (_, again)) in pages().into_iter().zip(pages()) {
        let script = Rc::new(Script::new().list(Ok(staged)));
        ask(&value(&script), &ALICE, list().space("team")).is(label, &again.answer);
        script.spent(label);
    }
}

/// The requests of case 16 over `HISTORY`, with its answers. The records of the calls are
/// returned.
async fn spaces_of_the_caller(scene: &Scene) -> Records {
    let v = scene.value();
    let mut records = Records::new();
    for (who, caller, runs) in [
        ("BOB", BOB, all(Success)),
        ("CAROL", CAROL, all(Success)),
        ("ALICE", ALICE, team(Success)),
        ("DAVE", DAVE, Vec::new()),
    ] {
        let label = format!("the list without a space by {who}");
        let told = told(&v, &caller, list()).await;
        told.is(&label, &listed(runs, None));
        records.extend(told.records);
    }
    records
}

/// No record was written.
#[track_caller]
fn silent(records: &Records) {
    assert!(records.is_empty(), "records were written: {records:?}");
}

#[test]
fn case_16_the_spaces_of_the_caller() {
    let scene = Scene::history();
    silent(&ready(spaces_of_the_caller(&scene)));
}

/// The walk of case 17 by `BOB`, with its answers. `r0` is the status of `r(0)` in the
/// scene. The records of the calls are returned.
pub async fn walk(scene: &Scene, r0: RunStatus) -> Records {
    let v = scene.value();
    let all = all(r0);
    let mut records = Records::new();

    let first = told(&v, &BOB, list().limit(3)).await;
    first.is("the first page", &listed(all[0..3].to_vec(), Some(tb(2))));
    records.extend(first.records.clone());
    let next = first.success("the first page").next.unwrap();

    let second = told(&v, &BOB, list().limit(3).after(&next)).await;
    second.is("the second page", &listed(all[3..6].to_vec(), Some(r(1))));
    records.extend(second.records.clone());
    let next = second.success("the second page").next.unwrap();

    let third = told(&v, &BOB, list().limit(3).after(&next)).await;
    third.is("the third page", &listed(all[6..7].to_vec(), None));
    records.extend(third.records);

    let whole = told(&v, &BOB, list().limit(7)).await;
    whole.is("limit: 7", &listed(all, None));
    records.extend(whole.records);
    records
}

#[test]
fn case_17_a_walk() {
    let scene = Scene::history();
    silent(&ready(walk(&scene, Success)));
}

/// The requests of case 18 over `HISTORY`, with its answers. The records of the calls are
/// returned.
async fn filters(scene: &Scene) -> Records {
    let v = scene.value();
    let mut records = Records::new();
    let rows: Vec<(&str, Caller, RunListRequest, Vec<RunSummary>)> = vec![
        (
            "active: true by BOB",
            BOB,
            list().active(true),
            vec![summary(&r(4), Running), summary(&ob(1), Queued)],
        ),
        (
            "space: team, workflow: billing",
            ALICE,
            list().space("team").workflow("billing"),
            vec![summary(&tb(2), Failed)],
        ),
        (
            "space: team, workflow: gone",
            ALICE,
            list().space("team").workflow("gone"),
            Vec::new(),
        ),
        (
            "space: team, after: r(2)",
            ALICE,
            list().space("team").after(&r(2)),
            vec![summary(&r(1), Success), summary(&r(0), Success)],
        ),
        (
            "space: team, after: tb(2)",
            ALICE,
            list().space("team").after(&tb(2)),
            vec![
                summary(&r(2), Success),
                summary(&r(1), Success),
                summary(&r(0), Success),
            ],
        ),
    ];
    for (label, caller, request, runs) in rows {
        let told = told(&v, &caller, request).await;
        told.is(label, &listed(runs, None));
        records.extend(told.records);
    }
    records
}

#[test]
fn case_18_the_filters() {
    let scene = Scene::history();
    silent(&ready(filters(&scene)));
}

#[test]
fn case_19_a_run_that_cannot_be_listed_is_left_out_and_logged() {
    let scene = Scene::history();
    let broken = scene.run_json(&r(3));
    crate::support::damage(&broken);

    let oracle = scene.list_oracle(&query(spaces_scope(&["team"])));
    assert_eq!(
        oracle.unlisted.len(),
        1,
        "the oracle: {:?}",
        oracle.unlisted
    );
    assert_eq!(oracle.unlisted[0].run, r(3));
    let cause = chain(&oracle.unlisted[0].error);
    assert!(
        cause.contains(&broken),
        "the chain {cause:?} does not name {broken}"
    );

    let runs = vec![
        summary(&r(4), Running),
        summary(&tb(2), Failed),
        summary(&r(2), Success),
        summary(&r(1), Success),
        summary(&r(0), Success),
    ];
    ask(&scene.value(), &ALICE, list().space("team"))
        .is("the list of team", &listed(runs, None))
        .wrote(
            "the list of team",
            &[warn_record(format!(
                "run_list left out runs that cannot be listed: 1, the first is {}: {cause}",
                at(&r(3))
            ))],
        );
}

/// The `unlisted` of case 20: three runs, each with another reason.
fn three_unlisted() -> Vec<UnlistedRun> {
    vec![
        UnlistedRun {
            run: r(3),
            error: UnlistedRunError::Storage(StorageError::Read {
                path: "/staged/run.json".to_owned(),
                source: staged_io(),
            }),
        },
        UnlistedRun {
            run: r(1),
            error: UnlistedRunError::NoRunState {
                path: "/staged/1/run.json".to_owned(),
            },
        },
        UnlistedRun {
            run: r(0),
            error: UnlistedRunError::NoRunContext {
                path: "/staged/0/context.json".to_owned(),
            },
        },
    ]
}

/// The `foreign` of case 21 (a).
fn five_foreign() -> ForeignEntries {
    ForeignEntries {
        count: 5,
        first: Some("/staged/runs/team/portal-export/notes.txt".to_owned()),
    }
}

/// The record of case 20.
const LEFT_OUT: &str = "run_list left out runs that cannot be listed: 3, the first is 2026-12-10T03-03-00Z_0000 of the workflow portal-export of the space team: cannot read the file /staged/run.json: staged";

/// The record of case 21 (a).
const FOREIGN: &str = "run_list met entries that are no part of the layout: 5, the first is /staged/runs/team/portal-export/notes.txt";

/// The record of case 22 (a).
const BOUND: &str = "run_list ended a page at its bound, at 2026-12-10T03-02-00Z_0000 of the workflow portal-export of the space team";

/// The list of `team` by `ALICE` over a store that answers this page.
#[track_caller]
fn listed_over(label: &str, staged: RunPage) -> Told<RunListResponse> {
    let script = Rc::new(Script::new().list(Ok(staged)));
    let told = ask(&value(&script), &ALICE, list().space("team"));
    script.spent(label);
    told
}

#[test]
fn case_20_the_count_and_the_first_of_the_unlisted() {
    let staged = RunPage {
        unlisted: three_unlisted(),
        ..page(Vec::new(), None)
    };
    listed_over("case 20", staged)
        .is("case 20", &listed(Vec::new(), None))
        .wrote("case 20", &[warn_record(LEFT_OUT)]);
}

#[test]
fn case_21_entries_that_are_no_part_of_the_layout() {
    // (a)
    let staged = RunPage {
        foreign: five_foreign(),
        ..page(Vec::new(), None)
    };
    listed_over("(a)", staged)
        .is("(a)", &listed(Vec::new(), None))
        .wrote("(a)", &[warn_record(FOREIGN)]);

    // (b)
    let scene = Scene::history();
    let notes = format!("{}/notes.txt", scene.wf(&r(0)));
    write(&notes, b"notes\n");
    let runs = vec![
        summary(&r(4), Running),
        summary(&r(3), Success),
        summary(&r(2), Success),
        summary(&r(1), Success),
        summary(&r(0), Success),
    ];
    ask(
        &scene.value(),
        &ALICE,
        list().space("team").workflow("portal-export"),
    )
    .is("(b)", &listed(runs, None))
    .wrote(
        "(b)",
        &[warn_record(format!(
            "run_list met entries that are no part of the layout: 1, the first is {notes}"
        ))],
    );
}

#[test]
fn case_22_a_cut_page_and_the_order_of_the_three_records() {
    // (a)
    let staged = || RunPage {
        cut: true,
        ..page(Vec::new(), Some(r(2)))
    };
    listed_over("(a)", staged())
        .is("(a)", &listed(Vec::new(), Some(r(2))))
        .wrote("(a)", &[info_record(BOUND)]);

    // (b)
    let without_next = RunPage {
        cut: true,
        ..page(Vec::new(), None)
    };
    listed_over("(b)", without_next)
        .is("(b)", &listed(Vec::new(), None))
        .wrote("(b)", &[info_record("run_list ended a page at its bound")]);

    // (c)
    let with_all = RunPage {
        unlisted: three_unlisted(),
        foreign: five_foreign(),
        ..staged()
    };
    listed_over("(c)", with_all)
        .is("(c)", &listed(Vec::new(), Some(r(2))))
        .wrote(
            "(c)",
            &[
                warn_record(LEFT_OUT),
                warn_record(FOREIGN),
                info_record(BOUND),
            ],
        );
}

#[test]
fn case_22_a_cut_page_over_files() {
    // (d)
    let scene = Scene::new();
    for n in 0..=2 {
        scene.made(&r(n), Success);
    }
    for n in 10..=49 {
        folder(&scene.dir(&r(n)));
    }
    let v = scene.value();
    let request = || list().space("team").workflow("portal-export").limit(2);
    let scope_query = |after: Option<RunRef>| RunQuery {
        after,
        limit: 2,
        ..query(workflow_scope("team", "portal-export"))
    };

    let oracle = scene.list_oracle(&scope_query(None));
    assert!(oracle.cut, "the oracle of the first page is not cut");
    ask(&v, &ALICE, request())
        .is("the first page", &listed(Vec::new(), Some(r(15))))
        .wrote(
            "the first page",
            &[
                warn_record(format!(
                    "run_list left out runs that cannot be listed: 35, the first is {}: the run has no run state: nothing is at {}",
                    at(&r(49)),
                    scene.run_json(&r(49))
                )),
                info_record(format!(
                    "run_list ended a page at its bound, at {}",
                    at(&r(15))
                )),
            ],
        );

    let oracle = scene.list_oracle(&scope_query(Some(r(15))));
    assert!(!oracle.cut, "the oracle of the second page is cut");
    let second = ask(&v, &ALICE, request().after(&r(15)));
    second.is(
        "the second page",
        &listed(
            vec![summary(&r(2), Success), summary(&r(1), Success)],
            Some(r(1)),
        ),
    );
    let start = format!(
        "run_list left out runs that cannot be listed: 5, the first is {}: ",
        at(&r(14))
    );
    assert!(
        second.records.len() == 1
            && second.records[0].0 == log::Level::Warn
            && second.records[0].1.starts_with(&start),
        "the second page: the records: {:?}",
        second.records
    );

    ask(&v, &ALICE, request().after(&r(1)))
        .is(
            "the third page",
            &listed(vec![summary(&r(0), Success)], None),
        )
        .silent("the third page");
}

/// One row of case 23: an error of `list_runs`, and the chain that the record names.
pub struct ListRow {
    pub label: &'static str,
    pub error: ListRunsError,
    pub chain: String,
}

/// The rows of case 23 that need no runtime.
pub fn rows_23() -> Vec<ListRow> {
    vec![
        ListRow {
            label: "NotAFolder",
            error: ListRunsError::NotAFolder {
                path: "/staged/runs".to_owned(),
            },
            chain: "the entry /staged/runs is not a folder".to_owned(),
        },
        ListRow {
            label: "Storage(ListFolder)",
            error: ListRunsError::Storage(StorageError::ListFolder {
                path: "/staged/runs/team".to_owned(),
                source: staged_io(),
            }),
            chain: "cannot list the folder /staged/runs/team: staged".to_owned(),
        },
    ]
}

/// The row of case 23 with an error of the runtime.
pub fn row_23_worker(join: JoinError) -> ListRow {
    let chain = format!("the listing of the runs did not finish: {join}");
    ListRow {
        label: "Worker",
        error: ListRunsError::Worker { source: join },
        chain,
    }
}

/// The list without a space by `BOB` over a store whose `list_runs` fails with the error of
/// the row: `internal` with M3, and one record with the chain.
pub async fn run_list_row(row: ListRow) -> Told<RunListResponse> {
    let script = Rc::new(Script::new().list(Err(row.error)));
    let told = told(&value(&script), &BOB, list()).await;
    told.refused(
        row.label,
        ErrorCode::Internal,
        "the run list could not be read",
    )
    .wrote(
        row.label,
        &[error_record(format!("run_list failed: {}", row.chain))],
    );
    script.spent(row.label);
    told
}

#[test]
fn case_23_the_list_cannot_be_read() {
    for row in rows_23() {
        ready(run_list_row(row));
    }

    // Over the file store: a file in the place of the folder of the runs.
    let scene = Scene::new();
    folder(scene.tmp.root());
    let runs = format!("{}/runs", scene.tmp.root());
    write(&runs, b"no folder\n");
    ask(&scene.value(), &BOB, list())
        .refused(
            "a file at ROOT/runs",
            ErrorCode::Internal,
            "the run list could not be read",
        )
        .wrote(
            "a file at ROOT/runs",
            &[error_record(format!(
                "run_list failed: the entry {runs} is not a folder"
            ))],
        );
}

#[tokio::test(flavor = "local")]
async fn case_23_the_list_cannot_be_read_on_a_runtime() {
    run_list_row(row_23_worker(join_error().await)).await;
}

#[test]
fn case_24_a_healthy_page_writes_no_record() {
    let scene = Scene::history();
    let (_, records) = heard(|| {
        (
            ready(spaces_of_the_caller(&scene)),
            ready(walk(&scene, Success)),
            ready(filters(&scene)),
        )
    });
    assert!(
        records.is_empty(),
        "the requests of the cases 16, 17 and 18 wrote records: {records:?}"
    );
}
