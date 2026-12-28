//! Cases 40 to 44, 67 and 68: whole files and reading them (specification, F1 to F5 and F8).
//!
//! `read_after` is the procedure of section 5.9 of the specification, in `support.rs`. The
//! files are bytes in memory.

use pero_contracts::step_log::{LogEntry, LogHeader, LogPosition};

use crate::support::{
    FILE_E1, FILE_E2, FILE_E3, FILE_E4, bytes_of, e1, e2, e3, e4, e5, e6, e7, example_files,
    examples, g3, g4, gap, lines_after_header, pairs, pos, read, read_after, start_of_reading,
};

type Pairs = Vec<(LogPosition, LogEntry)>;

/// A file built with `LogHeader::encode` and `LogEntry::encode`.
fn build(gap_at: Option<u64>, entries: &[LogEntry]) -> Vec<u8> {
    let mut file = Vec::new();
    LogHeader {
        gap_at: gap_at.map(pos),
    }
    .encode(&mut file);
    for entry in entries {
        if let Err(error) = entry.encode(&mut file) {
            panic!("{entry:?} was not encoded: {error}");
        }
    }
    file
}

/// `file` followed by the first `count` bytes of the bytes of `entry`.
fn with_beginning_of(file: &str, entry: &LogEntry, count: usize) -> Vec<u8> {
    let mut bytes = file.as_bytes().to_vec();
    bytes.extend_from_slice(&bytes_of(entry)[..count]);
    bytes
}

fn nothing() -> Pairs {
    Vec::new()
}

/// The lines of output of an answer, without its notes.
fn lines_of(answer: &Pairs) -> Vec<(LogPosition, LogEntry)> {
    answer
        .iter()
        .filter(|(_, entry)| matches!(entry, LogEntry::Line(_)))
        .cloned()
        .collect()
}

/// The notes of an answer.
fn notes_of(answer: &Pairs) -> Vec<(LogPosition, LogEntry)> {
    answer
        .iter()
        .filter(|(_, entry)| matches!(entry, LogEntry::Gap(_)))
        .cloned()
        .collect()
}

/// One follower of case 67.
struct Follower<'a> {
    name: &'static str,
    /// Its versions in the order of time, each with the expected answer and the expected
    /// position to continue from.
    runs: Vec<(&'a [u8], Pairs, u64)>,
    /// The lines of output of all its answers, in order.
    lines: Vec<LogEntry>,
    /// The notes of all its answers, in order.
    notes: Pairs,
}

#[test]
fn case_40_a_file_is_its_header_followed_by_its_entries() {
    let built = [
        build(None, &[e1(), e2(), e3()]),
        build(None, &[e1(), e2(), e3(), e4(), e5()]),
        build(Some(45), &[e1(), g3(), e4(), e5(), e6()]),
        build(Some(45), &[e1(), g4(), e5(), e6(), e7()]),
    ];

    let files = example_files();
    assert_eq!(files.len(), built.len());
    for (file, built) in files.iter().zip(&built) {
        assert_eq!(
            String::from_utf8_lossy(built),
            String::from_utf8_lossy(file.bytes),
            "{}",
            file.name
        );
        assert_eq!(built, file.bytes, "{}", file.name);
        assert_eq!(built.len(), file.len, "the length of {}", file.name);

        let decoded: Vec<LogEntry> = lines_after_header(file.bytes)
            .into_iter()
            .map(|line| match LogEntry::decode(line) {
                Ok(entry) => entry,
                Err(error) => panic!("a line of {} was not read: {error}", file.name),
            })
            .collect();
        assert_eq!(decoded, file.entries, "the entries of {}", file.name);
    }

    let lengths: Vec<usize> = built.iter().map(Vec::len).collect();
    assert_eq!(lengths, [142, 225, 222, 211]);
}

#[test]
fn case_41_reading_e1_from_a_position_and_past_a_half_written_entry() {
    let file = FILE_E1.as_bytes();
    assert_eq!(file.len(), 142);

    assert_eq!(
        read_after(file, pos(0)),
        (pairs([(0, e1()), (45, e2()), (97, e3())]), pos(131))
    );
    assert_eq!(
        read_after(file, pos(45)),
        (pairs([(45, e2()), (97, e3())]), pos(131))
    );
    assert_eq!(read_after(file, pos(97)), (pairs([(97, e3())]), pos(131)));
    assert_eq!(read_after(file, pos(131)), (nothing(), pos(131)));

    // An entry that is being written is not part of the log.
    assert_eq!(bytes_of(&e4()).len(), 45);
    for count in [1, 29, 44] {
        let file = with_beginning_of(FILE_E1, &e4(), count);
        assert_eq!(file.len(), 142 + count);
        assert_eq!(
            read_after(&file, pos(97)),
            (pairs([(97, e3())]), pos(131)),
            "with the first {count} bytes of e4, from 97"
        );
        assert_eq!(
            read_after(&file, pos(131)),
            (nothing(), pos(131)),
            "with the first {count} bytes of e4, from 131"
        );
    }

    let file = with_beginning_of(FILE_E1, &e4(), 45);
    assert_eq!(
        read_after(&file, pos(131)),
        (pairs([(131, e4())]), pos(176))
    );

    assert_eq!(read_after(b"pero-log 1\n", pos(0)), (nothing(), pos(0)));
}

#[test]
fn case_42_reading_e2_and_e3_from_every_kind_of_position() {
    let file = FILE_E2.as_bytes();
    assert_eq!(file.len(), 225);
    assert_eq!(
        read_after(file, pos(131)),
        (pairs([(131, e4()), (176, e5())]), pos(214))
    );
    assert_eq!(read_after(file, pos(214)), (nothing(), pos(214)));

    let file = FILE_E3.as_bytes();
    assert_eq!(file.len(), 222);
    assert_eq!(
        read_after(file, pos(0)),
        (
            pairs([(0, e1()), (45, g3()), (131, e4()), (176, e5()), (214, e6())]),
            pos(244)
        )
    );
    // The position of the note and a position of a dropped entry both give the note.
    for after in [45, 97] {
        assert_eq!(
            read_after(file, pos(after)),
            (
                pairs([(45, g3()), (131, e4()), (176, e5()), (214, e6())]),
                pos(244)
            ),
            "from {after}"
        );
    }
    assert_eq!(
        read_after(file, pos(131)),
        (pairs([(131, e4()), (176, e5()), (214, e6())]), pos(244))
    );
    assert_eq!(read_after(file, pos(214)), (pairs([(214, e6())]), pos(244)));
    assert_eq!(read_after(file, pos(244)), (nothing(), pos(244)));
}

#[test]
fn case_43_reading_e4_and_files_that_end_or_begin_with_the_note() {
    let file = FILE_E4.as_bytes();
    assert_eq!(file.len(), 211);
    assert_eq!(
        read_after(file, pos(0)),
        (
            pairs([(0, e1()), (45, g4()), (176, e5()), (214, e6()), (244, e7())]),
            pos(277)
        )
    );
    for after in [45, 97, 131] {
        assert_eq!(
            read_after(file, pos(after)),
            (
                pairs([(45, g4()), (176, e5()), (214, e6()), (244, e7())]),
                pos(277)
            ),
            "from {after}"
        );
    }
    assert_eq!(
        read_after(file, pos(176)),
        (pairs([(176, e5()), (214, e6()), (244, e7())]), pos(277))
    );
    assert_eq!(read_after(file, pos(244)), (pairs([(244, e7())]), pos(277)));
    assert_eq!(read_after(file, pos(277)), (nothing(), pos(277)));

    // The note is the last entry of the file.
    let file = build(Some(45), &[e1(), g4()]);
    assert_eq!(
        read_after(&file, pos(0)),
        (pairs([(0, e1()), (45, g4())]), pos(176))
    );
    assert_eq!(read_after(&file, pos(176)), (nothing(), pos(176)));

    // The note is the first entry of the file: the whole head was dropped.
    let first_note = gap("2026-12-10T03:00:06.100Z", 176, 4);
    let file = build(Some(0), &[first_note.clone(), e5()]);
    assert_eq!(
        read_after(&file, pos(0)),
        (pairs([(0, first_note), (176, e5())]), pos(214))
    );
}

#[test]
fn case_44_dropping_the_middle_changes_no_position() {
    let examples = examples();
    let mut seen = vec![0_usize; examples.len()];
    let mut notes = Vec::new();
    let mut continue_from = Vec::new();

    for file in example_files() {
        let (entries, next) = read_after(file.bytes, LogPosition::START);
        continue_from.push(next);
        for (position, entry) in entries {
            if matches!(entry, LogEntry::Gap(_)) {
                assert_eq!(position, pos(45), "the note of {}", file.name);
                notes.push(entry);
                continue;
            }
            let Some(index) = examples.iter().position(|example| example.entry == entry) else {
                panic!("{} holds an unknown entry: {entry:?}", file.name);
            };
            assert_eq!(
                position,
                pos(examples[index].position),
                "{} in {}",
                examples[index].name,
                file.name
            );
            seen[index] += 1;
        }
    }

    // e1 is in all four files, e7 only in the last one.
    assert_eq!(seen, [4, 2, 2, 2, 3, 2, 1]);
    let positions: Vec<u64> = examples.iter().map(|example| example.position).collect();
    assert_eq!(positions, [0, 45, 97, 131, 176, 214, 244]);
    assert_eq!(notes, [g3(), g4()]);
    assert_eq!(continue_from, [pos(131), pos(214), pos(244), pos(277)]);
}

#[test]
fn case_67_a_follower_gets_every_line_once_and_a_note_when_lines_are_missing() {
    let e0: &[u8] = b"pero-log 1\n";
    assert_eq!(e0.len(), 11);
    let e1f = with_beginning_of(FILE_E1, &e4(), 29);
    let file_e1 = FILE_E1.as_bytes();
    let file_e2 = FILE_E2.as_bytes();
    let file_e3 = FILE_E3.as_bytes();
    let file_e4 = FILE_E4.as_bytes();

    let followers = [
        Follower {
            name: "follower 1",
            runs: vec![
                (e0, nothing(), 0),
                (file_e1, pairs([(0, e1()), (45, e2()), (97, e3())]), 131),
                (e1f.as_slice(), nothing(), 131),
                (file_e2, pairs([(131, e4()), (176, e5())]), 214),
                (file_e3, pairs([(214, e6())]), 244),
                (file_e4, pairs([(244, e7())]), 277),
                (file_e4, nothing(), 277),
            ],
            lines: vec![e1(), e2(), e3(), e4(), e5(), e6(), e7()],
            notes: nothing(),
        },
        Follower {
            name: "follower 2",
            runs: vec![
                (file_e1, pairs([(0, e1()), (45, e2()), (97, e3())]), 131),
                (
                    file_e4,
                    pairs([(45, g4()), (176, e5()), (214, e6()), (244, e7())]),
                    277,
                ),
            ],
            lines: vec![e1(), e2(), e3(), e5(), e6(), e7()],
            // The note has a position below the 131 that was sent.
            notes: pairs([(45, g4())]),
        },
        Follower {
            name: "follower 3",
            runs: vec![
                (
                    file_e2,
                    pairs([(0, e1()), (45, e2()), (97, e3()), (131, e4()), (176, e5())]),
                    214,
                ),
                (file_e4, pairs([(214, e6()), (244, e7())]), 277),
            ],
            lines: vec![e1(), e2(), e3(), e4(), e5(), e6(), e7()],
            notes: nothing(),
        },
        Follower {
            name: "follower 4",
            runs: vec![
                (file_e1, pairs([(0, e1()), (45, e2()), (97, e3())]), 131),
                (file_e3, pairs([(131, e4()), (176, e5()), (214, e6())]), 244),
                (file_e4, pairs([(244, e7())]), 277),
            ],
            lines: vec![e1(), e2(), e3(), e4(), e5(), e6(), e7()],
            notes: nothing(),
        },
        Follower {
            name: "follower 5",
            runs: vec![
                (
                    file_e3,
                    pairs([(0, e1()), (45, g3()), (131, e4()), (176, e5()), (214, e6())]),
                    244,
                ),
                (file_e4, pairs([(244, e7())]), 277),
            ],
            lines: vec![e1(), e4(), e5(), e6(), e7()],
            notes: pairs([(45, g3())]),
        },
    ];

    for follower in followers {
        let name = follower.name;
        let mut position = pos(0);
        let mut lines: Vec<(LogPosition, LogEntry)> = Vec::new();
        let mut notes: Vec<(LogPosition, LogEntry)> = Vec::new();

        for (run, (version, expected, expected_next)) in follower.runs.into_iter().enumerate() {
            let (answer, next) = read_after(version, position);
            assert_eq!(answer, expected, "{name}, run {run}: the answer");
            assert_eq!(next, pos(expected_next), "{name}, run {run}: the position");
            assert!(
                next >= position,
                "{name}, run {run}: the position went back from {position} to {next}"
            );

            lines.extend(lines_of(&answer));
            notes.extend(notes_of(&answer));
            position = next;
        }

        let texts: Vec<LogEntry> = lines.iter().map(|(_, entry)| entry.clone()).collect();
        assert_eq!(texts, follower.lines, "{name}: the lines of all answers");
        assert_eq!(notes, follower.notes, "{name}: the notes of all answers");

        // No line of output is in two answers: the positions of the lines only grow.
        for pair in lines.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{name}: the line at {} came again or out of order",
                pair[1].0
            );
        }
    }
}

#[test]
fn case_68_a_position_of_an_earlier_version_is_good_in_every_later_one() {
    let files = example_files();
    let mut calls = 0;

    for (earlier_index, earlier) in files.iter().enumerate() {
        // Every position that the earlier version returns: with an entry, or to continue from.
        let (entries, next) = read_after(earlier.bytes, pos(0));
        let mut positions: Vec<LogPosition> =
            entries.iter().map(|(position, _)| *position).collect();
        positions.push(next);

        for later in &files[earlier_index..] {
            for position in &positions {
                let context = format!(
                    "the position {position} of {} in {}",
                    earlier.name, later.name
                );

                // Step 3 of the procedure: where reading starts.
                let (header_len, _, start_offset) = start_of_reading(later.bytes, *position);
                assert_eq!(header_len, later.header_len, "{context}");
                let Ok(start) = usize::try_from(start_offset) else {
                    panic!("{context}: the offset {start_offset} does not fit");
                };
                assert!(
                    start <= later.bytes.len(),
                    "{context}: reading starts at {start}, beyond the end of the file"
                );
                assert!(
                    start == later.header_len || (start > 0 && later.bytes[start - 1] == b'\n'),
                    "{context}: reading starts at {start}, which is not the start of an entry"
                );

                let reading = read(later.bytes, *position);
                assert_eq!(reading.start_offset, start_offset, "{context}");
                assert_eq!(
                    reading.next,
                    pos(later.end),
                    "{context}: the end of the log"
                );
                for (at, entry) in &reading.entries {
                    match entry {
                        LogEntry::Line(_) => assert!(
                            at >= position,
                            "{context}: a line of output at {at}, before the position"
                        ),
                        LogEntry::Gap(_) => {
                            assert_eq!(*at, pos(45), "{context}: the position of the note");
                        }
                    }
                }
                calls += 1;
            }
        }
    }

    // Ten pairs of files. E1 gives 4 positions, E2 and E3 give 6 each, E4 gives 6.
    assert_eq!(calls, 4 * 4 + 6 * 3 + 6 * 2 + 6);
    let ends: Vec<u64> = files.iter().map(|file| file.end).collect();
    assert_eq!(ends, [131, 214, 244, 277]);
}
