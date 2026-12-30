//! Cases 3 to 15: `workflow_check` (specification, CK1 to CK10, with SE1, SE4 and AP2).
//!
//! What these cases hold of a report: its layers; the keys of `commands` and their order;
//! whether an entry has a `workdir` and how it starts; which keys have findings and the order
//! of the keys; and that a message of the model names its value. They never compare a message
//! of the layers `environment` and `probe` with a text, never look at a whole `workdir`, and
//! never count the findings of layer 2 for one name or one command (F2). A finding of layer 1
//! is compared with what `pero_workflow::check_bytes` returns in the test for the same bytes.

use std::collections::BTreeMap;

use pero_api::stub::Seed;
use pero_contracts::api::{
    CheckLayer, CheckReport, DaemonStatus, DaemonStatusRequest, SecretNamesRequest,
    SecretNamesResponse, SpaceVarsRequest, SpaceVarsResponse, decode_response,
};

use crate::support::{
    ALICE, BASE_SPACES, BOB, CAROL, INHERIT_SPACES, ONE_LAYER, ROOT, THREE_LAYERS, TWO_LAYERS,
    assert_every_layer, assert_finding_names, assert_is, base, big, form, inherit, keys, l1,
    no_workflow, ok_json, pool, refusal, report_of, secret, show, space, space_body, start, step,
    step_of, steps, steps_are, var, without_workdir, workdir_of, workflow,
};
use crate::values::{
    FAULTS, INVALID, LISTS, N_POOL, N_SECRET, N_VAR, NEVER, NIGHTLY, NOZONE, UNREAD, YM2,
};

/// The three keys of `NIGHTLY`, in the order of CK2.
const NIGHTLY_KEYS: [&str; 3] = ["fetch", "load", "on_failure.0"];

/// The seed of the cases 13 and 15: the probe of `fetch` of `nightly-load` in `sandbox` ends
/// with the exit code 3.
fn fetch_fails() -> Seed {
    base().probe_exit(
        &space("sandbox"),
        &workflow("nightly-load"),
        &step("fetch"),
        3,
    )
}

/// Every entry of `commands` has a `workdir`.
#[track_caller]
fn assert_every_workdir(what: &str, report: &CheckReport) {
    assert_eq!(
        without_workdir(report),
        Vec::<String>::new(),
        "{what}: {report:?}"
    );
}

// ---------------------------------------------------------------------------------------
// Layer 1
// ---------------------------------------------------------------------------------------

#[test]
fn case_03_a_text_that_does_not_read_has_the_report_of_layer_1() {
    let started = start(base());
    let big = big();

    for text in [UNREAD, "", "x", big.as_str()] {
        let expected = l1(text);
        assert_eq!(expected.layers, ONE_LAYER);
        assert!(expected.commands.is_empty());

        let report = report_of("the check", &started.check(BOB, "sandbox", text, None));
        assert_eq!(report, expected);
        assert_eq!(report.layers, ONE_LAYER);
        assert!(report.commands.is_empty());
        assert_every_layer("the check", &report, CheckLayer::File);

        // The source root plays no part.
        let rooted = report_of(
            "the check with a source root",
            &started.check(BOB, "sandbox", text, Some(ROOT)),
        );
        assert_eq!(rooted, expected);
    }

    started.assert_unchanged();
}

#[test]
fn case_04_a_text_with_faults_has_every_finding_of_layer_1_in_its_order() {
    let started = start(base());

    let expected = l1(INVALID);
    // The premise of the value: the text reads, and validation finds more than one fault, each
    // about a step. So the case shows several findings with a step, passed on in their order.
    assert!(expected.findings.len() > 1, "{expected:?}");
    assert!(
        expected
            .findings
            .iter()
            .all(|finding| finding.step.is_some())
    );

    let report = report_of(
        "the check of INVALID",
        &started.check(BOB, "sandbox", INVALID, None),
    );
    assert_eq!(report, expected);

    started.assert_unchanged();
}

#[test]
fn case_05_the_cron_and_zone_faults_of_102_are_findings_of_layer_1() {
    let started = start(base());

    let report = report_of(
        "the check of NEVER",
        &started.check(BOB, "sandbox", NEVER, None),
    );
    assert_eq!(report, l1(NEVER));

    // The one text of these cases for which layer 1 looks at the time zone database of the
    // machine (GE6). The stub and `l1` look in the same process, so the case holds with and
    // without a database, and it compares the finding with no text.
    let report = report_of(
        "the check of NOZONE",
        &started.check(BOB, "sandbox", NOZONE, None),
    );
    assert_eq!(report, l1(NOZONE));

    started.assert_unchanged();
}

// ---------------------------------------------------------------------------------------
// Layers 2 and 3
// ---------------------------------------------------------------------------------------

#[test]
fn case_06_a_file_that_passes_has_three_layers_and_a_folder_for_every_command() {
    let started = start(base());

    let report = report_of(
        "the check of NIGHTLY",
        &started.check(BOB, "sandbox", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");
    assert_eq!(keys(&report), NIGHTLY_KEYS);
    for key in NIGHTLY_KEYS {
        // Present, and how it starts; never the whole path.
        let workdir = workdir_of(&report, key);
        assert!(
            workdir.is_some_and(|path| path.starts_with('/')),
            "the workdir of {key} is {workdir:?}"
        );
    }
    let load = workdir_of(&report, "load");
    assert!(
        load.is_some_and(|path| path.starts_with("/home/bob/portal/")),
        "the workdir of load is {load:?}"
    );

    // The same with a source root that ends with `/` characters.
    let report = report_of(
        "the check of NIGHTLY with a source root that ends with slashes",
        &started.check(BOB, "sandbox", NIGHTLY, Some("/home/bob/portal///")),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");
    let load = workdir_of(&report, "load");
    assert!(
        load.is_some_and(|path| path.starts_with("/home/bob/portal/")),
        "the workdir of load is {load:?}"
    );

    // The check accepted nothing.
    assert_is(
        "workflow_show after the check",
        &started.show(BOB, "sandbox", "nightly-load"),
        &no_workflow("nightly-load", "sandbox"),
    );
    started.assert_unchanged();
}

#[test]
fn case_07_the_report_does_not_depend_on_the_caller_or_on_an_accepted_workflow() {
    let started = start(base());

    let by_bob = started.check(BOB, "sandbox", YM2, None);
    let report = report_of("the check of YM2", &by_bob);
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");
    assert_eq!(keys(&report), ["report"]);
    assert!(workdir_of(&report, "report").is_some(), "{report:?}");

    // The same text against the same state of the space gives the same report (016, B26),
    // whoever asks.
    assert_is(
        "the check of YM2 by carol",
        &started.check(CAROL, "sandbox", YM2, None),
        &by_bob,
    );

    // A space that has no workflow of the name of the file: never `not_found`.
    let report = report_of(
        "the check of YM2 in system",
        &started.check(CAROL, "system", YM2, None),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");

    started.assert_unchanged();
}

#[test]
fn case_08_commands_are_the_steps_in_the_order_of_the_file_and_then_the_five_lists() {
    let started = start(base());

    let report = report_of(
        "the check of LISTS",
        &started.check(BOB, "sandbox", LISTS, None),
    );
    assert!(report.findings.is_empty(), "{report:?}");
    assert_eq!(
        keys(&report),
        [
            "zeta",
            "alpha",
            "on_success.0",
            "on_failure.0",
            "on_failure.1",
            "always.0",
            "notify_failed.0",
            "notify_recovered.0",
        ]
    );
    assert_every_workdir("the check of LISTS", &report);

    started.assert_unchanged();
}

#[test]
fn case_09_a_directory_under_the_source_without_a_source_root_is_a_finding_of_its_command() {
    let started = start(base());

    let report = report_of(
        "the check of NIGHTLY without a source root",
        &started.check(BOB, "sandbox", NIGHTLY, None),
    );
    assert_eq!(report.layers, TWO_LAYERS);
    assert_eq!(keys(&report), NIGHTLY_KEYS);
    assert_eq!(without_workdir(&report), ["load"]);
    assert!(!report.findings.is_empty());
    assert_every_layer("the check", &report, CheckLayer::Environment);
    assert_eq!(steps(&report), steps_are(&[Some("load")]));
    assert_finding_names("the check", &report, Some("load"), "./loader");
    started.assert_unchanged();

    // The apply of the same space, text and source root is refused with the first finding of
    // that report (016, B29).
    assert_is(
        "the apply of NIGHTLY without a source root",
        &started.apply(BOB, "sandbox", NIGHTLY, None, None),
        &refusal("the report of the check", &report),
    );
    started.assert_unchanged();
}

#[test]
fn case_10_findings_without_a_step_come_first_and_then_those_of_the_commands() {
    let started = start(base());

    let first = started.check(BOB, "sandbox", FAULTS, Some(ROOT));
    let report = report_of("the check of FAULTS", &first);
    assert_eq!(report.layers, TWO_LAYERS);
    assert_eq!(keys(&report), ["clean", "fetch", "on_failure.0"]);
    assert_every_workdir("the check of FAULTS", &report);
    assert_every_layer("the check of FAULTS", &report, CheckLayer::Environment);
    // Which keys have findings, and the order of the keys. Nothing is about `clean`, and how
    // many findings one command has is not looked at.
    let expected_steps = steps_are(&[None, Some("fetch"), Some("on_failure.0")]);
    assert_eq!(steps(&report), expected_steps);
    assert_finding_names("the check of FAULTS", &report, None, "REGION");
    assert_finding_names("the check of FAULTS", &report, Some("fetch"), "GHOST_KEY");
    assert_finding_names("the check of FAULTS", &report, Some("fetch"), "gpu");
    assert_finding_names(
        "the check of FAULTS",
        &report,
        Some("on_failure.0"),
        "OTHER_KEY",
    );

    // The same request against the same state gives the same bytes (016, B26).
    assert_is(
        "the same check again",
        &started.check(BOB, "sandbox", FAULTS, Some(ROOT)),
        &first,
    );

    // Without a source root, the directory of `fetch` has no folder.
    let report = report_of(
        "the check of FAULTS without a source root",
        &started.check(BOB, "sandbox", FAULTS, None),
    );
    assert_eq!(without_workdir(&report), ["fetch"]);
    assert_eq!(steps(&report), expected_steps);

    started.assert_unchanged();
}

/// The report of a text that names one name: without a finding and with three layers when the
/// space has the name; otherwise with two layers and findings of the layer `environment`, each
/// with this step, one of which names the name.
#[track_caller]
fn assert_judged(what: &str, report: &CheckReport, has: bool, key: Option<&str>, name: &str) {
    if has {
        assert!(report.findings.is_empty(), "{what}: {report:?}");
        assert_eq!(report.layers, THREE_LAYERS, "{what}");
    } else {
        assert!(!report.findings.is_empty(), "{what}: {report:?}");
        assert_eq!(report.layers, TWO_LAYERS, "{what}");
        assert_every_layer(what, report, CheckLayer::Environment);
        for finding in &report.findings {
            assert_eq!(step_of(finding).as_deref(), key, "{what}: {finding:?}");
        }
        assert_finding_names(what, report, key, name);
    }
}

/// Case 11 for one seed. The result says, for every name and every space that was tried,
/// whether layer 2 accepted the name: that is, whether the command of 154 answered it for the
/// space, which the check was then held to.
fn judge_names(
    seed: Seed,
    spaces: &[&'static str],
) -> BTreeMap<(&'static str, &'static str), bool> {
    let started = start(seed);
    let mut accepted = BTreeMap::new();

    let answer = started.call(CAROL, "daemon_status", "{}");
    assert_eq!(answer.0, 200, "{}", show(&answer));
    let status: DaemonStatus = match decode_response::<DaemonStatusRequest>(answer.0, &answer.1) {
        Ok(status) => status,
        Err(error) => panic!("the answer is no status of the daemon: {error}"),
    };

    for &name in spaces {
        let answer = started.call(CAROL, "secret_names", &space_body(name));
        assert_eq!(answer.0, 200, "{}", show(&answer));
        let secrets: SecretNamesResponse =
            match decode_response::<SecretNamesRequest>(answer.0, &answer.1) {
                Ok(secrets) => secrets,
                Err(error) => panic!("the answer is no list of secrets: {error}"),
            };
        let answer = started.call(CAROL, "space_vars", &space_body(name));
        assert_eq!(answer.0, 200, "{}", show(&answer));
        let vars: SpaceVarsResponse = match decode_response::<SpaceVarsRequest>(answer.0, &answer.1)
        {
            Ok(vars) => vars,
            Err(error) => panic!("the answer is no list of variables: {error}"),
        };
        let Some(entry) = status
            .spaces
            .iter()
            .find(|entry| entry.space == space(name))
        else {
            panic!("daemon_status has no space {name}");
        };

        for v in ["PORTAL_API_URL", "BUCKET", "NOTE", "REGION", "GHOST"] {
            let has = vars.vars.contains_key(&var(v));
            let text = format!("{}{v}{}", N_VAR.0, N_VAR.1);
            let what = format!("the check of the variable {v} in {name}");
            let report = report_of(&what, &started.check(CAROL, name, &text, None));
            assert_judged(&what, &report, has, None, v);
            accepted.insert((v, name), has);
        }
        for s in [
            "PORTAL_TOKEN",
            "S3_KEY",
            "REPORT_KEY",
            "DB_PASSWORD",
            "DEV_TOKEN",
            "GHOST_KEY",
        ] {
            let has = secrets.secrets.contains(&secret(s));
            let text = format!("{}{s}{}", N_SECRET.0, N_SECRET.1);
            let what = format!("the check of the secret {s} in {name}");
            let report = report_of(&what, &started.check(CAROL, name, &text, None));
            assert_judged(&what, &report, has, Some("only"), s);
            accepted.insert((s, name), has);
        }
        for p in ["browsers", "db", "gpu", "ghost"] {
            let has = entry.pools.contains_key(&pool(p));
            let text = format!("{}{p}{}", N_POOL.0, N_POOL.1);
            let what = format!("the check of the pool {p} in {name}");
            let report = report_of(&what, &started.check(CAROL, name, &text, None));
            assert_judged(&what, &report, has, Some("only"), p);
            accepted.insert((p, name), has);
        }
    }

    started.assert_unchanged();
    accepted
}

#[test]
fn case_11_layer_2_accepts_the_names_that_the_commands_of_154_show() {
    // The rule that relates the answers: the names that layer 2 accepts are the names that
    // `space_vars`, `secret_names` and `daemon_status` answer for the space (016, B37, B42 and
    // B43). So that the case cannot pass on empty answers, some results are asserted by name.
    let judged = judge_names(base(), &BASE_SPACES);
    assert_eq!(judged.len(), BASE_SPACES.len() * 15);
    for (name, space_name, has) in [
        ("NOTE", "sandbox", true),
        ("NOTE", "team", false),
        ("PORTAL_API_URL", "sandbox", true),
        ("PORTAL_API_URL", "archive", false),
        ("REPORT_KEY", "sandbox", true),
        ("REPORT_KEY", "team", false),
        ("PORTAL_TOKEN", "sandbox", true),
        ("db", "sandbox", true),
        ("db", "archive", false),
    ] {
        assert_eq!(
            judged.get(&(name, space_name)),
            Some(&has),
            "BASE: {name} in {space_name}"
        );
    }

    let judged = judge_names(inherit(), &INHERIT_SPACES);
    assert_eq!(judged.len(), INHERIT_SPACES.len() * 15);
    for (name, space_name, has) in [
        ("gpu", "other", true),
        ("gpu", "dev", true),
        ("browsers", "lab", true),
        ("browsers", "other", false),
        ("DEV_TOKEN", "dev", true),
        ("DEV_TOKEN", "lab", false),
        ("DB_PASSWORD", "lab", true),
        ("DB_PASSWORD", "other", false),
        ("REGION", "other", true),
    ] {
        assert_eq!(
            judged.get(&(name, space_name)),
            Some(&has),
            "INHERIT: {name} in {space_name}"
        );
    }
}

#[test]
fn case_12_the_check_works_alike_in_a_folder_managed_space() {
    let started = start(base());

    let report = report_of(
        "the check of YM2 in team",
        &started.check(ALICE, "team", YM2, None),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");

    let report = report_of(
        "the check of UNREAD in team",
        &started.check(ALICE, "team", UNREAD, None),
    );
    assert_eq!(report, l1(UNREAD));

    // `archive` has none of the names of the file.
    let report = report_of(
        "the check of NIGHTLY in archive",
        &started.check(BOB, "archive", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, TWO_LAYERS);
    assert_eq!(
        steps(&report),
        steps_are(&[None, Some("fetch"), Some("load")])
    );

    started.assert_unchanged();
}

// ---------------------------------------------------------------------------------------
// Probes
// ---------------------------------------------------------------------------------------

#[test]
fn case_13_a_probe_that_fails_is_one_finding_of_its_step_and_refuses_no_apply() {
    // `Stub::new` accepts the code although `BASE` has no record of `nightly-load`, and so no
    // file of it with that step (SE4): `start` fails when it does not.
    let started = start(fetch_fails());

    let report = report_of(
        "the check of NIGHTLY",
        &started.check(BOB, "sandbox", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert_eq!(report.findings.len(), 1, "{report:?}");
    let finding = &report.findings[0];
    assert_eq!(finding.layer, CheckLayer::Probe);
    assert_eq!(step_of(finding).as_deref(), Some("fetch"));
    // What the message says beyond its step is 220's: the form and nothing else.
    assert!(form(&finding.message), "{finding:?}");
    assert_eq!(keys(&report), NIGHTLY_KEYS);
    assert_every_workdir("the check of NIGHTLY", &report);
    started.assert_unchanged();

    // A probe never refuses an apply (AP2).
    let answer = started.apply(BOB, "sandbox", NIGHTLY, Some(ROOT), None);
    let applied = ok_json("the apply of NIGHTLY", &answer);
    assert_eq!(applied["outcome"], "created", "{}", show(&answer));
}

#[test]
fn case_14_every_probe_is_looked_at_and_a_later_code_takes_the_place_of_an_earlier_one() {
    let (sandbox, nightly) = (space("sandbox"), workflow("nightly-load"));
    let (fetch, load) = (step("fetch"), step("load"));

    // Two probes fail: `load` needs `fetch`, and its probe is looked at all the same.
    let started = start(
        base()
            .probe_exit(&sandbox, &nightly, &fetch, 3)
            .probe_exit(&sandbox, &nightly, &load, 1),
    );
    let report = report_of(
        "the check of NIGHTLY with two probes that fail",
        &started.check(BOB, "sandbox", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert_every_layer("the check", &report, CheckLayer::Probe);
    let found: Vec<Option<String>> = report.findings.iter().map(step_of).collect();
    assert_eq!(found, steps_are(&[Some("fetch"), Some("load")]));
    started.assert_unchanged();

    // A later call with the same three takes the place of the earlier one, and 0 passes.
    let started = start(
        base()
            .probe_exit(&sandbox, &nightly, &fetch, 3)
            .probe_exit(&sandbox, &nightly, &fetch, 0),
    );
    let report = report_of(
        "the check of NIGHTLY with a code 0",
        &started.check(BOB, "sandbox", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");
    started.assert_unchanged();

    // As values (SE1): the code is kept as given, and a code 0 is a value.
    let zero = base().probe_exit(&sandbox, &nightly, &fetch, 0);
    let three = base().probe_exit(&sandbox, &nightly, &fetch, 3);
    assert!(three.clone().probe_exit(&sandbox, &nightly, &fetch, 0) == zero);
    assert!(zero != base());
    assert!(zero != three);
}

#[test]
fn case_15_no_probe_is_looked_at_when_an_earlier_layer_has_a_finding() {
    let started = start(fetch_fails());

    let report = report_of(
        "the check of NIGHTLY without a source root",
        &started.check(BOB, "sandbox", NIGHTLY, None),
    );
    assert_eq!(report.layers, TWO_LAYERS);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.layer != CheckLayer::Probe),
        "{report:?}"
    );

    let report = report_of(
        "the check of UNREAD",
        &started.check(BOB, "sandbox", UNREAD, None),
    );
    assert_eq!(report, l1(UNREAD));

    started.assert_unchanged();
}
