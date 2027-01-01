//! Cases 2 to 5 (specification, Q12): the rows of F10 and of F8, on entries that are made once
//! and that nobody changes.
//!
//! - Case 2, F10 (a): what is not a folder, asked for as a folder, is `Io` with the kind
//!   `NotADirectory` in both modes: by the system where it refuses the path, and by the
//!   function where the system opens something for it (F5).
//! - Case 3, F10 (b) and (c): a folder asked for as a folder is `NotRegular` with `Folder`,
//!   also when the path is only dots or `/`, and when the folder may be neither read nor
//!   entered.
//! - Case 4, F10 (d): nothing behind the name stays `Io` with the kind `NotFound`.
//! - Case 5, F8: a name with dots that does not ask for a folder is opened as any other.
//!
//! Every call is made with the path as the case writes it, byte for byte, and a path in an
//! error is compared by its bytes (Q3). A failure names the call and the answer (Q5).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pero_platform::open_regular;

use crate::support::{
    Answer, BOTH_MODES, TAILS, at, expect_a_file_of_four_bytes, expect_folder,
    expect_not_a_directory, expect_not_found, file, folder, joined, link, mode_of,
    set_mode_and_read_it_back, temp,
};

/// Case 2: six bases that are not folders, each with the five tails, in both modes: 60 calls,
/// and every one is `Io(NotADirectory)` for the path that was given.
pub fn case_2() {
    let case = "platform_open_slash: case 2";
    let t = temp(case);
    let t = t.path();
    file(case, &at(t, "f"));
    link(case, &at(t, "l"), &at(t, "f"));
    link(case, &at(t, "lr"), Path::new("f"));
    link(case, &at(t, "ll"), &at(t, "l"));
    link(case, &at(t, "n"), Path::new("/dev/null"));

    let bases: [(&str, PathBuf); 6] = [
        ("t/f", at(t, "f")),
        ("t/l", at(t, "l")),
        ("t/lr", at(t, "lr")),
        ("t/ll", at(t, "ll")),
        ("t/n", at(t, "n")),
        ("/dev/null", PathBuf::from("/dev/null")),
    ];
    for (name, base) in &bases {
        for tail in TAILS {
            let path = joined(base, tail);
            for (letter, last_link) in BOTH_MODES {
                let what = format!("{case}: open({name}{tail}, {letter})");
                expect_not_a_directory(&what, open_regular(&path, last_link), &path);
            }
        }
    }
}

/// Gives a folder the mode `0o755` when it is dropped, also when the test fails in between,
/// so that the temporary folder can always be removed (Q2).
struct RightsBack<'a>(&'a Path);

impl Drop for RightsBack<'_> {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o755));
    }
}

/// Case 3: (a) a folder and a link to it with the five tails, (b) the whole paths of dots and
/// slashes, (c) a folder without any right, followed by `/` and `//`. Every call, in both
/// modes, is `Folder` for the path that was given.
pub fn case_3() {
    let case = "platform_open_slash: case 3";
    let t = temp(case);
    let t = t.path();
    folder(case, &at(t, "d"));
    link(case, &at(t, "ld"), &at(t, "d"));
    let shut = at(t, "shut");
    folder(case, &shut);

    // (a) 20 calls.
    for name in ["d", "ld"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            for (letter, last_link) in BOTH_MODES {
                let what = format!("{case} (a): open(t/{name}{tail}, {letter})");
                expect_folder(&what, open_regular(&path, last_link), &path);
            }
        }
    }

    // (b) 16 calls. The paths are given as they are written: they are not below `t`.
    for whole in [".", "..", "./", "../", "/", "//", "/.", "/.."] {
        let path = PathBuf::from(whole);
        for (letter, last_link) in BOTH_MODES {
            let what = format!("{case} (b): open({whole}, {letter})");
            expect_folder(&what, open_regular(&path, last_link), &path);
        }
    }

    // (c) 4 calls. The answers are kept, the rights are given back, and only then is an answer
    // judged (Q2).
    let mut kept: Vec<(String, PathBuf, Answer)> = Vec::new();
    {
        let _rights_back = RightsBack(&shut);
        set_mode_and_read_it_back(&format!("{case} (c)"), &shut, 0o000);
        for rest in ["shut/", "shut//"] {
            let path = at(t, rest);
            for (letter, last_link) in BOTH_MODES {
                let what =
                    format!("{case} (c): open(t/{rest}, {letter}) of a folder without rights");
                let answer = open_regular(&path, last_link);
                kept.push((what, path.clone(), answer));
            }
        }
    }
    let back = mode_of(&format!("{case} (c)"), &shut);
    assert!(
        back == 0o755,
        "{case} (c): the mode of {shut:?} was set back to 0755 and reads back as {back:04o}; no \
         answer was judged"
    );
    for (what, path, answer) in kept {
        expect_folder(&what, answer, &path);
    }
}

/// Case 4: a link that leads nowhere and a name that is missing, each with the five tails, in
/// both modes: 20 calls, and every one is `Io` with the kind `NotFound`.
pub fn case_4() {
    let case = "platform_open_slash: case 4";
    let t = temp(case);
    let t = t.path();
    link(case, &at(t, "gone"), Path::new("nowhere"));

    for name in ["gone", "nothing"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            for (letter, last_link) in BOTH_MODES {
                let what = format!("{case}: open(t/{name}{tail}, {letter})");
                expect_not_found(&what, open_regular(&path, last_link), &path);
            }
        }
    }
}

/// Case 5: five regular files whose names begin or end with dots and ask for no folder, in
/// both modes: 10 calls, and every one is `Ok` with the size 4.
pub fn case_5() {
    let case = "platform_open_slash: case 5";
    let t = temp(case);
    let t = t.path();
    let names = ["...", "a.", ".b", "..c", "d.."];
    for name in names {
        file(case, &at(t, name));
    }

    for name in names {
        let path = at(t, name);
        for (letter, last_link) in BOTH_MODES {
            let what = format!("{case}: open(t/{name}, {letter})");
            expect_a_file_of_four_bytes(&what, open_regular(&path, last_link));
        }
    }
}
