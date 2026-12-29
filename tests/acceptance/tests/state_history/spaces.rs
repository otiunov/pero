//! Cases 17 to 21: several workflows and spaces (specification, HS2, HS3, HO1, HO8, E2).

use pero_contracts::state::RunStatus;

use crate::scenes::{five, six, six_made};
use crate::support::{
    QueryExt, Tmp, assert_summaries, clean, empty, exists, r_down, refs, shown, sp, wf, wf_of,
    write,
};

#[test]
fn case_17_a_set_of_spaces_is_listed_in_the_order_of_the_run_list() {
    let tmp = Tmp::new();
    six_made(&tmp, RunStatus::Success);
    let six = six();

    let page = tmp.list(&sp(&["a", "b", "z"], 50));

    assert_eq!(shown(&page), clean(&six, None));
    assert_summaries(&page, &six.clone().map(|x| (x, RunStatus::Success)));
}

#[test]
fn case_18_a_walk_over_a_set_of_spaces_gives_every_run_once() {
    let tmp = Tmp::new();
    six_made(&tmp, RunStatus::Success);

    let pages = tmp.walk(&sp(&["a", "b", "z"], 1));

    assert_eq!(pages.len(), 6);
    let mut joined = Vec::new();
    for page in &pages {
        let runs = refs(page);
        assert_eq!(runs.len(), 1);
        assert_eq!(shown(page), clean(&runs, page.answer.next.as_ref()));
        joined.extend(runs);
    }
    assert_eq!(joined, six());
}

#[test]
fn case_19_the_scope_decides_whose_runs_are_listed() {
    let tmp = Tmp::new();
    six_made(&tmp, RunStatus::Success);
    let [s1, s2, s3, s4, s5, s6] = six();

    let page = tmp.list(&sp(&["a"], 50));
    assert_eq!(shown(&page), clean(&[s2.clone(), s3.clone(), s4, s6], None));

    let page = tmp.list(&sp(&["b", "nowhere"], 50));
    assert_eq!(shown(&page), clean(std::slice::from_ref(&s5), None));

    let page = tmp.list(&sp(&["z", "b"], 50));
    assert_eq!(shown(&page), clean(&[s1, s5], None));

    let page = tmp.list(&wf_of("a", "v", 50));
    assert_eq!(shown(&page), clean(&[s2, s3], None));

    let page = tmp.list(&wf_of("a", "nowhere", 50));
    assert_eq!(shown(&page), empty());

    let page = tmp.list(&wf_of("nowhere", "v", 50));
    assert_eq!(shown(&page), empty());
}

#[test]
fn case_20_the_empty_set_of_spaces_gives_the_empty_page_whatever_is_at_the_data_root() {
    // (a) The data root of case 17.
    let tmp = Tmp::new();
    six_made(&tmp, RunStatus::Success);
    for query in [sp(&[], 5), sp(&[], 5).active()] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), empty(), "(a) {query:?}");
    }

    // (b) A plain file at the data root.
    let tmp = Tmp::new();
    write(tmp.root(), b"x");
    for query in [sp(&[], 5), sp(&[], 5).active()] {
        let page = tmp.list(&query);
        assert_eq!(shown(&page), empty(), "(b) {query:?}");
    }
}

#[test]
fn case_21_the_runs_of_a_workflow_that_was_never_accepted_are_listed() {
    let tmp = Tmp::new();
    five(&tmp);
    assert!(!exists(&format!("{}/workflows", tmp.root())));

    let page = tmp.list(&wf(50));

    assert_eq!(shown(&page), clean(&r_down(4, 0), None));
}
