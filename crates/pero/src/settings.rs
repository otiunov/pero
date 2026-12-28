//! The settings of the binary: five values, read from the environment.
//!
//! A stub of task 020-skeleton. There is no configuration file and no default: every setting
//! must be set in the environment where it is read. Task 130 builds the real configuration
//! (the file, the built-in defaults, the space files), and task 300 removes this module.

use std::ffi::OsString;

/// One setting: its name and the environment variable that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Setting {
    /// The name of the setting.
    pub(crate) name: &'static str,
    /// The environment variable of the setting.
    pub(crate) variable: &'static str,
    /// Whether the value must be an absolute path.
    absolute_path: bool,
}

/// The spaces root.
pub(crate) const SPACES_ROOT: Setting = Setting {
    name: "spaces_root",
    variable: "PERO_DAEMON_SPACES_ROOT",
    absolute_path: true,
};
/// The apps root.
pub(crate) const APPS_ROOT: Setting = Setting {
    name: "apps_root",
    variable: "PERO_DAEMON_APPS_ROOT",
    absolute_path: true,
};
/// The data root.
pub(crate) const DATA_ROOT: Setting = Setting {
    name: "data_root",
    variable: "PERO_DAEMON_DATA_ROOT",
    absolute_path: true,
};
/// The path of the Unix socket.
pub(crate) const SOCKET: Setting = Setting {
    name: "socket",
    variable: "PERO_DAEMON_SOCKET",
    absolute_path: true,
};
/// The `PATH` that a step gets, taken as it is.
pub(crate) const PATH: Setting = Setting {
    name: "path",
    variable: "PERO_DAEMON_PATH",
    absolute_path: false,
};

/// The settings of `pero daemon`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DaemonSettings {
    pub(crate) spaces_root: String,
    pub(crate) apps_root: String,
    pub(crate) data_root: String,
    pub(crate) socket: String,
    pub(crate) path: String,
}

/// The settings of a client command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClientSettings {
    pub(crate) socket: String,
}

/// Reads the settings of the daemon, in the order of the table of the specification, and
/// fails for the first one that is not usable. `env` gives the value of a variable.
pub(crate) fn daemon(
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<DaemonSettings, SettingsError> {
    Ok(DaemonSettings {
        spaces_root: read(SPACES_ROOT, env)?,
        apps_root: read(APPS_ROOT, env)?,
        data_root: read(DATA_ROOT, env)?,
        socket: read(SOCKET, env)?,
        path: read(PATH, env)?,
    })
}

/// Reads the one setting of a client command: the socket.
pub(crate) fn client(
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<ClientSettings, SettingsError> {
    Ok(ClientSettings {
        socket: read(SOCKET, env)?,
    })
}

fn read(setting: Setting, env: &dyn Fn(&str) -> Option<OsString>) -> Result<String, SettingsError> {
    let Setting { name, variable, .. } = setting;
    let value = match env(variable) {
        Some(value) if !value.is_empty() => value,
        _ => return Err(SettingsError::NotSet { name, variable }),
    };
    let Ok(value) = value.into_string() else {
        return Err(SettingsError::NotUtf8 { name });
    };
    if setting.absolute_path && !std::path::Path::new(&value).is_absolute() {
        return Err(SettingsError::NotAbsolute { name, value });
    }
    Ok(value)
}

/// Why a setting is not usable.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SettingsError {
    /// The variable is missing or empty.
    #[error("the setting {name} is not set: set the environment variable {variable}")]
    NotSet {
        name: &'static str,
        variable: &'static str,
    },
    /// The value is not valid UTF-8.
    #[error("the setting {name} is not valid UTF-8")]
    NotUtf8 { name: &'static str },
    /// The value must be an absolute path and is not one.
    #[error("the setting {name} is not an absolute path: {value}")]
    NotAbsolute { name: &'static str, value: String },
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::os::unix::ffi::OsStringExt;

    use super::*;

    const ALL: [Setting; 5] = [SPACES_ROOT, APPS_ROOT, DATA_ROOT, SOCKET, PATH];

    fn all_set() -> BTreeMap<&'static str, OsString> {
        BTreeMap::from([
            (SPACES_ROOT.variable, OsString::from("/x/spaces")),
            (APPS_ROOT.variable, OsString::from("/x/apps")),
            (DATA_ROOT.variable, OsString::from("/x/data")),
            (SOCKET.variable, OsString::from("/x/pero.sock")),
            (PATH.variable, OsString::from("/usr/bin:/bin")),
        ])
    }

    fn daemon_of(values: &BTreeMap<&'static str, OsString>) -> Result<DaemonSettings, String> {
        daemon(&|variable| values.get(variable).cloned()).map_err(|error| error.to_string())
    }

    /// Case 70 (D1, C2).
    #[test]
    fn the_settings_come_from_the_environment_and_the_first_bad_one_is_named() {
        assert_eq!(
            daemon_of(&all_set()),
            Ok(DaemonSettings {
                spaces_root: "/x/spaces".to_owned(),
                apps_root: "/x/apps".to_owned(),
                data_root: "/x/data".to_owned(),
                socket: "/x/pero.sock".to_owned(),
                path: "/usr/bin:/bin".to_owned(),
            })
        );

        // Each one missing in turn.
        for setting in ALL {
            let mut values = all_set();
            values.remove(setting.variable);
            assert_eq!(
                daemon_of(&values),
                Err(format!(
                    "the setting {} is not set: set the environment variable {}",
                    setting.name, setting.variable
                ))
            );
        }
        let mut values = all_set();
        values.remove(APPS_ROOT.variable);
        assert_eq!(
            daemon_of(&values).unwrap_err(),
            "the setting apps_root is not set: set the environment variable PERO_DAEMON_APPS_ROOT"
        );

        // Empty is not set.
        let mut values = all_set();
        values.insert(APPS_ROOT.variable, OsString::new());
        assert_eq!(
            daemon_of(&values).unwrap_err(),
            "the setting apps_root is not set: set the environment variable PERO_DAEMON_APPS_ROOT"
        );

        // A relative path.
        let mut values = all_set();
        values.insert(DATA_ROOT.variable, OsString::from("data"));
        assert_eq!(
            daemon_of(&values).unwrap_err(),
            "the setting data_root is not an absolute path: data"
        );

        // Not UTF-8.
        let mut values = all_set();
        values.insert(SOCKET.variable, OsString::from_vec(vec![0xff]));
        assert_eq!(
            daemon_of(&values).unwrap_err(),
            "the setting socket is not valid UTF-8"
        );

        // With two missing, the first in the order of the table is named.
        let mut values = all_set();
        values.remove(PATH.variable);
        values.remove(DATA_ROOT.variable);
        assert_eq!(
            daemon_of(&values).unwrap_err(),
            "the setting data_root is not set: set the environment variable PERO_DAEMON_DATA_ROOT"
        );

        // The path of a step is taken as it is.
        let mut values = all_set();
        values.insert(PATH.variable, OsString::from("bin"));
        assert_eq!(daemon_of(&values).unwrap().path, "bin");

        // `run` needs the socket alone.
        let only_socket = BTreeMap::from([(SOCKET.variable, OsString::from("/x/pero.sock"))]);
        assert_eq!(
            client(&|variable| only_socket.get(variable).cloned()),
            Ok(ClientSettings {
                socket: "/x/pero.sock".to_owned()
            })
        );
        assert_eq!(
            client(&|_| None).unwrap_err().to_string(),
            "the setting socket is not set: set the environment variable PERO_DAEMON_SOCKET"
        );
    }
}
