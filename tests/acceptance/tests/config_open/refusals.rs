//! Cases 16 to 18: links that the walk does not follow, and a folder that is closed
//! (specification, X4, X6, X13, X14, G2, D12, D19, D20, T3, T9).
//!
//! What no test can stage as an ordinary user is the refusal of X13 for a real link of
//! another user (T9): case 16 holds the other half of the rule, a link of the user of the
//! tests in a sticky folder of that user, which is followed.

use std::fs;
use std::io::ErrorKind;
use std::process::{Command, Stdio};

use pero_platform::Platform;

use crate::support::{
    Folder, ONE, as_user_0, chain_of, dir, expect_bytes, expect_gives, expect_not_a_file,
    expect_read, expect_read_denied, expect_the_name_a, file, kept, link, me, mode_until_dropped,
    scan, set_mode, unreadable,
};

#[test]
fn case_16_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed() {
    let case = Folder::case_in_c();
    file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
    // A folder that every user may write, with the sticky bit, which belongs to the user of
    // the tests. The mode is read back.
    let public = case.at("pub");
    dir(&public);
    set_mode(&public, 0o1777);

    link(&case.at("pub/cur"), &case.at("k/r1"));
    link(&case.at("pub/last.env"), &case.at("k/r1/prod.env"));
    case.named("above", &case.at("pub/cur/prod.env"));
    case.named("last", &case.at("pub/last.env"));

    file(&case.at("real/space/src/pero/a.yaml"), b"one", 0o644);
    link(&case.at("pub/space"), &case.at("real/space"));
    let a = kept(
        &scan(&case.at("pub/space")),
        &case.at("pub/space/src/pero/a.yaml"),
    );

    // In such a folder a link of the user of the daemon is followed: at the last part of the
    // path, where the rule of X13 asks (`last`), and above it, where it does not (`above`,
    // and the read of the workflow file).
    for x in ["above", "last"] {
        expect_the_name_a(&format!("case 16, names({x})"), case.names(x));
        expect_gives(
            &format!("case 16, fetch({x})"),
            case.fetch(x, &["A"]),
            "made-up-one",
        );
    }
    expect_bytes("case 16, read(100) of a.yaml", a.read(100), b"one");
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
        Err(error) => panic!("case 17 cannot run: cannot run chmod -h 000 {path:?}: {error}"),
    };
    assert!(
        status.success(),
        "case 17 cannot run: chmod -h 000 {path:?} ended with {status}"
    );
}

#[test]
fn case_17_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it() {
    let case = Folder::case_in_c();
    file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
    let (cur, last) = (case.at("k/cur"), case.at("k/last.env"));
    link(&cur, "r1");
    link(&last, "r1/prod.env");
    let above = case.at("k/cur/prod.env");
    case.named("above", &above);
    case.named("last", &last);

    // Only macOS has a link that may not be read. On Linux no command is run: a link has no
    // mode of its own there.
    let on_macos = Platform::current() == Platform::Macos;
    if on_macos {
        take_the_mode_of_the_link_away(&cur);
        take_the_mode_of_the_link_away(&last);
    }

    // What to expect is decided by what the test's own `read_link` says, and not by the name
    // of the system.
    let readable = fs::read_link(&cur).is_ok();
    if on_macos && readable {
        assert!(
            me() == 0,
            "case 17 could not run: on macOS the user id {} can read the symbolic link {cur:?} \
             after chmod -h 000",
            me()
        );
        as_user_0(17, "a symbolic link that may not be read");
    }

    let of_above = case.names("above");
    let of_last = case.names("last");
    if readable {
        expect_the_name_a("case 17, names(above)", of_above);
        expect_the_name_a("case 17, names(last)", of_last);
    } else {
        // The error names the link, where the field names the path as given.
        assert_eq!(
            chain_of("case 17, names(above)", &of_above),
            format!(
                "cannot read the secrets file {above} of the space above: the symbolic link \
                 {cur} may not be read by the user of the daemon"
            ),
            "case 17: the chain of the error of the space above"
        );
        expect_read_denied(
            "case 17, names(above)",
            of_above,
            "above",
            &above,
            &unreadable(&cur),
        );
        expect_read_denied(
            "case 17, names(last)",
            of_last,
            "last",
            &last,
            &unreadable(&last),
        );
    }
}

#[test]
fn case_18_a_closed_folder_named_with_a_slash_at_its_end_may_not_be_searched() {
    let case = Folder::case();
    file(&case.at("k/shut/prod.env"), ONE.as_bytes(), 0o600);
    link(&case.at("k/c"), "shut");
    link(&case.at("k/cs"), "shut/");

    let spaces = [
        // The folder, with the `/` at the end of the path.
        ("mark", case.at("k/shut/")),
        // A link to the folder, with the `/` at the end of the path.
        ("linkmark", case.at("k/c/")),
        // A link whose text ends with `/`.
        ("text", case.at("k/cs")),
        // The folder itself.
        ("plain", case.at("k/shut")),
        // A link to the folder.
        ("plainlink", case.at("k/c")),
    ];
    for (x, p) in &spaces {
        case.named(x, p);
    }

    let shut = case.at("k/shut");
    let guard = mode_until_dropped(&shut, 0o000);
    // Whether a mode stops this user, asked of the folder itself.
    let stopped = fs::read_dir(&shut).is_err();
    if !stopped {
        as_user_0(
            18,
            "a folder that may not be searched, named with a / at its end",
        );
    }
    let answers: Vec<_> = spaces.iter().map(|(x, _)| case.names(x)).collect();
    // The results are kept, the mode is given back, and only then are they checked.
    drop(guard);

    for ((x, p), names) in spaces.iter().zip(answers) {
        let what = format!("case 18, names({x})");
        if stopped && matches!(*x, "mark" | "linkmark" | "text") {
            // The `/` asks for what is in the folder, and the folder may not be searched.
            expect_read(&what, names, x, p, ErrorKind::PermissionDenied);
        } else {
            // The path names a folder.
            expect_not_a_file(&what, names, x, p);
        }
    }
}
