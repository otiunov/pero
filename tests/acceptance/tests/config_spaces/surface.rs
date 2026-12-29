//! Cases 1 to 4: what the crate exports for the spaces, the traits of its types, the exact
//! texts of the new errors and the two new rows of the table of settings (specification,
//! sections 5.3 and 5.4, M1, Z5).

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::io::ErrorKind;

use pero_config::{
    Config, ConfigError, DEFAULT_SCHEDULES_ON, DEFAULT_TIMEZONE, IgnoredFolder, IgnoredReason,
    Pool, PoolOwner, SETTINGS, SPACE_FILE_SUFFIX, SPACE_FILES_FOLDER, SYSTEM_SPACE, Space, Spaces,
    ValueError, ValueOrigin,
};
use pero_contracts::api::ManagedBy;
use pero_contracts::workflow::{EnvNameError, Hook, PoolName, VarName};
use pero_contracts::{NameError, SpaceName};

use crate::support::{chain, has_control, space_name};

#[test]
fn case_01_the_crate_root_exports_the_spaces_and_the_constants_have_their_values() {
    let space_files_folder: &str = SPACE_FILES_FOLDER;
    let space_file_suffix: &str = SPACE_FILE_SUFFIX;
    let system_space: &str = SYSTEM_SPACE;
    let default_timezone: &str = DEFAULT_TIMEZONE;
    let default_schedules_on: bool = DEFAULT_SCHEDULES_ON;

    assert_eq!(space_files_folder, "spaces.d");
    assert_eq!(space_file_suffix, ".toml");
    assert_eq!(system_space, "system");
    assert_eq!(default_timezone, "UTC");
    assert!(default_schedules_on);

    // The name of the built-in space is a space name: only this crate keeps it free.
    let system = SpaceName::new(SYSTEM_SPACE).unwrap();
    assert_eq!(system.as_str(), "system");

    // The six types are exported from the crate root.
    fn exported<T>() {}
    exported::<Spaces>();
    exported::<Space>();
    exported::<Pool>();
    exported::<PoolOwner>();
    exported::<IgnoredFolder>();
    exported::<IgnoredReason>();
}

fn is_a_value<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn is_ord_hash<T: Ord + Hash>() {}
fn is_copy_display<T: Copy + Display>() {}
fn is_display<T: Display>() {}
fn is_an_error<E: Error + Send + Sync + 'static>() {}

#[test]
fn case_02_the_types_have_the_traits_and_the_methods_the_signatures_of_the_specification() {
    is_a_value::<Spaces>();
    is_a_value::<Space>();
    is_a_value::<Pool>();
    is_a_value::<PoolOwner>();
    is_a_value::<IgnoredFolder>();
    is_a_value::<IgnoredReason>();
    is_a_value::<ValueError>();

    is_ord_hash::<PoolOwner>();
    is_copy_display::<IgnoredReason>();
    is_display::<IgnoredFolder>();
    is_an_error::<ConfigError>();

    // The five methods of `Spaces`.
    let _load: fn(&Config) -> Result<Spaces, ConfigError> = Spaces::load;
    let _files_folder: fn(&Spaces) -> Option<&str> = Spaces::files_folder;
    let _all: fn(&Spaces) -> &[Space] = Spaces::all;
    let _get: for<'a> fn(&'a Spaces, &SpaceName) -> Option<&'a Space> = Spaces::get;
    let _ignored: fn(&Spaces) -> &[IgnoredFolder] = Spaces::ignored;

    // The twelve methods of `Space`.
    let _name: fn(&Space) -> &SpaceName = Space::name;
    let _file: fn(&Space) -> Option<&str> = Space::file;
    let _managed_by: fn(&Space) -> ManagedBy = Space::managed_by;
    let _parent: fn(&Space) -> Option<&SpaceName> = Space::parent;
    let _folder: fn(&Space) -> Option<&str> = Space::folder;
    let _apps_roots: fn(&Space) -> &[String] = Space::apps_roots;
    let _timezone: fn(&Space) -> &str = Space::timezone;
    let _schedules_on: fn(&Space) -> bool = Space::schedules_on;
    let _vars: fn(&Space) -> &BTreeMap<VarName, String> = Space::vars;
    let _pools: fn(&Space) -> &BTreeMap<PoolName, Pool> = Space::pools;
    let _notify_failed: fn(&Space) -> &[Hook] = Space::notify_failed;
    let _notify_recovered: fn(&Space) -> &[Hook] = Space::notify_recovered;

    // The six new methods of `Config`.
    let _timezone: fn(&Config) -> &str = Config::timezone;
    let _schedules_on: fn(&Config) -> bool = Config::schedules_on;
    let _vars: fn(&Config) -> &BTreeMap<VarName, String> = Config::vars;
    let _pools: fn(&Config) -> &BTreeMap<PoolName, u32> = Config::pools;
    let _notify_failed: fn(&Config) -> &[Hook] = Config::notify_failed;
    let _notify_recovered: fn(&Config) -> &[Hook] = Config::notify_recovered;

    // A pool is built from its two fields and taken apart again.
    let pool = Pool {
        owner: PoolOwner::Space(space_name("a")),
        limit: 3,
    };
    let Pool { owner, limit } = pool;
    assert_eq!(owner, PoolOwner::Space(space_name("a")));
    assert_eq!(limit, 3);

    // So is an ignored folder.
    let ignored = IgnoredFolder {
        path: "/srv/spaces/Docs".to_owned(),
        reason: IgnoredReason::InvalidName,
    };
    let IgnoredFolder { path, reason } = ignored;
    assert_eq!(path, "/srv/spaces/Docs");
    assert_eq!(reason, IgnoredReason::InvalidName);

    // The daemon comes before every space.
    assert!(PoolOwner::Daemon < PoolOwner::Space(space_name("a")));
}

/// The cause of case 3.
fn denied() -> std::io::Error {
    std::io::Error::from(ErrorKind::PermissionDenied)
}

#[test]
fn case_03_every_new_error_and_every_ignored_folder_prints_the_text_of_the_specification() {
    // `ConfigError`.
    let read_space_files = ConfigError::ReadSpaceFiles {
        folder: "/e/a\nb/spaces.d".to_owned(),
        source: denied(),
    };
    let text = read_space_files.to_string();
    assert_eq!(
        text,
        "cannot read the folder of the space files /e/a\u{fffd}b/spaces.d"
    );
    assert!(!has_control(&text));
    assert!(read_space_files.source().is_some());
    match &read_space_files {
        // The field keeps the line feed: only the message replaces it.
        ConfigError::ReadSpaceFiles { folder, .. } => assert_eq!(folder, "/e/a\nb/spaces.d"),
        other => panic!("expected ConfigError::ReadSpaceFiles, got {other:?}"),
    }

    let space_file_name = ConfigError::SpaceFileName {
        file: "/e/spaces.d/Prod.toml".to_owned(),
        source: SpaceName::new("Prod").unwrap_err(),
    };
    assert_eq!(
        space_file_name.to_string(),
        "the name of the space file /e/spaces.d/Prod.toml is not the name of a space followed by .toml"
    );
    assert_eq!(
        chain(&space_file_name),
        "the name of the space file /e/spaces.d/Prod.toml is not the name of a space followed by .toml: the space name \"Prod\" has the character 'P' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit"
    );
    assert!(space_file_name.source().is_some());

    let reserved = ConfigError::ReservedSpace {
        file: "/e/spaces.d/system.toml".to_owned(),
    };
    assert_eq!(
        reserved.to_string(),
        "the space file /e/spaces.d/system.toml is for the space system, which is built in and has no space file"
    );
    assert!(reserved.source().is_none());

    let read_spaces_root = ConfigError::ReadSpacesRoot {
        path: "/srv/spaces".to_owned(),
        source: denied(),
    };
    assert_eq!(
        read_spaces_root.to_string(),
        "cannot read the spaces root /srv/spaces"
    );
    assert!(read_spaces_root.source().is_some());

    let unknown_zone = ConfigError::UnknownTimeZone {
        value: "Mars/Olympus".to_owned(),
    };
    assert_eq!(
        unknown_zone.to_string(),
        "the setting timezone names the time zone \"Mars/Olympus\", which is not in the time zone database of the system"
    );
    assert!(unknown_zone.source().is_none());

    // `ValueError`.
    let empty_pool_name = NameError::Empty { what: "pool name" };
    let name = ValueError::Name(empty_pool_name.clone());
    assert_eq!(name.to_string(), "the pool name is empty");
    assert_eq!(name.to_string(), empty_pool_name.to_string());
    assert!(name.source().is_none());

    let texts = [
        (
            ValueError::NotABoolean {
                value: "yes".to_owned(),
            },
            "\"yes\" is not true or false",
        ),
        (
            ValueError::UnknownTimeZone {
                value: "Mars/Olympus".to_owned(),
            },
            "the time zone \"Mars/Olympus\" is not in the time zone database of the system",
        ),
        (
            ValueError::NotAManagementMode {
                value: "git".to_owned(),
            },
            "\"git\" is not a management mode: expected folder or api",
        ),
        (
            ValueError::FolderOfApiSpace,
            "a space that is managed through the API has no folder: its workflow files are kept in the data root",
        ),
        (
            ValueError::OverlapsDataRoot {
                value: "/x/data/sub".to_owned(),
                data_root: "/x/data".to_owned(),
            },
            "\"/x/data/sub\" and the data root /x/data overlap: neither may be the other or lie inside it",
        ),
        (
            ValueError::OverlapsSocket {
                value: "/run/pero".to_owned(),
                socket: "/run/pero/pero.sock".to_owned(),
            },
            "\"/run/pero\" and the socket /run/pero/pero.sock overlap: the socket may not be this folder, hold it or lie inside it",
        ),
        (
            ValueError::ZeroTimeout {
                value: "0s".to_owned(),
            },
            "the timeout \"0s\" is zero",
        ),
        (
            ValueError::UnknownSpace {
                value: "prdo".to_owned(),
            },
            "there is no space \"prdo\"",
        ),
        (
            ValueError::OwnParent {
                value: "dev".to_owned(),
            },
            "the space \"dev\" cannot be its own parent",
        ),
        (
            ValueError::SystemParent,
            "the built-in space system cannot be the parent of a space",
        ),
        (
            ValueError::ParentHasParent {
                value: "prod".to_owned(),
                parent: "base".to_owned(),
            },
            "the space \"prod\" has a parent itself, \"base\", and a parent cannot have a parent",
        ),
    ];
    for (error, text) in texts {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none(), "{text}");
    }

    // `From` gives the two variants that wrap an error of the contracts.
    assert_eq!(ValueError::from(empty_pool_name.clone()), name);
    match ValueError::from(empty_pool_name) {
        ValueError::Name(_) => {}
        other => panic!("expected ValueError::Name, got {other:?}"),
    }
    let empty_variable_name = EnvNameError::Empty {
        what: "variable name",
    };
    let env_name = ValueError::EnvName(empty_variable_name.clone());
    assert_eq!(env_name.to_string(), "the variable name is empty");
    assert_eq!(env_name.to_string(), empty_variable_name.to_string());
    assert!(env_name.source().is_none());
    assert_eq!(ValueError::from(empty_variable_name.clone()), env_name);
    match ValueError::from(empty_variable_name) {
        ValueError::EnvName(_) => {}
        other => panic!("expected ValueError::EnvName, got {other:?}"),
    }

    // A value that is refused in a space file.
    let no_parent = ConfigError::Value {
        setting: "parent",
        origin: ValueOrigin::File {
            file: "/e/spaces.d/dev.toml".to_owned(),
            line: 2,
            column: 10,
        },
        source: ValueError::UnknownSpace {
            value: "prdo".to_owned(),
        },
    };
    assert_eq!(
        chain(&no_parent),
        "the setting parent is not valid in the configuration file /e/spaces.d/dev.toml, line 2, column 10: there is no space \"prdo\""
    );

    // An ignored folder, with each of the five reasons.
    let reasons = [
        (IgnoredReason::Unreadable, "it cannot be read"),
        (
            IgnoredReason::InvalidName,
            "its name is not the name of a space",
        ),
        (
            IgnoredReason::Reserved,
            "the name system belongs to the built-in space",
        ),
        (
            IgnoredReason::ApiManaged,
            "the space of this name is managed through the API and keeps its workflow files in the data root",
        ),
        (
            IgnoredReason::ExplicitFolder,
            "the space of this name has another folder, set in its space file",
        ),
    ];
    for (reason, text) in reasons {
        assert_eq!(reason.to_string(), text);
        let folder = IgnoredFolder {
            path: "/srv/spaces/Docs".to_owned(),
            reason,
        };
        assert_eq!(
            folder.to_string(),
            format!("/srv/spaces/Docs in the spaces root is ignored: {text}")
        );
    }

    // A control character of the path is replaced in the text, and the field keeps it.
    let odd = IgnoredFolder {
        path: "/s/a\nb".to_owned(),
        reason: IgnoredReason::InvalidName,
    };
    let text = odd.to_string();
    assert_eq!(
        text,
        "/s/a\u{fffd}b in the spaces root is ignored: its name is not the name of a space"
    );
    assert!(!has_control(&text));
    assert_eq!(odd.path, "/s/a\nb");
}

#[test]
fn case_04_the_table_goes_on_with_the_time_zone_and_the_schedule_default() {
    let timezone = SETTINGS[10];
    assert_eq!(timezone.name, "timezone");
    assert_eq!(timezone.variable, "PERO_DAEMON_TIMEZONE");

    let schedules_on = SETTINGS[11];
    assert_eq!(schedules_on.name, "schedules_on");
    assert_eq!(schedules_on.variable, "PERO_DAEMON_SCHEDULES_ON");
}
