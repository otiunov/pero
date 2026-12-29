//! Cases 44 to 52: foreign entries and links (specification, HD1 to HD5, HF1 to HF5, HR1,
//! HS2, E6).

use std::error::Error;

use pero_contracts::state::RunStatus;
use pero_state::{ListRunsError, StorageError};

use crate::scenes::{foreign_entries, foreign_of_the_workflow};
use crate::support::{
    QueryExt, Shown, Tmp, clean, context, empty, folder, foreign, id, json, link, made,
    marker_name, r, r_down, rr, shown, sp, state, wf, wf_of, write,
};

#[test]
fn case_44_what_is_no_run_folder_in_the_folder_of_a_workflow_is_counted_and_never_opened() {
    let tmp = Tmp::new();
    foreign_entries(&tmp);
    let before = tmp.tree();

    let page = tmp.list(&wf(50));

    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign(5, format!("{}/{}", tmp.wf(), id(7))),
            ..clean(&r_down(2, 0), None)
        }
    );
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_45_every_page_reports_the_same_foreign_entries() {
    let tmp = Tmp::new();
    foreign_entries(&tmp);

    let page = tmp.list(&wf(1));
    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign_of_the_workflow(&tmp),
            ..clean(&[r(2)], Some(&r(2)))
        }
    );

    let page = tmp.list(&wf(1).after(&r(2)));
    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign_of_the_workflow(&tmp),
            ..clean(&[r(1)], Some(&r(1)))
        }
    );
}

/// The state of case 46: `FOREIGN`, and three entries in the folder of the space `team` that
/// are no workflow folder.
fn foreign_in_the_space(tmp: &Tmp) {
    foreign_entries(tmp);
    let team = format!("{}/team", tmp.runs());
    write(&format!("{team}/reports"), b"x");
    link(&format!("{team}/billing"), &format!("{team}/linked"));
    folder(&format!("{team}/Bad.Name"));
}

#[test]
fn case_46_what_is_no_workflow_folder_in_the_folder_of_a_space_is_counted() {
    let tmp = Tmp::new();
    foreign_in_the_space(&tmp);

    let page = tmp.list(&sp(&["team"], 50));

    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign(8, format!("{}/team/Bad.Name", tmp.runs())),
            ..clean(&[rr("team", "billing", 3), r(2), r(1), r(0)], None)
        }
    );
}

#[test]
fn case_47_a_link_or_a_file_at_the_folder_of_the_workflow_gives_no_runs() {
    let tmp = Tmp::new();
    foreign_in_the_space(&tmp);

    for name in ["linked", "reports"] {
        let page = tmp.list(&wf_of("team", name, 50));

        assert_eq!(
            shown(&page),
            Shown {
                foreign: foreign(1, format!("{}/team/{name}", tmp.runs())),
                ..empty()
            },
            "the workflow {name}"
        );
    }
}

#[test]
fn case_48_a_link_at_the_folder_of_a_space_gives_no_runs() {
    let tmp = Tmp::new();
    foreign_entries(&tmp);
    let mirror = format!("{}/mirror", tmp.runs());
    link(&format!("{}/sandbox", tmp.runs()), &mirror);

    let page = tmp.list(&sp(&["mirror", "sandbox"], 50));
    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign(1, mirror.clone()),
            ..clean(&[rr("sandbox", "adhoc", 4)], None)
        }
    );

    let page = tmp.list(&wf_of("mirror", "adhoc", 50));
    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign(1, mirror),
            ..empty()
        }
    );
}

#[test]
fn case_49_something_that_is_no_folder_at_runs_fails_the_history_mode() {
    // (a) A plain file at `ROOT/runs`.
    let with_a_file = Tmp::new();
    folder(with_a_file.root());
    write(&with_a_file.runs(), b"x");

    // (b) A link at `ROOT/runs`, to a folder that holds a run.
    let with_a_link = Tmp::new();
    let elsewhere = format!("{}/elsewhere/runs", with_a_link.path());
    let run_folder = format!("{elsewhere}/team/portal-export/{}", id(0));
    write(
        &format!("{run_folder}/run.json"),
        &json(&state(&r(0), RunStatus::Success)),
    );
    write(
        &format!("{run_folder}/context.json"),
        &json(&context(&r(0))),
    );
    link(&elsewhere, &with_a_link.runs());

    for (state, tmp) in [("(a)", &with_a_file), ("(b)", &with_a_link)] {
        for query in [wf(5), sp(&["team"], 5)] {
            let error = tmp.refused(&query);
            assert!(
                matches!(&error, ListRunsError::NotAFolder { path } if *path == tmp.runs()),
                "{state} {query:?}: {error:?}"
            );
            assert_eq!(
                error.to_string(),
                format!("the entry {} is not a folder", tmp.runs()),
                "{state} {query:?}"
            );
            assert!(error.source().is_none(), "{state} {query:?}: {error:?}");
        }
    }

    let page = with_a_file.list(&sp(&[], 5));
    assert_eq!(shown(&page), empty());
}

#[test]
fn case_50_a_data_root_that_is_a_plain_file_is_a_refusal_of_the_storage() {
    let tmp = Tmp::new();
    write(tmp.root(), b"x");

    for (query, place) in [(wf(5), tmp.runs()), (wf(5).active(), tmp.active())] {
        let error = tmp.refused(&query);
        assert!(
            matches!(
                &error,
                ListRunsError::Storage(StorageError::Inspect { path, .. }) if *path == place
            ),
            "{query:?}: {error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!("cannot look at the file {place}"),
            "{query:?}"
        );
        assert!(error.source().is_some(), "{query:?}: {error:?}");
    }
}

#[test]
fn case_51_the_data_root_itself_may_be_reached_through_a_link() {
    let tmp = Tmp::new();
    let real = format!("{}/real", tmp.path());
    folder(&real);
    link(&real, tmp.root());
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);

    for query in [wf(5), wf(5).active()] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), clean(&[r(0)], None), "{query:?}");
    }
}

#[test]
fn case_52_a_name_that_starts_with_a_dot_is_passed_over_in_every_folder() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Running);
    tmp.hand_marker(&r(0));
    let hidden_run = format!("{}/.{}", tmp.wf(), id(1));
    write(
        &format!("{hidden_run}/run.json"),
        &json(&state(&r(1), RunStatus::Running)),
    );
    write(
        &format!("{hidden_run}/context.json"),
        &json(&context(&r(1))),
    );
    folder(&format!("{}/team/.hidden/{}", tmp.runs(), id(2)));
    write(&format!("{}/team/.DS_Store", tmp.runs()), b"x");
    write(&format!("{}/.DS_Store", tmp.wf()), b"x");
    write(
        &format!("{}/.{}.tmp", tmp.active(), marker_name(&r(0))),
        b"x",
    );

    for query in [
        wf(5),
        sp(&["team"], 5),
        wf(5).active(),
        sp(&["team"], 5).active(),
    ] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), clean(&[r(0)], None), "{query:?}");
    }
}
