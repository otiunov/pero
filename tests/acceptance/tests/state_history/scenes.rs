//! The states that more than one case starts from (`SIX`, `FIVE`, `MIXED`, `ANOMALIES`,
//! `DAMAGED`, `FOREIGN` and the state of case 55), and the pages that case 76 asks for again
//! on a runtime. No tests.

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_state::{FileStore, ForeignEntries, RunPage};

use crate::support::{
    Said, Shown, Tmp, assert_summaries, at, clean, context, folder, foreign, id, json, link, made,
    marker_name, r, r_down, rr, shown, state, write,
};

/// `SIX` of the test cases: the six addresses of section 8 of 013, `[s1, s2, s3, s4, s5, s6]`,
/// in the order of its table, which is the order of the run list.
pub fn six() -> [RunRef; 6] {
    [
        at("z", "z", "2026-12-11T03-00-02Z_aaaa"),
        at("a", "v", "2026-12-10T03-00-02Z_k7f3"),
        at("a", "v", "2026-12-10T03-00-02Z_k7f2"),
        at("a", "w", "2026-12-10T03-00-02Z_k7f2"),
        at("b", "w", "2026-12-10T03-00-02Z_k7f2"),
        at("a", "a", "2025-01-01T00-00-00Z_zzzz"),
    ]
}

/// `made(x, status)` for the six addresses of `SIX`, from `s6` to `s1`. Returns the store
/// that made them.
pub fn six_made(tmp: &Tmp, status: RunStatus) -> FileStore {
    let store = tmp.store();
    for address in six().iter().rev() {
        made(&store, address, status);
    }
    store
}

/// `FIVE` of the test cases: `made(r(n), Success)` for n from 0 to 4. Returns the store that
/// made them.
pub fn five(tmp: &Tmp) -> FileStore {
    let store = tmp.store();
    for n in 0..=4 {
        made(&store, &r(n), RunStatus::Success);
    }
    store
}

/// `MIXED` of the test cases. Returns the store that made it.
pub fn mixed(tmp: &Tmp) -> FileStore {
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Success);
    made(&store, &r(1), RunStatus::Running);
    made(&store, &r(2), RunStatus::Failed);
    made(&store, &r(3), RunStatus::NeedsAttention);
    made(&store, &r(4), RunStatus::Cancelled);
    made(&store, &r(5), RunStatus::Queued);
    made(&store, &rr("team", "billing", 6), RunStatus::Running);
    made(
        &store,
        &rr("sandbox", "portal-export", 7),
        RunStatus::Queued,
    );
    store
}

/// `ANOMALIES` of the test cases, by hand.
pub fn anomalies(tmp: &Tmp) {
    for n in [0, 1, 2, 3, 5] {
        tmp.hand(&r(n), RunStatus::Running);
        tmp.hand_marker(&r(n));
    }
    write(&tmp.run(&r(3)), &json(&state(&r(3), RunStatus::Success)));
    write(&tmp.run(&r(2)), b"");
    write(&tmp.marker(&r(1)), b"");

    folder(&tmp.dir(&r(4)));
    write(&tmp.context(&r(4)), &json(&context(&r(4))));
    tmp.hand_marker(&r(4));

    tmp.hand_marker(&r(9));

    let active = tmp.active();
    write(&format!("{active}/.{}.tmp", marker_name(&r(8))), b"x");
    folder(&tmp.marker(&r(7)));
    link(&tmp.marker(&r(5)), &tmp.marker(&r(6)));
    write(&format!("{active}/notes.txt"), b"x");
}

/// `DAMAGED` of the test cases, by hand.
pub fn damaged(tmp: &Tmp) {
    for n in [0, 4, 5, 7, 8, 9, 10, 11] {
        tmp.hand(&r(n), RunStatus::Success);
    }
    write(&tmp.run(&r(11)), b"");
    let whole = json(&state(&r(10), RunStatus::Success));
    write(&tmp.run(&r(10)), &whole[..20]);
    write(&tmp.run(&r(9)), b"{}");
    let text = String::from_utf8(json(&state(&r(8), RunStatus::Success))).unwrap();
    assert_eq!(text.matches("\"format\": 1").count(), 1, "{text}");
    write(
        &tmp.run(&r(8)),
        text.replace("\"format\": 1", "\"format\": 2").as_bytes(),
    );
    write(&tmp.run(&r(7)), &json(&state(&r(0), RunStatus::Success)));
    write(&tmp.context(&r(5)), b"");
    write(
        &tmp.context(&r(4)),
        &json(&context(&rr("team", "billing", 4))),
    );

    write(&tmp.run(&r(6)), &json(&state(&r(6), RunStatus::Success)));

    write(&tmp.context(&r(3)), &json(&context(&r(3))));
    folder(&tmp.run(&r(3)));

    let outside = format!("{}/outside.json", tmp.path());
    write(&outside, &json(&state(&r(2), RunStatus::Success)));
    write(&tmp.context(&r(2)), &json(&context(&r(2))));
    link(&outside, &tmp.run(&r(2)));

    let outside_context = format!("{}/outside-context.json", tmp.path());
    write(&outside_context, &json(&context(&r(1))));
    write(&tmp.run(&r(1)), &json(&state(&r(1), RunStatus::Success)));
    link(&outside_context, &tmp.context(&r(1)));
}

/// The eleven unlisted entries of `DAMAGED`, in the order of the list (case 34).
pub fn damaged_unlisted(tmp: &Tmp) -> Vec<(RunRef, Said)> {
    vec![
        (r(11), Said::invalid_state(tmp.run(&r(11)))),
        (r(10), Said::invalid_state(tmp.run(&r(10)))),
        (r(9), Said::invalid_state(tmp.run(&r(9)))),
        (
            r(8),
            Said::Unsupported {
                path: tmp.run(&r(8)),
                kind: "run state",
            },
        ),
        (
            r(7),
            Said::Misplaced {
                path: tmp.run(&r(7)),
                kind: "run state",
            },
        ),
        (r(6), Said::NoRunContext(tmp.context(&r(6)))),
        (r(5), Said::invalid_context(tmp.context(&r(5)))),
        (
            r(4),
            Said::Misplaced {
                path: tmp.context(&r(4)),
                kind: "run context",
            },
        ),
        (r(3), Said::NotAFile(tmp.run(&r(3)))),
        (r(2), Said::NotAFile(tmp.run(&r(2)))),
        (r(1), Said::NotAFile(tmp.context(&r(1)))),
    ]
}

/// `FOREIGN` of the test cases, by hand.
pub fn foreign_entries(tmp: &Tmp) {
    for n in 0..=2 {
        tmp.hand(&r(n), RunStatus::Success);
    }
    tmp.hand(&rr("team", "billing", 3), RunStatus::Success);
    tmp.hand(&rr("sandbox", "adhoc", 4), RunStatus::Success);

    let wf = tmp.wf();
    write(&format!("{wf}/notes.txt"), b"x");
    folder(&format!("{wf}/not-a-run-id"));
    folder(&format!("{wf}/2026-13-40T25-61-61Z_k7f2"));
    write(&format!("{wf}/{}", id(7)), b"x");
    link(
        &tmp.dir(&rr("team", "billing", 3)),
        &format!("{wf}/{}", id(8)),
    );
    write(&format!("{wf}/.{}.tmp", id(9)), b"x");
}

/// `foreign` of every page of the workflow in `FOREIGN` (case 44): the count 5 and the path
/// of the file whose name is the text of `id(7)`.
pub fn foreign_of_the_workflow(tmp: &Tmp) -> ForeignEntries {
    foreign(5, format!("{}/{}", tmp.wf(), id(7)))
}

/// The state of case 55, by hand: `r(0)` to `r(2)`, and 40 newer run folders, `r(10)` to
/// `r(49)`, that are empty.
pub fn leftovers(tmp: &Tmp) {
    for n in 0..=2 {
        tmp.hand(&r(n), RunStatus::Success);
    }
    for n in 10..=49 {
        folder(&tmp.dir(&r(n)));
    }
}

/// `(r(n), NoRunState { RUN(r(n)) })` for every `n` from `first` down to `last`.
pub fn no_run_state(tmp: &Tmp, first: u64, last: u64) -> Vec<(RunRef, Said)> {
    r_down(first, last)
        .into_iter()
        .map(|address| {
            let path = tmp.run(&address);
            (address, Said::NoRunState(path))
        })
        .collect()
}

/// The page of case 9: `FIVE`, `wf(2)`.
pub fn assert_page_of_case_9(page: &RunPage) {
    assert_eq!(shown(page), clean(&[r(4), r(3)], Some(&r(3))));
    assert_summaries(
        page,
        &[(r(4), RunStatus::Success), (r(3), RunStatus::Success)],
    );
}

/// The page of case 24: `MIXED`, `wf(50).active()`.
pub fn assert_page_of_case_24(page: &RunPage) {
    assert_eq!(shown(page), clean(&[r(5), r(3), r(1)], None));
    assert_summaries(
        page,
        &[
            (r(5), RunStatus::Queued),
            (r(3), RunStatus::NeedsAttention),
            (r(1), RunStatus::Running),
        ],
    );
}

/// `foreign` of every page of the active mode in `ANOMALIES` (cases 28 and 29).
pub fn foreign_of_anomalies(tmp: &Tmp) -> ForeignEntries {
    foreign(3, format!("{}/notes.txt", tmp.active()))
}

/// The page of case 28: `ANOMALIES`, `wf(50).active()`.
pub fn assert_page_of_case_28(tmp: &Tmp, page: &RunPage) {
    assert_eq!(
        shown(page),
        Shown {
            runs: vec![r(5), r(1), r(0)],
            next: None,
            cut: false,
            unlisted: vec![
                (r(9), Said::NoRunState(tmp.run(&r(9)))),
                (r(4), Said::NoRunState(tmp.run(&r(4)))),
                (r(2), Said::invalid_state(tmp.run(&r(2)))),
            ],
            foreign: foreign_of_anomalies(tmp),
        }
    );
    assert_summaries(
        page,
        &[
            (r(5), RunStatus::Running),
            (r(1), RunStatus::Running),
            (r(0), RunStatus::Running),
        ],
    );
}

/// The page of the first call of case 55: the state of `leftovers`, `wf(2)`.
pub fn assert_first_page_of_case_55(tmp: &Tmp, page: &RunPage) {
    assert_eq!(
        shown(page),
        Shown {
            runs: Vec::new(),
            next: Some(r(15)),
            cut: true,
            unlisted: no_run_state(tmp, 49, 15),
            ..clean(&[], None)
        }
    );
    assert_eq!(page.unlisted.len(), 35);
}
