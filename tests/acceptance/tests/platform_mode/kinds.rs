//! Cases 10 to 13: what is not a socket (specification, K2, K3, M4, M5).
//!
//! No test here opens a named pipe or a device: the function under test is the only thing
//! that touches them, and it may open neither. The call on a named pipe runs through
//! `threaded`, so that a function that opened the pipe in a way that waits is ended by the
//! watchdog and holds no test.

use std::os::unix::fs::FileTypeExt;
use std::path::Path;

use pero_platform::EntryKind;

use crate::support::{
    at, call, expect_file, expect_not, file, folder, mode_of, pipe, set, temp, threaded,
};

/// Case 10: a regular file is refused by name and keeps its mode and its bytes, also one
/// with the mode `0o000`.
#[test]
fn case_10_a_regular_file_is_refused_and_keeps_its_mode() {
    let t = temp();
    let (f, g) = (at(&t, "f"), at(&t, "g"));
    file(&f, b"x", 0o644);
    file(&g, b"", 0o000);

    expect_file("case 10: call(t/f, 0o600)", call(&f, 0o600), &f);
    expect_file("case 10: call(t/g, 0o600)", call(&g, 0o600), &g);

    assert_eq!(mode_of(&f), 0o644, "case 10: the mode of t/f");
    match std::fs::read(&f) {
        Ok(bytes) => assert_eq!(bytes, b"x", "case 10: the bytes of t/f"),
        Err(error) => panic!("case 10: cannot read t/f after the call: {error}"),
    }
    assert_eq!(mode_of(&g), 0o000, "case 10: the mode of t/g");
}

/// Case 11: a folder is `NotASocket` with `Folder` and keeps its mode.
#[test]
fn case_11_a_folder_is_refused_and_keeps_its_mode() {
    let t = temp();
    let d = at(&t, "d");
    folder(&d);
    set(&d, 0o755);

    expect_not(
        "case 11: call(t/d, 0o600)",
        call(&d, 0o600),
        &d,
        EntryKind::Folder,
    );
    assert_eq!(mode_of(&d), 0o755, "case 11: the mode of t/d");
}

/// Case 12: a named pipe that no process has open is `NotASocket` with `NamedPipe`, at once,
/// and keeps its mode. A function that opened the pipe in a way that waits would never
/// answer, and the watchdog would end the case.
#[test]
fn case_12_a_named_pipe_that_nothing_has_open_is_refused_at_once() {
    let t = temp();
    let p = at(&t, "p");
    pipe(&p);
    set(&p, 0o644);

    let what = "case 12: call(t/p, 0o600) of a named pipe that no process has open";
    let path = p.clone();
    let answer = threaded(what, move || call(&path, 0o600));
    expect_not(what, answer, &p, EntryKind::NamedPipe);
    assert_eq!(mode_of(&p), 0o644, "case 12: the mode of t/p");
}

/// Case 13: `/dev/null` is a device. It is the only path outside the temporary folder that a
/// test gives to the function, and it is asked for the mode that it has, so that no answer of
/// the function could change it (T2).
#[test]
fn case_13_dev_null_is_a_device_and_is_asked_for_the_mode_that_it_has() {
    let null = Path::new("/dev/null");
    let file_type = match std::fs::symlink_metadata(null) {
        Ok(metadata) => metadata.file_type(),
        Err(error) => panic!("case 13: cannot look at /dev/null, which the case needs: {error}"),
    };
    assert!(
        file_type.is_char_device(),
        "case 13: /dev/null names no character device on this system, but {file_type:?}: the \
         case cannot establish the device that it needs"
    );
    let has = mode_of(null);
    assert!(
        has & !0o777 == 0,
        "case 13: /dev/null has the mode {has:#o}, with a bit beyond the nine permission bits: \
         the case cannot ask for the mode that the device has"
    );

    let what = format!("case 13: call(\"/dev/null\", {has:#o}), the mode that it has");
    expect_not(&what, call(null, has), null, EntryKind::Device);
    assert_eq!(mode_of(null), has, "{what}: the mode of /dev/null");
}
