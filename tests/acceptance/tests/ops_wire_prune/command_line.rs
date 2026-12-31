//! Test cases 1 to 6: the command line (WC1 to WC9, WR4).
//!
//! Every case starts from `BASE(ROOT)` and `F`, so a process that ran the cleanup would be
//! seen in the folder.

use crate::support::{AGE, base, base_and_f, step_vars, text, wrong_usage};

#[test]
fn case_01_the_helps_name_the_command_and_its_options() {
    let (s, f) = base_and_f();
    let f = text(&f);

    // (a) `pero --config F --help prune`
    let output = s.call().front(&["--config", f, "--help"]).run().unchanged();
    assert_eq!(output.code, Some(0), "{output:?}");
    assert_eq!(output.stderr, "", "{output:?}");
    for wanted in [
        "daemon",
        "run",
        "prune",
        "Removes what the retention rules no longer keep",
        "--config <FILE>",
    ] {
        assert!(output.stdout.contains(wanted), "{wanted:?}: {output:?}");
    }
    assert!(!output.stdout.contains("wrapper"), "{output:?}");

    // (b) `pero --config F prune --help`, (c) `pero --config F help prune`
    let of_the_command = [
        s.call().front(&["--config", f]).behind(&["--help"]),
        s.call().front(&["--config", f, "help"]),
    ];
    for call in of_the_command {
        let output = call.run().unchanged();
        assert_eq!(output.code, Some(0), "{output:?}");
        assert_eq!(output.stderr, "", "{output:?}");
        for wanted in ["Usage: pero prune [OPTIONS]", "--step", "--config <FILE>"] {
            assert!(output.stdout.contains(wanted), "{wanted:?}: {output:?}");
        }
    }
}

#[test]
fn case_02_what_clap_refuses_is_a_wrong_usage_and_cleans_nothing() {
    let (s, f) = base_and_f();
    let f = text(&f);

    let calls = [
        s.call().front(&["--config", f]).behind(&["extra"]),
        s.call().front(&["--config", f]).behind(&["--frob"]),
        s.call().front(&["--config", f]).behind(&["--step=yes"]),
        s.call()
            .behind(&["--step", "--step"])
            .env("PERO_VAR_PRUNE_DATA_ROOT", s.data_root())
            .env("PERO_VAR_PRUNE_KEEP_RUNS", "90d"),
    ];
    for call in calls {
        let output = call.run().unchanged();
        wrong_usage(&output);
    }
}

#[test]
fn case_03_the_option_without_a_value_shows_the_usage_of_the_command() {
    let (s, f) = base_and_f();

    // The call itself names no file, and the helper asks for a data root: `PERO_CONFIG`.
    let calls = [
        s.call().behind(&["--config"]).env("PERO_CONFIG", &f),
        s.call().behind(&["--config", ""]).env("PERO_CONFIG", &f),
    ];
    for call in calls {
        let output = call.run().unchanged();
        wrong_usage(&output);
        assert!(
            output
                .stderr
                .lines()
                .any(|line| line == "Usage: pero prune [OPTIONS]"),
            "{output:?}"
        );
    }
}

#[test]
fn case_04_the_option_with_the_step_flag_is_a_wrong_usage() {
    let (s, f) = base_and_f();
    let root = s.data_root();
    let f = text(&f);
    let with_value = format!("--config={f}");

    let calls = [
        s.call().front(&["--config", f]).behind(&["--step"]),
        s.call().behind(&["--step", "--config", f]),
        s.call().behind(&[&with_value, "--step"]),
    ];
    for call in calls {
        let output = step_vars(call, root).run().unchanged();
        wrong_usage(&output);
        assert!(
            output.stderr.contains(
                "the argument '--config <FILE>' cannot be used with '--step': a step takes its \
                 settings from its variables"
            ),
            "{output:?}"
        );
    }
}

#[test]
fn case_05_the_option_twice_is_a_wrong_usage_wherever_the_two_stand() {
    let (s, f) = base_and_f();
    let other = s.below("other");
    base(&other);
    let f3 = s.write_config("three.toml", &other, AGE);
    let f = text(&f);
    let f3 = text(&f3);
    let f_with_value = format!("--config={f}");
    let f3_with_value = format!("--config={f3}");

    let calls = [
        s.call().front(&["--config", f]).behind(&["--config", f3]),
        s.call().front(&[&f3_with_value]).behind(&[&f_with_value]),
        s.call().front(&["--config", f, "--config", f3]),
        s.call().behind(&["--config", f, "--config", f3]),
    ];
    for call in calls {
        // Unchanged, so neither data root was cleaned.
        let output = call.run().unchanged();
        wrong_usage(&output);
        assert!(
            output
                .stderr
                .contains("the argument '--config <FILE>' cannot be used multiple times"),
            "{output:?}"
        );
    }
}

#[test]
fn case_06_a_wrong_usage_is_found_before_the_clock_is_created() {
    let (s, f) = base_and_f();
    let no_clock = s.below("no-clock");

    let output = s
        .call()
        .front(&["--config", text(&f)])
        .behind(&["extra"])
        .clock_file(&no_clock)
        .run()
        .unchanged();
    // The exit code is 2 and not 1: the clock file that is not there was never read.
    wrong_usage(&output);
}
