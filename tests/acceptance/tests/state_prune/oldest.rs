//! Cases 6 to 16: the runs, the oldest first (specification, PO1 to PO8).

use pero_contracts::RunId;
use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_state::{ForeignEntries, OldRuns, RunRemoval};

use crate::scenes::{five, standings};
use crate::support::{
    ListRefused, Out, Tmp, folder, id, later, link, list_refused, made, page, parked_name, plus, r,
    rr, rs, t0, write,
};

#[test]
fn case_06_a_page_holds_the_oldest_runs_and_names_its_last_run_when_one_follows() {
    let tmp = Tmp::new();
    five(&tmp);

    assert_eq!(tmp.old_runs(None, 2), page(&rs(0, 1), Some(&r(1))));
    assert_eq!(tmp.old_runs(Some(&r(1)), 2), page(&rs(2, 3), Some(&r(3))));
    assert_eq!(tmp.old_runs(Some(&r(3)), 2), page(&[r(4)], None));
    assert_eq!(tmp.old_runs(None, 5), page(&rs(0, 4), None));
    assert_eq!(tmp.old_runs(None, 6), page(&rs(0, 4), None));
}

#[test]
fn case_07_the_limit_0_is_taken_as_1() {
    let tmp = Tmp::new();
    five(&tmp);

    assert_eq!(tmp.old_runs(None, 0), page(&[r(0)], Some(&r(0))));
}

#[test]
fn case_08_one_answer_holds_at_most_1000_runs() {
    let tmp = Tmp::new();
    for n in 0..=1000 {
        tmp.empty(&r(n));
    }

    let first_thousand = page(&rs(0, 999), Some(&r(999)));
    assert_eq!(first_thousand.runs.len(), 1_000);
    let answer = tmp.old_runs(None, u32::MAX);
    assert!(answer == first_thousand, "old_runs(None, u32::MAX)");
    let answer = tmp.old_runs(None, 1001);
    assert!(answer == first_thousand, "old_runs(None, 1001)");
    assert_eq!(tmp.old_runs(Some(&r(999)), 1000), page(&[r(1000)], None));
}

#[test]
fn case_09_the_order_is_by_run_id_then_space_then_workflow() {
    let tmp = Tmp::new();
    let first_of_t0 = RunRef {
        run_id: RunId::new(t0(), 0),
        ..r(0)
    };
    let second_of_t0 = RunRef {
        run_id: RunId::new(t0(), 5),
        ..r(0)
    };
    let made_in_this_order = [
        rr("b", "w", 1),
        rr("a", "w", 1),
        rr("a", "v", 1),
        rr("z", "z", 0),
        rr("a", "a", 2),
        first_of_t0.clone(),
        second_of_t0.clone(),
    ];
    for run in &made_in_this_order {
        tmp.empty(run);
    }

    // The order as the case writes it down.
    let expected = [
        first_of_t0,
        rr("z", "z", 0),
        second_of_t0,
        rr("a", "v", 1),
        rr("a", "w", 1),
        rr("b", "w", 1),
        rr("a", "a", 2),
    ];
    // The same order, from the `Ord` of the three types.
    let mut sorted = made_in_this_order.to_vec();
    sorted.sort_by(|a, b| {
        a.run_id
            .cmp(&b.run_id)
            .then_with(|| a.space.cmp(&b.space))
            .then_with(|| a.workflow.cmp(&b.workflow))
    });
    assert_eq!(sorted, expected);

    assert_eq!(tmp.old_runs(None, 100), page(&expected, None));
}

#[test]
fn case_10_after_is_compared_by_the_order_alone_and_need_not_name_a_run() {
    let tmp = Tmp::new();
    five(&tmp);

    assert_eq!(
        tmp.old_runs(Some(&rr("aaa", "aaa", 2)), 10),
        page(&rs(2, 4), None)
    );
    assert_eq!(
        tmp.old_runs(Some(&rr("zzz", "zzz", 2)), 10),
        page(&rs(3, 4), None)
    );
    let between = RunRef {
        run_id: RunId::new(plus(t0(), 90), 0),
        ..r(0)
    };
    assert_eq!(tmp.old_runs(Some(&between), 10), page(&rs(2, 4), None));
    assert_eq!(tmp.old_runs(Some(&r(4)), 10), page(&[], None));
    assert_eq!(tmp.old_runs(Some(&rr("a", "a", 99)), 10), page(&[], None));
}

#[test]
fn case_11_a_walk_gives_every_run_exactly_once_whatever_the_limit_is() {
    let tmp = Tmp::new();
    let runs = [
        r(0),
        r(1),
        r(2),
        rr("team", "billing", 1),
        rr("sandbox", "portal-export", 0),
        rr("sandbox", "portal-export", 3),
        rr("sandbox", "nightly", 2),
    ];
    for run in &runs {
        tmp.empty(run);
    }
    let expected = [
        rr("sandbox", "portal-export", 0),
        r(0),
        rr("team", "billing", 1),
        r(1),
        rr("sandbox", "nightly", 2),
        r(2),
        rr("sandbox", "portal-export", 3),
    ];

    for limit in [1, 2, 3, 7, 1000] {
        let answers = tmp.walk(limit);
        let Some((last, earlier)) = answers.split_last() else {
            panic!("the walk with the limit {limit} gave no answer");
        };
        assert_eq!(last.next, None, "the limit {limit}");
        for answer in earlier {
            assert_eq!(
                answer.next.as_ref(),
                answer.runs.last(),
                "the limit {limit}: {answer:?}"
            );
        }
        for answer in &answers {
            assert!(
                answer.runs.len() <= limit as usize,
                "the limit {limit}: {answer:?}"
            );
            assert_eq!(
                answer.foreign,
                ForeignEntries::default(),
                "the limit {limit}"
            );
        }
        let walked: Vec<RunRef> = answers
            .iter()
            .flat_map(|answer| answer.runs.iter().cloned())
            .collect();
        assert_eq!(walked, expected, "the limit {limit}");
    }
}

#[test]
fn case_12_a_run_folder_is_listed_whatever_it_holds() {
    let tmp = Tmp::new();
    standings(&tmp);
    let before = tmp.seen();

    let mut runs = rs(0, 6);
    runs.push(r(8));
    assert_eq!(tmp.old_runs(None, 100), page(&runs, None));

    tmp.assert_unchanged(&before, "old_runs");
}

#[test]
fn case_13_nothing_outside_runs_is_looked_at() {
    let tmp = Tmp::new();
    for n in 0..=2 {
        tmp.empty(&r(n));
    }
    write(&tmp.active(), b"a plain file");
    write(&format!("{}/workflows", tmp.root()), b"a plain file");

    assert_eq!(tmp.old_runs(None, 100), page(&rs(0, 2), None));
}

#[test]
fn case_14_what_is_not_of_the_layout_is_counted_and_never_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    made(&store, &r(1), RunStatus::Success);
    let out_run = out.run(&r(6));
    let out_wf = out.wf(&r(6));
    let out_space = out.space(&r(6));

    let wf = tmp.wf();
    let team = tmp.space_of(&r(0));
    let runs = tmp.runs();
    // In `WF`: three names that start with a dot, which are passed over, and four foreign
    // entries.
    write(&format!("{}/kept.txt", tmp.parked(&r(0))), b"parked");
    folder(&format!("{wf}/.hidden"));
    write(&format!("{wf}/.x.tmp"), b"x");
    write(
        &format!("{wf}/{}", id(5)),
        b"a file with the name of a run id",
    );
    link(&out_run, &format!("{wf}/{}", id(6)));
    folder(&format!("{wf}/2026-13-40T25-61-61Z_k7f2"));
    folder(&format!("{wf}/notes"));
    // In `RUNS/team`: three foreign entries.
    write(&format!("{team}/billing"), b"a file");
    folder(&format!("{team}/Bad"));
    link(&out_wf, &format!("{team}/linked"));
    // In `RUNS`: three foreign entries.
    write(&format!("{runs}/readme.txt"), b"a file");
    folder(&format!("{runs}/Bad"));
    link(&out_space, &format!("{runs}/other"));
    assert_eq!(
        format!("{wf}/{}", parked_name(&id(0))),
        tmp.parked(&r(0)),
        "the parked name lies in the workflow folder"
    );

    let outside = out.picture();
    let before = tmp.seen();
    let foreign = ForeignEntries {
        count: 10,
        first: Some(format!("{runs}/Bad")),
    };

    assert_eq!(
        tmp.old_runs(None, 100),
        OldRuns {
            runs: vec![r(1)],
            next: None,
            foreign: foreign.clone(),
        }
    );
    assert_eq!(
        tmp.old_runs(Some(&r(1)), 100),
        OldRuns {
            runs: Vec::new(),
            next: None,
            foreign,
        }
    );

    tmp.assert_unchanged(&before, "old_runs");
    out.assert_unchanged(&outside);
}

#[test]
fn case_15_a_regular_file_at_runs_is_not_a_folder() {
    let tmp = Tmp::new();
    write(&tmp.runs(), b"a plain file");
    let before = tmp.seen();

    let error = tmp.old_runs_refused(None, 10);
    assert_eq!(list_refused(&error), ListRefused::NotAFolder(tmp.runs()));

    tmp.assert_unchanged(&before, "old_runs");
}

#[test]
fn case_15_a_link_at_runs_is_not_a_folder_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    link(&out.runs(&r(0)), &tmp.runs());
    let outside = out.picture();
    let before = tmp.seen();

    let error = tmp.old_runs_refused(None, 10);
    assert_eq!(list_refused(&error), ListRefused::NotAFolder(tmp.runs()));

    tmp.assert_unchanged(&before, "old_runs");
    out.assert_unchanged(&outside);
}

#[test]
fn case_16_removing_runs_of_an_earlier_page_does_not_disturb_the_later_pages() {
    let tmp = Tmp::new();
    five(&tmp);

    let first = tmp.old_runs(None, 2);
    assert_eq!(first, page(&rs(0, 1), Some(&r(1))));
    for n in 0..=1 {
        let removal = tmp.remove(&r(n), later());
        assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");
    }

    assert_eq!(
        tmp.old_runs(first.next.as_ref(), 2),
        page(&rs(2, 3), Some(&r(3)))
    );
    let removal = tmp.remove(&r(3), later());
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");

    assert_eq!(tmp.old_runs(Some(&r(2)), 10), page(&[r(4)], None));
}
