//! Reading the bytes of a workflow file: the cases 39 to 42.

use std::io::ErrorKind;

use crate::support::{
    Case, assert_bytes, assert_file_not_a_file, assert_file_read_error, assert_files,
    assert_too_large, dir, file_at, file_with, on_a_thread, pipe, remove_file,
};

#[test]
fn case_39_the_bytes_come_unchanged_when_they_are_at_most_the_bound() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    let empty = case.s("pero/empty.yml");
    // A byte order mark, a carriage return, a byte that is not UTF-8 and a NUL byte: ten
    // bytes, and none is decoded or checked.
    let bytes: [u8; 10] = [0xEF, 0xBB, 0xBF, 0x61, 0x0D, 0x0A, 0xFF, 0x00, 0x7A, 0x0A];
    file_with(&a, &bytes);
    file_with(&empty, b"");

    let scan = case.scan("case 39");
    let file = file_at("case 39", &scan, &a);
    for bound in [10, 11, usize::MAX] {
        assert_bytes(
            &format!("case 39, read({bound}) of a.yaml"),
            file.read(bound),
            &bytes,
        );
    }
    for bound in [9, 1, 0] {
        assert_too_large(
            &format!("case 39, read({bound}) of a.yaml"),
            file.read(bound),
            &a,
            bound,
        );
    }

    let file = file_at("case 39", &scan, &empty);
    for bound in [0, 5] {
        assert_bytes(
            &format!("case 39, read({bound}) of empty.yml"),
            file.read(bound),
            b"",
        );
    }
}

#[test]
fn case_40_one_byte_over_the_bound_is_too_large() {
    let case = Case::with_space();
    let big = case.s("pero/big.yaml");
    let bytes = vec![b'#'; 262_145];
    file_with(&big, &bytes);

    let scan = case.scan("case 40");
    let file = file_at("case 40", &scan, &big);
    assert_eq!(
        file.stamp().size(),
        262_145,
        "case 40: the size of the stamp"
    );
    assert_too_large("case 40, read(262144)", file.read(262_144), &big, 262_144);
    assert_bytes("case 40, read(262145)", file.read(262_145), &bytes);
}

#[test]
fn case_41_the_read_gives_what_is_at_the_path_now_and_not_what_the_scan_saw() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    let b = case.s("pero/b.yaml");
    let c = case.s("pero/c.yaml");
    for path in [&a, &b, &c] {
        file_with(path, b"old");
    }

    // Scanned once; the three values are kept.
    let scan = case.scan("case 41");
    assert_files("case 41", &scan, &[a.clone(), b.clone(), c.clone()]);
    let kept = scan.files().to_vec();
    drop(scan);

    file_with(&a, b"new and longer");
    remove_file(&b);
    remove_file(&c);
    dir(&c);

    // `a.yaml` changed: the read gives its new bytes, while the kept stamp is the old one.
    assert_bytes(
        "case 41, read(100) of a.yaml",
        kept[0].read(100),
        b"new and longer",
    );
    assert_too_large("case 41, read(3) of a.yaml", kept[0].read(3), &a, 3);
    assert_eq!(
        kept[0].stamp().size(),
        3,
        "case 41: the kept stamp still has the size 3"
    );

    // `b.yaml` is gone.
    assert_file_read_error(
        "case 41, read(100) of b.yaml",
        kept[1].read(100),
        &b,
        ErrorKind::NotFound,
    );

    // `c.yaml` became a folder.
    assert_file_not_a_file("case 41, read(100) of c.yaml", kept[2].read(100), &c);
}

#[test]
fn case_42_a_file_that_became_a_named_pipe_is_refused_without_being_opened() {
    let case = Case::with_space();
    let d = case.s("pero/d.yaml");
    file_with(&d, b"old");

    let scan = case.scan("case 42");
    let kept = file_at("case 42", &scan, &d).clone();
    drop(scan);

    remove_file(&d);
    pipe(&d);

    // Nothing opens the pipe: a read that did would wait for a writer that never comes.
    let result = on_a_thread(
        "case 42: the read of a workflow file that became a named pipe to return",
        move || kept.read(100),
    );
    assert_file_not_a_file("case 42", result, &d);
}
