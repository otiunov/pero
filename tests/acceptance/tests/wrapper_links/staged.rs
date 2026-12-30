//! Cases 20 and 21: entries that lie still in the attempt folder before the step starts
//! (specification, NF3, NG1, NG3, NG5, NS1, NS3, NS4, NK2 to NK6, NK9).
//!
//! In case 20 the test puts an entry at each of the two temporary names, the one of the log
//! and the one of the result; in case 21 it puts a link at each of the two final names. Each
//! part has a sandbox of its own. The command is HELLO, which ends at once. The test waits
//! for the end of the wrapper before it looks at any name.

use pero_acceptance::t0;
use pero_contracts::state::Exit;

use crate::support::{
    Case, HELLO, Link, assert_bytes, hello_log, is_plain_file_with, read_through,
};

/// What the cases 20 and 21 expect after the end of the wrapper: the result is `exited 0`
/// without a stop, the log is a plain file with `HELLO_LOG`, the attempt folder holds the
/// log and the result and nothing else, and the picture is unchanged.
#[track_caller]
fn the_step_ran_and_wrote_only_its_own_files(case: &Case) {
    let result = case.result();
    assert_eq!(result.exit, Exit::Exited { code: 0 }, "{result:?}");
    assert_eq!(result.stop, None, "{result:?}");
    assert_eq!(result.log_stop, None, "{result:?}");
    assert_eq!(result.ended_at, t0(), "{result:?}");
    is_plain_file_with(&case.log, &hello_log());
    case.attempt_holds_exactly(&["attempt-1.log", "attempt-1.result.json"]);
    case.picture_is_unchanged();
}

/// Case 20 for one of the links: that link at `tmp_log` and at `tmp_result`.
async fn links_at_both_temporary_names_are_removed_and_nothing_goes_through_them(link: Link) {
    let case = Case::new();
    case.stage(link, &case.tmp_log);
    case.stage(link, &case.tmp_result);

    let started = case.start(case.step(HELLO)).await;
    case.ends_with(started, 0).await;

    the_step_ran_and_wrote_only_its_own_files(&case);
}

#[tokio::test(flavor = "local")]
async fn case_20_s_symbolic_links_to_files_at_both_temporary_names_are_removed() {
    links_at_both_temporary_names_are_removed_and_nothing_goes_through_them(Link::S).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_d_dangling_symbolic_links_at_both_temporary_names_create_nothing() {
    links_at_both_temporary_names_are_removed_and_nothing_goes_through_them(Link::D).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_f_symbolic_links_to_a_folder_at_both_temporary_names_are_removed() {
    links_at_both_temporary_names_are_removed_and_nothing_goes_through_them(Link::F).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_h_hard_links_at_both_temporary_names_are_removed() {
    links_at_both_temporary_names_are_removed_and_nothing_goes_through_them(Link::H).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_z_leftovers_of_a_killed_wrapper_are_removed_and_never_opened() {
    // The rerun of an attempt whose wrapper was killed: both temporary files are left.
    let case = Case::new();
    let mut old_log = case.stage_leftover(&case.tmp_log);
    let mut old_result = case.stage_leftover(&case.tmp_result);

    let started = case.start(case.step(HELLO)).await;
    case.ends_with(started, 0).await;

    the_step_ran_and_wrote_only_its_own_files(&case);
    // Through each handle: exactly the 100 bytes of `z`, so neither leftover was emptied or
    // written.
    assert_bytes(&read_through(&mut old_log), &[b'z'; 100]);
    assert_bytes(&read_through(&mut old_result), &[b'z'; 100]);
}

/// Case 21 for one of the links: that link at `log` and at `result`.
async fn links_at_both_final_names_are_replaced_and_never_followed(link: Link) {
    let case = Case::new();
    case.stage(link, &case.log);
    case.stage(link, &case.result);

    let started = case.start(case.step(HELLO)).await;
    case.ends_with(started, 0).await;

    the_step_ran_and_wrote_only_its_own_files(&case);
}

#[tokio::test(flavor = "local")]
async fn case_21_s_symbolic_links_to_files_at_both_final_names_are_replaced() {
    links_at_both_final_names_are_replaced_and_never_followed(Link::S).await;
}

#[tokio::test(flavor = "local")]
async fn case_21_d_dangling_symbolic_links_at_both_final_names_are_replaced() {
    links_at_both_final_names_are_replaced_and_never_followed(Link::D).await;
}

#[tokio::test(flavor = "local")]
async fn case_21_f_symbolic_links_to_a_folder_at_both_final_names_are_replaced() {
    links_at_both_final_names_are_replaced_and_never_followed(Link::F).await;
}

#[tokio::test(flavor = "local")]
async fn case_21_h_hard_links_at_both_final_names_are_replaced() {
    links_at_both_final_names_are_replaced_and_never_followed(Link::H).await;
}
