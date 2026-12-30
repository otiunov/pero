//! Cases 1 to 3: the interface (specification, section 5, OG1, OG4).

use std::error::Error;
use std::ffi::OsString;
use std::fmt::Debug;
use std::io;

use pero_config::Config;
use pero_contracts::api::RunRef;
use pero_contracts::{DurationError, Timestamp};
use pero_ops::{
    ByAge, BySize, CleanupError, DAEMON_LOG_FILE, DAEMON_LOG_KEEP_BYTES, DAEMON_LOG_MAX_BYTES,
    DATA_ROOT_VAR, DaemonLog, DaemonLogError, DaemonLogLimits, FailureError, KEEP_LOGS_VAR,
    KEEP_RUNS_VAR, KeptCounts, KeptRun, MAX_SIZE_MB_VAR, PruneArgs, PruneContext, PruneReport,
    PruneSettings, REPORT_NOTES_MAX, RootError, STEP_VAR_PREFIX, SettingsError, StepVarsError,
    StopError, Swept, daemon_log_path, prune, step_vars,
};
use pero_platform::Platform;
use pero_state::{ForeignEntries, ListRunsError, PruneError, RunStanding, StorageError, TreeSize};

use crate::support::{
    SWEPT0, Tmp, assert_weight, base, head_and, lines_of, outside_runtime, r, ready,
};

/// `PruneSettings::from_step` for a list of pairs of one type.
type FromStep<T> = fn(Vec<(T, T)>) -> Result<PruneSettings, StepVarsError>;

/// A value that can be printed, copied and compared.
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}

/// A value that can also be copied bit for bit.
fn a_copy<T: Copy>() {}

/// A value that has a default.
fn a_default<T: Default>() {}

/// A value that can be printed.
fn printed<T: Debug>() {}

/// An error enum of section 5.
fn an_error<T: Error + 'static>() {}

/// The name of the variant of a `StepVarsError`. Every variant is named, with the types of
/// its members, and there is no wildcard.
fn step_vars_variant(error: &StepVarsError) -> &'static str {
    match error {
        StepVarsError::Missing { variable } => {
            let _: &&'static str = variable;
            "Missing"
        }
        StepVarsError::Unknown { variable } => {
            let _: &String = variable;
            "Unknown"
        }
        StepVarsError::NotUtf8 { variable } => {
            let _: &&'static str = variable;
            "NotUtf8"
        }
        StepVarsError::Empty { variable } => {
            let _: &&'static str = variable;
            "Empty"
        }
        StepVarsError::NotADuration { variable, source } => {
            let _: (&&'static str, &DurationError) = (variable, source);
            "NotADuration"
        }
        StepVarsError::ZeroDuration { variable, value } => {
            let _: (&&'static str, &String) = (variable, value);
            "ZeroDuration"
        }
        StepVarsError::NotASize { variable, value } => {
            let _: (&&'static str, &String) = (variable, value);
            "NotASize"
        }
    }
}

/// The name of the variant of a `DaemonLog`.
fn daemon_log_variant(log: DaemonLog) -> &'static str {
    match log {
        DaemonLog::NotKept => "NotKept",
        DaemonLog::Absent => "Absent",
        DaemonLog::Within { bytes } => {
            let _: u64 = bytes;
            "Within"
        }
        DaemonLog::Trimmed { before, after } => {
            let _: (u64, u64) = (before, after);
            "Trimmed"
        }
        DaemonLog::Refused => "Refused",
        DaemonLog::NotReached => "NotReached",
    }
}

/// The name of the variant of a `CleanupError`.
fn cleanup_variant(error: &CleanupError) -> &'static str {
    match error {
        CleanupError::Settings(error) => {
            let _: &SettingsError = error;
            "Settings"
        }
        CleanupError::Root(error) => {
            let _: &RootError = error;
            "Root"
        }
        CleanupError::Stopped { source, report } => {
            let _: (&StopError, &PruneReport) = (source, report);
            "Stopped"
        }
        CleanupError::Incomplete { report } => {
            let _: &PruneReport = report;
            "Incomplete"
        }
    }
}

/// The name of the variant of a `SettingsError`.
fn settings_variant(error: SettingsError) -> &'static str {
    match error {
        SettingsError::ZeroRule { rule } => {
            let _: &'static str = rule;
            "ZeroRule"
        }
    }
}

/// The name of the variant of a `RootError`.
fn root_variant(error: &RootError) -> &'static str {
    match error {
        RootError::Empty => "Empty",
        RootError::ControlCharacter { path } => {
            let _: &String = path;
            "ControlCharacter"
        }
        RootError::NotAbsolute { path } => {
            let _: &String = path;
            "NotAbsolute"
        }
        RootError::ParentComponent { path } => {
            let _: &String = path;
            "ParentComponent"
        }
        RootError::FileSystemRoot { path } => {
            let _: &String = path;
            "FileSystemRoot"
        }
        RootError::HomeFolder { path, home } => {
            let _: (&String, &String) = (path, home);
            "HomeFolder"
        }
        RootError::Missing { path } => {
            let _: &String = path;
            "Missing"
        }
        RootError::NotAFolder { path } => {
            let _: &String = path;
            "NotAFolder"
        }
        RootError::Inspect { path, source } => {
            let _: (&String, &io::Error) = (path, source);
            "Inspect"
        }
        RootError::NotOwner { path, owner, user } => {
            let _: (&String, &u32, &u32) = (path, owner, user);
            "NotOwner"
        }
    }
}

/// The name of the variant of a `StopError`.
fn stop_variant(error: &StopError) -> &'static str {
    match error {
        StopError::List(error) => {
            let _: &ListRunsError = error;
            "List"
        }
        StopError::Store(error) => {
            let _: &PruneError = error;
            "Store"
        }
        StopError::Output(error) => {
            let _: &io::Error = error;
            "Output"
        }
    }
}

/// The name of the variant of a `FailureError`.
fn failure_variant(error: &FailureError) -> &'static str {
    match error {
        FailureError::Standing { run, source } => {
            let _: (&RunRef, &StorageError) = (run, source);
            "Standing"
        }
        FailureError::Run { run, source } => {
            let _: (&RunRef, &PruneError) = (run, source);
            "Run"
        }
        FailureError::Logs { run, source } => {
            let _: (&RunRef, &PruneError) = (run, source);
            "Logs"
        }
        FailureError::Sweep { failed, source } => {
            let _: (&u32, &PruneError) = (failed, source);
            "Sweep"
        }
        FailureError::DaemonLog(error) => {
            let _: &DaemonLogError = error;
            "DaemonLog"
        }
    }
}

/// The name of the variant of a `DaemonLogError`.
fn daemon_log_error_variant(error: &DaemonLogError) -> &'static str {
    match error {
        DaemonLogError::NotAFile { path } => {
            let _: &String = path;
            "NotAFile"
        }
        DaemonLogError::SeveralNames { path, names } => {
            let _: (&String, &u64) = (path, names);
            "SeveralNames"
        }
        DaemonLogError::NotOwner { path, owner, user } => {
            let _: (&String, &u32, &u32) = (path, owner, user);
            "NotOwner"
        }
        DaemonLogError::Changed { path } => {
            let _: &String = path;
            "Changed"
        }
        DaemonLogError::Io { path, source } => {
            let _: (&String, &io::Error) = (path, source);
            "Io"
        }
    }
}

/// The counts of the runs that a pass kept, each with its field.
fn kept_counts() -> KeptCounts {
    KeptCounts {
        active: 0,
        unfinished: 0,
        blocked: 0,
        unusable: 0,
    }
}

/// A size pass that did not meet its rule, built with every field.
fn unmet(yielded: bool) -> BySize {
    BySize {
        limit: 1,
        before: TreeSize {
            bytes: 10,
            on_disk: 4_096,
            entries: 2,
        },
        visited: 1,
        runs: 0,
        freed: TreeSize::default(),
        after: 4_096,
        met: false,
        yielded,
        kept: kept_counts(),
    }
}

/// A report built by hand, with every field.
fn report(failed: u64, by_size: Option<BySize>) -> PruneReport {
    PruneReport {
        daemon_log: DaemonLog::NotKept,
        swept: Swept {
            parked: 0,
            temporary: 0,
            freed: TreeSize::default(),
            failed: 0,
        },
        by_age: Some(ByAge {
            visited: 1,
            runs: 0,
            logs: 0,
            freed_runs: TreeSize::default(),
            freed_logs: TreeSize::default(),
            kept: kept_counts(),
        }),
        by_size,
        foreign: ForeignEntries::default(),
        noted: vec![KeptRun {
            run: r(0),
            standing: RunStanding::Leftover,
        }],
        failures: Vec::new(),
        failed,
    }
}

/// The text of `Incomplete` for a report, which must not be complete.
fn incomplete_text(report: PruneReport) -> String {
    assert!(!report.is_complete(), "{report:?}");
    CleanupError::Incomplete {
        report: Box::new(report),
    }
    .to_string()
}

#[test]
fn case_01_every_name_of_section_5_is_exported_with_its_form_its_value_and_its_text() {
    // The constants (section 5.1).
    let prefix: &str = STEP_VAR_PREFIX;
    assert_eq!(prefix, "PERO_VAR_");
    let keys: [&str; 4] = [DATA_ROOT_VAR, KEEP_LOGS_VAR, KEEP_RUNS_VAR, MAX_SIZE_MB_VAR];
    assert_eq!(
        keys,
        [
            "PRUNE_DATA_ROOT",
            "PRUNE_KEEP_LOGS",
            "PRUNE_KEEP_RUNS",
            "PRUNE_MAX_SIZE_MB"
        ]
    );
    let file: &str = DAEMON_LOG_FILE;
    assert_eq!(file, "daemon.log");
    let max: u64 = DAEMON_LOG_MAX_BYTES;
    assert_eq!(max, 16_777_216);
    let keep: u64 = DAEMON_LOG_KEEP_BYTES;
    assert_eq!(keep, 4_194_304);
    let notes: usize = REPORT_NOTES_MAX;
    assert_eq!(notes, 20);

    // The values and what they derive (sections 5.2 to 5.6).
    a_value::<PruneArgs>();
    a_copy::<PruneArgs>();
    a_value::<PruneSettings>();
    a_value::<PruneContext>();
    a_value::<DaemonLogLimits>();
    a_copy::<DaemonLogLimits>();
    a_default::<DaemonLogLimits>();
    printed::<PruneReport>();
    a_value::<DaemonLog>();
    a_copy::<DaemonLog>();
    a_value::<Swept>();
    a_copy::<Swept>();
    a_default::<Swept>();
    a_value::<KeptCounts>();
    a_copy::<KeptCounts>();
    a_default::<KeptCounts>();
    a_value::<ByAge>();
    a_copy::<ByAge>();
    a_default::<ByAge>();
    a_value::<BySize>();
    a_copy::<BySize>();
    a_value::<KeptRun>();
    a_value::<StepVarsError>();
    a_value::<SettingsError>();
    a_copy::<SettingsError>();

    // The errors (sections 5.3 and 5.7).
    an_error::<StepVarsError>();
    an_error::<CleanupError>();
    an_error::<SettingsError>();
    an_error::<RootError>();
    an_error::<StopError>();
    an_error::<FailureError>();
    an_error::<DaemonLogError>();

    // The functions, with their signatures.
    let _: fn(&Config) -> PruneSettings = PruneSettings::from_config;
    let _: FromStep<String> = PruneSettings::from_step::<Vec<(String, String)>, String, String>;
    let _: FromStep<OsString> =
        PruneSettings::from_step::<Vec<(OsString, OsString)>, OsString, OsString>;
    // The report of a cleanup that stopped or is not complete is boxed.
    let _: fn(StopError, Box<PruneReport>) -> CleanupError =
        |source, report| CleanupError::Stopped { source, report };
    let _: fn(Box<PruneReport>) -> CleanupError = |report| CleanupError::Incomplete { report };
    let _: fn(&Config) -> Vec<(&'static str, String)> = step_vars;
    let _: fn(&str) -> String = daemon_log_path;
    let _: fn(&PruneReport) -> TreeSize = PruneReport::freed;
    let _: fn(&PruneReport) -> u64 = PruneReport::freed_bytes;
    let _: fn(&PruneReport) -> bool = PruneReport::is_complete;

    // Every struct with its fields.
    let args = PruneArgs { step: true };
    assert!(args.step);
    let settings = PruneSettings {
        data_root: "/d".to_owned(),
        keep_logs: None,
        keep_runs: Some(pero_contracts::Duration::from_secs(60)),
        max_size_bytes: Some(1),
    };
    let limits = DaemonLogLimits {
        max_bytes: 10,
        keep_bytes: 5,
    };
    let context = PruneContext {
        now: Timestamp::UNIX_EPOCH,
        platform: Platform::Linux,
        user: 501,
        home: Some("/home/u".to_owned()),
        daemon_log: limits,
    };
    assert_eq!(settings.clone(), settings);
    assert_eq!(context.clone(), context);

    // Every enum with all its variants.
    let logs = [
        DaemonLog::NotKept,
        DaemonLog::Absent,
        DaemonLog::Within { bytes: 1 },
        DaemonLog::Trimmed {
            before: 2,
            after: 1,
        },
        DaemonLog::Refused,
        DaemonLog::NotReached,
    ];
    assert_eq!(
        logs.map(daemon_log_variant),
        [
            "NotKept",
            "Absent",
            "Within",
            "Trimmed",
            "Refused",
            "NotReached"
        ]
    );

    let missing = StepVarsError::Missing {
        variable: "PERO_VAR_PRUNE_DATA_ROOT",
    };
    assert_eq!(step_vars_variant(&missing), "Missing");
    assert_eq!(
        missing.to_string(),
        "the step variable PERO_VAR_PRUNE_DATA_ROOT is not set: pero prune --step runs only as \
         a step of the built-in cleanup workflow"
    );

    let zero = SettingsError::ZeroRule { rule: "keep_logs" };
    assert_eq!(settings_variant(zero), "ZeroRule");
    assert_eq!(
        zero.to_string(),
        "the retention rule keep_logs is zero: a rule that is not set is left out"
    );

    let not_owner = RootError::NotOwner {
        path: "/d".to_owned(),
        owner: 501,
        user: 502,
    };
    assert_eq!(root_variant(&not_owner), "NotOwner");
    assert_eq!(
        not_owner.to_string(),
        "the data root /d belongs to the user 501, and the cleanup runs as the user 502: run it \
         as the user of the daemon"
    );
    let home_folder = RootError::HomeFolder {
        path: "/home/u".to_owned(),
        home: "/home/u/".to_owned(),
    };
    assert_eq!(root_variant(&home_folder), "HomeFolder");
    assert_eq!(
        home_folder.to_string(),
        "the data root \"/home/u\" is the home folder \"/home/u/\" or a folder above it"
    );
    let file_system_root = RootError::FileSystemRoot {
        path: "//".to_owned(),
    };
    assert_eq!(root_variant(&file_system_root), "FileSystemRoot");
    assert_eq!(
        file_system_root.to_string(),
        "the data root \"//\" is the root of the file system"
    );
    let inspect = RootError::Inspect {
        path: "/h".to_owned(),
        source: io::Error::other("refused by the test"),
    };
    assert_eq!(root_variant(&inspect), "Inspect");
    assert_eq!(
        inspect.to_string(),
        "cannot look at /h, which the checks of the data root need"
    );

    let several = DaemonLogError::SeveralNames {
        path: "/d/daemon.log".to_owned(),
        names: 2,
    };
    assert_eq!(daemon_log_error_variant(&several), "SeveralNames");
    assert_eq!(
        several.to_string(),
        "the log of the daemon /d/daemon.log has 2 names"
    );

    let run = FailureError::Run {
        run: r(0),
        source: PruneError::NotAFolder {
            path: "/d/runs".to_owned(),
        },
    };
    assert_eq!(failure_variant(&run), "Run");
    assert_eq!(
        run.to_string(),
        "cannot remove the run team/portal-export/2026-12-10T03-00-00Z_0000"
    );
    let of_the_log: FailureError = several.into();
    assert_eq!(failure_variant(&of_the_log), "DaemonLog");

    let stop: StopError = PruneError::NotAFolder {
        path: "/d/runs".to_owned(),
    }
    .into();
    assert_eq!(stop_variant(&stop), "Store");
    let stop: StopError = ListRunsError::NotAFolder {
        path: "/d/runs".to_owned(),
    }
    .into();
    assert_eq!(stop_variant(&stop), "List");

    let refused: CleanupError = zero.into();
    assert_eq!(cleanup_variant(&refused), "Settings");
    let refused: CleanupError = not_owner.into();
    assert_eq!(cleanup_variant(&refused), "Root");
    let stopped = CleanupError::Stopped {
        source: StopError::Output(io::Error::other("refused by the test")),
        report: Box::new(report(0, None)),
    };
    assert_eq!(cleanup_variant(&stopped), "Stopped");

    // The four texts of `Incomplete`, for reports built by hand; none of them is complete.
    let incomplete = CleanupError::Incomplete {
        report: Box::new(report(3, None)),
    };
    assert_eq!(cleanup_variant(&incomplete), "Incomplete");
    assert_eq!(
        incomplete_text(report(3, None)),
        "the cleanup is not complete: 3 of its steps failed"
    );
    assert_eq!(
        incomplete_text(report(0, Some(unmet(false)))),
        "the cleanup is not complete: the size rule is not met"
    );
    assert_eq!(
        incomplete_text(report(3, Some(unmet(false)))),
        "the cleanup is not complete: 3 of its steps failed, and the size rule is not met"
    );
    assert_eq!(
        incomplete_text(report(0, Some(unmet(true)))),
        "the cleanup is not complete: the size rule was left to another cleanup"
    );
}

#[test]
fn case_02_a_outside_a_runtime_the_future_is_ready_at_its_first_poll() {
    let tmp = Tmp::new();
    base(&tmp.store());
    let before = tmp.seen();

    // `clean` polls the future once and fails the test when it is not ready.
    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();
    assert!(report.is_complete());
    assert_eq!(lines.len(), 5, "{lines:#?}");
    tmp.assert_gone(
        &before,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20))],
        "the cleanup",
    );
}

#[tokio::test(flavor = "local")]
async fn case_02_b_on_a_runtime_the_result_is_the_same() {
    // On the runtime, awaited.
    let on = Tmp::new();
    base(&on.store());
    on.assert_inside(on.root());
    let settings = on.age();
    let context = on.ctx();
    let mut out = Vec::new();
    let awaited = prune(&settings, &context, &mut out).await;
    let awaited = match awaited {
        Ok(report) => report,
        Err(error) => panic!("the cleanup on a runtime failed: {error:?}"),
    };
    let awaited_lines = lines_of(&out);

    // The same call on a second, equal start state, outside a runtime, through `ready`.
    let off = Tmp::new();
    base(&off.store());
    let (polled, polled_lines) = outside_runtime(|| {
        off.assert_inside(off.root());
        let mut out = Vec::new();
        let result = ready(prune(&off.age(), &off.ctx(), &mut out));
        let report = match result {
            Ok(report) => report,
            Err(error) => panic!("the cleanup outside a runtime failed: {error:?}"),
        };
        (report, lines_of(&out))
    });

    // The same lines: the first names the data root, which differs, and the numbers written
    // `<…>` are those of the report of each call. The space on disk of two data roots is not
    // compared: the conventions compare `on_disk` only where a case names it.
    let lines_for = |tmp: &Tmp, report: &PruneReport| {
        let by_age = report.by_age.unwrap();
        head_and(
            &tmp.age(),
            &[
                SWEPT0.to_owned(),
                format!(
                    "by age: visited=3 runs=1 logs=1 freed={} active=0 unfinished=0 blocked=0 \
                     unusable=0",
                    by_age.freed_runs.on_disk + by_age.freed_logs.on_disk
                ),
                format!("freed: {} bytes", report.freed_bytes()),
            ],
        )
    };
    assert_eq!(awaited_lines, lines_for(&on, &awaited));
    assert_eq!(polled_lines, lines_for(&off, &polled));
    assert_eq!(awaited_lines.len(), polled_lines.len());
    let (one, other) = (awaited.by_age.unwrap(), polled.by_age.unwrap());
    assert_eq!(
        (one.visited, one.runs, one.logs, one.kept),
        (other.visited, other.runs, other.logs, other.kept)
    );
    assert_weight(one.freed_runs, other.freed_runs, "the run folders");
    assert_weight(one.freed_logs, other.freed_logs, "the logs");
    assert_weight(awaited.freed(), polled.freed(), "everything that was freed");
    assert!(awaited.is_complete() && polled.is_complete());

    // Equal trees.
    assert!(
        on.seen() == off.seen(),
        "the two trees differ in {:?}",
        on.seen().differences(&off.seen())
    );
}

#[test]
fn case_03_the_path_of_the_log_of_the_daemon_and_the_default_bounds() {
    for data_root in [
        "/var/lib/pero/data",
        "/var/lib/pero/data/",
        "/var/lib/pero/data///",
    ] {
        assert_eq!(
            daemon_log_path(data_root),
            "/var/lib/pero/data/daemon.log",
            "{data_root:?}"
        );
    }
    let limits = DaemonLogLimits::default();
    assert_eq!(limits.max_bytes, 16_777_216);
    assert_eq!(limits.keep_bytes, 4_194_304);
}
