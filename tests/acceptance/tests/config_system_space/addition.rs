//! The addition and the values: the cases 3 to 16 (specification, sections 5.1 and 5.2).

use pero_config::{Pool, PoolOwner, SystemSpaceError, SystemValues};
use pero_contracts::Duration;
use pero_contracts::api::ManagedBy;

use crate::support::{
    BERLIN, Case, added, base, daemon_pools, failed, hook, load, names, none, pairs, pool_name,
    refused_and_left, secret, space, space_name, sys, system, tell_ok, values, var_map, vars,
    vars_of_values,
};

#[test]
fn case_03_an_addition_gives_the_system_space_its_values() {
    let base = base();

    let mut spaces = base.s.clone();
    assert_eq!(spaces.add_system(&sys(), &base.c, &values()), Ok(()));

    assert_eq!(spaces.all().len(), 4);
    assert_eq!(names(&spaces), ["ops", "system", "team", "zeta"]);

    let system = system(&spaces);
    assert_eq!(system.name(), &sys());
    assert_eq!(system.file(), None);
    assert_eq!(system.parent(), None);
    assert_eq!(system.folder(), None);
    assert_eq!(system.secrets_file(), None);
    assert_eq!(system.managed_by(), ManagedBy::Api);
    assert!(system.access().is_empty(), "{:?}", system.access());
    assert_eq!(system.apps_roots(), [base.case.at("apps")]);
    assert_eq!(system.timezone(), BERLIN);
    assert!(system.schedules_on());
    assert_eq!(system.vars(), &vars_of_values());
    assert_eq!(system.pools(), &daemon_pools(&[("db", 4), ("net", 8)]));
    assert_eq!(system.notify_failed(), values().notify_failed);
    assert_eq!(system.notify_recovered(), values().notify_recovered);
}

#[test]
fn case_04_the_system_space_stands_at_its_place_in_the_byte_order_of_the_names() {
    let case = Case::new();
    case.folders(&["a", "sys", "syste", "system-2", "system_x", "systems", "t"]);
    let c = case.cfg(&[]);

    let spaces = added(&load(&c), &c, &none());

    let expected = [
        "a", "sys", "syste", "system", "system-2", "system_x", "systems", "t",
    ];
    assert_eq!(names(&spaces), expected);
    for name in expected {
        match spaces.get(&space_name(name)) {
            Some(found) => assert_eq!(found.name().as_str(), name),
            None => panic!("get does not find the space {name}"),
        }
    }
}

#[test]
fn case_05_nothing_else_of_the_spaces_changes() {
    let base = base();

    let spaces = added(&base.s, &base.c, &values());

    for name in ["ops", "team", "zeta"] {
        let name = space_name(name);
        assert!(base.s.get(&name).is_some(), "BASE has no space {name}");
        assert_eq!(spaces.get(&name), base.s.get(&name), "{name}");
    }
    assert_eq!(spaces.files_folder(), base.s.files_folder());
    assert_eq!(spaces.ignored(), base.s.ignored());
    assert_ne!(spaces, base.s);
}

#[test]
fn case_06_schedules_are_on_whatever_the_daemon_says_and_no_value_comes_from_the_main_file() {
    // (a) The variable of the daemon turns the schedules off.
    let case = Case::new();
    let c = case.cfg(&[("PERO_DAEMON_SCHEDULES_ON", "false")]);
    assert!(!c.schedules_on(), "(a) the setting of the daemon");
    let spaces = added(&load(&c), &c, &none());
    let system_space = system(&spaces);
    assert!(system_space.schedules_on(), "(a)");
    assert_eq!(system_space.timezone(), "UTC", "(a)");
    assert!(
        system_space.vars().is_empty(),
        "(a) {:?}",
        system_space.vars()
    );
    assert!(
        system_space.pools().is_empty(),
        "(a) {:?}",
        system_space.pools()
    );
    assert!(
        system_space.notify_failed().is_empty(),
        "(a) {:?}",
        system_space.notify_failed()
    );
    assert!(
        system_space.notify_recovered().is_empty(),
        "(a) {:?}",
        system_space.notify_recovered()
    );

    // (b) The main file turns them off: the setting reaches every space but this one.
    let base = base();
    let spaces = added(&base.s, &base.c, &none());
    assert!(system(&spaces).schedules_on(), "(b)");
    assert!(!space(&spaces, "ops").schedules_on(), "(b) the space ops");
}

#[test]
fn case_07_without_a_main_file_and_without_a_space_the_system_space_is_the_only_one() {
    let case = Case::new();
    let c = case.cfg_without_a_main_file();
    let loaded = load(&c);
    assert!(loaded.all().is_empty(), "{:?}", names(&loaded));
    assert_eq!(loaded.files_folder(), None);

    let spaces = added(&loaded, &c, &none());

    assert_eq!(names(&spaces), ["system"]);
    assert_eq!(system(&spaces).name(), &sys());
    assert_eq!(spaces.files_folder(), None);
}

#[test]
fn case_08_every_value_of_a_variable_is_kept_byte_for_byte() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let s = load(&c);
    let five = [
        ("A", ""),
        ("B", "  two  spaces "),
        ("C_1", "$HOME \"q\" 'r' \\ *"),
        ("D", "/a/b c"),
        ("E", "ü→"),
    ];
    let mut opposite = five;
    opposite.reverse();

    let forward = added(&s, &c, &vars(&five));
    let backward = added(&s, &c, &vars(&opposite));

    assert_eq!(system(&forward).vars(), &var_map(&five));
    assert_eq!(system(&forward).vars().len(), 5);
    assert_eq!(forward, backward);
}

#[test]
fn case_09_the_variables_are_the_pairs_alone() {
    let base = base();

    // (a) Neither `REGION` of the main file nor `A` of the space `team`.
    let spaces = added(&base.s, &base.c, &vars(&[("X", "1")]));
    assert_eq!(system(&spaces).vars(), &var_map(&[("X", "1")]), "(a)");
    assert_eq!(
        space(&spaces, "ops").vars(),
        &var_map(&[("REGION", "eu")]),
        "(a)"
    );

    // (b) A key of the main file has the value of the pair.
    let spaces = added(&base.s, &base.c, &vars(&[("REGION", "other")]));
    assert_eq!(
        system(&spaces).vars(),
        &var_map(&[("REGION", "other")]),
        "(b)"
    );
    assert_eq!(
        space(&spaces, "ops").vars(),
        &var_map(&[("REGION", "eu")]),
        "(b)"
    );
}

#[test]
fn case_10_each_list_keeps_its_commands_in_their_order() {
    let case = Case::new();
    let c = case.cfg(&[]);
    let v = SystemValues {
        vars: Vec::new(),
        notify_failed: vec![hook("one"), hook("two"), hook("one")],
        notify_recovered: vec![tell_ok()],
    };

    let spaces = added(&load(&c), &c, &v);

    let system = system(&spaces);
    assert_eq!(
        system.notify_failed(),
        [hook("one"), hook("two"), hook("one")]
    );
    assert_eq!(system.notify_recovered(), [tell_ok()]);
    // The one recovered command, member by member.
    let recovered = &system.notify_recovered()[0];
    assert_eq!(recovered.run, "tell ok");
    assert_eq!(recovered.workdir.as_deref(), Some("./w"));
    assert_eq!(recovered.timeout, Some(Duration::from_secs(1)));
    assert_eq!(recovered.secrets, [secret("CHAT_TOKEN")]);
}

#[test]
fn case_11_no_default_command_of_the_main_file_reaches_the_system_space() {
    let base = base();

    // (a) No command is passed.
    let spaces = added(&base.s, &base.c, &none());
    assert!(
        system(&spaces).notify_failed().is_empty(),
        "(a) {:?}",
        system(&spaces).notify_failed()
    );
    assert!(
        system(&spaces).notify_recovered().is_empty(),
        "(a) {:?}",
        system(&spaces).notify_recovered()
    );
    assert_eq!(
        space(&spaces, "ops").notify_failed(),
        [hook("tell main")],
        "(a)"
    );

    // (b) One command is passed for a failure.
    let spaces = added(&base.s, &base.c, &failed(&[hook("mine")]));
    assert_eq!(system(&spaces).notify_failed(), [hook("mine")], "(b)");
    assert!(
        system(&spaces).notify_recovered().is_empty(),
        "(b) {:?}",
        system(&spaces).notify_recovered()
    );
}

#[test]
fn case_12_the_system_space_sees_the_pools_of_the_daemon() {
    let base = base();

    let spaces = added(&base.s, &base.c, &none());

    // As a space without a space file does.
    assert_eq!(system(&spaces).pools(), space(&spaces, "zeta").pools());
    // And not as the space that has a pool of its own under the same name.
    let db = pool_name("db");
    let of_team = space(&spaces, "team").pools().get(&db);
    assert_eq!(
        of_team,
        Some(&Pool {
            owner: PoolOwner::Space(space_name("team")),
            limit: 2,
        })
    );
    assert_ne!(system(&spaces).pools().get(&db), of_team);
}

#[test]
fn case_13_the_values_of_the_daemon_are_those_of_the_configuration_of_the_call() {
    let base = base();
    base.case.main("[pools]\nq = 1\n");
    let c2 = base
        .case
        .cfg(&[("PERO_DAEMON_APPS_ROOT", "/elsewhere/apps")]);

    let spaces = added(&base.s, &c2, &none());

    let system = system(&spaces);
    assert_eq!(system.apps_roots(), ["/elsewhere/apps"]);
    assert_eq!(system.timezone(), "UTC");
    assert_eq!(system.pools(), &daemon_pools(&[("q", 1)]));

    // The spaces of the load keep the values of their load.
    let ops = space(&spaces, "ops");
    assert_eq!(ops.apps_roots(), [base.case.at("apps")]);
    assert_eq!(ops.timezone(), BERLIN);
    assert_eq!(ops.pools(), &daemon_pools(&[("db", 4), ("net", 8)]));
}

#[test]
fn case_14_equal_spaces_with_the_same_addition_are_equal() {
    let base = base();
    let mut without_the_last_pair = values();
    let last = without_the_last_pair.vars.pop();
    assert_eq!(last, pairs(&[("A", " x $y 'z' ")]).pop());

    let a = added(&base.s, &base.c, &values());
    let b = added(&load(&base.c), &base.c, &values());
    let d = added(&base.s, &base.c, &without_the_last_pair);

    assert_eq!(a, b);
    let clone = a.clone();
    assert_eq!(a, clone);
    assert_ne!(a, d);
    assert_ne!(a, base.s);
    assert_eq!(system(&clone).vars(), &vars_of_values());
}

#[test]
fn case_15_a_load_after_an_addition_returns_no_system_space() {
    let base = base();

    let spaces = added(&base.s, &base.c, &values());
    let again = load(&base.c);

    assert!(spaces.get(&sys()).is_some());
    assert_eq!(again, base.s);
    assert_eq!(again.get(&sys()), None);
    assert_eq!(names(&again), ["ops", "team", "zeta"]);
}

#[test]
fn case_16_the_system_space_is_added_once() {
    let base = base();
    let a = added(&base.s, &base.c, &values());
    let m = base.case.cfg(&[("PERO_DAEMON_TIMEZONE", "Mars/Olympus")]);

    // The same call again; a call with other values; and a call whose zone and whose key
    // would each be refused on their own.
    let calls = [
        (&base.c, values()),
        (&base.c, none()),
        (&m, vars(&[("bad", "x")])),
    ];
    for (number, (config, values_of_the_call)) in calls.iter().enumerate() {
        let (error, left) = refused_and_left(&a, &sys(), config, values_of_the_call);
        assert_eq!(error, SystemSpaceError::AlreadyAdded, "call {number}");

        // The system space still has the values of `VALUES`.
        let system = system(&left);
        assert_eq!(system.vars(), &vars_of_values(), "call {number}");
        assert_eq!(
            system.notify_failed(),
            values().notify_failed,
            "call {number}"
        );
        assert_eq!(
            system.notify_recovered(),
            values().notify_recovered,
            "call {number}"
        );
        assert_eq!(system.timezone(), BERLIN, "call {number}");
        assert_eq!(left.all().len(), 4, "call {number}");
    }
}
