//! Cases 34 to 40: the runs that cannot be listed (specification, HE2, HE3, HE5, HE7, HU1,
//! HU2, HO4 to HO6, HC3, HC4, section 5.3, E3).

use std::error::Error;

use pero_contracts::state::RunStatus;

use crate::scenes::{damaged, damaged_unlisted};
use crate::support::{
    QueryExt, Said, Shown, Tmp, YAML, clean, context, folder, json, r, reason, shown, wf, write,
};

#[test]
fn case_34_every_run_that_cannot_be_listed_is_reported_with_its_reason() {
    let tmp = Tmp::new();
    damaged(&tmp);

    let page = tmp.list(&wf(50));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: damaged_unlisted(&tmp),
            ..clean(&[r(0)], None)
        }
    );
    assert_eq!(page.unlisted.len(), 11);
}

#[test]
fn case_35_an_unlisted_run_does_not_count_toward_the_limit() {
    let tmp = Tmp::new();
    damaged(&tmp);

    let page = tmp.list(&wf(1));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: damaged_unlisted(&tmp),
            ..clean(&[r(0)], None)
        }
    );
}

#[test]
fn case_36_a_reason_has_the_message_of_section_5_3() {
    let tmp = Tmp::new();
    damaged(&tmp);

    let page = tmp.list(&wf(50));

    let error = reason(&page, &r(11));
    assert_eq!(
        error.to_string(),
        format!("the file {} cannot be used", tmp.run(&r(11)))
    );
    assert!(error.source().is_some(), "{error:?}");

    let error = reason(&page, &r(7));
    assert_eq!(
        error.to_string(),
        format!(
            "the run state in the file {} belongs to another place",
            tmp.run(&r(7))
        )
    );
    assert!(error.source().is_none(), "{error:?}");

    let error = reason(&page, &r(6));
    assert_eq!(
        error.to_string(),
        format!(
            "the run has no run context: nothing is at {}",
            tmp.context(&r(6))
        )
    );
    assert!(error.source().is_none(), "{error:?}");

    let error = reason(&page, &r(4));
    assert_eq!(
        error.to_string(),
        format!(
            "the run context in the file {} belongs to another place",
            tmp.context(&r(4))
        )
    );
    assert!(error.source().is_none(), "{error:?}");

    let error = reason(&page, &r(3));
    assert_eq!(
        error.to_string(),
        format!("the entry {} is not a regular file", tmp.run(&r(3)))
    );
    assert!(error.source().is_none(), "{error:?}");
}

#[test]
fn case_37_the_first_reason_found_is_the_one_reported() {
    let tmp = Tmp::new();
    for n in 0..=4 {
        tmp.hand(&r(n), RunStatus::Success);
    }
    write(&tmp.run(&r(4)), b"");
    write(&tmp.context(&r(4)), b"");

    let page = tmp.list(&wf(2));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(4), Said::invalid_state(tmp.run(&r(4))))],
            ..clean(&[r(3), r(2)], Some(&r(2)))
        }
    );
}

/// The state of case 38, by hand: `r(0)` to `r(5)`, of which `r(3)` has an empty run state,
/// and an empty folder for `r(6)`.
fn a_damaged_run_and_a_leftover(tmp: &Tmp) {
    for n in 0..=5 {
        tmp.hand(&r(n), RunStatus::Success);
    }
    write(&tmp.run(&r(3)), b"");
    folder(&tmp.dir(&r(6)));
}

#[test]
fn case_38_a_page_reports_only_the_unlisted_runs_of_its_range() {
    let tmp = Tmp::new();
    a_damaged_run_and_a_leftover(&tmp);

    let page = tmp.list(&wf(2));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(6), Said::NoRunState(tmp.run(&r(6))))],
            ..clean(&[r(5), r(4)], Some(&r(4)))
        }
    );

    let page = tmp.list(&wf(2).after(&r(4)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(3), Said::invalid_state(tmp.run(&r(3))))],
            ..clean(&[r(2), r(1)], Some(&r(1)))
        }
    );

    let page = tmp.list(&wf(2).after(&r(1)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
}

#[test]
fn case_39_next_promises_a_run_that_can_be_listed() {
    let tmp = Tmp::new();
    a_damaged_run_and_a_leftover(&tmp);
    write(&tmp.run(&r(0)), b"");

    let page = tmp.list(&wf(2).after(&r(4)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![
                (r(3), Said::invalid_state(tmp.run(&r(3)))),
                (r(0), Said::invalid_state(tmp.run(&r(0)))),
            ],
            ..clean(&[r(2), r(1)], None)
        }
    );

    let page = tmp.list(&wf(1).after(&r(4)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![(r(3), Said::invalid_state(tmp.run(&r(3))))],
            ..clean(&[r(2)], Some(&r(2)))
        }
    );
}

#[test]
fn case_40_a_run_folder_without_a_run_state_is_reported_whatever_else_it_holds() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    write(&format!("{}/workflow.yaml", tmp.dir(&r(1))), YAML);
    write(&tmp.context(&r(1)), &json(&context(&r(1))));
    folder(&format!("{}/steps", tmp.dir(&r(1))));
    folder(&tmp.dir(&r(2)));

    let page = tmp.list(&wf(5));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: vec![
                (r(2), Said::NoRunState(tmp.run(&r(2)))),
                (r(1), Said::NoRunState(tmp.run(&r(1)))),
            ],
            ..clean(&[r(0)], None)
        }
    );
    let error = reason(&page, &r(2));
    assert_eq!(
        error.to_string(),
        format!("the run has no run state: nothing is at {}", tmp.run(&r(2)))
    );
    assert!(error.source().is_none(), "{error:?}");
}
