//! Cases 1 to 9: the binary and the command `pero run`, without a daemon (specification, M1
//! to M5, C4, D2).

use pero_acceptance::Sandbox;
use pero_platform::TEST_CLOCK_ENV;

use crate::support::{assert_no_daemon, is_one_line, text_of};

/// `missing` of cases 6 to 8: a path in a temporary folder that does not exist. The folder is
/// returned with it, so that it lives as long as the test needs the path.
fn missing() -> (tempfile::TempDir, std::path::PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("missing");
    (folder, path)
}

#[test]
fn case_01_help_names_daemon_and_run_and_hides_the_wrapper() {
    let sb = Sandbox::new();

    let out = sb.pero(&["--help"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert!(out.stdout.contains("daemon"), "{out:?}");
    assert!(out.stdout.contains("run"), "{out:?}");
    assert!(!out.stdout.contains("wrapper"), "{out:?}");
}

#[test]
fn case_02_version_prints_the_name_and_the_version_of_the_workspace() {
    let sb = Sandbox::new();

    let out = sb.pero(&["--version"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    // The acceptance crate has the version of the workspace package, as `pero` has.
    assert_eq!(out.stdout, format!("pero {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn case_03_no_command_is_a_wrong_usage() {
    let sb = Sandbox::new();

    let out = sb.pero(&[]);

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(out.stderr.contains("Usage"), "{out:?}");
}

#[test]
fn case_04_wrong_commands_and_wrong_numbers_of_arguments_are_wrong_usages() {
    let sb = Sandbox::new();
    let usages: [&[&str]; 6] = [
        &["nope"],
        &["run"],
        &["run", "demo"],
        &["run", "demo", "hello", "extra"],
        &["daemon", "x"],
        &["wrapper", "x"],
    ];

    for args in usages {
        let out = sb.pero(args);

        assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}: {out:?}");
        assert!(out.stderr.contains("Usage"), "{args:?}: {out:?}");
    }
}

#[test]
fn case_05_a_name_that_is_refused_is_a_wrong_usage_that_shows_the_value() {
    let sb = Sandbox::new();
    let usages: [(&[&str], &str); 2] = [
        (&["run", "Demo", "hello"], "Demo"),
        (&["run", "demo", "Hello World"], "Hello World"),
    ];

    for (args, refused) in usages {
        let out = sb.pero(args);

        assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}: {out:?}");
        assert!(out.stderr.contains(refused), "{args:?}: {out:?}");
    }
}

#[test]
fn case_06_the_usage_is_checked_before_the_clock() {
    let sb = Sandbox::new();
    let (_folder, missing) = missing();
    let mut command = sb.command(&["run", "Demo", "hello"]);
    command.env(TEST_CLOCK_ENV, &missing);

    let out = sb.run(command);

    // 2 and not 1: the clock, which cannot be created, was not asked for.
    assert_eq!(out.code, Some(2), "{out:?}");
    assert!(!sb.data_root().exists());
    assert!(!sb.socket().exists());
}

#[test]
fn case_07_a_clock_that_cannot_be_created_fails_the_command_with_one_line() {
    let sb = Sandbox::new();
    let (folder, missing) = missing();
    let wrong = folder.path().join("wrong");
    std::fs::write(&wrong, "not a time").unwrap();

    let run: &[&str] = &["run", "demo", "hello"];
    let wrapper: &[&str] = &["wrapper"];
    let cannot_read = format!(
        "pero: cannot read the test clock file {}",
        text_of(&missing)
    );
    let no_timestamp = format!(
        "pero: the test clock file {} does not hold a timestamp",
        text_of(&wrong)
    );
    let cases = [
        (run, &missing, &cannot_read),
        (wrapper, &missing, &cannot_read),
        (run, &wrong, &no_timestamp),
    ];

    for (args, clock, start) in cases {
        let mut command = sb.command(args);
        command.env(TEST_CLOCK_ENV, clock);

        let out = sb.run(command);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}: {out:?}");
        assert!(is_one_line(&out.stderr), "{args:?}: {out:?}");
        assert!(out.stderr.starts_with(start.as_str()), "{args:?}: {out:?}");
    }
}

#[test]
fn case_08_a_daemon_whose_clock_cannot_be_created_exits_and_creates_nothing() {
    let sb = Sandbox::new();
    let (_folder, missing) = missing();
    let mut command = sb.command(&["daemon"]);
    command.env(TEST_CLOCK_ENV, &missing);

    let out = sb.spawn_daemon_with(command).wait_exit();

    assert_eq!(out.code, Some(1), "{out:?}");
    assert!(is_one_line(&out.stderr), "{out:?}");
    assert!(
        out.stderr
            .starts_with("pero: cannot read the test clock file "),
        "{out:?}"
    );
    assert!(!sb.socket().exists());
    assert!(!sb.data_root().exists());
}

#[test]
fn case_09_run_without_a_daemon_fails_with_one_line_that_names_the_socket() {
    let sb = Sandbox::new();

    let out = sb.pero(&["run", "demo", "hello"]);

    assert_no_daemon(&sb, &out);
}
