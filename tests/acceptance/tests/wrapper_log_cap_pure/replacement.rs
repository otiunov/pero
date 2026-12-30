//! Cases 9 to 12: the replacement and what a reader sees of it (specification, CR1, CR6, CR7,
//! CF3, CF6, CF10, CF12, CV1 to CV3, CV6; 015 F7.2, F7.4, F8.1). Cases 9, 10 and 11 are the
//! three tests that design review 2 of 015 asks of the writer for F7.4.

use std::fs::{self, File};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use pero_contracts::step_log::LogPosition;

use crate::support::{
    HEADER, Log, Run, SMALL, Xorshift, assert_bytes, header, note, read_through, thousands,
    whole_version,
};

#[test]
fn case_09_a_handle_that_was_opened_before_a_drop_keeps_the_replaced_file() {
    // (a) A handle on the file before its first drop.
    let mut log = Log::small();
    log.append_thousands(0..=64);
    let mut old = File::open(&log.path).unwrap();
    let before = log.read();
    assert_eq!(before.len(), 65_011);

    log.append_thousands(65..=65);
    assert_eq!(log.read().len(), 32_071, "the entry 65 did not drop");
    assert_bytes(&read_through(&mut old), &before);

    let mut mid = File::open(&log.path).unwrap();
    log.append_thousands(66..=98);
    log.append_thousands(99..=99);
    assert_eq!(log.read().len(), 32_071, "the entry 99 did not drop");

    // Through `old`, again: exactly `before`, byte for byte and of the same length.
    assert_bytes(&read_through(&mut old), &before);
    // Through `mid`: the file of case 7 before its second drop.
    let through_mid = read_through(&mut mid);
    assert_eq!(through_mid.len(), 65_071);
    assert_bytes(
        &through_mid,
        &[
            header(16_000),
            thousands(0..=15),
            note(65, 34_000, 34),
            thousands(50..=98),
        ]
        .concat(),
    );

    // (b) One call with four entries, of which the third does not fit.
    let mut second = Log::small();
    second.append_thousands(0..=62);
    let mut old2 = File::open(&second.path).unwrap();

    second.file.append(&thousands(63..=66)).unwrap();

    // The two entries of the call that fitted were written to the file before it was
    // replaced.
    let through_old2 = read_through(&mut old2);
    assert_eq!(through_old2.len(), 65_011);
    assert_bytes(&through_old2, &[HEADER, &thousands(0..=64)].concat());
    let file = second.read();
    assert_bytes(
        &file,
        &[
            header(16_000),
            thousands(0..=15),
            note(65, 34_000, 34),
            thousands(50..=66),
        ]
        .concat(),
    );
    assert_eq!(file.len(), 33_071);
}

#[test]
fn case_10_the_name_of_the_log_leads_to_a_whole_version_at_every_moment() {
    /// The entries that are appended at least.
    const ENTRIES: u64 = 20_000;
    /// The reads that the reader finishes at least.
    const READS: usize = 2_000;
    /// Where the first thread gives up.
    const GIVE_UP: u64 = 400_000;

    let mut run = Run::with_cap(SMALL);
    let stop = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicUsize::new(0));

    // The reader: the whole file at `path` again and again, each time through a new open,
    // until the first thread tells it to stop. It never reads the file with the temporary
    // name. A read that is no whole version ends it with a panic, which the join passes on.
    let reader = {
        let path = run.log.path.clone();
        let stop = Arc::clone(&stop);
        let finished = Arc::clone(&finished);
        std::thread::spawn(move || {
            let mut reads = 0;
            let mut end_before = LogPosition::START;
            while !stop.load(Ordering::SeqCst) {
                let bytes = match fs::read(&path) {
                    Ok(bytes) => bytes,
                    Err(error) => panic!(
                        "the read {reads} could not read the file at the name of the log: {error}"
                    ),
                };
                // At most 65 536 bytes; a header; the note where the header names it; every
                // other whole line a line of output.
                let end = whole_version(&bytes, SMALL);
                assert!(
                    end >= end_before,
                    "the read {reads} has the end {end}, below the end {end_before} of the read before it"
                );
                end_before = end;
                reads += 1;
                finished.store(reads, Ordering::SeqCst);
            }
            reads
        })
    };

    // The first thread: generated entries, one per call.
    let mut rng = Xorshift::new(9);
    let mut appended = 0;
    while appended < GIVE_UP
        && (appended < ENTRIES || finished.load(Ordering::SeqCst) < READS)
        && !reader.is_finished()
    {
        run.append(&[rng.entry(appended)]);
        appended += 1;
    }
    stop.store(true, Ordering::SeqCst);
    let reads = match reader.join() {
        Ok(reads) => reads,
        Err(panic) => std::panic::resume_unwind(panic),
    };

    // By number and not by time. A run that ends here has met the bound of the case itself:
    // the reader got too little of the processor to finish its reads while the first thread
    // appended 400 000 entries. That is how the two threads were scheduled, and no fault of
    // the product (design review 1, F4).
    assert!(
        reads >= READS,
        "the reader finished {reads} reads while {appended} entries were appended: the case met its own bound of {GIVE_UP} entries, by the scheduling of its two threads and not by a fault of the product"
    );
    assert!(appended >= ENTRIES);
    assert!(
        run.reference.drops() > 400,
        "the reference made {} drops for {appended} entries",
        run.reference.drops()
    );

    // After the join the version is right.
    run.version_is_right();
}

#[test]
fn case_11_between_two_drops_the_file_only_grows_at_its_end() {
    // The log of case 6 after the entry 65.
    let mut log = Log::small();
    log.append_thousands(0..=65);
    let mut h = File::open(&log.path).unwrap();
    let mut before = read_through(&mut h);
    assert_eq!(before.len(), 32_071);

    for i in 66..=98 {
        log.append_thousands(i..=i);

        let through_the_handle = read_through(&mut h);
        let anew = log.read();
        assert_bytes(&through_the_handle, &anew);
        assert!(
            anew.starts_with(&before),
            "after the entry {i} the file does not begin with what it held before"
        );
        assert_eq!(anew.len(), before.len() + 1_000, "after the entry {i}");
        before = anew;
    }
    assert_eq!(before.len(), 65_071);
}

#[test]
fn case_12_a_file_that_was_left_at_the_temporary_name_is_used_and_gone() {
    let mut log = Log::small();
    fs::write(&log.tmp, [b'z'; 100]).unwrap();

    // All `Ok`.
    log.append_thousands(0..=65);

    let file = log.read();
    assert_bytes(
        &file,
        &[
            header(16_000),
            thousands(0..=15),
            note(65, 34_000, 34),
            thousands(50..=65),
        ]
        .concat(),
    );
    assert_eq!(file.len(), 32_071);
    log.holds_only_the_log();
}
