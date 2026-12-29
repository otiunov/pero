//! Cases 23 to 25, 27 to 31 and 79: the folder of the space files, which of its entries are
//! space files, their names, and the kinds of a file (S1 to S5, N3, Z4). Case 26 is a unit
//! test of the developer.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use pero_config::{Config, ConfigError, Spaces};
use pero_contracts::NameError;
use pero_contracts::api::ManagedBy;

use crate::support::{
    bad_space_name, case_folder, create_folder, link, loaded, names, parent_of, space, write,
};

#[test]
fn case_23_without_a_main_file_there_is_no_space_file_and_a_folder_is_a_space_with_the_defaults() {
    let case = case_folder();
    case.folders(&["prod", "dev"]);

    // `Config::load(None, &env(ROOTS))`: no main file is named.
    let config = Config::load(None, &case.roots_and(&[])).unwrap();
    assert_eq!(config.file(), None);
    let spaces = loaded("no main file", Spaces::load(&config));

    assert_eq!(spaces.files_folder(), None);
    assert_eq!(names(&spaces), ["dev", "prod"]);
    for name in ["dev", "prod"] {
        let space = space(&spaces, name);
        assert_eq!(space.name().as_str(), name);
        assert_eq!(space.file(), None, "{name}");
        assert_eq!(space.managed_by(), ManagedBy::Folder, "{name}");
        assert_eq!(parent_of(space), None, "{name}");
        assert_eq!(
            space.folder(),
            Some(case.text(&format!("spaces/{name}")).as_str()),
            "{name}"
        );
        assert_eq!(space.apps_roots(), ["/x/apps"], "{name}");
        assert_eq!(space.timezone(), "UTC", "{name}");
        assert!(space.schedules_on(), "{name}");
        assert!(space.vars().is_empty(), "{name}");
        assert!(space.pools().is_empty(), "{name}");
        assert!(space.notify_failed().is_empty(), "{name}");
        assert!(space.notify_recovered().is_empty(), "{name}");
    }
    assert!(spaces.ignored().is_empty());
}

#[test]
fn case_24_the_folder_of_the_space_files_need_not_exist_and_may_be_empty() {
    let case = case_folder();
    case.folders(&["prod"]);
    let folder = case.text("spaces.d");

    // There is no `<t>/spaces.d`.
    assert!(!case.path("spaces.d").exists());
    let missing = loaded("no folder spaces.d", case.spaces(&[]));
    assert_eq!(missing.files_folder(), Some(folder.as_str()));
    assert_eq!(names(&missing), ["prod"]);
    assert_eq!(space(&missing, "prod").file(), None);

    // An empty one.
    create_folder(&case.path("spaces.d"));
    let empty = loaded("an empty folder spaces.d", case.spaces(&[]));
    assert_eq!(empty.files_folder(), Some(folder.as_str()));
    assert_eq!(names(&empty), ["prod"]);
    assert_eq!(space(&empty, "prod").file(), None);
}

#[test]
fn case_25_the_folder_is_found_from_the_text_of_the_path_of_the_main_file() {
    // (a) The path of the main file has two `/` before its name: the text is kept.
    let case = case_folder();
    case.space("prod", "");
    let doubled = format!("{}//pero.toml", case.t());
    let config = Config::load(Some(Path::new(&doubled)), &case.roots_and(&[])).unwrap();
    let spaces = loaded("(a)", Spaces::load(&config));
    assert_eq!(
        spaces.files_folder(),
        Some(format!("{}//spaces.d", case.t()).as_str())
    );
    assert_eq!(
        space(&spaces, "prod").file(),
        Some(format!("{}//spaces.d/prod.toml", case.t()).as_str())
    );

    // (b) The main file is a link: the space files lie next to the link, not next to the
    // file that it leads to.
    let case = case_folder();
    create_folder(&case.path("conf/spaces.d"));
    write(&case.path("conf/spaces.d/x.toml"), "");
    write(&case.path("conf/real.toml"), "");
    case.space("y", "");
    link(&case.path("conf/real.toml"), &case.path("link.toml"));
    let config = Config::load(Some(&case.path("link.toml")), &case.roots_and(&[])).unwrap();
    let spaces = loaded("(b)", Spaces::load(&config));
    assert_eq!(names(&spaces), ["y"]);
    assert_eq!(spaces.files_folder(), Some(case.text("spaces.d").as_str()));
}

#[test]
fn case_27_a_folder_of_the_space_files_that_is_a_file_cannot_be_listed() {
    let case = case_folder();
    write(&case.path("spaces.d"), "");

    match case.spaces(&[]) {
        Err(ConfigError::ReadSpaceFiles { folder, source }) => {
            assert_eq!(folder, case.text("spaces.d"));
            assert_eq!(source.kind(), ErrorKind::NotADirectory);
        }
        other => panic!("expected ConfigError::ReadSpaceFiles, got {other:?}"),
    }
}

#[test]
fn case_28_an_entry_that_is_no_space_file_is_passed_over_whatever_it_is() {
    let case = case_folder();
    case.entry("README", "hello");
    case.entry("notes.txt", "x");
    // None of these is read: as a space file each would be refused for its unknown key.
    for name in ["prod.toml.bak", "dev.TOML", ".hidden.toml", ".toml", "toml"] {
        case.entry(name, "timezon = 1\n");
    }
    create_folder(&case.path("spaces.d/old"));
    write(&case.path("spaces.d/old/x.toml"), "timezon = 1\n");
    case.space("prod", "schedules_on = false\n");

    let spaces = loaded("a folder with other entries", case.spaces(&[]));
    assert_eq!(names(&spaces), ["prod"]);
    assert!(!space(&spaces, "prod").schedules_on());
}

#[test]
fn case_29_the_name_of_a_space_file_is_a_space_name() {
    let long = "a".repeat(65);
    let refused = [
        ("Prod", bad_space_name("Prod", 'P', 0)),
        ("a.b", bad_space_name("a.b", '.', 1)),
        ("-x", bad_space_name("-x", '-', 0)),
        ("my team", bad_space_name("my team", ' ', 2)),
        (
            long.as_str(),
            NameError::TooLong {
                what: "space name",
                value: long.clone(),
            },
        ),
    ];
    for (name, error) in refused {
        let case = case_folder();
        // The file is not opened: its text would be refused for its unknown key.
        case.space(name, "timezon = 1\n");
        match case.spaces(&[]) {
            Err(ConfigError::SpaceFileName { file, source }) => {
                assert_eq!(file, case.sf(name), "{name}");
                assert_eq!(source, error, "{name}");
            }
            other => panic!("{name}: expected ConfigError::SpaceFileName, got {other:?}"),
        }
    }

    // Four names that are space names, the longest of them with 64 characters.
    let longest = "a".repeat(64);
    let case = case_folder();
    for name in ["a", "0", "a-b_c", longest.as_str()] {
        case.space(name, "");
    }
    let spaces = loaded("four space files", case.spaces(&[]));
    assert_eq!(names(&spaces), ["0", "a", "a-b_c", longest.as_str()]);
}

#[test]
fn case_30_a_space_file_for_the_built_in_space_is_refused_without_being_opened() {
    for text in ["", "timezon = 1\n"] {
        let case = case_folder();
        case.space("system", text);
        match case.spaces(&[]) {
            Err(ConfigError::ReservedSpace { file }) => assert_eq!(file, case.sf("system")),
            other => panic!("{text:?}: expected ConfigError::ReservedSpace, got {other:?}"),
        }
    }
}

#[test]
fn case_31_a_space_file_is_a_regular_file_of_bounded_size_in_utf8_and_a_link_is_followed() {
    // (a) A folder with the name of a space file.
    let case = case_folder();
    create_folder(&case.path("spaces.d/prod.toml"));
    match case.spaces(&[]) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("prod")),
        other => panic!("(a): expected ConfigError::NotAFile, got {other:?}"),
    }

    // (b) One byte more than the bound; exactly the bound; bytes that are not UTF-8.
    let case = case_folder();
    case.entry("prod.toml", vec![b'#'; 1_048_577]);
    assert_eq!(
        fs::metadata(case.path("spaces.d/prod.toml")).unwrap().len(),
        1_048_577
    );
    match case.spaces(&[]) {
        Err(ConfigError::FileTooLarge { file }) => assert_eq!(file, case.sf("prod")),
        other => panic!("(b), 1 048 577 bytes: expected ConfigError::FileTooLarge, got {other:?}"),
    }
    case.entry("prod.toml", vec![b'#'; 1_048_576]);
    let at_the_bound = loaded("(b), 1 048 576 bytes", case.spaces(&[]));
    assert_eq!(names(&at_the_bound), ["prod"]);
    case.entry("prod.toml", [0x66_u8, 0xff, 0x0a]);
    match case.spaces(&[]) {
        Err(ConfigError::FileNotUtf8 { file }) => assert_eq!(file, case.sf("prod")),
        other => panic!("(b), three bytes: expected ConfigError::FileNotUtf8, got {other:?}"),
    }

    // (c) A link to a regular file is read as that file, and the path stays that of the
    // link.
    let case = case_folder();
    create_folder(&case.path("elsewhere"));
    write(&case.path("elsewhere/real.toml"), "schedules_on = false\n");
    create_folder(&case.path("spaces.d"));
    link(
        &case.path("elsewhere/real.toml"),
        &case.path("spaces.d/prod.toml"),
    );
    let linked = loaded("(c)", case.spaces(&[]));
    let prod = space(&linked, "prod");
    assert!(!prod.schedules_on());
    assert_eq!(prod.file(), Some(case.sf("prod").as_str()));

    // (d) A link that leads nowhere.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    link(&case.path("nowhere"), &case.path("spaces.d/prod.toml"));
    match case.spaces(&[]) {
        Err(ConfigError::Read { file, source }) => {
            assert_eq!(file, case.sf("prod"));
            assert_eq!(source.kind(), ErrorKind::NotFound);
        }
        other => panic!("(d): expected ConfigError::Read, got {other:?}"),
    }
}

/// Creates a named pipe with the command `mkfifo` and checks that it succeeded.
fn named_pipe(path: &Path) {
    // `mkfifo` ends at once; `status` runs it to its end and collects it.
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("cannot run mkfifo: {error}"),
    };
    assert!(
        status.success(),
        "mkfifo {} ended with {status}",
        path.display()
    );
}

/// Calls `Spaces::load` on a thread of its own and waits for the result with the watchdog
/// of the harness.
///
/// The thread is never joined: a load that opened a named pipe would wait in `open` for a
/// writer that never comes, and a join would wait with it. The watchdog of `wait_for` then
/// ends the test as a failure, and the waiting thread ends with the test process. A load
/// that panicked closes the channel, which fails the test at once.
fn load_on_a_thread(what: &str, config: Config) -> Result<Spaces, ConfigError> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = Spaces::load(&config);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(result);
    });
    wait_for(
        &format!("Spaces::load to return, {what}"),
        || match receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                panic!(
                    "{what}: the thread of Spaces::load ended without a result: the load panicked"
                )
            }
        },
    )
}

#[test]
fn case_79_a_pipe_a_socket_and_a_device_are_refused_or_passed_over_without_being_opened() {
    // Nothing opens a pipe during the whole test: not the test, and not a correct load.

    // (a) A named pipe with the name of a space file.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    named_pipe(&case.path("spaces.d/prod.toml"));
    let config = case.loaded_config(&[]);
    match load_on_a_thread("(a), with a named pipe as a space file", config) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("prod")),
        other => panic!("(a): expected ConfigError::NotAFile, got {other:?}"),
    }

    // (b) A named pipe that is no space file, and one in the spaces root: both are passed
    // over.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    named_pipe(&case.path("spaces.d/README"));
    named_pipe(&case.path("spaces/pipe"));
    case.folders(&["prod"]);
    let config = case.loaded_config(&[]);
    let spaces = loaded(
        "(b)",
        load_on_a_thread("(b), with two named pipes that are passed over", config),
    );
    assert_eq!(names(&spaces), ["prod"]);
    assert!(spaces.ignored().is_empty());

    // (c) A Unix socket, held until the end of the test. Nothing connects to it.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    let _listener = match UnixListener::bind(case.path("spaces.d/a.toml")) {
        Ok(listener) => listener,
        Err(error) => panic!("cannot bind a socket at {}: {error}", case.sf("a")),
    };
    match case.spaces(&[]) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("a")),
        other => panic!("(c): expected ConfigError::NotAFile, got {other:?}"),
    }

    // (d) A link to a device.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    link(Path::new("/dev/null"), &case.path("spaces.d/a.toml"));
    match case.spaces(&[]) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("a")),
        other => panic!("(d): expected ConfigError::NotAFile, got {other:?}"),
    }

    // (e) A link to a folder.
    let case = case_folder();
    create_folder(&case.path("spaces.d"));
    link(&case.path("spaces"), &case.path("spaces.d/a.toml"));
    match case.spaces(&[]) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("a")),
        other => panic!("(e): expected ConfigError::NotAFile, got {other:?}"),
    }
}
