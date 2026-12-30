//! Cases 17, 18 and 20: generated entries against the reference, one entry and many entries
//! in a call, and the default cap at its real size (specification, CF1, CF3, CF4, CF6, CF8
//! to CF11, CK1, CR2, CV1, CV8, CC2).

use std::fs::{self, File};
use std::io::Read as _;

use pero_contracts::step_log::{LogEntry, LogGap, LogPosition};
use pero_wrapper::LogFile;

use crate::support::{
    Entry, HEADER, LONGEST, Run, Xorshift, assert_bytes, entry, folder, header, len_of, names_in,
    read_after, t0_plus_ms,
};

/// The first `n` bytes of the file at this path.
fn first_bytes(path: &std::path::Path, n: usize) -> Vec<u8> {
    let mut bytes = vec![0; n];
    File::open(path).unwrap().read_exact(&mut bytes).unwrap();
    bytes
}

#[test]
fn case_17_generated_entries_one_in_a_call() {
    for (cap, seed) in [(65_536_u64, 1), (65_536, 2), (100_000, 3)] {
        let what = format!("the cap {cap}, the seed {seed}");
        let quarter = cap / 4;
        let mut run = Run::with_cap(cap);
        let mut rng = Xorshift::new(seed);

        for i in 0..2_000 {
            let next = rng.entry(i);
            let before = len_of(&run.log.path);

            let dropped = run.append(std::slice::from_ref(&next)) == 1;

            // After every call the version is right.
            let file = run.version_is_right();
            // After every call in which the reference made a drop, and after every 16th
            // call, the version reads right.
            if dropped || (i + 1) % 16 == 0 {
                run.version_reads_right(&file);
            }
            if dropped {
                // Before a drop the file is nearly full.
                assert!(
                    before > cap - LONGEST as u64,
                    "{what}: the entry {i} dropped from a file of {before} bytes"
                );
                // Directly after it the file has at most half the cap and 119 bytes, and
                // the entry.
                assert!(
                    file.len() as u64 <= 2 * quarter + 119 + next.size(),
                    "{what}: after the drop of the entry {i} the file has {} bytes",
                    file.len()
                );
                // The bytes between the note and that entry, the tail, are at most a
                // quarter of the cap.
                let read = read_after(&file, LogPosition::START);
                let (Some(g), Some(note)) = (read.header.gap_at, read.note) else {
                    panic!("{what}: after the drop of the entry {i} the file has no note");
                };
                let mut note_bytes = Vec::new();
                LogEntry::Gap(note).encode(&mut note_bytes).unwrap();
                let behind_the_note = read.header_len as u64 + g.get() + note_bytes.len() as u64;
                let tail = file.len() as u64 - behind_the_note - next.size();
                assert!(
                    tail <= quarter,
                    "{what}: the drop of the entry {i} kept a tail of {tail} bytes"
                );
                assert_eq!(tail, run.reference.kept_tail_bytes(), "{what}");
            }
        }

        assert!(
            run.reference.drops() >= 50,
            "{what}: the reference made {} drops",
            run.reference.drops()
        );
    }
}

#[test]
fn case_18_generated_entries_many_in_a_call() {
    let runs: [(u64, u64, usize, u64); 4] = [
        (65_536, 4, 7, 3_000),
        (65_536, 5, 64, 3_000),
        (262_144, 6, 7, 3_000),
        (1_048_576, 7, 64, 6_000),
    ];
    for (cap, seed, in_a_call, entries) in runs {
        let what = format!("the cap {cap}, the seed {seed}, {in_a_call} entries in a call");
        let mut run = Run::with_cap(cap);
        let mut rng = Xorshift::new(seed);
        let all: Vec<Entry> = (0..entries).map(|i| rng.entry(i)).collect();
        // That many entries joined in every call, and the rest in the last call.
        let calls: Vec<&[Entry]> = all.chunks(in_a_call).collect();

        for (number, call) in calls.iter().enumerate() {
            // The reference takes the entries one by one, and the product all of them in one
            // call: the file does not depend on how the entries were divided among the calls.
            let mut drops = 0;
            let mut appended = Vec::new();
            for one in *call {
                appended.push(one.clone());
                if run.reference.push(one.clone()) {
                    drops += 1;
                    if cap == 1_048_576 {
                        // A head and a tail of more than one block of the copy.
                        assert!(
                            run.reference.head_bytes() > 65_536,
                            "{what}: a head of {} bytes",
                            run.reference.head_bytes()
                        );
                        assert!(
                            run.reference.kept_tail_bytes() > 65_536,
                            "{what}: a tail of {} bytes",
                            run.reference.kept_tail_bytes()
                        );
                    }
                }
            }
            let joined: Vec<u8> = appended.iter().flat_map(Entry::bytes).collect();
            if let Err(error) = run.log.file.append(&joined) {
                panic!("{what}: the call {number} was not appended: {error:?}");
            }
            run.all.extend(appended);

            // After every call the version is right.
            let file = run.version_is_right();
            // After every call in which the reference made a drop, and after the last, the
            // version reads right.
            if drops > 0 || number + 1 == calls.len() {
                run.version_reads_right(&file);
            }
        }

        assert_eq!(run.all.len() as u64, entries, "{what}");
        if cap == 1_048_576 {
            assert!(
                run.reference.drops() >= 8,
                "{what}: the reference made {} drops",
                run.reference.drops()
            );
        }
    }
}

#[test]
fn case_20_the_default_cap_at_its_real_size() {
    /// The number of the call that causes the first drop.
    const DROP: u64 = 3_194;
    let n = LONGEST as u64;

    let (dir, path, _) = folder();
    let mut log = LogFile::create(&path).unwrap();
    assert_eq!(log.cap(), 52_428_800);

    for i in 0..3_200 {
        if let Err(error) = log.append(&entry(i, LONGEST)) {
            panic!("the entry {i} was not appended: {error:?}");
        }

        // The length of the file after every call: never above the cap.
        let len = len_of(&path);
        assert!(
            len <= 52_428_800,
            "after the call {i} the file has {len} bytes"
        );
        if i < DROP {
            assert_eq!(len, 11 + (i + 1) * n, "after the call {i}");
        } else {
            assert_eq!(len, 26_213_237 + (i - DROP) * n, "after the call {i}");
        }

        if i == DROP - 1 {
            assert_eq!(len, 52_426_327);
            assert!(first_bytes(&path, 24).starts_with(HEADER));
        }
        if i == DROP {
            assert_eq!(len, 26_213_237);
            assert_eq!(header(13_098_372).len(), 24);
            assert_bytes(&first_bytes(&path, 24), &header(13_098_372));
        }
    }

    // At the end.
    let file = fs::read(&path).unwrap();
    assert_eq!(file.len(), 26_295_307);

    let read = read_after(&file, LogPosition::START);
    assert_eq!(read.header.gap_at, Some(LogPosition::new(13_098_372)));
    // The entries 0 to 797, the note, and the entries 2 396 to 3 199.
    let numbers: Vec<Option<u64>> = (0..798)
        .map(Some)
        .chain([None])
        .chain((2_396..3_200).map(Some))
        .collect();
    assert_eq!(read.entries.len(), numbers.len());
    for ((position, found), number) in read.entries.iter().zip(numbers) {
        match number {
            Some(i) => {
                assert_eq!(*position, LogPosition::new(n * i), "the entry {i}");
                let mut again = Vec::new();
                found.encode(&mut again).unwrap();
                assert!(
                    again == entry(i, LONGEST),
                    "the entry at the position {position} is not the entry {i}"
                );
            }
            None => {
                assert_eq!(*position, LogPosition::new(13_098_372));
                assert_eq!(
                    *found,
                    LogEntry::Gap(LogGap {
                        at: t0_plus_ms(DROP),
                        bytes: 26_229_572,
                        lines: 1_598,
                    })
                );
            }
        }
    }
    assert_eq!(read.next, LogPosition::new(52_524_800));

    // `dir` holds only the log.
    assert_eq!(names_in(dir.path()), ["attempt-1.log"]);
}
