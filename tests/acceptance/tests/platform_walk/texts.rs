//! Cases 10 and 11: the text of a link that is not UTF-8, and the empty text (specification,
//! W1, L7, P1, D13, G1, M8).
//!
//! Case 10 follows finding F20 of `design-review-2.md` in its branch “the file could not be
//! made”: when the test's own `std::fs::read` of the link fails with the kind `InvalidInput`,
//! the expected answer of both calls is `Changed` (G1, point 12), and with every other kind it
//! is an `Io` of that kind, as the row has it.

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use pero_platform::walk_path;

use crate::support::{
    Folder, did_not_check, did_not_run, expect_a_walk, expect_bytes, expect_changed, expect_io,
    read, shown,
};

#[test]
fn case_10_a_link_text_that_is_not_utf_8_is_followed_as_the_system_follows_it() {
    let c = Folder::in_c();
    let l = c.at("l");
    // The text of the link: the two bytes `t` and `0xFF`.
    let text = [b't', 0xFF];
    if let Err(error) = std::os::unix::fs::symlink(OsStr::from_bytes(&text), &l) {
        panic!(
            "case 10: cannot make the symbolic link {l:?} whose text is the bytes t and 0xFF: \
             {error}"
        );
    }
    // The file that the link names: `<c>/t` followed by `0xFF`.
    let mut named = c.root().as_bytes().to_vec();
    named.push(b'/');
    named.extend_from_slice(&text);
    let made = fs::write(Path::new(OsStr::from_bytes(&named)), b"raw");

    let answer = read(&l);
    let walked = walk_path(&l);
    // What the system gives for the path, asked once, when nothing moves.
    let own = fs::read(&l);

    match made {
        Ok(()) => {
            expect_bytes("case 10: read(<c>/l)", &answer, b"raw");
            let walked = expect_a_walk("case 10: walk_path(<c>/l)", walked);
            let bytes = walked.path().as_os_str().as_bytes();
            assert!(
                bytes == named,
                "case 10: walk_path(<c>/l): path() is {:?}, expected the bytes of <c>/t followed \
                 by 0xFF",
                walked.path()
            );
            assert!(
                std::str::from_utf8(bytes).is_err() && walked.path().to_str().is_none(),
                "case 10: walk_path(<c>/l): path() is {:?}, which is UTF-8",
                walked.path()
            );
        }
        // The volume makes no entry with such a name, as APFS.
        Err(_) => {
            did_not_check(10, "a walked path that is not UTF-8");
            let kind = match own {
                Err(error) => error.kind(),
                Ok(bytes) => panic!(
                    "case 10: the file that the link names could not be made, and the test's \
                     own std::fs::read(<c>/l) gives the bytes {:?}",
                    shown(&bytes)
                ),
            };
            if kind == ErrorKind::InvalidInput {
                // Finding F20 of design review 2: a volume that answers `InvalidInput` for a
                // name that it cannot hold gives no answer, and both calls answer `Changed`
                // (G1, point 12).
                expect_changed("case 10: read(<c>/l)", answer, &l);
                expect_changed("case 10: walk_path(<c>/l)", walked, &l);
            } else {
                expect_io("case 10: read(<c>/l)", answer, &l, kind);
                expect_io("case 10: walk_path(<c>/l)", walked, &l, kind);
            }
        }
    }
}

#[test]
fn case_11_a_link_with_an_empty_text_leads_nowhere() {
    let c = Folder::in_c();
    let e = c.at("e");
    if std::os::unix::fs::symlink("", &e).is_err() {
        did_not_run(11, "this system makes no symbolic link with an empty text");
        return;
    }

    // As the test's own read fails with that kind.
    match fs::read(&e) {
        Err(error) => assert_eq!(
            error.kind(),
            ErrorKind::NotFound,
            "case 11: the kind of the error of the test's own std::fs::read(<c>/e), {error:?}"
        ),
        Ok(bytes) => panic!(
            "case 11: the test's own std::fs::read(<c>/e) gives the bytes {:?} through a link \
             with an empty text",
            shown(&bytes)
        ),
    }

    let below = c.at("e/x");
    expect_io("case 11: read(<c>/e)", read(&e), &e, ErrorKind::NotFound);
    expect_io(
        "case 11: read(<c>/e/x)",
        read(&below),
        &below,
        ErrorKind::NotFound,
    );
    expect_io(
        "case 11: walk_path(<c>/e)",
        walk_path(&e),
        &e,
        ErrorKind::NotFound,
    );
}
