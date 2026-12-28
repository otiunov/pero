//! Case 39: the order of the checks (G1, V1). Each load has faults of two steps, and the
//! fault of the earlier step is the one that is reported.

use pero_config::{Config, ConfigError, ValueOrigin};

use crate::support::{HOME, env, load, temp, value_error};

/// The setting of a `ConfigError::Value` whose origin is in the main file.
fn refused_in_the_file(result: Result<Config, ConfigError>, what: &str) -> &'static str {
    let (setting, origin, _source) = value_error(result);
    match origin {
        ValueOrigin::File { .. } => setting,
        other => panic!("{what}: expected an origin in the main file, got {other:?}"),
    }
}

/// The setting of a `ConfigError::Value` whose origin is a variable.
fn refused_in_a_variable(result: Result<Config, ConfigError>, what: &str) -> &'static str {
    let (setting, origin, _source) = value_error(result);
    match origin {
        ValueOrigin::Variable { .. } => setting,
        other => panic!("{what}: expected the origin of a variable, got {other:?}"),
    }
}

#[test]
fn case_39_a_load_reports_the_first_failure_in_the_order_of_the_steps() {
    // (a) A fault of the reader comes before a value in the file and an unknown variable.
    match load(
        "socket = \"rel\"\nsockt = 1\n",
        &[("PERO_DAEMON_SOCKT", "x")],
    ) {
        Err(ConfigError::File { .. }) => {}
        other => panic!("(a): expected ConfigError::File, got {other:?}"),
    }

    // (b) The values in the file are checked in table order, not in the order of the file.
    let b = load("socket = \"rel\"\nspaces_root = \"rel\"\n", &[HOME]);
    assert_eq!(refused_in_the_file(b, "(b)"), "spaces_root");

    // (c) The same, for two other kinds.
    let c = load("log_level = \"x\"\nmax_steps = 0\n", &[HOME]);
    assert_eq!(refused_in_the_file(c, "(c)"), "max_steps");

    // (d) A value in the file comes before an unknown variable.
    let d = load("socket = \"rel\"\n", &[("PERO_DAEMON_SOCKT", "x")]);
    assert_eq!(refused_in_the_file(d, "(d)"), "socket");

    // (e) A value in the file is checked although a variable overrides it.
    let e = load("socket = \"rel\"\n", &[HOME, ("PERO_DAEMON_SOCKET", "/ok")]);
    assert_eq!(refused_in_the_file(e, "(e)"), "socket");

    // (f) An unknown variable comes before the value of a variable. The step comes before
    // the defaults, so it makes no difference whether there is a home folder.
    let f = [("PERO_DAEMON_SOCKT", "x"), ("PERO_DAEMON_SOCKET", "rel")];
    let f_with_home = [HOME, f[0], f[1]];
    for pairs in [&f[..], &f_with_home[..]] {
        match Config::load(None, &env(pairs)) {
            Err(ConfigError::UnknownVariable { variable }) => {
                assert_eq!(variable, "PERO_DAEMON_SOCKT", "(f)");
            }
            other => panic!("(f): expected ConfigError::UnknownVariable, got {other:?}"),
        }
    }

    // (g) The values of the variables are checked in table order, with or without a home
    // folder.
    let g = [
        ("PERO_DAEMON_LOG_LEVEL", "x"),
        ("PERO_DAEMON_APPS_ROOT", "rel"),
    ];
    let g_with_home = [HOME, g[0], g[1]];
    for pairs in [&g[..], &g_with_home[..]] {
        let result = Config::load(None, &env(pairs));
        assert_eq!(refused_in_a_variable(result, "(g)"), "apps_root");
    }

    // (h) The value of a variable comes before a default that cannot be built.
    let h = Config::load(None, &env(&[("PERO_DAEMON_LOG_LEVEL", "x")]));
    assert_eq!(refused_in_a_variable(h, "(h)"), "log_level");

    // (i) A default that cannot be built comes before the comparison of the roots.
    match Config::load(
        None,
        &env(&[
            ("PERO_DAEMON_SPACES_ROOT", "/a"),
            ("PERO_DAEMON_DATA_ROOT", "/a"),
        ]),
    ) {
        Err(ConfigError::NoHome { setting, .. }) => assert_eq!(setting, "apps_root", "(i)"),
        other => panic!("(i): expected ConfigError::NoHome, got {other:?}"),
    }

    // (j) The data root is compared with the spaces root first.
    match Config::load(
        None,
        &env(&[
            HOME,
            ("PERO_DAEMON_SPACES_ROOT", "/a"),
            ("PERO_DAEMON_APPS_ROOT", "/a/b"),
            ("PERO_DAEMON_DATA_ROOT", "/a"),
        ]),
    ) {
        Err(ConfigError::Overlap { setting, .. }) => assert_eq!(setting, "spaces_root", "(j)"),
        other => panic!("(j): expected ConfigError::Overlap, got {other:?}"),
    }

    // (k) A main file that cannot be read comes before an unknown variable.
    let folder = temp();
    let missing = folder.path().join("missing.toml");
    match Config::load(Some(&missing), &env(&[("PERO_DAEMON_SOCKT", "x")])) {
        Err(ConfigError::Read { .. }) => {}
        other => panic!("(k): expected ConfigError::Read, got {other:?}"),
    }
}
