//! Cases 54 to 57: the user and the groups behind a user id, compared with what `id` prints
//! (specification, US1 to US4).

use pero_platform::{User, current_uid, user_by_uid};

use crate::support::run;

/// `user_by_uid` when it must answer.
fn lookup(uid: u32) -> Option<User> {
    match user_by_uid(uid) {
        Ok(user) => user,
        Err(error) => panic!("user_by_uid({uid}) failed: {error}"),
    }
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// How the test cases compare two lists of group names: the text is split at whitespace, the
/// pieces that are all digits are left out, and the rest is sorted. `id` prints a group that
/// has no name as its number, and a name may itself hold a space.
fn pieces(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = text
        .split_whitespace()
        .filter(|piece| !all_digits(piece))
        .map(str::to_owned)
        .collect();
    pieces.sort();
    pieces
}

/// Sorted by the bytes of the names, each name once.
fn assert_sorted_and_unique(groups: &[String]) {
    assert!(
        groups
            .windows(2)
            .all(|pair| pair[0].as_bytes() < pair[1].as_bytes()),
        "the groups are not sorted, or hold a name twice: {groups:?}"
    );
}

#[test]
fn case_54_the_current_user_id_is_the_one_that_id_prints() {
    let printed = run("id", &["-u"]);

    assert_eq!(Some(current_uid().to_string()), printed);
}

#[test]
fn case_55_the_current_user_has_the_name_and_the_groups_that_id_prints() {
    let uid = current_uid();
    let Some(name) = run("id", &["-un"]) else {
        // The system has no name for this user.
        assert_eq!(lookup(uid), None);
        return;
    };
    let all_groups = run("id", &["-Gn", &name]).unwrap_or_default();
    let primary_group = run("id", &["-gn", &name]).unwrap_or_default();

    let Some(user) = lookup(uid) else {
        panic!("user_by_uid({uid}) gave nothing, and `id -un` prints {name:?}");
    };

    assert_eq!(user.uid, uid);
    assert_eq!(user.name, name);
    assert_sorted_and_unique(&user.groups);
    assert_eq!(pieces(&user.groups.join(" ")), pieces(&all_groups));
    if !primary_group.is_empty() && !all_digits(&primary_group) {
        assert!(
            user.groups.contains(&primary_group),
            "the primary group {primary_group:?} is not in {:?}",
            user.groups
        );
    }
}

#[test]
fn case_56_root_has_the_name_and_the_groups_that_id_prints() {
    let all_groups = run("id", &["-Gn", "root"]).unwrap_or_default();

    let Some(user) = lookup(0) else {
        panic!("user_by_uid(0) gave nothing");
    };

    assert_eq!(user.uid, 0);
    assert_eq!(user.name, "root");
    assert_sorted_and_unique(&user.groups);
    assert_eq!(pieces(&user.groups.join(" ")), pieces(&all_groups));
}

#[test]
fn case_57_a_user_id_that_no_user_has_gives_nothing() {
    if run("id", &["2147483000"]).is_some() {
        // The system knows a user with this id.
        return;
    }

    assert_eq!(lookup(2_147_483_000), None);
}
