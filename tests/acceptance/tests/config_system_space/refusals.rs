//! The refusals: the cases 17 to 26 (specification, section 5.3). Every case that expects an
//! error goes through `REFUSED`, which holds the statement A5: a refused call leaves the
//! spaces as they were.

use pero_config::{SystemCommandError, SystemSpaceError, SystemValues};
use pero_contracts::Duration;
use pero_contracts::state::CommandList;
use pero_contracts::workflow::{Hook, VarName};

use crate::support::{
    BERLIN, Case, added, assert_one_plain_line, base, chain, failed, has_control, hook, load, none,
    pairs, recovered, refused, refused_and_left, require_the_zone_database, secret, space_name,
    sys, system, var, vars,
};

/// `HOOK("x")` with this `workdir`.
fn in_workdir(workdir: &str) -> Hook {
    Hook {
        workdir: Some(workdir.to_owned()),
        ..hook("x")
    }
}

/// `HOOK("x")` with this `timeout`.
fn with_timeout(timeout: Option<Duration>) -> Hook {
    Hook {
        timeout,
        ..hook("x")
    }
}

/// `E1` to `E5` of case 24, each with the source that refuses it.
fn refused_commands() -> [(Hook, SystemCommandError); 5] {
    [
        (hook(""), SystemCommandError::EmptyRun),
        (in_workdir(""), SystemCommandError::EmptyWorkdir),
        (
            in_workdir("a\nb"),
            SystemCommandError::WorkdirControlCharacter {
                value: "a\nb".to_owned(),
            },
        ),
        (with_timeout(None), SystemCommandError::NoTimeout),
        (
            with_timeout(Some(Duration::from_secs(0))),
            SystemCommandError::ZeroTimeout,
        ),
    ]
}

/// `VarKey` for the key `bad` at this place.
fn bad_key_at(place: usize) -> SystemSpaceError {
    match VarName::new("bad") {
        Err(source) => SystemSpaceError::VarKey { place, source },
        Ok(name) => panic!("VarName::new took the text \"bad\" as the name {name}"),
    }
}

/// `Command` with this list, this place and this source.
fn command(list: CommandList, place: usize, source: SystemCommandError) -> SystemSpaceError {
    SystemSpaceError::Command {
        list,
        place,
        source,
    }
}

#[test]
fn case_17_every_name_but_system_is_refused() {
    let base = base();
    let m = base.case.cfg(&[("PERO_DAEMON_TIMEZONE", "Mars/Olympus")]);
    let a = added(&base.s, &base.c, &none());
    let ops = space_name("ops");

    for n in ["ops", "sys", "systems", "system-2"] {
        let name = space_name(n);
        let (error, left) = refused_and_left(&base.s, &name, &base.c, &none());
        assert_eq!(error, SystemSpaceError::NotSystem { name }, "{n}");

        // No space of that name is added or changed.
        for absent in ["sys", "systems", "system-2", "system"] {
            assert_eq!(left.get(&space_name(absent)), None, "{n}: {absent}");
        }
        assert!(left.get(&ops).is_some(), "{n}");
        assert_eq!(left.get(&ops), base.s.get(&ops), "{n}");
        assert_eq!(left.all().len(), 3, "{n}");
    }

    // The name is looked at in front of the zone and of the variables.
    let error = refused(&base.s, &ops, &m, &vars(&[("bad", "x")]));
    assert_eq!(error, SystemSpaceError::NotSystem { name: ops.clone() });

    // And in front of the question whether the system space is there.
    let error = refused(&a, &ops, &base.c, &none());
    assert_eq!(error, SystemSpaceError::NotSystem { name: ops });
}

#[test]
fn case_18_a_zone_that_does_not_exist_is_refused_in_front_of_the_variables() {
    let base = base();

    for z in ["Mars/Olympus", "Etc/Unknown"] {
        let c = base.case.cfg(&[("PERO_DAEMON_TIMEZONE", z)]);
        assert_eq!(c.timezone(), z, "the zone of the configuration");
        for v in [none(), vars(&[("bad", "x")])] {
            let error = refused(&base.s, &sys(), &c, &v);
            assert_eq!(
                error,
                SystemSpaceError::UnknownTimeZone {
                    value: z.to_owned()
                },
                "{z} with {v:?}"
            );
        }
    }
}

#[test]
fn case_19_the_zone_utc_is_never_looked_up_and_a_zone_that_exists_is_taken() {
    // (a) No helper is called: this part holds on a machine without a time zone database.
    let case = Case::new();
    let c = case.cfg(&[]);
    assert_eq!(c.timezone(), "UTC", "(a) the zone of the configuration");
    let spaces = added(&load(&c), &c, &none());
    assert_eq!(system(&spaces).timezone(), "UTC", "(a)");

    // (b) A zone that exists.
    require_the_zone_database();
    let case = Case::new();
    let c = case.cfg(&[("PERO_DAEMON_TIMEZONE", BERLIN)]);
    let spaces = added(&load(&c), &c, &none());
    assert_eq!(system(&spaces).timezone(), BERLIN, "(b)");
}

#[test]
fn case_20_a_key_that_is_no_variable_name_is_refused_with_its_place() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let sixty_five = "A".repeat(65);

    for k in [
        "",
        "region",
        "1A",
        "A-B",
        "A B",
        "Ä",
        "A\nB",
        sixty_five.as_str(),
    ] {
        let source = match VarName::new(k) {
            Err(error) => error,
            Ok(name) => panic!("VarName::new took the text {k:?} as the name {name}"),
        };

        let error = refused(&s, &sys(), &c, &vars(&[("OK", "1"), (k, "v")]));

        assert_eq!(
            error,
            SystemSpaceError::VarKey { place: 1, source },
            "{k:?}"
        );
        assert_one_plain_line(&chain(&error));
    }

    // The longest name passes.
    let sixty_four = "A".repeat(64);
    let spaces = added(&s, &c, &vars(&[("OK", "1"), (sixty_four.as_str(), "v")]));
    assert_eq!(
        system(&spaces).vars().get(sixty_four.as_str()),
        Some(&"v".to_owned())
    );
}

#[test]
fn case_21_a_key_that_comes_twice_is_refused_with_both_places() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let twice = |first: usize, place: usize| SystemSpaceError::VarTwice {
        key: var("A"),
        first,
        place,
    };

    // (a)
    let error = refused(&s, &sys(), &c, &vars(&[("A", "1"), ("B", "2"), ("A", "3")]));
    assert_eq!(error, twice(0, 2), "(a)");

    // (b) The two values are equal.
    let error = refused(&s, &sys(), &c, &vars(&[("A", "1"), ("A", "1")]));
    assert_eq!(error, twice(0, 1), "(b)");

    // (c) The first pair that repeats the key.
    let error = refused(&s, &sys(), &c, &vars(&[("A", "1"), ("A", "2"), ("A", "3")]));
    assert_eq!(error, twice(0, 1), "(c)");
}

#[test]
fn case_22_a_value_with_a_control_character_is_refused() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);

    for x in ["a\tb", "a\nb", "\r", "\u{0}", "\u{7f}", "\u{85}"] {
        assert!(has_control(x), "{x:?} holds no control character");

        let error = refused(&s, &sys(), &c, &vars(&[("A", "1"), ("B", x)]));

        assert_eq!(
            error,
            SystemSpaceError::VarValue {
                key: var("B"),
                place: 1,
                value: x.to_owned(),
            },
            "{x:?}"
        );
        assert_one_plain_line(&error.to_string());
        assert_one_plain_line(&chain(&error));
    }

    // The empty text, a space and a character that is not ASCII are values.
    let spaces = added(&s, &c, &vars(&[("A", ""), ("B", " "), ("C", "ü")]));
    assert_eq!(system(&spaces).vars().len(), 3);
}

#[test]
fn case_23_the_pairs_are_checked_in_their_order_and_each_in_the_order_key_new_value() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let x = "a\nb";

    // (a) Whether the key is new is asked in front of the value.
    let error = refused(&s, &sys(), &c, &vars(&[("A", "1"), ("A", x)]));
    assert_eq!(
        error,
        SystemSpaceError::VarTwice {
            key: var("A"),
            first: 0,
            place: 1,
        },
        "(a)"
    );

    // (b) A later key is not looked at first.
    let error = refused(&s, &sys(), &c, &vars(&[("A", x), ("bad", "")]));
    assert_eq!(
        error,
        SystemSpaceError::VarValue {
            key: var("A"),
            place: 0,
            value: x.to_owned(),
        },
        "(b)"
    );

    // (c) The key of a pair is looked at in front of its value and of a later pair.
    let error = refused(&s, &sys(), &c, &vars(&[("bad", x), ("A", "1"), ("A", "2")]));
    assert_eq!(error, bad_key_at(0), "(c)");
}

#[test]
fn case_24_a_command_that_has_not_the_form_of_one_is_refused_with_its_list_and_place() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);

    for (number, (e, source)) in refused_commands().into_iter().enumerate() {
        let error = refused(&s, &sys(), &c, &failed(&[hook("ok"), e.clone()]));
        assert_eq!(
            error,
            command(CommandList::NotifyFailed, 1, source.clone()),
            "E{} in the list of a failure",
            number + 1
        );

        let error = refused(&s, &sys(), &c, &recovered(std::slice::from_ref(&e)));
        assert_eq!(
            error,
            command(CommandList::NotifyRecovered, 0, source.clone()),
            "E{} in the list of a recovery",
            number + 1
        );

        // C8 says "its place in that list": the commands of the other list are not counted.
        let both = SystemValues {
            vars: Vec::new(),
            notify_failed: vec![hook("ok"), hook("ok")],
            notify_recovered: vec![hook("ok"), e],
        };
        let error = refused(&s, &sys(), &c, &both);
        assert_eq!(
            error,
            command(CommandList::NotifyRecovered, 1, source),
            "E{} in the list of a recovery, behind two commands of the list of a failure",
            number + 1
        );
    }
}

#[test]
fn case_25_the_first_fault_of_a_command_and_the_first_faulty_command_are_reported() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let [(e1, _), _, _, (e4, _), (e5, _)] = refused_commands();
    let first_failed = |source: SystemCommandError| command(CommandList::NotifyFailed, 0, source);

    // (a) An empty `run`, an empty `workdir` and no `timeout`.
    let a = Hook {
        workdir: Some(String::new()),
        run: String::new(),
        timeout: None,
        secrets: Vec::new(),
    };
    let error = refused(&s, &sys(), &c, &failed(&[a]));
    assert_eq!(error, first_failed(SystemCommandError::EmptyRun), "(a)");

    // (b) An empty `workdir` and no `timeout`.
    let b = Hook {
        workdir: Some(String::new()),
        run: "x".to_owned(),
        timeout: None,
        secrets: Vec::new(),
    };
    let error = refused(&s, &sys(), &c, &failed(&[b]));
    assert_eq!(error, first_failed(SystemCommandError::EmptyWorkdir), "(b)");

    // (c) A `workdir` with a line feed and a `timeout` of zero.
    let in_c = Hook {
        workdir: Some("a\nb".to_owned()),
        run: "x".to_owned(),
        timeout: Some(Duration::from_secs(0)),
        secrets: Vec::new(),
    };
    let error = refused(&s, &sys(), &c, &failed(&[in_c]));
    assert_eq!(
        error,
        first_failed(SystemCommandError::WorkdirControlCharacter {
            value: "a\nb".to_owned(),
        }),
        "(c)"
    );

    // (d) The list of a failure goes first.
    let d = SystemValues {
        vars: Vec::new(),
        notify_failed: vec![e5],
        notify_recovered: vec![e1.clone()],
    };
    let error = refused(&s, &sys(), &c, &d);
    assert_eq!(error, first_failed(SystemCommandError::ZeroTimeout), "(d)");

    // (e) The first faulty command of a list.
    let error = refused(&s, &sys(), &c, &failed(&[hook("ok"), e4, e1.clone()]));
    assert_eq!(
        error,
        command(CommandList::NotifyFailed, 1, SystemCommandError::NoTimeout),
        "(e)"
    );

    // (f) The variables go in front of the commands.
    let f = SystemValues {
        vars: pairs(&[("bad", "")]),
        notify_failed: vec![e1],
        notify_recovered: Vec::new(),
    };
    let error = refused(&s, &sys(), &c, &f);
    assert_eq!(error, bad_key_at(0), "(f)");
}

#[test]
fn case_26_nothing_else_of_a_command_is_looked_at() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let v = failed(&[
        hook("a\n\tb"),
        Hook {
            workdir: Some("./x y".to_owned()),
            ..hook("in a folder of the source")
        },
        Hook {
            workdir: Some("/abs".to_owned()),
            ..hook("in an absolute folder")
        },
        Hook {
            secrets: vec![secret("B_TOKEN"), secret("A_TOKEN"), secret("B_TOKEN")],
            ..hook("with secrets")
        },
        Hook {
            timeout: Some(Duration::from_secs(1)),
            ..hook("short")
        },
    ]);

    let spaces = added(&s, &c, &v);

    let system = system(&spaces);
    assert_eq!(system.notify_failed(), v.notify_failed);
    // The secrets in the order and the number in which they were passed.
    assert_eq!(
        system.notify_failed()[3].secrets,
        [secret("B_TOKEN"), secret("A_TOKEN"), secret("B_TOKEN")]
    );
    assert!(
        system.notify_recovered().is_empty(),
        "{:?}",
        system.notify_recovered()
    );
}
