//! The system space as the secret provider sees it: the cases 28 and 29 (specification, X1).
//!
//! A secret is a name only: no test writes a secrets file (T2). The space `team` of `BASE`
//! names a secrets file at which nothing is, and no call of these cases asks about it.

use pero_acceptance::within;
use pero_config::{EnvFileSecrets, SecretProvider, SecretsError};

use crate::support::{added, base, secret, sys, values};

#[tokio::test(flavor = "local")]
async fn case_28_a_provider_built_after_the_addition_knows_the_space_and_has_no_name_for_it() {
    let base = base();
    let a = added(&base.s, &base.c, &values());
    let p = EnvFileSecrets::new(&a);

    // `names`: an empty set.
    match within("the names of the system space", p.names(&sys())).await {
        Ok(names) => assert!(names.is_empty(), "{names:?}"),
        Err(error) => panic!("names failed for the system space: {error:?}"),
    }

    // `fetch` with no name: an empty map.
    match within("the fetch of no name", p.fetch(&sys(), &[])).await {
        Ok(found) => assert!(found.is_empty(), "the fetch of no name gave a value"),
        Err(error) => panic!("the fetch of no name failed: {error:?}"),
    }

    // `fetch` with one name.
    let asked = [secret("CHAT_TOKEN")];
    match within("the fetch of one name", p.fetch(&sys(), &asked)).await {
        Err(SecretsError::NotDefined { space, names }) => {
            assert_eq!(space, sys());
            assert_eq!(names, [secret("CHAT_TOKEN")]);
        }
        Err(other) => panic!("expected NotDefined, got {other:?}"),
        Ok(_) => panic!("the fetch of a name that nothing defines succeeded"),
    }

    // `fetch` with three names of which two are equal: each once, in the byte order.
    let asked = [secret("B_TOKEN"), secret("A_TOKEN"), secret("B_TOKEN")];
    match within("the fetch of three names", p.fetch(&sys(), &asked)).await {
        Err(SecretsError::NotDefined { space, names }) => {
            assert_eq!(space, sys());
            assert_eq!(names, [secret("A_TOKEN"), secret("B_TOKEN")]);
        }
        Err(other) => panic!("expected NotDefined, got {other:?}"),
        Ok(_) => panic!("the fetch of names that nothing defines succeeded"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_29_a_provider_built_in_front_of_the_addition_does_not_know_the_space() {
    let base = base();
    let early = EnvFileSecrets::new(&base.s);
    let a = added(&base.s, &base.c, &values());
    assert!(a.get(&sys()).is_some());

    match within("the names of the system space", early.names(&sys())).await {
        Err(SecretsError::UnknownSpace { space }) => assert_eq!(space, sys()),
        Err(other) => panic!("expected UnknownSpace, got {other:?}"),
        Ok(names) => panic!("the early provider knows the system space: {names:?}"),
    }
}
