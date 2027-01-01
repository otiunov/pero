//! Cases 28 to 36: `pero reload` against the stub engine (specification, RL1, RL2, RL4, RL5,
//! RL7, RL8, E2 and 5.7).
//!
//! Every folder-managed space that a case reloads has its folder stated in the seed, and every
//! path is a text: the stub reads and writes no file. A finding that a case compares is the
//! message that the case seeded (155, F3). A message of an error of the stub is never a text
//! of this file: it is `On::msg`, the message that the same server gives to the same request.

use pero_api::cli::{ReloadArgs, reload};
use pero_api::stub::{FolderSeed, Seed};
use pero_contracts::api::{AccessLevel, ManagedBy};

use crate::support::{
    A, E1, NO_SPACE_OF_THE_CALLER, NOTHING_CHANGED, S, lines, me_seed, parsed, rec, space, stub,
    team_seed,
};

/// The file of `report-eu` in the folder of `team`.
const TEAM_FILE: &str = "/srv/pero/spaces/team/portal/pero/report-eu.yaml";
/// The file of `report-eu` in the folder of `archive`.
const ARCHIVE_FILE: &str = "/srv/pero/spaces/archive/main/pero/report-eu.yaml";
/// The path in the folder of `team` that a reload cannot read.
const VENDOR: &str = "/srv/pero/spaces/team/vendor";

/// The two lines of a reload that accepts version 1 of `report-eu` from the file of `team`.
fn team_accepted() -> String {
    lines(&[
        "accepted  team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, version 1",
        "1 accepted, 0 rejected, 0 removed",
    ])
}

/// The seed of case 28: `TEAM`, whose folder holds the one file of `report-eu`.
fn one_file() -> Seed {
    team_seed().folder(&space("team"), FolderSeed::new(S).file(TEAM_FILE, E1))
}

/// The seed of the cases 32 and 33: the user of the test as a member of the API-managed space
/// `sandbox`, and no other space.
fn only_sandbox() -> Seed {
    let sandbox = space("sandbox");
    me_seed()
        .space(&sandbox, ManagedBy::Api)
        .grant(&sandbox, "tester", AccessLevel::Member)
}

#[tokio::test(flavor = "local")]
async fn case_28_a_new_file_is_accepted_and_a_second_reload_says_that_nothing_changed() {
    let on = stub(one_file());

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(&team_accepted());

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(NOTHING_CHANGED);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_29_an_unreadable_path_is_a_rejected_entry_with_its_finding_and_fails_the_reload() {
    let seeded = "cannot read /srv/pero/spaces/team/vendor: permission denied";
    let on = stub(team_seed().folder(
        &space("team"),
        FolderSeed::new(S).unreadable(VENDOR, [seeded]),
    ));

    let called = on.call(reload, parsed::<ReloadArgs>(&["team"])).await;

    called.assert_rejected(1, 1);
    called.assert_text(&lines(&[
        "rejected  team  /srv/pero/spaces/team/vendor",
        &format!("    {seeded}"),
        "0 accepted, 1 rejected, 0 removed",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_30_a_folder_that_cannot_be_read_fails_every_reload() {
    let seeded = [
        "cannot list /srv/pero/spaces/team: no such file or directory",
        "the sources of the space cannot be found under /srv/pero/spaces/team",
    ];
    let on = stub(team_seed().folder(&space("team"), FolderSeed::new(S).cannot_be_read(seeded)));
    let expected = lines(&[
        "rejected  team  /srv/pero/spaces/team",
        &format!("    {}", seeded[0]),
        &format!("    {}", seeded[1]),
        "0 accepted, 1 rejected, 0 removed",
    ]);

    for _ in 0..2 {
        let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

        called.assert_rejected(1, 1);
        called.assert_text(&expected);
    }
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_31_a_workflow_whose_file_is_gone_is_a_removed_entry_with_its_last_version() {
    let on = stub(
        team_seed()
            .workflow(rec("team", "report-eu", 1, E1, TEAM_FILE), E1)
            .folder(&space("team"), FolderSeed::new(S)),
    );

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    called.assert_ok(&lines(&[
        "removed   team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, last version 1",
        "0 accepted, 0 rejected, 1 removed",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_32_a_reload_of_a_space_that_is_not_managed_through_its_folder_says_so() {
    let on = stub(only_sandbox());

    let called = on.call(reload, parsed::<ReloadArgs>(&["sandbox"])).await;

    called.assert_ok(&lines(&[
        "no space was reloaded: the space sandbox is not managed through its folder",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_33_a_reload_by_a_member_of_no_folder_managed_space_says_so() {
    let on = stub(only_sandbox());

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    called.assert_ok(NO_SPACE_OF_THE_CALLER);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_34_a_reload_of_one_space_reloads_that_space_and_one_without_a_space_every_space() {
    let (team, archive) = (space("team"), space("archive"));
    let on = stub(
        team_seed()
            .space(&archive, ManagedBy::Folder)
            .grant(&archive, "tester", AccessLevel::Member)
            .folder(&team, FolderSeed::new(S).file(TEAM_FILE, E1))
            .folder(&archive, FolderSeed::new(A).file(ARCHIVE_FILE, E1)),
    );

    // Only `team`: the file of `archive` is not in the answer.
    let called = on.call(reload, parsed::<ReloadArgs>(&["team"])).await;
    called.assert_ok(&team_accepted());

    // Every space of the caller: the file of `team` is accepted as it is and has no entry.
    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(&lines(&[
        "accepted  archive  /srv/pero/spaces/archive/main/pero/report-eu.yaml  workflow report-eu, version 1",
        "1 accepted, 0 rejected, 0 removed",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_35_a_reload_of_a_space_that_the_caller_does_not_see_fails_with_the_message() {
    let on = stub(one_file());

    let called = on.call(reload, parsed::<ReloadArgs>(&["ghost"])).await;

    called.assert_failed_silently();
    assert_eq!(
        called.line(),
        on.msg("daemon_reload", r#"{"space":"ghost"}"#)
    );
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_36_a_reload_by_a_reader_fails_with_the_message_of_the_daemon() {
    let team = space("team");
    let on = stub(
        me_seed()
            .space(&team, ManagedBy::Folder)
            .grant(&team, "tester", AccessLevel::Reader)
            .folder(&team, FolderSeed::new(S)),
    );

    let called = on.call(reload, parsed::<ReloadArgs>(&["team"])).await;

    called.assert_failed_silently();
    assert_eq!(
        called.line(),
        on.msg("daemon_reload", r#"{"space":"team"}"#)
    );
    on.stop();
}
