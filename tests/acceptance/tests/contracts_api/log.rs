//! Cases 68 to 77: the bytes of a log entry, the budget of an answer and the log answer
//! (specification, L2 to L7, and G1 for an entry that `encode` refuses).

use std::num::NonZeroU32;

use pero_contracts::api::{LogBudget, LogItem, RunLogResponse, log_entry_bytes};
use pero_contracts::step_log::{LINE_PREFIX_LEN, LogEntry, LogStream};

use crate::support::{
    ex9_full, ex9_plain, ex10, ex10_line, ex10_note, gap, line, log_line, pos, read, rejected,
    written,
};

/// A limit of a request.
fn limit(number: u32) -> Option<NonZeroU32> {
    let limit = NonZeroU32::new(number);
    assert!(limit.is_some(), "a limit is not 0");
    limit
}

/// The number of bytes that `encode` appends to an empty `Vec` for the entry.
fn encoded_len(entry: &LogEntry) -> u64 {
    let mut out = Vec::new();
    if let Err(error) = entry.encode(&mut out) {
        panic!("{entry:?} was not encoded: {error}");
    }
    u64::try_from(out.len()).unwrap()
}

#[test]
fn case_68_the_bytes_of_an_entry_are_those_that_encode_appends() {
    let texts = [
        (String::new(), 30),
        ("a".to_string(), 31),
        ("é".to_string(), 32),
        ("a".repeat(16_384), 16_414),
    ];
    for (text, bytes) in &texts {
        for stream in [LogStream::Out, LogStream::Err] {
            for continued in [false, true] {
                let entry = log_line(stream, continued, text);
                assert_eq!(log_entry_bytes(&entry), *bytes, "{stream} {continued}");
                assert_eq!(encoded_len(&entry), *bytes, "{stream} {continued}");
            }
        }
        // `line(text)` is the whole line of standard output.
        assert_eq!(line(text), log_line(LogStream::Out, false, text));
        let prefix_and_line_feed = u64::try_from(LINE_PREFIX_LEN + 1).unwrap();
        assert_eq!(
            *bytes,
            prefix_and_line_feed + u64::try_from(text.len()).unwrap()
        );
    }

    let notes = [
        (gap(1, 1), 45),
        (gap(9, 9), 45),
        (gap(10, 10), 47),
        (gap(1_048_576, 9000), 54),
        (gap(u64::MAX, u64::MAX), 83),
    ];
    for (entry, bytes) in &notes {
        assert_eq!(log_entry_bytes(entry), *bytes, "{entry:?}");
        assert_eq!(encoded_len(entry), *bytes, "{entry:?}");
    }
}

#[test]
fn case_69_the_bytes_of_an_entry_that_encode_refuses_follow_the_same_formula() {
    let entries = [
        (line(&"a".repeat(20_000)), 20_030),
        (line("a\nb"), 33),
        (gap(0, 0), 45),
        (gap(0, 7), 45),
    ];
    for (entry, bytes) in &entries {
        assert_eq!(log_entry_bytes(entry), *bytes);

        let mut out = Vec::new();
        assert!(entry.encode(&mut out).is_err(), "encode took an entry");
    }
}

#[test]
fn case_70_a_budget_starts_empty_with_the_limits_of_the_request() {
    let pairs = [
        (None, None, 200, 262_144),
        (limit(1), limit(1), 1, 1),
        (limit(1000), limit(1_048_576), 1000, 1_048_576),
        (limit(1001), limit(1_048_577), 1000, 1_048_576),
        (limit(4_294_967_295), limit(4_294_967_295), 1000, 1_048_576),
    ];
    for (entries, bytes, expected_limit, expected_bytes) in pairs {
        let budget = LogBudget::new(entries, bytes);
        assert_eq!(budget.limit(), expected_limit, "{entries:?}");
        assert_eq!(budget.max_bytes(), expected_bytes, "{bytes:?}");
        assert_eq!(budget.entries(), 0);
        assert_eq!(budget.bytes(), 0);
    }

    let plain = LogBudget::of(&ex9_plain());
    assert_eq!(plain, LogBudget::new(None, None));
    assert_eq!(plain.limit(), 200);
    assert_eq!(plain.max_bytes(), 262_144);
    assert_eq!(plain.entries(), 0);
    assert_eq!(plain.bytes(), 0);

    let full = LogBudget::of(&ex9_full());
    assert_eq!(full.limit(), 100);
    assert_eq!(full.max_bytes(), 65_536);
    assert_eq!(full.entries(), 0);
    assert_eq!(full.bytes(), 0);
    assert_eq!(full, LogBudget::new(limit(100), limit(65_536)));
}

#[test]
fn case_71_a_budget_takes_no_more_entries_than_its_limit() {
    let mut budget = LogBudget::new(limit(3), None);

    let taken: Vec<bool> = (0..5).map(|_| budget.take(&line(""))).collect();

    assert_eq!(taken, [true, true, true, false, false]);
    assert_eq!(budget.entries(), 3);
    assert_eq!(budget.bytes(), 90);
}

#[test]
fn case_72_an_entry_that_fills_the_bytes_exactly_is_taken() {
    let mut budget = LogBudget::new(None, limit(100));
    let entry = line(&"x".repeat(20));
    assert_eq!(log_entry_bytes(&entry), 50);

    let taken: Vec<bool> = (0..3).map(|_| budget.take(&entry)).collect();

    assert_eq!(taken, [true, true, false]);
    assert_eq!(budget.entries(), 2);
    assert_eq!(budget.bytes(), 100);
}

#[test]
fn case_73_the_first_entry_is_taken_even_when_it_is_larger_than_the_bytes() {
    let mut budget = LogBudget::new(limit(10), limit(1));

    assert!(budget.take(&line(&"x".repeat(100))));
    assert!(!budget.take(&line("")));

    assert_eq!(budget.entries(), 1);
    assert_eq!(budget.bytes(), 130);
    assert_eq!(budget.max_bytes(), 1);
    assert!(budget.bytes() > u64::from(budget.max_bytes()));
}

#[test]
fn case_74_after_a_refusal_a_budget_takes_nothing_more() {
    let mut budget = LogBudget::new(limit(10), limit(130));
    let entry = line(&"x".repeat(60));
    assert_eq!(log_entry_bytes(&entry), 90);

    assert!(budget.take(&entry));
    assert_eq!((budget.entries(), budget.bytes()), (1, 90));

    // 180 bytes are more than 130.
    assert!(!budget.take(&entry));
    assert_eq!((budget.entries(), budget.bytes()), (1, 90));

    // 120 bytes would fit, and the entry is refused because a `take` returned false before.
    assert_eq!(log_entry_bytes(&line("")), 30);
    assert!(!budget.take(&line("")));
    assert_eq!((budget.entries(), budget.bytes()), (1, 90));
}

#[test]
fn case_75_a_log_item_is_a_position_and_an_entry() {
    let item = LogItem {
        position: pos(4096),
        entry: line("x"),
    };
    let text = r#"{"position":"4096","entry":{"kind":"line","at":"2026-12-10T03:00:03.120Z","stream":"out","continued":false,"text":"x"}}"#;

    assert_eq!(written(&item), text);
    assert_eq!(read::<LogItem>(text), item);

    // The position as a number.
    rejected::<LogItem>(
        r#"{"position":4096,"entry":{"kind":"line","at":"2026-12-10T03:00:03.120Z","stream":"out","continued":false,"text":"x"}}"#,
    );
    // No entry.
    rejected::<LogItem>(r#"{"position":"4096"}"#);
    // An unknown member of the item.
    rejected::<LogItem>(
        r#"{"position":"4096","entry":{"kind":"line","at":"2026-12-10T03:00:03.120Z","stream":"out","continued":false,"text":"x"},"x":1}"#,
    );
    // An unknown member of the entry: `bytes` belongs to a note.
    rejected::<LogItem>(
        r#"{"position":"4096","entry":{"kind":"line","at":"2026-12-10T03:00:03.120Z","stream":"out","continued":false,"text":"x","bytes":1}}"#,
    );
}

/// Offers the entries to the budget in order. Returns those that `take` accepted.
fn offer(budget: &mut LogBudget, entries: &[LogEntry]) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|entry| budget.take(entry))
        .cloned()
        .collect()
}

/// The entry, `count` times.
fn repeated(entry: &LogEntry, count: usize) -> Vec<LogEntry> {
    (0..count).map(|_| entry.clone()).collect()
}

/// An answer with these entries and with the largest attempt and the largest positions.
fn largest_answer(entries: Vec<LogEntry>) -> RunLogResponse {
    RunLogResponse {
        attempt: u32::MAX,
        entries: entries
            .into_iter()
            .map(|entry| LogItem {
                position: pos(u64::MAX),
                entry,
            })
            .collect(),
        next: pos(u64::MAX),
        more: true,
        ended: false,
    }
}

/// The number of bytes of the text that `serde_json::to_string` writes for the answer.
fn written_len(answer: &RunLogResponse) -> u64 {
    u64::try_from(written(answer).len()).unwrap()
}

/// The bound of statement L7 for a budget.
fn bound(budget: &LogBudget) -> u64 {
    6 * budget.bytes() + 128
}

#[test]
fn case_76_the_largest_answer_stays_within_six_times_its_bytes() {
    let w = log_line(LogStream::Out, true, &"\u{1}".repeat(16_384));
    assert_eq!(log_entry_bytes(&w), 16_414);

    let mut budget = LogBudget::new(limit(u32::MAX), limit(u32::MAX));
    // Offered until `take` returns false; 2000 offers are more than any budget takes.
    let mut taken = Vec::new();
    for _ in 0..2000 {
        if !budget.take(&w) {
            break;
        }
        taken.push(w.clone());
    }

    assert_eq!(taken.len(), 63);
    assert_eq!(budget.entries(), 63);
    assert_eq!(budget.bytes(), 1_034_082);
    assert!(!budget.take(&w));

    let answer = largest_answer(taken);
    let length = written_len(&answer);
    assert!(length > 6_190_000, "{length}");
    assert_eq!(bound(&budget), 6_204_620);
    assert!(length <= 6_204_620, "{length}");
}

#[test]
fn case_77_every_answer_stays_within_the_bound_of_its_budget() {
    // 1500 lines with an empty text and `continued` true.
    let mut budget = LogBudget::new(limit(u32::MAX), limit(u32::MAX));
    let taken = offer(
        &mut budget,
        &repeated(&log_line(LogStream::Out, true, ""), 1500),
    );
    assert_eq!(
        (taken.len(), budget.entries(), budget.bytes()),
        (1000, 1000, 30_000)
    );
    assert_eq!(bound(&budget), 180_128);
    assert!(written_len(&largest_answer(taken)) <= 180_128);

    // Five of the longest notes.
    let mut budget = LogBudget::new(limit(5), None);
    let taken = offer(&mut budget, &repeated(&gap(u64::MAX, u64::MAX), 5));
    assert_eq!((taken.len(), budget.entries(), budget.bytes()), (5, 5, 415));
    assert_eq!(bound(&budget), 2618);
    assert!(written_len(&largest_answer(taken)) <= 2618);

    // Five of the shortest notes.
    let mut budget = LogBudget::new(limit(5), None);
    let taken = offer(&mut budget, &repeated(&gap(1, 1), 5));
    assert_eq!((taken.len(), budget.entries(), budget.bytes()), (5, 5, 225));
    assert_eq!(bound(&budget), 1478);
    assert!(written_len(&largest_answer(taken)) <= 1478);

    // No entries.
    let budget = LogBudget::new(None, None);
    assert_eq!((budget.entries(), budget.bytes()), (0, 0));
    assert_eq!(bound(&budget), 128);
    assert!(written_len(&largest_answer(Vec::new())) <= 128);

    // Characters that JSON writes with an escape, around a note.
    let mut budget = LogBudget::new(None, None);
    let mixed = [line("\"\\\u{7f}\t"), gap(1, 1), line(&"\u{1f}".repeat(100))];
    let taken = offer(&mut budget, &mixed);
    assert_eq!((taken.len(), budget.entries(), budget.bytes()), (3, 3, 209));
    assert_eq!(bound(&budget), 1382);
    assert!(written_len(&largest_answer(taken)) <= 1382);

    // `Ex10`, with a budget that took its two entries.
    let mut budget = LogBudget::new(None, None);
    assert_eq!(log_entry_bytes(&ex10_note()), 54);
    assert_eq!(log_entry_bytes(&ex10_line()), 55);
    let taken = offer(&mut budget, &[ex10_note(), ex10_line()]);
    assert_eq!((taken.len(), budget.entries(), budget.bytes()), (2, 2, 109));
    assert_eq!(bound(&budget), 782);
    assert_eq!(written_len(&ex10()), 317);
}
