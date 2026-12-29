//! Cases 55 to 60: cut pages (specification, HO3 to HO6, HO8, HU1, E4).

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;

use crate::scenes::{assert_first_page_of_case_55, leftovers, no_run_state};
use crate::support::{QueryExt, Shown, Tmp, clean, folder, r, r_down, refs, shown, wf};

#[test]
fn case_55_more_leftover_folders_than_the_slack_cut_the_page() {
    let tmp = Tmp::new();
    leftovers(&tmp);

    let page = tmp.list(&wf(2));
    assert_first_page_of_case_55(&tmp, &page);

    let page = tmp.list(&wf(2).after(&r(15)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: no_run_state(&tmp, 14, 10),
            ..clean(&[r(2), r(1)], Some(&r(1)))
        }
    );

    let page = tmp.list(&wf(2).after(&r(1)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
}

#[test]
fn case_56_a_page_is_cut_exactly_when_the_candidates_do_not_fit_the_window() {
    let tmp = Tmp::new();
    leftovers(&tmp);

    // The window of the limit 10 is 43, and there are 43 candidates.
    let page = tmp.list(&wf(10));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: no_run_state(&tmp, 49, 10),
            ..clean(&[r(2), r(1), r(0)], None)
        }
    );
    assert_eq!(page.unlisted.len(), 40);

    // The window of the limit 8 is 41: it ends at `r(2)`.
    let page = tmp.list(&wf(8));
    assert_eq!(
        shown(&page),
        Shown {
            cut: true,
            unlisted: no_run_state(&tmp, 49, 10),
            ..clean(&[r(2)], Some(&r(2)))
        }
    );

    // The window of the limit 9 is 42: it ends at `r(1)`.
    let page = tmp.list(&wf(9));
    assert_eq!(
        shown(&page),
        Shown {
            cut: true,
            unlisted: no_run_state(&tmp, 49, 10),
            ..clean(&[r(2), r(1)], Some(&r(1)))
        }
    );
}

/// The state of case 57, by hand: `r(0)`, `r(50)` and `r(51)`, and an empty run folder for
/// every `n` from 10 to `last_leftover`. `oldest` says whether `r(0)` is there.
fn two_runs_before_leftovers(tmp: &Tmp, last_leftover: u64, oldest: bool) {
    if oldest {
        tmp.hand(&r(0), RunStatus::Success);
    }
    tmp.hand(&r(50), RunStatus::Success);
    tmp.hand(&r(51), RunStatus::Success);
    for n in 10..=last_leftover {
        folder(&tmp.dir(&r(n)));
    }
}

#[test]
fn case_57_a_cut_page_can_hold_as_many_runs_as_the_limit() {
    let tmp = Tmp::new();
    two_runs_before_leftovers(&tmp, 42, true);

    // The window is 35: the two runs and the 33 leftovers. `r(0)` is beyond it.
    let page = tmp.list(&wf(2));
    assert_eq!(
        shown(&page),
        Shown {
            cut: true,
            unlisted: no_run_state(&tmp, 42, 10),
            ..clean(&[r(51), r(50)], Some(&r(10)))
        }
    );
    assert_eq!(page.unlisted.len(), 33);

    let page = tmp.list(&wf(2).after(&r(10)));
    assert_eq!(shown(&page), clean(&[r(0)], None));
}

#[test]
fn case_58_a_window_that_holds_every_candidate_is_the_end_and_not_a_cut() {
    let tmp = Tmp::new();
    two_runs_before_leftovers(&tmp, 42, false);

    let page = tmp.list(&wf(2));

    assert_eq!(
        shown(&page),
        Shown {
            unlisted: no_run_state(&tmp, 42, 10),
            ..clean(&[r(51), r(50)], None)
        }
    );
    assert_eq!(page.unlisted.len(), 33);
}

#[test]
fn case_59_as_many_leftovers_as_the_slack_do_not_cut_the_page() {
    let tmp = Tmp::new();
    two_runs_before_leftovers(&tmp, 41, true);

    // The look-ahead passes the 32 leftovers and finds `r(0)`; they lie beyond `next`.
    let page = tmp.list(&wf(2));
    assert_eq!(shown(&page), clean(&[r(51), r(50)], Some(&r(50))));

    let page = tmp.list(&wf(2).after(&r(50)));
    assert_eq!(
        shown(&page),
        Shown {
            unlisted: no_run_state(&tmp, 41, 10),
            ..clean(&[r(0)], None)
        }
    );
    assert_eq!(page.unlisted.len(), 32);
}

#[test]
fn case_60_a_walk_over_cut_pages_gives_every_run_and_every_unlisted_address_once() {
    let tmp = Tmp::new();
    leftovers(&tmp);

    let pages = tmp.walk(&wf(2));

    assert_eq!(pages.len(), 3);
    let runs: Vec<RunRef> = pages.iter().flat_map(refs).collect();
    assert_eq!(runs, [r(2), r(1), r(0)]);
    let unlisted: Vec<RunRef> = pages
        .iter()
        .flat_map(|page| page.unlisted.iter().map(|entry| entry.run.clone()))
        .collect();
    assert_eq!(unlisted, r_down(49, 10));
}
