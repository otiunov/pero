//! Cases 14 to 25 and 106 to 110: the checks that keep the cleanup inside the data root
//! (specification, OR1 to OR11, D26, OV10, OE4, OS2).
//!
//! Every case that expects `Root` goes through `Cleaned::root`, which asserts that no line
//! was written. One real path is named as a data root, `/`, by cases 15 and 16 alone, which
//! fail at their start for the user 0 (OT3). A second spelling of a folder is proven to be
//! that folder, by device and file number, before the product is called with it (OT4).

use std::fs;

use pero_contracts::state::RunStatus;
use pero_ops::{DaemonLog, PruneContext, RootError, SettingsError};
use pero_state::FileStore;

use crate::support::{
    ModeGuard, Proof, Rooted, Tmp, age_for, exists, folder, full, head, home_folder, is_folder,
    is_link, lines, link, made, r, read, rules_for, write,
};

/// What a variant of case 21 makes below `TMP`, and the home folder it names.
type HomeOf = fn(&Tmp) -> Option<String>;

/// How a variant of case 24 spells the data root.
type SpellingOf = fn(&Tmp) -> String;

/// A finished run with a log, made through a store over the paths: “a finished run in it”.
fn finished_run_in(tmp: &Tmp, name: &str) -> FileStore {
    let store = tmp.store_over(&tmp.layout(name));
    full(&store, &r(0), RunStatus::Success);
    store
}

#[test]
fn case_14_a_text_that_is_no_absolute_path_without_dots_and_control_characters_is_refused() {
    let tmp = Tmp::new();
    let before = tmp.seen();
    let expected = [
        ("", Rooted::Empty),
        (
            "relative/data",
            Rooted::NotAbsolute("relative/data".to_owned()),
        ),
        ("../x", Rooted::NotAbsolute("../x".to_owned())),
        ("/a/../b", Rooted::ParentComponent("/a/../b".to_owned())),
        ("/a/..", Rooted::ParentComponent("/a/..".to_owned())),
        ("/a\u{7}b", Rooted::ControlCharacter("/a\u{7}b".to_owned())),
        ("\u{7}", Rooted::ControlCharacter("\u{7}".to_owned())),
    ];
    for (text, refusal) in expected {
        // The proof fails the test, before the product is called, for the user 0 and where
        // something is at an absolute text of the list: each must name nothing.
        let found = tmp
            .call(Proof::NamesNothing, &age_for(text), &tmp.ctx())
            .root();
        assert_eq!(found, refusal, "{text:?}");
    }
    tmp.assert_unchanged(&before, "a refused text");
}

#[test]
fn case_15_the_root_of_the_file_system_is_refused_by_its_text_before_the_home_folder() {
    let tmp = Tmp::new();
    // OT3: the case names `/` and fails here, before the product is called, for the user 0.
    tmp.fail_for_user_0();
    let home = tmp.below("home");
    folder(&home);
    let before = tmp.seen();

    for text in ["/", "//", "/.", "/./", "/./."] {
        let found = tmp
            .call(Proof::FileSystemRoot, &age_for(text), &tmp.ctx_home(&home))
            .root();
        // A build without OR2 answers `HomeFolder` by OR3: every home folder begins with `/`.
        assert_eq!(found, Rooted::FileSystemRoot(text.to_owned()), "{text:?}");
    }
    tmp.assert_unchanged(&before, "a refused root of the file system");
}

#[test]
fn case_16_a_link_to_the_root_of_the_file_system_is_refused_by_what_it_is() {
    let tmp = Tmp::new();
    // OT3: the case names `/` through a link and fails here for the user 0.
    tmp.fail_for_user_0();
    let slash = tmp.below("slash");
    link("/", &slash);
    let home = tmp.below("home");
    folder(&home);

    // With the home folder, a build without OR5 answers `HomeFolder` by OR6, because `/`
    // stands above every folder.
    for context in [tmp.ctx_home(&home), tmp.ctx()] {
        let found = tmp
            .call(Proof::FileSystemRoot, &age_for(&slash), &context)
            .root();
        assert_eq!(found, Rooted::FileSystemRoot(slash.clone()), "{context:?}");
    }
    // The link and the folder are as they were; nothing below the link is looked at here.
    assert!(is_link(&slash));
    assert_eq!(fs::read_link(&slash).unwrap().to_str(), Some("/"));
    assert!(is_folder(&home));
}

#[test]
fn case_17_a_nothing_at_the_data_root_is_missing_and_nothing_is_created() {
    let tmp = Tmp::new();
    let before = tmp.seen();

    let found = tmp.call(Proof::NoFolder, &tmp.age(), &tmp.ctx()).root();
    assert_eq!(found, Rooted::Missing(tmp.root().to_owned()));

    tmp.assert_unchanged(&before, "a cleanup of a missing data root");
    assert!(!exists(tmp.root()));
}

#[test]
fn case_17_b_a_link_that_leads_nowhere_is_missing() {
    let tmp = Tmp::new();
    let dangling = tmp.below("dangling");
    link(&tmp.below("nowhere"), &dangling);
    let before = tmp.seen();

    let found = tmp
        .call(Proof::NoFolder, &age_for(&dangling), &tmp.ctx())
        .root();
    assert_eq!(found, Rooted::Missing(dangling));

    tmp.assert_unchanged(&before, "a cleanup of a link that leads nowhere");
}

#[test]
fn case_18_a_a_regular_file_at_the_data_root_is_not_a_folder() {
    let tmp = Tmp::new();
    write(tmp.root(), b"a plain file");
    let before = tmp.seen();

    let found = tmp.call(Proof::NoFolder, &tmp.age(), &tmp.ctx()).root();
    assert_eq!(found, Rooted::NotAFolder(tmp.root().to_owned()));

    tmp.assert_unchanged(&before, "a cleanup of a regular file");
}

#[test]
fn case_18_b_a_link_to_a_regular_file_is_not_a_folder() {
    let tmp = Tmp::new();
    let file = tmp.below("f");
    write(&file, b"a plain file");
    let through = tmp.below("l");
    link(&file, &through);
    let before = tmp.seen();

    let found = tmp
        .call(Proof::NoFolder, &age_for(&through), &tmp.ctx())
        .root();
    assert_eq!(found, Rooted::NotAFolder(through));

    tmp.assert_unchanged(&before, "a cleanup of a link to a regular file");
}

#[test]
fn case_19_a_data_root_that_is_the_home_folder_or_above_it_as_a_text_is_refused() {
    let tmp = Tmp::new();
    made(&tmp.store(), &r(0), RunStatus::Success);
    let before = tmp.seen();
    let root = tmp.root().to_owned();

    let cases = [
        // (a) The home folder is the data root.
        (root.clone(), root.clone()),
        // (b) The home folder lies below the data root; it does not exist.
        (root.clone(), format!("{root}/users/u")),
        // (c) The same folder, spelled with parts that name nothing.
        (root.clone(), format!("{root}/./")),
        // (d) The data root is spelled with such parts, and the home folder is not.
        (format!("{}/./data/", tmp.text()), root.clone()),
    ];
    for (data_root, home) in cases {
        let found = tmp.clean(&age_for(&data_root), &tmp.ctx_home(&home)).root();
        assert_eq!(found, home_folder(&data_root, &home));
    }
    tmp.assert_unchanged(&before, "a cleanup of the home folder");
}

/// The start of case 20 (a), (b) and (d): the data root is the folder `TMP/home`.
fn home_as_data_root(tmp: &Tmp) -> String {
    let home = tmp.layout("home");
    made(&tmp.store_over(&home), &r(0), RunStatus::Success);
    home.root().to_owned()
}

#[test]
fn case_20_a_a_link_to_the_home_folder_is_the_home_folder() {
    let tmp = Tmp::new();
    let home = home_as_data_root(&tmp);
    let through = tmp.below("link");
    link(&home, &through);
    let before = tmp.seen();

    let found = tmp.clean(&age_for(&through), &tmp.ctx_home(&home)).root();
    assert_eq!(found, home_folder(&through, &home));

    tmp.assert_unchanged(&before, "a cleanup of a link to the home folder");
}

#[test]
fn case_20_b_a_home_folder_that_is_given_as_a_link_to_the_data_root_is_found() {
    let tmp = Tmp::new();
    let home = home_as_data_root(&tmp);
    let through = tmp.below("hlink");
    link(&home, &through);
    let before = tmp.seen();

    let found = tmp.clean(&age_for(&home), &tmp.ctx_home(&through)).root();
    assert_eq!(found, home_folder(&home, &through));

    tmp.assert_unchanged(&before, "a cleanup of the home folder behind a link");
}

#[test]
fn case_20_c_a_link_to_a_folder_above_the_home_folder_is_refused() {
    let tmp = Tmp::new();
    let parent = tmp.layout("parent");
    made(&tmp.store_over(&parent), &r(0), RunStatus::Success);
    let home = format!("{}/u", parent.root());
    folder(&home);
    let through = tmp.below("up");
    link(parent.root(), &through);
    let before = tmp.seen();

    let found = tmp.clean(&age_for(&through), &tmp.ctx_home(&home)).root();
    assert_eq!(found, home_folder(&through, &home));

    tmp.assert_unchanged(&before, "a cleanup of a folder above the home folder");
}

#[test]
fn case_20_d_the_home_folder_is_found_before_the_owner_is_asked() {
    let tmp = Tmp::new();
    let home = home_as_data_root(&tmp);
    let through = tmp.below("link");
    link(&home, &through);
    let before = tmp.seen();

    let context = PruneContext {
        user: tmp.other_uid(),
        ..tmp.ctx_home(&home)
    };
    let found = tmp.clean(&age_for(&through), &context).root();
    // OR6 stands before OR7: not `NotOwner`.
    assert_eq!(found, home_folder(&through, &home));

    tmp.assert_unchanged(&before, "a cleanup of a link to the home folder");
}

#[test]
fn case_21_a_data_root_below_the_home_folder_passes_and_so_does_no_home_folder() {
    // Every variant on a fresh start. What `TMP/<name>` is before the call, and the home
    // folder of the context.
    let variants: [(&str, HomeOf); 7] = [
        // (a) A folder made by hand beside `ROOT`.
        ("a", |tmp| {
            let home = tmp.below("home");
            folder(&home);
            Some(home)
        }),
        // (b) The folder that holds the data root.
        ("b", |tmp| Some(tmp.text().to_owned())),
        // (c) No home folder.
        ("c", |_| None),
        // (d) An empty text.
        ("d", |_| Some(String::new())),
        // (e) A home folder that does not exist.
        ("e", |tmp| Some(tmp.below("ghost"))),
        // (f) A text that the text of the data root begins with, and that is no folder above
        // it. Nothing is there.
        ("f", |tmp| Some(tmp.below("dat"))),
        // (g) A text that is no absolute path.
        ("g", |_| Some("no-such-home/u".to_owned())),
    ];
    for (variant, home) in variants {
        let tmp = Tmp::new();
        made(&tmp.store(), &r(0), RunStatus::Success);
        let context = PruneContext {
            home: home(&tmp),
            ..tmp.ctx()
        };
        let before = tmp.seen();

        let (report, _) = tmp.clean(&tmp.age(), &context).ok();
        assert_eq!(report.by_age.unwrap().runs, 1, "variant ({variant})");
        tmp.assert_gone(&before, &[&tmp.dir(&r(0))], "the cleanup");
    }
}

#[test]
fn case_22_a_user_that_does_not_own_the_data_root_is_refused_and_nothing_is_touched() {
    let tmp = Tmp::new();
    full(&tmp.store(), &r(0), RunStatus::Success);
    write(&format!("{}/file.txt", tmp.parked(&r(1))), b"parked");
    write(&tmp.log_file(), &lines(125));
    let before = tmp.seen();

    let context = PruneContext {
        user: tmp.other_uid(),
        ..tmp.mac(1000, 300)
    };
    let found = tmp.clean(&tmp.age(), &context).root();
    assert_eq!(
        found,
        Rooted::NotOwner {
            path: tmp.root().to_owned(),
            owner: tmp.uid(),
            user: tmp.other_uid(),
        }
    );

    // The run, the parked folder and the log of the daemon are as they were.
    tmp.assert_unchanged(&before, "a cleanup as another user");
    assert_eq!(read(&tmp.log_file()), lines(125));
}

#[test]
fn case_23_a_a_data_root_that_is_a_link_to_a_folder_is_cleaned_where_the_link_leads() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(80), RunStatus::Success);
    let through = tmp.below("link");
    link(tmp.root(), &through);
    let before = tmp.seen();

    let settings = age_for(&through);
    let (report, written) = tmp.clean(&settings, &tmp.ctx()).ok();

    assert_eq!(report.by_age.unwrap().runs, 1);
    tmp.assert_gone(&before, &[&tmp.dir(&r(0))], "the cleanup through a link");
    assert!(is_link(&through));
    // The first line names the data root as it was given.
    assert_eq!(written.first(), head(&settings).first());
    assert_eq!(
        written.first().map(String::as_str),
        Some(format!("cleanup of {through} at 2027-03-20T03:00:00.000Z").as_str())
    );
}

#[test]
fn case_23_b_a_data_root_behind_a_link_is_cleaned_where_the_link_leads() {
    let tmp = Tmp::new();
    folder(&tmp.below("real"));
    let real = tmp.layout("real/data");
    let store = tmp.store_over(&real);
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(80), RunStatus::Success);
    let through = tmp.below("l");
    link(&tmp.below("real"), &through);
    let before = tmp.seen();

    let data_root = format!("{through}/data");
    let settings = age_for(&data_root);
    let (report, written) = tmp.clean(&settings, &tmp.ctx()).ok();

    assert_eq!(report.by_age.unwrap().runs, 1);
    tmp.assert_gone(&before, &[&real.dir(&r(0))], "the cleanup behind a link");
    assert!(is_folder(&real.dir(&r(80))));
    assert_eq!(
        written.first().map(String::as_str),
        Some(format!("cleanup of {data_root} at 2027-03-20T03:00:00.000Z").as_str())
    );
}

#[test]
fn case_24_the_text_of_the_data_root_is_taken_as_it_is_given() {
    // Every variant on a fresh start: how the data root is spelled, and whether the system
    // is macOS with a log of the daemon above its bound.
    let variants: [(&str, SpellingOf, bool); 4] = [
        ("a", |tmp| format!("{}/", tmp.root()), false),
        ("b", |tmp| format!("{}//", tmp.root()), false),
        ("c", |tmp| format!("{}/./data", tmp.text()), false),
        ("d", |tmp| format!("{}//", tmp.root()), true),
    ];
    for (variant, spelled, with_log) in variants {
        let tmp = Tmp::new();
        full(&tmp.store(), &r(0), RunStatus::Success);
        let context = if with_log {
            write(&tmp.log_file(), &lines(50));
            tmp.mac(1000, 300)
        } else {
            tmp.ctx()
        };
        let before = tmp.seen();

        let data_root = spelled(&tmp);
        let settings = age_for(&data_root);
        let (report, written) = tmp.clean(&settings, &context).ok();

        assert_eq!(report.by_age.unwrap().runs, 1, "variant ({variant})");
        assert_eq!(
            written.first().map(String::as_str),
            Some(format!("cleanup of {data_root} at 2027-03-20T03:00:00.000Z").as_str()),
            "variant ({variant})"
        );
        if with_log {
            // (d) The log of the daemon is found at `ROOT/daemon.log`, whatever the number of
            // `/` characters at the end of the text.
            assert_eq!(
                report.daemon_log,
                DaemonLog::Trimmed {
                    before: 2000,
                    after: 280
                }
            );
            let all = lines(50);
            let tail = all.get(1720..).unwrap();
            assert_eq!(tail.len(), 280);
            tmp.assert_after(
                &before,
                &[&tmp.dir(&r(0))],
                &[(&tmp.log_file(), tail)],
                "the cleanup",
            );
        } else {
            assert_eq!(report.daemon_log, DaemonLog::NotKept);
            tmp.assert_gone(&before, &[&tmp.dir(&r(0))], "the cleanup");
        }
    }
}

#[test]
fn case_25_the_order_of_the_checks() {
    // (a) Nothing at the data root, and another user: `Missing` comes before `NotOwner`.
    let tmp = Tmp::new();
    let other = PruneContext {
        user: tmp.other_uid(),
        ..tmp.ctx()
    };
    let found = tmp.call(Proof::NoFolder, &tmp.age(), &other).root();
    assert_eq!(found, Rooted::Missing(tmp.root().to_owned()));

    // (c) Nothing at the data root, which is the home folder as a text: `HomeFolder` comes
    // before `Missing`.
    let home = tmp.ctx_home(tmp.root());
    let found = tmp.call(Proof::NoFolder, &tmp.age(), &home).root();
    assert_eq!(found, home_folder(tmp.root(), tmp.root()));

    // (d) Nothing at the data root, a rule of zero and the empty text: the rules come before
    // the text.
    let zero = rules_for("", Some("0s"), None, None);
    let found = tmp.call(Proof::NamesNothing, &zero, &tmp.ctx()).settings();
    assert_eq!(found, SettingsError::ZeroRule { rule: "keep_logs" });
    assert!(!exists(tmp.root()));

    // (b) A regular file at the data root, and another user: `NotAFolder` comes before
    // `NotOwner`.
    write(tmp.root(), b"a plain file");
    let found = tmp.call(Proof::NoFolder, &tmp.age(), &other).root();
    assert_eq!(found, Rooted::NotAFolder(tmp.root().to_owned()));
    assert_eq!(read(tmp.root()), b"a plain file");
}

#[test]
fn case_106_a_second_spelling_of_the_home_folder_is_the_home_folder() {
    let tmp = Tmp::new();
    let home = tmp.layout("home");
    folder(home.root());
    finished_run_in(&tmp, "home");
    write(&home.log_file(), &lines(125));
    // `alias` proves, before anything else, that the second spelling has the device number
    // and the file number of `TMP/home`, and says on standard error which form it has.
    let alias = tmp.alias(home.root());
    let before = tmp.seen();
    let context = |home: &str| PruneContext {
        home: Some(home.to_owned()),
        ..tmp.mac(1000, 300)
    };

    // (a) The data root is the second spelling. With the first form of `ALIAS`, a build that
    // compares names or canonical paths passes its checks here, removes the run folder and
    // trims the log: both lie in the temporary folder of this test.
    let found = tmp
        .call(
            Proof::Alias(home.root()),
            &age_for(&alias),
            &context(home.root()),
        )
        .root();
    assert_eq!(found, home_folder(&alias, home.root()));
    tmp.assert_unchanged(&before, "a cleanup of a second spelling of the home folder");

    // (b) The home folder is given by the second spelling.
    tmp.assert_alias(&alias, home.root());
    let found = tmp.clean(&age_for(home.root()), &context(&alias)).root();
    assert_eq!(found, home_folder(home.root(), &alias));
    tmp.assert_unchanged(
        &before,
        "a cleanup of the home folder under a second spelling",
    );
    assert_eq!(read(&home.log_file()), lines(125));
}

#[test]
fn case_107_a_second_spelling_of_a_folder_above_the_home_folder_is_refused() {
    let tmp = Tmp::new();
    let parent = tmp.layout("parent");
    let near = format!("{}/u", parent.root());
    let far = format!("{near}/deeper/still");
    folder(&far);
    finished_run_in(&tmp, "parent");
    let alias = tmp.alias(parent.root());
    let before = tmp.seen();

    // One level and three levels above the home folder.
    for home in [&near, &far] {
        let found = tmp
            .call(
                Proof::Alias(parent.root()),
                &age_for(&alias),
                &tmp.ctx_home(home),
            )
            .root();
        assert_eq!(found, home_folder(&alias, home));
        tmp.assert_unchanged(&before, "a cleanup of a folder above the home folder");
    }
}

/// The start of case 108: the folders `TMP/a/home` and `TMP/b`, and a finished run in a store
/// over `TMP/b`. Returns the data root and the home folder.
fn home_beside_the_data_root(tmp: &Tmp) -> (String, String) {
    let home = tmp.below("a/home");
    folder(&home);
    folder(&tmp.below("b"));
    finished_run_in(tmp, "b");
    (tmp.below("b"), home)
}

#[test]
fn case_108_a_a_home_folder_below_the_data_root_under_its_own_names_is_refused() {
    let tmp = Tmp::new();
    let (data_root, home) = home_beside_the_data_root(&tmp);
    link(&tmp.below("a"), &format!("{data_root}/a"));
    let before = tmp.seen();

    let found = tmp.clean(&age_for(&data_root), &tmp.ctx_home(&home)).root();
    assert_eq!(found, home_folder(&data_root, &home));

    tmp.assert_unchanged(&before, "a cleanup above the home folder");
}

#[test]
fn case_108_b_the_home_folder_below_the_data_root_is_found_before_the_owner_is_asked() {
    let tmp = Tmp::new();
    let (data_root, home) = home_beside_the_data_root(&tmp);
    link(&tmp.below("a"), &format!("{data_root}/a"));
    let before = tmp.seen();

    let context = PruneContext {
        user: tmp.other_uid(),
        ..tmp.ctx_home(&home)
    };
    let found = tmp.clean(&age_for(&data_root), &context).root();
    // OR10 stands before OR7: not `NotOwner`.
    assert_eq!(found, home_folder(&data_root, &home));

    tmp.assert_unchanged(&before, "a cleanup above the home folder");
}

#[test]
fn case_108_c_without_the_link_the_data_root_beside_the_home_folder_is_cleaned() {
    let tmp = Tmp::new();
    let (data_root, home) = home_beside_the_data_root(&tmp);
    let before = tmp.seen();

    let (report, _) = tmp.clean(&age_for(&data_root), &tmp.ctx_home(&home)).ok();

    assert_eq!(report.by_age.unwrap().runs, 1);
    tmp.assert_gone(&before, &[&tmp.layout("b").dir(&r(0))], "the cleanup");
}

#[test]
fn case_109_a_data_root_behind_a_regular_file_cannot_be_looked_at() {
    let tmp = Tmp::new();
    let file = tmp.below("file");
    write(&file, b"a plain file");
    let data_root = format!("{file}/data");
    let before = tmp.seen();

    let error = tmp
        .call(Proof::NoFolder, &age_for(&data_root), &tmp.ctx())
        .root_error();
    // Not `Missing`: the system refuses with another kind than `NotFound`.
    match &error {
        RootError::Inspect { path, source: _ } => assert_eq!(path, &data_root),
        other => panic!("the data root was refused as {other:?}"),
    }
    assert_eq!(
        error.to_string(),
        format!("cannot look at {data_root}, which the checks of the data root need")
    );

    tmp.assert_unchanged(&before, "a cleanup behind a regular file");
}

#[test]
fn case_110_a_home_folder_that_cannot_be_looked_at_refuses_the_cleanup() {
    let tmp = Tmp::new();
    // The case needs a file system that honours the permission bits of a folder for the user
    // of the test, and fails at its start for the user 0.
    tmp.fail_for_user_0();
    made(&tmp.store(), &r(0), RunStatus::Success);
    let locked = tmp.below("locked");
    let home = format!("{locked}/u");
    folder(&home);
    let before = tmp.seen();

    // Declared after `tmp`, so it is dropped, and the mode set back, before the temporary
    // folder removes itself (OT6).
    let guard = ModeGuard::set(&locked, &[], 0o000, None);
    if fs::metadata(&home).is_ok() {
        panic!(
            "a folder below a folder of the mode 000 can be looked at: the permission bits of \
             a folder are not honoured for the user of this test, so case 110 cannot run here \
             and fails"
        );
    }

    let found = tmp.clean(&tmp.age(), &tmp.ctx_home(&home)).root();
    assert_eq!(found, Rooted::Inspect(home.clone()));

    // With the mode set back, everything is as it was.
    assert_eq!(guard.restore(), Some(locked.as_str()));
    tmp.assert_unchanged(
        &before,
        "a cleanup with a home folder that cannot be looked at",
    );
}
