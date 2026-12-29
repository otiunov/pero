//! The crate: the cases 1 to 3.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

use pero_access::{
    AccessError, AccessMap, AccessMapError, Admitted, AuthenticationError, Authenticator,
    AuthorizationError, Authorizer, Grants, IDENTITY_TTL, Identity, LocalUsers, ROOT_UID, Scope,
    Subject, SystemUsers, UserLookup, admit,
};
use pero_contracts::api::{AccessLevel, ApiError, ErrorCode, RunStartRequest};
use pero_contracts::state::Actor;
use pero_contracts::{Duration, SharedClock, SpaceName};
use pero_platform::{User, UserError};

use crate::support::{
    Fixed, MEMBER, Recording, Users, alice, bob, local, now, sample, scope, start,
};

/// The two constants are constants: they can stand where the compiler needs a value.
const TTL: Duration = IDENTITY_TTL;
const ROOT: u32 = ROOT_UID;

/// Names a type that the test file imported from the crate root.
fn a_type<T: ?Sized>() {}

/// Names the three traits that the test file imported from the crate root.
fn the_traits<N: Authenticator, Z: Authorizer, L: UserLookup>() {}

#[test]
fn case_01_every_item_of_the_interface_is_at_the_crate_root_and_the_constants_have_their_values() {
    assert_eq!(IDENTITY_TTL, Duration::from_secs(60));
    assert_eq!(TTL.as_secs(), 60);
    assert_eq!(ROOT_UID, 0);
    assert_eq!(ROOT, 0);

    a_type::<Identity>();
    a_type::<AuthenticationError>();
    a_type::<SystemUsers>();
    a_type::<LocalUsers>();
    a_type::<Subject>();
    a_type::<Grants>();
    a_type::<AccessMap>();
    a_type::<AccessMapError>();
    a_type::<Scope>();
    a_type::<AuthorizationError>();
    a_type::<Admitted>();
    a_type::<AccessError>();
    the_traits::<LocalUsers<SystemUsers>, AccessMap, SystemUsers>();

    // `admit` is a function of the crate root, generic over the request and the two
    // interfaces. It is only named here; case 3 calls it.
    let _ = admit::<RunStartRequest, Fixed, Recording>;
}

fn plain_data<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn an_error<E: Error + Send + Sync + 'static>() {}
fn a_key<T: Ord + Hash + Display>() {}
fn has_a_default<T: Default>() {}
fn is_copied<T: Copy>() {}
fn a_user_database<T: UserLookup>() {}
fn an_authenticator<T: Authenticator>() {}
fn an_authorizer<T: Authorizer>() {}

/// The signature of `AccessMap::new`.
type NewMap =
    fn(BTreeSet<Subject>, BTreeMap<SpaceName, Grants>) -> Result<AccessMap, AccessMapError>;

/// The signature of `Authorizer::check`, for `AccessMap`.
type Check =
    fn(&AccessMap, &Identity, Option<&SpaceName>, AccessLevel) -> Result<Scope, AuthorizationError>;

/// The signature of `UserLookup::user_by_uid`, for `SystemUsers`.
type Lookup = fn(&SystemUsers, u32) -> Result<Option<User>, UserError>;

#[test]
fn case_02_the_traits_of_the_types_and_the_signatures_of_the_methods() {
    plain_data::<Identity>();
    plain_data::<Subject>();
    plain_data::<AccessMap>();
    plain_data::<Scope>();
    plain_data::<AuthorizationError>();
    plain_data::<Admitted>();
    plain_data::<AccessMapError>();
    plain_data::<SystemUsers>();

    an_error::<AuthenticationError>();
    an_error::<AccessError>();
    an_error::<AccessMapError>();
    an_error::<AuthorizationError>();

    a_key::<Subject>();

    has_a_default::<AccessMap>();
    has_a_default::<Scope>();
    has_a_default::<SystemUsers>();

    is_copied::<SystemUsers>();
    a_user_database::<SystemUsers>();

    an_authenticator::<LocalUsers>();
    an_authenticator::<LocalUsers<SystemUsers>>();
    an_authenticator::<LocalUsers<Users>>();

    an_authorizer::<AccessMap>();

    // 5.1
    let _: for<'a> fn(&'a Identity) -> &'a str = Identity::name;
    let _: for<'a> fn(&'a Identity) -> &'a BTreeSet<String> = Identity::groups;
    let _: fn(&Identity) -> bool = Identity::is_owner;
    let _: fn(&Identity) -> Actor = Identity::actor;

    // 5.3
    let _: Lookup = <SystemUsers as UserLookup>::user_by_uid;
    let _: fn(SharedClock, u32) -> LocalUsers<SystemUsers> = LocalUsers::new;
    let _: fn(SharedClock, u32, SystemUsers) -> LocalUsers<SystemUsers> = LocalUsers::with_lookup;
    let _: fn(SharedClock, u32, Users) -> LocalUsers<Users> = LocalUsers::with_lookup;
    let _: fn(&LocalUsers<SystemUsers>) -> u32 = LocalUsers::daemon_uid;
    let _: fn(&LocalUsers<Users>) -> u32 = LocalUsers::daemon_uid;

    // 5.4
    let _: for<'a> fn(&'a Subject) -> &'a str = Subject::name;
    let _: NewMap = AccessMap::new;
    let _: for<'a> fn(&'a AccessMap) -> &'a BTreeSet<Subject> = AccessMap::administrators;
    let _: for<'a> fn(&'a AccessMap) -> &'a BTreeMap<SpaceName, Grants> = AccessMap::spaces;
    let _: fn(&AccessMap, &str) -> bool = AccessMap::names_other_than;

    // 5.5
    let _: fn(BTreeMap<SpaceName, AccessLevel>) -> Scope = Scope::new;
    let _: for<'a> fn(&'a Scope) -> &'a BTreeMap<SpaceName, AccessLevel> = Scope::levels;
    let _: fn(&Scope, &SpaceName) -> Option<AccessLevel> = Scope::level;
    let _: fn(Scope) -> BTreeMap<SpaceName, AccessLevel> = Scope::into_levels;
    let _: Check = <AccessMap as Authorizer>::check;

    // 5.6
    let _: fn(&AccessError) -> ErrorCode = AccessError::code;
    let _: fn(AccessError) -> ApiError = ApiError::from;
    let _: fn(AuthenticationError) -> AccessError = AccessError::from;

    // `Grants` is the map from a subject to a level.
    let grants: Grants = BTreeMap::<Subject, AccessLevel>::from([
        (Subject::user("alice"), AccessLevel::Member),
        (Subject::group("eng"), AccessLevel::Reader),
    ]);
    let as_a_map: BTreeMap<Subject, AccessLevel> = grants;
    assert_eq!(as_a_map.len(), 2);

    // A lookup that was never started has no cause, and the cause has the type of Tokio.
    let stopped = AuthenticationError::LookupStopped {
        uid: 7,
        source: None,
    };
    match stopped {
        AuthenticationError::LookupStopped { uid, source } => {
            let source: Option<tokio::task::JoinError> = source;
            assert_eq!(uid, 7);
            assert!(source.is_none());
        }
        other => panic!("not the variant that was built: {other:?}"),
    }
}

#[test]
fn case_03_both_interfaces_are_implemented_outside_the_crate_and_admit_does_not_wait() {
    let fixed = Fixed::new(Ok(alice()));
    let recording = Recording::new(Ok(scope(&[("team", MEMBER)])));
    match now(admit(&fixed, &recording, &local(7), &start("team"))) {
        Ok(admitted) => assert_eq!(
            admitted,
            Admitted {
                identity: alice(),
                scope: scope(&[("team", MEMBER)]),
            }
        ),
        Err(error) => panic!("alice is not admitted: {error:?}"),
    }

    let fixed = Fixed::new(Ok(bob()));
    match now(admit(&fixed, &sample(), &local(7), &start("team"))) {
        Err(error) => assert_eq!(error.code(), ErrorCode::Forbidden),
        Ok(admitted) => panic!("bob, a reader, is admitted to run_start: {admitted:?}"),
    }
}
