//! Cases 1 to 3: the names at the crate root, the derives and bounds of section 5, and the
//! texts of the errors (specification, G1, G3, CE1 and section 5).

use std::any::type_name;
use std::collections::HashSet;
use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration as StdDuration;

use pero_contracts::{Clock, SharedClock, Timestamp, TimestampError};
use pero_platform::{
    AtomicWriteError, ClockError, FileClock, HostNameError, Pid, PidError, Platform, ProcessError,
    ProcessStart, ProcessStartError, Signal, SignalError, SignalOutcome, SignalTarget, SystemClock,
    TEST_CLOCK_ENV, User, UserError, clock_from_env, current_uid, host_name, process_is_alive,
    process_start, send_signal, user_by_uid, write_atomic,
};

use crate::support::{pid, t0};

#[test]
fn case_01_the_crate_root_exports_every_item_of_section_5() {
    let types = [
        type_name::<Platform>(),
        type_name::<SystemClock>(),
        type_name::<FileClock>(),
        type_name::<ClockError>(),
        type_name::<Pid>(),
        type_name::<PidError>(),
        type_name::<ProcessStart>(),
        type_name::<ProcessStartError>(),
        type_name::<ProcessError>(),
        type_name::<Signal>(),
        type_name::<SignalTarget>(),
        type_name::<SignalOutcome>(),
        type_name::<SignalError>(),
        type_name::<User>(),
        type_name::<UserError>(),
        type_name::<HostNameError>(),
        type_name::<AtomicWriteError>(),
    ];
    assert!(types.iter().all(|name| !name.is_empty()));

    // The functions, each with the signature of section 5.
    let _: fn() -> Result<SharedClock, ClockError> = clock_from_env;
    let _: fn(Pid) -> Result<Option<ProcessStart>, ProcessError> = process_start;
    let _: fn(Pid, &ProcessStart) -> Result<bool, ProcessError> = process_is_alive;
    let _: fn(SignalTarget, Signal) -> Result<SignalOutcome, SignalError> = send_signal;
    let _: fn() -> u32 = current_uid;
    let _: fn(u32) -> Result<Option<User>, UserError> = user_by_uid;
    let _: fn() -> Result<String, HostNameError> = host_name;
    let _: fn(&std::path::Path, &[u8]) -> Result<(), AtomicWriteError> = write_atomic;

    // The four constants.
    let variable: &str = TEST_CLOCK_ENV;
    assert_eq!(variable, "PERO_TEST_CLOCK");
    let longest_wait: StdDuration = SystemClock::MAX_TIMER_WAIT;
    assert_eq!(longest_wait, StdDuration::from_secs(30));
    let poll_interval: StdDuration = FileClock::POLL_INTERVAL;
    assert_eq!(poll_interval, StdDuration::from_millis(10));
    let longest_text: usize = ProcessStart::MAX_LEN;
    assert_eq!(longest_text, 80);
}

fn send_sync_static<T: Send + Sync + 'static>() {}
fn value<T: Debug + Clone + Copy + PartialEq + Eq + Hash>() {}
fn ordered<T: PartialOrd + Ord>() {}
fn text_value<T: Debug + Clone + PartialEq + Eq + Hash>() {}
fn comparable<T: Debug + Clone + PartialEq + Eq>() {}
fn printable<T: Debug + Clone>() {}
fn unit<T: Debug + Clone + Copy + Default>() {}

fn time_of<C: Clock>(clock: C) -> Timestamp {
    clock.now()
}

#[test]
fn case_02_the_types_have_the_derives_and_the_bounds_of_section_5() {
    send_sync_static::<Platform>();
    send_sync_static::<SystemClock>();
    send_sync_static::<FileClock>();
    send_sync_static::<Pid>();
    send_sync_static::<ProcessStart>();
    send_sync_static::<Signal>();
    send_sync_static::<SignalTarget>();
    send_sync_static::<SignalOutcome>();
    send_sync_static::<User>();

    // The derives, as section 5 lists them.
    value::<Platform>();
    value::<Pid>();
    ordered::<Pid>();
    value::<Signal>();
    value::<SignalTarget>();
    value::<SignalOutcome>();
    text_value::<ProcessStart>();
    comparable::<User>();
    comparable::<PidError>();
    comparable::<ProcessStartError>();
    unit::<SystemClock>();
    printable::<FileClock>();

    // Three constructors that can be used in a constant.
    const SYSTEM: Platform = Platform::current();
    const FIRST: Result<Pid, PidError> = Pid::new(1);
    const CLOCK: SystemClock = SystemClock::new();
    assert_eq!(SYSTEM, Platform::current());
    assert_eq!(FIRST.map(Pid::get), Ok(1));

    let seven = pid(7);
    let mut set = HashSet::new();
    set.insert((
        Platform::current(),
        seven,
        Signal::Kill,
        SignalTarget::Group(seven),
        SignalOutcome::Sent,
    ));
    set.insert((
        Platform::current(),
        seven,
        Signal::Kill,
        SignalTarget::Group(seven),
        SignalOutcome::Sent,
    ));
    set.insert((
        Platform::current(),
        seven,
        Signal::Terminate,
        SignalTarget::Process(seven),
        SignalOutcome::NoSuchProcess,
    ));
    assert_eq!(set.len(), 2);

    let user = User {
        uid: 501,
        name: "ada".to_owned(),
        groups: vec!["staff".to_owned(), "wheel".to_owned()],
    };
    let clone = user.clone();
    assert_eq!(clone, user);
    assert_eq!(clone.uid, 501);
    assert_eq!(clone.name, "ada");
    assert_eq!(clone.groups, ["staff", "wheel"]);

    // Both clocks are clocks, and the system clock has a default.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clock");
    std::fs::write(&path, "2026-12-25T03:00:00Z").unwrap();
    let file_clock = FileClock::open(&path).unwrap();
    assert_eq!(time_of(file_clock), t0());
    assert!(time_of(CLOCK) > Timestamp::UNIX_EPOCH);
    // Written in this form because the linter rejects `SystemClock::default()` for a unit
    // struct.
    assert!(time_of(<SystemClock as Default>::default()) > Timestamp::UNIX_EPOCH);

    let shared: SharedClock = Arc::new(SystemClock::new());
    assert!(shared.now() > Timestamp::UNIX_EPOCH);
}

/// The text of an error and whether it has a source. The bound is the one of G3.
fn described<E: Error + Send + Sync + 'static>(error: E) -> (String, bool) {
    (error.to_string(), error.source().is_some())
}

fn cause() -> std::io::Error {
    std::io::Error::other("cause")
}

#[test]
fn case_03_every_error_prints_the_text_of_section_5_and_keeps_its_source() {
    let seven = pid(7);
    let stat = || PathBuf::from("/proc/7/stat");
    let temp = || PathBuf::from("/d/.f.tmp");
    let file = || PathBuf::from("/d/f");
    let with_source = |text: &str| (text.to_owned(), true);
    let without_source = |text: &str| (text.to_owned(), false);

    // ClockError
    assert_eq!(
        described(ClockError::Read {
            path: file(),
            source: cause(),
        }),
        with_source("cannot read the test clock file /d/f")
    );
    let not_a_timestamp: TimestampError = "soon".parse::<Timestamp>().unwrap_err();
    assert_eq!(
        described(ClockError::Malformed {
            path: file(),
            source: not_a_timestamp,
        }),
        with_source("the test clock file /d/f does not hold a timestamp")
    );

    // PidError
    assert_eq!(
        described(PidError::OutOfRange { raw: 0 }),
        without_source("process id 0 is not valid: a process id is a number from 1 to 2147483647")
    );

    // ProcessStartError
    assert_eq!(
        described(ProcessStartError::Malformed {
            value: "A b".to_owned(),
        }),
        without_source(
            "process start \"A b\" is malformed: expected 1 to 80 characters from a to z, \
             0 to 9, ':' and '-'"
        )
    );

    // ProcessError
    assert_eq!(
        described(ProcessError::NotPermitted { pid: seven }),
        without_source("not permitted to look at process 7")
    );
    assert_eq!(
        described(ProcessError::Read {
            pid: seven,
            path: stat(),
            source: cause(),
        }),
        with_source("cannot read /proc/7/stat to look at process 7")
    );
    assert_eq!(
        described(ProcessError::Malformed {
            pid: seven,
            path: stat(),
        }),
        without_source("cannot parse /proc/7/stat to look at process 7")
    );
    assert_eq!(
        described(ProcessError::Os {
            pid: seven,
            source: cause(),
        }),
        with_source("the system cannot describe process 7")
    );

    // SignalError
    assert_eq!(
        described(SignalError::Protected {
            target: SignalTarget::Process(pid(1)),
        }),
        without_source("refusing to signal process 1: process 1 and its group are never signalled")
    );
    assert_eq!(
        described(SignalError::NotPermitted {
            target: SignalTarget::Group(seven),
        }),
        without_source("not permitted to signal process group 7")
    );
    assert_eq!(
        described(SignalError::Os {
            target: SignalTarget::Process(seven),
            source: cause(),
        }),
        with_source("cannot signal process 7")
    );

    // UserError
    assert_eq!(
        described(UserError::Lookup {
            uid: 501,
            source: cause(),
        }),
        with_source("cannot look up the user with id 501")
    );
    assert_eq!(
        described(UserError::NameNotUtf8 {
            uid: 501,
            name: "a\u{fffd}".to_owned(),
        }),
        // The character U+FFFD itself stands between the quotes.
        without_source("the name \"a\u{fffd}\" of the user with id 501 is not valid UTF-8")
    );
    assert_eq!(
        described(UserError::Groups {
            name: "ada".to_owned(),
            source: cause(),
        }),
        with_source("cannot look up the groups of the user \"ada\"")
    );

    // HostNameError
    assert_eq!(
        described(HostNameError::Os { source: cause() }),
        with_source("cannot read the host name")
    );
    assert_eq!(
        described(HostNameError::NotUtf8 {
            name: "h\u{fffd}".to_owned(),
        }),
        without_source("the host name \"h\u{fffd}\" is not valid UTF-8")
    );

    // AtomicWriteError
    assert_eq!(
        described(AtomicWriteError::NoFileName {
            path: PathBuf::from("/"),
        }),
        without_source("cannot write to /: the path has no file name")
    );
    assert_eq!(
        described(AtomicWriteError::Create {
            temp: temp(),
            source: cause(),
        }),
        with_source("cannot create the temporary file /d/.f.tmp")
    );
    assert_eq!(
        described(AtomicWriteError::Write {
            temp: temp(),
            source: cause(),
        }),
        with_source("cannot write the temporary file /d/.f.tmp")
    );
    assert_eq!(
        described(AtomicWriteError::Rename {
            temp: temp(),
            path: file(),
            source: cause(),
        }),
        with_source("cannot rename /d/.f.tmp to /d/f")
    );
}
