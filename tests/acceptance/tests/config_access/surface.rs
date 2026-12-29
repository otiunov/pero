//! Cases 1 to 3: the public items of this task, the traits of its types, the order and the
//! texts of a subject, and the exact texts of the three new errors (specification, sections
//! 5.3 and 5.4, N5, R4, R5, G2).

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;

use pero_config::{AccessSubject, Config, Space, Spaces, ValueError};
use pero_contracts::api::AccessLevel;

use crate::support::{g, u};

fn is_a_value<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn is_ordered_and_hashed<T: PartialOrd + Ord + Hash>() {}

#[test]
fn case_01_the_crate_root_exports_the_subject_and_the_methods_have_their_signatures() {
    // A subject is a value that a set and a map can hold.
    is_a_value::<AccessSubject>();
    is_ordered_and_hashed::<AccessSubject>();

    // The types of 130 and 131 keep their traits with the two keys.
    is_a_value::<Config>();
    is_a_value::<Space>();
    is_a_value::<Spaces>();
    is_a_value::<ValueError>();

    // The two methods, with `AccessLevel` of `pero_contracts::api`.
    let _administrators: fn(&Config) -> &BTreeSet<AccessSubject> = Config::administrators;
    let _access: fn(&Space) -> &BTreeMap<AccessSubject, AccessLevel> = Space::access;

    // The subject: its name, and the two variants as functions of a text.
    let _name: fn(&AccessSubject) -> &str = AccessSubject::name;
    let _user: fn(String) -> AccessSubject = AccessSubject::User;
    let _group: fn(String) -> AccessSubject = AccessSubject::Group;
}

#[test]
fn case_02_a_subject_has_a_name_an_order_and_the_text_of_the_derive() {
    // The name, of either kind, unchanged.
    assert_eq!(u("alice").name(), "alice");
    assert_eq!(g("Domain Users").name(), "Domain Users");
    assert_eq!(u("").name(), "");

    // Two subjects are equal when their kinds and their names are equal.
    assert_ne!(u("eng"), g("eng"));
    assert_ne!(u("eng"), u("Eng"));
    assert_eq!(u("eng"), u("eng"));

    // Every user before every group, and inside a kind the byte order of the names.
    let mut subjects = vec![g("a"), u("b"), g("B"), u("a"), u("B"), u("\u{e9}"), g("")];
    subjects.sort();
    assert_eq!(
        subjects,
        [u("B"), u("a"), u("b"), u("\u{e9}"), g(""), g("B"), g("a")]
    );

    assert_eq!(format!("{:?}", u("alice")), "User(\"alice\")");
    assert_eq!(format!("{:?}", g("eng")), "Group(\"eng\")");
}

#[test]
fn case_03_the_three_new_errors_have_the_texts_of_the_specification_and_no_source() {
    // The expected texts hold the value as `{:?}` writes it: a backslash and a letter in the
    // place of a line feed and of a tab, and no control character.
    let messages = [
        (
            ValueError::NotAnAccessLevel {
                value: "admin".to_owned(),
            },
            r#""admin" is not an access level of a space: expected reader or member"#,
        ),
        (
            ValueError::NotAnAccessLevel {
                value: "a\nb".to_owned(),
            },
            r#""a\nb" is not an access level of a space: expected reader or member"#,
        ),
        (
            ValueError::AdministratorLevel,
            "a space does not give the level administrator: the administrators are named in \
             the main file, under the key administrators",
        ),
        (
            ValueError::NamedTwice {
                value: "carol".to_owned(),
            },
            r#""carol" is named twice"#,
        ),
        (
            ValueError::NamedTwice {
                value: "a\"b\\c\td".to_owned(),
            },
            r#""a\"b\\c\td" is named twice"#,
        ),
    ];
    for (error, text) in messages {
        assert_eq!(error.to_string(), text, "{error:?}");
        assert!(error.source().is_none(), "{error:?} has a source");
    }
}
