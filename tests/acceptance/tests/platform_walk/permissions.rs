//! Cases 7 to 9, 13 and 14: links that a walk follows or refuses by who owns them, by their
//! mode and by their mount, and a folder that may not be searched (specification, W3, W4, L2,
//! L6, L8, A4, A5, H4, H5, G1, T3, T7).
//!
//! Two variables of the environment are read here, each by one case alone:
//! `PERO_TEST_FOREIGN_LINKS` by case 13 and `PERO_TEST_NOSYMFOLLOW` by case 14. A variable
//! that is set to the empty text counts as not set. Neither case looks for a folder by itself.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};

use pero_platform::{Platform, walk_path};

use crate::support::mounts;
use crate::support::{
    Folder, Names, as_user_0, did_not_run, dir, expect_a_walk, expect_bytes, expect_foreign,
    expect_io, expect_no_follow, expect_unreadable, expect_walked, file, link, me,
    mode_until_dropped, no_link_on, read, same_bytes, set_mode, shown,
};

/// The variable of case 13.
const FOREIGN_LINKS: &str = "PERO_TEST_FOREIGN_LINKS";

/// The variable of case 14.
const NOSYMFOLLOW: &str = "PERO_TEST_NOSYMFOLLOW";

#[test]
fn case_07_a_folder_that_may_not_be_searched_is_named_and_not_entered() {
    let t = Folder::bare();
    file(&t.at("locked/f"), b"x");
    link(&t.at("to"), "locked");
    let locked = t.at("locked");
    let with_a_slash = t.at("locked/");
    let (in_locked, through_the_link, to) = (t.at("locked/f"), t.at("to/f"), t.at("to"));

    let guard = mode_until_dropped(&locked, 0o000);
    // Whether a mode stops this user, asked of the folder itself.
    let stopped = fs::read_dir(&locked).is_err();
    if !stopped {
        as_user_0(7, "a folder that may not be searched");
    }
    let reads = [read(&in_locked), read(&through_the_link)];
    let walks = [walk_path(&locked), walk_path(&to)];
    let marked = walk_path(&with_a_slash);
    // The results are kept, the mode is given back, and only then are they checked.
    drop(guard);

    let [of_locked, of_the_link] = reads;
    let [walked, walked_through] = walks;
    if stopped {
        expect_io(
            "case 7: read(<t>/locked/f)",
            of_locked,
            &in_locked,
            ErrorKind::PermissionDenied,
        );
        expect_io(
            "case 7: read(<t>/to/f)",
            of_the_link,
            &through_the_link,
            ErrorKind::PermissionDenied,
        );
        // The folder is there, behind the link too: it is named, with the mode that it had.
        let walked = expect_a_walk("case 7: walk_path(<t>/locked)", walked);
        let walked_through = expect_a_walk("case 7: walk_path(<t>/to)", walked_through);
        for (name, walked) in [("locked", &walked), ("to", &walked_through)] {
            assert!(
                walked.is_folder(),
                "case 7: walk_path(<t>/{name}): is_folder() of {walked:?}"
            );
            assert_eq!(
                walked.mode(),
                0,
                "case 7: walk_path(<t>/{name}): mode() of {walked:?}"
            );
        }
        assert!(
            same_bytes(walked_through.path(), &t.c_at("locked"))
                && same_bytes(walked.path(), &t.c_at("locked")),
            "case 7: walk_path(<t>/locked) and walk_path(<t>/to) give the same path(), \
             <c>/locked; they gave {:?} and {:?}",
            walked.path(),
            walked_through.path()
        );
        // The `/` asks for what is in the folder.
        expect_io(
            "case 7: walk_path(<t>/locked/)",
            marked,
            &with_a_slash,
            ErrorKind::PermissionDenied,
        );
    } else {
        expect_bytes(
            "case 7, a user who is not stopped: read(<t>/locked/f)",
            &of_locked,
            b"x",
        );
        expect_bytes(
            "case 7, a user who is not stopped: read(<t>/to/f)",
            &of_the_link,
            b"x",
        );
        for (name, answer) in [
            ("locked", walked),
            ("to", walked_through),
            ("locked/", marked),
        ] {
            let what = format!("case 7, a user who is not stopped: walk_path(<t>/{name})");
            let walked = expect_a_walk(&what, answer);
            assert!(walked.is_folder(), "{what}: is_folder() of {walked:?}");
        }
    }
}

#[test]
fn case_08_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed() {
    let c = Folder::in_c();
    // A folder that every user may write, with the sticky bit, which belongs to the user of
    // the tests. The mode is read back.
    let public = c.at("pub");
    dir(&public);
    set_mode(&public, 0o1777);
    file(&c.at("real/f"), b"own");
    link(&c.at("pub/l"), &c.at("real/f"));
    link(&c.at("pub/d"), &c.at("real"));

    // A link of the user of the process is followed, at the last part and above.
    expect_bytes("case 8: read(<c>/pub/l)", &read(&c.at("pub/l")), b"own");
    expect_bytes("case 8: read(<c>/pub/d/f)", &read(&c.at("pub/d/f")), b"own");
    expect_walked(
        "case 8: walk_path(<c>/pub/d/)",
        walk_path(&c.at("pub/d/")),
        &c.at("real"),
        Names::Folder,
        1,
    );
}

/// Takes the mode of a symbolic link away with the command `chmod -h 000`, which `std` cannot
/// do. Only macOS keeps a mode for a link. The command must succeed.
fn take_the_mode_of_the_link_away(path: &str) {
    let status = match Command::new("chmod")
        .args(["-h", "000", path])
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("case 9 cannot run: cannot run chmod -h 000 {path:?}: {error}"),
    };
    assert!(
        status.success(),
        "case 9 cannot run: chmod -h 000 {path:?} ended with {status}"
    );
}

#[test]
fn case_09_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it() {
    // Only macOS has a link that may not be read: on Linux a link has no mode of its own.
    if Platform::current() == Platform::Linux {
        did_not_run(9, "this system has no symbolic link that may not be read");
        return;
    }

    let c = Folder::in_c();
    file(&c.at("real/f"), b"x");
    let cur = c.at("cur");
    link(&cur, "real");
    take_the_mode_of_the_link_away(&cur);

    // What to expect is decided by what the test's own `read_link` says.
    let readable = fs::read_link(&cur).is_ok();
    if readable {
        assert!(
            me() == 0,
            "case 9 could not run: the user id {} can read the symbolic link {cur:?} after \
             chmod -h 000",
            me()
        );
        as_user_0(9, "a symbolic link that may not be read");
        return;
    }

    let through = c.at("cur/f");
    let error = expect_unreadable("case 9: read(<c>/cur/f)", read(&through), &through, &cur);
    assert_eq!(
        error.to_string(),
        format!(
            "the symbolic link {cur} on the path {through} may not be read by the user of the \
             process"
        ),
        "case 9: the message of read(<c>/cur/f)"
    );
    expect_unreadable("case 9: walk_path(<c>/cur)", walk_path(&cur), &cur, &cur);
    expect_unreadable("case 9: read(<c>/cur)", read(&cur), &cur, &cur);

    // The system itself follows the link.
    match fs::read(&through) {
        Ok(bytes) => assert_eq!(
            shown(&bytes),
            "x",
            "case 9: the test's own std::fs::read(<c>/cur/f)"
        ),
        Err(error) => panic!(
            "case 9: the test's own std::fs::read(<c>/cur/f) failed, and the system follows a \
             link that may not be read: {error}"
        ),
    }
}

/// The folder that a variable of the environment names: `None` when the variable is not set,
/// or is set to the empty text.
fn named_by(variable: &str) -> Option<String> {
    let value = std::env::var_os(variable)?;
    if value.is_empty() {
        return None;
    }
    match value.into_string() {
        Ok(value) => Some(value),
        Err(value) => panic!("the variable {variable} is set to {value:?}, which is not UTF-8"),
    }
}

/// Fails the case unless `s` is an absolute path, and neither it nor a path above it is a
/// symbolic link by `std::fs::symlink_metadata`.
///
/// The path must be written as a walked path is written, without an empty part, without a part
/// `.` or `..` and without a `/` at its end: the case builds the walked path of a link from it
/// and compares that with the field `link` of an error, byte for byte.
fn expect_an_absolute_path_without_a_link(case: u32, variable: &str, s: &str) {
    assert!(
        s.starts_with('/'),
        "case {case}: {variable} is set to {s:?}, which is no absolute path"
    );
    assert!(
        s == "/"
            || s[1..]
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != ".."),
        "case {case}: {variable} is set to {s:?}, which is not written as a walked path is: it \
         has an empty part, a part . or .., or a / at its end"
    );
    assert!(
        no_link_on(Path::new(s)),
        "case {case}: {variable} is set to {s:?}: the path or a path above it is a symbolic \
         link by std::fs::symlink_metadata, or cannot be asked"
    );
}

/// What `std::fs::symlink_metadata` says of an entry of the layout of a case.
fn about(case: u32, variable: &str, path: &str) -> fs::Metadata {
    match fs::symlink_metadata(path) {
        Ok(about) => about,
        Err(error) => panic!(
            "case {case}: the layout that {variable} promises: cannot ask about {path:?}: {error}"
        ),
    }
}

/// The layout of case 13, checked: a regular file with the bytes `foreign`.
fn expect_the_foreign_file(path: &str) {
    assert!(
        about(13, FOREIGN_LINKS, path).file_type().is_file(),
        "case 13: the layout that {FOREIGN_LINKS} promises: {path:?} is no regular file"
    );
    match fs::read(path) {
        Ok(bytes) => assert_eq!(
            shown(&bytes),
            "foreign",
            "case 13: the layout that {FOREIGN_LINKS} promises: the bytes of {path:?}"
        ),
        Err(error) => panic!(
            "case 13: the layout that {FOREIGN_LINKS} promises: cannot read {path:?}: {error}"
        ),
    }
}

/// The layout of case 13, checked: a symbolic link with this text. Its owner is returned.
fn expect_the_foreign_link(path: &str, text: &str) -> u32 {
    let about = about(13, FOREIGN_LINKS, path);
    assert!(
        about.file_type().is_symlink(),
        "case 13: the layout that {FOREIGN_LINKS} promises: {path:?} is no symbolic link"
    );
    match fs::read_link(path) {
        Ok(found) => assert!(
            same_bytes(&found, text),
            "case 13: the layout that {FOREIGN_LINKS} promises: the text of {path:?} is \
             {found:?}, expected {text:?}"
        ),
        Err(error) => panic!(
            "case 13: the layout that {FOREIGN_LINKS} promises: cannot read the link {path:?}: \
             {error}"
        ),
    }
    about.uid()
}

#[test]
fn case_13_a_link_of_another_user_in_a_sticky_folder_is_refused_at_the_last_part() {
    let Some(s) = named_by(FOREIGN_LINKS) else {
        did_not_run(
            13,
            "PERO_TEST_FOREIGN_LINKS names no folder with links of another user",
        );
        return;
    };

    // The layout is checked first, and a layout that is not the one of the case fails it.
    expect_an_absolute_path_without_a_link(13, FOREIGN_LINKS, &s);
    let folder = about(13, FOREIGN_LINKS, &s);
    assert!(
        folder.file_type().is_dir(),
        "case 13: the layout that {FOREIGN_LINKS} promises: {s:?} is no folder"
    );
    let mode = folder.permissions().mode();
    assert!(
        mode & 0o1000 != 0 && mode & 0o002 != 0,
        "case 13: the layout that {FOREIGN_LINKS} promises: the mode of {s:?} is {:04o}, \
         without the sticky bit 1000 or without the write bit for others 002",
        mode & 0o7777
    );
    let at = |rest: &str| format!("{s}/{rest}");
    expect_the_foreign_file(&at("file"));
    assert!(
        about(13, FOREIGN_LINKS, &at("dir")).file_type().is_dir(),
        "case 13: the layout that {FOREIGN_LINKS} promises: {:?} is no folder",
        at("dir")
    );
    expect_the_foreign_file(&at("dir/file"));
    let (to_file, to_dir) = (at("to-file"), at("to-dir"));
    let o = expect_the_foreign_link(&to_file, "file");
    let of_the_second = expect_the_foreign_link(&to_dir, "dir");
    let me = me();
    assert_eq!(
        o, of_the_second,
        "case 13: the layout that {FOREIGN_LINKS} promises: the two links have one owner"
    );
    assert!(
        o != me && o != folder.uid(),
        "case 13: the layout that {FOREIGN_LINKS} promises: the owner {o} of the two links is \
         neither the user of the tests, {me}, nor the owner of the folder, {}",
        folder.uid()
    );
    assert!(
        me != 0,
        "case 13: the layout that {FOREIGN_LINKS} promises: the tests do not run as the user \
         id 0"
    );

    let error = expect_foreign(
        "case 13: read(S/to-file)",
        read(&to_file),
        &to_file,
        &to_file,
        o,
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the symbolic link {to_file} on the path {to_file} is not followed: it belongs to \
             the user with the id {o}, and every user may write the folder that holds it"
        ),
        "case 13: the message of read(S/to-file)"
    );
    expect_foreign(
        "case 13: walk_path(S/to-dir)",
        walk_path(&to_dir),
        &to_dir,
        &to_dir,
        o,
    );
    // A `/` behind the link leaves it at the last part.
    let with_a_slash = at("to-dir/");
    expect_foreign(
        "case 13: walk_path(S/to-dir/)",
        walk_path(&with_a_slash),
        &with_a_slash,
        &to_dir,
        o,
    );
    // A link that stands for a folder above the file is followed whoever owns it.
    expect_bytes(
        "case 13: read(S/to-dir/file)",
        &read(&at("to-dir/file")),
        b"foreign",
    );
}

#[test]
fn case_14_a_link_on_a_mount_with_nosymfollow_is_refused_with_an_error_that_names_it() {
    // The case looks for no mount by itself, on either system.
    let Some(s) = named_by(NOSYMFOLLOW) else {
        did_not_run(
            14,
            "PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow",
        );
        return;
    };

    // From here on the case must run: it checks what the variable promises, fails when one of
    // these does not hold, and never writes that it did not run (T7).
    assert!(
        Platform::current() == Platform::Linux,
        "case 14: {NOSYMFOLLOW} is set to {s:?}, and the system is not Linux: only Linux has a \
         mount with the option nosymfollow"
    );
    expect_an_absolute_path_without_a_link(14, NOSYMFOLLOW, &s);
    assert!(
        about(14, NOSYMFOLLOW, &s).file_type().is_dir(),
        "case 14: {NOSYMFOLLOW} is set to {s:?}, which is no folder"
    );
    let mounts = match mounts::read() {
        Ok(mounts) => mounts,
        Err(error) => panic!("case 14: cannot read {}: {error}", mounts::MOUNTS),
    };
    let Some(mount) = mounts::mount_of(&mounts, &s) else {
        panic!(
            "case 14: {NOSYMFOLLOW} is set to {s:?}, and no line of {} has a mount point that \
             the folder lies below",
            mounts::MOUNTS
        );
    };
    assert!(
        mount.has_option("nosymfollow"),
        "case 14: {NOSYMFOLLOW} is set to {s:?}, and its mount has not the option nosymfollow: \
         {mount:?}"
    );
    let folder = match tempfile::tempdir_in(&s) {
        Ok(folder) => folder,
        Err(error) => panic!(
            "case 14: {NOSYMFOLLOW} is set to {s:?}, and no temporary folder can be made in it: \
             {error}"
        ),
    };
    let Some(n) = folder.path().to_str() else {
        panic!(
            "case 14: the temporary folder {:?} is not valid UTF-8",
            folder.path()
        );
    };
    let at = |rest: &str| format!("{n}/{rest}");

    file(&at("real/f"), b"x");
    let (cur, l, through) = (at("cur"), at("l"), at("cur/f"));
    link(&cur, "real");
    link(&l, "real/f");

    // The system refuses the link.
    if let Ok(bytes) = fs::read(&through) {
        panic!(
            "case 14: the test's own std::fs::read(<n>/cur/f) must fail on a mount with \
             nosymfollow, and it gave the bytes {:?}",
            shown(&bytes)
        );
    }

    let error = expect_no_follow("case 14: read(<n>/cur/f)", read(&through), &through, &cur);
    assert_eq!(
        error.to_string(),
        format!(
            "the symbolic link {cur} on the path {through} is not followed: it lies on a mount \
             with the option nosymfollow"
        ),
        "case 14: the message of read(<n>/cur/f)"
    );
    expect_no_follow("case 14: read(<n>/l)", read(&l), &l, &l);
    expect_no_follow("case 14: walk_path(<n>/cur)", walk_path(&cur), &cur, &cur);
    // A path without a link is read on such a mount.
    expect_bytes("case 14: read(<n>/real/f)", &read(&at("real/f")), b"x");
}
