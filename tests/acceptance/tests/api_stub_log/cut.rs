//! Cases 22 to 25: the cut forward read (specification, LF2 point 3, LF3 and LT1; 013, B15;
//! note 151.5 of 021).
//!
//! No test writes the value of `RUN_LOG_SLACK`. Every log of these cases is built from the
//! constant (`seeds::scan` and its neighbours, through `support::slack`), and every expected
//! position is a formula of it: `S` below is `slack()`, a line `q` has 34 bytes and a line `n`
//! has 36. So the cases follow the constant when a later task changes it.
//!
//! Every request is `log(alice, RO, fetch; attempt 1, after a, search "needle", limit L)`
//! unless the case says otherwise; “the first answer” has `a` equal to 0, and “the second”
//! has `a` equal to the `next` that the test cases give for the first, never to a number that
//! an answer of the stub held.

use crate::seeds::{Entry, a, dry, full, n, near, one, part_log, q, ro, scan, times, with};
use crate::support::{
    ALICE, Item, Members, assert_log, assert_walk, got, items, m, number, slack, start,
};

/// The bytes of the line `q`, by the table of the entries.
const Q: u64 = 34;
/// The bytes of the line `n`, by the table of the entries.
const N: u64 = 36;

/// The limits `L` of the cases.
const LIMITS: [u32; 3] = [1, 2, 3];

/// `attempt 1, after a, search "needle", limit L`.
fn needle(after: u64, limit: u32) -> Members {
    m().attempt(1).after(after).search("needle").limit(limit)
}

/// `n@p`: the line `n` at this position.
fn n_at(position: u64) -> Vec<Item> {
    items![n @ position]
}

#[test]
fn case_22_a_cut_answer_can_hold_no_entry_and_ask_to_read_on() {
    let sl = slack();
    for limit in LIMITS {
        let l = u64::from(limit);
        let what = format!("SCAN({l})");
        let s = start(one(scan(l).on(a())));
        assert_eq!(number(scan(l).len()), l + 2 + sl, "{what}: its entries");
        let cut_at = Q * (l + 1 + sl);

        // A body with no entry and with `more` true.
        assert_log(
            &format!("{what}: the first answer"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit)),
            &got(items![], cut_at).more(),
        );
        assert_log(
            &format!("{what}: the second answer"),
            &s.log(ALICE, &ro(), "fetch", needle(cut_at, limit)),
            &got(n_at(cut_at), cut_at + N),
        );
        // With a limit of one more the window reaches the line, in one answer.
        assert_log(
            &format!("{what}: from 0 with the limit L + 1"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit + 1)),
            &got(n_at(cut_at), cut_at + N),
        );
        s.assert_unchanged();
    }

    // With the default limit.
    let s = start(one(scan(200).on(a())));
    assert_log(
        "SCAN(200): the first answer without a limit",
        &s.log(
            ALICE,
            &ro(),
            "fetch",
            m().attempt(1).after(0).search("needle"),
        ),
        &got(items![], Q * (201 + sl)).more(),
    );
    s.assert_unchanged();
}

#[test]
fn case_23_a_cut_answer_can_hold_entries_and_a_next_that_is_not_right_after_them() {
    let sl = slack();
    for limit in LIMITS {
        let l = u64::from(limit);

        let what = format!("PART({l})");
        let s = start(one(part_log(l).on(a())));
        assert_eq!(number(part_log(l).len()), l + 2 + sl, "{what}: its entries");
        let cut_at = N + Q * (l + sl);
        // A `next` that is not right after the last entry of the answer.
        assert_log(
            &format!("{what}: the first answer"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit)),
            &got(n_at(0), cut_at).more(),
        );
        assert_log(
            &format!("{what}: the second answer"),
            &s.log(ALICE, &ro(), "fetch", needle(cut_at, limit)),
            &got(n_at(cut_at), 2 * N + Q * (l + sl)),
        );
        s.assert_unchanged();

        let what = format!("FULL({l})");
        let s = start(one(full(l).on(a())));
        assert_eq!(number(full(l).len()), l + 2 + sl, "{what}: its entries");
        let cut_at = N * l + Q * (sl + 1);
        // `L` entries and a cut.
        let first: Vec<Item> = (0..l).map(|k| (n(), N * k)).collect();
        assert_log(
            &format!("{what}: the first answer"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit)),
            &got(first, cut_at).more(),
        );
        assert_log(
            &format!("{what}: the second answer"),
            &s.log(ALICE, &ro(), "fetch", needle(cut_at, limit)),
            &got(n_at(cut_at), N * (l + 1) + Q * (sl + 1)),
        );
        s.assert_unchanged();
    }
}

#[test]
fn case_24_nothing_may_follow_a_cut_and_a_log_of_the_size_of_the_window_is_not_cut() {
    let sl = slack();
    for limit in LIMITS {
        let l = u64::from(limit);

        let what = format!("DRY({l})");
        let s = start(one(dry(l).on(a())));
        assert_eq!(number(dry(l).len()), l + 2 + sl, "{what}: its entries");
        let cut_at = Q * (l + 1 + sl);
        assert_log(
            &format!("{what}: the first answer"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit)),
            &got(items![], cut_at).more(),
        );
        // After an answer that asked the client to read on, nothing comes.
        assert_log(
            &format!("{what}: the second answer"),
            &s.log(ALICE, &ro(), "fetch", needle(cut_at, limit)),
            &got(items![], Q * (l + 2 + sl)),
        );
        s.assert_unchanged();

        // The log has exactly as many entries as the window, and the answer is not cut.
        let what = format!("NEAR({l})");
        let s = start(one(near(l).on(a())));
        assert_eq!(number(near(l).len()), l + 1 + sl, "{what}: its entries");
        assert_log(
            &format!("{what}: the first answer"),
            &s.log(ALICE, &ro(), "fetch", needle(0, limit)),
            &got(n_at(Q * (l + sl)), Q * (l + sl) + N),
        );
        s.assert_unchanged();
    }
}

#[test]
fn case_25_a_read_without_a_search_and_a_tail_are_never_cut() {
    let sl = slack();
    for limit in LIMITS {
        let l = u64::from(limit);
        let what = format!("SCAN({l})");
        let s = start(one(scan(l).on(a())));
        let needle_at = Q * (l + 1 + sl);

        // 1. Without a search.
        let answers = s.follow(ALICE, &ro(), "fetch", 1, m().limit(limit), scan(l).len());
        for (k, answer) in answers.iter().enumerate() {
            if answer.more {
                assert_eq!(
                    number(answer.entries.len()),
                    l,
                    "{what}: the answer number {k} of the walk has more and holds L entries"
                );
            }
        }
        let mut all: Vec<Item> = (0..=l + sl).map(|k| (q(), Q * k)).collect();
        all.extend(n_at(needle_at));
        assert_walk(
            &format!("{what}: the walk with the limit L and no search"),
            &answers,
            &all,
            needle_at + N,
        );

        // 2. Without `after`.
        assert_log(
            &format!("{what}: the tail of the search"),
            &s.log(ALICE, &ro(), "fetch", m().search("needle").limit(limit)),
            &got(n_at(needle_at), needle_at + N),
        );
        s.assert_unchanged();

        // A search from the end that passes over more lines than any window.
        let what = format!("n and q×({l}+5+S)");
        let ticks: Vec<Entry> = times(q(), l + 5 + sl);
        let s = start(one(with(n().on(a()), &ticks)));
        assert_log(
            &format!("{what}: the tail of the search"),
            &s.log(ALICE, &ro(), "fetch", m().search("needle").limit(limit)),
            &got(n_at(0), N + Q * (l + 5 + sl)),
        );
        s.assert_unchanged();

        let what = format!("DRY({l})");
        let s = start(one(dry(l).on(a())));
        assert_log(
            &format!("{what}: the tail of the search"),
            &s.log(ALICE, &ro(), "fetch", m().search("needle")),
            &got(items![], Q * (l + 2 + sl)),
        );
        s.assert_unchanged();
    }
}
