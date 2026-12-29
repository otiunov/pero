//! The working directory: the cases 43 to 57.
//!
//! `OWN` is `<t>/own`, `MAIN` is `<t>/main` and `SRC` is `<t>/src`; `APPS` is the list of
//! `OWN` and `MAIN`. `look(w)` is `resolve_workdir(Some(w), &APPS, Some(SRC))`. None of the
//! three folders exists unless the case creates it.

use std::io::ErrorKind;

use pero_config::{WorkdirError, resolve_workdir};

use crate::support::{
    Case, assert_cannot_enter, assert_gives, assert_look_not_a_folder, assert_look_read,
    assert_no_double_slash, assert_not_found, dir, file, link, mode, permissions_stop_this_user,
};

#[test]
fn case_43_the_empty_text_and_a_control_character_are_refused_first() {
    let case = Case::bare();

    match case.look("") {
        Err(WorkdirError::Empty) => {}
        other => panic!("case 43: expected WorkdirError::Empty, got {other:?}"),
    }

    // This check comes before those for `/` and `..`.
    for workdir in [
        "a\nb",
        "\t",
        "a\0b",
        "/a\n",
        "../a\u{7f}",
        "\u{85}",
        "./a\u{1b}",
    ] {
        match case.look(workdir) {
            Err(WorkdirError::ControlCharacter { workdir: found }) => {
                assert_eq!(found, workdir, "case 43: the workdir of ControlCharacter");
            }
            other => panic!(
                "case 43, {workdir:?}: expected WorkdirError::ControlCharacter, got {other:?}"
            ),
        }
    }
}

#[test]
fn case_44_an_absolute_path_is_refused() {
    let case = Case::bare();

    for workdir in ["/abs", "/", "//", "/a/../b", "/.", "/ "] {
        match case.look(workdir) {
            Err(WorkdirError::Absolute { workdir: found }) => {
                assert_eq!(found, workdir, "case 44: the workdir of Absolute");
            }
            other => {
                panic!("case 44, {workdir:?}: expected WorkdirError::Absolute, got {other:?}")
            }
        }
    }
}

#[test]
fn case_45_a_parent_component_is_refused() {
    let case = Case::bare();

    for workdir in [
        "..", "../x", "a/../b", "./..", "a/..", "./../x", "a//..", ".././x",
    ] {
        match case.look(workdir) {
            Err(WorkdirError::ParentComponent { workdir: found }) => {
                assert_eq!(found, workdir, "case 45: the workdir of ParentComponent");
            }
            other => panic!(
                "case 45, {workdir:?}: expected WorkdirError::ParentComponent, got {other:?}"
            ),
        }
    }
}

#[test]
fn case_46_nothing_else_in_the_text_has_a_meaning() {
    let case = Case::bare();

    for workdir in [
        "a..b", "...", "..a", "a..", ".. ", "a/...", "~", "~/x", " ", "a b", "-x", "$HOME", "*",
    ] {
        assert_not_found(
            &format!("case 46, {workdir:?}"),
            case.look(workdir),
            Some(workdir),
            &[
                format!("{}/{workdir}", case.own()),
                format!("{}/{workdir}", case.main()),
            ],
        );
    }
}

#[test]
fn case_47_the_apps_roots_are_searched_in_the_order_of_the_list() {
    let case = Case::bare();
    let (own, main) = (case.own(), case.main());
    let third = case.at("third");
    dir(&format!("{own}/billing"));
    dir(&format!("{main}/billing/etl"));
    dir(&format!("{main}/crm"));
    dir(&case.at("src/billing"));
    dir(&case.at("src/crm"));
    dir(&case.at("src/only-here"));
    dir(&format!("{third}/billing"));

    // (1) The own root holds it.
    assert_gives(
        "case 47 (1)",
        case.look("billing"),
        &format!("{own}/billing"),
    );

    // (2) Only the main root holds it.
    assert_gives("case 47 (2)", case.look("crm"), &format!("{main}/crm"));

    // (3) The whole path is looked for: `OWN/billing` does not stop the search.
    assert_gives(
        "case 47 (3)",
        resolve_workdir(Some("billing/etl"), &case.apps(), None),
        &format!("{main}/billing/etl"),
    );

    // (4) The source root is not searched.
    let text = assert_not_found(
        "case 47 (4)",
        case.look("only-here"),
        Some("only-here"),
        &[format!("{own}/only-here"), format!("{main}/only-here")],
    );
    assert_eq!(
        text,
        format!(
            "the working directory \"only-here\" is not found: nothing is at {own}/only-here, \
             {main}/only-here"
        ),
        "case 47 (4): the text"
    );

    // (5) The order is that of the list.
    assert_gives(
        "case 47 (5)",
        resolve_workdir(Some("billing"), &[main.clone(), own.clone()], None),
        &format!("{main}/billing"),
    );

    // (6) Three roots.
    let three = [third.clone(), own.clone(), main.clone()];
    assert_gives(
        "case 47 (6), billing",
        resolve_workdir(Some("billing"), &three, None),
        &format!("{third}/billing"),
    );
    assert_gives(
        "case 47 (6), crm",
        resolve_workdir(Some("crm"), &three, None),
        &format!("{main}/crm"),
    );

    // (7) A root that is named twice is asked twice.
    assert_not_found(
        "case 47 (7)",
        resolve_workdir(Some("crm"), &[own.clone(), own.clone()], None),
        Some("crm"),
        &[format!("{own}/crm"), format!("{own}/crm")],
    );
}

#[test]
fn case_48_empty_parts_and_dots_are_left_out_of_the_path() {
    let case = Case::bare();
    let (own, main) = (case.own(), case.main());
    dir(&format!("{main}/billing/etl"));
    dir(&format!("{main}/my app/donn\u{e9}es"));

    for workdir in [
        "billing/etl",
        "billing/etl/",
        "billing//etl",
        "billing/./etl",
        "billing/etl/.",
        "billing///etl//",
    ] {
        assert_gives(
            &format!("case 48, {workdir:?}"),
            case.look(workdir),
            &format!("{main}/billing/etl"),
        );
    }

    assert_gives(
        "case 48, a name with a space and a letter outside ASCII",
        case.look("my app/donn\u{e9}es"),
        &format!("{main}/my app/donn\u{e9}es"),
    );

    // The field keeps the text as given, and the candidates are clean.
    assert_not_found(
        "case 48, the last",
        case.look("billing//nope/./x/"),
        Some("billing//nope/./x/"),
        &[
            format!("{own}/billing/nope/x"),
            format!("{main}/billing/nope/x"),
        ],
    );
}

#[test]
fn case_49_a_command_that_names_no_working_directory_runs_in_the_first_apps_root() {
    // The steps follow one another.
    let case = Case::bare();
    let (own, main) = (case.own(), case.main());
    dir(&case.src());

    // (1) No apps root is there.
    let text = assert_not_found(
        "case 49 (1)",
        case.look_none(),
        None,
        &[own.clone(), main.clone()],
    );
    assert_eq!(
        text,
        format!(
            "the working directory of a command that names none is not found: nothing is at \
             {own}, {main}"
        ),
        "case 49 (1): the text"
    );

    // (2) The main root is there.
    dir(&main);
    assert_gives("case 49 (2)", case.look_none(), &main);

    // (3) The own root is there too.
    dir(&own);
    assert_gives("case 49 (3)", case.look_none(), &own);

    // (4) The own root is a file.
    let case = Case::bare();
    file(&case.own());
    dir(&case.main());
    assert_look_not_a_folder(
        "case 49 (4)",
        resolve_workdir(None, &case.apps(), None),
        None,
        &case.own(),
    );
}

#[test]
fn case_50_something_that_is_there_and_is_no_folder_ends_the_search() {
    let case = Case::bare();
    let (own, main) = (case.own(), case.main());
    // A file named `billing` in the own root. The main root holds both folders, and is not
    // asked.
    file(&format!("{own}/billing"));
    dir(&format!("{main}/billing/etl"));

    let text = assert_look_not_a_folder(
        "case 50, billing",
        case.look("billing"),
        Some("billing"),
        &format!("{own}/billing"),
    );
    assert_eq!(
        text,
        format!("the working directory \"billing\" leads to {own}/billing, which is not a folder"),
        "case 50: the text of NotAFolder"
    );

    let text = assert_look_read(
        "case 50, billing/etl",
        case.look("billing/etl"),
        Some("billing/etl"),
        &format!("{own}/billing/etl"),
        Some(ErrorKind::NotADirectory),
    );
    assert_eq!(
        text,
        format!(
            "cannot look at {own}/billing/etl, where the working directory \"billing/etl\" leads"
        ),
        "case 50: the text of Read"
    );
}

#[test]
fn case_51_a_working_directory_relative_to_the_source() {
    let case = Case::bare();
    let (own, main, src) = (case.own(), case.main(), case.src());
    dir(&format!("{src}/app/jobs"));
    dir(&format!("{own}/app"));
    dir(&format!("{own}/nope"));
    dir(&format!("{main}/nope"));
    dir(&format!("{main}/.config"));
    dir(&format!("{main}/.a"));

    // (1) `SRC/app`, not `OWN/app`.
    for workdir in ["./app", "./app/", ".//app"] {
        assert_gives(
            &format!("case 51 (1), {workdir:?}"),
            case.look(workdir),
            &format!("{src}/app"),
        );
    }

    // (2) Deeper.
    for workdir in ["./app/jobs", "./app/./jobs/"] {
        assert_gives(
            &format!("case 51 (2), {workdir:?}"),
            case.look(workdir),
            &format!("{src}/app/jobs"),
        );
    }

    // (3) The source root itself.
    for workdir in ["./", ".", ".//", "./."] {
        assert_gives(
            &format!("case 51 (3), {workdir:?}"),
            case.look(workdir),
            &src,
        );
    }

    // (4) A source root with `/` characters at its end.
    assert_gives(
        "case 51 (4), ./app",
        resolve_workdir(Some("./app"), &case.apps(), Some(&format!("{src}/"))),
        &format!("{src}/app"),
    );
    assert_gives(
        "case 51 (4), ./",
        resolve_workdir(Some("./"), &case.apps(), Some(&format!("{src}//"))),
        &src,
    );

    // (5) The apps roots, which both hold `nope`, are not searched.
    assert_not_found(
        "case 51 (5)",
        case.look("./nope"),
        Some("./nope"),
        &[format!("{src}/nope")],
    );

    // (6) A name that starts with a dot is relative to the apps root.
    assert_gives(
        "case 51 (6), .config",
        case.look(".config"),
        &format!("{main}/.config"),
    );
    assert_gives("case 51 (6), .a", case.look(".a"), &format!("{main}/.a"));

    // (7) A source root that is not there.
    let gone = case.at("gone");
    assert_not_found(
        "case 51 (7)",
        resolve_workdir(Some("."), &case.apps(), Some(&gone)),
        Some("."),
        std::slice::from_ref(&gone),
    );
}

#[test]
fn case_52_without_a_source_root_a_path_relative_to_the_source_names_no_folder() {
    let case = Case::bare();
    dir(&format!("{}/app", case.own()));

    for workdir in ["./app", ".", "./", "./nope"] {
        match resolve_workdir(Some(workdir), &case.apps(), None) {
            Err(WorkdirError::NoSourceRoot { workdir: found }) => {
                assert_eq!(found, workdir, "case 52: the workdir of NoSourceRoot");
            }
            other => {
                panic!("case 52, {workdir:?}: expected WorkdirError::NoSourceRoot, got {other:?}")
            }
        }
    }
}

/// `WorkdirError::RootNotAbsolute` with this root.
fn assert_root_not_absolute(what: &str, result: Result<String, WorkdirError>, root: &str) {
    match result {
        Err(WorkdirError::RootNotAbsolute { root: found }) => {
            assert_eq!(found, root, "{what}: the root of RootNotAbsolute");
        }
        other => panic!("{what}: expected WorkdirError::RootNotAbsolute, got {other:?}"),
    }
}

#[test]
fn case_53_a_root_of_the_lookup_that_is_no_absolute_path_is_refused() {
    let case = Case::bare();
    let (own, src) = (case.own(), case.src());
    dir(&format!("{own}/x"));
    dir(&format!("{src}/x"));

    let lists: [(&str, Vec<String>, &str); 4] = [
        ("a", vec!["apps".to_owned()], "apps"),
        // The folder `OWN/x` exists and is not returned.
        ("b", vec![own.clone(), "rel".to_owned()], "rel"),
        ("c", vec![String::new(), "apps".to_owned()], ""),
        ("d", vec!["./apps".to_owned()], "./apps"),
    ];
    for (part, list, root) in &lists {
        assert_root_not_absolute(
            &format!("case 53 ({part}), x"),
            resolve_workdir(Some("x"), list, Some(&src)),
            root,
        );
        assert_root_not_absolute(
            &format!("case 53 ({part}), no working directory"),
            resolve_workdir(None, list, Some(&src)),
            root,
        );
        // The apps roots are not looked at for a working directory relative to the source.
        assert_gives(
            &format!("case 53 ({part}), ./x"),
            resolve_workdir(Some("./x"), list, Some(&src)),
            &format!("{src}/x"),
        );
    }

    // A source root that is no absolute path, and is not looked at for any other working
    // directory.
    let only_own = [own.clone()];
    assert_root_not_absolute(
        "case 53, ./x with the source root src",
        resolve_workdir(Some("./x"), &only_own, Some("src")),
        "src",
    );
    assert_gives(
        "case 53, x with the source root src",
        resolve_workdir(Some("x"), &only_own, Some("src")),
        &format!("{own}/x"),
    );

    // The text is checked first.
    let relative = ["apps".to_owned()];
    match resolve_workdir(Some("../x"), &relative, None) {
        Err(WorkdirError::ParentComponent { workdir }) => assert_eq!(workdir, "../x"),
        other => panic!("case 53: expected WorkdirError::ParentComponent, got {other:?}"),
    }
    match resolve_workdir(Some(""), &relative, None) {
        Err(WorkdirError::Empty) => {}
        other => panic!("case 53: expected WorkdirError::Empty, got {other:?}"),
    }
}

#[test]
fn case_54_no_apps_root_and_roots_with_slashes_at_their_end() {
    let case = Case::bare();
    let (own, main, src) = (case.own(), case.main(), case.src());
    dir(&format!("{own}/x"));

    // (1) An empty list.
    let text = assert_not_found(
        "case 54 (1), x",
        resolve_workdir(Some("x"), &[], Some(&src)),
        Some("x"),
        &[],
    );
    assert_eq!(
        text, "the working directory \"x\" is not found: there is no apps root to look in",
        "case 54 (1): the text"
    );
    assert_not_found(
        "case 54 (1), no working directory",
        resolve_workdir(None, &[], Some(&src)),
        None,
        &[],
    );

    // (2) No candidate has two `/` characters in a row.
    let slashes = [format!("{own}/"), format!("{main}//")];
    assert_gives(
        "case 54 (2), x",
        resolve_workdir(Some("x"), &slashes, None),
        &format!("{own}/x"),
    );
    assert_gives(
        "case 54 (2), no working directory",
        resolve_workdir(None, &slashes, None),
        &own,
    );
    let candidates = [format!("{own}/y"), format!("{main}/y")];
    assert_not_found(
        "case 54 (2), y",
        resolve_workdir(Some("y"), &slashes, None),
        Some("y"),
        &candidates,
    );
    for candidate in &candidates {
        assert_no_double_slash("case 54 (2)", &case, candidate);
    }
}

#[test]
fn case_55_links_are_followed_and_the_path_goes_through_them() {
    let case = Case::bare();
    let (own, main, src) = (case.own(), case.main(), case.src());
    dir(&case.at("elsewhere/inner"));
    file(&case.at("plain"));
    link(&format!("{own}/billing"), &case.at("elsewhere"));
    // `<t>/nothing` does not exist.
    link(&format!("{own}/crm"), &case.at("nothing"));
    dir(&format!("{main}/crm"));
    link(&format!("{own}/doc"), &case.at("plain"));
    dir(&format!("{main}/doc"));
    link(&format!("{own}/loop"), &format!("{own}/loop"));
    dir(&format!("{main}/loop"));
    dir(&src);
    link(&format!("{src}/app"), &case.at("elsewhere"));
    // A relative target: the folder above the source.
    link(&format!("{src}/up"), "..");

    // The path through the link, not its target.
    assert_gives(
        "case 55, billing",
        case.look("billing"),
        &format!("{own}/billing"),
    );
    assert_gives(
        "case 55, billing/inner",
        case.look("billing/inner"),
        &format!("{own}/billing/inner"),
    );

    // A link that leads nowhere is “nothing is there”.
    assert_gives("case 55, crm", case.look("crm"), &format!("{main}/crm"));

    // A link that leads to a file.
    assert_look_not_a_folder(
        "case 55, doc",
        case.look("doc"),
        Some("doc"),
        &format!("{own}/doc"),
    );

    // A link that leads in a circle: the kind of the cause is not compared.
    assert_look_read(
        "case 55, loop",
        case.look("loop"),
        Some("loop"),
        &format!("{own}/loop"),
        None,
    );

    // A link of the source that leads out of it is followed.
    assert_gives(
        "case 55, ./app/inner",
        case.look("./app/inner"),
        &format!("{src}/app/inner"),
    );
    assert_gives(
        "case 55, ./up/elsewhere",
        case.look("./up/elsewhere"),
        &format!("{src}/up/elsewhere"),
    );
}

#[test]
fn case_56_no_text_makes_the_lookup_panic() {
    let case = Case::bare();

    // A root with NUL, the three characters `/r<NUL>`.
    let text = assert_look_read(
        "case 56, a root with NUL",
        resolve_workdir(Some("x"), &["/r\0".to_owned()], None),
        Some("x"),
        "/r\0/x",
        Some(ErrorKind::InvalidInput),
    );
    assert_eq!(
        text, "cannot look at /r\u{fffd}/x, where the working directory \"x\" leads",
        "case 56: the text"
    );

    // Every other call returns, with an error of any variant.
    let long = "a/".repeat(10_000);
    for workdir in [
        long.as_str(),
        "\0",
        "//",
        "./.",
        "a//",
        "\u{feff}",
        "a\u{2028}b",
        "\u{202e}x",
        "%s",
        "a:b",
        "\u{e9}",
    ] {
        let shown: String = workdir.chars().take(20).collect();
        if let Ok(found) = case.look(workdir) {
            panic!(
                "case 56: the working directory {shown:?} gives {found:?} in a case folder \
                 that holds nothing"
            );
        }
    }
}

#[test]
fn case_57_a_folder_is_found_when_the_user_may_enter_it() {
    if !permissions_stop_this_user("57", "") {
        return;
    }

    let case = Case::bare();
    let (own, main) = (case.own(), case.main());
    let solo = case.at("solo");
    dir(&own);
    dir(&format!("{main}/billing"));
    dir(&format!("{main}/locked"));
    dir(&format!("{main}/enter-only"));
    dir(&solo);

    // Each part takes one permission away, keeps the answer, gives the permission back and
    // only then checks the answer.

    // (1) A folder that can be entered and not listed is found.
    let guard = mode(&format!("{main}/enter-only"), 0o100);
    let result = case.look("enter-only");
    drop(guard);
    assert_gives("case 57 (1)", result, &format!("{main}/enter-only"));

    // (2) A folder that cannot be entered.
    for bits in [0o000, 0o400, 0o600] {
        let guard = mode(&format!("{main}/locked"), bits);
        let result = case.look("locked");
        drop(guard);
        assert_cannot_enter(
            &format!("case 57 (2), the mode {bits:04o}"),
            result,
            Some("locked"),
            &format!("{main}/locked"),
            Some(ErrorKind::PermissionDenied),
        );
    }

    // (3) An own root that cannot be searched: the question fails, and the main root, which
    // holds `billing`, is not asked.
    let guard = mode(&own, 0o000);
    let billing = case.look("billing");
    let none = case.look_none();
    drop(guard);
    assert_look_read(
        "case 57 (3), billing",
        billing,
        Some("billing"),
        &format!("{own}/billing"),
        Some(ErrorKind::PermissionDenied),
    );
    assert_cannot_enter("case 57 (3), no working directory", none, None, &own, None);

    // (4) A folder in the own root that cannot be entered: the main root is not asked.
    dir(&format!("{own}/billing"));
    let guard = mode(&format!("{own}/billing"), 0o000);
    let result = case.look("billing");
    drop(guard);
    assert_cannot_enter(
        "case 57 (4)",
        result,
        Some("billing"),
        &format!("{own}/billing"),
        None,
    );

    // (5) An apps root that cannot be entered, for a command that names no working
    // directory.
    let guard = mode(&solo, 0o000);
    let result = resolve_workdir(None, std::slice::from_ref(&solo), None);
    drop(guard);
    assert_cannot_enter("case 57 (5)", result, None, &solo, None);
}
