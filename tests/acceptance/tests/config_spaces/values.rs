//! Cases 62 to 69: the values that the settings give a space, by the order of the concept:
//! the built-in default, the main file, the parent space, the space's own file (Q1 to Q11,
//! N1, S8, and the example of section 7).

use pero_contracts::api::ManagedBy;

use crate::support::{
    DEV, MAIN, PROD, SpaceValues, case_folder, daemon, hook, loaded, names, of, pools,
    require_the_zone_database, slack, space, space_name, values, vars,
};

#[test]
fn case_62_the_example_of_the_specification_gives_every_space_its_values() {
    require_the_zone_database();
    let case = case_folder();
    case.main(MAIN);
    case.space("prod", PROD);
    case.space("dev", DEV);
    case.folders(&["prod", "other"]);

    let spaces = loaded("the example", case.spaces(&[]));
    assert_eq!(names(&spaces), ["dev", "other", "prod"]);
    assert!(spaces.ignored().is_empty());

    // `dev` takes the zone, two variables and the pool `db` from its parent, and the
    // schedule default and the notifications from the main file.
    assert_eq!(
        values(space(&spaces, "dev")),
        SpaceValues {
            name: "dev".to_owned(),
            file: Some(case.sf("dev")),
            managed_by: ManagedBy::Api,
            parent: Some("prod".to_owned()),
            folder: None,
            apps_roots: vec!["/x/apps".to_owned()],
            timezone: "America/New_York".to_owned(),
            schedules_on: false,
            vars: vars(&[("BUCKET", "test"), ("REGION", "eu"), ("TEAM", "data")]),
            pools: pools(&[
                ("browsers", of("dev", 1)),
                ("db", of("prod", 2)),
                ("net", daemon(8)),
            ]),
            notify_failed: vec![slack()],
            notify_recovered: vec![hook("echo recovered", 30)],
        }
    );

    assert_eq!(
        values(space(&spaces, "other")),
        SpaceValues {
            name: "other".to_owned(),
            file: None,
            managed_by: ManagedBy::Folder,
            parent: None,
            folder: Some(case.text("spaces/other")),
            apps_roots: vec!["/x/apps".to_owned()],
            timezone: "Europe/Berlin".to_owned(),
            schedules_on: false,
            vars: vars(&[("BUCKET", "main"), ("REGION", "eu")]),
            pools: pools(&[("db", daemon(4)), ("net", daemon(8))]),
            notify_failed: vec![slack()],
            notify_recovered: vec![hook("echo recovered", 30)],
        }
    );

    assert_eq!(
        values(space(&spaces, "prod")),
        SpaceValues {
            name: "prod".to_owned(),
            file: Some(case.sf("prod")),
            managed_by: ManagedBy::Folder,
            parent: None,
            folder: Some(case.text("spaces/prod")),
            apps_roots: vec!["/srv/prod/apps".to_owned(), "/x/apps".to_owned()],
            timezone: "America/New_York".to_owned(),
            schedules_on: true,
            vars: vars(&[("BUCKET", "prod"), ("REGION", "eu"), ("TEAM", "data")]),
            pools: pools(&[
                ("browsers", of("prod", 2)),
                ("db", of("prod", 2)),
                ("net", daemon(8)),
            ]),
            notify_failed: vec![hook("./page.sh", 120)],
            notify_recovered: vec![hook("echo recovered", 30)],
        }
    );

    // The pool `db` of `prod` is one pool for `prod` and `dev`; `browsers` are two pools.
    let dev = space(&spaces, "dev").pools();
    let prod = space(&spaces, "prod").pools();
    assert!(dev.get("db").is_some());
    assert_eq!(dev.get("db"), prod.get("db"));
    assert!(dev.get("browsers").is_some());
    assert_ne!(dev.get("browsers"), prod.get("browsers"));
}

#[test]
fn case_63_the_time_zone_is_the_own_one_then_that_of_the_parent_then_that_of_the_daemon() {
    require_the_zone_database();
    let case = case_folder();
    case.main("timezone = \"Europe/Berlin\"\n");
    case.space("prod", "timezone = \"America/New_York\"\n");
    case.space("own", "parent = \"prod\"\ntimezone = \"UTC\"\n");
    case.space("child", "parent = \"prod\"\n");
    case.folders(&["plain"]);
    case.space("orphan", "parent = \"plain\"\n");

    let spaces = loaded("the main file names a zone", case.spaces(&[]));
    assert_eq!(space(&spaces, "own").timezone(), "UTC");
    assert_eq!(space(&spaces, "child").timezone(), "America/New_York");
    // The parent of `orphan` sets none.
    assert_eq!(space(&spaces, "orphan").timezone(), "Europe/Berlin");
    assert_eq!(space(&spaces, "plain").timezone(), "Europe/Berlin");

    // The variable changes the value of the daemon and no value of a space file.
    let spaces = loaded(
        "the variable names a zone",
        case.spaces(&[("PERO_DAEMON_TIMEZONE", "America/New_York")]),
    );
    assert_eq!(space(&spaces, "plain").timezone(), "America/New_York");
    assert_eq!(space(&spaces, "own").timezone(), "UTC");

    case.main("");
    let spaces = loaded("nothing names a zone for the daemon", case.spaces(&[]));
    assert_eq!(space(&spaces, "plain").timezone(), "UTC");
}

#[test]
fn case_64_the_schedule_default_is_the_own_one_or_that_of_the_daemon_and_never_of_the_parent() {
    let case = case_folder();
    case.main("schedules_on = false\n");
    case.space("prod", "schedules_on = true\n");
    case.space("dev", "parent = \"prod\"\n");
    case.space("on", "parent = \"prod\"\nschedules_on = true\n");
    case.folders(&["plain"]);

    let spaces = loaded("the main file says off", case.spaces(&[]));
    assert!(space(&spaces, "prod").schedules_on());
    // The parent is not looked at.
    assert!(!space(&spaces, "dev").schedules_on());
    assert!(space(&spaces, "on").schedules_on());
    assert!(!space(&spaces, "plain").schedules_on());

    let spaces = loaded(
        "the variable says on",
        case.spaces(&[("PERO_DAEMON_SCHEDULES_ON", "true")]),
    );
    assert!(space(&spaces, "dev").schedules_on());

    case.main("");
    let spaces = loaded("nothing says", case.spaces(&[]));
    assert!(space(&spaces, "dev").schedules_on());
}

#[test]
fn case_65_the_variables_are_those_of_the_daemon_then_of_the_parent_then_of_the_space() {
    let case = case_folder();
    case.main("[vars]\nA = \"main\"\nB = \"main\"\nC = \"main\"\n");
    case.space(
        "parent",
        "[vars]\nB = \"parent\"\nC = \"parent\"\nD = \"parent\"\n",
    );
    case.space(
        "child",
        "parent = \"parent\"\n[vars]\nC = \"\"\nE = \"child\"\n",
    );
    case.folders(&["plain"]);

    let spaces = loaded("three levels of variables", case.spaces(&[]));
    assert_eq!(
        space(&spaces, "child").vars(),
        &vars(&[
            ("A", "main"),
            ("B", "parent"),
            // The empty text is a value, and it takes the place of the value of the parent.
            ("C", ""),
            ("D", "parent"),
            ("E", "child"),
        ])
    );
    assert_eq!(
        space(&spaces, "parent").vars(),
        &vars(&[
            ("A", "main"),
            ("B", "parent"),
            ("C", "parent"),
            ("D", "parent"),
        ])
    );
    assert_eq!(
        space(&spaces, "plain").vars(),
        &vars(&[("A", "main"), ("B", "main"), ("C", "main")])
    );
}

#[test]
fn case_66_a_pool_has_an_owner_and_the_nearer_of_two_pools_with_one_name_is_seen() {
    let case = case_folder();
    case.main("[pools]\na = 1\nb = 1\nc = 1\n");
    case.space("parent", "[pools]\nb = 2\nc = 2\nd = 2\n");
    case.space("child", "parent = \"parent\"\n[pools]\nc = 3\ne = 3\n");
    case.space("twin", "parent = \"parent\"\n");
    case.folders(&["plain"]);

    let spaces = loaded("three levels of pools", case.spaces(&[]));
    assert_eq!(
        space(&spaces, "child").pools(),
        &pools(&[
            ("a", daemon(1)),
            ("b", of("parent", 2)),
            ("c", of("child", 3)),
            ("d", of("parent", 2)),
            ("e", of("child", 3)),
        ])
    );

    // The parent and a child that defines no pool see the same pools.
    let of_the_parent = pools(&[
        ("a", daemon(1)),
        ("b", of("parent", 2)),
        ("c", of("parent", 2)),
        ("d", of("parent", 2)),
    ]);
    assert_eq!(space(&spaces, "parent").pools(), &of_the_parent);
    assert_eq!(space(&spaces, "twin").pools(), &of_the_parent);
    assert_eq!(
        space(&spaces, "parent").pools(),
        space(&spaces, "twin").pools()
    );

    assert_eq!(
        space(&spaces, "plain").pools(),
        &pools(&[("a", daemon(1)), ("b", daemon(1)), ("c", daemon(1))])
    );
}

/// `M(run)` of case 67: the two lines of a command with that `run` and `timeout = "1m"`.
fn m(run: &str) -> String {
    format!("run = \"{run}\"\ntimeout = \"1m\"\n")
}

#[test]
fn case_67_a_space_file_replaces_the_default_notifications_for_each_event_that_it_names() {
    let case = case_folder();
    case.main(format!(
        "[[notify.failed]]\n{}[[notify.recovered]]\n{}",
        m("m1"),
        m("m2")
    ));
    case.space("none", "[notify]\nfailed = []\n");
    case.space("empty", "[notify]\n");
    case.space("rec", format!("[[notify.recovered]]\n{}", m("r1")));
    case.space("parent", format!("[[notify.failed]]\n{}", m("p1")));
    case.space("child", "parent = \"parent\"\n");

    let spaces = loaded("a main file with both events", case.spaces(&[]));
    let m1 = [hook("m1", 60)];
    let m2 = [hook("m2", 60)];

    // An event with an empty array is named: the space has no command for it.
    let none = space(&spaces, "none");
    assert!(none.notify_failed().is_empty());
    assert_eq!(none.notify_recovered(), m2);

    // A table that names no event replaces nothing.
    let empty = space(&spaces, "empty");
    assert_eq!(empty.notify_failed(), m1);
    assert_eq!(empty.notify_recovered(), m2);

    let rec = space(&spaces, "rec");
    assert_eq!(rec.notify_failed(), m1);
    assert_eq!(rec.notify_recovered(), [hook("r1", 60)]);

    let parent = space(&spaces, "parent");
    assert_eq!(parent.notify_failed(), [hook("p1", 60)]);
    assert_eq!(parent.notify_recovered(), m2);

    // Those of the main file, and not those of its parent.
    let child = space(&spaces, "child");
    assert_eq!(child.notify_failed(), m1);
    assert_eq!(child.notify_recovered(), m2);

    case.main("");
    let spaces = loaded("an empty main file", case.spaces(&[]));
    let child = space(&spaces, "child");
    assert!(child.notify_failed().is_empty());
    assert!(child.notify_recovered().is_empty());
}

#[test]
fn case_68_the_apps_root_the_folder_and_the_mode_of_a_parent_are_not_inherited() {
    // (a) The parent has an apps root and a folder of its own.
    let case = case_folder();
    case.space(
        "prod",
        "apps_root = \"/srv/prod/apps\"\nfolder = \"/srv/repos/prod\"\n",
    );
    case.space("child", "parent = \"prod\"\n");
    case.folders(&["child"]);
    let spaces = loaded("(a)", case.spaces(&[]));
    let child = space(&spaces, "child");
    assert_eq!(child.apps_roots(), ["/x/apps"]);
    assert_eq!(child.folder(), Some(case.text("spaces/child").as_str()));
    assert_eq!(child.managed_by(), ManagedBy::Folder);

    // (b) The parent is managed through the API.
    let case = case_folder();
    case.space("base", "managed_by = \"api\"\n");
    case.space("kid", "parent = \"base\"\n");
    let spaces = loaded("(b)", case.spaces(&[]));
    let kid = space(&spaces, "kid");
    assert_eq!(kid.managed_by(), ManagedBy::Folder);
    assert_eq!(kid.folder(), Some(case.text("spaces/kid").as_str()));
    assert_eq!(space(&spaces, "base").folder(), None);
}

#[test]
fn case_69_the_spaces_stand_in_the_byte_order_of_their_names_and_are_found_by_name() {
    let case = case_folder();
    case.folders(&["b", "a_b", "a", "0", "a-b"]);

    let spaces = loaded("five folders", case.spaces(&[]));
    assert_eq!(names(&spaces), ["0", "a", "a-b", "a_b", "b"]);

    let a = spaces.get(&space_name("a"));
    assert_eq!(a, Some(&spaces.all()[1]));
    assert!(spaces.get(&space_name("nope")).is_none());
    // A name is found as a whole: no space is named `a-`, although two names start with it.
    assert!(spaces.get(&space_name("a-")).is_none());
}
