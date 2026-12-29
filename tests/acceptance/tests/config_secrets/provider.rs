//! Cases 51 to 61: the provider: the files of a space, the inheritance from the parent,
//! names that are defined nowhere, reading at every use, and the secrets of a default
//! notification (specification, P1 to P9, F1, D19 to D22, section 7).

use std::io::ErrorKind;

use pero_config::{EnvFileSecrets, SecretLineError, SecretProvider, SecretValue, SecretsError};

use crate::support::{
    assert_gives, assert_names, assert_not_defined, assert_unknown_space, case_folder, chain,
    exposed, family, fetch_of, names_of, ready, rename, secret, set_mode, space, tree, write,
};

/// The three names of `PROD_ENV`.
const OF_PROD: [&str; 3] = ["PORTAL_TOKEN", "S3_KEY", "SLACK_TOKEN"];

#[test]
fn case_51_a_space_offers_the_names_of_its_own_file_and_of_the_file_of_its_parent() {
    let case = family();

    assert_names("case 51, prod", case.names("prod"), &OF_PROD);
    assert_names(
        "case 51, dev",
        case.names("dev"),
        &["DEV_ONLY", "PORTAL_TOKEN", "S3_KEY", "SLACK_TOKEN"],
    );
    assert_names("case 51, bare", case.names("bare"), &OF_PROD);
    assert_names("case 51, lone", case.names("lone"), &[]);
    assert_unknown_space("case 51, nope", case.names("nope"), "nope");
    assert_unknown_space("case 51, system", case.names("system"), "system");
}

#[test]
fn case_52_fetch_gives_the_asked_names_with_the_own_value_first() {
    let case = family();

    assert_gives(
        "case 52, one name of prod",
        case.fetch("prod", &["PORTAL_TOKEN"]),
        &[("PORTAL_TOKEN", "made-up-portal")],
    );
    assert_gives(
        "case 52, two names of prod",
        case.fetch("prod", &["S3_KEY", "PORTAL_TOKEN"]),
        &[("PORTAL_TOKEN", "made-up-portal"), ("S3_KEY", "made-up s3")],
    );
    assert_gives(
        "case 52, the own value of dev",
        case.fetch("dev", &["S3_KEY"]),
        &[("S3_KEY", "made-up-test-s3")],
    );
    assert_gives(
        "case 52, own and inherited values of dev",
        case.fetch("dev", &["PORTAL_TOKEN", "S3_KEY", "DEV_ONLY"]),
        &[
            ("DEV_ONLY", "made-up-dev"),
            ("PORTAL_TOKEN", "made-up-portal"),
            ("S3_KEY", "made-up-test-s3"),
        ],
    );
    assert_gives(
        "case 52, the inherited value of bare",
        case.fetch("bare", &["S3_KEY"]),
        &[("S3_KEY", "made-up s3")],
    );
    assert_gives(
        "case 52, a name that is asked for three times",
        case.fetch("prod", &["S3_KEY", "S3_KEY", "S3_KEY"]),
        &[("S3_KEY", "made-up s3")],
    );
    // A call without names looks at nothing, not even at whether the space exists.
    for x in ["prod", "lone", "nope"] {
        assert_gives(
            &format!("case 52, no names for {x}"),
            case.fetch(x, &[]),
            &[],
        );
    }
}

#[test]
fn case_53_a_name_that_no_file_of_the_space_defines_fails_the_whole_call() {
    let case = family();

    // A child gives nothing to its parent.
    assert_not_defined(
        "case 53, a name of the child asked of the parent",
        case.fetch("prod", &["DEV_ONLY"]),
        "prod",
        &["DEV_ONLY"],
    );
    // Each missing name once, in the byte order of the names and not in the order of the
    // request (design review 1, finding 8).
    assert_not_defined(
        "case 53, two missing names, one of them twice",
        case.fetch("prod", &["ZED", "PORTAL_TOKEN", "ABSENT", "ZED"]),
        "prod",
        &["ABSENT", "ZED"],
    );
    let third = case.fetch("dev", &["DEV_ONLY", "NOWHERE"]);
    let text = match &third {
        Err(error) => chain(error),
        Ok(_) => String::new(),
    };
    assert_not_defined("case 53, one of two", third, "dev", &["NOWHERE"]);
    // A child gives nothing to another child.
    assert_not_defined(
        "case 53, a name of one child asked of another",
        case.fetch("bare", &["DEV_ONLY"]),
        "bare",
        &["DEV_ONLY"],
    );
    assert_not_defined(
        "case 53, a space without a file",
        case.fetch("lone", &["PORTAL_TOKEN"]),
        "lone",
        &["PORTAL_TOKEN"],
    );
    assert_not_defined(
        "case 53, a name that only starts like one",
        case.fetch("prod", &["PORTAL_TOKEN_"]),
        "prod",
        &["PORTAL_TOKEN_"],
    );
    assert_unknown_space("case 53, nope", case.fetch("nope", &["A"]), "nope");

    assert_eq!(text, "the secret NOWHERE is not defined in the space dev");
}

#[test]
fn case_54_the_file_of_the_parent_is_read_only_when_it_is_needed() {
    // (a) The file of the parent is faulty.
    let case = family();
    case.secrets("prod", "this line is broken\n");

    assert_gives(
        "case 54 (a), names that the own file defines",
        case.fetch("dev", &["S3_KEY", "DEV_ONLY"]),
        &[("DEV_ONLY", "made-up-dev"), ("S3_KEY", "made-up-test-s3")],
    );
    // The space of the error is the one whose space file names the file, also for a call
    // about a child.
    case.assert_line(
        "case 54 (a), a name of the parent",
        case.fetch("dev", &["S3_KEY", "PORTAL_TOKEN"]),
        "prod",
        1,
        SecretLineError::NoEquals,
    );
    // A name that is defined nowhere gives the fault of the file and not `NotDefined`.
    case.assert_line(
        "case 54 (a), a name that is defined nowhere",
        case.fetch("dev", &["NOWHERE"]),
        "prod",
        1,
        SecretLineError::NoEquals,
    );
    case.assert_line(
        "case 54 (a), a child without a file",
        case.fetch("bare", &["S3_KEY"]),
        "prod",
        1,
        SecretLineError::NoEquals,
    );
    case.assert_line(
        "case 54 (a), names(dev)",
        case.names("dev"),
        "prod",
        1,
        SecretLineError::NoEquals,
    );
    case.assert_line(
        "case 54 (a), names(bare)",
        case.names("bare"),
        "prod",
        1,
        SecretLineError::NoEquals,
    );

    // (b) The file of the parent is not there.
    let case = family();
    rename(&case.ef_path("prod"), &case.path("secrets/prod.env.away"));
    assert_gives(
        "case 54 (b), a name that the own file defines",
        case.fetch("dev", &["DEV_ONLY"]),
        &[("DEV_ONLY", "made-up-dev")],
    );
    case.assert_read(
        "case 54 (b), a name of the parent",
        case.fetch("dev", &["PORTAL_TOKEN"]),
        "prod",
        ErrorKind::NotFound,
    );
}

#[test]
fn case_55_the_own_file_is_read_whole_and_first_and_its_fault_reaches_nobody_else() {
    let case = family();
    case.secrets("dev", "S3_KEY=\n");
    let empty = || SecretLineError::Empty {
        name: secret("S3_KEY"),
    };

    // Only the parent defines the asked name, and the own file is still read whole.
    case.assert_line(
        "case 55, fetch of a name of the parent",
        case.fetch("dev", &["PORTAL_TOKEN"]),
        "dev",
        1,
        empty(),
    );
    case.assert_line("case 55, names(dev)", case.names("dev"), "dev", 1, empty());
    assert_gives("case 55, no names", case.fetch("dev", &[]), &[]);
    // The fault of a child does not reach its parent or another child.
    assert_names("case 55, names(prod)", case.names("prod"), &OF_PROD);
    assert_names("case 55, names(bare)", case.names("bare"), &OF_PROD);

    // With both files faulty, the own file is read first.
    case.secrets("prod", "broken\n");
    case.assert_line(
        "case 55, names(dev) at the end",
        case.names("dev"),
        "dev",
        1,
        empty(),
    );
}

#[test]
fn case_56_a_file_is_read_at_every_use_and_the_provider_changes_nothing() {
    let case = family();
    let away = case.path("secrets/prod.env.away");

    // One provider for the whole case, built before the first call.
    let provider = case.provider();

    // (1) The answer is kept until the end of the test.
    let first = match fetch_of(&provider, "prod", &["PORTAL_TOKEN"]) {
        Ok(first) => first,
        Err(error) => panic!("case 56 (1): expected a value, got {error:?}"),
    };
    let first_value = || first.get(&secret("PORTAL_TOKEN")).map(SecretValue::expose);
    assert_eq!(first.len(), 1, "case 56 (1)");
    assert_eq!(first_value(), Some("made-up-portal"), "case 56 (1)");
    let after_the_first_call = tree(case.root());

    // (2) The secret is rotated by a new file that takes the place of the old one.
    let next = case.path("secrets/prod.env.next");
    write(&next, "PORTAL_TOKEN=made-up-rotated\nNEW_ONE=made-up-new\n");
    set_mode(&next, 0o600);
    rename(&next, &case.ef_path("prod"));

    // (3) The same provider answers from the new file.
    assert_gives(
        "case 56 (3), fetch",
        fetch_of(&provider, "prod", &["PORTAL_TOKEN"]),
        &[("PORTAL_TOKEN", "made-up-rotated")],
    );
    assert_eq!(
        first_value(),
        Some("made-up-portal"),
        "case 56 (3): the first answer changed"
    );
    assert_names(
        "case 56 (3), names(prod)",
        names_of(&provider, "prod"),
        &["NEW_ONE", "PORTAL_TOKEN"],
    );
    assert_names(
        "case 56 (3), names(dev)",
        names_of(&provider, "dev"),
        &["DEV_ONLY", "NEW_ONE", "PORTAL_TOKEN", "S3_KEY"],
    );

    // (4) The file is away.
    rename(&case.ef_path("prod"), &away);
    case.assert_read(
        "case 56 (4), fetch",
        fetch_of(&provider, "prod", &["PORTAL_TOKEN"]),
        "prod",
        ErrorKind::NotFound,
    );
    case.assert_read(
        "case 56 (4), names",
        names_of(&provider, "prod"),
        "prod",
        ErrorKind::NotFound,
    );

    // (5) And back.
    rename(&away, &case.ef_path("prod"));
    assert_gives(
        "case 56 (5)",
        fetch_of(&provider, "prod", &["PORTAL_TOKEN"]),
        &[("PORTAL_TOKEN", "made-up-rotated")],
    );

    // The provider created, changed and removed nothing, the modes included.
    assert_eq!(
        tree(case.root()),
        after_the_first_call,
        "the tree at the end differs from the tree after the first call"
    );
}

#[test]
fn case_57_a_provider_reads_nothing_when_it_is_built_and_equals_one_of_the_same_spaces() {
    let case = case_folder();
    case.keyed("prod", "");

    // The secrets file is written after the provider was built.
    let p = case.provider();
    case.secrets("prod", "A=made-up-1\n");
    assert_names("case 57", names_of(&p, "prod"), &["A"]);

    let q = case.provider();
    case.keyed("lone", "");
    let r = case.provider();

    assert_eq!(p, p.clone());
    assert_eq!(p, q);
    assert_ne!(p, r);
}

#[test]
fn case_58_the_secrets_of_a_default_notification_are_fetched_in_the_space_of_the_workflow() {
    let case = family();
    case.main(
        "[[notify.failed]]\n\
         workdir = \"hooks\"\n\
         run = \"./slack.sh failed\"\n\
         timeout = \"1m\"\n\
         secrets = [\"SLACK_TOKEN\"]\n",
    );

    let spaces = case.loaded_spaces();
    let provider = EnvFileSecrets::new(&spaces);
    let fetch_for = |x: &str| {
        let of = space(&spaces, x);
        let hook = match of.notify_failed().first() {
            Some(hook) => hook,
            None => panic!("case 58: the space {x} has no default notification"),
        };
        assert_eq!(hook.secrets, [secret("SLACK_TOKEN")], "case 58, {x}");
        ready(provider.fetch(of.name(), &hook.secrets))
    };

    for x in ["prod", "dev", "bare"] {
        assert_gives(
            &format!("case 58, {x}"),
            fetch_for(x),
            &[("SLACK_TOKEN", "made-up-slack")],
        );
    }
    assert_not_defined("case 58, lone", fetch_for("lone"), "lone", &["SLACK_TOKEN"]);

    // The own file of a child comes first here too.
    case.secrets("dev", "SLACK_TOKEN=made-up-dev-slack\n");
    assert_gives(
        "case 58, dev at the end",
        case.fetch("dev", &["SLACK_TOKEN"]),
        &[("SLACK_TOKEN", "made-up-dev-slack")],
    );
}

#[test]
fn case_59_two_spaces_may_name_one_secrets_file() {
    let case = case_folder();
    case.secrets("shared", "A=made-up-1\n");
    let shared = case.ef("shared");
    case.names_file("one", &shared, "");
    case.names_file("two", &shared, "parent = \"one\"\n");

    assert_names("case 59, names(one)", case.names("one"), &["A"]);
    assert_names("case 59, names(two)", case.names("two"), &["A"]);
    assert_gives(
        "case 59, fetch",
        case.fetch("two", &["A"]),
        &[("A", "made-up-1")],
    );
}

#[test]
fn case_60_every_name_that_names_answers_can_be_fetched() {
    let case = family();

    for x in ["prod", "dev", "bare", "lone"] {
        let names = match case.names(x) {
            Ok(names) => names,
            Err(error) => panic!("case 60, names({x}): {error:?}"),
        };
        let all: Vec<&str> = names.iter().map(|name| name.as_str()).collect();

        let together = exposed(&format!("case 60, {x}, all names"), case.fetch(x, &all));
        let keys: Vec<&str> = together.keys().map(String::as_str).collect();
        assert_eq!(
            keys, all,
            "case 60, {x}: the keys of the answer for all names"
        );

        for name in &all {
            let alone = exposed(
                &format!("case 60, {x}, the name {name}"),
                case.fetch(x, &[*name]),
            );
            let keys: Vec<&str> = alone.keys().map(String::as_str).collect();
            assert_eq!(
                keys,
                [*name],
                "case 60, {x}: the keys of the answer for {name}"
            );
        }
    }
}

#[test]
fn case_61_the_examples_of_the_specification() {
    let case = case_folder();
    case.keyed("prod", "");
    case.keyed("dev", "parent = \"prod\"\n");
    // The file of section 5.2 of the specification, each line ended by a line feed.
    case.secrets(
        "prod",
        concat!(
            "# Secrets of the space prod. Mode 0600, owned by the user of the daemon.\n",
            "PORTAL_TOKEN=made-up-portal-token\n",
            "S3_KEY='made-up key, with spaces and a # sign'\n",
            r#"export SLACK_TOKEN="made-up \"quoted\" value with a \\ in it""#,
            "\n",
        ),
    );
    case.secrets("dev", "S3_KEY=made-up-test-key\n");

    // The first table of section 7.
    assert_names("case 61, names(prod)", case.names("prod"), &OF_PROD);
    assert_names("case 61, names(dev)", case.names("dev"), &OF_PROD);
    assert_gives(
        "case 61, fetch(dev, [S3_KEY])",
        case.fetch("dev", &["S3_KEY"]),
        &[("S3_KEY", "made-up-test-key")],
    );
    assert_gives(
        "case 61, fetch(dev, [S3_KEY, PORTAL_TOKEN])",
        case.fetch("dev", &["S3_KEY", "PORTAL_TOKEN"]),
        &[
            ("PORTAL_TOKEN", "made-up-portal-token"),
            ("S3_KEY", "made-up-test-key"),
        ],
    );
    assert_gives(
        "case 61, fetch(prod, [S3_KEY])",
        case.fetch("prod", &["S3_KEY"]),
        &[("S3_KEY", "made-up key, with spaces and a # sign")],
    );
    let missing = case.fetch("dev", &["DB_PASSWORD", "S3_KEY"]);
    let text = match &missing {
        Err(error @ SecretsError::NotDefined { .. }) => chain(error),
        other => panic!("case 61: expected SecretsError::NotDefined, got {other:?}"),
    };
    assert_not_defined(
        "case 61, fetch(dev, [DB_PASSWORD, S3_KEY])",
        missing,
        "dev",
        &["DB_PASSWORD"],
    );
    assert_eq!(
        text,
        "the secret DB_PASSWORD is not defined in the space dev"
    );
    assert_gives("case 61, fetch(dev, [])", case.fetch("dev", &[]), &[]);

    assert_gives(
        "case 61, fetch(prod, [SLACK_TOKEN])",
        case.fetch("prod", &["SLACK_TOKEN"]),
        &[("SLACK_TOKEN", r#"made-up "quoted" value with a \ in it"#)],
    );
}
