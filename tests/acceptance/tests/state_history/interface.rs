//! Cases 1 to 7: the interface (specification, sections 5.1 to 5.3, HG1 to HG8).

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Debug;
use std::io;
use std::rc::Rc;

use pero_contracts::api::{RunListResponse, RunRef};
use pero_contracts::state::{ActiveRunMarker, ReadError, RunState, RunStatus, StateFile};
use pero_contracts::{SpaceName, WorkflowName};
use pero_state::{
    FileStore, ForeignEntries, HistoryStore, ListRunsError, RUN_LIST_SLACK, RunPage, RunQuery,
    RunScope, RunStore, StorageError, UnlistedRun, UnlistedRunError, WorkflowStore,
};
use tokio::task::JoinError;

use crate::support::{
    QueryExt, Said, Shown, Tmp, assert_summaries, clean, empty, exists, folder, is_file, json,
    made, r, ready, shown, sp, summary, wf, write,
};

/// A value of section 5.1 that can be printed, copied and compared.
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}

/// A value that can be printed.
fn printed<T: Debug>() {}

/// An error enum of section 5.3.
fn an_error<T: Error + 'static>() {}

/// An implementation of the interface for the run list.
fn a_history_store<S: HistoryStore>() {}

/// The name of the variant of a scope. Every variant is named, with the types of its members.
fn scope_variant(scope: &RunScope) -> &'static str {
    match scope {
        RunScope::Workflow { space, workflow } => {
            let _: (&SpaceName, &WorkflowName) = (space, workflow);
            "Workflow"
        }
        RunScope::Spaces(spaces) => {
            let _: &BTreeSet<SpaceName> = spaces;
            "Spaces"
        }
    }
}

/// The name of the variant of a reason. Every variant is named, with the types of its members.
fn unlisted_variant(error: &UnlistedRunError) -> &'static str {
    match error {
        UnlistedRunError::NoRunState { path } => {
            let _: &String = path;
            "NoRunState"
        }
        UnlistedRunError::NoRunContext { path } => {
            let _: &String = path;
            "NoRunContext"
        }
        UnlistedRunError::NotAFolder { path } => {
            let _: &String = path;
            "NotAFolder"
        }
        UnlistedRunError::NotAFile { path } => {
            let _: &String = path;
            "NotAFile"
        }
        UnlistedRunError::Document { path, source } => {
            let _: (&String, &ReadError) = (path, source);
            "Document"
        }
        UnlistedRunError::Misplaced { path, kind } => {
            let _: (&String, &&'static str) = (path, kind);
            "Misplaced"
        }
        UnlistedRunError::Storage(error) => {
            let _: &StorageError = error;
            "Storage"
        }
    }
}

/// The name of the variant of an error of the call. Every variant is named, with the types of
/// its members.
fn list_variant(error: &ListRunsError) -> &'static str {
    match error {
        ListRunsError::NotAFolder { path } => {
            let _: &String = path;
            "NotAFolder"
        }
        ListRunsError::Worker { source } => {
            let _: &JoinError = source;
            "Worker"
        }
        ListRunsError::Storage(error) => {
            let _: &StorageError = error;
            "Storage"
        }
    }
}

/// A refusal of the storage with a cause of the test's own.
fn boom(path: &str) -> StorageError {
    StorageError::Inspect {
        path: path.to_owned(),
        source: io::Error::other("boom"),
    }
}

#[test]
fn case_01_the_names_of_section_5_are_exported_with_their_members_and_variants() {
    a_history_store::<FileStore>();
    a_value::<RunScope>();
    a_value::<RunQuery>();
    a_value::<ForeignEntries>();
    printed::<RunPage>();
    printed::<UnlistedRun>();
    an_error::<UnlistedRunError>();
    an_error::<ListRunsError>();

    let slack: u32 = RUN_LIST_SLACK;
    assert_eq!(slack, 32);

    let none = ForeignEntries::default();
    assert_eq!(none.count, 0);
    assert_eq!(none.first, None);
    assert_eq!(
        none,
        ForeignEntries {
            count: 0,
            first: None
        }
    );

    let one_workflow = RunQuery {
        scope: RunScope::Workflow {
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
        },
        active_only: true,
        after: Some(r(3)),
        limit: 50,
    };
    assert_eq!(one_workflow.clone(), one_workflow);
    assert_eq!(one_workflow, wf(50).active().after(&r(3)));
    let no_space = RunQuery {
        scope: RunScope::Spaces(BTreeSet::new()),
        active_only: false,
        after: None,
        limit: 0,
    };
    assert_eq!(no_space.clone(), no_space);
    assert_eq!(no_space, sp(&[], 0));
    assert_ne!(no_space, one_workflow);
    assert_eq!(scope_variant(&one_workflow.scope), "Workflow");
    assert_eq!(scope_variant(&no_space.scope), "Spaces");

    let page = RunPage {
        answer: RunListResponse {
            runs: vec![summary(&r(1), RunStatus::Success)],
            next: Some(r(1)),
        },
        cut: true,
        unlisted: vec![UnlistedRun {
            run: r(2),
            error: UnlistedRunError::NoRunState {
                path: "/d/x".to_owned(),
            },
        }],
        foreign: ForeignEntries {
            count: 1,
            first: Some("/d/y".to_owned()),
        },
    };
    assert_eq!(
        shown(&page),
        Shown {
            runs: vec![r(1)],
            next: Some(r(1)),
            cut: true,
            unlisted: vec![(r(2), Said::NoRunState("/d/x".to_owned()))],
            foreign: ForeignEntries {
                count: 1,
                first: Some("/d/y".to_owned()),
            },
        }
    );
    let RunPage {
        answer,
        cut,
        unlisted,
        foreign,
    } = page;
    let _: (RunListResponse, bool, Vec<UnlistedRun>, ForeignEntries) =
        (answer, cut, unlisted, foreign);

    let Err(not_a_state) = RunState::from_json(b"") else {
        panic!("no bytes were read as a run state");
    };
    let reasons = [
        UnlistedRunError::NoRunState {
            path: "/d/x".to_owned(),
        },
        UnlistedRunError::NoRunContext {
            path: "/d/x".to_owned(),
        },
        UnlistedRunError::NotAFolder {
            path: "/d/x".to_owned(),
        },
        UnlistedRunError::NotAFile {
            path: "/d/x".to_owned(),
        },
        UnlistedRunError::Document {
            path: "/d/x".to_owned(),
            source: not_a_state,
        },
        UnlistedRunError::Misplaced {
            path: "/d/x".to_owned(),
            kind: "run state",
        },
        UnlistedRunError::Storage(boom("/d/x")),
    ];
    assert_eq!(
        reasons.iter().map(unlisted_variant).collect::<Vec<_>>(),
        [
            "NoRunState",
            "NoRunContext",
            "NotAFolder",
            "NotAFile",
            "Document",
            "Misplaced",
            "Storage"
        ]
    );

    // `Worker` holds a `JoinError`, which only a runtime makes: case 78 builds it.
    let errors = [
        ListRunsError::NotAFolder {
            path: "/d/runs".to_owned(),
        },
        ListRunsError::Storage(boom("/d/runs")),
    ];
    assert_eq!(
        errors.iter().map(list_variant).collect::<Vec<_>>(),
        ["NotAFolder", "Storage"]
    );
}

/// HG2: a function over any implementation of the interface for the run list.
async fn f<S: HistoryStore>(store: &S, q: &RunQuery) -> RunPage {
    store.list_runs(q).await.unwrap()
}

/// HG2: a function over a store of all three interfaces.
async fn g<S: RunStore + WorkflowStore + HistoryStore>(
    store: &S,
    q: &RunQuery,
) -> (RunPage, Vec<RunRef>, Vec<WorkflowName>) {
    let page = store.list_runs(q).await.unwrap();
    let active = store.active_runs().await.unwrap();
    let names = store
        .workflow_names(&"team".parse().unwrap())
        .await
        .unwrap();
    (page, active, names)
}

/// Another implementation of the interface, as section 12 of the specification leaves room
/// for: it implements no other trait, and it is neither `Send` nor `Sync`.
struct OneRun(Rc<RunRef>);

impl HistoryStore for OneRun {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        let address: &RunRef = &self.0;
        Ok(RunPage {
            answer: RunListResponse {
                runs: vec![summary(address, RunStatus::Running)],
                next: query.after.clone(),
            },
            cut: false,
            unlisted: Vec::new(),
            foreign: ForeignEntries::default(),
        })
    }
}

#[test]
fn case_02_the_interface_is_used_through_generics() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);

    let page = ready(f(&store, &wf(5)));
    assert_eq!(shown(&page), clean(&[r(0)], None));

    let (page, active, names) = ready(g(&store, &wf(5)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
    assert_eq!(active, [r(0)]);
    assert_eq!(names, Vec::<WorkflowName>::new());

    let other = OneRun(Rc::new(r(7)));
    let page = ready(f(&other, &wf(5).after(&r(9))));
    assert_eq!(shown(&page), clean(&[r(7)], Some(&r(9))));
}

#[tokio::test(flavor = "local")]
async fn case_02_a_shared_store_is_used_through_generics_on_the_local_runtime() {
    let tmp = Tmp::new();
    let store = Rc::new(tmp.store());
    made(&store, &r(0), RunStatus::Running);

    let shared = Rc::clone(&store);
    let task = tokio::task::spawn_local(async move { f(&*shared, &wf(5)).await });

    let page = task.await.unwrap();
    assert_eq!(shown(&page), clean(&[r(0)], None));
    assert_summaries(&page, &[(r(0), RunStatus::Running)]);
}

#[test]
fn case_03_a_data_root_that_does_not_exist_gives_the_empty_page_and_is_not_created() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));

    for query in [
        wf(10),
        sp(&["team"], 10),
        sp(&[], 10),
        wf(10).active(),
        sp(&["team", "sandbox"], 10).active(),
    ] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), empty(), "{query:?}");
    }

    assert!(!exists(tmp.root()));
    assert!(tmp.tree().is_empty());
}

#[test]
fn case_04_a_listing_changes_nothing() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Success);
    made(&store, &r(1), RunStatus::Running);
    folder(&tmp.dir(&r(2)));
    write(&format!("{}/notes.txt", tmp.wf()), b"x");
    write(&tmp.run(&r(0)), b"");
    let before = tmp.tree();

    for query in [wf(1), wf(50), sp(&["team"], 50), wf(50).active()] {
        tmp.list(&query);
    }

    assert_eq!(tmp.tree(), before);
    assert!(is_file(&tmp.marker(&r(1))));
}

#[test]
fn case_05_the_store_keeps_nothing_of_the_history() {
    let tmp = Tmp::new();
    let a = tmp.store();
    made(&a, &r(0), RunStatus::Running);
    made(&a, &r(1), RunStatus::Success);
    let second = tmp.store();

    for store in [&a, &second] {
        let page = ready(store.list_runs(&wf(5))).unwrap();
        assert_eq!(shown(&page), clean(&[r(1), r(0)], None));
        assert_summaries(
            &page,
            &[(r(1), RunStatus::Success), (r(0), RunStatus::Running)],
        );

        let page = ready(store.list_runs(&wf(5).active())).unwrap();
        assert_eq!(shown(&page), clean(&[r(0)], None));
        assert_summaries(&page, &[(r(0), RunStatus::Running)]);
    }
}

#[test]
fn case_06_a_listing_touches_only_the_folders_of_its_mode() {
    // (a) The history mode: `active` and `workflows` are plain files.
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    write(&tmp.active(), b"x");
    write(&format!("{}/workflows", tmp.root()), b"x");

    for query in [wf(5), sp(&["team"], 5)] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), clean(&[r(0)], None), "{query:?}");
    }

    // (b) The active mode: `workflows` is a plain file.
    let tmp = Tmp::new();
    tmp.hand(&r(1), RunStatus::Running);
    tmp.hand_marker(&r(1));
    write(&format!("{}/workflows", tmp.root()), b"x");

    let page = tmp.list(&wf(5).active());
    assert_eq!(shown(&page), clean(&[r(1)], None));
}

#[test]
fn case_07_of_a_run_only_its_two_documents_are_read_and_no_marker_is_opened() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Running);
    write(&tmp.marker(&r(0)), b"");
    tmp.hand(&r(1), RunStatus::Running);
    let marker_of_r0 = ActiveRunMarker {
        format: ActiveRunMarker::FORMAT,
        space: r(0).space,
        workflow: r(0).workflow,
        run_id: r(0).run_id,
    };
    write(&tmp.marker(&r(1)), &json(&marker_of_r0));
    for n in [0, 1] {
        assert!(!exists(&format!("{}/workflow.yaml", tmp.dir(&r(n)))));
        assert!(!exists(&format!("{}/steps", tmp.dir(&r(n)))));
    }

    for query in [wf(5), wf(5).active()] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), clean(&[r(1), r(0)], None), "{query:?}");
        assert_summaries(
            &page,
            &[(r(1), RunStatus::Running), (r(0), RunStatus::Running)],
        );
    }
}
