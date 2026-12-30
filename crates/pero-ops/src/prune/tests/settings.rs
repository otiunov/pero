//! The settings: what the acceptance tests of cases 4 to 13 do not reach from outside.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use pero_contracts::Duration;

use crate::prune::settings::{
    DATA_ROOT_NAME, KEEP_LOGS_NAME, KEEP_RUNS_NAME, MAX_SIZE_MB_NAME, RESERVED_PREFIX, check_rules,
};
use crate::{
    DATA_ROOT_VAR, KEEP_LOGS_VAR, KEEP_RUNS_VAR, MAX_SIZE_MB_VAR, PruneSettings, STEP_VAR_PREFIX,
    SettingsError, StepVarsError,
};

#[test]
fn the_whole_name_of_a_variable_is_the_prefix_and_its_key() {
    for (name, key) in [
        (DATA_ROOT_NAME, DATA_ROOT_VAR),
        (KEEP_LOGS_NAME, KEEP_LOGS_VAR),
        (KEEP_RUNS_NAME, KEEP_RUNS_VAR),
        (MAX_SIZE_MB_NAME, MAX_SIZE_MB_VAR),
    ] {
        assert_eq!(name, format!("{STEP_VAR_PREFIX}{key}"));
        assert!(name.starts_with(RESERVED_PREFIX));
    }
}

#[test]
fn an_unknown_name_that_is_not_utf_8_is_written_with_the_replacement_character() {
    let mut name = b"PERO_VAR_PRUNE_".to_vec();
    name.push(0xFF);
    let vars = vec![
        (OsString::from(DATA_ROOT_NAME), OsString::from("/d")),
        (OsString::from_vec(name), OsString::from("x")),
    ];
    assert_eq!(
        PruneSettings::from_step(vars),
        Err(StepVarsError::Unknown {
            variable: "PERO_VAR_PRUNE_\u{fffd}".to_owned()
        })
    );

    // A name that is not UTF-8 and has not the prefix is passed over.
    let vars = vec![
        (OsString::from(DATA_ROOT_NAME), OsString::from("/d")),
        (OsString::from_vec(vec![0xFF]), OsString::from("x")),
    ];
    assert!(PruneSettings::from_step(vars).is_ok());
}

#[test]
fn the_size_of_a_step_variable_is_read_whatever_its_length() {
    let size = |value: &str| {
        PruneSettings::from_step([(DATA_ROOT_NAME, "/d"), (MAX_SIZE_MB_NAME, value)])
            .map(|settings| settings.max_size_bytes)
    };
    let refused = |value: &str| {
        Err(StepVarsError::NotASize {
            variable: MAX_SIZE_MB_NAME,
            value: value.to_owned(),
        })
    };
    assert_eq!(
        size("0000000000000000000000000000000000000001"),
        Ok(Some(1_048_576))
    );
    assert_eq!(size("04294967295"), Ok(Some(4_294_967_295 * 1_048_576)));
    for value in [
        "4294967296",
        "9999999999",
        "10000000000",
        "99999999999999999999999999999999999999999",
        "0000",
        "１",
        "1_000",
    ] {
        assert_eq!(size(value), refused(value), "{value:?}");
    }
}

#[test]
fn a_rule_of_zero_is_refused_in_the_order_of_the_rules() {
    let settings = |logs: Option<u64>, runs: Option<u64>, size: Option<u64>| PruneSettings {
        data_root: String::new(),
        keep_logs: logs.map(Duration::from_secs),
        keep_runs: runs.map(Duration::from_secs),
        max_size_bytes: size,
    };
    let zero = |rule| Err(SettingsError::ZeroRule { rule });
    assert_eq!(
        check_rules(&settings(Some(0), Some(0), Some(0))),
        zero("keep_logs")
    );
    assert_eq!(
        check_rules(&settings(Some(1), Some(0), Some(0))),
        zero("keep_runs")
    );
    assert_eq!(
        check_rules(&settings(None, None, Some(0))),
        zero("max_size_bytes")
    );
    assert_eq!(check_rules(&settings(Some(1), Some(1), Some(1))), Ok(()));
    assert_eq!(check_rules(&settings(None, None, None)), Ok(()));
}
