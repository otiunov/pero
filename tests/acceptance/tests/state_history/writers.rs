//! Cases 61, 62 and 65: what other writers leave between and beside the calls
//! (specification, HO9, HS4, HE4, HG5).

use std::fs;

use pero_contracts::state::RunStatus;

use crate::scenes::five;
use crate::support::{QueryExt, Tmp, clean, is_file, made, r, shown, wf};

#[test]
fn case_61_a_run_that_is_created_during_a_walk_is_not_in_its_later_pages() {
    let tmp = Tmp::new();
    let store = five(&tmp);

    let page = tmp.list(&wf(2));
    assert_eq!(shown(&page), clean(&[r(4), r(3)], Some(&r(3))));

    made(&store, &r(9), RunStatus::Running);

    let page = tmp.list(&wf(2).after(&r(3)));
    assert_eq!(shown(&page), clean(&[r(2), r(1)], Some(&r(1))));

    let page = tmp.list(&wf(2));
    assert_eq!(shown(&page), clean(&[r(9), r(4)], Some(&r(4))));
}

#[test]
fn case_62_a_run_that_is_removed_during_a_walk_is_not_in_its_later_pages() {
    let tmp = Tmp::new();
    for n in 0..=4 {
        tmp.hand(&r(n), RunStatus::Success);
    }

    let page = tmp.list(&wf(2));
    assert_eq!(shown(&page), clean(&[r(4), r(3)], Some(&r(3))));

    // The run folder is below the temporary folder of this test.
    fs::remove_dir_all(tmp.dir(&r(2))).unwrap();

    let page = tmp.list(&wf(2).after(&r(3)));
    assert_eq!(shown(&page), clean(&[r(1), r(0)], None));

    fs::remove_dir_all(tmp.dir(&r(1))).unwrap();

    // The address of the cursor names no run any more.
    let page = tmp.list(&wf(2).after(&r(1)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
}

#[test]
fn case_65_the_marker_of_a_finished_run_is_passed_over_and_stays() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Running);
    tmp.hand_marker(&r(0));
    tmp.hand(&r(1), RunStatus::Failed);
    tmp.hand_marker(&r(1));
    let before = tmp.tree();

    let page = tmp.list(&wf(5).active());
    assert_eq!(shown(&page), clean(&[r(0)], None));

    let page = tmp.list(&wf(5));
    assert_eq!(shown(&page), clean(&[r(1), r(0)], None));

    assert_eq!(tmp.tree(), before);
    assert!(is_file(&tmp.marker(&r(1))));
}
