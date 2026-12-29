//! Identity: the cases 4 and 5.

use std::collections::BTreeSet;

use pero_access::Identity;
use pero_contracts::state::Actor;

use crate::support::{alice, none, owner};

/// The groups of an identity, in the order in which the identity gives them.
fn groups(identity: &Identity) -> Vec<&str> {
    identity.groups().iter().map(String::as_str).collect()
}

#[test]
fn case_04_an_identity_is_a_name_a_set_of_groups_and_the_owner_mark() {
    let a = Identity::new("alice", ["staff", "eng", "staff"]);
    assert_eq!(a.name(), "alice");
    assert_eq!(groups(&a), ["eng", "staff"]);
    assert!(!a.is_owner());

    let o = Identity::owner("alice", ["eng", "staff"]);
    assert!(o.is_owner());
    assert_eq!(o.name(), a.name());
    assert_eq!(o.groups(), a.groups());
    assert_ne!(a, o);

    assert_eq!(
        a,
        Identity::new(String::from("alice"), vec!["eng", "staff"])
    );
    assert_ne!(a, Identity::new("alice", ["eng"]));
    assert_ne!(a, Identity::new("Alice", ["eng", "staff"]));

    // Nothing is checked: an empty name and an empty group name are kept.
    let empty = Identity::new("", [""]);
    assert_eq!(empty.name(), "");
    assert_eq!(empty.groups(), &BTreeSet::from([String::new()]));
    assert!(!empty.is_owner());

    let alone = Identity::new("x", none());
    assert_eq!(alone.name(), "x");
    assert!(alone.groups().is_empty());
    assert!(!alone.is_owner());
}

#[test]
fn case_05_the_actor_of_an_identity_is_a_user_with_its_name() {
    assert_eq!(
        alice().actor(),
        Actor::User {
            name: "alice".to_owned()
        }
    );
    assert_eq!(
        owner().actor(),
        Actor::User {
            name: "uid:501".to_owned()
        }
    );
}
