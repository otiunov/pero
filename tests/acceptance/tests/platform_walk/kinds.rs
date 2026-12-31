//! Cases 5 and 15: what is not a regular file, and the texts and the bounds of the interface
//! (specification, section 4, A1, A5, N3, N4).
//!
//! No test here opens a named pipe or connects to a socket: the function under test is the
//! only thing that touches them. The calls on a named pipe run on a thread of their own, so
//! that a function that waits in an open is ended by the watchdog and holds no test.

use std::error::Error;
use std::io::{self, ErrorKind};
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::sync::mpsc::{TryRecvError, channel};

use pero_acceptance::wait_for;
use pero_platform::{EntryKind, OpenedFile, WalkError, WalkedPath, open_walked};

use crate::support::{Folder, ReadAnswer, dir, expect_not, file, link, read};

/// A named pipe, made with the command `mkfifo`, which must succeed. The acceptance crate has
/// no `unsafe`, so it cannot make one itself. `mkfifo` ends at once; `status` runs it to its
/// end and collects it. Nothing opens the pipe here, and no test does.
fn pipe(path: &str) {
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => {
            panic!("cannot run mkfifo, which case 5 needs for the named pipe {path:?}: {error}")
        }
    };
    assert!(
        status.success(),
        "mkfifo {path:?} ended with {status}: case 5 cannot make its named pipe"
    );
}

#[test]
fn case_05_what_is_no_regular_file_is_named_and_a_named_pipe_is_not_opened() {
    let c = Folder::in_c();
    let folder = c.at("folder");
    dir(&folder);
    // A socket, bound by the test and kept until the end; nothing connects to it.
    let s = c.at("s");
    let listener = match UnixListener::bind(&s) {
        Ok(listener) => listener,
        Err(error) => panic!("case 5: cannot bind the Unix socket {s:?}: {error}"),
    };
    // A named pipe that nobody opens, and a link to it.
    let (named_pipe, to_pipe) = (c.at("pipe"), c.at("to-pipe"));
    pipe(&named_pipe);
    link(&to_pipe, "pipe");

    let error = expect_not(
        "case 5: read(<c>/folder)",
        read(&folder),
        &folder,
        EntryKind::Folder,
    );
    assert_eq!(
        error.to_string(),
        format!("{folder} is a folder, not a regular file"),
        "case 5: the message of read(<c>/folder)"
    );
    expect_not("case 5: read(<c>/s)", read(&s), &s, EntryKind::Socket);
    expect_not(
        "case 5: read(/dev/null)",
        read("/dev/null"),
        "/dev/null",
        EntryKind::Device,
    );

    // The two calls for the pipe are made in a thread of their own. It is never joined: a
    // function that waited in the open of the pipe would wait for a writer that never comes.
    let (sender, receiver) = channel::<(ReadAnswer, ReadAnswer)>();
    let (first, second) = (named_pipe.clone(), to_pipe.clone());
    std::thread::spawn(move || {
        let answers = (read(&first), read(&second));
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(answers);
    });
    let what = "case 5: read(<c>/pipe) and read(<c>/to-pipe) to return, although nobody writes \
                to the named pipe";
    let (of_the_pipe, of_the_link) = wait_for(what, || match receiver.try_recv() {
        Ok(answers) => Some(answers),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!("{what}: the thread ended without a result: a call panicked")
        }
    });
    // The look refuses the pipe, and it is not opened.
    expect_not(
        "case 5: read(<c>/pipe)",
        of_the_pipe,
        &named_pipe,
        EntryKind::NamedPipe,
    );
    expect_not(
        "case 5: read(<c>/to-pipe)",
        of_the_link,
        &to_pipe,
        EntryKind::NamedPipe,
    );

    // The socket is held until here.
    drop(listener);
}

/// The bound of case 15, through a generic function: the case does not compile otherwise.
fn sent_to_another_thread<T: Send>() {}

/// The error of a call that must fail.
fn the_error(what: &str, answer: Result<OpenedFile, WalkError>) -> WalkError {
    match answer {
        Err(error) => error,
        Ok(opened) => panic!("{what}: expected an error, got {opened:?}"),
    }
}

/// No message ends with a full stop or starts with a capital letter.
fn expect_the_form_of_a_message(what: &str, text: &str) {
    assert!(
        !text.ends_with('.'),
        "{what}: the message {text:?} ends with a full stop"
    );
    assert!(
        !text.starts_with(char::is_uppercase),
        "{what}: the message {text:?} starts with a capital letter"
    );
}

#[test]
fn case_15_the_messages_their_sources_and_the_three_types_that_are_send() {
    let c = Folder::in_c();
    file(&c.at("f"), b"x");
    let d = c.at("d");
    dir(&d);
    let missing = c.at("missing");

    let what = "case 15: open_walked(\"x/y\")";
    let error = the_error(what, open_walked("x/y"));
    assert_eq!(
        error.to_string(),
        "the path x/y does not start with /",
        "{what}"
    );
    expect_the_form_of_a_message(what, &error.to_string());
    if let Some(source) = error.source() {
        panic!("{what}: {error:?} has the source {source:?}, expected none");
    }

    let what = "case 15: open_walked(<c>/d)";
    let error = the_error(what, open_walked(&d));
    assert_eq!(
        error.to_string(),
        format!("{d} is a folder, not a regular file"),
        "{what}"
    );
    expect_the_form_of_a_message(what, &error.to_string());
    if let Some(source) = error.source() {
        panic!("{what}: {error:?} has the source {source:?}, expected none");
    }

    let what = "case 15: open_walked(<c>/missing)";
    let error = the_error(what, open_walked(&missing));
    assert_eq!(
        error.to_string(),
        format!("cannot walk the path {missing}"),
        "{what}"
    );
    expect_the_form_of_a_message(what, &error.to_string());
    let source: &(dyn Error + 'static) = match error.source() {
        Some(source) => source,
        None => panic!("{what}: {error:?} has no source, expected the error of the system"),
    };
    match source.downcast_ref::<io::Error>() {
        Some(source) => assert_eq!(
            source.kind(),
            ErrorKind::NotFound,
            "{what}: the kind of the source of {error:?}"
        ),
        None => panic!("{what}: the source of {error:?} is no std::io::Error: {source:?}"),
    }

    sent_to_another_thread::<WalkedPath>();
    sent_to_another_thread::<WalkError>();
    sent_to_another_thread::<OpenedFile>();
}
