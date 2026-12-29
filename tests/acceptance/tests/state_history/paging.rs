//! Cases 9 to 16: one workflow, page by page (specification, HS1, HS4, HO1 to HO8, E1).

use pero_contracts::api::{MAX_RUN_LIST_LIMIT, RunRef};
use pero_contracts::state::RunStatus;

use crate::scenes::{assert_page_of_case_9, five};
use crate::support::{QueryExt, Tmp, at, clean, empty, id, r, r_down, refs, rr, shown, wf};

#[test]
fn case_09_a_page_holds_the_newest_runs_and_names_the_last_one_as_next() {
    let tmp = Tmp::new();
    five(&tmp);

    let page = tmp.list(&wf(2));

    assert_page_of_case_9(&page);
}

#[test]
fn case_10_after_continues_behind_the_address_and_the_last_page_has_no_next() {
    let tmp = Tmp::new();
    five(&tmp);

    let page = tmp.list(&wf(2).after(&r(3)));
    assert_eq!(shown(&page), clean(&[r(2), r(1)], Some(&r(1))));

    let page = tmp.list(&wf(2).after(&r(1)));
    assert_eq!(shown(&page), clean(&[r(0)], None));

    let page = tmp.list(&wf(2).after(&r(0)));
    assert_eq!(shown(&page), empty());
}

#[test]
fn case_11_next_is_present_exactly_when_a_run_follows_the_page() {
    let tmp = Tmp::new();
    five(&tmp);

    let page = tmp.list(&wf(5));
    assert_eq!(shown(&page), clean(&r_down(4, 0), None));

    let page = tmp.list(&wf(6));
    assert_eq!(shown(&page), clean(&r_down(4, 0), None));

    let page = tmp.list(&wf(4));
    assert_eq!(shown(&page), clean(&r_down(4, 1), Some(&r(1))));
}

#[test]
fn case_12_the_limit_0_is_taken_as_1() {
    let tmp = Tmp::new();
    five(&tmp);

    let page = tmp.list(&wf(0));

    assert_eq!(shown(&page), clean(&[r(4)], Some(&r(4))));
}

#[test]
fn case_13_after_need_not_name_a_run() {
    let tmp = Tmp::new();
    five(&tmp);

    let between = at("team", "portal-export", "2026-12-10T03-02-30Z_zzzz");
    let page = tmp.list(&wf(10).after(&between));
    assert_eq!(shown(&page), clean(&r_down(2, 0), None));

    let page = tmp.list(&wf(10).after(&r(99)));
    assert_eq!(shown(&page), clean(&r_down(4, 0), None));
}

#[test]
fn case_14_after_is_compared_by_the_list_order_alone() {
    let tmp = Tmp::new();
    five(&tmp);
    assert_eq!(id(2).as_str(), "2026-12-10T03-02-00Z_0000");

    let expected: [(RunRef, Vec<RunRef>); 4] = [
        (rr("team", "a", 2), r_down(2, 0)),
        (rr("team", "z", 2), r_down(1, 0)),
        (rr("zzz", "portal-export", 2), r_down(1, 0)),
        (rr("aaa", "zzz", 2), r_down(2, 0)),
    ];
    for (x, runs) in expected {
        let page = tmp.list(&wf(10).after(&x));
        assert_eq!(shown(&page), clean(&runs, None), "after {x:?}");
    }
}

#[test]
fn case_15_a_walk_gives_every_run_once_in_order_whatever_the_limit() {
    let tmp = Tmp::new();
    five(&tmp);

    for (limit, calls) in [(2, 3), (1, 5), (500, 1)] {
        let pages = tmp.walk(&wf(limit));

        assert_eq!(pages.len(), calls, "the limit {limit}");
        let mut joined = Vec::new();
        for page in &pages {
            let runs = refs(page);
            assert_eq!(
                shown(page),
                clean(&runs, page.answer.next.as_ref()),
                "the limit {limit}: a page is not clean"
            );
            joined.extend(runs);
        }
        assert_eq!(joined, r_down(4, 0), "the limit {limit}");
    }
}

#[test]
fn case_16_the_largest_page_holds_500_runs_whatever_the_limit_above_it() {
    let tmp = Tmp::new();
    for n in 0..=519 {
        tmp.hand(&r(n), RunStatus::Success);
    }
    assert_eq!(id(5).as_str(), "2026-12-10T03-05-00Z_0000");
    assert_eq!(id(519).as_str(), "2026-12-10T11-39-00Z_0000");
    assert_eq!(MAX_RUN_LIST_LIMIT, 500);

    for limit in [500, 501, 4_000_000_000] {
        let page = tmp.list(&wf(limit));

        assert_eq!(page.answer.runs.len(), 500, "the limit {limit}");
        assert_eq!(
            shown(&page),
            clean(&r_down(519, 20), Some(&r(20))),
            "the limit {limit}"
        );
    }

    let page = tmp.list(&wf(500).after(&r(20)));
    assert_eq!(page.answer.runs.len(), 20);
    assert_eq!(shown(&page), clean(&r_down(19, 0), None));
}
