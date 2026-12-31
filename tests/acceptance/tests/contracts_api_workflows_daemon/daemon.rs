//! Cases 133 to 138: the daemon answers (specification, M1 to M5).

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::api::{
    AccessLevel, CheckLayer, DaemonReloadResponse, DaemonStatus, ManagedBy, ReloadOutcome,
    ReloadedFile, SecretNamesResponse, SpaceStatus, SpaceVarsResponse, StepLoad, daemon_version,
};
use pero_contracts::workflow::PoolName;

use crate::examples::{EX22_1, EX22_2, EX23_1, EX23_2, EX24};
use crate::support::{
    elements, ex22_empty, ex24_secrets, ex24_vars, finding, pool, read, rejected, reloaded, sp,
    space_status, value, value_of, wn, written, written_pretty,
};

#[test]
fn case_133_the_modes_and_the_outcomes_of_a_reload_have_their_texts() {
    for (mode, text) in [(ManagedBy::Folder, "folder"), (ManagedBy::Api, "api")] {
        assert_eq!(mode.as_str(), text);
        assert_eq!(mode.to_string(), text);
        assert_eq!(value_of(&mode), serde_json::Value::from(text));
        assert_eq!(read::<ManagedBy>(&format!("\"{text}\"")), mode);
    }

    let outcomes = [
        (ReloadOutcome::Accepted, "accepted"),
        (ReloadOutcome::Rejected, "rejected"),
        (ReloadOutcome::Removed, "removed"),
    ];
    for (outcome, text) in outcomes {
        assert_eq!(outcome.as_str(), text);
        assert_eq!(outcome.to_string(), text);
        assert_eq!(value_of(&outcome), serde_json::Value::from(text));
        assert_eq!(read::<ReloadOutcome>(&format!("\"{text}\"")), outcome);
    }

    rejected::<ManagedBy>(r#""Folder""#);
    rejected::<ManagedBy>(r#""git""#);
    rejected::<ReloadOutcome>(r#""unchanged""#);
    rejected::<ReloadOutcome>("null");
}

#[test]
fn case_134_the_status_holds_its_spaces_in_the_order_of_their_names() {
    let load = StepLoad {
        limit: 8,
        running: 3,
        waiting: 2,
    };
    let mut second = space_status("team");
    second.level = AccessLevel::Member;
    let list = vec![
        second.clone(),
        space_status("a_b"),
        space_status("9"),
        space_status("a-b"),
        space_status("team"),
        space_status("10"),
        space_status("a0"),
    ];

    let status = DaemonStatus::new("0.1.0", load, list);

    assert_eq!(status.version, "0.1.0");
    assert_eq!(status.steps, load);
    let names: Vec<&str> = status
        .spaces
        .iter()
        .map(|space| space.space.as_str())
        .collect();
    assert_eq!(names, ["10", "9", "a-b", "a0", "a_b", "team", "team"]);

    // The two entries of `team` keep the order they were given in, although `Reader` is
    // the lower level: nothing but the name is compared.
    assert_eq!(status.spaces[5].level, AccessLevel::Member);
    assert_eq!(status.spaces[6].level, AccessLevel::Reader);
    assert_eq!(status.spaces[5], second);
    assert_eq!(status.spaces[6], space_status("team"));
    assert_eq!(status.spaces[0], space_status("10"));

    // Two entries of one name that differ in every other member keep the order they were
    // given in, whichever it is: no other member breaks the tie, in either direction.
    let mut other = space_status("team");
    other.level = AccessLevel::Administrator;
    other.managed_by = ManagedBy::Api;
    other.parent = Some(sp("system"));
    other.timezone = "Europe/Kyiv".to_string();
    other.schedules_on = false;
    other.pools = BTreeMap::from([(pool("browsers"), load)]);
    let plain = space_status("team");
    for pair in [[plain.clone(), other.clone()], [other, plain]] {
        let status = DaemonStatus::new("0.1.0", load, pair.to_vec());
        assert_eq!(status.spaces, pair);
    }

    // The version is the text that was given, also the empty text.
    let empty = DaemonStatus::new(String::new(), load, vec![]);
    assert_eq!(empty.version, "");
    assert_eq!(empty.steps, load);
    assert!(empty.spaces.is_empty());
}

#[test]
fn case_135_the_version_is_read_from_a_body_without_the_rest() {
    let first: DaemonStatus = read(EX22_1);
    let body = serde_json::to_vec(&first).unwrap();
    assert_eq!(daemon_version(&body), Some("0.1.0".to_string()));

    // Every other member is passed over, whatever its name and its value.
    assert_eq!(
        daemon_version(br#"{"version":"0.2.0","later":{"a":[1,2]},"spaces":7}"#),
        Some("0.2.0".to_string())
    );
    assert_eq!(
        daemon_version(br#" {"x":null,"version":""} "#),
        Some(String::new())
    );
    let nested = format!(
        r#"{{"version":"1","x":{}{}}}"#,
        "[".repeat(100),
        "]".repeat(100)
    );
    assert_eq!(daemon_version(nested.as_bytes()), Some("1".to_string()));

    // Only a member of the object itself counts.
    assert_eq!(
        daemon_version(br#"{"later":{"version":"9"},"version":"0.3.0"}"#),
        Some("0.3.0".to_string())
    );

    // For every status, the version is the one of the value.
    for version in ["", "0.1.0", "1.2.3-rc.1+build \"7\"", "é\n"] {
        let status = DaemonStatus::new(version, first.steps, first.spaces.clone());
        let body = serde_json::to_vec(&status).unwrap();
        assert_eq!(daemon_version(&body), Some(version.to_string()));
    }
    let body = serde_json::to_vec(&ex22_empty()).unwrap();
    assert_eq!(body, EX22_2.as_bytes());
    assert_eq!(daemon_version(&body), Some("0.1.0".to_string()));
}

#[test]
fn case_136_a_body_that_names_no_version_gives_none() {
    let deep = "[".repeat(10_000);
    let bodies: [&[u8]; 21] = [
        b"",
        b"{}",
        b"[]",
        b"null",
        br#"{"version":1}"#,
        br#"{"version":null}"#,
        br#"{"Version":"0.1.0"}"#,
        br#"{"version":"0.1.0","version":"0.2.0"}"#,
        br#"{"version":"0.1.0"} x"#,
        br#"{"version":"0.1.0""#,
        br#"{"error":{"code":"internal","message":"x"}}"#,
        br#"["version","0.1.0"]"#,
        // What a reader derived for a struct with the one member `version` would take as
        // that struct: a list is not an object.
        br#"["0.1.0"]"#,
        b"[1]",
        br#""0.1.0""#,
        br#"{"version":["0.1.0"]}"#,
        br#"{"version":{"version":"0.1.0"}}"#,
        br#"{"later":{"version":"9"}}"#,
        b"\xFF",
        deep.as_bytes(),
        &[0u8; 64],
    ];
    for body in bodies {
        assert_eq!(
            daemon_version(body),
            None,
            "{:?}",
            String::from_utf8_lossy(&body[..body.len().min(80)])
        );
    }
}

/// An entry of the second list of case 137: no finding.
fn entry(
    space: &str,
    file: &str,
    workflow: Option<&str>,
    outcome: ReloadOutcome,
    version: Option<u32>,
) -> ReloadedFile {
    ReloadedFile {
        space: sp(space),
        file: Some(file.to_string()),
        workflow: workflow.map(wn),
        outcome,
        version,
        findings: vec![],
    }
}

#[test]
fn case_137_a_reload_answer_is_ordered_by_space_and_then_by_file() {
    let list = vec![
        reloaded("b", "/a", 1),
        reloaded("a", "/z/b.yaml", 6),
        reloaded("a", "/z/B.yaml", 3),
        reloaded("a", "/z/a/b.yaml", 4),
        reloaded("a", "/z/a.yaml", 5),
        reloaded("a", "/z/b.yaml", 2),
        reloaded("a", "/z/a-b.yaml", 7),
    ];

    let answer = DaemonReloadResponse::new(list);

    // The space comes before the file; the files are compared byte by byte and not as
    // paths; the two entries of `/z/b.yaml` keep the order they were given in, the version
    // 6 before the version 2.
    let keys: Vec<(&str, &str, Option<u32>)> = answer
        .files
        .iter()
        .map(|file| {
            (
                file.space.as_str(),
                file.file.as_deref().unwrap_or(""),
                file.version,
            )
        })
        .collect();
    assert_eq!(
        keys,
        [
            ("a", "/z/B.yaml", Some(3)),
            ("a", "/z/a-b.yaml", Some(7)),
            ("a", "/z/a.yaml", Some(5)),
            ("a", "/z/a/b.yaml", Some(4)),
            ("a", "/z/b.yaml", Some(6)),
            ("a", "/z/b.yaml", Some(2)),
            ("b", "/a", Some(1)),
        ]
    );
    assert_eq!(answer.files[0], reloaded("a", "/z/B.yaml", 3));

    // The workflow, the outcome and the version play no part, and every entry is held as it
    // was given.
    let alpha = entry(
        "a",
        "/z/b.yaml",
        Some("alpha"),
        ReloadOutcome::Accepted,
        Some(1),
    );
    let zeta = entry(
        "a",
        "/z/a.yaml",
        Some("zeta"),
        ReloadOutcome::Removed,
        Some(9),
    );
    let other_space = entry("b", "/a.yaml", None, ReloadOutcome::Rejected, None);
    let last = entry("a", "/z/c.yaml", None, ReloadOutcome::Rejected, None);

    let answer = DaemonReloadResponse::new(vec![
        alpha.clone(),
        zeta.clone(),
        other_space.clone(),
        last.clone(),
    ]);

    assert_eq!(answer.files, [zeta, alpha, last, other_space]);
    assert_eq!(answer.files[0].workflow, Some(wn("zeta")));
    assert_eq!(answer.files[0].outcome, ReloadOutcome::Removed);
    assert_eq!(answer.files[0].version, Some(9));
    assert_eq!(answer.files[2].workflow, None);
    assert_eq!(answer.files[2].file.as_deref(), Some("/z/c.yaml"));
}

/// The two pools of `team`, which `sandbox` inherits.
fn pools_of_team() -> BTreeMap<PoolName, StepLoad> {
    let mut pools = BTreeMap::new();
    pools.insert(
        pool("db"),
        StepLoad {
            limit: 4,
            running: 0,
            waiting: 0,
        },
    );
    pools.insert(
        pool("browsers"),
        StepLoad {
            limit: 2,
            running: 2,
            waiting: 1,
        },
    );
    pools
}

#[test]
fn case_138_the_daemon_answers_of_the_examples_are_written_as_shown() {
    // Ex22. The spaces are read from the text, and built from their members.
    let read_spaces: Vec<SpaceStatus> = elements(EX22_1, "spaces");
    let archive = SpaceStatus {
        space: sp("archive"),
        level: AccessLevel::Member,
        managed_by: ManagedBy::Folder,
        parent: None,
        timezone: "UTC".to_string(),
        schedules_on: true,
        pools: BTreeMap::new(),
    };
    let sandbox = SpaceStatus {
        space: sp("sandbox"),
        level: AccessLevel::Member,
        managed_by: ManagedBy::Api,
        parent: Some(sp("team")),
        timezone: "Europe/Warsaw".to_string(),
        schedules_on: false,
        pools: pools_of_team(),
    };
    let team = SpaceStatus {
        space: sp("team"),
        level: AccessLevel::Reader,
        managed_by: ManagedBy::Folder,
        parent: None,
        timezone: "Europe/Warsaw".to_string(),
        schedules_on: true,
        pools: pools_of_team(),
    };
    assert_eq!(
        read_spaces,
        [archive.clone(), sandbox.clone(), team.clone()]
    );

    let load = StepLoad {
        limit: 8,
        running: 3,
        waiting: 2,
    };
    let first = DaemonStatus::new(
        "0.1.0",
        load,
        vec![
            read_spaces[2].clone(),
            read_spaces[1].clone(),
            read_spaces[0].clone(),
        ],
    );
    assert_eq!(written_pretty(&first), EX22_1);
    assert_eq!(read::<DaemonStatus>(EX22_1), first);
    assert_eq!(first.spaces, [archive, sandbox, team]);

    let text = value(EX22_1);
    assert!(text["spaces"][0].get("parent").is_none());
    assert_eq!(text["spaces"][1]["parent"], "team");
    assert!(text["spaces"][2].get("parent").is_none());
    assert!(EX22_1.contains(r#""pools": {}"#));
    // `sandbox` has no pool of its own and lists both pools that it inherits from `team`,
    // with the same numbers, `browsers` before `db`.
    assert_eq!(first.spaces[1].pools, first.spaces[2].pools);
    let names: Vec<&str> = first.spaces[1].pools.keys().map(PoolName::as_str).collect();
    assert_eq!(names, ["browsers", "db"]);

    let second = ex22_empty();
    assert_eq!(written(&second), EX22_2);
    assert_eq!(read::<DaemonStatus>(EX22_2), second);
    assert_eq!(second.steps.limit, 8);
    assert_eq!((second.steps.running, second.steps.waiting), (0, 0));

    // Ex23. The files are read from the text, and built from their members.
    let read_files: Vec<ReloadedFile> = elements(EX23_1, "files");
    let old_export = ReloadedFile {
        space: sp("archive"),
        file: Some("/srv/pero/spaces/archive/pero/old-export.yaml".to_string()),
        workflow: Some(wn("old-export")),
        outcome: ReloadOutcome::Removed,
        version: Some(4),
        findings: vec![],
    };
    let invoices = ReloadedFile {
        space: sp("team"),
        file: Some("/srv/pero/spaces/team/billing/pero/invoices.yaml".to_string()),
        workflow: None,
        outcome: ReloadOutcome::Rejected,
        version: None,
        findings: vec![finding(
            CheckLayer::File,
            None,
            "line 4, column 5: unknown field timout",
        )],
    };
    let nightly = ReloadedFile {
        space: sp("team"),
        file: Some("/srv/pero/spaces/team/portal/pero/nightly.yaml".to_string()),
        workflow: Some(wn("nightly")),
        outcome: ReloadOutcome::Rejected,
        version: Some(2),
        findings: vec![finding(
            CheckLayer::Environment,
            Some("scrape"),
            "the pool gpu is not defined in the space team",
        )],
    };
    let portal_export = ReloadedFile {
        space: sp("team"),
        file: Some("/srv/pero/spaces/team/portal/pero/portal-export.yaml".to_string()),
        workflow: Some(wn("portal-export")),
        outcome: ReloadOutcome::Accepted,
        version: Some(8),
        findings: vec![],
    };
    let expected = [
        old_export.clone(),
        invoices.clone(),
        nightly.clone(),
        portal_export.clone(),
    ];
    assert_eq!(read_files, expected);

    let first = DaemonReloadResponse::new(vec![
        read_files[3].clone(),
        read_files[1].clone(),
        read_files[2].clone(),
        read_files[0].clone(),
    ]);
    assert_eq!(written_pretty(&first), EX23_1);
    assert_eq!(read::<DaemonReloadResponse>(EX23_1), first);
    assert_eq!(first.files, expected);
    assert_eq!(
        written_pretty(&DaemonReloadResponse::new(vec![
            portal_export,
            invoices,
            nightly,
            old_export
        ])),
        EX23_1
    );

    let text = value(EX23_1);
    assert!(text["files"][1].get("workflow").is_none());
    assert!(text["files"][1].get("version").is_none());
    assert_eq!(text["files"][2]["workflow"], "nightly");
    assert_eq!(text["files"][2]["version"], 2);
    assert_eq!(text["files"][2]["findings"][0]["step"], "scrape");
    assert_eq!(text["files"][0]["findings"], value("[]"));
    assert_eq!(text["files"][3]["findings"], value("[]"));

    let second = DaemonReloadResponse::new(vec![]);
    assert_eq!(written(&second), EX23_2);
    assert_eq!(read::<DaemonReloadResponse>(EX23_2), second);

    // Ex24. A set and a map are written in the order of the names.
    let secrets = ex24_secrets();
    assert_eq!(written(&secrets), EX24[0]);
    assert_eq!(read::<SecretNamesResponse>(EX24[0]), secrets);
    assert!(EX24[0].contains(r#"["PORTAL_TOKEN","S3_KEY"]"#));

    let no_secrets = SecretNamesResponse {
        space: sp("team"),
        secrets: BTreeSet::new(),
    };
    assert_eq!(written(&no_secrets), EX24[1]);
    assert_eq!(read::<SecretNamesResponse>(EX24[1]), no_secrets);
    assert!(EX24[1].contains(r#""secrets":[]"#));

    let vars = ex24_vars();
    assert_eq!(written(&vars), EX24[2]);
    assert_eq!(read::<SpaceVarsResponse>(EX24[2]), vars);
    let bucket = EX24[2].find("BUCKET");
    let url = EX24[2].find("PORTAL_API_URL");
    assert!(bucket.is_some() && bucket < url);

    let no_vars = SpaceVarsResponse {
        space: sp("team"),
        vars: BTreeMap::new(),
    };
    assert_eq!(written(&no_vars), EX24[3]);
    assert_eq!(read::<SpaceVarsResponse>(EX24[3]), no_vars);
    assert!(EX24[3].contains(r#""vars":{}"#));
}
