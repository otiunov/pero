//! Cases 68 to 74, added in design iteration 2: the socket against the roots (O4), `..` in a
//! path (V2, R2), the kind and the size of the main file (P5 to P7, G4), and control
//! characters in a path or a name (G5, section 5.5).

use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use pero_config::{ClientConfig, Config, ConfigError, ValueError};
use tempfile::TempDir;

use crate::support::{
    HOME, PATH_SETTINGS, chain, env, env_and, file, has_control, in_file, in_variable, load, os,
    roots_env, temp, text_of, value_column, value_error, variable_of, with, write,
};

/// The parts of a `ConfigError::SocketOverlap`: the socket, the setting and its path. Any
/// other result fails the test.
fn socket_overlap(
    result: Result<Config, ConfigError>,
    what: &str,
) -> (String, &'static str, String) {
    match result {
        Err(ConfigError::SocketOverlap {
            socket,
            setting,
            path,
        }) => (socket, setting, path),
        other => panic!("{what}: expected ConfigError::SocketOverlap, got {other:?}"),
    }
}

#[test]
fn case_68_a_socket_that_overlaps_a_root_other_than_by_lying_in_the_data_root_is_refused() {
    // The data root, the spaces root, the apps root, the socket, and the setting that is
    // reported: the loads 1 to 13 of the case.
    let cases = [
        // The socket is a root.
        ("/d", "/s", "/a", "/s", "spaces_root"),
        ("/d", "/s", "/a", "/a", "apps_root"),
        ("/d", "/s", "/a", "/d", "data_root"),
        ("/d", "/s", "/a", "/d/", "data_root"),
        ("/srv/d/", "/s", "/a", "/srv//d/.", "data_root"),
        // The socket lies inside the spaces root or the apps root.
        (
            "/d",
            "/srv/spaces",
            "/a",
            "/srv/spaces/pero.sock",
            "spaces_root",
        ),
        (
            "/d",
            "/s",
            "/srv/apps",
            "/srv/apps/run/pero.sock",
            "apps_root",
        ),
        // The socket holds a root.
        ("/srv/pero/data", "/s", "/a", "/srv/pero", "data_root"),
        ("/d", "/run/x/spaces", "/a", "/run/x", "spaces_root"),
        ("/d", "/s", "/run/x/apps", "/run/x", "apps_root"),
        // Several refusals: the first in the order of the roots is reported.
        ("/p/d", "/q/s", "/r/a", "/", "spaces_root"),
        ("/p/d", "/q/s", "/q/s/a", "/q/s/a/x.sock", "spaces_root"),
        ("/x/d", "/q/s", "/x/a", "/x", "apps_root"),
    ];
    for (data, spaces, apps, socket, expected) in cases {
        let what = format!("with({data:?}, {spaces:?}, {apps:?}, {socket:?})");
        let (reported_socket, setting, path) =
            socket_overlap(with(data, spaces, apps, socket), &what);
        assert_eq!(setting, expected, "{what}");
        // The error keeps both texts as they were given.
        assert_eq!(reported_socket, socket, "{what}");
        let given = match expected {
            "spaces_root" => spaces,
            "apps_root" => apps,
            _ => data,
        };
        assert_eq!(path, given, "{what}");
    }

    let (socket, _setting, path) = socket_overlap(with("/d", "/s", "/a", "/d/"), "the fourth");
    assert_eq!((socket.as_str(), path.as_str()), ("/d/", "/d"));

    let (socket, _setting, path) =
        socket_overlap(with("/srv/d/", "/s", "/a", "/srv//d/."), "the fifth");
    assert_eq!((socket.as_str(), path.as_str()), ("/srv//d/.", "/srv/d/"));

    let sixth = with("/d", "/srv/spaces", "/a", "/srv/spaces/pero.sock").unwrap_err();
    assert_eq!(
        sixth.to_string(),
        "the socket /srv/spaces/pero.sock and the folder /srv/spaces of the setting spaces_root overlap: the socket may lie inside the data root and in no other root, and it may not be a root or hold one"
    );
    assert!(sixth.source().is_none());

    // The loads 14 to 16, with the roots at their defaults.
    let (socket, setting, path) = socket_overlap(
        load("socket = \"/home/alice/.pero/spaces/pero.sock\"\n", &[HOME]),
        "the fourteenth",
    );
    assert_eq!(socket, "/home/alice/.pero/spaces/pero.sock");
    assert_eq!(setting, "spaces_root");
    assert_eq!(path, "/home/alice/.pero/spaces");

    let (socket, setting, _path) = socket_overlap(
        load("socket = \"/home/alice/.pero/data\"\n", &[HOME]),
        "the fifteenth",
    );
    assert_eq!(socket, "/home/alice/.pero/data");
    assert_eq!(setting, "data_root");

    let (socket, setting, _path) = socket_overlap(
        Config::load(None, &env(&[HOME, ("PERO_DAEMON_SOCKET", "/home/alice")])),
        "the sixteenth",
    );
    assert_eq!(socket, "/home/alice");
    assert_eq!(setting, "spaces_root");
}

#[test]
fn case_69_the_roots_are_compared_before_the_socket_and_a_client_compares_neither() {
    for (result, expected) in [
        (with("/a", "/a", "/q", "/a/x"), "spaces_root"),
        (with("/d", "/s", "/d/a", "/s"), "apps_root"),
    ] {
        match result {
            Err(ConfigError::Overlap { setting, .. }) => assert_eq!(setting, expected),
            other => panic!("expected ConfigError::Overlap for {expected}, got {other:?}"),
        }
    }

    // The variables of the first and of the sixth load of case 68.
    let first = ClientConfig::load(None, &roots_env("/d", "/s", "/a", "/s")).unwrap();
    assert_eq!(first.socket(), "/s");
    let sixth = ClientConfig::load(
        None,
        &roots_env("/d", "/srv/spaces", "/a", "/srv/spaces/pero.sock"),
    )
    .unwrap();
    assert_eq!(sixth.socket(), "/srv/spaces/pero.sock");
}

#[test]
fn case_70_a_parent_component_is_refused_in_a_root_in_the_socket_and_in_the_home_folder() {
    for setting in PATH_SETTINGS {
        let variable = variable_of(setting);

        for value in ["/a/../b", "/..", "/a/..", "/../a", "/a//../b"] {
            let expected = ValueError::ParentComponent {
                value: value.to_owned(),
            };

            let (named, origin, source) =
                value_error(Config::load(None, &env(&[HOME, (variable, value)])));
            assert_eq!(named, setting, "{variable}={value}");
            assert_eq!(origin, in_variable(variable), "{variable}={value}");
            assert_eq!(source, expected, "{variable}={value}");

            let main_file = file(format!("{setting} = \"{value}\"\n"));
            let (named, origin, source) =
                value_error(Config::load(Some(main_file.path()), &env(&[HOME])));
            assert_eq!(named, setting, "{setting} = {value:?}");
            assert_eq!(
                origin,
                in_file(main_file.text(), 1, value_column(setting)),
                "{setting} = {value:?}"
            );
            assert_eq!(source, expected, "{setting} = {value:?}");
        }

        // The order of the rule: not absolute and a control character come before `..`.
        let (named, origin, source) =
            value_error(Config::load(None, &env(&[HOME, (variable, "../x")])));
        assert_eq!(named, setting);
        assert_eq!(origin, in_variable(variable));
        assert_eq!(
            source,
            ValueError::NotAbsolute {
                value: "../x".to_owned()
            }
        );

        let (named, origin, source) =
            value_error(Config::load(None, &env(&[HOME, (variable, "/a/..\n")])));
        assert_eq!(named, setting);
        assert_eq!(origin, in_variable(variable));
        assert_eq!(
            source,
            ValueError::ControlCharacter {
                value: "/a/..\n".to_owned()
            }
        );
    }

    let error = Config::load(
        None,
        &env(&[HOME, ("PERO_DAEMON_DATA_ROOT", "/srv/x/../pero")]),
    )
    .unwrap_err();
    assert_eq!(
        chain(&error),
        "the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT: \"/srv/x/../pero\" holds the path component \"..\""
    );

    // Two dots inside a longer name are no `..` component, and the `PATH` of steps may
    // hold one.
    let accepted = Config::load(
        None,
        &env(&[
            ("PERO_DAEMON_SPACES_ROOT", "/a/..b"),
            ("PERO_DAEMON_APPS_ROOT", "/a/.../c"),
            ("PERO_DAEMON_DATA_ROOT", "/d/b.."),
            ("PERO_DAEMON_SOCKET", "/r/.. /p.sock"),
            ("PERO_DAEMON_PATH", "../bin:/a/../b"),
        ]),
    )
    .unwrap();
    assert_eq!(accepted.spaces_root(), "/a/..b");
    assert_eq!(accepted.apps_root(), "/a/.../c");
    assert_eq!(accepted.data_root(), "/d/b..");
    assert_eq!(accepted.socket(), "/r/.. /p.sock");
    assert_eq!(accepted.path(), "../bin:/a/../b");

    // A `HOME` with a `..` component gives no home folder.
    for home in ["/h/../x", "/..", "/h/.."] {
        let environment = env(&[("HOME", home)]);
        match Config::load(None, &environment) {
            Err(ConfigError::NoHome { setting, variable }) => {
                assert_eq!(setting, "spaces_root", "HOME={home}");
                assert_eq!(variable, "PERO_DAEMON_SPACES_ROOT", "HOME={home}");
            }
            other => panic!("HOME={home}: expected ConfigError::NoHome, got {other:?}"),
        }
        match ClientConfig::load(None, &environment) {
            Err(ConfigError::NoHome { setting, variable }) => {
                assert_eq!(setting, "socket", "HOME={home}");
                assert_eq!(variable, "PERO_DAEMON_SOCKET", "HOME={home}");
            }
            other => panic!("HOME={home}: expected ConfigError::NoHome, got {other:?}"),
        }
    }
}

/// The longest path of a Unix socket that a test binds, in bytes: the limits of the systems
/// are 104 and 108.
const MAX_SOCKET_PATH_BYTES: usize = 100;

/// A temporary folder in which a socket named `s` can be bound: the usual one, or one in
/// `/tmp` when the usual one has too long a path.
fn folder_for_a_socket() -> TempDir {
    let usual = temp();
    if usual.path().join("s").as_os_str().len() <= MAX_SOCKET_PATH_BYTES {
        return usual;
    }
    match tempfile::tempdir_in("/tmp") {
        Ok(short) => short,
        Err(error) => panic!("cannot create a temporary folder in /tmp: {error}"),
    }
}

/// The file in a `ConfigError::NotAFile`; any other result fails the test.
fn not_a_file<T: std::fmt::Debug>(result: Result<T, ConfigError>, what: &str) -> String {
    match result {
        Err(ConfigError::NotAFile { file }) => file,
        other => panic!("{what}: expected ConfigError::NotAFile, got {other:?}"),
    }
}

#[test]
fn case_71_a_main_file_that_is_no_regular_file_is_refused_and_a_link_is_followed() {
    let folder = folder_for_a_socket();
    let t = folder.path();
    let real = t.join("real.toml");
    let link = t.join("link.toml");
    let dangling = t.join("dangling.toml");
    let to_folder = t.join("to_folder");
    let socket = t.join("s");
    write(&real, "max_steps = 2\n");
    symlink(&real, &link).unwrap();
    symlink(t.join("nothing.toml"), &dangling).unwrap();
    symlink(t, &to_folder).unwrap();
    // Held until the end of the test. Nothing connects to it.
    let _listener = UnixListener::bind(&socket).unwrap();
    let home = env(&[HOME]);

    // The folder, with both loads.
    let error = Config::load(Some(t), &home).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "the configuration file {} is not a regular file",
            text_of(t)
        )
    );
    assert!(error.source().is_none());
    assert_eq!(
        not_a_file::<Config>(Err(error), "the folder, Config::load"),
        text_of(t)
    );
    assert_eq!(
        not_a_file(
            ClientConfig::load(Some(t), &home),
            "the folder, ClientConfig::load"
        ),
        text_of(t)
    );

    // A device, given by the option and given by the variable.
    assert_eq!(
        not_a_file(
            Config::load(Some(Path::new("/dev/null")), &home),
            "/dev/null by the option"
        ),
        "/dev/null"
    );
    assert_eq!(
        not_a_file(
            Config::load(None, &env(&[HOME, ("PERO_CONFIG", "/dev/null")])),
            "/dev/null by PERO_CONFIG"
        ),
        "/dev/null"
    );

    // A socket, and a link to a folder.
    assert_eq!(
        not_a_file(Config::load(Some(&socket), &home), "a socket"),
        text_of(&socket)
    );
    assert_eq!(
        not_a_file(Config::load(Some(&to_folder), &home), "a link to a folder"),
        text_of(&to_folder)
    );

    // A link to a regular file is read as that file.
    let linked = Config::load(Some(&link), &home).unwrap();
    assert_eq!(linked.max_steps(), 2);
    assert_eq!(linked.file(), Some(text_of(&link)));

    // A link to nothing.
    match Config::load(Some(&dangling), &home) {
        Err(ConfigError::Read { file, source }) => {
            assert_eq!(file, text_of(&dangling));
            assert_eq!(source.kind(), ErrorKind::NotFound);
        }
        other => panic!("a dangling link: expected ConfigError::Read, got {other:?}"),
    }

    // A path through a regular file.
    let through = real.join("x.toml");
    match Config::load(Some(&through), &home) {
        Err(ConfigError::Read { file, .. }) => assert_eq!(file, text_of(&through)),
        other => panic!("a path through a file: expected ConfigError::Read, got {other:?}"),
    }
}

/// Calls `load` with the named pipe on a thread of its own and waits for the result with the
/// watchdog of the harness.
///
/// The thread is never joined: a load that opened the pipe would wait in `open` for a writer
/// that never comes, and a join would wait with it. The watchdog of `wait_for` then ends the
/// test as a failure, and the waiting thread ends with the test process. A load that
/// panicked closes the channel, which fails the test at once.
fn load_on_a_thread<T: Send + 'static>(
    which: &str,
    pipe: &Path,
    load: fn(Option<&Path>, &pero_config::Environment) -> Result<T, ConfigError>,
) -> Result<T, ConfigError> {
    let (sender, receiver) = mpsc::channel();
    let path: PathBuf = pipe.to_owned();
    std::thread::spawn(move || {
        let result = load(Some(&path), &env(&[HOME]));
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(result);
    });
    wait_for(
        &format!("{which} to return for a named pipe that nobody writes to"),
        || match receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                panic!("the thread of {which} ended without a result: the load panicked")
            }
        },
    )
}

#[test]
fn case_72_a_named_pipe_is_refused_without_being_opened() {
    let folder = temp();
    let pipe = folder.path().join("pipe.toml");
    // `mkfifo` ends at once; `status` runs it to its end and collects it.
    let status = match Command::new("mkfifo")
        .arg(&pipe)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("cannot run mkfifo: {error}"),
    };
    assert!(status.success(), "mkfifo ended with {status}");

    // Nothing opens the pipe during the whole test: not the test, and not a correct load.
    let daemon = load_on_a_thread("Config::load", &pipe, Config::load);
    assert_eq!(not_a_file(daemon, "Config::load"), text_of(&pipe));

    let client = load_on_a_thread("ClientConfig::load", &pipe, ClientConfig::load);
    assert_eq!(not_a_file(client, "ClientConfig::load"), text_of(&pipe));
}

/// The file in a `ConfigError::FileTooLarge`, after it has checked the text and that the
/// error has no source. Any other result fails the test.
fn too_large<T: std::fmt::Debug>(result: Result<T, ConfigError>, what: &str) -> String {
    let error = match result {
        Err(error) => error,
        Ok(value) => panic!("{what}: expected ConfigError::FileTooLarge, got {value:?}"),
    };
    assert!(error.source().is_none(), "{what}");
    let text = error.to_string();
    match error {
        ConfigError::FileTooLarge { file } => {
            assert_eq!(
                text,
                format!("the configuration file {file} has more than 1048576 bytes"),
                "{what}"
            );
            file
        }
        other => panic!("{what}: expected ConfigError::FileTooLarge, got {other:?}"),
    }
}

#[test]
fn case_73_a_main_file_may_have_1048576_bytes_and_not_one_more() {
    // `max_steps = 2`, a line feed, and one comment line that fills the text up to
    // 1 048 576 bytes, its line feed included.
    let mut text = String::from("max_steps = 2\n#");
    text.push_str(&"x".repeat(1_048_575 - text.len()));
    text.push('\n');
    assert_eq!(text.len(), 1_048_576);

    let folder = temp();
    let f = folder.path().join("pero.toml");
    let home = env(&[HOME]);

    // Exactly the bound.
    write(&f, &text);
    let config = Config::load(Some(&f), &home).unwrap();
    assert_eq!(config.max_steps(), 2);
    ClientConfig::load(Some(&f), &home).unwrap();

    // One byte more.
    write(&f, format!("{text}\n"));
    assert_eq!(fs::metadata(&f).unwrap().len(), 1_048_577);
    assert_eq!(
        too_large(Config::load(Some(&f), &home), "one byte more, Config::load"),
        text_of(&f)
    );
    assert_eq!(
        too_large(
            ClientConfig::load(Some(&f), &home),
            "one byte more, ClientConfig::load"
        ),
        text_of(&f)
    );

    // The size is reported before the content.
    write(&f, vec![0xff_u8; 1_048_577]);
    assert_eq!(
        too_large(
            Config::load(Some(&f), &home),
            "1 048 577 bytes 0xff, Config::load"
        ),
        text_of(&f)
    );
    assert_eq!(
        too_large(
            ClientConfig::load(Some(&f), &home),
            "1 048 577 bytes 0xff, ClientConfig::load"
        ),
        text_of(&f)
    );

    // Within the bound the content is looked at.
    write(&f, vec![0xff_u8; 1_048_576]);
    match Config::load(Some(&f), &home) {
        Err(ConfigError::FileNotUtf8 { file }) => assert_eq!(file, text_of(&f)),
        other => panic!("Config::load: expected ConfigError::FileNotUtf8, got {other:?}"),
    }
    match ClientConfig::load(Some(&f), &home) {
        Err(ConfigError::FileNotUtf8 { file }) => assert_eq!(file, text_of(&f)),
        other => panic!("ClientConfig::load: expected ConfigError::FileNotUtf8, got {other:?}"),
    }
}

/// A text with every control character replaced by U+FFFD: how a message shows a path of the
/// main file and the name of a variable.
fn shown(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                '\u{fffd}'
            } else {
                character
            }
        })
        .collect()
}

#[test]
fn case_74_a_control_character_in_a_path_or_a_name_is_replaced_in_the_message_only() {
    let folder = temp();
    let t = folder.path();
    // `a`, a line feed, `b`, the character U+0007 and `.toml`.
    let odd_path = t.join("a\nb\u{7}.toml");
    let odd = text_of(&odd_path);
    let odd_shown = shown(odd);
    assert_eq!(odd_shown, format!("{}/a\u{fffd}b\u{fffd}.toml", text_of(t)));
    let home = env(&[HOME]);
    let mut chains = Vec::new();

    // Nothing exists at the path.
    let error = Config::load(Some(&odd_path), &home).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("cannot read the configuration file {odd_shown}")
    );
    chains.push(chain(&error));
    match error {
        ConfigError::Read { file, .. } => assert_eq!(file, odd),
        other => panic!("expected ConfigError::Read, got {other:?}"),
    }

    // An unknown key.
    write(&odd_path, "sockt = 1\n");
    let error = Config::load(Some(&odd_path), &home).unwrap_err();
    let text = error.to_string();
    let start = format!(
        "the configuration file {odd_shown} is not valid at line 1, column 1: unknown field `sockt`"
    );
    assert!(
        text.starts_with(&start),
        "{text:?} does not start with {start:?}"
    );
    chains.push(chain(&error));
    match error {
        ConfigError::File { file, .. } => assert_eq!(file, odd),
        other => panic!("expected ConfigError::File, got {other:?}"),
    }

    // A value that is refused.
    write(&odd_path, "data_root = \"data\"\n");
    let error = Config::load(Some(&odd_path), &home).unwrap_err();
    assert_eq!(
        chain(&error),
        format!(
            "the setting data_root is not valid in the configuration file {odd_shown}, line 1, column 13: \"data\" is not an absolute path"
        )
    );
    chains.push(chain(&error));
    let (_setting, origin, _source) = value_error::<Config>(Err(error));
    assert_eq!(origin, in_file(odd, 1, 13));

    // Bytes that are not valid UTF-8.
    write(&odd_path, [0xff_u8]);
    let error = Config::load(Some(&odd_path), &home).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("the configuration file {odd_shown} is not valid UTF-8")
    );
    chains.push(chain(&error));
    match error {
        ConfigError::FileNotUtf8 { file } => assert_eq!(file, odd),
        other => panic!("expected ConfigError::FileNotUtf8, got {other:?}"),
    }

    // A valid file: `file()` keeps the control characters.
    write(&odd_path, "max_steps = 2\n");
    let config = Config::load(Some(&odd_path), &home).unwrap();
    assert_eq!(config.file(), Some(odd));
    assert_eq!(config.max_steps(), 2);

    // A folder whose name is `f`, a tab and `g`.
    let g = t.join("f\tg");
    fs::create_dir(&g).unwrap();
    let error = Config::load(Some(&g), &home).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "the configuration file {}/f\u{fffd}g is not a regular file",
            text_of(t)
        )
    );
    chains.push(chain(&error));
    match error {
        ConfigError::NotAFile { file } => assert_eq!(file, text_of(&g)),
        other => panic!("expected ConfigError::NotAFile, got {other:?}"),
    }

    // A path that is not valid UTF-8 and holds a line feed.
    let not_utf8 = os(b"/tmp/\xff\npero.toml");
    let error = Config::load(Some(Path::new(&not_utf8)), &home).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the path of the configuration file, given by the option --config, is not valid UTF-8: /tmp/\u{fffd}\u{fffd}pero.toml"
    );
    chains.push(chain(&error));
    match error {
        ConfigError::FilePathNotUtf8 { path, .. } => assert_eq!(path, "/tmp/\u{fffd}\npero.toml"),
        other => panic!("expected ConfigError::FilePathNotUtf8, got {other:?}"),
    }

    // A variable whose name holds a line feed.
    let error = Config::load(None, &env_and(&[HOME], "PERO_DAEMON_A\nB", "1")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the environment variable PERO_DAEMON_A\u{fffd}B names no setting"
    );
    chains.push(chain(&error));
    match error {
        ConfigError::UnknownVariable { variable } => assert_eq!(variable, "PERO_DAEMON_A\nB"),
        other => panic!("expected ConfigError::UnknownVariable, got {other:?}"),
    }

    assert_eq!(chains.len(), 7);
    for chain in chains {
        assert!(!has_control(&chain), "the chain is {chain:?}");
    }
}
