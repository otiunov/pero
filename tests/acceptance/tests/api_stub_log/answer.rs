//! Cases 8 to 16: what an answer of `run_log` holds: the entries with their positions, the
//! end of the log, the forward read from a position, the note, and the text of an entry
//! (specification, LG1, LP1, LP2, LT1, LT2, LF1 to LF4, LE1 and LR4; 5.5).
//!
//! Every answer with the status 200 is compared whole, as JSON, with a value of the test
//! cases: the entries by their JSON texts, each with its position as a number of that file.
//! Case 13 is the one case that also encodes `AttemptSeed::log()` and reads the positions of
//! that file through `LogMap` (FS4).

use pero_contracts::step_log::{LogEntry, LogHeader, LogMap, LogPosition, MAX_HEADER_LEN};

use crate::seeds::{
    Log, a, edge, held2, log_e1, log_e2, log_e3, log_e4, long, note_first, note_last, note_only,
    one, one_done, ro, txt,
};
use crate::support::{
    ALICE, assert_exactly, assert_log, got, invalid, items, log_body, m, number, ok, read, start,
};
use crate::values::{X_E1, X_NONE};

#[test]
fn case_08_the_tail_holds_the_entries_with_their_positions_and_the_end() {
    assert_eq!(X_E1.len(), 455, "the bytes of X_E1");
    assert_eq!(X_NONE.len(), 64, "the bytes of X_NONE");

    let s = start(one_done(log_e1().on(a())));
    assert_exactly(
        "the tail of E1 of an attempt that has ended",
        &s.log(ALICE, &ro(), "fetch", m()),
        X_E1,
    );
    s.assert_unchanged();

    let s = start(one(log_e2().on(a())));
    let all = got(items![e1 @ 0, e2 @ 45, e3 @ 97, e4 @ 131, e5 @ 176], 214);
    assert_log("the tail of E2", &s.log(ALICE, &ro(), "fetch", m()), &all);
    assert_log(
        "the tail of E2 with attempt 1",
        &s.log(ALICE, &ro(), "fetch", m().attempt(1)),
        &all,
    );
    s.assert_unchanged();

    let s = start(one(a()));
    assert_exactly(
        "the tail of a log with no entry",
        &s.log(ALICE, &ro(), "fetch", m()),
        X_NONE,
    );
    s.assert_unchanged();
}

#[test]
fn case_09_a_tail_takes_entries_from_the_end_within_the_limits() {
    let s = start(one(log_e2().on(a())));
    let all = || items![e1 @ 0, e2 @ 45, e3 @ 97, e4 @ 131, e5 @ 176];
    // Each answer has the next 214 and no more: a tail is never cut.
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m().limit(1), ok(items![e5 @ 176], 214)),
            (m().limit(2), ok(items![e4 @ 131, e5 @ 176], 214)),
            (m().limit(5), ok(all(), 214)),
            (m().limit(6), ok(all(), 214)),
            (m().limit(1000), ok(all(), 214)),
            (m().limit(4_294_967_295), ok(all(), 214)),
            (m().max_bytes(214), ok(all(), 214)),
            (m().max_bytes(4_294_967_295), ok(all(), 214)),
            (
                m().max_bytes(213),
                ok(items![e2 @ 45, e3 @ 97, e4 @ 131, e5 @ 176], 214),
            ),
            (m().max_bytes(83), ok(items![e4 @ 131, e5 @ 176], 214)),
            (m().max_bytes(82), ok(items![e5 @ 176], 214)),
            (m().max_bytes(1), ok(items![e5 @ 176], 214)),
            (
                m().limit(3).max_bytes(83),
                ok(items![e4 @ 131, e5 @ 176], 214),
            ),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_10_a_forward_read_starts_at_a_position_of_the_log_and_at_no_other() {
    let s = start(one(log_e2().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    let mut rows = vec![
        (from(0), log_e2().whole().into()),
        (
            from(45),
            ok(items![e2 @ 45, e3 @ 97, e4 @ 131, e5 @ 176], 214),
        ),
        (from(97), ok(items![e3 @ 97, e4 @ 131, e5 @ 176], 214)),
        (from(131), ok(items![e4 @ 131, e5 @ 176], 214)),
        (from(176), ok(items![e5 @ 176], 214)),
        (from(214), ok(items![], 214)),
    ];
    // A position inside an entry, and one beyond the end.
    for position in [5, 44, 46, 96, 213, 215, 18_446_744_073_709_551_615] {
        rows.push((from(position), invalid(position)));
    }
    // The search and the limits change nothing of it.
    rows.push((from(44).search("page"), invalid(44)));
    rows.push((from(44).limit(1), invalid(44)));
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();
}

#[test]
fn case_11_a_forward_read_ends_at_the_entry_that_a_limit_refuses() {
    // The body that the conventions of the test cases write out for `log`.
    assert_eq!(
        log_body(&ro(), "fetch", &m().attempt(1).after(97).limit(2)),
        r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-00Z_k7f2","step":"fetch","attempt":1,"after":"97","limit":2}"#
    );

    let s = start(one(log_e2().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (
                from(0).limit(2),
                got(items![e1 @ 0, e2 @ 45], 97).more().into(),
            ),
            (
                from(97).limit(2),
                got(items![e3 @ 97, e4 @ 131], 176).more().into(),
            ),
            (from(176).limit(2), ok(items![e5 @ 176], 214)),
            (
                from(0).limit(4),
                got(items![e1 @ 0, e2 @ 45, e3 @ 97, e4 @ 131], 176)
                    .more()
                    .into(),
            ),
            (from(0).limit(5), log_e2().whole().into()),
            (
                from(0).max_bytes(97),
                got(items![e1 @ 0, e2 @ 45], 97).more().into(),
            ),
            (from(0).max_bytes(96), got(items![e1 @ 0], 45).more().into()),
            (from(0).max_bytes(1), got(items![e1 @ 0], 45).more().into()),
            (from(214).limit(1), ok(items![], 214)),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_12_the_note_stands_at_the_position_of_the_first_dropped_entry() {
    let s = start(one(log_e3().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    let after_the_note = || items![g3 @ 45, e4 @ 131, e5 @ 176, e6 @ 214];
    let mut rows = vec![
        (
            m(),
            ok(items![e1 @ 0, g3 @ 45, e4 @ 131, e5 @ 176, e6 @ 214], 244),
        ),
        (m().limit(2), ok(items![e5 @ 176, e6 @ 214], 244)),
        (m().limit(4), ok(after_the_note(), 244)),
        (from(0), log_e3().whole().into()),
    ];
    // The position of the note, and every position inside the dropped middle.
    for position in [45, 46, 97, 130] {
        rows.push((from(position), ok(after_the_note(), 244)));
    }
    rows.push((from(131), ok(items![e4 @ 131, e5 @ 176, e6 @ 214], 244)));
    rows.push((from(244), ok(items![], 244)));
    for position in [44, 132, 175, 245] {
        rows.push((from(position), invalid(position)));
    }
    // The note below `after`, and `next` above it.
    rows.push((from(97).limit(1), got(items![g3 @ 45], 131).more().into()));
    rows.push((
        from(0).limit(2),
        got(items![e1 @ 0, g3 @ 45], 131).more().into(),
    ));
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();
}

/// The file that `LogHeader::encode` and `LogEntry::encode` write for the entries of a log,
/// with the header naming this position of the note, and the offset of each entry in it.
fn file_of(log: &Log, entries: &[LogEntry], gap_at: Option<LogPosition>) -> (Vec<u8>, Vec<u64>) {
    let mut file = Vec::new();
    LogHeader { gap_at }.encode(&mut file);
    let mut offsets = Vec::with_capacity(entries.len());
    for (entry, of_the_table) in entries.iter().zip(&log.entries) {
        let offset = file.len();
        offsets.push(number(offset));
        if let Err(error) = entry.encode(&mut file) {
            panic!(
                "the entry {} of {} is not written: {error}",
                of_the_table.name, log.name
            );
        }
        assert_eq!(
            number(file.len() - offset),
            of_the_table.bytes,
            "the bytes of the entry {} of {} in a file",
            of_the_table.name,
            log.name
        );
    }
    (file, offsets)
}

#[test]
fn case_13_the_positions_are_those_of_the_file_with_the_same_entries() {
    let logs = [
        log_e1(),
        log_e2(),
        log_e3(),
        log_e4(),
        txt(),
        long(),
        held2(),
        note_first(),
        note_last(),
    ];
    for log in logs {
        let what = format!("the log {}", log.name);
        let s = start(one(log.on(a())));
        let answer = s.log(ALICE, &ro(), "fetch", m().limit(1000).max_bytes(1_048_576));
        assert_log(&what, &answer, &log.whole());
        let response = read(&what, &answer);

        // The file of the log, with the position that the table gives its note.
        let attempt = log.on(a());
        let Some(entries) = attempt.log() else {
            panic!("{what}: the attempt has no log");
        };
        assert_eq!(entries.len(), log.len(), "{what}: the entries of the seed");
        let gap_at = log.note_at().map(LogPosition::new);
        let (file, offsets) = file_of(&log, entries, gap_at);

        let start_of_file = &file[..file.len().min(MAX_HEADER_LEN)];
        let (header, header_len) = match LogHeader::decode(start_of_file) {
            Ok(read) => read,
            Err(error) => panic!("{what}: the header does not read: {error}"),
        };
        assert_eq!(header.gap_at, gap_at, "{what}: the header");
        let note = entries.iter().find_map(|entry| match entry {
            LogEntry::Gap(gap) => Some(gap),
            LogEntry::Line(_) => None,
        });
        let map = match (gap_at, note) {
            (Some(position), Some(gap)) => LogMap::with_gap(header_len, position, gap),
            (None, None) => LogMap::without_gap(header_len),
            other => panic!("{what}: the note of the table and of the seed: {other:?}"),
        };

        assert_eq!(
            response.entries.len(),
            offsets.len(),
            "{what}: the entries of the answer"
        );
        for (k, (item, offset)) in response.entries.iter().zip(&offsets).enumerate() {
            assert_eq!(
                map.position_of(*offset),
                item.position,
                "{what}: the position of the entry number {k}, at the offset {offset}"
            );
            assert_eq!(
                map.offset_of(item.position),
                *offset,
                "{what}: the offset of the position of the entry number {k}"
            );
        }
        assert_eq!(
            map.position_of(number(file.len())),
            response.next,
            "{what}: the end of the file"
        );
        s.assert_unchanged();
    }
}

#[test]
fn case_14_the_note_at_an_end_of_a_log() {
    let from = |position: u64| m().attempt(1).after(position);

    let s = start(one(note_only().on(a())));
    let mut rows = vec![(m(), ok(items![g3 @ 0], 86))];
    for position in [0, 1, 85] {
        rows.push((from(position), ok(items![g3 @ 0], 86)));
    }
    rows.push((from(86), ok(items![], 86)));
    rows.push((from(87), invalid(87)));
    s.rows(ALICE, &ro(), "fetch", rows);
    s.assert_unchanged();

    let s = start(one(note_first().on(a())));
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m(), ok(items![g3 @ 0, e4 @ 86], 131)),
            (from(0), ok(items![g3 @ 0, e4 @ 86], 131)),
            (from(50), ok(items![g3 @ 0, e4 @ 86], 131)),
            (from(86), ok(items![e4 @ 86], 131)),
            (from(131), ok(items![], 131)),
        ],
    );
    s.assert_unchanged();

    let s = start(one(note_last().on(a())));
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m(), ok(items![e1 @ 0, g3 @ 45], 131)),
            (from(45), ok(items![g3 @ 45], 131)),
            (from(100), ok(items![g3 @ 45], 131)),
            (from(131), ok(items![], 131)),
            (from(132), invalid(132)),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_15_the_largest_log_keeps_its_positions_as_whole_numbers() {
    const AFTER_THE_NOTE: u64 = 18_446_744_073_709_551_584;
    const END: u64 = 18_446_744_073_709_551_614;
    let s = start(one(edge().on(a())));
    let from = |position: u64| m().attempt(1).after(position);
    let whole = || items![gx @ 0, e6 @ AFTER_THE_NOTE];

    let tail = s.log(ALICE, &ro(), "fetch", m());
    assert_log("the tail of EDGE", &tail, &got(whole(), END));
    // The numbers are compared as `u64`, not as floating point.
    let response = read("the tail of EDGE", &tail);
    assert_eq!(response.next.get(), END);
    let positions: Vec<u64> = response
        .entries
        .iter()
        .map(|item| item.position.get())
        .collect();
    assert_eq!(positions, [0, AFTER_THE_NOTE]);
    match response.entries.first().map(|item| &item.entry) {
        Some(LogEntry::Gap(gap)) => assert_eq!((gap.bytes, gap.lines), (AFTER_THE_NOTE, 1)),
        other => panic!("the first entry of the tail of EDGE is not the note: {other:?}"),
    }

    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (from(5), ok(whole(), END)),
            (from(AFTER_THE_NOTE), ok(items![e6 @ AFTER_THE_NOTE], END)),
            (from(END), ok(items![], END)),
            (
                from(18_446_744_073_709_551_615),
                invalid(18_446_744_073_709_551_615),
            ),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_16_the_text_of_an_entry_is_returned_byte_for_byte() {
    let s = start(one(txt().on(a())));
    let tail = s.log(ALICE, &ro(), "fetch", m());
    assert_log(
        "the tail of TXT",
        &tail,
        &got(
            items![
                x1 @ 0, x2 @ 62, x3 @ 114, x4 @ 155, x5 @ 196, x6 @ 226, x7 @ 289, x8 @ 363,
                x9 @ 399
            ],
            434,
        ),
    );

    // Read as a `RunLogResponse`: nothing of a text is trimmed or changed.
    let response = read("the tail of TXT", &tail);
    let texts: Vec<&str> = response
        .entries
        .iter()
        .map(|item| match &item.entry {
            LogEntry::Line(line) => line.text.as_str(),
            LogEntry::Gap(gap) => panic!("TXT has no note: {gap:?}"),
        })
        .collect();
    assert_eq!(texts.len(), 9);
    assert_eq!(texts[0].len(), 32);
    assert_eq!(texts[0].as_bytes().first(), Some(&0x1b));
    assert!(texts[0].ends_with('\r'));
    assert!(texts[1].starts_with("  ") && texts[1].ends_with("  "));
    assert!(!texts[1].starts_with("   ") && !texts[1].ends_with("   "));
    assert_eq!(texts[4], "");
    assert_ne!(texts[7], texts[8]);
    assert_eq!((texts[7].len(), texts[8].len()), (6, 5));

    assert_log(
        "the tail of TXT with limit 2",
        &s.log(ALICE, &ro(), "fetch", m().limit(2)),
        &got(items![x8 @ 363, x9 @ 399], 434),
    );
    s.assert_unchanged();
}
