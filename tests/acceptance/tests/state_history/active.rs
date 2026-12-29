//! Cases 24 to 33: the runs that are not finished (specification, HA1 to HA3, HE1 to HE4,
//! HO3 to HO5, HF1, HF2, HF5, HG7, HG8).

use std::error::Error;

use pero_contracts::state::RunStatus;
use pero_state::{ListRunsError, RunStore};

use crate::scenes::{
    anomalies, assert_page_of_case_24, assert_page_of_case_28, foreign_of_anomalies, mixed,
    no_run_state, six, six_made,
};
use crate::support::{
    QueryExt, Said, Shown, Tmp, assert_summaries, clean, context, empty, folder, foreign, is_file,
    json, link, marker_name, r, r_down, ready, rr, shown, sp, state, wf, wf_of, write,
};

#[test]
fn case_24_active_only_lists_the_runs_of_the_scope_that_are_not_finished() {
    let tmp = Tmp::new();
    mixed(&tmp);
    // The markers of two other workflows are in `active`.
    assert!(is_file(&tmp.marker(&rr("team", "billing", 6))));
    assert!(is_file(&tmp.marker(&rr("sandbox", "portal-export", 7))));

    let page = tmp.list(&wf(50).active());

    assert_page_of_case_24(&page);
}

#[test]
fn case_25_active_only_over_spaces_is_paged_like_the_history() {
    let tmp = Tmp::new();
    mixed(&tmp);
    let billing = rr("team", "billing", 6);
    let sandbox = rr("sandbox", "portal-export", 7);

    let page = tmp.list(&sp(&["team"], 50).active());
    assert_eq!(
        shown(&page),
        clean(&[billing.clone(), r(5), r(3), r(1)], None)
    );
    assert_summaries(
        &page,
        &[
            (billing.clone(), RunStatus::Running),
            (r(5), RunStatus::Queued),
            (r(3), RunStatus::NeedsAttention),
            (r(1), RunStatus::Running),
        ],
    );

    let two_spaces = sp(&["team", "sandbox"], 2).active();
    let page = tmp.list(&two_spaces);
    assert_eq!(
        shown(&page),
        clean(&[sandbox, billing.clone()], Some(&billing))
    );

    let page = tmp.list(&two_spaces.clone().after(&billing));
    assert_eq!(shown(&page), clean(&[r(5), r(3)], Some(&r(3))));

    let page = tmp.list(&two_spaces.after(&r(3)));
    assert_eq!(shown(&page), clean(&[r(1)], None));

    let page = tmp.list(&sp(&["other"], 2).active());
    assert_eq!(shown(&page), empty());
}

#[test]
fn case_26_a_run_that_finished_leaves_the_active_list_and_stays_in_the_history() {
    let tmp = Tmp::new();
    let store = mixed(&tmp);
    ready(store.write_run_state(&state(&r(3), RunStatus::Success))).unwrap();

    let page = tmp.list(&wf(50).active());
    assert_eq!(shown(&page), clean(&[r(5), r(1)], None));

    let page = tmp.list(&wf(50));
    assert_eq!(shown(&page), clean(&r_down(5, 0), None));
    assert_summaries(
        &page,
        &[
            (r(5), RunStatus::Queued),
            (r(4), RunStatus::Cancelled),
            (r(3), RunStatus::Success),
            (r(2), RunStatus::Failed),
            (r(1), RunStatus::Running),
            (r(0), RunStatus::Success),
        ],
    );
}

#[test]
fn case_27_the_markers_are_listed_in_the_order_of_the_run_list() {
    let tmp = Tmp::new();
    six_made(&tmp, RunStatus::Queued);
    let six = six();
    let [_, s2, s3, s4, s5, _] = six.clone();

    let page = tmp.list(&sp(&["a", "b", "z"], 50).active());
    assert_eq!(shown(&page), clean(&six, None));
    assert_summaries(&page, &six.map(|x| (x, RunStatus::Queued)));

    let page = tmp.list(&sp(&["a", "b", "z"], 2).active().after(&s3));
    assert_eq!(shown(&page), clean(&[s4, s5.clone()], Some(&s5)));

    let page = tmp.list(&wf_of("a", "v", 50).active());
    assert_eq!(shown(&page), clean(&[s2, s3], None));
}

#[test]
fn case_28_what_is_not_a_run_that_is_not_finished_is_reported_beside_the_page() {
    let tmp = Tmp::new();
    anomalies(&tmp);

    let page = tmp.list(&wf(50).active());

    assert_page_of_case_28(&tmp, &page);
}

#[test]
fn case_29_a_page_reports_the_unlisted_of_its_range_and_every_page_the_same_foreign() {
    let tmp = Tmp::new();
    anomalies(&tmp);

    let pages = tmp.walk(&wf(1).active());

    let shown: Vec<Shown> = pages.iter().map(shown).collect();
    assert_eq!(
        shown,
        [
            Shown {
                runs: vec![r(5)],
                next: Some(r(5)),
                cut: false,
                unlisted: vec![(r(9), Said::NoRunState(tmp.run(&r(9))))],
                foreign: foreign_of_anomalies(&tmp),
            },
            Shown {
                runs: vec![r(1)],
                next: Some(r(1)),
                cut: false,
                unlisted: vec![
                    (r(4), Said::NoRunState(tmp.run(&r(4)))),
                    (r(2), Said::invalid_state(tmp.run(&r(2)))),
                ],
                foreign: foreign_of_anomalies(&tmp),
            },
            Shown {
                runs: vec![r(0)],
                next: None,
                cut: false,
                unlisted: Vec::new(),
                foreign: foreign_of_anomalies(&tmp),
            },
        ]
    );
}

#[test]
fn case_30_the_history_mode_does_not_look_at_the_markers() {
    let tmp = Tmp::new();
    anomalies(&tmp);

    let page = tmp.list(&wf(50));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![
                (r(4), Said::NoRunState(tmp.run(&r(4)))),
                (r(2), Said::invalid_state(tmp.run(&r(2)))),
            ],
            ..clean(&[r(5), r(3), r(1), r(0)], None)
        }
    );
    assert_summaries(
        &page,
        &[
            (r(5), RunStatus::Running),
            (r(3), RunStatus::Success),
            (r(1), RunStatus::Running),
            (r(0), RunStatus::Running),
        ],
    );
}

#[test]
fn case_31_a_marker_whose_run_is_not_reached_through_folders_is_unlisted() {
    // (a) A marker alone: nothing is at `ROOT/runs`.
    let tmp = Tmp::new();
    tmp.hand_marker(&r(0));
    let page = tmp.list(&wf(5).active());
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(0), Said::NoRunState(tmp.run(&r(0))))],
            ..empty()
        },
        "(a)"
    );

    // (b) As (a), and a plain file at `ROOT/runs`.
    let tmp = Tmp::new();
    tmp.hand_marker(&r(0));
    write(&tmp.runs(), b"x");
    let page = tmp.list(&wf(5).active());
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(0), Said::NotAFolder(tmp.runs()))],
            ..empty()
        },
        "(b)"
    );

    // (c) A link at the folder of the workflow, to the folder of another workflow.
    let tmp = Tmp::new();
    tmp.hand(&rr("team", "billing", 1), RunStatus::Running);
    tmp.hand_marker(&r(1));
    tmp.hand_marker(&r(2));
    link(&format!("{}/team/billing", tmp.runs()), &tmp.wf());
    let page = tmp.list(&wf(5).active());
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![
                (r(2), Said::NotAFolder(tmp.wf())),
                (r(1), Said::NotAFolder(tmp.wf())),
            ],
            ..empty()
        },
        "(c)"
    );

    // (d) A link at a run folder, to a folder outside the data root that holds the two
    // documents of the run.
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Running);
    tmp.hand_marker(&r(0));
    let elsewhere = format!("{}/elsewhere", tmp.path());
    write(
        &format!("{elsewhere}/run.json"),
        &json(&state(&r(3), RunStatus::Running)),
    );
    write(&format!("{elsewhere}/context.json"), &json(&context(&r(3))));
    link(&elsewhere, &tmp.dir(&r(3)));
    tmp.hand_marker(&r(3));

    let page = tmp.list(&wf(5).active());
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(3), Said::NotAFolder(tmp.dir(&r(3))))],
            ..clean(&[r(0)], None)
        },
        "(d), the active mode"
    );

    let page = tmp.list(&wf(5));
    assert_eq!(
        shown(&page),
        Shown {
            foreign: foreign(1, tmp.dir(&r(3))),
            ..clean(&[r(0)], None)
        },
        "(d), the history mode"
    );
}

#[test]
fn case_32_something_that_is_no_folder_at_active_fails_the_active_mode_alone() {
    // (a) A plain file at `ROOT/active`.
    let with_a_file = Tmp::new();
    folder(with_a_file.root());
    write(&with_a_file.active(), b"x");
    with_a_file.hand(&r(0), RunStatus::Success);

    // (b) A link at `ROOT/active`, to a folder that holds a file with the name of a marker.
    let with_a_link = Tmp::new();
    with_a_link.hand(&r(0), RunStatus::Running);
    let elsewhere = format!("{}/elsewhere/active", with_a_link.path());
    write(&format!("{elsewhere}/{}", marker_name(&r(0))), b"x");
    link(&elsewhere, &with_a_link.active());

    for (state, tmp) in [("(a)", &with_a_file), ("(b)", &with_a_link)] {
        for query in [wf(5).active(), sp(&["team"], 5).active()] {
            let error = tmp.refused(&query);
            assert!(
                matches!(&error, ListRunsError::NotAFolder { path } if *path == tmp.active()),
                "{state} {query:?}: {error:?}"
            );
            assert_eq!(
                error.to_string(),
                format!("the entry {} is not a folder", tmp.active()),
                "{state} {query:?}"
            );
            assert!(error.source().is_none(), "{state} {query:?}: {error:?}");
        }

        let page = tmp.list(&wf(5));
        assert_eq!(shown(&page), clean(&[r(0)], None), "{state}");
    }
}

#[test]
fn case_33_more_markers_without_a_run_than_the_slack_cut_the_page() {
    let tmp = Tmp::new();
    for n in 0..=2 {
        tmp.hand(&r(n), RunStatus::Running);
        tmp.hand_marker(&r(n));
    }
    for n in 10..=49 {
        tmp.hand_marker(&r(n));
    }

    let page = tmp.list(&wf(2).active());
    assert_eq!(
        shown(&page),
        Shown {
            runs: Vec::new(),
            next: Some(r(15)),
            cut: true,
            unlisted: no_run_state(&tmp, 49, 15),
            ..empty()
        }
    );
    assert_eq!(page.unlisted.len(), 35);

    let page = tmp.list(&wf(2).active().after(&r(15)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: no_run_state(&tmp, 14, 10),
            ..clean(&[r(2), r(1)], Some(&r(1)))
        }
    );

    let page = tmp.list(&wf(2).active().after(&r(1)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
}
