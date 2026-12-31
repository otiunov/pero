//! Cases 5 to 8: links that a walk follows or refuses by who owns them and by their mode, and
//! folders that are closed (specification, P4, P8, N1, N2, L1, G1, section 4.3; 136 X4, X13
//! and X14).
//!
//! What no test can stage as an ordinary user is the refusal of 136 X13 for a real link of
//! another user: case 5 holds the other half of the rule, a link of the user of the tests in
//! a sticky folder of that user, which is followed.

use std::fs;
use std::io::ErrorKind;
use std::process::{Command, Stdio};

use pero_config::scan_space;
use pero_platform::Platform;

use crate::support::answers::{
    Cause, Shape, expect_found, expect_scan, expect_sread, expect_wcannot_enter, expect_wread, look,
};
use crate::support::{
    Folder, as_user_0, chain_of, dir, file, link, me, mode_until_dropped, set_mode, unreadable,
};

#[test]
fn case_05_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed() {
    let c = Folder::in_c();
    // A folder that every user may write, with the sticky bit, which belongs to the user of
    // the tests. The mode is read back.
    let public = c.at("pub");
    dir(&public);
    set_mode(&public, 0o1777);
    file(&c.at("real/space/app/pero/a.yaml"), b"one");
    dir(&c.at("real/work"));
    link(&c.at("pub/space"), &c.at("real/space"));
    link(&c.at("pub/app"), &c.at("real/space/app"));
    link(&c.at("pub/work"), &c.at("real/work"));

    // The space folder is a link at the last part of its question.
    let space = c.at("pub/space");
    expect_scan(
        "case 5, the scan of a space folder that is a link in the sticky folder",
        &scan_space(&space),
        &Shape::of_sources(&space, &["app"], &[("app/pero/a.yaml", 3)]),
    );
    // A source is an entry of a listing, which is at the last part of its question too. The
    // entries `space` and `work` lead to folders without an entry `pero` and are passed over.
    expect_scan(
        "case 5, the scan of the sticky folder, whose entries are links",
        &scan_space(&public),
        &Shape::of_sources(&public, &["app"], &[("app/pero/a.yaml", 3)]),
    );
    expect_found(
        "case 5, the lookup of a candidate that is a link in the sticky folder",
        &look("work", std::slice::from_ref(&public)),
        &c.at("pub/work"),
    );
}

/// Takes the mode of a symbolic link away with the command `chmod -h 000`, which `std` cannot
/// do. Only macOS keeps a mode for a link.
fn take_the_mode_of_the_link_away(path: &str) {
    let status = match Command::new("chmod")
        .args(["-h", "000", path])
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("case 6 cannot run: cannot run chmod -h 000 {path:?}: {error}"),
    };
    assert!(
        status.success(),
        "case 6 cannot run: chmod -h 000 {path:?} ended with {status}"
    );
}

#[test]
fn case_06_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it() {
    let c = Folder::in_c();
    file(&c.at("real/space/app/pero/a.yaml"), b"one");
    dir(&c.at("real/apps/app"));
    let cur = c.at("cur");
    link(&cur, "real");
    file(&c.at("plain/app/pero/a.yaml"), b"one");
    let lnk = c.at("plain/lnk");
    link(&lnk, "app");
    let l_yaml = c.at("plain/app/pero/l.yaml");
    link(&l_yaml, "a.yaml");

    // Only macOS has a link that may not be read. On Linux no command is run: a link has no
    // mode of its own there.
    let on_macos = Platform::current() == Platform::Macos;
    if on_macos {
        for path in [&cur, &lnk, &l_yaml] {
            take_the_mode_of_the_link_away(path);
        }
    }

    // What to expect is decided by what the test's own `read_link` says, and not by the name
    // of the system.
    let readable = fs::read_link(&cur).is_ok();
    if on_macos && readable {
        assert!(
            me() == 0,
            "case 6 could not run: on macOS the user id {} can read the symbolic link {cur:?} \
             after chmod -h 000",
            me()
        );
        as_user_0(6, "a symbolic link that may not be read");
    }

    let space = c.at("cur/space");
    let plain = c.at("plain");
    let behind_the_link = c.at("cur/apps/app");
    let of_the_space = scan_space(&space);
    let of_plain = scan_space(&plain);
    let looked = look("app", &[c.at("cur/apps"), c.at("real/apps")]);

    if readable {
        expect_scan(
            "case 6, the scan below a link that may be read",
            &of_the_space,
            &Shape::of_sources(&space, &["app"], &[("app/pero/a.yaml", 3)]),
        );
        expect_scan(
            "case 6, the scan of a folder with a source and a workflow file that are links",
            &of_plain,
            &Shape::of_sources(
                &plain,
                &["app", "lnk"],
                &[
                    ("app/pero/a.yaml", 3),
                    ("app/pero/l.yaml", 3),
                    ("lnk/pero/a.yaml", 3),
                    ("lnk/pero/l.yaml", 3),
                ],
            ),
        );
        expect_found(
            "case 6, the lookup below a link that may be read",
            &looked,
            &behind_the_link,
        );
    } else {
        // The error names the link, where the field names the path as given.
        expect_sread(
            "case 6, the scan below a link that may not be read",
            &of_the_space,
            &space,
            &Cause::denied(&unreadable(&cur)),
        );
        assert_eq!(
            chain_of(
                "case 6, the scan below a link that may not be read",
                &of_the_space
            ),
            format!(
                "cannot read {space}: the symbolic link {cur} may not be read by the user of \
                 the daemon"
            ),
            "case 6: the chain of the error of the scan"
        );
        // A source and a workflow file that may not be read are faults of their entries.
        expect_scan(
            "case 6, the scan of a folder with a source and a workflow file that are links \
             which may not be read",
            &of_plain,
            &Shape::of_sources(&plain, &["app"], &[("app/pero/a.yaml", 3)]).with_faults(vec![
                (l_yaml.clone(), Cause::denied(&unreadable(&l_yaml))),
                (lnk.clone(), Cause::denied(&unreadable(&lnk))),
            ]),
        );
        // And not the folder of the second root.
        expect_wread(
            "case 6, the lookup below a link that may not be read",
            &looked,
            "app",
            &behind_the_link,
            &Cause::denied(&unreadable(&cur)),
        );
    }
}

#[test]
fn case_07_a_space_folder_that_may_not_be_searched_is_a_read_error_of_the_question_that_met_it() {
    let t = Folder::bare();
    file(&t.at("space/pero/a.yaml"), b"one");
    let space = t.at("space");
    let with_a_slash = format!("{space}/");

    let guard = mode_until_dropped(&space, 0o000);
    // Whether a mode stops this user, asked of the folder itself.
    let stopped = fs::read_dir(&space).is_err();
    if !stopped {
        as_user_0(7, "a space folder that may not be searched");
    }
    let plain = scan_space(&space);
    let marked = scan_space(&with_a_slash);
    // The results are kept, the mode is given back, and only then are they checked.
    drop(guard);

    if stopped {
        // As on main: the question about the entry `pero` fails.
        expect_sread(
            "case 7, the scan of the closed folder",
            &plain,
            &t.at("space/pero"),
            &Cause::Kind(ErrorKind::PermissionDenied),
        );
        // The `/` asks for what is in the folder, and the folder may not be searched: the
        // error has the folder as given, with the `/`.
        expect_sread(
            "case 7, the scan of the closed folder, given with a / at its end",
            &marked,
            &with_a_slash,
            &Cause::Kind(ErrorKind::PermissionDenied),
        );
    } else {
        let all = Shape::of_one_source(&space, &[("a.yaml", 3)]);
        expect_scan(
            "case 7, the scan of the folder by a user who is not stopped",
            &plain,
            &all,
        );
        expect_scan(
            "case 7, the scan of the folder given with a / at its end, by a user who is not \
             stopped",
            &marked,
            &all,
        );
    }
}

#[test]
fn case_08_a_working_directory_that_may_not_be_entered_is_found_and_refused() {
    let t = Folder::bare();
    let locked = t.at("main/locked");
    dir(&locked);
    link(&t.at("main/to"), "locked");
    link(&t.at("main/tos"), "locked/");
    let roots = [t.at("main")];

    let guard = mode_until_dropped(&locked, 0o000);
    // Whether a mode stops this user, asked of the folder itself.
    let stopped = fs::read_dir(&locked).is_err();
    if !stopped {
        as_user_0(8, "a working directory that may not be entered");
    }
    let answers = ["locked", "to", "tos"].map(|w| (w, look(w, &roots)));
    // The results are kept, the mode is given back, and only then are they checked.
    drop(guard);

    for (w, answer) in &answers {
        let what = format!("case 8, the lookup of {w:?}");
        let candidate = t.at(&format!("main/{w}"));
        if !stopped {
            expect_found(&what, answer, &candidate);
        } else if *w == "tos" {
            // The `/` at the end of the link text asks for what is in the folder.
            expect_wread(
                &what,
                answer,
                w,
                &candidate,
                &Cause::Kind(ErrorKind::PermissionDenied),
            );
        } else {
            // The folder is there, behind the link too, and may not be entered.
            expect_wcannot_enter(&what, answer, w, &candidate, ErrorKind::PermissionDenied);
        }
    }
}
