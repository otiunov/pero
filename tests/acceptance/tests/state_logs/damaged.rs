//! Cases 53 to 57: lines of a log file that are no entries (specification, DL1 to DL4, PO2,
//! SR9, decision D10).

use crate::support::{
    Expected, HEAD, RequestExt, Scene, cr, e1, e3, e4, entries, file_d1, file_d2, file_d3, joined,
    long, req, want,
};

#[test]
fn case_53_a_damaged_line_is_passed_over_counted_and_keeps_its_place() {
    let scene = Scene::one(&file_d1());

    let whole = want(entries![e1@0, e4@58], 103).damaged(1, 45);
    scene.expect("case 53, the tail", &req(), &whole);
    scene.expect("case 53, after 0", &req().attempt(1).after(0), &whole);
    // The position of the damaged line is a position of the log.
    scene.expect(
        "case 53, after 45",
        &req().attempt(1).after(45),
        &want(entries![e4@58], 103).damaged(1, 45),
    );
    // The read starts after the damaged line: it is not examined and not counted.
    scene.expect(
        "case 53, after 58",
        &req().attempt(1).after(58),
        &want(entries![e4@58], 103),
    );
    // From the end, the damaged line is examined before the limit refuses e1.
    scene.expect(
        "case 53, limit 1",
        &req().limit(1),
        &want(entries![e4@58], 103).damaged(1, 45),
    );
    // From the start, the damaged line is examined before the limit refuses e4.
    scene.expect(
        "case 53, after 0 limit 1",
        &req().attempt(1).after(0).limit(1),
        &want(entries![e1@0], 58).more().damaged(1, 45),
    );
}

#[test]
fn case_54_with_a_search_a_line_that_does_not_hold_the_text_is_not_counted() {
    let scene = Scene::one(&file_d1());

    scene.expect(
        "case 54, page",
        &req().search("page"),
        &want(entries![e1@0, e4@58], 103),
    );
    // The damaged line holds the text before the place where the text of an entry begins,
    // so it does not hold it.
    scene.expect(
        "case 54, garbage",
        &req().search("garbage"),
        &want(entries![], 103),
    );
}

#[test]
fn case_55_every_kind_of_damaged_line_and_an_entry_as_it_is_in_the_file() {
    let scene = Scene::one(&file_d2());

    // A line that is not UTF-8, a line of no bytes and a note that is not at the place of
    // one are damaged. The carriage return at the end of a text stays.
    let whole = want(entries![e1@0, cr@128, e3@163], 197).damaged(3, 45);
    scene.expect("case 55, the tail", &req(), &whole);
    scene.expect("case 55, after 0", &req().attempt(1).after(0), &whole);
    // A line that is not UTF-8 is searched all the same.
    scene.expect(
        "case 55, page",
        &req().search("page"),
        &want(entries![e1@0], 197).damaged(1, 45),
    );
    scene.expect(
        "case 55, lines",
        &req().search("lines"),
        &want(entries![], 197).damaged(1, 83),
    );
    scene.expect(
        "case 55, done",
        &req().search("done"),
        &want(entries![e3@163], 197),
    );
}

#[test]
fn case_56_the_longest_entry_and_a_line_that_is_one_byte_too_long() {
    let scene = Scene::one(&file_d3());

    let whole = want(entries![e1@0, long@45, e3@32874], 32_908);
    let rows = [
        (req(), whole.clone()),
        (req().attempt(1).after(0), whole),
        // The line that is too long is damaged before it is searched.
        (req().search("y"), want(entries![], 32_908)),
        (req().search("done"), want(entries![e3@32874], 32_908)),
        (req().max_bytes(100), want(entries![e3@32874], 32_908)),
        (
            req().attempt(1).after(45).max_bytes(100),
            want(entries![long@45], 32_874).more(),
        ),
        // The text of `long`, 16 384 bytes, and one byte more, which no line can hold.
        (
            req().search(&"x".repeat(16_384)),
            want(entries![long@45], 32_908),
        ),
        (req().search(&"x".repeat(16_385)), want(entries![], 32_908)),
    ];
    for (index, (request, want)) in rows.into_iter().enumerate() {
        scene.expect(
            &format!("case 56, request {}", index + 1),
            &request,
            &want.damaged(1, 16_459),
        );
    }
}

#[test]
fn case_57_a_log_of_damaged_lines_alone() {
    let scene = Scene::one(&joined(&[HEAD, b"x\nx\nx\n"]));

    let all = want(entries![], 6).damaged(3, 0);
    scene.expect("case 57, the tail", &req(), &all);
    scene.expect("case 57, after 0", &req().attempt(1).after(0), &all);
    scene.expect(
        "case 57, after 2",
        &req().attempt(1).after(2),
        &want(entries![], 6).damaged(2, 2),
    );
}
