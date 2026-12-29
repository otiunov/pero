//! Cases 46 to 52: the search (specification, SR1 to SR9, GA7; 013, B17).

use std::path::Path;

use pero_contracts::api::LogItem;
use pero_contracts::step_log::{LogEntry, LogStream};
use pero_wrapper::{LogEncoder, LogFile, Mask};

use crate::support::{
    Expected, RequestExt, Scene, assert_read, att, e1, e2, e2_items, e4, e5, entries, file_e2,
    file_e3, file_many, g3, item, line, log, m, m_items, no_attempt, not_a_position, req, said, ts,
    want,
};

#[test]
fn case_46_the_search_is_for_the_bytes_of_the_text_inside_the_text_of_one_entry() {
    let scene = Scene::one(&file_e2());

    let rows = [
        ("page", entries![e1@0, e4@131]),
        ("retry", entries![e5@176]),
        // The case of letters counts.
        ("Page", entries![]),
        // The text lies across two entries of one line: no entries are joined.
        ("page 2 (retry)", entries![]),
        // The marker and the time of a line are not searched.
        ("out", entries![]),
        ("03:00", entries![]),
        // The empty text is no search.
        ("", e2_items()),
    ];
    for (text, items) in rows {
        scene.expect(
            &format!("case 46, {text:?}"),
            &req().search(text),
            &want(items, 214),
        );
    }

    scene.expect(
        "case 46, a space, from the position 0",
        &req().attempt(1).after(0).search(" "),
        &want(entries![e1@0, e2@45, e4@131, e5@176], 214),
    );
}

#[test]
fn case_47_lines_that_do_not_hold_the_text_count_against_no_limit() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 47, the tail",
        &req().search("page").limit(1),
        &want(entries![e4@131], 214),
    );
    scene.expect(
        "case 47, from the position 0",
        &req().attempt(1).after(0).search("page").limit(1),
        &want(entries![e1@0], 131).more(),
    );
    scene.expect(
        "case 47, from the position 131",
        &req().attempt(1).after(131).search("page").limit(1),
        &want(entries![e4@131], 214),
    );
    scene.expect(
        "case 47, from the position 176",
        &req().attempt(1).after(176).search("page"),
        &want(entries![], 214),
    );
    scene.expect(
        "case 47, the letter e",
        &req().attempt(1).after(0).search("e").limit(2),
        &want(entries![e1@0, e2@45], 97).more(),
    );
}

#[test]
fn case_48_the_note_is_offered_whenever_a_search_passes_it() {
    let scene = Scene::one(&file_e3());

    let rows = [
        (req().search("page"), entries![e1@0, g3@45, e4@131]),
        (req().search("bye"), entries![g3@45]),
        (req().search("retry"), entries![g3@45, e5@176]),
        // The text of the note itself is not searched: it is offered as every time.
        (req().search("bytes="), entries![g3@45]),
        (req().search("page").limit(1), entries![e4@131]),
        (req().search("page").limit(2), entries![g3@45, e4@131]),
        (
            req().attempt(1).after(0).search("retry"),
            entries![g3@45, e5@176],
        ),
        (req().attempt(1).after(131).search("bye"), entries![]),
        (req().attempt(1).after(97).search("bye"), entries![g3@45]),
        // On the word of design review 2 (its finding 10): the note under a search text
        // that no line can hold, 16 385 times `x` (SR9 with SR6).
        (req().search(&"x".repeat(16_385)), entries![g3@45]),
    ];
    for (index, (request, items)) in rows.into_iter().enumerate() {
        scene.expect(
            &format!("case 48, request {}", index + 1),
            &request,
            &want(items, 244),
        );
    }
}

/// Whether the text of `m(n)` holds the text.
fn m_holds(n: u64, text: &str) -> bool {
    format!("n{n:04}").contains(text)
}

/// The entries `m(n)` with their positions for these numbers.
fn m_of(numbers: &[u64]) -> Vec<LogItem> {
    numbers.iter().map(|n| item(m(*n), 35 * n)).collect()
}

#[test]
fn case_49_a_search_over_many_lines_ends_at_the_limit_of_entries() {
    let scene = Scene::one(&file_many());

    // 100 entries, `m(1400)@49000` to `m(1499)@52465`.
    let hundred = m_items(1400, 1499);
    assert_eq!(hundred.len(), 100);
    assert_eq!(hundred[0].position.get(), 49_000);
    assert_eq!(hundred[99].position.get(), 52_465);
    scene.expect("case 49, n14", &req().search("n14"), &want(hundred, 52_500));

    // 10 entries from `m(1490)@52150` on.
    let ten = m_items(1490, 1499);
    assert_eq!(ten[0].position.get(), 52_150);
    scene.expect("case 49, n149", &req().search("n149"), &want(ten, 52_500));

    // The lines that hold a 7, from the start: the first 200 of them, and `next` is the
    // position of the one that the limit refused.
    let with_7: Vec<u64> = (0..1500).filter(|n| m_holds(*n, "7")).collect();
    assert_eq!(with_7.len(), 366);
    let (first, rest) = with_7.split_at(200);
    assert_eq!((first[0], first[199], rest[0]), (7, 766, 767));
    let first = m_of(first);
    assert_eq!(first[0].position.get(), 245);
    assert_eq!(first[199].position.get(), 26_810);
    scene.expect(
        "case 49, a 7 from the position 0",
        &req().attempt(1).after(0).search("7"),
        &want(first, 26_845).more(),
    );

    // 166 entries, the first `m(767)@26845`.
    let rest = m_of(rest);
    assert_eq!(rest.len(), 166);
    assert_eq!(rest[0].position.get(), 26_845);
    scene.expect(
        "case 49, a 7 from the position 26845",
        &req().attempt(1).after(26_845).search("7"),
        &want(rest, 52_500),
    );
}

#[test]
fn case_50_no_form_of_a_character_is_made_equal_to_another() {
    let at = "2026-12-10T03:00:01.000Z";
    // `é` as the bytes C3 A9.
    let a = || line(at, LogStream::Out, false, "caf\u{e9}");
    // `e` followed by U+0301, the combining acute accent.
    let b = || line(at, LogStream::Out, false, "cafe\u{301}");
    let c = || line(at, LogStream::Out, false, "CAF\u{c9}");
    assert_eq!("caf\u{e9}".as_bytes(), b"caf\xC3\xA9");
    let scene = Scene::one(&log(None, &[a(), b(), c()]));

    let rows = [
        ("\u{e9}", entries![a@0]),
        ("e", entries![b@35]),
        ("\u{c9}", entries![c@71]),
        ("\u{301}", entries![b@35]),
        ("CAF", entries![c@71]),
    ];
    for (text, items) in rows {
        scene.expect(
            &format!("case 50, {text:?}"),
            &req().search(text),
            &want(items, 106),
        );
    }
}

#[test]
fn case_51_the_store_returns_and_searches_the_text_as_the_wrapper_masked_it() {
    let scene = Scene::new(&[att(1, false)]);
    // A made-up value, as the test cases name it.
    let mask = Mask::new(["hunter2"]);
    let mut encoder = LogEncoder::new(&mask);
    let path = scene.log(1);
    let mut file = LogFile::create(Path::new(&path)).unwrap();

    // (1) The file holds its header and nothing else.
    scene.expect("case 51 (1)", &req(), &want(entries![], 0));

    // (2) Two lines of output, of which the first holds the value.
    let mut out = Vec::new();
    encoder.push(
        ts("2026-12-10T03:00:02.500Z"),
        LogStream::Out,
        b"login with hunter2 ok\nnext line\n",
        &mut out,
    );
    file.append(&out).unwrap();

    // What the encoder wrote, decoded line by line, with the positions of the lines.
    let mut expected = Vec::new();
    let mut position = 0;
    for line in out.split_inclusive(|byte| *byte == b'\n') {
        let entry = LogEntry::decode(&line[..line.len() - 1]).unwrap();
        expected.push(item(entry, position));
        position += line.len() as u64;
    }
    assert_eq!(expected.len(), 2, "case 51: the lines of `out`");
    assert_eq!(expected[1].position.get(), 47, "case 51: the first line");
    let LogEntry::Line(first) = &expected[0].entry else {
        panic!("case 51: the first line of `out` is a note");
    };
    assert_eq!(first.text, "login with *** ok");

    let whole = scene.got(&req());
    assert_read(
        "case 51 (2), the tail",
        &whole,
        &want(expected.clone(), out.len() as u64),
    );
    for item in &whole.answer.entries {
        let LogEntry::Line(line) = &item.entry else {
            panic!("case 51 (2): the answer holds a note");
        };
        assert!(
            !line.text.contains("hunter2"),
            "case 51 (2): {:?}",
            line.text
        );
    }
    scene.expect(
        "case 51 (2), the search for the value",
        &req().search("hunter2"),
        &want(entries![], out.len() as u64),
    );
    scene.expect(
        "case 51 (2), the search for the mask",
        &req().search("***"),
        &want(vec![expected[0].clone()], out.len() as u64),
    );
}

#[test]
fn case_52_no_error_holds_the_search_text() {
    let scene = Scene::three();

    let error = scene.refused(&req().attempt(9).search("hunter2"));
    assert_eq!(said(&error), no_attempt(Some(9)), "case 52");
    assert!(!error.to_string().contains("hunter2"), "case 52: {error}");
    assert!(
        !format!("{error:?}").contains("hunter2"),
        "case 52: {error:?}"
    );

    let error = scene.refused(&req().attempt(1).after(1).search("hunter2"));
    assert_eq!(said(&error), not_a_position(scene.log(1), 1), "case 52");
    assert!(!error.to_string().contains("hunter2"), "case 52: {error}");
    assert!(
        !format!("{error:?}").contains("hunter2"),
        "case 52: {error:?}"
    );
}
