//! Cases 38 and 39: the levels and the caller (specification, W1, W2).

use std::collections::HashSet;

use pero_contracts::api::{AccessLevel, Caller};

use crate::support::{read, rejected, written};

#[test]
fn case_38_the_three_levels_have_their_texts_and_their_order() {
    let levels = [
        (AccessLevel::Reader, "reader"),
        (AccessLevel::Member, "member"),
        (AccessLevel::Administrator, "administrator"),
    ];
    for (level, text) in levels {
        assert_eq!(level.as_str(), text);
        assert_eq!(level.to_string(), text);
        assert_eq!(written(&level), format!("\"{text}\""));
        assert_eq!(read::<AccessLevel>(&format!("\"{text}\"")), level);
    }

    assert!(AccessLevel::Reader < AccessLevel::Member);
    assert!(AccessLevel::Member < AccessLevel::Administrator);
    assert!(AccessLevel::Reader < AccessLevel::Administrator);
    let largest = [
        AccessLevel::Member,
        AccessLevel::Administrator,
        AccessLevel::Reader,
    ]
    .into_iter()
    .max();
    assert_eq!(largest, Some(AccessLevel::Administrator));

    for text in [r#""Reader""#, r#""admin""#, r#""""#, "1", "null"] {
        rejected::<AccessLevel>(text);
    }
}

#[test]
fn case_39_two_local_callers_are_equal_when_their_user_id_is() {
    let first = Caller::Local { uid: 501 };
    let copy = first.clone();
    let root = Caller::Local { uid: 0 };

    assert_eq!(first, copy);
    assert_ne!(first, root);
    assert_ne!(copy, root);

    let text = format!("{first:?}");
    assert!(text.contains("501"), "{text}");

    let set: HashSet<Caller> = HashSet::from([first, copy, root]);
    assert_eq!(set.len(), 2);
}
