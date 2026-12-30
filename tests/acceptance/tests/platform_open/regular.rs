//! Cases 3 to 9: regular files (specification, O1, O5, V1 to V5, H1, H4, L1, C1, C2, E1).

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::support::{
    F, R, as_user_0, at, bytes, expect_io, expect_ok, expect_opened, file, folder, me, mode_of,
    open, set_mode, temp,
};

/// Case 3: a regular file is `Ok` with its mode, its owner and its size, for both values of
/// `LastLink`, and the opened file gives its bytes from the first one.
#[test]
fn case_03_a_regular_file_is_opened_with_its_mode_its_owner_its_size_and_its_bytes() {
    let t = temp();
    let f = at(&t, "f");
    file(&f, b"A=1\n", 0o600);

    for (name, last_link) in [("F", F), ("R", R)] {
        let what = format!("case 3: open(t/f, {name})");
        let opened = expect_ok(&what, open(&f, last_link), 0o600, me(), 4);
        assert_eq!(bytes(&what, opened), b"A=1\n", "{what}: the bytes");
    }
}

/// Case 4: `mode()` is the twelve permission bits. The last mode has a bit above `0o777`.
#[test]
fn case_04_the_mode_is_the_twelve_permission_bits_of_the_file() {
    for mode in [0o600, 0o400, 0o640, 0o644, 0o666, 0o700, 0o777, 0o4600] {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"x", mode);
        let what = format!("case 4: open(t/f, F) of a file with the mode {mode:04o}");
        expect_ok(&what, open(&f, F), mode, me(), 1);
    }
}

/// Case 5: files of 0, 1 and 65 537 bytes: `size()` and every byte.
#[test]
fn case_05_the_size_and_the_bytes_of_files_of_0_of_1_and_of_65537_bytes() {
    for length in [0_usize, 1, 65_537] {
        let t = temp();
        let f = at(&t, "f");
        let content: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
        file(&f, &content, 0o600);
        let what = format!("case 5: open(t/f, F) of a file of {length} bytes");
        let opened = expect_ok(&what, open(&f, F), 0o600, me(), length as u64);
        let read = bytes(&what, opened);
        assert_eq!(read.len(), length, "{what}: the number of bytes read");
        assert!(
            read == content,
            "{what}: the bytes read are not those written"
        );
    }
}

/// Case 6: `/bin/sh` is a regular file of the user 0, so for an ordinary user `owner()` is
/// the owner of the file and not the user of the process. Nothing is read from it.
#[test]
fn case_06_the_owner_is_the_owner_of_the_file_and_not_the_user_of_the_process() {
    let shell = Path::new("/bin/sh");
    let metadata = match fs::metadata(shell) {
        Ok(metadata) => metadata,
        Err(error) => panic!("case 6: cannot ask about /bin/sh, which the case needs: {error}"),
    };
    assert!(
        metadata.is_file(),
        "case 6: /bin/sh does not lead to a regular file, which the case needs"
    );
    assert_eq!(
        metadata.uid(),
        0,
        "case 6: /bin/sh does not belong to the user 0, which the case needs"
    );
    let mode = metadata.mode() & 0o7777;
    let size = metadata.len();

    as_user_0(
        6,
        "that owner() is the owner of the file and not the user of the process",
    );
    let opened = expect_ok(
        "case 6: open(\"/bin/sh\", F)",
        open(shell, F),
        mode,
        0,
        size,
    );
    // The result is dropped and nothing is read.
    drop(opened);
}

/// Case 7: after the call has returned, the path is given to another file (a) or removed
/// (b). The values and the bytes stay those of the file that was opened.
#[test]
fn case_07_the_values_and_the_bytes_stay_those_of_the_opened_file_when_the_path_changes() {
    // (a) Another file, with another mode, size and content, is renamed over the path.
    {
        let t = temp();
        let (f, g) = (at(&t, "f"), at(&t, "g"));
        file(&f, b"first file\n", 0o600);
        let what = "case 7 (a): open(t/f, F), then another file renamed over t/f";
        let opened = expect_opened(what, open(&f, F));

        file(&g, b"another, longer file\n", 0o644);
        if let Err(error) = fs::rename(&g, &f) {
            panic!("case 7 (a): cannot rename t/g to t/f: {error}");
        }
        assert_eq!(
            mode_of(&f),
            0o644,
            "case 7 (a): t/f must name the other file after the rename"
        );

        assert_eq!(opened.mode(), 0o600, "{what}: mode()");
        assert_eq!(opened.size(), 11, "{what}: size()");
        assert_eq!(bytes(what, opened), b"first file\n", "{what}: the bytes");
    }

    // (b) The path is removed.
    {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"first file\n", 0o600);
        let what = "case 7 (b): open(t/f, F), then t/f removed";
        let opened = expect_opened(what, open(&f, F));

        if let Err(error) = fs::remove_file(&f) {
            panic!("case 7 (b): cannot remove t/f: {error}");
        }

        assert_eq!(opened.mode(), 0o600, "{what}: mode()");
        assert_eq!(opened.size(), 11, "{what}: size()");
        assert_eq!(bytes(what, opened), b"first file\n", "{what}: the bytes");
    }
}

/// Case 8: the file grows (a), is cut (b) or gets another mode (c) after the call. `size()`
/// and `mode()` stay the values of the open, and a read gets what the file holds when it
/// reads.
#[test]
fn case_08_the_values_are_of_the_open_and_a_read_gets_what_the_file_holds_then() {
    // (a) The file grows.
    {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"0123456789", 0o600);
        let what = "case 8 (a): open(t/f, F), then abcde appended to t/f";
        let opened = expect_opened(what, open(&f, F));

        let appended = fs::OpenOptions::new()
            .append(true)
            .open(&f)
            .and_then(|mut file| file.write_all(b"abcde"));
        if let Err(error) = appended {
            panic!("case 8 (a): cannot append to t/f: {error}");
        }

        assert_eq!(opened.size(), 10, "{what}: size()");
        assert_eq!(bytes(what, opened), b"0123456789abcde", "{what}: the bytes");
    }

    // (b) The file is cut to no bytes.
    {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"0123456789", 0o600);
        let what = "case 8 (b): open(t/f, F), then t/f cut to no bytes";
        let opened = expect_opened(what, open(&f, F));

        let cut = fs::OpenOptions::new()
            .write(true)
            .open(&f)
            .and_then(|file| file.set_len(0));
        if let Err(error) = cut {
            panic!("case 8 (b): cannot cut t/f: {error}");
        }

        assert_eq!(opened.size(), 10, "{what}: size()");
        assert_eq!(bytes(what, opened), b"", "{what}: the bytes");
    }

    // (c) The file gets another mode.
    {
        let t = temp();
        let f = at(&t, "f");
        file(&f, b"0123456789", 0o600);
        let what = "case 8 (c): open(t/f, F), then the mode of t/f set to 0644";
        let opened = expect_opened(what, open(&f, F));

        set_mode(&f, 0o644);

        assert_eq!(opened.mode(), 0o600, "{what}: mode()");
    }
}

/// Case 9: the path is given to the system as it is. `t/a/../f` and `t/./f` are resolved by
/// the system; `t/missing/../f` is `NotFound` with its text unchanged, where a path made
/// shorter by its text would have found `t/f`.
#[test]
fn case_09_the_path_is_given_to_the_system_as_it_is() {
    let t = temp();
    folder(&at(&t, "a"));
    file(&at(&t, "f"), b"x", 0o600);

    for rest in ["a/../f", "./f"] {
        let path = at(&t, rest);
        let what = format!("case 9: open(t/{rest}, F)");
        expect_ok(&what, open(&path, F), 0o600, me(), 1);
    }

    let path = at(&t, "missing/../f");
    expect_io(
        "case 9: open(t/missing/../f, F)",
        open(&path, F),
        &path,
        io::ErrorKind::NotFound,
    );
}
