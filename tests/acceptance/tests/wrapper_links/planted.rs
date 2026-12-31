//! Cases 22 to 24: a step that plants links for its own log and its own result while it runs
//! (specification, NF3, NG2, NG4, NS1, NS4, NK3, NK4, NK6, NK9; finding F1 of code review 1
//! of 123).
//!
//! Nothing is staged by the test: the command makes its two links itself, with `ln`, at the
//! two temporary names of its own attempt, and then writes 2 000 lines. The log is created
//! before the command starts, so the entry at the temporary name of the log is met by the
//! one drop of the log, at the line 1 680; the entry at the temporary name of the result is
//! met when the result is written, after the command has ended. The command leaves with the
//! code 7 when it could not make a link and with the code 8 when its entry for the result is
//! gone at its end; both fail the case, which expects the code 0.
//!
//! Each command ends at once and writes 20 000 bytes to standard output, which an empty pipe
//! takes without a reader. No step has a timeout, and nothing is stopped.

use pero_acceptance::t0;
use pero_contracts::state::Exit;

use crate::support::{CAP, Case, PLANT_D, PLANT_H, PLANT_S, is_plain_file_with, plant_log};

/// The step of this command with the cap 65 536, and what the cases 22 to 24 expect of it.
async fn a_step_that_plants_links_for_its_own_files_writes_through_none(command: &str) {
    let case = Case::new();

    let started = case.start(case.step(command).log_cap(CAP)).await;
    case.ends_with(started, 0).await;

    let result = case.result();
    assert_eq!(result.exit, Exit::Exited { code: 0 }, "{result:?}");
    assert_eq!(result.stop, None, "{result:?}");
    assert_eq!(result.log_stop, None, "{result:?}");
    assert_eq!(result.ended_at, t0(), "{result:?}");
    // The log dropped its middle once, into a new file of its own, and went on in it.
    is_plain_file_with(&case.log, &plant_log());
    case.attempt_holds_exactly(&["attempt-1.log", "attempt-1.result.json"]);
    // Both victims have their bytes and one name each, and nothing was created where a
    // dangling link led.
    case.picture_is_unchanged();
}

#[tokio::test(flavor = "local")]
async fn case_22_a_step_that_plants_symbolic_links_to_files_writes_through_none() {
    a_step_that_plants_links_for_its_own_files_writes_through_none(PLANT_S).await;
}

#[tokio::test(flavor = "local")]
async fn case_23_a_step_that_plants_dangling_symbolic_links_creates_nothing_where_they_lead() {
    a_step_that_plants_links_for_its_own_files_writes_through_none(PLANT_D).await;
}

#[tokio::test(flavor = "local")]
async fn case_24_a_step_that_plants_hard_links_writes_into_no_file_with_another_name() {
    a_step_that_plants_links_for_its_own_files_writes_through_none(PLANT_H).await;
}
