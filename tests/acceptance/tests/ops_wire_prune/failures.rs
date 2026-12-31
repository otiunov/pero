//! Test cases 23 to 34: a configuration that cannot be loaded, a clock that cannot be created,
//! a refused data root, and a failure after the report began (WS4, WX2 to WX5, WO1 to WO5,
//! WR1 to WR3, WT3, WT5, WT8).

use std::os::unix::fs::MetadataExt;

use pero_contracts::state::RunStatus;

use crate::support::{
    AGE, NOW_TEXT, SWEPT0, assert_one_error_line, assert_report, assert_reported, base, base_and_f,
    cleaned, config_f, exists, fails_with, fails_with_line, full, head, lines, mac, make_root,
    noise, output_dir, r, read, report_of, sandbox, say, text, write, write_synced,
};

// A configuration that cannot be loaded, and a clock that cannot be created.

#[test]
fn case_23_a_named_file_that_is_missing_fails_the_command() {
    let s = sandbox();
    let root = s.data_root();
    base(root);
    // Nothing is at `TMP/missing.toml`. The three roots and the rules are named, so a product
    // that went on without the file would clean `ROOT`.
    let missing = s.below("missing.toml");

    let output = s
        .call()
        .front(&["--config", text(&missing)])
        .env("PERO_DAEMON_SPACES_ROOT", s.spaces_root())
        .env("PERO_DAEMON_APPS_ROOT", s.apps_root())
        .env("PERO_DAEMON_DATA_ROOT", root)
        .env("PERO_DAEMON_KEEP_LOGS", "30d")
        .env("PERO_DAEMON_KEEP_RUNS", "90d")
        .run()
        .unchanged();
    fails_with_line(
        &output,
        &format!("cannot read the configuration file {}: ", text(&missing)),
    );
}

#[test]
fn case_24_a_file_that_is_not_valid_fails_the_command() {
    // (a)
    let s = sandbox();
    let root = s.data_root();
    base(root);
    let f = s.write_config("pero.toml", root, "keep_runs = \"0d\"\n");
    let f = text(&f);
    let output = s.call().front(&["--config", f]).run().unchanged();
    fails_with(
        &output,
        &format!(
            "the setting keep_runs is not valid in the configuration file {f}, line 4, column \
             13: the duration \"0d\" is zero: leave the setting out for no rule"
        ),
    );

    // (b)
    let s = sandbox();
    let root = s.data_root();
    base(root);
    let f = s.write_config("pero.toml", root, "colour = \"blue\"\n");
    let f = text(&f);
    let output = s.call().front(&["--config", f]).run().unchanged();
    fails_with_line(
        &output,
        &format!(
            "the configuration file {f} is not valid at line 4, column 1: unknown field `colour`"
        ),
    );
}

#[test]
fn case_25_a_variable_that_names_no_setting_fails_the_command() {
    let (s, f) = base_and_f();

    let output = s
        .call()
        .front(&["--config", text(&f)])
        .env("PERO_DAEMON_FROB", "1")
        .run()
        .unchanged();
    fails_with(
        &output,
        "the environment variable PERO_DAEMON_FROB names no setting",
    );
}

#[test]
fn case_26_a_root_that_is_left_to_its_default_fails_without_a_home_folder() {
    let s = sandbox();
    let root = s.data_root();
    base(root);

    // One root is left to its default, the one that is asked for first.
    let output = s
        .call()
        .without_home()
        .env("PERO_DAEMON_APPS_ROOT", s.apps_root())
        .env("PERO_DAEMON_DATA_ROOT", root)
        .env("PERO_DAEMON_KEEP_RUNS", "90d")
        .run()
        .unchanged();
    fails_with(
        &output,
        "the setting spaces_root is not set, and its default is a path in the home folder, \
         which the environment variable HOME does not name: set spaces_root in the \
         configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT",
    );
}

#[test]
fn case_27_a_test_clock_file_that_is_missing_fails_the_command() {
    let (s, f) = base_and_f();
    // Nothing is at `TMP/no-clock`.
    let no_clock = s.below("no-clock");

    let output = s
        .call()
        .front(&["--config", text(&f)])
        .clock_file(&no_clock)
        .run()
        .unchanged();
    fails_with_line(
        &output,
        &format!("cannot read the test clock file {}: ", text(&no_clock)),
    );
}

// A refused data root.

#[test]
fn case_28_a_data_root_that_does_not_exist_is_refused_and_not_made() {
    let s = sandbox();
    let root = s.data_root();
    // Nothing is at `ROOT`.
    let f = config_f(&s);

    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    fails_with(
        &output,
        &format!("the data root {} does not exist", text(root)),
    );
    assert!(!exists(root));
}

#[test]
fn case_29_a_data_root_that_is_a_file_is_refused() {
    let s = sandbox();
    let root = s.data_root();
    write(root, b"a file");
    let f = config_f(&s);

    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    fails_with(
        &output,
        &format!("the data root {} is not a folder", text(root)),
    );
}

#[test]
fn case_30_a_data_root_at_or_above_the_home_folder_of_the_process_is_refused() {
    // (a): the data root is the home folder, beside the file `keep`.
    let s = sandbox();
    let home = s.home();
    base(home);
    let fh = s.write_config("pero.toml", home, AGE);
    let output = s.call().front(&["--config", text(&fh)]).run().unchanged();
    let is_home = format!(
        "the data root \"{0}\" is the home folder \"{0}\" or a folder above it",
        text(home)
    );
    fails_with(&output, &is_home);

    // (b) and (c), on one fresh start: the data root is a folder above the home folder.
    let s = sandbox();
    let up = s.below("up");
    base(&up);
    let u = s.below("up/users/u");
    write(&u.join("keep"), b"keep\n");
    let fu = s.write_config("up.toml", &up, AGE);
    let fu = text(&fu);

    let output = s
        .call()
        .front(&["--config", fu])
        .env("HOME", &u)
        .run()
        .unchanged();
    fails_with(
        &output,
        &format!(
            "the data root \"{}\" is the home folder \"{}\" or a folder above it",
            text(&up),
            text(&u)
        ),
    );

    // (c): with the home folder of the helper the same call cleans, so it was the home folder
    // of (b) that refused it.
    cleaned(s.call().front(&["--config", fu]).run(), &up);

    // (d): the same check with `--step`.
    let s = sandbox();
    let home = s.home();
    base(home);
    let output = s
        .call()
        .behind(&["--step"])
        .env("PERO_VAR_PRUNE_DATA_ROOT", home)
        .env("PERO_VAR_PRUNE_KEEP_RUNS", "90d")
        .run()
        .unchanged();
    let is_home = format!(
        "the data root \"{0}\" is the home folder \"{0}\" or a folder above it",
        text(home)
    );
    fails_with(&output, &is_home);
}

// A failure after the report began.

#[test]
fn case_31_a_stop_keeps_the_lines_that_were_written_and_adds_one_on_standard_error() {
    let s = sandbox();
    let root = s.data_root();
    // A folder made by hand, with a file where the folder of the runs would be.
    make_root(root);
    let runs = root.join("runs");
    write(&runs, b"x");
    let f = config_f(&s);

    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    let stopped = format!("the entry {} is not a folder", text(&runs));
    let stopped_line = format!("stopped: {stopped}");
    assert_eq!(output.code, Some(1), "{output:?}");
    assert_report(
        &output,
        &report_of(
            head(root, NOW_TEXT, "30d", "90d", "none"),
            &[stopped_line.as_str(), "freed: 0 bytes"],
        ),
    );
    assert_eq!(
        output.stderr,
        format!("pero: the cleanup stopped before its end: {stopped}\n"),
        "{output:?}"
    );
}

#[test]
fn case_32_a_size_rule_that_is_not_met_gives_the_whole_report_and_the_exit_code_1() {
    const BIG: u64 = 2_097_152;

    let s = sandbox();
    let root = s.data_root();
    let f = s.write_config("pero.toml", root, "max_size_mb = 1\n");
    // The run keeps its marker, so the size rule may not remove it.
    full(root, &r(0), RunStatus::Running);
    let big = output_dir(root, &r(0)).join("big.bin");
    write_synced(&big, &noise(BIG));
    // The case needs a file system that reports the blocks of a file once the file is
    // synced. Where it does not, the case cannot run and fails (WT8).
    let on_disk = match std::fs::symlink_metadata(&big) {
        Ok(seen) => 512 * seen.blocks(),
        Err(error) => panic!("cannot look at {}: {error}", big.display()),
    };
    assert!(
        on_disk >= BIG,
        "a synced file of 2 097 152 bytes takes {on_disk} bytes on disk: this file system \
         reports the blocks of a file late, or not at all, so the case of the size rule cannot \
         run here and fails"
    );

    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    assert_eq!(output.code, Some(1), "{output:?}");
    let numbers = assert_report(
        &output,
        &report_of(
            head(root, NOW_TEXT, "none", "none", "1048576"),
            &[
                SWEPT0,
                "by size: limit=1048576 before=<b> visited=1 runs=0 freed=0 after=<b> met=no \
                 active=1 unfinished=0 blocked=0 unusable=0",
                "freed: 0 bytes",
            ],
        ),
    );
    assert!(numbers.of('b') >= BIG, "{output:?}");
    assert_eq!(
        output.stderr, "pero: the cleanup is not complete: the size rule is not met\n",
        "{output:?}"
    );
}

#[test]
fn case_33_a_standard_output_that_refuses_the_first_write_stops_the_cleanup() {
    let (s, f) = base_and_f();

    // Unchanged: nothing was removed.
    let output = s
        .call()
        .front(&["--config", text(&f)])
        .closed_stdout()
        .run()
        .unchanged();
    assert_eq!(output.code, Some(1), "{output:?}");
    assert_eq!(output.stdout, "", "{output:?}");
    assert_one_error_line(
        &output,
        "the cleanup stopped before its end: cannot write the report: ",
    );
}

#[test]
fn case_34_the_log_of_the_daemon_is_trimmed_on_macos_and_left_alone_elsewhere() {
    const BEFORE: usize = 16_777_240;
    const AFTER: usize = 4_194_280;

    let s = sandbox();
    let root = s.data_root();
    // A folder made by hand, with the log of the daemon.
    make_root(root);
    let log = root.join("daemon.log");
    let written = lines(419_431);
    assert_eq!(written.len(), BEFORE);
    write(&log, &written);
    let f = s.write_config("pero.toml", root, "");

    let result = s.call().front(&["--config", text(&f)]).run();
    let head = head(root, NOW_TEXT, "none", "none", "none");
    if mac() {
        say("ops_wire_prune, case 34: compared the report of macOS, with the trimmed log");
        let output = result.changed(&[], &[&log]);
        assert_eq!(output.code, Some(0), "{output:?}");
        assert_eq!(output.stderr, "", "{output:?}");
        let mut expected = head;
        expected.extend([
            "daemon log: trimmed from 16777240 to 4194280 bytes".to_owned(),
            SWEPT0.to_owned(),
            "freed: 12582960 bytes".to_owned(),
        ]);
        assert_report(&output, &expected);
        assert!(
            read(&log) == written[BEFORE - AFTER..],
            "the log of the daemon does not hold exactly its last 4 194 280 bytes"
        );
    } else {
        say("ops_wire_prune, case 34: compared the report of a system that is not macOS");
        let output = result.unchanged();
        assert_reported(&output, &report_of(head, &[SWEPT0, "freed: 0 bytes"]));
    }
}
