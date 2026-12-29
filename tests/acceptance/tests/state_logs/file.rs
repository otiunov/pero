//! Cases 15 to 27: what is at the place of the log (specification, FI1 to FI7, GA7,
//! decision D12).

use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use pero_contracts::step_log::{LogHeader, LogHeaderError};
use pero_state::{FileStore, LogRead, LogStore, ReadLogError};

use crate::support::{
    Expected, HEAD, RequestExt, Said, Scene, att, case_2, e1, e2, e3, e4, entries, file_e2,
    file_g0, folder, g3, joined, line_of, link, long, n0, not_a_position, pipe, ready, rename, req,
    said, want, write,
};

/// The answer of the empty log: no entries, `next` 0, clean.
fn nothing(ended: bool) -> LogRead {
    want(Vec::new(), 0).ended(ended)
}

#[test]
fn case_15_a_log_that_is_not_there_yet_is_the_empty_log_while_the_attempt_runs() {
    let scene = Scene::new(&[att(1, false)]);

    let requests = [
        req(),
        req().attempt(1).after(0),
        req().search("page"),
        req().limit(1).max_bytes(1),
    ];
    for request in &requests {
        scene.expect("case 15", request, &nothing(false));
    }
}

#[test]
fn case_16_the_empty_log_has_the_one_position_0() {
    let scene = Scene::new(&[att(1, false)]);

    scene.expect_refused(
        "case 16",
        &req().attempt(1).after(1),
        &not_a_position(scene.log(1), 1),
    );
}

#[test]
fn case_17_the_log_of_an_attempt_that_has_ended_is_missed() {
    let scene = Scene::new(&[att(1, true)]);
    let no_log = Said::NoLog { path: scene.log(1) };

    scene.expect_refused("case 17, the tail", &req(), &no_log);
    scene.expect_refused(
        "case 17, from the position 0",
        &req().attempt(1).after(0),
        &no_log,
    );
}

#[test]
fn case_18_the_file_under_which_the_wrapper_writes_a_log_is_never_looked_at() {
    let scene = Scene::new(&[att(1, false)]);
    write(
        &format!("{}/.attempt-1.log.tmp", scene.step_dir()),
        &file_e2(),
    );

    scene.expect("case 18, while the attempt runs", &req(), &nothing(false));

    scene.steps(&[att(1, true)]);
    scene.expect_refused(
        "case 18, after the attempt has ended",
        &req(),
        &Said::NoLog { path: scene.log(1) },
    );
}

#[test]
fn case_19_a_file_without_its_whole_header_is_the_empty_log() {
    let x35 = "x".repeat(35);
    let files: [(&str, &[u8]); 4] = [
        ("no bytes", b""),
        ("7 bytes of the header", b"pero-lo"),
        ("the header without its line feed", b"pero-log 1"),
        ("35 times x", x35.as_bytes()),
    ];
    for (name, bytes) in files {
        for ended in [false, true] {
            let scene = Scene::of(ended, bytes);
            let label = format!("case 19, {name}, ended {ended}");

            scene.expect(&label, &req(), &nothing(ended));
            scene.expect(&label, &req().attempt(1).after(0), &nothing(ended));
            scene.expect_refused(
                &label,
                &req().attempt(1).after(1),
                &not_a_position(scene.log(1), 1),
            );
        }
    }
}

#[test]
fn case_20_a_file_that_holds_its_header_alone_is_a_log_without_entries() {
    let scene = Scene::one(HEAD);

    scene.expect("case 20", &req(), &nothing(false));
    scene.expect("case 20", &req().attempt(1).after(0), &nothing(false));
    scene.expect_refused(
        "case 20",
        &req().attempt(1).after(1),
        &not_a_position(scene.log(1), 1),
    );
}

#[test]
fn case_21_a_header_and_a_fragment_are_a_log_without_entries() {
    let scene = Scene::one(&joined(&[HEAD, b"2026-12-10T03:00:04.000Z out fetch"]));

    scene.expect("case 21", &req(), &nothing(false));
    scene.expect("case 21", &req().attempt(1).after(0), &nothing(false));
}

#[test]
fn case_22_a_file_that_does_not_begin_with_the_header_is_no_log() {
    let x36 = "x".repeat(36);
    let a40 = "a".repeat(40);
    let files: [(&str, &[u8]); 6] = [
        ("hello", b"hello\n"),
        ("36 times x", x36.as_bytes()),
        ("40 times a", a40.as_bytes()),
        ("one line feed", b"\n"),
        ("an unknown member", b"pero-log 1 x=1\n"),
        ("a version with a zero before it", b"pero-log 01\n"),
    ];
    for (name, bytes) in files {
        let scene = Scene::one(bytes);
        let label = format!("case 22, {name}");
        let not_a_log = Said::NotALog { path: scene.log(1) };

        scene.expect_refused(&label, &req(), &not_a_log);
        scene.expect_refused(&label, &req().attempt(1).after(0), &not_a_log);

        if name == "hello" {
            // No byte of the file is in the error (GA7). The path is taken out first, so
            // that the name of the temporary folder cannot decide the test.
            let error = scene.refused(&req());
            let path = scene.log(1);
            let display = error.to_string().replace(&path, "<path>");
            let debug = format!("{error:?}").replace(&path, "<path>");
            assert!(!display.contains("hello"), "case 22: {display}");
            assert!(!debug.contains("hello"), "case 22: {debug}");
        }
    }
}

#[test]
fn case_23_a_log_of_a_newer_format_is_refused_with_the_version_that_was_found() {
    let bytes = joined(&[b"pero-log 2\n", &line_of(&e1())]);
    let scene = Scene::one(&bytes);
    let source = match LogHeader::decode(&bytes) {
        Err(LogHeaderError::Unsupported { source }) => source,
        other => panic!("case 23: the header was decoded as {other:?}"),
    };

    scene.expect_refused(
        "case 23",
        &req(),
        &Said::Unsupported {
            path: scene.log(1),
            source,
        },
    );
}

#[test]
fn case_24_a_note_that_is_not_where_the_header_names_it_fails_the_call() {
    let gap_45: &[u8] = b"pero-log 1 gap=45\n";
    let g3_line = line_of(&g3());
    let files: [(&str, Vec<u8>, u64); 7] = [
        (
            "(a) a line of output at the place of the note",
            joined(&[gap_45, &line_of(&e1()), &line_of(&e4())]),
            45,
        ),
        (
            "(b) a place beyond the end of the file",
            joined(&[b"pero-log 1 gap=1000\n", &line_of(&e1())]),
            1000,
        ),
        (
            "(c) the place is the end of the file",
            joined(&[gap_45, &line_of(&e1())]),
            45,
        ),
        (
            "(d) a note without its line feed",
            joined(&[gap_45, &line_of(&e1()), &g3_line[..40]]),
            45,
        ),
        (
            "(e) a place inside a line",
            joined(&[b"pero-log 1 gap=10\n", &line_of(&e1()), &g3_line]),
            10,
        ),
        (
            "(f) the largest number",
            joined(&[b"pero-log 1 gap=18446744073709551615\n", &line_of(&e1())]),
            18_446_744_073_709_551_615,
        ),
        // On the word of design review 2: a line at the place of the note that has no line
        // feed among its first 83 bytes, while the file goes on.
        (
            "(g) a long line at the place of the note",
            joined(&[gap_45, &line_of(&e1()), &line_of(&long())]),
            45,
        ),
    ];
    for (name, bytes, at) in files {
        let scene = Scene::one(&bytes);
        let label = format!("case 24 {name}");
        let no_note = Said::NoNote {
            path: scene.log(1),
            at,
        };

        scene.expect_refused(&label, &req(), &no_note);
        scene.expect_refused(&label, &req().attempt(1).after(0), &no_note);
    }
}

#[test]
fn case_25_a_note_at_the_position_0_is_read_as_every_note() {
    let scene = Scene::one(&file_g0());

    let whole = want(entries![n0@0, e2@45, e3@97], 131);
    scene.expect("case 25, the tail", &req(), &whole);
    scene.expect("case 25, after 0", &req().attempt(1).after(0), &whole);
    scene.expect("case 25, after 1", &req().attempt(1).after(1), &whole);
    scene.expect(
        "case 25, after 45",
        &req().attempt(1).after(45),
        &want(entries![e2@45, e3@97], 131),
    );
    scene.expect(
        "case 25, after 45 with a limit",
        &req().attempt(1).after(45).limit(1),
        &want(entries![e2@45], 97).more(),
    );
}

/// The two requests of case 26 are refused with `NotAFile` and the path of the log.
fn assert_not_a_file(label: &str, scene: &Scene) {
    let not_a_file = Said::NotAFile { path: scene.log(1) };
    scene.expect_refused(label, &req(), &not_a_file);
    scene.expect_refused(label, &req().attempt(1).after(0), &not_a_file);
}

#[test]
fn case_26_a_folder_or_a_link_at_the_place_of_the_log_is_no_file() {
    for ended in [false, true] {
        // (a) A folder.
        let scene = Scene::new(&[att(1, ended)]);
        folder(&scene.log(1));
        assert_not_a_file(&format!("case 26 (a), ended {ended}"), &scene);

        // (b) A link to a file that holds a log.
        let scene = Scene::new(&[att(1, ended)]);
        let elsewhere = format!("{}/elsewhere.log", scene.tmp.path());
        write(&elsewhere, &file_e2());
        link(&elsewhere, &scene.log(1));
        assert_not_a_file(&format!("case 26 (b), ended {ended}"), &scene);

        // (c) A link to a path at which nothing is.
        let scene = Scene::new(&[att(1, ended)]);
        link(&format!("{}/nothing", scene.tmp.path()), &scene.log(1));
        assert_not_a_file(&format!("case 26 (c), ended {ended}"), &scene);
    }
}

#[test]
fn case_26_d_a_named_pipe_at_the_place_of_the_log_is_refused_without_being_opened() {
    // Nothing opens the pipe during the whole test: not the test, whose `tree` lists a pipe
    // without opening it, and not a correct store. Nothing ever writes to it.
    for ended in [false, true] {
        let scene = Scene::new(&[att(1, ended)]);
        let log = scene.log(1);
        pipe(&log);
        let before = scene.tmp.tree();

        // One store, built and used on a thread of its own. The thread is never joined: a
        // store that opened the pipe would wait in `open` for a writer that never comes,
        // inside the one poll of `ready`, and a join would wait with it. The watchdog of
        // `wait_for` then ends the test as a failure, and the waiting thread ends with the
        // test process. A call that panicked closes the channel, which fails the test at
        // once.
        let root = scene.tmp.root().to_owned();
        type Results = (Result<LogRead, ReadLogError>, Result<LogRead, ReadLogError>);
        let (sender, receiver) = mpsc::channel::<Results>();
        std::thread::spawn(move || {
            let store = FileStore::new(root).unwrap();
            let first = ready(store.read_log(&req()));
            let second = ready(store.read_log(&req().attempt(1).after(0)));
            // The test may have ended by its watchdog: then nobody receives.
            let _ = sender.send((first, second));
        });
        let (first, second) = wait_for(
            "the two reads to return for a log that is a named pipe",
            || match receiver.try_recv() {
                Ok(results) => Some(results),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    panic!(
                        "case 26 (d): the thread of the store ended without a result: a call panicked"
                    )
                }
            },
        );

        let not_a_file = Said::NotAFile { path: log.clone() };
        for (name, result) in [("the tail", first), ("from the position 0", second)] {
            match result {
                Ok(read) => panic!("case 26 (d), ended {ended}, {name}: the read gave {read:?}"),
                Err(error) => assert_eq!(
                    said(&error),
                    not_a_file,
                    "case 26 (d), ended {ended}, {name}"
                ),
            }
        }
        assert!(
            scene.tmp.tree() == before,
            "case 26 (d), ended {ended}: the reads changed the data root"
        );
    }
}

#[test]
fn case_27_a_link_at_a_folder_on_the_way_to_the_log_is_followed() {
    let scene = Scene::one(&file_e2());
    let moved = format!("{}/moved", scene.tmp.path());
    rename(&scene.step_dir(), &moved);
    link(&moved, &scene.step_dir());

    scene.expect("case 27", &req(), &case_2());
}
