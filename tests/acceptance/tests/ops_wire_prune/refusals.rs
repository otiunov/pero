//! Test cases 37 and 58 to 64: what the helper refuses (WH2, WH5, WT4, WT5).
//!
//! No part of these cases starts a process. Each differs in one point from a call that the
//! helper starts, and names the check that must refuse it by its word: so each refusal of
//! the helper has a case that fails when that refusal is taken away.
//!
//! The links, the socket and the files written by hand of this module are there to be
//! refused. A link that leads out of the sandbox leads into `Out`, a second temporary folder
//! of the same test, and `refused` compares that folder before and after as well.

use std::io::Write;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use pero_acceptance::tree;

use crate::support::{
    AGE, NOWHERE, Out, base, base_and_f, config_f, exists, folder, lines, link, make_root, os,
    panics, read, refused, sandbox, step_vars, text, write,
};

/// The three lines of the roots of a configuration file that a test writes by hand, with the
/// lines `AGE`: the roots lie below this folder.
fn hand_written(below: &Path) -> Vec<u8> {
    let below = text(below);
    format!(
        "spaces_root = \"{below}/spaces\"\napps_root = \"{below}/apps\"\ndata_root = \
         \"{below}/data\"\n{AGE}"
    )
    .into_bytes()
}

#[test]
fn case_37_a_text_that_is_no_plain_word_and_no_path_of_the_sandbox_is_refused() {
    let (s, f) = base_and_f();
    let out = Out::new();
    base(&out.below("data"));
    let tmp = text(s.root());
    let root = s.data_root();
    let f = text(&f);

    // `REL`: the letter `x`, the text of `TMP`, `/hand.toml`. A file is there, below `TMP`,
    // and its roots lie outside the sandbox.
    let rel = format!("x{tmp}/hand.toml");
    write(&s.root().join(&rel), &hand_written(out.path()));

    let nowhere_file = format!("{NOWHERE}/pero.toml");
    let nowhere_with_value = format!("--config={NOWHERE}/pero.toml");
    let rel_with_value = format!("--config={rel}");
    let frob = format!("--frob={NOWHERE}");
    let mut not_utf_8 = format!("{NOWHERE}/").into_bytes();
    not_utf_8.push(0xFF);
    let with_file = || s.call().front(&["--config", f]);

    let calls = [
        (
            "(a)",
            s.call()
                .front(&["--config", &nowhere_file])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        (
            "(b)",
            s.call()
                .front(&[&nowhere_with_value])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        (
            "(c)",
            with_file().env("PERO_DAEMON_DATA_ROOT", format!("{NOWHERE}/data")),
        ),
        (
            "(d)",
            with_file().env("PERO_DAEMON_DATA_ROOT", os(&not_utf_8)),
        ),
        (
            "(e)",
            with_file().env("PERO_DAEMON_DATA_ROOT", format!("{tmp}/data/")),
        ),
        (
            "(f)",
            with_file().env("PERO_DAEMON_DATA_ROOT", format!("{tmp}/./data")),
        ),
        (
            "(g)",
            with_file().env("PERO_DAEMON_DATA_ROOT", format!("{tmp}//data")),
        ),
        (
            "(h)",
            with_file().env("PERO_DAEMON_DATA_ROOT", format!("{tmp}/data/../data")),
        ),
        (
            "(i)",
            s.call()
                .behind(&["--step"])
                .env("PERO_VAR_PRUNE_DATA_ROOT", ".."),
        ),
        (
            "(j)",
            s.call()
                .front(&["--config", "sub/pero.toml"])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        ("(k)", s.call().front(&[&rel_with_value])),
        ("(l)", s.call().front(&["--config", &rel])),
        ("(m)", s.call().env("PERO_CONFIG", &rel)),
        ("(n)", with_file().behind(&[&frob])),
        (
            "(o)",
            with_file().clock_file(Path::new(&format!("{NOWHERE}/clock"))),
        ),
        ("(p)", with_file().clock_file(Path::new("clock"))),
        (
            "(q)",
            s.call()
                .behind(&["--step"])
                .env("PERO_VAR_PRUNE_DATA_ROOT", "."),
        ),
    ];
    for (part, call) in calls {
        refused(&s, Some(&out), "text", part, call);
    }
}

#[test]
fn case_58_an_entry_below_the_sandbox_that_may_lead_out_is_refused() {
    // (a) and (b): the data root is a link to a data root outside.
    for step in [false, true] {
        let s = sandbox();
        let out = Out::new();
        base(&out.below("data"));
        link(&out.below("data"), s.data_root());
        let f = config_f(&s);
        let (part, call) = if step {
            (
                "(b)",
                step_vars(s.call().behind(&["--step"]), s.data_root()),
            )
        } else {
            ("(a)", s.call().front(&["--config", text(&f)]))
        };
        refused(&s, Some(&out), "link", part, call);
    }

    // (c): the home folder is a link to a folder outside, whose default data root holds a
    // log of the daemon that a cleanup would trim.
    {
        let s = sandbox();
        let out = Out::new();
        write(&out.below("home/.pero/data/daemon.log"), &lines(419_431));
        let h = s.below("h");
        link(&out.below("home"), &h);
        let call = s.call().env("HOME", &h).env("PERO_CONFIG", "");
        refused(&s, Some(&out), "link", "(c)", call);
    }

    // (d): the folder of the runs is a link to the one of a data root outside.
    {
        let s = sandbox();
        let out = Out::new();
        base(&out.below("data"));
        make_root(s.data_root());
        link(&out.below("data/runs"), &s.data_root().join("runs"));
        let f = config_f(&s);
        let call = s.call().front(&["--config", text(&f)]);
        refused(&s, Some(&out), "link", "(d)", call);
    }

    // (e): the log of the daemon is a second name of a file outside.
    {
        let s = sandbox();
        let out = Out::new();
        make_root(s.data_root());
        let outside = out.below("daemon.log");
        write(&outside, &lines(10));
        let second_name = s.data_root().join("daemon.log");
        if let Err(error) = std::fs::hard_link(&outside, &second_name) {
            panic!(
                "cannot give {} the second name {}: {error}. The two temporary folders of the \
                 test are not on one file system, or it has no second names: part (e) of case \
                 58 cannot run here and fails",
                outside.display(),
                second_name.display()
            );
        }
        let f = s.write_config("pero.toml", s.data_root(), "");
        let call = s.call().front(&["--config", text(&f)]);
        refused(&s, Some(&out), "link", "(e)", call);
    }

    // (f): the data root is a link that stays inside the sandbox.
    {
        let s = sandbox();
        let other = s.below("other");
        base(&other);
        link(&other, s.data_root());
        let f = config_f(&s);
        let call = s.call().front(&["--config", text(&f)]);
        refused(&s, None, "link", "(f)", call);
    }

    // (g): a link that leads nowhere, beside everything that the call names.
    {
        let (s, f) = base_and_f();
        link(&s.below("nothing"), &s.below("dangling"));
        let call = s.call().front(&["--config", text(&f)]);
        refused(&s, None, "link", "(g)", call);
    }

    // (h): the configuration file is a link to a file outside, whose roots lie outside.
    {
        let s = sandbox();
        let out = Out::new();
        base(s.data_root());
        base(&out.below("data"));
        let outside = out.below("hand.toml");
        write(&outside, &hand_written(out.path()));
        let linked = s.below("link.toml");
        link(&outside, &linked);
        let call = s
            .call()
            .front(&["--config", text(&linked)])
            .env("PERO_DAEMON_DATA_ROOT", s.data_root());
        refused(&s, Some(&out), "link", "(h)", call);
    }

    // (i): a socket below the sandbox. It is held until this part ends, and nothing connects
    // to it.
    {
        let (s, f) = base_and_f();
        let socket = s.below("s");
        let _listener = match UnixListener::bind(&socket) {
            Ok(listener) => listener,
            Err(error) => panic!(
                "cannot bind a socket at {}: {error}. Part (i) of case 58 cannot run here and \
                 fails",
                socket.display()
            ),
        };
        let call = s.call().front(&["--config", text(&f)]);
        refused(&s, None, "link", "(i)", call);
    }
}

#[test]
fn case_59_in_front_of_the_word_only_the_option_and_the_help_may_stand() {
    let (s, f) = base_and_f();
    let root = s.data_root();
    let f = text(&f);

    let calls = [
        // It would be `pero run demo prune`.
        (
            "(a)",
            s.call()
                .front(&["run", "demo"])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        ("(b)", step_vars(s.call().front(&["--step"]), root)),
        ("(c)", s.call().front(&["--config", f, "daemon"])),
        (
            "(d)",
            s.call()
                .front(&["--version"])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        // It would be `pero --config prune daemon`: the option ends the list, the word would
        // be its value, and the command would be `daemon`.
        (
            "(e)",
            s.call()
                .front(&["--config"])
                .behind(&["daemon"])
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
    ];
    for (part, call) in calls {
        refused(&s, None, "front", part, call);
    }
}

#[test]
fn case_60_a_name_of_a_variable_that_is_no_plain_name_is_refused() {
    let (s, f) = base_and_f();
    let f = text(&f);
    let other = s.below("other");
    let with_value = format!("PERO_DAEMON_DATA_ROOT={}", text(&other));
    let with_file = || s.call().front(&["--config", f]);

    let calls = [
        ("(a)", with_file().env(&with_value, "")),
        ("(b)", with_file().env("", "x")),
        ("(c)", with_file().env("home", s.home())),
        ("(d)", with_file().env("PERO_TEST_CLOCK", s.clock().path())),
        ("(e)", with_file().env("1A", "x")),
        ("(f)", with_file().env("A B", "x")),
    ];
    for (part, call) in calls {
        refused(&s, None, "name", part, call);
    }
}

#[test]
fn case_61_a_home_folder_that_is_no_path_of_the_sandbox_is_refused() {
    let (s, f) = base_and_f();
    let f = text(&f);
    let with_file = || s.call().front(&["--config", f]);

    let calls = [
        ("(a)", with_file().env("HOME", "")),
        ("(b)", with_file().env("HOME", "relative")),
        ("(c)", with_file().env("HOME", s.home()).without_home()),
        ("(d)", with_file().without_home().env("HOME", s.home())),
    ];
    for (part, call) in calls {
        refused(&s, None, "home", part, call);
    }
}

#[test]
fn case_62_a_call_that_does_not_name_the_data_root_of_its_mode_is_refused() {
    let (s, f) = base_and_f();
    let root = s.data_root();
    // Nothing is at `TMP/missing.toml`.
    let missing = s.below("missing.toml");

    let calls = [
        ("(a)", s.call()),
        ("(b)", s.call().env("PERO_CONFIG", "")),
        ("(c)", s.call().env("PERO_DAEMON_DATA_ROOT", "")),
        ("(d)", s.call().behind(&["--step"])),
        ("(e)", s.call().front(&["--config", text(&missing)])),
        ("(f)", s.call().env("PERO_VAR_PRUNE_DATA_ROOT", root)),
        ("(g)", s.call().env("PERO_DAEMON_DATA_ROOT", "data")),
        (
            "(h)",
            s.call()
                .behind(&["--step"])
                .without_home()
                .env("PERO_DAEMON_DATA_ROOT", root),
        ),
        (
            "(i)",
            s.call()
                .behind(&["--step"])
                .without_home()
                .env("PERO_CONFIG", &f),
        ),
        (
            "(j)",
            s.call()
                .without_home()
                .env("PERO_VAR_PRUNE_DATA_ROOT", root),
        ),
    ];
    for (part, call) in calls {
        refused(&s, None, "root", part, call);
    }
}

#[test]
fn case_63_a_configuration_file_that_the_helper_did_not_write_is_refused() {
    let (s, f) = base_and_f();
    let root = s.data_root();
    // `HAND`: a file that the test writes itself, with the bytes of `F`.
    let hand = s.below("hand.toml");
    write(&hand, &read(&f));
    // `F4`: a file of the helper, to which the test then adds a line itself.
    let f4 = s.write_config("four.toml", root, "");
    let added = std::fs::OpenOptions::new()
        .append(true)
        .open(&f4)
        .and_then(|mut file| file.write_all(b"keep_runs = \"90d\"\n"));
    if let Err(error) = added {
        panic!("cannot add a line to {}: {error}", f4.display());
    }
    folder(&s.below("folder.toml"));

    let f = text(&f);
    let hand = text(&hand);
    let hand_with_value = format!("--config={hand}");
    let named = |front: &[&str]| s.call().front(front).env("PERO_DAEMON_DATA_ROOT", root);

    let calls = [
        ("(a)", named(&["--config", hand])),
        ("(b)", named(&[&hand_with_value])),
        ("(c)", named(&["--config", "hand.toml"])),
        ("(d)", named(&["--config=hand.toml"])),
        ("(e)", named(&[]).env("PERO_CONFIG", hand)),
        ("(f)", named(&["--config", text(&f4)])),
        ("(g)", named(&["--config", "folder.toml"])),
        ("(h)", named(&["--config", f]).env("PERO_CONFIG", hand)),
    ];
    for (part, call) in calls {
        refused(&s, None, "config", part, call);
    }
}

#[test]
fn case_64_write_config_and_below_refuse_what_could_name_a_path_outside() {
    let s = sandbox();
    let out = Out::new();
    let tmp = text(s.root()).to_owned();
    let root = s.data_root();

    let outside = out.below("outside.toml");
    write(&outside, b"outside\n");
    link(&outside, &s.below("pero.toml"));
    let missing = out.below("missing.toml");
    link(&missing, &s.below("dangling.toml"));
    let hand = s.below("hand.toml");
    write(&hand, b"by hand\n");
    let a = s.write_config("a.toml", root, "");
    let a_bytes = read(&a);

    let tmp_before = tree(s.root());
    let out_before = out.tree();

    // (a) to (i): names at which something is, and names that are no plain name.
    for name in [
        "pero.toml",
        "dangling.toml",
        "hand.toml",
        "a.toml",
        "a/b.toml",
        "..",
        ".hidden",
        "",
        "a b.toml",
    ] {
        panics(&format!("write_config with the name {name:?}"), || {
            s.write_config(name, root, AGE);
        });
    }

    // (j) to (m): data roots that are no path of the sandbox, or that cannot stand in the
    // file as they are.
    let roots = [
        PathBuf::from(format!("{NOWHERE}/data")),
        PathBuf::from(format!("{tmp}/x/../data")),
        PathBuf::from(&tmp),
        PathBuf::from(format!("{tmp}/a\"b")),
    ];
    for data_root in &roots {
        panics(
            &format!("write_config with the data root {data_root:?}"),
            || {
                s.write_config("x.toml", data_root, "");
            },
        );
    }

    // (n) and (o): lines that could name a path. In (o) the backslash is a character of the
    // line.
    for lines in [
        format!("socket = \"{NOWHERE}/s\"\n"),
        "socket = \"\\u002Fnonexistent-pero-233\"\n".to_owned(),
    ] {
        panics(&format!("write_config with the lines {lines:?}"), || {
            s.write_config("y.toml", root, &lines);
        });
    }

    // (p) to (t): texts that are no path below the sandbox.
    for relative in ["/x", "a/../b", "a//b", "a/./b", ""] {
        panics(&format!("below({relative:?})"), || {
            s.below(relative);
        });
    }

    // Afterwards everything is as before.
    assert!(
        tree(s.root()) == tmp_before,
        "the folder of the sandbox changed"
    );
    assert!(
        out.tree() == out_before,
        "the folder beside the sandbox changed"
    );
    assert_eq!(read(&outside), b"outside\n");
    assert!(!exists(&missing));
    assert_eq!(read(&hand), b"by hand\n");
    assert_eq!(read(&a), a_bytes);
    assert!(!exists(&s.root().join("x.toml")));
    assert!(!exists(&s.root().join("y.toml")));
    assert_eq!(s.started(), 0);
}
