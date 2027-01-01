//! Cases 2 to 4 (specification, Q12): the rows of G11, G3 and G10, on entries that are made
//! once and that nobody changes.
//!
//! - Case 2, G11 (a): what is not a folder, asked for as a folder, is `Io` with the kind
//!   `NotADirectory`: by the system where it refuses the path, and by the function where the
//!   system names something for it (G8). The socket and the file keep their modes.
//! - Case 3, G11 (b) and (c) and G3: a folder asked for as a folder is `NotASocket` with
//!   `Folder`, also when the folder may be neither read nor entered; nothing behind the name
//!   is `Io` with the kind `NotFound`; and the mode is judged before the path.
//! - Case 4, G10: a socket whose name has dots and asks for no folder gets the mode as any
//!   other.
//!
//! Every call is made with the path as the case writes it, byte for byte, and a path in an
//! error is compared by its bytes (Q3). A failure names the call and the answer (Q5). No path
//! outside the temporary folder of the case is given to the function (Q2).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, set_socket_mode};

use crate::support::{
    Answer, BODY, MODE_OF_A_SOCKET, TAILS, at, expect_mode, expect_not_a_directory,
    expect_not_a_socket, expect_not_found, expect_ok, expect_the_mode_after, file, folder, joined,
    link, mode_of, set_mode, set_mode_and_read_it_back, sock, temp,
};

/// Case 2: six bases that are not folders, each with the five tails: 30 calls, and every one
/// is `Io(NotADirectory)` for the path that was given. After every call the socket has the
/// mode `0o755` and the file the mode `0o644`.
pub fn case_2() {
    let case = "platform_mode_slash: case 2";
    let t = temp(case);
    let t = t.path();
    let s = at(t, "s");
    let f = at(t, "f");
    sock(case, &s);
    file(case, &f, BODY);
    set_mode_and_read_it_back(case, &f, 0o644);
    link(case, &at(t, "ls"), &s);
    link(case, &at(t, "lsr"), Path::new("s"));
    link(case, &at(t, "ll"), &at(t, "ls"));
    link(case, &at(t, "lf"), &f);

    for name in ["s", "ls", "lsr", "ll", "f", "lf"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            let answer = set_socket_mode(&path, 0o600);
            let what = format!("{case}: call(t/{name}{tail}, 0o600)");
            // The modes first, before the answer is judged.
            expect_the_mode_after(&what, "the socket t/s", &s, MODE_OF_A_SOCKET, &answer);
            expect_the_mode_after(&what, "the file t/f", &f, 0o644, &answer);
            expect_not_a_directory(&what, &answer, &path);
        }
    }
}

/// Gives an entry this mode when it is dropped, also when the test fails in between, so that
/// the temporary folder can always be removed (Q2).
struct ModeBack<'a>(&'a Path, u32);

impl Drop for ModeBack<'_> {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(self.1));
    }
}

/// Case 3: (a) a folder and a link to it with the five tails are `Folder`; (b) so is a folder
/// without any right, followed by `/` and `//`; (c) a link that leads nowhere and a missing
/// name with the five tails are `Io(NotFound)`; (d) a mode beyond the nine bits is `Mode`
/// before the path is judged.
pub fn case_3() {
    let case = "platform_mode_slash: case 3";
    let t = temp(case);
    let t = t.path();
    let d = at(t, "d");
    folder(case, &d);
    set_mode_and_read_it_back(case, &d, 0o755);
    link(case, &at(t, "ld"), &d);
    link(case, &at(t, "ln"), Path::new("nowhere"));
    let closed = at(t, "closed");
    folder(case, &closed);
    let tm = mode_of(case, t);
    // `t/d/..` names `t` itself. Should a call change its mode, the guard gives it back, so
    // that the temporary folder can be removed after the failure.
    let _mode_of_t_back = ModeBack(t, tm);

    // (a) 10 calls.
    for name in ["d", "ld"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            let answer = set_socket_mode(&path, 0o600);
            let what = format!("{case} (a): call(t/{name}{tail}, 0o600)");
            expect_the_mode_after(&what, "the temporary folder t", t, tm, &answer);
            expect_the_mode_after(&what, "the folder t/d", &d, 0o755, &answer);
            expect_not_a_socket(&what, &answer, &path, EntryKind::Folder);
        }
    }

    // (b) 2 calls. The answers and the mode are kept, the rights are given back, and only then
    // is anything judged (Q2).
    let what = format!("{case} (b)");
    let mut kept: Vec<(String, PathBuf, Answer)> = Vec::new();
    let mode_while_closed;
    {
        let _rights_back = ModeBack(&closed, 0o755);
        set_mode_and_read_it_back(&what, &closed, 0o000);
        for rest in ["closed/", "closed//"] {
            let path = at(t, rest);
            let answer = set_socket_mode(&path, 0o600);
            let what = format!("{what}: call(t/{rest}, 0o600) of a folder without rights");
            kept.push((what, path, answer));
        }
        mode_while_closed = mode_of(&what, &closed);
        set_mode(&what, &closed, 0o755);
    }
    assert!(
        mode_while_closed == 0o000,
        "{what}: the folder t/closed has the mode {mode_while_closed:04o} after the two calls, \
         and it had the mode 0000 before them; the answers were {:?}",
        kept.iter().map(|(_, _, answer)| answer).collect::<Vec<_>>()
    );
    for (what, path, answer) in &kept {
        expect_not_a_socket(what, answer, path, EntryKind::Folder);
    }

    // (c) 10 calls.
    for name in ["ln", "nothing"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            let answer = set_socket_mode(&path, 0o600);
            let what = format!("{case} (c): call(t/{name}{tail}, 0o600)");
            expect_not_found(&what, &answer, &path);
        }
    }

    // (d) 3 calls: the mode is judged before the path, for a folder, for nothing and behind a
    // link alike.
    for rest in ["d/", "nothing/", "ld/."] {
        let path = at(t, rest);
        let answer = set_socket_mode(&path, 0o1000);
        let what = format!("{case} (d): call(t/{rest}, 0o1000)");
        expect_mode(&what, &answer, &path, 0o1000);
    }
}

/// Case 4: five sockets whose names begin or end with dots and ask for no folder: 5 calls,
/// every one is `Ok(())`, and the socket has the mode `0o600` afterwards.
pub fn case_4() {
    let case = "platform_mode_slash: case 4";
    let t = temp(case);
    let t = t.path();
    let names = ["...", "a.", ".b", "..c", "d.."];
    for name in names {
        sock(case, &at(t, name));
    }

    for name in names {
        let path = at(t, name);
        let answer = set_socket_mode(&path, 0o600);
        let what = format!("{case}: call(t/{name}, 0o600)");
        expect_ok(&what, &answer);
        let after = mode_of(&what, &path);
        assert!(
            after == 0o600,
            "{what}: the socket has the mode {after:04o} after {answer:?}, and the call gave it \
             the mode 0600"
        );
    }
}
