//! Cases 20 and 21: a long line in entries that continue each other, and the limits of the
//! contract (specification, LE1, LT2, LF2, LF4 and LQ1; 013, L3 to L5 and L7).
//!
//! `log` holds LT2 on each of these answers, the bound of the body among it
//! (`support::checked`). No request of these cases sends `after` together with `search`.

use pero_contracts::step_log::LogEntry;

use crate::seeds::{a, big, big_log, long, many, one, q, ro};
use crate::support::{
    ALICE, Item, Members, Outcome, assert_log, got, invalid, items, m, ok, read, start,
};

#[test]
fn case_20_a_long_line_comes_in_entries_that_continue_each_other() {
    let s = start(one(long().on(a())));
    let from = |position: u64| m().attempt(1).after(position);

    let tail = s.log(ALICE, &ro(), "fetch", m());
    assert_log("the tail of LONG", &tail, &long().whole());
    // The texts of the first three entries, joined, are the line as the command wrote it.
    let response = read("the tail of LONG", &tail);
    let mut joined = String::new();
    for (k, item) in response.entries.iter().take(3).enumerate() {
        match &item.entry {
            LogEntry::Line(line) => {
                assert_eq!(line.continued, k > 0, "the entry number {k} of LONG");
                joined.push_str(&line.text);
            }
            LogEntry::Gap(gap) => panic!("LONG has no note: {gap:?}"),
        }
    }
    let written = format!(
        "{}{}{}",
        "a".repeat(16_384),
        "b".repeat(16_384),
        "c".repeat(100)
    );
    assert!(joined == written, "the long line of LONG, joined");

    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (
                m(),
                ok(
                    items![l1 @ 0, l2 @ 16_414, l3 @ 32_828, l4 @ 32_958],
                    33_007,
                ),
            ),
            // The first entry has `continued`.
            (
                m().max_bytes(20_000),
                ok(items![l2 @ 16_414, l3 @ 32_828, l4 @ 32_958], 33_007),
            ),
            (m().max_bytes(100), ok(items![l4 @ 32_958], 33_007)),
            // The first entry is taken though it is larger.
            (
                from(0).max_bytes(100),
                got(items![l1 @ 0], 16_414).more().into(),
            ),
            (
                from(0).max_bytes(32_828),
                got(items![l1 @ 0, l2 @ 16_414], 32_828).more().into(),
            ),
            (
                from(0).max_bytes(32_827),
                got(items![l1 @ 0], 16_414).more().into(),
            ),
            (
                from(16_414),
                ok(items![l2 @ 16_414, l3 @ 32_828, l4 @ 32_958], 33_007),
            ),
            (from(16_384), invalid(16_384)),
            // A text across two entries is not found.
            (m().search("ab"), ok(items![], 33_007)),
            (m().search("bc"), ok(items![], 33_007)),
            (m().search("c"), ok(items![l3 @ 32_828], 33_007)),
            (m().search("a"), ok(items![l1 @ 0, l4 @ 32_958], 33_007)),
        ],
    );
    s.assert_unchanged();
}

/// “Entries `i` to `j`” of `MANY`: `q` at the positions `34 × k` for `k` from `i` to `j`.
fn ticks(first: u64, last: u64) -> Vec<Item> {
    (first..=last).map(|k| (q(), 34 * k)).collect()
}

/// “Entries `i` to `j`” of `BIG`: `big` at the positions `16414 × k` for `k` from `i` to `j`.
fn bigs(first: u64, last: u64) -> Vec<Item> {
    (first..=last).map(|k| (big(), 16_414 * k)).collect()
}

#[test]
fn case_21_an_answer_keeps_the_limits_of_the_contract() {
    let from = |position: u64| m().attempt(1).after(position);

    let s = start(one(many().on(a())));
    assert_eq!(many().len(), 1001);
    let mut rows: Vec<(Members, Outcome)> = vec![
        // 200 entries.
        (m(), ok(ticks(801, 1000), 34_034)),
        (from(0), got(ticks(0, 199), 6_800).more().into()),
        (
            from(0).limit(4_294_967_295),
            got(ticks(0, 999), 34_000).more().into(),
        ),
        (
            from(34_000).limit(4_294_967_295),
            ok(ticks(1000, 1000), 34_034),
        ),
    ];
    // 1000 entries.
    for limit in [1000, 1001, 4_294_967_295] {
        rows.push((m().limit(limit), ok(ticks(1, 1000), 34_034)));
    }
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();

    let s = start(one(big_log().on(a())));
    assert_eq!(big_log().len(), 65);
    let mut rows: Vec<(Members, Outcome)> = vec![
        // 15 entries, 246 210 bytes.
        (m(), ok(bigs(50, 64), 1_066_910)),
        // 62 entries.
        (m().max_bytes(1_034_081), ok(bigs(3, 64), 1_066_910)),
        (m().max_bytes(1), ok(bigs(64, 64), 1_066_910)),
        (from(0), got(bigs(0, 14), 246_210).more().into()),
        (
            from(0).max_bytes(4_294_967_295),
            got(bigs(0, 62), 1_034_082).more().into(),
        ),
    ];
    // 63 entries, 1 034 082 bytes.
    for max_bytes in [1_048_576, 4_294_967_295, 1_034_082] {
        rows.push((m().max_bytes(max_bytes), ok(bigs(2, 64), 1_066_910)));
    }
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();
}
