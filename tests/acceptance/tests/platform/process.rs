//! Cases 32 to 41: process ids, the text of a process start, and the start and the liveness
//! of real processes (specification, PI1 to PI3 and PS1 to PS9).
//!
//! The helper processes are `sleep 30` and `true`. A test waits only for the exit of its child
//! or for a state that it polls for; a `sleep 30` ends by itself.

use std::fs;

use pero_contracts::Clock;
use pero_platform::{
    Pid, PidError, Platform, ProcessError, ProcessStart, ProcessStartError, SystemClock,
    process_is_alive, process_start,
};

use crate::support::{HUGE, Started, ended, is_root, other, pid, pid_of, quiet, start_of};

/// `process_is_alive` when it must answer.
fn alive(pid: Pid, start: &ProcessStart) -> bool {
    match process_is_alive(pid, start) {
        Ok(alive) => alive,
        Err(error) => panic!("process_is_alive({pid}, {start}) failed: {error}"),
    }
}

/// `process_start` when it must answer.
fn start_or_none(pid: Pid) -> Option<ProcessStart> {
    match process_start(pid) {
        Ok(start) => start,
        Err(error) => panic!("process_start({pid}) failed: {error}"),
    }
}

#[test]
fn case_32_a_process_id_is_a_number_from_one_to_the_largest_id() {
    assert_eq!(Pid::new(0), Err(PidError::OutOfRange { raw: 0 }));
    assert_eq!(Pid::new(1).map(Pid::get), Ok(1));
    assert_eq!(Pid::new(HUGE).map(Pid::get), Ok(HUGE));
    assert_eq!(
        Pid::new(HUGE + 1),
        Err(PidError::OutOfRange { raw: 2_147_483_648 })
    );
    assert_eq!(
        Pid::new(u32::MAX),
        Err(PidError::OutOfRange { raw: 4_294_967_295 })
    );
}

#[test]
fn case_33_ids_print_as_decimal_order_as_numbers_and_know_the_own_process() {
    assert_eq!(pid(4242).to_string(), "4242");
    // As texts they would order the other way round.
    assert!(pid(9) < pid(10));
    assert_eq!(Pid::current().get(), std::process::id());
}

#[test]
fn case_34_the_text_of_a_process_start_is_kept_as_it_is() {
    let longest = "a".repeat(80);
    let texts = [
        "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345",
        "macos:1798167600123456",
        "a",
        longest.as_str(),
    ];

    let mut parsed = Vec::new();
    for text in texts {
        let start = match text.parse::<ProcessStart>() {
            Ok(start) => start,
            Err(error) => panic!("{text:?} was refused: {error}"),
        };
        assert_eq!(start.as_str(), text);
        assert_eq!(start.to_string(), text);
        assert_eq!(text.parse::<ProcessStart>(), Ok(start.clone()));
        parsed.push(start);
    }

    assert_ne!(parsed[0], parsed[1]);
}

#[test]
fn case_35_any_other_text_is_not_a_process_start() {
    let too_long = "a".repeat(81);
    let texts = [
        "",
        too_long.as_str(),
        "Linux:1",
        "linux 1",
        "linux_1",
        "linux.1",
        "é",
        "macos:1\n",
    ];

    for text in texts {
        assert_eq!(
            text.parse::<ProcessStart>(),
            Err(ProcessStartError::Malformed {
                value: text.to_owned(),
            })
        );
    }
}

#[test]
fn case_36_the_own_process_has_a_start_that_stays_the_same() {
    let me = Pid::current();

    let start = start_of(me);
    assert_eq!(start_or_none(me), Some(start.clone()));

    assert!(alive(me, &start));
    assert!(!alive(me, &other(&start)));

    assert_eq!(start.as_str().parse::<ProcessStart>(), Ok(start));
}

#[test]
fn case_37_the_text_is_what_the_system_records_for_the_process() {
    let start = start_of(Pid::current());

    match Platform::current() {
        Platform::Linux => {
            let boot_id = fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
            let stat = fs::read_to_string("/proc/self/stat").unwrap();
            // The second field is the command in parentheses and may hold spaces and
            // parentheses itself; the state, field 3, is the first piece after it.
            let (_, after_the_command) = stat.rsplit_once(')').unwrap();
            let started = after_the_command.split_whitespace().nth(19).unwrap();

            assert_eq!(
                start.as_str(),
                format!("linux:{}:{started}", boot_id.trim())
            );
        }
        Platform::Macos => {
            let Some(digits) = start.as_str().strip_prefix("macos:") else {
                panic!("{start} does not start with `macos:`");
            };
            let micros = match digits.parse::<u64>() {
                Ok(micros) => micros,
                Err(error) => panic!("{start} does not end with a number: {error}"),
            };
            let millis = i64::try_from(micros / 1000).unwrap();
            let now = SystemClock::new().now().as_unix_millis();
            let one_day = 24 * 60 * 60 * 1000;

            assert!(now - one_day <= millis, "{start} is more than a day ago");
            assert!(millis <= now + 2000, "{start} is in the future");
        }
    }
}

#[test]
fn case_38_a_child_is_alive_until_it_has_ended() {
    let mut child = Started(quiet("sleep", &["30"]).spawn().unwrap());
    let pid = pid_of(&child.0);

    let start = start_of(pid);
    assert_eq!(start_or_none(pid), Some(start.clone()));
    assert!(alive(pid, &start));
    assert!(!alive(pid, &other(&start)));

    child.0.kill().unwrap();
    child.0.wait().unwrap();

    // The child was collected: no process has this id.
    assert_eq!(start_or_none(pid), None);
    assert!(!alive(pid, &start));
}

#[test]
fn case_39_an_id_that_no_process_has_is_not_running() {
    let huge = pid(HUGE);
    let mine = start_of(Pid::current());

    assert_eq!(start_or_none(huge), None);
    assert!(!alive(huge, &mine));
}

#[test]
fn case_40_a_process_that_has_ended_and_is_not_collected_is_not_running() {
    let mut child = Started(quiet("true", &[]).spawn().unwrap());
    let pid = pid_of(&child.0);

    // Returns once the process stops counting as running, while nobody has collected it.
    ended(pid);

    assert_eq!(start_or_none(pid), None);
    let any_start: ProcessStart = "a".parse().unwrap();
    assert!(!alive(pid, &any_start));

    child.0.wait().unwrap();
}

#[test]
fn case_41_a_process_that_may_not_be_inspected_is_not_alive() {
    if is_root() {
        return;
    }
    let first = pid(1);
    let mine = start_of(Pid::current());

    assert!(!alive(first, &mine));

    let answer = process_start(first);
    match Platform::current() {
        // Linux shows the start of any process, unless `/proc` is mounted so that it hides
        // the processes of other users.
        Platform::Linux => assert!(
            matches!(answer, Ok(_) | Err(ProcessError::NotPermitted { .. })),
            "process_start(1) gave {answer:?}"
        ),
        Platform::Macos => {
            let error = match answer {
                Err(error) => error,
                Ok(start) => panic!("process_start(1) gave {start:?}, expected NotPermitted"),
            };
            assert_eq!(error.to_string(), "not permitted to look at process 1");
            match error {
                ProcessError::NotPermitted { pid } => assert_eq!(pid, first),
                other => panic!("process_start(1) gave {other:?}, expected NotPermitted"),
            }
        }
    }
}
