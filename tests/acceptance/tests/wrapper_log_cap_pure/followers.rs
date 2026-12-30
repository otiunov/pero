//! Case 19: two followers of a log that drops its middle again and again (specification,
//! CF5, CF7, CF11, CF12, CV4, CV5; 015 F8.3).
//!
//! A follower is code of the test: it runs `read_after` with the position that its run
//! before returned, on the bytes of the file as they are after a call of `append`. Nothing
//! runs beside the test, and nothing waits.

use pero_contracts::step_log::{LogEntry, LogGap, LogPosition};

use crate::support::{Entry, Run, SMALL, Xorshift, positions_of, read_after, shown, size_of};

/// One follower of the test.
struct Follower {
    /// `quick` or `slow`, for the messages.
    name: &'static str,
    /// The position that its next run gives: at first the start of the log.
    position: LogPosition,
    /// For every entry of the list, whether a run of this follower returned it.
    got: Vec<bool>,
    /// How many of its runs returned the note.
    notes: usize,
}

impl Follower {
    fn new(name: &'static str) -> Follower {
        Follower {
            name,
            position: LogPosition::START,
            got: Vec::new(),
            notes: 0,
        }
    }

    /// One run: `read_after(file, its position)`, the checks of the case, and the returned
    /// position as the next one. `all` is every entry appended so far.
    fn run(&mut self, file: &[u8], all: &[Entry]) {
        let name = self.name;
        let given = self.position;
        let read = read_after(file, given);
        let positions = positions_of(all);

        // The returned position is not below the one given and is the sum of the lengths of
        // all entries so far.
        assert!(read.next >= given, "{name}: {} after {given}", read.next);
        assert_eq!(read.next, LogPosition::new(size_of(all)), "{name}");

        // Every returned line has a position at or above the one given, the position that
        // its entry has in the list, and its bytes; the lines come in the order of their
        // positions; and no line comes twice over the whole run.
        self.got.resize(all.len(), false);
        let mut returned = vec![false; all.len()];
        let mut before: Option<LogPosition> = None;
        for (position, line) in read.lines() {
            assert!(
                position >= given,
                "{name}: a line at {position}, below the given position {given}"
            );
            let index = match positions.binary_search(&position.get()) {
                Ok(index) => index,
                Err(_) => {
                    panic!("{name}: a line has the position {position}, at which no entry begins")
                }
            };
            let mut again = Vec::new();
            LogEntry::Line(line.clone()).encode(&mut again).unwrap();
            assert!(
                again == all[index].bytes(),
                "{name}: the line at the position {position} is not the entry {index}: {}",
                shown(&again)
            );
            assert!(
                before.is_none_or(|before| position > before),
                "{name}: the line at {position} comes behind the line at {before:?}"
            );
            before = Some(position);
            assert!(
                !self.got[index],
                "{name}: the entry {index} at {position} is returned a second time"
            );
            self.got[index] = true;
            returned[index] = true;
        }

        let notes = read.notes();
        assert!(notes.len() <= 1, "{name}: {notes:?}");
        self.notes += notes.len();

        // The entries between the given and the returned position that this run does not
        // return: all of them lie in what the note of this version stands for, and whenever
        // there is one, the run returned the note.
        let first = positions.partition_point(|position| *position < given.get());
        let missing: Vec<usize> = (first..all.len())
            .filter(|index| !returned[*index])
            .collect();
        if !missing.is_empty() {
            let (Some(g), Some(note)) = (read.header.gap_at, read.note) else {
                panic!(
                    "{name}: the entries {missing:?} are not returned, and the version has no note"
                );
            };
            for index in &missing {
                let position = positions[*index];
                assert!(
                    g.get() <= position && position < g.get() + note.bytes,
                    "{name}: the entry {index} at {position} is not returned, and the note at {g} stands for {} bytes",
                    note.bytes
                );
            }
            assert_eq!(
                notes,
                [(g, note)],
                "{name}: the run did not return the note"
            );
        }

        self.position = read.next;
    }
}

#[test]
fn case_19_followers_keep_their_place_across_every_drop() {
    let mut run = Run::with_cap(SMALL);
    let mut rng = Xorshift::new(8);
    let all: Vec<Entry> = (0..3_000).map(|i| rng.entry(i)).collect();
    // 5 entries in every call.
    let calls: Vec<&[Entry]> = all.chunks(5).collect();
    assert_eq!(calls.len(), 600);

    let mut quick = Follower::new("quick");
    let mut slow = Follower::new("slow");
    // The place of the note and the note of the latest version that had one.
    let mut latest: Option<(LogPosition, LogGap)> = None;

    for (number, call) in calls.iter().enumerate() {
        run.append(call);
        let file = run.log.read();

        // The quick follower after every call, the slow one after every 100th and after the
        // last.
        quick.run(&file, &run.all);
        if (number + 1) % 100 == 0 || number + 1 == calls.len() {
            slow.run(&file, &run.all);
        }

        // In all versions that have a note its place is the same, and its numbers never get
        // smaller.
        let version = read_after(&file, LogPosition::START);
        match (version.header.gap_at, version.note, latest) {
            (Some(g), Some(note), Some((g_before, note_before))) => {
                assert_eq!(g, g_before, "after the call {number}");
                assert!(
                    note.bytes >= note_before.bytes && note.lines >= note_before.lines,
                    "after the call {number} the note is {note:?}, and it was {note_before:?}"
                );
                latest = Some((g, note));
            }
            (Some(g), Some(note), None) => latest = Some((g, note)),
            (None, None, None) => {}
            other => panic!("after the call {number}: a version without its note: {other:?}"),
        }
    }

    assert_eq!(run.all.len(), 3_000);
    // The slow follower is given the note at least once: it is further behind the end of
    // the log than the tail that a drop keeps.
    assert!(
        slow.notes >= 1,
        "the slow follower was never given the note"
    );
    assert!(latest.is_some(), "no version had a note");
    // Both end at the end of the log.
    assert_eq!(quick.position, LogPosition::new(size_of(&run.all)));
    assert_eq!(slow.position, quick.position);
}
