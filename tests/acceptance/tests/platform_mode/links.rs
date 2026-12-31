//! Cases 14 to 20: links and the shape of the path (specification, L1, L2, L4, S1, P1 to P4,
//! E1, E2, M4).

use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use pero_platform::EntryKind;

use crate::support::{
    as_user_0, at, call, expect_io, expect_io_source, expect_not, file, folder, link, mode_of, set,
    set_until_dropped, sock, target_of, temp, try_mode_of,
};

/// Case 14: a symbolic link at the last component is refused and never followed, whatever it
/// leads to: a socket, a regular file, a folder, nothing, itself or another link. The link
/// keeps its mode and its text, and what it leads to keeps its mode.
#[test]
fn case_14_a_link_at_the_last_component_is_refused_whatever_it_leads_to() {
    let t = temp();
    let (s, f, d) = (at(&t, "s"), at(&t, "f"), at(&t, "d"));
    let _listener = sock(&s);
    set(&s, 0o755);
    file(&f, b"x", 0o644);
    folder(&d);
    set(&d, 0o755);

    let links = [
        ("ls", "s", "a link to the socket"),
        ("lf", "f", "a link to the file"),
        ("ld", "d", "a link to the folder"),
        ("ln", "nothing", "a link to nothing"),
        ("lo", "lo", "a link to itself"),
        ("ll", "ls", "a link to the link to the socket"),
    ];
    for (name, target, _) in links {
        link(&at(&t, name), &at(&t, target));
    }

    for (name, target, text) in links {
        let what = format!("case 14: call(t/{name}, 0o600) of {text}");
        let x = at(&t, name);
        let before = mode_of(&x);
        expect_not(&what, call(&x, 0o600), &x, EntryKind::Link);
        assert_eq!(mode_of(&x), before, "{what}: the mode of the link itself");
        assert_eq!(
            target_of(&x),
            at(&t, target),
            "{what}: what the link leads to"
        );
    }

    assert_eq!(mode_of(&s), 0o755, "case 14: the mode of the socket t/s");
    assert_eq!(mode_of(&f), 0o644, "case 14: the mode of the file t/f");
    assert_eq!(mode_of(&d), 0o755, "case 14: the mode of the folder t/d");
}

/// Case 15: a path that ends in `/` or in `/.` does not have the link as its last component;
/// the system resolves it. A folder, and a link to a folder, written so is a folder. A
/// socket, and a link to a socket, written so is no folder to walk into. The path of each
/// error has the `/` or the `/.` at its end.
#[test]
fn case_15_a_path_that_ends_in_a_slash_or_a_dot_is_resolved_by_the_system() {
    let t = temp();
    let (s, d) = (at(&t, "s"), at(&t, "d"));
    let _listener = sock(&s);
    set(&s, 0o755);
    folder(&d);
    set(&d, 0o755);
    link(&at(&t, "ld"), &d);
    link(&at(&t, "ls"), &s);

    for rest in ["ld/", "ld/.", "d/"] {
        let what = format!("case 15: call(t/{rest}, 0o600)");
        let x = at(&t, rest);
        expect_not(&what, call(&x, 0o600), &x, EntryKind::Folder);
    }
    for rest in ["s/", "s/.", "ls/", "ls/."] {
        let what = format!("case 15: call(t/{rest}, 0o600)");
        let x = at(&t, rest);
        expect_io(&what, call(&x, 0o600), &x, io::ErrorKind::NotADirectory);
    }

    assert_eq!(mode_of(&s), 0o755, "case 15: the mode of the socket t/s");
    assert_eq!(mode_of(&d), 0o755, "case 15: the mode of the folder t/d");
}

/// Case 16: nothing at the path, a missing folder above it, and the empty path are `Io` with
/// the kind `NotFound`.
#[test]
fn case_16_a_path_that_names_nothing_is_not_found() {
    let t = temp();

    let nothing = at(&t, "nothing");
    expect_io(
        "case 16: call(t/nothing, 0o600)",
        call(&nothing, 0o600),
        &nothing,
        io::ErrorKind::NotFound,
    );
    let below = at(&t, "no/s");
    expect_io(
        "case 16: call(t/no/s, 0o600), where no folder t/no is",
        call(&below, 0o600),
        &below,
        io::ErrorKind::NotFound,
    );
    let empty = Path::new("");
    expect_io(
        "case 16: call(\"\", 0o600), the empty path",
        call(empty, 0o600),
        empty,
        io::ErrorKind::NotFound,
    );
}

/// Case 17: a regular file where a folder is expected is `Io` with the kind `NotADirectory`,
/// and the file keeps its mode.
#[test]
fn case_17_a_regular_file_where_a_folder_is_expected_is_not_a_directory() {
    let t = temp();
    let f = at(&t, "f");
    file(&f, b"x", 0o644);

    let x = at(&t, "f/s");
    expect_io(
        "case 17: call(t/f/s, 0o600)",
        call(&x, 0o600),
        &x,
        io::ErrorKind::NotADirectory,
    );
    assert_eq!(mode_of(&f), 0o644, "case 17: the mode of the file t/f");
}

/// Case 18: a path with a NUL byte is `Io` with the kind `InvalidInput` and no number of the
/// system: the system is not asked. A function that cut the path at the NUL byte would have
/// changed the socket.
#[test]
fn case_18_a_path_with_a_nul_byte_is_invalid_input_and_the_system_is_not_asked() {
    let t = temp();
    let s = at(&t, "s");
    let _listener = sock(&s);
    set(&s, 0o755);

    // The bytes of `t`, then `/s`, then a NUL byte, then `x`.
    let mut bytes = t.path().as_os_str().as_bytes().to_vec();
    bytes.extend_from_slice(b"/s\0x");
    let x = PathBuf::from(OsStr::from_bytes(&bytes));

    let what = "case 18: call of the path t/s, a NUL byte and x";
    let source = expect_io(what, call(&x, 0o600), &x, io::ErrorKind::InvalidInput);
    assert_eq!(
        source.raw_os_error(),
        None,
        "{what}: the source {source:?} has a number of the system, so the system was asked"
    );
    assert_eq!(mode_of(&s), 0o755, "case 18: the mode of the socket t/s");
}

/// Case 19: a folder above that the caller may not search. For an ordinary user the call is
/// `Io` with the kind `PermissionDenied`, and the socket keeps its mode. As the user id 0 the
/// folder stops nobody, and the case says so and asserts nothing about that answer.
#[test]
fn case_19_a_folder_that_may_not_be_searched_refuses_the_call() {
    let t = temp();
    let (d, s) = (at(&t, "d"), at(&t, "d/s"));
    folder(&d);
    let _listener = sock(&s);
    set(&s, 0o755);
    let guard = set_until_dropped(&d, 0o000, 0o700);

    let answer = call(&s, 0o600);

    drop(guard);
    let mode = try_mode_of(&s);
    if as_user_0(
        19,
        "that a folder that may not be searched refuses the call",
    ) {
        return;
    }
    expect_io(
        "case 19: call(t/d/s, 0o600) below a folder with the mode 0o000",
        answer,
        &s,
        io::ErrorKind::PermissionDenied,
    );
    match mode {
        Ok(mode) => assert_eq!(mode, 0o755, "case 19: the mode of the socket t/d/s"),
        Err(error) => panic!("case 19: cannot ask for the mode of t/d/s: {error}"),
    }
}

/// Case 20: a folder above that is a circle of links is `Io` with the error of the system for
/// it, with its number. The number differs between the systems, so the test learns it from
/// the system and names neither.
#[test]
fn case_20_a_circle_of_links_above_is_the_error_of_the_system_with_its_number() {
    let t = temp();
    let lo = at(&t, "lo");
    link(&lo, &lo);
    let x = at(&t, "lo/s");

    let learned = match std::fs::metadata(&x) {
        Err(error) => error,
        Ok(_) => panic!(
            "case 20: std::fs::metadata({}) succeeded below a link to itself",
            x.display()
        ),
    };
    let Some(number) = learned.raw_os_error() else {
        panic!(
            "case 20: the error of std::fs::metadata below a link to itself has no number of \
             the system: {learned:?}"
        );
    };

    let what = "case 20: call(t/lo/s, 0o600) below a link to itself";
    let source = expect_io_source(what, call(&x, 0o600), &x);
    assert_eq!(
        source.raw_os_error(),
        Some(number),
        "{what}: the number of the source {source:?}, and the system gives {number} for a \
         circle of links"
    );
}
