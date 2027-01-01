//! The variables of the system space, read by a real `pero prune --step`: the cases 30, 31
//! and 60 (specification, V6, V7 and D12).
//!
//! The command is started only through `pero_acceptance::PruneSandbox`. The data root is an
//! empty folder that the test made, and the test writes nothing else below the folder of the
//! sandbox. A call has nothing in front of the word `prune` and the one argument `--step`
//! behind it, names no configuration file and has no `HOME`, as the step of a workflow has
//! none. Every value that a call is given is a plain word or a path of the sandbox, and
//! every call ends with `unchanged()`. Only the lines of the output that a case names are
//! compared.

use std::fs;
use std::path::Path;

use pero_acceptance::{Output, PruneSandbox};
use pero_config::{Config, Environment};
use pero_ops::system_vars;

use crate::support::{RULES, VARS_TEXT, exists, pairs_of, prefixed, text_of, ts};

/// The time of the clock file of the sandbox.
const NOW: &str = "2027-03-20T03:00:00.000Z";

/// The second line of the output of a cleanup without a rule.
const NO_RULES: &str = "rules: keep_logs=none keep_runs=none max_size_bytes=none";

/// `S`: a new sandbox with its clock at `NOW` and its data root made as an empty folder.
fn sandbox() -> PruneSandbox {
    let s = PruneSandbox::new();
    s.clock().set(ts(NOW));
    if let Err(error) = fs::create_dir(s.data_root()) {
        panic!(
            "cannot create the data root {}: {error}",
            s.data_root().display()
        );
    }
    s
}

/// `C`: `Config::load` with the three roots of `S`, this main file and `more`.
fn config(s: &PruneSandbox, main_file: Option<&Path>, more: &[(&str, &str)]) -> Config {
    let mut pairs = vec![
        (
            "PERO_DAEMON_SPACES_ROOT".to_owned(),
            text_of(s.spaces_root()),
        ),
        ("PERO_DAEMON_APPS_ROOT".to_owned(), text_of(s.apps_root())),
        ("PERO_DAEMON_DATA_ROOT".to_owned(), text_of(s.data_root())),
    ];
    pairs.extend(pairs_of(more));
    match Config::load(main_file, &Environment::new(pairs)) {
        Ok(config) => config,
        Err(error) => panic!("the configuration of the test is refused: {error:?}"),
    }
}

/// The call of the three cases: `pero prune --step` with `PREFIXED(VARS)` as its variables
/// and no `HOME`, where `VARS` are the `pairs` of `system_vars(&C, E)` and `E` is the text
/// of `S.below("bin/pero")`, at which nothing is. Returns the variables that were set and
/// what the process left behind.
fn step(s: &PruneSandbox, config: &Config) -> (Vec<(String, String)>, Output) {
    let executable = text_of(&s.below("bin/pero"));
    assert!(!exists(&executable), "something is at {executable:?}");
    let vars = match system_vars(config, &executable) {
        Ok(vars) => vars.pairs,
        Err(error) => panic!("system_vars refused {executable:?}: {error:?}"),
    };
    let named = prefixed(&vars);

    let mut call = s.call().behind(&["--step"]);
    for (name, value) in &named {
        call = call.env(name, value);
    }
    let output = call.without_home().run().unchanged();

    assert_eq!(s.started(), 1, "the processes that the sandbox started");
    (named, output)
}

/// The first line of the output of a cleanup of this data root at `NOW`.
fn first_line(s: &PruneSandbox) -> String {
    format!("cleanup of {} at {NOW}", text_of(s.data_root()))
}

/// The exit code is 0 and standard error is empty; the first two lines of standard output.
#[track_caller]
fn two_lines(output: &Output) -> (String, String) {
    assert_eq!(output.code, Some(0), "the exit code; {output:?}");
    assert_eq!(output.stderr, "", "standard error");
    let mut lines = output.stdout.lines();
    match (lines.next(), lines.next()) {
        (Some(first), Some(second)) => (first.to_owned(), second.to_owned()),
        _ => panic!(
            "standard output has fewer than two lines: {:?}",
            output.stdout
        ),
    }
}

#[test]
fn case_30_the_step_reads_the_rules_of_the_configuration_from_its_variables() {
    let s = sandbox();
    let config = config(&s, None, &RULES);

    let (_, output) = step(&s, &config);

    let (first, second) = two_lines(&output);
    assert_eq!(first, first_line(&s));
    assert_eq!(
        second,
        "rules: keep_logs=30d keep_runs=90d max_size_bytes=104857600"
    );
}

#[test]
fn case_31_the_step_without_rules_reads_none() {
    let s = sandbox();
    let config = config(&s, None, &[]);

    let (_, output) = step(&s, &config);

    let (_, second) = two_lines(&output);
    assert_eq!(second, NO_RULES);
}

#[test]
fn case_60_no_prune_key_of_the_main_file_reaches_the_step() {
    let s = sandbox();
    // The main file lies in a temporary folder of its own, not in the folder of the sandbox,
    // and only `Config::load` is given its path: no call names it.
    let folder = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let main_file = folder.path().join("pero.toml");
    if let Err(error) = fs::write(&main_file, VARS_TEXT) {
        panic!(
            "cannot write the main file {}: {error}",
            main_file.display()
        );
    }
    let config = config(&s, Some(&main_file), &[]);

    let (named, output) = step(&s, &config);

    let (first, second) = two_lines(&output);
    let data_root = text_of(s.data_root());
    assert!(
        first.contains(&data_root),
        "the first line {first:?} does not name the data root {data_root:?}"
    );
    assert_eq!(second, NO_RULES);
    let names: Vec<&str> = named.iter().map(|(name, _)| name.as_str()).collect();
    for name in ["PERO_VAR_REGION", "PERO_VAR_MY_PRUNE_X"] {
        assert!(names.contains(&name), "{name} was not set: {names:?}");
    }
    for name in ["PERO_VAR_PRUNE_KEEP_RUNS", "PERO_VAR_PRUNE_EXTRA"] {
        assert!(!names.contains(&name), "{name} was set: {names:?}");
    }
}
