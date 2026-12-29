//! Cases 70 to 72: what holds for every call of `Spaces::load`: it keeps nothing and creates
//! nothing (Z2, Z3), the chain of its errors is one line (Z5, section 5.4), and no input
//! makes it panic (Z4).

use std::fs;
use std::path::Path;

use pero_config::{ConfigError, IgnoredReason, Spaces};

use crate::support::{
    CaseFolder, MAIN, bare_case_folder, case_folder, chain, create_folder, has_control, loaded,
    require_the_zone_database, space, tree, write,
};

#[test]
fn case_70_nothing_is_kept_between_two_loads_and_nothing_is_created() {
    require_the_zone_database();
    let case = case_folder();
    case.main(MAIN);
    case.space(
        "prod",
        "folder = \"/srv/repos/prod\"\napps_root = \"/srv/prod/apps\"\nschedules_on = true\n",
    );
    case.folders(&["other", "Docs"]);

    let before = tree(case.root());
    assert_eq!(
        before,
        [
            "pero.toml",
            "spaces",
            "spaces.d",
            "spaces.d/prod.toml",
            "spaces/Docs",
            "spaces/other",
        ]
    );
    // The folder that the space file names: nothing looks at it, and nothing creates it.
    let folder_of_prod = Path::new("/srv/repos/prod").exists();

    let first = loaded("the first load", case.spaces(&[]));
    let second = loaded("the second load", case.spaces(&[]));
    assert_eq!(first, second);
    assert!(space(&first, "prod").schedules_on());

    // The new file is written next to the old one and renamed over it, so the folder holds
    // one entry again when the third load runs.
    let next = case.path("spaces.d/prod.toml.next");
    write(&next, "schedules_on = false\n");
    fs::rename(&next, case.path("spaces.d/prod.toml")).unwrap();

    let third = loaded("the third load", case.spaces(&[]));
    assert_ne!(third, first);
    assert_ne!(third, second);
    assert!(!space(&third, "prod").schedules_on());

    assert_eq!(tree(case.root()), before);
    assert_eq!(Path::new("/srv/repos/prod").exists(), folder_of_prod);
}

/// A case folder with one space file, `x.toml`, of this text.
fn with_the_space_file(text: &str) -> CaseFolder {
    let case = case_folder();
    case.space("x", text);
    case
}

/// The chain of the error of a load that must fail.
fn chain_of_the_failure(what: &str, result: Result<Spaces, ConfigError>) -> String {
    match result {
        Err(error) => chain(&error),
        Ok(spaces) => panic!("{what}: the load succeeded with {spaces:?}"),
    }
}

#[test]
fn case_71_the_chain_of_every_error_and_the_text_of_an_ignored_folder_are_one_line() {
    let mut chains: Vec<(String, String)> = Vec::new();

    // The folder of the space files is a regular file.
    let case = case_folder();
    write(&case.path("spaces.d"), "");
    let first = chain_of_the_failure("a file spaces.d", case.spaces(&[]));
    let start = format!(
        "cannot read the folder of the space files {}/spaces.d: ",
        case.t()
    );
    assert!(
        first.starts_with(&start),
        "{first:?} does not start with {start:?}"
    );
    chains.push(("a file spaces.d".to_owned(), first));

    // An empty space file whose name is `a`, a line feed and `b`.
    let case = case_folder();
    case.entry("a\nb.toml", "");
    chains.push((
        "a space file with a line feed in its name".to_owned(),
        chain_of_the_failure(
            "a space file with a line feed in its name",
            case.spaces(&[]),
        ),
    ));

    // A space file for the built-in space.
    let case = case_folder();
    case.space("system", "");
    chains.push((
        "system.toml".to_owned(),
        chain_of_the_failure("system.toml", case.spaces(&[])),
    ));

    // A folder with the name of a space file.
    let case = case_folder();
    create_folder(&case.path("spaces.d/x.toml"));
    chains.push((
        "a folder x.toml".to_owned(),
        chain_of_the_failure("a folder x.toml", case.spaces(&[])),
    ));

    // Sixteen texts of a space file, with the escapes of TOML written out: every `\n` and
    // `\u0007` inside a string stands in the file with its backslash.
    let texts = [
        "timezon = 1\n",
        "\"a\\nb\" = 1\n",
        "managed_by = \"a\\nb\"\n",
        "parent = \"a\\nb\"\n",
        "parent = \"nope\"\n",
        "folder = \"/a\\nb\"\n",
        "timezone = \"a\\nb\"\n",
        "timezone = \"Mars/Oly\\u0007mpus\"\n",
        "[vars]\n\"A\\nB\" = \"x\"\n",
        "[vars]\nA = \"x\\ny\"\n",
        "[pools]\n\"a\\nb\" = 1\n",
        "[[notify.failed]]\nrun = \"a\"\ntimeout = \"1\\nm\"\n",
        "[[notify.failed]]\nrun = \"a\"\ntimeout = \"1m\"\nsecrets = [\"A\\nB\"]\n",
        "folder = \"/x/data\"\n",
        "apps_root = \"/x/pero.sock\"\n",
        "managed_by = \"api\"\nfolder = \"/srv/x\"\n",
    ];
    for text in texts {
        let case = with_the_space_file(text);
        let what = format!("the text {text:?}");
        let chain = chain_of_the_failure(&what, case.spaces(&[]));
        chains.push((what, chain));
    }

    // The spaces root is a regular file.
    let case = bare_case_folder();
    write(&case.path("spaces"), "");
    let before_the_last = chain_of_the_failure("a file spaces", case.spaces(&[]));
    let start = format!("cannot read the spaces root {}/spaces: ", case.t());
    assert!(
        before_the_last.starts_with(&start),
        "{before_the_last:?} does not start with {start:?}"
    );
    chains.push(("a file spaces".to_owned(), before_the_last));

    // The zone of the daemon does not exist.
    let case = bare_case_folder();
    case.main("timezone = \"Mars/Olympus\"\n");
    let last = chain_of_the_failure("an unknown zone of the daemon", case.spaces(&[]));
    assert_eq!(
        last,
        "the setting timezone names the time zone \"Mars/Olympus\", which is not in the time zone database of the system"
    );
    chains.push(("an unknown zone of the daemon".to_owned(), last));

    assert_eq!(chains.len(), 22);
    for (what, chain) in chains {
        assert!(!has_control(&chain), "{what}: the chain is {chain:?}");
        assert!(
            chain.chars().next().is_some_and(char::is_lowercase),
            "{what}: the chain is {chain:?}"
        );
        assert!(!chain.ends_with('.'), "{what}: the chain is {chain:?}");
    }

    // A folder of the spaces root whose name is `bad`, a line feed and `name`.
    let case = case_folder();
    case.folders(&["bad\nname"]);
    let spaces = loaded("a folder with a line feed in its name", case.spaces(&[]));
    assert!(spaces.all().is_empty());
    assert_eq!(spaces.ignored().len(), 1);
    let ignored = &spaces.ignored()[0];
    // The field keeps the line feed: only the text replaces it.
    assert_eq!(ignored.path, format!("{}/spaces/bad\nname", case.t()));
    assert_eq!(ignored.reason, IgnoredReason::InvalidName);
    let text = ignored.to_string();
    assert!(text.contains('\u{fffd}'), "the text is {text:?}");
    assert!(!has_control(&text), "the text is {text:?}");
    assert_eq!(
        text,
        format!(
            "{}/spaces/bad\u{fffd}name in the spaces root is ignored: its name is not the name of a space",
            case.t()
        )
    );
}

#[test]
fn case_72_no_text_of_a_space_file_makes_a_load_panic() {
    let long_key = format!("{} = 1\n", "k".repeat(100_000));
    let nested = format!("a = {}1{}\n", "[".repeat(32), "]".repeat(32));
    let texts: [&[u8]; 14] = [
        // A byte order mark.
        "\u{feff}timezone = \"UTC\"\n".as_bytes(),
        b"\0\0\0",
        b"[[[",
        b"vars = [[]]\n",
        b"notify = 1\n",
        b"[notify]\nfailed = [[]]\n",
        b"[vars.A.B]\nc = 1\n",
        b"pools = { a = { b = 1 } }\n",
        b"parent = '''\n'''\n",
        long_key.as_bytes(),
        nested.as_bytes(),
        // The escape of a surrogate, written out with its backslash.
        b"timezone = \"\\uD800\"\n",
        b"[pools]\ndb = 99999999999999999999\n",
        &[0xff; 10],
    ];
    for text in texts {
        // Every call returns, with a value or an error: a panic fails the test.
        let case = case_folder();
        case.entry("x.toml", text);
        let _ = case.spaces(&[]);

        // The same bytes as the main file.
        case.main(text);
        let _ = case.config(&[]);
    }
}
