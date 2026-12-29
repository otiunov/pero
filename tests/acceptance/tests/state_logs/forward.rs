//! Cases 35 to 45: the entries from a position on, a request with `after`, and how a log is
//! followed while it grows and while its middle is dropped (specification, FW1 to FW7, VR5,
//! PO3; 013, B15, B16, B18 and B19; 015, F8).

use pero_contracts::api::{LogItem, RunLogRequest};
use pero_state::LogRead;

use crate::support::{
    Expected, RequestExt, Scene, assert_read, att, e1, e2, e2_items, e3, e3_items, e4, e5, e6, e7,
    entries, file_e1, file_e2, file_e3, file_e4, file_many, file_wide, g3, g4, line_of, m_items,
    not_a_position, req, w_items, want,
};

/// The request for the attempt 1 from this position on.
fn from(position: u64) -> RunLogRequest {
    req().attempt(1).after(position)
}

/// A *walk* of the test cases: the read from the position 0, then from the `next` of the
/// answer before while `more` is true. `limit` is the limit of every request.
fn walk(scene: &Scene, limit: Option<u32>) -> Vec<LogRead> {
    let mut answers: Vec<LogRead> = Vec::new();
    let mut position = 0;
    loop {
        assert!(answers.len() < 10_000, "the walk does not end");
        let request = match limit {
            Some(limit) => from(position).limit(limit),
            None => from(position),
        };
        let read = scene.got(&request);
        position = read.answer.next.get();
        let more = read.answer.more;
        answers.push(read);
        if !more {
            return answers;
        }
    }
}

/// The entries of all answers of a walk, one after the other.
fn joined_entries(answers: &[LogRead]) -> Vec<LogItem> {
    answers
        .iter()
        .flat_map(|read| read.answer.entries.iter().cloned())
        .collect()
}

#[test]
fn case_35_the_entries_from_a_position_on_up_to_the_limit_or_the_end() {
    let scene = Scene::one(&file_e2());

    scene.expect("case 35, after 0", &from(0), &want(e2_items(), 214));
    scene.expect(
        "case 35, after 0 limit 2",
        &from(0).limit(2),
        &want(entries![e1@0, e2@45], 97).more(),
    );
    scene.expect(
        "case 35, after 0 limit 3",
        &from(0).limit(3),
        &want(entries![e1@0, e2@45, e3@97], 131).more(),
    );
    scene.expect(
        "case 35, after 97",
        &from(97),
        &want(entries![e3@97, e4@131, e5@176], 214),
    );
    scene.expect(
        "case 35, after 176",
        &from(176),
        &want(entries![e5@176], 214),
    );
    scene.expect("case 35, after 214", &from(214), &want(Vec::new(), 214));
}

#[test]
fn case_36_the_limit_of_bytes_ends_an_answer_before_the_entry_that_does_not_fit() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 36, 96 bytes",
        &from(0).max_bytes(96),
        &want(entries![e1@0], 45).more(),
    );
    scene.expect(
        "case 36, 97 bytes",
        &from(0).max_bytes(97),
        &want(entries![e1@0, e2@45], 97).more(),
    );
    scene.expect(
        "case 36, 1 byte",
        &from(0).max_bytes(1),
        &want(entries![e1@0], 45).more(),
    );
}

#[test]
fn case_37_a_position_that_is_no_position_of_the_log_is_refused() {
    // (a) Inside an entry, beyond the end, and the largest number.
    let scene = Scene::one(&file_e2());
    for p in [1, 44, 46, 215, 18_446_744_073_709_551_615] {
        scene.expect_refused("case 37 (a)", &from(p), &not_a_position(scene.log(1), p));
    }

    // (b) In a log with a note: inside an entry before it and after it, and beyond the end.
    let scene = Scene::one(&file_e3());
    for p in [44, 132, 245] {
        scene.expect_refused("case 37 (b)", &from(p), &not_a_position(scene.log(1), p));
    }
}

#[test]
fn case_38_a_position_in_a_log_with_a_note() {
    let scene = Scene::one(&file_e3());

    let from_the_note = || want(entries![g3@45, e4@131, e5@176, e6@214], 244);
    let note_alone = || want(entries![g3@45], 131).more();
    let rows = [
        (from(0), want(e3_items(), 244)),
        (from(0).limit(1), want(entries![e1@0], 45).more()),
        (from(0).limit(2), want(entries![e1@0, g3@45], 131).more()),
        (from(45), from_the_note()),
        (from(45).limit(1), note_alone()),
        // Three positions inside the dropped middle: the answer starts with the note, below
        // `after`.
        (from(46), from_the_note()),
        (from(97), from_the_note()),
        (from(130), from_the_note()),
        (from(97).limit(1), note_alone()),
        (from(131), want(entries![e4@131, e5@176, e6@214], 244)),
        (
            from(131).limit(2),
            want(entries![e4@131, e5@176], 214).more(),
        ),
        (from(214), want(entries![e6@214], 244)),
        (from(244), want(Vec::new(), 244)),
    ];
    assert_eq!(rows.len(), 13);
    for (index, (request, want)) in rows.iter().enumerate() {
        scene.expect(&format!("case 38, request {}", index + 1), request, want);
    }
}

#[test]
fn case_39_a_position_in_a_log_whose_note_grew() {
    let scene = Scene::one(&file_e4());

    let from_the_note = || want(entries![g4@45, e5@176, e6@214, e7@244], 277);
    let rows = [
        (from(97), from_the_note()),
        (from(131), from_the_note()),
        (from(175), from_the_note()),
        (from(97).limit(1), want(entries![g4@45], 176).more()),
        (from(176), want(entries![e5@176, e6@214, e7@244], 277)),
        (from(277), want(Vec::new(), 277)),
    ];
    for (index, (request, want)) in rows.iter().enumerate() {
        scene.expect(&format!("case 39, request {}", index + 1), request, want);
    }
}

#[test]
fn case_40_a_walk_gives_every_entry_once_and_in_order() {
    // (a) 1 500 short lines: 8 answers of the default limit of entries.
    let scene = Scene::one(&file_many());
    let answers = walk(&scene, None);
    let nexts: Vec<u64> = answers.iter().map(|read| read.answer.next.get()).collect();
    assert_eq!(
        nexts,
        [7000, 14_000, 21_000, 28_000, 35_000, 42_000, 49_000, 52_500],
        "case 40 (a)"
    );
    for (index, read) in answers.iter().enumerate() {
        let first = 200 * index as u64;
        let last = (first + 199).min(1499);
        let expected = want(m_items(first, last), nexts[index]);
        let expected = if index < 7 { expected.more() } else { expected };
        assert_read(
            &format!("case 40 (a), answer {}", index + 1),
            read,
            &expected,
        );
    }
    assert_eq!(answers[7].answer.entries.len(), 100, "case 40 (a)");
    assert!(
        joined_entries(&answers) == m_items(0, 1499),
        "case 40 (a): joined, the entries are not m(0) to m(1499), each once and in order"
    );

    // (b) 20 lines of the largest size: the default limit of bytes holds 15 of them.
    let scene = Scene::one(&file_wide());
    let answers = walk(&scene, None);
    assert_eq!(answers.len(), 2, "case 40 (b)");
    assert_read(
        "case 40 (b), answer 1",
        &answers[0],
        &want(w_items(0, 14), 246_210).more(),
    );
    assert_read(
        "case 40 (b), answer 2",
        &answers[1],
        &want(w_items(15, 19), 328_280),
    );
    assert_eq!(answers[0].answer.entries.len(), 15, "case 40 (b)");
    assert_eq!(answers[1].answer.entries.len(), 5, "case 40 (b)");

    // (c) A log with a note, two entries at a time.
    let scene = Scene::one(&file_e4());
    let answers = walk(&scene, Some(2));
    assert_eq!(answers.len(), 3, "case 40 (c)");
    assert_read(
        "case 40 (c), answer 1",
        &answers[0],
        &want(entries![e1@0, g4@45], 176).more(),
    );
    assert_read(
        "case 40 (c), answer 2",
        &answers[1],
        &want(entries![e5@176, e6@214], 244).more(),
    );
    assert_read(
        "case 40 (c), answer 3",
        &answers[2],
        &want(entries![e7@244], 277),
    );
}

#[test]
fn case_41_a_log_is_followed_while_it_grows() {
    let scene = Scene::one(&file_e1());

    // (1) The tail.
    scene.expect(
        "case 41 (1)",
        &req(),
        &want(entries![e1@0, e2@45, e3@97], 131),
    );

    // (2) One more entry.
    scene.append(1, &line_of(&e4()));
    scene.expect("case 41 (2)", &from(131), &want(entries![e4@131], 176));

    // (3) The beginning of an entry: a fragment.
    let e5_line = line_of(&e5());
    scene.append(1, &e5_line[..20]);
    scene.expect("case 41 (3)", &from(176), &want(Vec::new(), 176));

    // (4) The rest of the entry, with its line feed.
    scene.append(1, &e5_line[20..]);
    scene.expect("case 41 (4)", &from(176), &want(entries![e5@176], 214));

    // (5) The attempt has ended.
    scene.steps(&[att(1, true)]);
    scene.expect(
        "case 41 (5)",
        &from(214),
        &want(Vec::new(), 214).ended(true),
    );
}

#[test]
fn case_42_the_next_of_a_tail_is_a_position_to_follow_from() {
    let scene = Scene::one(&file_e2());

    let tail = scene.got(&req().limit(2));
    assert_read(
        "case 42, the tail",
        &tail,
        &want(entries![e4@131, e5@176], 214),
    );
    scene.expect(
        "case 42, from its next",
        &from(tail.answer.next.get()),
        &want(Vec::new(), 214),
    );
}

#[test]
fn case_43_a_position_taken_before_a_drop_of_the_middle_gives_the_note() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 43, before the drop",
        &from(0).limit(3),
        &want(entries![e1@0, e2@45, e3@97], 131).more(),
    );

    scene.replace(1, &file_e4());
    scene.expect(
        "case 43, after the drop",
        &from(131),
        &want(entries![g4@45, e5@176, e6@214, e7@244], 277),
    );
}

#[test]
fn case_44_a_position_after_the_dropped_middle_gives_no_note() {
    let scene = Scene::one(&file_e1());

    scene.expect(
        "case 44, before the drop",
        &req(),
        &want(entries![e1@0, e2@45, e3@97], 131),
    );

    scene.replace(1, &file_e3());
    scene.expect(
        "case 44, after the drop",
        &from(131),
        &want(entries![e4@131, e5@176, e6@214], 244),
    );
}

#[test]
fn case_45_a_follower_over_two_drops_of_the_middle() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 45, before the first drop",
        &from(0).limit(2),
        &want(entries![e1@0, e2@45], 97).more(),
    );

    scene.replace(1, &file_e3());
    scene.expect(
        "case 45, after the first drop",
        &from(97),
        &want(entries![g3@45, e4@131, e5@176, e6@214], 244),
    );

    scene.replace(1, &file_e4());
    scene.expect(
        "case 45, after the second drop",
        &from(244),
        &want(entries![e7@244], 277),
    );
    // The note comes again, with larger numbers.
    scene.expect(
        "case 45, from the old position again",
        &from(97),
        &want(entries![g4@45, e5@176, e6@214, e7@244], 277),
    );
}
