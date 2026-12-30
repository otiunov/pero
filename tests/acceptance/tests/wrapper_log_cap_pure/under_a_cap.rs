//! Cases 5 to 8 and 21: the file under a cap, with the numbers of the examples X1 and X2 of
//! the specification (CF3 to CF9, CF11, CR1; 015 F6.7).
//!
//! “The entries i to j” are `entry(i, 1000)` to `entry(j, 1000)`, each appended with a call of
//! its own. The cap is `SMALL`, 65 536: `Q` is 16 384 and `C − Q` is 49 152.

use pero_contracts::step_log::{LogEntry, LogGap, LogLine, LogPosition, LogStream, encode_line};

use crate::support::{
    Entry, HEADER, Log, SMALL, assert_bytes, entry, header, note, read_after, t0_plus_ms,
    thousands, version_reads_right,
};

/// The entries `entry(i, 1000)` for these numbers, as the list of a test.
fn list_of_thousands(numbers: std::ops::RangeInclusive<u64>) -> Vec<Entry> {
    numbers.map(|i| Entry::Numbered { i, n: 1_000 }).collect()
}

/// The file of case 6 after the entry 65: the header that names the note, the entries 0 to
/// 15, the note, the entries 50 to 64 and the entry 65. 32 071 bytes.
fn after_the_first_drop() -> Vec<u8> {
    [
        header(16_000),
        thousands(0..=15),
        note(65, 34_000, 34),
        thousands(50..=65),
    ]
    .concat()
}

#[test]
fn case_05_an_entry_that_fills_the_cap_fits_and_one_byte_more_drops() {
    // The first log: the file gets exactly as many bytes as the cap.
    let mut first = Log::small();
    first.append_thousands(0..=64);
    first.file.append(&entry(65, 525)).unwrap();

    let file = first.read();
    assert_eq!(file.len(), 65_536);
    assert_bytes(
        &file,
        &[HEADER, &thousands(0..=64), &entry(65, 525)].concat(),
    );

    // The second log: one byte more does not fit.
    let mut second = Log::small();
    second.append_thousands(0..=64);
    second.file.append(&entry(65, 526)).unwrap();

    let file = second.read();
    assert_bytes(
        &file,
        &[
            header(16_000),
            thousands(0..=15),
            note(65, 34_000, 34),
            thousands(50..=64),
            entry(65, 526),
        ]
        .concat(),
    );
    assert_eq!(file.len(), 31_597);
}

#[test]
fn case_06_the_first_drop_keeps_the_head_and_the_tail_around_one_note() {
    let mut log = Log::small();

    log.append_thousands(0..=64);
    let file = log.read();
    assert_eq!(file.len(), 65_011);
    assert_bytes(&file, &[HEADER, &thousands(0..=64)].concat());

    log.append_thousands(65..=65);
    let file = log.read();

    // Byte for byte.
    assert_eq!(header(16_000).len(), 21);
    assert_eq!(
        note(65, 34_000, 34),
        b"2026-12-25T03:00:00.065Z gap bytes=34000 lines=34\n"
    );
    assert_eq!(note(65, 34_000, 34).len(), 50);
    assert_bytes(&file, &after_the_first_drop());
    assert_eq!(file.len(), 32_071);

    // The version reads right.
    let all = list_of_thousands(0..=65);
    let read = version_reads_right(&file, &all, SMALL);
    // The entries 0 to 15, the note, and the entries 50 to 65.
    assert_eq!(read.entries.len(), 16 + 1 + 16);
    let encoded = |index: usize| {
        let mut bytes = Vec::new();
        read.entries[index].1.encode(&mut bytes).unwrap();
        bytes
    };
    assert_eq!(read.entries[15].0, LogPosition::new(15_000));
    assert_bytes(&encoded(15), &entry(15, 1_000));
    assert_eq!(
        read.entries[16],
        (
            LogPosition::new(16_000),
            LogEntry::Gap(LogGap {
                at: t0_plus_ms(65),
                bytes: 34_000,
                lines: 34,
            })
        )
    );
    assert_eq!(read.entries[17].0, LogPosition::new(50_000));
    assert_bytes(&encoded(17), &entry(50, 1_000));
    assert_eq!(read.next, LogPosition::new(66_000));

    log.holds_only_the_log();
}

#[test]
fn case_07_the_second_drop_keeps_the_head_and_counts_into_the_same_note() {
    // The log of case 6 after the entry 65.
    let mut log = Log::small();
    log.append_thousands(0..=65);
    let after_the_first = log.read();
    assert_bytes(&after_the_first, &after_the_first_drop());

    log.append_thousands(66..=98);
    let file = log.read();
    assert_eq!(file.len(), 65_071);
    assert_bytes(
        &file,
        &[after_the_first_drop(), thousands(66..=98)].concat(),
    );

    log.append_thousands(99..=99);
    let file = log.read();
    assert_bytes(
        &file,
        &[
            header(16_000),
            thousands(0..=15),
            note(99, 68_000, 68),
            thousands(84..=99),
        ]
        .concat(),
    );
    assert_eq!(file.len(), 32_071);

    // The version reads right.
    let all = list_of_thousands(0..=99);
    let read = version_reads_right(&file, &all, SMALL);
    assert_eq!(read.next, LogPosition::new(100_000));
    assert_eq!(
        read.notes(),
        [(
            LogPosition::new(16_000),
            LogGap {
                at: t0_plus_ms(99),
                bytes: 68_000,
                lines: 68,
            }
        )]
    );

    // The header is the same as after the first drop, and so is the head.
    assert_bytes(&file[..21], &after_the_first[..21]);
    assert_bytes(&file[..16_021], &after_the_first[..16_021]);
    log.holds_only_the_log();
}

#[test]
fn case_08_the_longest_entries_leave_no_head_and_no_tail() {
    let mut log = Log::small();
    for i in 0..3 {
        log.file.append(&entry(i, 16_414)).unwrap();
    }
    let file = log.read();
    assert_eq!(file.len(), 49_253);
    assert_bytes(
        &file,
        &[
            HEADER,
            &entry(0, 16_414),
            &entry(1, 16_414),
            &entry(2, 16_414),
        ]
        .concat(),
    );

    log.file.append(&entry(3, 16_414)).unwrap();
    let file = log.read();

    // No entry between the header and the note, and none between the note and the last
    // entry.
    assert_eq!(header(0).len(), 17);
    assert_eq!(note(3, 49_242, 3).len(), 49);
    assert_bytes(
        &file,
        &[header(0), note(3, 49_242, 3), entry(3, 16_414)].concat(),
    );
    assert_eq!(file.len(), 16_480);

    // The version reads right.
    let all: Vec<Entry> = (0..4).map(|i| Entry::Numbered { i, n: 16_414 }).collect();
    let read = version_reads_right(&file, &all, SMALL);
    assert_eq!(read.entries.len(), 2);
    assert_eq!(
        read.entries[0],
        (
            LogPosition::new(0),
            LogEntry::Gap(LogGap {
                at: t0_plus_ms(3),
                bytes: 49_242,
                lines: 3,
            })
        )
    );
    assert_eq!(read.entries[1].0, LogPosition::new(49_242));
    assert_eq!(read.next, LogPosition::new(65_656));
    log.holds_only_the_log();
}

#[test]
fn case_21_an_entry_that_continued_a_dropped_one_stays_as_it_is() {
    // The entry 50 of this case: continued, with a text of 970 bytes of `y`.
    let text = "y".repeat(970);
    let mut continued = Vec::new();
    encode_line(&mut continued, t0_plus_ms(50), LogStream::Out, true, &text).unwrap();
    assert_eq!(continued.len(), 1_000);

    let mut log = Log::small();
    log.append_thousands(0..=49);
    log.file.append(&continued).unwrap();
    log.append_thousands(51..=65);

    // The file of case 6 with this entry 50 in the place of the other.
    let file = log.read();
    assert_bytes(
        &file,
        &[
            header(16_000),
            thousands(0..=15),
            note(65, 34_000, 34),
            continued.clone(),
            thousands(51..=65),
        ]
        .concat(),
    );
    assert_eq!(file.len(), 32_071);

    // Directly behind the note: the line that continued a dropped entry, as it was.
    let read = read_after(&file, LogPosition::START);
    let note_index = read
        .entries
        .iter()
        .position(|(_, entry)| matches!(entry, LogEntry::Gap(_)));
    assert_eq!(note_index, Some(16));
    assert_eq!(
        read.entries[17],
        (
            LogPosition::new(50_000),
            LogEntry::Line(LogLine {
                at: t0_plus_ms(50),
                stream: LogStream::Out,
                continued: true,
                text,
            })
        )
    );

    // And the version reads right, with this entry in the list of the test.
    let mut all = list_of_thousands(0..=65);
    all[50] = Entry::Bytes(continued);
    version_reads_right(&file, &all, SMALL);
    log.holds_only_the_log();
}
