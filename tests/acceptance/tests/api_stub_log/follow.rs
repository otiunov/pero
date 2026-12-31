//! Cases 26 to 28: following a log (specification, LF4, LF5, LS6, LG4 and LE1; 013, B19 and
//! B20; 015, F7 and F8).
//!
//! Nothing here waits: a log grows only when the test calls `set_run`, on its own thread, and
//! the next request sees it. Where a case calls `set_run` between two answers of a walk, the
//! new log is a later version of the one before it, as 015, F7 and F6.3 describe one: more
//! entries at its end, or a longer dropped run under the one note. The `after` of a request
//! is the `next` that the test cases give for the answer before, written as a number.

use pero_contracts::step_log::LogEntry;

use crate::seeds::{
    Log, a, e1, e2, e5, e6, e7, held1, held2, log_e2, log_e3, log_e4, one, one_done, ro, run_done,
    run_of, txt,
};
use crate::support::{
    ALICE, Answer, Expected, Members, assert_log, assert_walk, doc, got, items, m, read, start,
};

#[test]
fn case_26_a_follower_gets_every_line_once_while_the_middle_is_dropped_twice() {
    let s = start(one(log_e2().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    let mut answers: Vec<(u64, Answer)> = Vec::new();
    let mut step = |what: &str, after: u64, members: Members, expected: Expected| {
        let answer = s.log(ALICE, &ro(), "fetch", members);
        assert_log(what, &answer, &expected);
        answers.push((after, answer));
    };

    // 1.
    step(
        "1: after 0, limit 2 of E2",
        0,
        from(0).limit(2),
        got(items![e1 @ 0, e2 @ 45], 97).more(),
    );
    // 2. The wrapper drops `e2` and `e3` and writes `e6`.
    s.set_run(run_of(log_e3().on(a())));
    step(
        "2: after 97, limit 1 of E3",
        97,
        from(97).limit(1),
        got(items![g3 @ 45], 131).more(),
    );
    // 3. It drops `e4` too and writes `e7`.
    s.set_run(run_of(log_e4().on(a())));
    step(
        "3: after 131 of E4",
        131,
        from(131),
        got(items![g4 @ 45, e5 @ 176, e6 @ 214, e7 @ 244], 277),
    );
    // 4. Nothing new, and the attempt has not ended.
    step("4: after 277 of E4", 277, from(277), got(items![], 277));
    // 5. The whole log.
    s.set_run(run_done(log_e4().on(a())));
    step(
        "5: after 277 of E4, ended",
        277,
        from(277),
        got(items![], 277).ended(),
    );

    // The lines that the follower got are `e1`, `e2`, `e5`, `e6` and `e7`, each once and in
    // order, and no `next` was below the `after` of its request. The position 45 came three
    // times, with `e2`, with `g3` and with `g4`: a position alone is no key of an entry.
    let mut lines = Vec::new();
    let mut at_45 = 0;
    for (number, (after, answer)) in answers.iter().enumerate() {
        let response = read(&format!("the answer {}", number + 1), answer);
        assert!(
            response.next.get() >= *after,
            "the next of the answer {} is below its after",
            number + 1
        );
        for item in &response.entries {
            if item.position.get() == 45 {
                at_45 += 1;
            }
            if matches!(item.entry, LogEntry::Line(_)) {
                lines.push(doc(&item.entry));
            }
        }
    }
    let expected: Vec<_> = [e1(), e2(), e5(), e6(), e7()]
        .iter()
        .map(|entry| entry.j())
        .collect();
    assert!(lines == expected, "the lines of the follower: {lines:?}");
    assert_eq!(at_45, 3, "the entries at the position 45");

    s.assert_state(&one_done(log_e4().on(a())));
}

#[test]
fn case_27_a_walk_gives_every_entry_once_and_in_order() {
    let limits = [
        m().limit(1),
        m().limit(2),
        m().limit(3),
        m().max_bytes(60),
        m().max_bytes(100),
        m(),
    ];
    for log in [log_e2(), log_e3(), log_e4(), txt()] {
        let s = start(one(log.on(a())));
        for members in &limits {
            let what = format!("the walk of {} with {}", log.name, members.show());
            let answers = s.follow(ALICE, &ro(), "fetch", 1, members.clone(), log.len());
            assert_walk(&what, &answers, &log.all(), log.end);
        }
        s.assert_unchanged();
    }

    // With a search, and no limit.
    let searched: [(Log, Vec<_>); 2] = [
        (log_e2(), items![e1 @ 0, e4 @ 131]),
        (log_e3(), items![e1 @ 0, g3 @ 45, e4 @ 131]),
    ];
    for (log, found) in searched {
        let s = start(one(log.on(a())));
        let answers = s.follow(ALICE, &ro(), "fetch", 1, m().search("page"), log.len());
        assert_walk(
            &format!("the walk of {} with the search page", log.name),
            &answers,
            &found,
            log.end,
        );
        s.assert_unchanged();
    }
}

#[test]
fn case_28_a_line_stays_cut_short_until_its_stream_goes_on() {
    let s = start(one(held1().on(a())));
    let from = |position: u64| m().attempt(1).after(position);

    // 1. The line has no end yet, and the answer does not say so.
    assert_log(
        "1: the tail of HELD1",
        &s.log(ALICE, &ro(), "fetch", m()),
        &got(items![h1 @ 0], 44),
    );
    // 2.
    assert_log(
        "2: after 44 of HELD1",
        &s.log(ALICE, &ro(), "fetch", from(44)),
        &got(items![], 44),
    );
    // 3. The stream goes on: the first entry has `continued`.
    s.set_run(run_of(held2().on(a())));
    let answer = s.log(ALICE, &ro(), "fetch", from(44));
    assert_log(
        "3: after 44 of HELD2",
        &answer,
        &got(items![h2 @ 44, h3 @ 87], 126),
    );
    let response = read("3: after 44 of HELD2", &answer);
    match response.entries.first().map(|item| &item.entry) {
        Some(LogEntry::Line(rest)) => {
            assert!(rest.continued, "the first entry continues a line");
            assert_eq!(
                format!("connecting as {}", rest.text),
                "connecting as portal-reader",
                "the texts of h1 and of h2, joined"
            );
        }
        other => panic!("3: the first entry is no line: {other:?}"),
    }
    // 4. The attempt ends.
    s.set_run(run_done(held2().on(a())));
    assert_log(
        "4: after 126 of HELD2, ended",
        &s.log(ALICE, &ro(), "fetch", from(126)),
        &got(items![], 126).ended(),
    );

    s.assert_state(&one_done(held2().on(a())));
}
