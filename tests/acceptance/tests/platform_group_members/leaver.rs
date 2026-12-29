//! Case 7: a process that the leader started and that is in another group is no member of the
//! group of the leader (specification, M4, M1, N4).
//!
//! The leader is this test executable, started again to run one helper test and nothing else.
//! The helper starts a process in a group of its own and ends without waiting for it.

use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

use pero_platform::process_start;

use crate::support::{
    collect, ended, expect_look, let_go, lines, must_start, next_line, pid, pid_of,
};

/// The full name of the helper test, as `--exact` takes it.
const HELPER: &str = "leaver::helper_of_case_07_starts_a_process_in_a_group_of_its_own";

/// The helper does its work only when this variable is set.
const MARKER: &str = "PERO_017_LEAVE";

/// What the helper prints before the id of the process it started.
const PRINTED: &str = "leaver=";

/// Not a test case: the leader of case 7. Without the marker variable it does nothing. With it,
/// it starts `sh -c 'read line' pero-017-leaver` in a group of its own, with the standard input
/// that it inherited, which is the pipe of the test that started it, prints the id of that
/// process and returns without waiting, so this process ends and the other one lives on until
/// the test lets go of the pipe.
#[test]
#[allow(
    clippy::zombie_processes,
    reason = "the case is that this process ends while the one it started lives on: the system adopts and collects that one when the test lets go of its pipe"
)]
fn helper_of_case_07_starts_a_process_in_a_group_of_its_own() {
    if std::env::var_os(MARKER).is_none() {
        return;
    }
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("read line")
        .arg("pero-017-leaver")
        .stdin(Stdio::inherit())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let child = must_start(&mut command);
    println!("{PRINTED}{}", child.id());
}

/// Case 7: the leader has ended and is held; the process that it started into another group is
/// no member of the group of the leader, and it is a member of the group that it leads.
#[test]
fn case_07_a_process_that_left_the_group_is_no_member() {
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => panic!("case 7: the path of the test executable cannot be read: {error}"),
    };
    let mut command = Command::new(executable);
    command
        .args(["--exact", HELPER, "--nocapture", "--test-threads=1"])
        .env(MARKER, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    let mut leader = must_start(&mut command);
    let group = pid_of(&leader);

    // The test harness of the helper writes its own text before the line of the helper, on the
    // same line: the id is the number after the last `leaver=`.
    let mut printed = lines(&mut leader);
    let Some(line) = next_line(&mut printed, PRINTED) else {
        panic!("case 7: the helper ended without a line with {PRINTED:?}");
    };
    let leaver = match line
        .rsplit_once(PRINTED)
        .map(|(_, number)| number.trim().parse::<u32>())
    {
        Some(Ok(raw)) => pid(raw),
        _ => panic!("case 7: the helper printed {line:?}, expected {PRINTED:?} and an id"),
    };

    ended(group);
    match process_start(leaver) {
        Ok(Some(_)) => {}
        answer => panic!(
            "case 7: process_start({leaver}) gave {answer:?}, the process that left must run"
        ),
    }
    expect_look(
        group,
        false,
        "case 7 (a), the leader has ended and is held, and the process it started is in another group",
    );
    expect_look(
        leaver,
        true,
        "case 7 (b), the process that left leads a group of its own",
    );

    let_go(&mut leader);
    ended(leaver);
    expect_look(leaver, false, "case 7 (c), the process that left has ended");

    // The leader was seen ended above.
    collect(&mut leader);
}
