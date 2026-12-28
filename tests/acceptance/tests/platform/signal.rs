//! Cases 46 to 52: the termination signal and the kill signal, for one process or for a whole
//! process group (specification, SG1 to SG7).
//!
//! A test signals a group only after it has read the line that the script prints after its
//! last `&`: no process of the group is then still about to start another one (SG4). A test
//! waits only for the exit of its child, for a line of its output or for the end of its output.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::ChildStdout;

use pero_platform::{Signal, SignalError, SignalOutcome, SignalTarget, process_start, send_signal};

use crate::support::{HUGE, Started, ended, is_root, pid, pid_of, quiet, run, shell};

/// The two signals, each with its number.
const SIGNALS: [(Signal, i32); 2] = [(Signal::Terminate, 15), (Signal::Kill, 9)];

/// `send_signal` when the system must take the signal.
fn sent(target: SignalTarget, signal: Signal) {
    match send_signal(target, signal) {
        Ok(SignalOutcome::Sent) => {}
        other => panic!("send_signal({target}, {signal:?}) gave {other:?}, expected Sent"),
    }
}

/// The standard output of a child that was started with `shell`.
fn output_of(child: &mut Started) -> BufReader<ChildStdout> {
    BufReader::new(child.0.stdout.take().unwrap())
}

/// The next line of the output, without its line feed.
fn line(output: &mut BufReader<ChildStdout>) -> String {
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    line.trim_end().to_owned()
}

/// What is left of the output, read to its end: the test waits here until every process that
/// holds the pipe has ended.
fn rest(output: &mut BufReader<ChildStdout>) -> String {
    let mut rest = String::new();
    output.read_to_string(&mut rest).unwrap();
    rest
}

#[test]
fn case_46_a_signal_for_a_process_ends_it_with_that_signal() {
    for (signal, number) in SIGNALS {
        let mut child = Started(quiet("sleep", &["30"]).spawn().unwrap());
        let pid = pid_of(&child.0);

        sent(SignalTarget::Process(pid), signal);

        let status = child.0.wait().unwrap();
        assert_eq!(status.signal(), Some(number), "{signal:?}");
    }
}

#[test]
fn case_47_a_signal_for_a_group_reaches_every_process_of_the_group() {
    let script = r#"sh -c "sleep 30 & echo started; wait; echo survived" & wait"#;

    for (signal, number) in SIGNALS {
        let mut child = Started(shell(script).process_group(0).spawn().unwrap());
        let pid = pid_of(&child.0);
        let mut output = output_of(&mut child);
        assert_eq!(line(&mut output), "started");

        sent(SignalTarget::Group(pid), signal);

        // A signal for the leader alone would leave the inner shell and its `sleep`, and
        // `survived` would be printed after 30 seconds.
        assert_eq!(rest(&mut output), "", "{signal:?}");
        let status = child.0.wait().unwrap();
        assert_eq!(status.signal(), Some(number), "{signal:?}");
    }
}

#[test]
fn case_48_a_signal_for_a_process_does_not_touch_the_other_members_of_its_group() {
    let mut child = Started(
        shell("sleep 30 & echo $!; wait")
            .process_group(0)
            .spawn()
            .unwrap(),
    );
    let leader = pid_of(&child.0);
    let mut output = output_of(&mut child);
    let printed = line(&mut output);
    let member = match printed.parse::<u32>() {
        Ok(raw) => pid(raw),
        Err(error) => panic!("the script printed {printed:?}, expected a process id: {error}"),
    };

    sent(SignalTarget::Process(leader), Signal::Terminate);
    let status = child.0.wait().unwrap();
    assert_eq!(status.signal(), Some(15));

    // The member is still running.
    let answer = process_start(member);
    assert!(
        matches!(answer, Ok(Some(_))),
        "process_start of the member gave {answer:?}"
    );

    // The group whose leader has ended still takes a signal.
    sent(SignalTarget::Group(leader), Signal::Kill);
    assert_eq!(rest(&mut output), "");
}

#[test]
fn case_49_an_id_that_no_process_has_is_an_outcome_and_not_an_error() {
    let huge = pid(HUGE);

    for target in [SignalTarget::Process(huge), SignalTarget::Group(huge)] {
        for (signal, _) in SIGNALS {
            let answer = send_signal(target, signal);
            assert!(
                matches!(answer, Ok(SignalOutcome::NoSuchProcess)),
                "send_signal({target}, {signal:?}) gave {answer:?}"
            );
        }
    }
}

#[test]
fn case_50_process_1_and_its_group_are_never_signalled() {
    let first = pid(1);
    let huge = pid(HUGE);

    // The process comes before the group, and the test ends at the first wrong answer: a
    // signal for group 1 that reached the system would go to every process that the user may
    // signal, so an implementation without the refusal must fail before that call.
    for given in [SignalTarget::Process(first), SignalTarget::Group(first)] {
        for (signal, _) in SIGNALS {
            match send_signal(given, signal) {
                Err(SignalError::Protected { target }) => assert_eq!(target, given),
                other => panic!("send_signal({given}, {signal:?}) gave {other:?}"),
            }
        }
    }

    let error = send_signal(SignalTarget::Group(first), Signal::Terminate).unwrap_err();
    assert_eq!(
        error.to_string(),
        "refusing to signal process group 1: process 1 and its group are never signalled"
    );

    assert_eq!(
        SignalTarget::Process(huge).to_string(),
        "process 2147483647"
    );
    assert_eq!(
        SignalTarget::Group(huge).to_string(),
        "process group 2147483647"
    );
    assert_eq!(SignalTarget::Group(huge).pid(), huge);
    assert_eq!(SignalTarget::Process(first).pid(), first);
}

#[test]
fn case_51_a_process_or_a_group_that_has_ended_and_is_not_collected_gives_no_error() {
    let mut child = Started(quiet("true", &[]).spawn().unwrap());
    let pid = pid_of(&child.0);
    ended(pid);
    let answer = send_signal(SignalTarget::Process(pid), Signal::Kill);
    assert!(answer.is_ok(), "for the process: {answer:?}");
    child.0.wait().unwrap();

    // On macOS the system answers “not permitted” for such a group; the result is `Ok` all
    // the same.
    let mut child = Started(quiet("true", &[]).process_group(0).spawn().unwrap());
    let pid = pid_of(&child.0);
    ended(pid);
    let answer = send_signal(SignalTarget::Group(pid), Signal::Kill);
    assert!(answer.is_ok(), "for the group: {answer:?}");
    child.0.wait().unwrap();
}

#[test]
fn case_52_a_process_of_root_may_not_be_signalled_by_another_user() {
    if is_root() {
        return;
    }
    // One `-o` for each column: `ps` on Linux may print a single column for the form with
    // commas.
    let Some(listing) = run("ps", &["-A", "-o", "pid=", "-o", "ruid=", "-o", "uid="]) else {
        return;
    };
    let of_root = listing.lines().filter_map(|line| {
        let mut columns = line.split_whitespace();
        let id = columns.next()?.parse::<u32>().ok()?;
        let real = columns.next()?;
        let effective = columns.next()?;
        (real == "0" && effective == "0" && id > 1).then_some(id)
    });
    let Some(lowest) = of_root.min() else {
        return;
    };
    let given = SignalTarget::Process(pid(lowest));

    let error = match send_signal(given, Signal::Terminate) {
        Err(error) => error,
        Ok(outcome) => panic!("send_signal({given}, Terminate) gave {outcome:?}"),
    };

    assert_eq!(
        error.to_string(),
        format!("not permitted to signal process {lowest}")
    );
    match error {
        SignalError::NotPermitted { target } => assert_eq!(target, given),
        other => panic!("expected SignalError::NotPermitted, got {other:?}"),
    }
}
