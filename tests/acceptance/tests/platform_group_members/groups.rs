//! Cases 3 to 6, 8, 9, 12 and 13: real groups in the states that the wrapper meets
//! (specification, A1 to A4, M1 to M6, G4, N4, N10; finding F18 (a) of 120).
//!
//! Every process here is `sh -c 'read line'`, which runs until the test lets go of the pipe
//! that is its standard input. No test signals anything.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

use pero_platform::{Pid, process_start};

use crate::support::{
    HUGE, collect, ended, expect_look, group_number, let_go, lines, look, must_start, next_line,
    output, pid, pid_of, report, script, start, waiter,
};

/// Case 3: an id that no process group has, asked twice.
#[test]
fn case_03_an_id_that_no_group_has_gives_no() {
    expect_look(pid(HUGE), false, "case 3, the first look");
    expect_look(pid(HUGE), false, "case 3, the second look");
}

/// Case 4: the leader runs; it has ended and the test holds it; it is collected.
#[test]
fn case_04_a_leader_that_runs_then_has_ended_and_is_held_then_is_collected() {
    let mut leader = must_start(waiter("pero-017-leader").process_group(0));
    let group = pid_of(&leader);

    expect_look(group, true, "case 4 (a), the leader runs, the first look");
    expect_look(group, true, "case 4 (a), the leader runs, the second look");

    let_go(&mut leader);
    ended(group);
    expect_look(
        group,
        false,
        "case 4 (b), the leader has ended and the test holds it, the first look",
    );
    expect_look(
        group,
        false,
        "case 4 (b), the leader has ended and the test holds it, the second look",
    );

    collect(&mut leader);
    expect_look(group, false, "case 4 (c), the leader is collected");
}

/// Case 5: the leader has ended and is held while another member runs. This is the state that
/// finding F18 (a) of 120 asks for by name.
#[test]
fn case_05_the_ended_held_leader_with_a_member_that_runs_gives_yes() {
    // The shell starts a member that reads the pipe of the test through descriptor 3, prints
    // the id of that member and ends.
    let mut leader = must_start(
        script(
            "exec 3<&0; sh -c 'read line <&3' pero-017-member & echo $!",
            "pero-017-leader",
        )
        .process_group(0),
    );
    let group = pid_of(&leader);

    let mut printed = lines(&mut leader);
    let Some(line) = next_line(&mut printed, "") else {
        panic!("case 5: the leader ended without printing the id of its member");
    };
    let member = match line.trim().parse::<u32>() {
        Ok(raw) => pid(raw),
        Err(_) => panic!("case 5: the leader printed {line:?}, expected the id of its member"),
    };

    ended(group);
    match process_start(member) {
        Ok(Some(_)) => {}
        answer => panic!("case 5: process_start({member}) gave {answer:?}, the member must run"),
    }
    expect_look(
        group,
        true,
        "case 5 (a), the leader has ended and is held while another member runs",
    );

    let_go(&mut leader);
    ended(member);
    expect_look(group, false, "case 5 (b), the member has ended too");

    // The leader was seen ended above.
    collect(&mut leader);
    expect_look(group, false, "case 5 (c), the leader is collected");
}

/// Case 6: the id of a running process that leads no group names no group.
#[test]
fn case_06_a_running_process_whose_id_names_no_group_gives_no() {
    // Not in a group of its own: the child is in the group of the test.
    let mut child = must_start(&mut waiter("pero-017-plain"));
    let id = pid_of(&child);

    expect_look(id, false, "case 6, a running process that leads no group");

    let_go(&mut child);
    ended(id);
    collect(&mut child);
}

/// Case 8: the caller is a member of its own group. The case needs the program `ps`, on both
/// systems, and fails without it.
#[test]
fn case_08_the_test_process_is_a_member_of_its_own_group() {
    let own = std::process::id().to_string();
    let printed = match output(Command::new("ps").args(["-o", "pgid=", "-p", &own])) {
        Ok(printed) => printed,
        Err(error) => {
            panic!("case 8 needs the program ps, which could not be started: {error}")
        }
    };
    let group = match printed.trim().parse::<u32>().map(Pid::new) {
        Ok(Ok(group)) => group,
        _ => panic!("case 8 needs a process group from ps, which printed {printed:?}"),
    };

    expect_look(group, true, "case 8, the group of the test process itself");
}

/// Case 9: a group of seventy, more processes than the first list buffer of macOS holds.
#[test]
fn case_09_a_group_of_seventy_in_which_all_but_one_have_ended_and_are_held() {
    let mut leader = must_start(waiter("pero-017-leader").process_group(0));
    let group = pid_of(&leader);
    let mut members: Vec<Child> = (0..69)
        .map(|_| must_start(waiter("pero-017-member").process_group(group_number(group))))
        .collect();

    expect_look(group, true, "case 9 (a), seventy processes that run");

    // One member is kept aside; which one means nothing, as the order of a list of the system
    // means nothing (MA2).
    let Some(mut kept) = members.pop() else {
        panic!("case 9: no member was started");
    };
    let_go(&mut leader);
    for member in &mut members {
        let_go(member);
    }
    ended(group);
    for member in &members {
        ended(pid_of(member));
    }
    expect_look(
        group,
        true,
        "case 9 (b), the leader and 68 members have ended and are held, and one member runs",
    );

    let_go(&mut kept);
    ended(pid_of(&kept));
    expect_look(
        group,
        false,
        "case 9 (c), seventy processes that have ended and are held",
    );

    // All seventy were seen ended above.
    collect(&mut leader);
    for member in &mut members {
        collect(member);
    }
    collect(&mut kept);
    expect_look(group, false, "case 9 (d), all seventy are collected");
}

/// Case 12: a process that joins the group of an ended, held leader counts (N10). When the
/// system refuses the join there is nothing to look at: the case reports and passes.
#[test]
fn case_12_a_process_that_joins_the_group_of_an_ended_held_leader_counts() {
    let mut leader = must_start(waiter("pero-017-leader").process_group(0));
    let group = pid_of(&leader);

    let_go(&mut leader);
    ended(group);
    expect_look(group, false, "case 12 (a), the ended, held leader alone");

    let mut member = match start(waiter("pero-017-member").process_group(group_number(group))) {
        Ok(member) => member,
        Err(error) => {
            // The leader was seen ended above.
            collect(&mut leader);
            report(12, &format!("the system refused the join: {error}"));
            return;
        }
    };
    expect_look(
        group,
        true,
        "case 12 (b), a process joined the group of the ended, held leader",
    );

    let_go(&mut member);
    ended(pid_of(&member));
    expect_look(
        group,
        false,
        "case 12 (c), the process that joined has ended",
    );

    collect(&mut member);
    collect(&mut leader);
}

/// Case 13: looks from four threads at the same time do not disturb each other (G4).
#[test]
fn case_13_looks_from_four_threads_at_once_agree() {
    let mut leader = must_start(waiter("pero-017-leader").process_group(0));
    let group = pid_of(&leader);

    let threads: Vec<_> = (0..4)
        .map(|thread| {
            std::thread::spawn(move || -> Result<(), String> {
                for round in 0..200 {
                    match look(group) {
                        Ok(true) => {}
                        answer => {
                            return Err(format!(
                                "thread {thread}, round {round}: the group of the running leader gave {answer:?}, expected Ok(true)"
                            ));
                        }
                    }
                    match look(pid(HUGE)) {
                        Ok(false) => {}
                        answer => {
                            return Err(format!(
                                "thread {thread}, round {round}: the id {HUGE} gave {answer:?}, expected Ok(false)"
                            ));
                        }
                    }
                }
                Ok(())
            })
        })
        .collect();
    let mut failures = Vec::new();
    for thread in threads {
        match thread.join() {
            Ok(Ok(())) => {}
            Ok(Err(failure)) => failures.push(failure),
            Err(_) => failures.push(String::from("a thread panicked")),
        }
    }
    assert!(failures.is_empty(), "case 13: {failures:#?}");

    let_go(&mut leader);
    ended(group);
    expect_look(group, false, "case 13, the leader has ended and is held");
    collect(&mut leader);
}
