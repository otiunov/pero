//! Cases 17 to 19: the search (specification, LQ1 to LQ3 and LG2; 013, B17 and Q7).
//!
//! Every request of these cases that sends `after` together with `search` sends no `limit`,
//! and its log has at most 200 entries: the window of LF2 is then larger than the log,
//! whatever `RUN_LOG_SLACK` is (FS2), and no answer here is cut.

use pero_contracts::api::RunLogRequest;

use crate::seeds::{a, log_e2, log_e3, one, ro, txt};
use crate::support::{ALICE, Members, Outcome, assert_is, items, log_body, m, ok, refused, start};

#[test]
fn case_17_a_search_finds_the_lines_whose_text_holds_the_bytes() {
    let s = start(one(log_e2().on(a())));
    let page = || m().search("page");
    let from = |position: u64| m().attempt(1).after(position);
    // Each answer has the next 214 and no more.
    let mut rows = vec![
        (page(), ok(items![e1 @ 0, e4 @ 131], 214)),
        // The three lines that are passed over count against no limit.
        (page().limit(2), ok(items![e1 @ 0, e4 @ 131], 214)),
        (page().limit(1), ok(items![e4 @ 131], 214)),
        (page().max_bytes(90), ok(items![e1 @ 0, e4 @ 131], 214)),
        (page().max_bytes(89), ok(items![e4 @ 131], 214)),
        (m().search("done"), ok(items![e3 @ 97], 214)),
        (m().search("(retry)"), ok(items![e5 @ 176], 214)),
        (from(0).search("page"), ok(items![e1 @ 0, e4 @ 131], 214)),
        (from(45).search("page"), ok(items![e4 @ 131], 214)),
        (from(0).search("zzz"), ok(items![], 214)),
        (from(214).search("page"), ok(items![], 214)),
    ];
    // The case of letters counts; the stream, the time and the mark of a continued entry are
    // not searched; and nothing is a pattern.
    for text in ["Page", "out", "err", "2026", "+"] {
        rows.push((m().search(text), ok(items![], 214)));
    }
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();

    let s = start(one(txt().on(a())));
    // The search text is the JSON text that is sent. Each answer has the next 434 and no more.
    let sent = |json_text: &str| m().search_sent(json_text);
    let mut rows: Vec<(Members, Outcome)> = Vec::new();
    for text in [r#""\u001b[31m""#, r#""\t""#, r#""\r""#, r#""\u0007""#] {
        rows.push((sent(text), ok(items![x1 @ 0], 434)));
    }
    for text in [r#""\u00b5""#, r#""  ""#] {
        rows.push((sent(text), ok(items![x2 @ 62], 434)));
    }
    rows.extend([
        (sent(r#""Error""#), ok(items![x3 @ 114], 434)),
        (sent(r#""error""#), ok(items![x4 @ 155], 434)),
        (sent(r#""rror: disk""#), ok(items![x3 @ 114, x4 @ 155], 434)),
        // A text that looks like the stream of a line, and one that looks like a note.
        (sent(r#""out""#), ok(items![x6 @ 226], 434)),
        (sent(r#""gap""#), ok(items![x7 @ 289], 434)),
        (
            sent(r#""2026-12-10T03:00:09.000Z""#),
            ok(items![x6 @ 226, x7 @ 289], 434),
        ),
        // The time of a line is not searched.
        (sent(r#""2026-12-10T03:00:02""#), ok(items![], 434)),
        // No form of a character is made equal to another.
        (sent(r#""\u00e9""#), ok(items![x9 @ 399], 434)),
        (sent(r#""e\u0301""#), ok(items![x8 @ 363], 434)),
        (sent(r#""caf""#), ok(items![x8 @ 363, x9 @ 399], 434)),
    ]);
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();
}

#[test]
fn case_18_a_search_text_of_one_space_is_a_search_like_any_other() {
    let s = start(one(log_e2().on(a())));
    let with_a_space = || items![e1 @ 0, e2 @ 45, e4 @ 131, e5 @ 176];
    // A status 200 and not 400.
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m().search(" "), ok(with_a_space(), 214)),
            (m().attempt(1).after(0).search(" "), ok(with_a_space(), 214)),
        ],
    );
    s.assert_unchanged();

    let s = start(one(txt().on(a())));
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![(
            m().search(" "),
            ok(
                items![x1 @ 0, x2 @ 62, x3 @ 114, x4 @ 155, x6 @ 226, x7 @ 289],
                434,
            ),
        )],
    );
    // And the empty text is no request.
    let body = log_body(&ro(), "fetch", &m().search(""));
    assert_is(
        "run_log with an empty search",
        &s.call(ALICE, "run_log", &body),
        &refused::<RunLogRequest>(&body, 400),
    );
    s.assert_unchanged();
}

#[test]
fn case_19_the_note_is_offered_whenever_a_search_comes_to_it() {
    let s = start(one(log_e3().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    // Each answer has the next 244 and no more.
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (
                m().search("page"),
                ok(items![e1 @ 0, g3 @ 45, e4 @ 131], 244),
            ),
            // The note is an entry of the answer.
            (
                m().search("page").limit(2),
                ok(items![g3 @ 45, e4 @ 131], 244),
            ),
            (m().search("page").limit(1), ok(items![e4 @ 131], 244)),
            // The note alone.
            (m().search("zzz"), ok(items![g3 @ 45], 244)),
            (from(0).search("zzz"), ok(items![g3 @ 45], 244)),
            (from(97).search("zzz"), ok(items![g3 @ 45], 244)),
            (from(131).search("zzz"), ok(items![], 244)),
            (
                from(0).search("page"),
                ok(items![e1 @ 0, g3 @ 45, e4 @ 131], 244),
            ),
        ],
    );
    s.assert_unchanged();
}
