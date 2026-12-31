//! Cases 1 to 57: the rows of the table of the reloads, one test for each (specification, RL3,
//! RL5 to RL11, RL14 and RL15).
//!
//! The rows 1 to 51 are kind B cases that the task owes: the number after `owed` in the name
//! of a test is the case of 016 (174 to 204) or of 023 (205 to 220). Each test runs its row by
//! the six steps of the test cases, with its folders built forward; `table::run` makes every
//! check of the row, and a failure names the row and its kind B case.

use crate::seeds::Order;
use crate::table::run;

/// Runs one row, and holds that the table has it under the kind B case that the test names.
#[track_caller]
fn row(number: usize, owed: &str) {
    let ran = run(number, Order::Forward);
    assert_eq!(
        ran.row.owed, owed,
        "row {number} of the table is not the case that this test names"
    );
}

// 016: a file that is unchanged, changed, rejected or gone.

#[test]
fn case_01_owed_174_an_unchanged_file_has_no_entry() {
    row(1, "174");
}

#[test]
fn case_02_owed_175_a_changed_file_is_accepted_as_the_next_version() {
    row(2, "175");
}

#[test]
fn case_03_owed_176_a_changed_file_that_fails_layer_2_is_rejected_and_changes_nothing() {
    row(3, "176");
}

#[test]
fn case_04_owed_177_a_file_that_fails_layer_1_keeps_the_workflow_of_its_record() {
    row(4, "177");
}

#[test]
fn case_05_owed_178_a_workflow_whose_file_is_gone_is_removed() {
    row(5, "178");
}

// 016: several files that name one workflow.

#[test]
fn case_06_owed_179_two_files_of_one_source_that_name_one_workflow_are_both_rejected() {
    row(6, "179");
}

#[test]
fn case_07_owed_180_the_file_of_the_record_has_no_priority_over_a_second_file() {
    row(7, "180");
}

#[test]
fn case_08_owed_181_three_files_of_a_new_name_each_list_the_other_two_and_get_no_other_check() {
    row(8, "181");
}

#[test]
fn case_09_owed_182_a_broken_file_names_no_workflow_and_is_no_second_file() {
    row(9, "182");
}

// 016: a file that was renamed or moved.

#[test]
fn case_10_owed_183_a_renamed_file_keeps_its_version_and_the_record_follows_it() {
    row(10, "183");
}

#[test]
fn case_11_owed_184_a_file_moved_to_another_source_keeps_its_version() {
    row(11, "184");
}

#[test]
fn case_12_owed_185_a_moved_file_that_fails_layer_2_is_rejected_and_the_record_stays() {
    row(12, "185");
}

// 016: a file that is gone while another appeared.

#[test]
fn case_13_owed_186_another_file_with_other_bytes_is_the_next_version_and_nothing_is_removed() {
    row(13, "186");
}

#[test]
fn case_14_owed_187_a_rejected_file_that_names_the_workflow_keeps_it() {
    row(14, "187");
}

#[test]
fn case_15_owed_188_a_file_moved_and_broken_in_one_change_loses_its_workflow() {
    row(15, "188");
}

#[test]
fn case_16_owed_189_two_files_name_a_workflow_whose_file_is_gone() {
    row(16, "189");
}

// 016: a file whose name changed.

#[test]
fn case_17_owed_190_a_changed_name_is_accepted_and_then_removed_under_one_path() {
    row(17, "190");
}

#[test]
fn case_18_owed_191_a_changed_name_that_fails_layer_2_keeps_the_old_workflow() {
    row(18, "191");
}

#[test]
fn case_19_owed_192_the_entry_of_a_broken_file_has_no_workflow_when_the_record_left_it() {
    row(19, "192");
}

#[test]
fn case_20_owed_193_a_file_that_takes_the_name_of_another_workflow_is_rejected_with_it() {
    row(20, "193");
}

#[test]
fn case_21_owed_194_two_files_that_changed_places_have_no_entry() {
    row(21, "194");
}

#[test]
fn case_22_owed_195_the_one_entry_of_a_path_is_the_removed_one() {
    row(22, "195");
}

// 016: a path that two records name.

#[test]
fn case_23_owed_196_a_kept_workflow_and_a_new_one_name_one_path() {
    row(23, "196");
}

#[test]
fn case_24_owed_197_a_broken_file_that_two_records_name_has_no_workflow() {
    row(24, "197");
}

#[test]
fn case_25_owed_198_two_workflows_of_one_path_are_removed_in_the_order_of_their_names() {
    row(25, "198");
}

#[test]
fn case_26_owed_199_the_unchanged_file_keeps_its_workflow_and_the_other_is_removed() {
    row(26, "199");
}

// 016: a new file.

#[test]
fn case_27_owed_200_a_new_file_is_accepted_as_version_1() {
    row(27, "200");
}

#[test]
fn case_28_owed_201_a_new_file_that_fails_layer_2_is_rejected_without_a_version() {
    row(28, "201");
}

// 016: two spaces, and the second way to two records with one path.

#[test]
fn case_29_owed_203_a_name_is_unique_within_one_space_only() {
    row(29, "203");
}

#[test]
fn case_30_owed_204_a_record_follows_its_file_to_the_path_of_a_kept_workflow() {
    row(30, "204 (a)");
}

#[test]
fn case_31_owed_204_a_broken_file_after_that_has_no_workflow() {
    row(31, "204 (b)");
}

#[test]
fn case_32_owed_204_the_unchanged_file_after_that_removes_the_kept_workflow() {
    row(32, "204 (c)");
}

// 023: an unreadable path at the place of a file.

#[test]
fn case_33_owed_205_an_unreadable_file_of_a_record_keeps_its_workflow() {
    row(33, "205");
}

#[test]
fn case_34_owed_206_an_unreadable_path_names_no_workflow() {
    row(34, "206");
}

#[test]
fn case_35_owed_207_a_rejected_file_and_an_unreadable_path_both_carry_the_workflow() {
    row(35, "207");
}

#[test]
fn case_36_owed_208_an_unreadable_path_beside_a_gone_file_keeps_nothing() {
    row(36, "208");
}

#[test]
fn case_37_owed_209_an_unreadable_path_does_not_keep_a_file_beside_it_from_being_accepted() {
    row(37, "209");
}

#[test]
fn case_38_owed_210_an_unreadable_path_that_two_records_name_has_no_workflow() {
    row(38, "210");
}

// 023: an unreadable path at the place of a folder.

#[test]
fn case_39_owed_211_an_unreadable_folder_keeps_the_workflow_read_from_below_it() {
    row(39, "211");
}

#[test]
fn case_40_owed_212_an_unreadable_folder_is_listed_when_nothing_was_read_from_it() {
    row(40, "212");
}

#[test]
fn case_41_owed_213_an_unreadable_folder_keeps_nothing_that_lies_elsewhere() {
    row(41, "213");
}

#[test]
fn case_42_owed_214_a_path_that_only_starts_with_the_text_of_an_unreadable_root_is_not_below_it() {
    row(42, "214");
}

#[test]
fn case_43_owed_215_a_file_elsewhere_is_accepted_for_a_workflow_of_an_unreadable_folder() {
    row(43, "215");
}

#[test]
fn case_44_owed_216_a_record_follows_its_bytes_out_of_an_unreadable_folder() {
    row(44, "216");
}

#[test]
fn case_45_owed_217_one_unreadable_folder_keeps_every_workflow_read_from_below_it() {
    row(45, "217, first");
}

#[test]
fn case_46_owed_217_what_went_from_the_folder_is_removed_when_it_can_be_read_again() {
    row(46, "217, second");
}

// 023: a space that the reload cannot read.

#[test]
fn case_47_owed_218_a_space_that_cannot_be_read_has_one_entry_and_keeps_its_workflows() {
    row(47, "218, start 1");
}

#[test]
fn case_48_owed_218_an_empty_space_that_cannot_be_read_has_the_same_entry() {
    row(48, "218, start 2");
}

#[test]
fn case_49_owed_218_a_record_outside_the_folder_is_kept_when_the_space_cannot_be_read() {
    row(49, "218, start 3");
}

#[test]
fn case_50_owed_219_a_space_that_can_be_read_again_is_reloaded_as_if_nothing_had_been() {
    row(50, "219");
}

#[test]
fn case_51_owed_220_a_space_that_cannot_be_read_does_not_keep_another_from_being_reloaded() {
    row(51, "220");
}

// Cases of this task alone.

#[test]
fn case_52_a_file_in_a_folder_that_can_be_read_again_makes_both_files_of_the_name_rejected() {
    row(52, "–");
}

#[test]
fn case_53_both_orders_of_a_text_and_a_longer_text_that_starts_with_it_in_one_answer() {
    row(53, "–");
}

#[test]
fn case_54_an_unchanged_file_is_not_checked_again_when_the_space_lacks_a_name_of_it() {
    row(54, "–");
}

#[test]
fn case_55_a_record_with_the_same_file_and_another_root_follows_the_file() {
    row(55, "–");
}

#[test]
fn case_56_a_record_with_another_root_stays_when_the_rest_of_layer_2_finds_something() {
    row(56, "–");
}

#[test]
fn case_57_a_root_that_is_the_folder_of_the_space_itself() {
    row(57, "–");
}
