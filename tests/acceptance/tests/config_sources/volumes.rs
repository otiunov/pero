//! Nested space folders, a volume that ignores case, and the example of the specification:
//! the cases 58 to 60.

use std::io::ErrorKind;

use pero_config::{WorkdirError, resolve_workdir, scan_space};

use crate::support::{
    Case, Fault, assert_bytes, assert_faults, assert_files, assert_gives, assert_missing,
    assert_not_found, assert_nothing_found, assert_roots, assert_sources, dir, file, file_with,
    link, scanned,
};

#[test]
fn case_58_space_folders_that_hold_one_another_are_scanned_as_they_are() {
    let case = Case::bare();
    file(&case.at("spaces/prod/pero/a.yaml"));
    file(&case.at("spaces/team/billing/pero/b.yaml"));

    // The spaces root as a space folder: `prod` is its source, and `team` is not.
    let root = scanned("case 58, spaces", scan_space(&case.at("spaces")));
    assert_sources("case 58, spaces", &root, &[case.at("spaces/prod")]);
    assert_files(
        "case 58, spaces",
        &root,
        &[case.at("spaces/prod/pero/a.yaml")],
    );

    // `prod` itself: the same source, the same file with the same path and root.
    let prod = scanned("case 58, prod", scan_space(&case.at("spaces/prod")));
    assert_sources("case 58, prod", &prod, &[case.at("spaces/prod")]);
    assert_eq!(prod.files(), root.files(), "case 58: the files of prod");
    assert!(prod.same_as(&root), "case 58: prod is the same as spaces");
    assert!(root.same_as(&prod), "case 58: spaces is the same as prod");

    // `team` and its one source.
    let team = scanned("case 58, team", scan_space(&case.at("spaces/team")));
    assert_sources("case 58, team", &team, &[case.at("spaces/team/billing")]);
    let billing = scanned(
        "case 58, team/billing",
        scan_space(&case.at("spaces/team/billing")),
    );
    assert_sources(
        "case 58, team/billing",
        &billing,
        &[case.at("spaces/team/billing")],
    );
    assert_eq!(
        billing.files(),
        team.files(),
        "case 58: the files of team/billing"
    );

    // A `..` component of the given text stays: the same file, another path.
    let through = case.at("spaces/team/../prod");
    let dotted = scanned("case 58, team/../prod", scan_space(&through));
    assert_sources(
        "case 58, team/../prod",
        &dotted,
        std::slice::from_ref(&through),
    );
    assert_files(
        "case 58, team/../prod",
        &dotted,
        &[format!("{through}/pero/a.yaml")],
    );
    assert_eq!(
        dotted.files()[0].stamp(),
        prod.files()[0].stamp(),
        "case 58: the stamp is that of the same file"
    );
    assert_ne!(
        dotted.files()[0],
        prod.files()[0],
        "case 58: the two values have different paths"
    );
}

#[test]
fn case_59_the_system_decides_what_a_text_names() {
    // The test asks the volume once whether it ignores upper and lower case.
    let probe = Case::with_space();
    file(&probe.s("Pero/a.yaml"));
    let folds = std::fs::metadata(probe.s("pero")).is_ok();
    drop(probe);

    // (a) A folder `Pero` in the space folder.
    let case = Case::with_space();
    file(&case.s("Pero/a.yaml"));
    let scan = case.scan("case 59 (a)");
    if folds {
        assert_sources("case 59 (a), folds", &scan, &[case.space()]);
        assert_files("case 59 (a), folds", &scan, &[case.s("pero/a.yaml")]);
    } else {
        assert_nothing_found("case 59 (a), keeps case", &scan);
    }

    // (b) A folder `PERO` in a subfolder.
    let case = Case::with_space();
    file(&case.s("billing/PERO/a.yaml"));
    let scan = case.scan("case 59 (b)");
    if folds {
        assert_sources("case 59 (b), folds", &scan, &[case.s("billing")]);
        assert_files(
            "case 59 (b), folds",
            &scan,
            &[case.s("billing/pero/a.yaml")],
        );
    } else {
        assert_nothing_found("case 59 (b), keeps case", &scan);
    }

    // (c) A space folder that is asked for in other letters.
    let case = Case::bare();
    file(&case.at("Prod/pero/a.yaml"));
    let asked = case.at("prod");
    let result = scan_space(&asked);
    if folds {
        let scan = scanned("case 59 (c), folds", result);
        assert_sources("case 59 (c), folds", &scan, std::slice::from_ref(&asked));
        assert_files(
            "case 59 (c), folds",
            &scan,
            &[format!("{asked}/pero/a.yaml")],
        );
    } else {
        assert_missing("case 59 (c), keeps case", result, &asked);
    }

    // (d) On every volume: a name of the listing keeps its letters.
    let case = Case::with_space();
    file(&case.s("Billing/pero/Export.YAML"));
    let scan = case.scan("case 59 (d)");
    assert_sources("case 59 (d)", &scan, &[case.s("Billing")]);
    assert_files("case 59 (d)", &scan, &[case.s("Billing/pero/Export.YAML")]);
}

#[test]
fn case_60_the_example_of_the_specification() {
    // The tree of section 7, below `<t>` in the place of `/srv/pero` and of `/home`.
    let case = Case::bare();
    let prod = case.at("spaces/prod");
    let export = b"format: 1\nname: portal-export\n";
    assert_eq!(export.len(), 30);
    file_with(&format!("{prod}/billing/pero/export.yml"), export);
    file(&format!("{prod}/billing/pero/invoices.yaml"));
    file(&format!("{prod}/billing/pero/README.md"));
    file(&format!("{prod}/billing/pero/.export.yml.swp"));
    file(&format!("{prod}/billing/pero/schemas/result.yaml"));
    dir(&format!("{prod}/billing/app"));
    file(&format!("{prod}/crm/pero/sync.yaml"));
    dir(&format!("{prod}/.git"));
    dir(&format!("{prod}/docs"));
    // `<t>/removed` does not exist.
    link(&format!("{prod}/old"), &case.at("removed"));
    dir(&case.at("apps/hooks"));
    dir(&case.at("apps/tasks/portal"));
    dir(&case.at("anna/tasks/portal"));
    let apps_of_prod = [case.at("apps")];
    let apps_of_anna = [case.at("anna"), case.at("apps")];

    let scan = scanned("case 60", scan_space(&prod));
    assert_sources(
        "case 60",
        &scan,
        &[format!("{prod}/billing"), format!("{prod}/crm")],
    );
    assert_files(
        "case 60",
        &scan,
        &[
            format!("{prod}/billing/pero/export.yml"),
            format!("{prod}/billing/pero/invoices.yaml"),
            format!("{prod}/crm/pero/sync.yaml"),
        ],
    );
    assert_roots(
        "case 60",
        &scan,
        &[
            format!("{prod}/billing"),
            format!("{prod}/billing"),
            format!("{prod}/crm"),
        ],
    );
    let first = &scan.files()[0];
    assert_eq!(first.stamp().size(), 30, "case 60: the size of the stamp");
    assert_bytes("case 60", first.read(262_144), export);
    assert_faults(
        "case 60",
        &scan,
        &[Fault::ReadOf(format!("{prod}/old"), ErrorKind::NotFound)],
    );
    assert!(
        scan.hides(&format!("{prod}/old/pero/legacy.yaml")),
        "case 60: a workflow below the fault is not removed"
    );
    assert!(
        !scan.hides(&format!("{prod}/crm/pero/gone.yaml")),
        "case 60: a workflow whose file is gone from a source that was read is removed"
    );

    // The working directories of a workflow from `billing`.
    let root = first.source_root();
    assert_gives(
        "case 60, tasks/portal in prod",
        resolve_workdir(Some("tasks/portal"), &apps_of_prod, Some(root)),
        &case.at("apps/tasks/portal"),
    );
    assert_gives(
        "case 60, tasks/portal in anna",
        resolve_workdir(Some("tasks/portal"), &apps_of_anna, Some(root)),
        &case.at("anna/tasks/portal"),
    );
    assert_gives(
        "case 60, hooks in anna",
        resolve_workdir(Some("hooks"), &apps_of_anna, Some(root)),
        &case.at("apps/hooks"),
    );
    assert_gives(
        "case 60, ./app",
        resolve_workdir(Some("./app"), &apps_of_anna, Some(root)),
        &format!("{prod}/billing/app"),
    );
    assert_gives(
        "case 60, no working directory in anna",
        resolve_workdir(None, &apps_of_anna, Some(root)),
        &case.at("anna"),
    );
    assert_not_found(
        "case 60, tasks/billing in anna",
        resolve_workdir(Some("tasks/billing"), &apps_of_anna, Some(root)),
        Some("tasks/billing"),
        &[case.at("anna/tasks/billing"), case.at("apps/tasks/billing")],
    );
    match resolve_workdir(Some("./app"), &apps_of_anna, None) {
        Err(WorkdirError::NoSourceRoot { workdir }) => assert_eq!(workdir, "./app"),
        other => panic!("case 60: expected WorkdirError::NoSourceRoot, got {other:?}"),
    }
}
