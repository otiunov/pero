//! Case 42, the one case of kind I: the names of the system come back byte for byte (N3, N4,
//! R2).
//!
//! This is the only test of the target that asks the user database of the machine. It only
//! reads it, through `pero_platform::current_uid` and `pero_platform::user_by_uid`, for the
//! user that runs the test. Every name is read at run time and written into files of a
//! temporary folder: no name of a machine stands in this file.
//!
//! The case never passes without having checked the name of the user. On a machine whose
//! user database has no entry for the user that runs the tests, such as a container that is
//! started with a bare user id, it fails and says why; it is not skipped (design review 1,
//! finding F3).

use std::collections::BTreeMap;
use std::io::Write;

use pero_access::Identity;
use pero_config::AccessSubject;
use pero_contracts::api::AccessLevel;

use crate::support::{
    MEMBER, READER, access_of, built_map, case_folder, g, levels, levels_in, map, space_name, u,
};

/// A name is usable when it is not empty and holds no control character: a name that the
/// configuration accepts (N2).
fn usable(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(char::is_control)
}

/// A name as a TOML string in double quotes, with a backslash in front of every backslash
/// and every double quote. A usable name needs no other escape.
fn quoted(name: &str) -> String {
    let mut text = String::from("\"");
    for character in name.chars() {
        if character == '\\' || character == '"' {
            text.push('\\');
        }
        text.push(character);
    }
    text.push('"');
    text
}

#[test]
fn case_42_the_names_of_the_system_come_back_byte_for_byte() {
    let me = pero_platform::current_uid();
    let user = match pero_platform::user_by_uid(me) {
        Ok(Some(user)) => user,
        Ok(None) => panic!(
            "case 42 cannot run: the user database of this machine has no user for the user id \
             {me}, which runs the test. The case needs an entry for that user and is not skipped"
        ),
        Err(error) => panic!(
            "case 42 cannot run: the user database of this machine fails for the user id {me}, \
             which runs the test: {error}"
        ),
    };
    assert!(
        usable(&user.name),
        "case 42 cannot run: the name of the user that runs the test, {:?}, is empty or holds a \
         control character, so no configuration can name it",
        user.name
    );
    let (kept, left_out): (Vec<&String>, Vec<&String>) =
        user.groups.iter().partition(|name| usable(name));

    let case = case_folder();
    case.space(
        "byuser",
        format!("[access.users]\n{} = \"member\"\n", quoted(&user.name)),
    );
    let mut bygroup = String::from("[access.groups]\n");
    for name in &kept {
        bygroup.push_str(&format!("{} = \"reader\"\n", quoted(name)));
    }
    case.space("bygroup", &bygroup);
    case.space("nobody", "");

    let config = case.loaded_config();
    let spaces = case.loaded_spaces();

    // The names come back byte for byte as the system gave them.
    assert_eq!(
        access_of(&spaces, "byuser"),
        &map(&[(u(&user.name), MEMBER)])
    );
    let of_the_groups: BTreeMap<AccessSubject, AccessLevel> =
        kept.iter().map(|name| (g(name), READER)).collect();
    assert_eq!(access_of(&spaces, "bygroup"), &of_the_groups);
    assert!(access_of(&spaces, "nobody").is_empty());

    // And the mapping of 140 gives the user of the test its levels through them.
    let built = built_map(&config, &spaces, &[]);
    let mut expected = levels_in(&[("byuser", MEMBER)]);
    if !kept.is_empty() {
        expected.insert(space_name("bygroup"), READER);
    }
    let identity = Identity::new(user.name.clone(), user.groups.clone());
    assert_eq!(levels(&built, &identity), expected);

    // Directly to standard error: the test runner holds back what a passing test prints.
    let _ = writeln!(
        std::io::stderr(),
        "config_access: case 42 ran with the user name and {} group names; {} group names were \
         left out",
        kept.len(),
        left_out.len()
    );
}
