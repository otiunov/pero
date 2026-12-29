//! Cases 21 to 32: how a secrets file is read: what the path names, the mode, the size and
//! the encoding, and the order of these checks (specification, F1 to F5, D6 to D9).

use std::io::{ErrorKind, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use pero_config::{EnvFileSecrets, SecretLineError};

use crate::support::{
    Fetched, Names, assert_gives, assert_names, assert_not_a_file_at, assert_read_at, case_folder,
    chain, create_folder, fetch_of, link, mode_of, mode_until_dropped, names_of, set_mode, tree,
    write,
};

#[test]
fn case_21_a_secrets_file_that_is_named_and_missing_is_an_error_of_every_call_that_needs_it() {
    let case = case_folder();
    case.keyed("prod", "");
    let before = tree(case.root());

    let names = case.names("prod");
    let text = match &names {
        Err(error) => chain(error),
        Ok(found) => panic!("case 21: expected SecretsError::Read, got {found:?}"),
    };
    case.assert_read("case 21, names", names, "prod", ErrorKind::NotFound);
    case.assert_read(
        "case 21, fetch",
        case.fetch("prod", &["A"]),
        "prod",
        ErrorKind::NotFound,
    );
    // A call without names needs no file.
    assert_gives("case 21, fetch without names", case.fetch("prod", &[]), &[]);

    let start = format!(
        "cannot read the secrets file {} of the space prod: ",
        case.ef("prod")
    );
    assert!(
        text.starts_with(&start),
        "the chain {text:?} does not start with {start:?}"
    );
    assert!(
        text.len() > start.len(),
        "the chain {text:?} does not name its cause"
    );

    assert_eq!(tree(case.root()), before, "the calls changed the tree");
}

#[test]
fn case_22_a_folder_is_not_a_secrets_file() {
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.ef_path("prod"));

    case.assert_not_a_file("case 22, names", case.names("prod"), "prod");
    case.assert_not_a_file("case 22, fetch", case.fetch("prod", &["A"]), "prod");
}

#[test]
fn case_23_a_device_and_a_socket_are_not_secrets_files() {
    // (a) A link to a device: the kind is that of what the link leads to.
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.path("secrets"));
    link(Path::new("/dev/null"), &case.ef_path("prod"));
    case.assert_not_a_file("case 23 (a)", case.names("prod"), "prod");

    // (b) A Unix socket, held until the end of the test. Nothing connects to it.
    let case = case_folder();
    let socket = case.text("s");
    case.names_file("prod", &socket, "");
    let _listener = match UnixListener::bind(case.path("s")) {
        Ok(listener) => listener,
        Err(error) => panic!("cannot bind a socket at {socket}: {error}"),
    };
    set_mode(&case.path("s"), 0o600);
    assert_not_a_file_at("case 23 (b)", case.names("prod"), "prod", &socket);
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

#[test]
fn case_24_a_named_pipe_is_refused_without_being_opened() {
    // Nothing opens the pipe during the whole test: not the test, and not a correct
    // provider.
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.path("secrets"));
    named_pipe(&case.ef_path("prod"));
    case.mode("prod", 0o600);

    // One provider, built and used on a thread of its own. The thread is never joined: a
    // provider that opened the pipe, when it is built or in a call, would wait in `open` for
    // a writer that never comes, and a join would wait with it. The watchdog of `wait_for`
    // then ends the test as a failure, and the waiting thread ends with the test process. A
    // call that panicked closes the channel, which fails the test at once.
    let spaces = case.loaded_spaces();
    let (sender, receiver) = mpsc::channel::<(Names, Fetched)>();
    std::thread::spawn(move || {
        let provider = EnvFileSecrets::new(&spaces);
        let names = names_of(&provider, "prod");
        let fetched = fetch_of(&provider, "prod", &["A"]);
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send((names, fetched));
    });
    let (names, fetched) = wait_for(
        "names and fetch to return for a secrets file that is a named pipe",
        || match receiver.try_recv() {
            Ok(results) => Some(results),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                panic!(
                    "case 24: the thread of the provider ended without a result: a call panicked"
                )
            }
        },
    );

    case.assert_not_a_file("case 24, names", names, "prod");
    case.assert_not_a_file("case 24, fetch", fetched, "prod");
}

#[test]
fn case_25_a_link_is_followed_and_the_error_names_the_path_of_the_space_file() {
    // (a) A link to nowhere.
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.path("secrets"));
    link(&case.path("nowhere"), &case.ef_path("prod"));
    case.assert_read(
        "case 25 (a)",
        case.names("prod"),
        "prod",
        ErrorKind::NotFound,
    );

    // (b) A link to a regular file is read as that file.
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.path("secrets"));
    let real = case.path("real.env");
    write(&real, "A=made-up-1\n");
    set_mode(&real, 0o600);
    link(&real, &case.ef_path("prod"));
    assert_names("case 25 (b)", case.names("prod"), &["A"]);

    // (c) The mode is that of the file, and `file` is the path of the link.
    set_mode(&real, 0o640);
    case.assert_open_to_others("case 25 (c)", case.names("prod"), "prod", 0o640);
}

#[test]
fn case_26_a_path_through_a_regular_file_cannot_be_read() {
    let case = case_folder();
    let file = case.text("pero.toml/prod.env");
    case.names_file("prod", &file, "");

    // The kind of the source is not compared.
    assert_read_at("case 26", case.names("prod"), "prod", &file, None);
}

#[test]
fn case_27_a_file_that_only_its_owner_may_reach_is_read() {
    let case = case_folder();
    case.keyed("prod", "");
    case.secrets("prod", "A=made-up-1\n");

    for mode in [0o600, 0o400, 0o700, 0o500] {
        case.mode("prod", mode);
        assert_names(
            &format!("case 27, names with the mode {mode:04o}"),
            case.names("prod"),
            &["A"],
        );
        assert_gives(
            &format!("case 27, fetch with the mode {mode:04o}"),
            case.fetch("prod", &["A"]),
            &[("A", "made-up-1")],
        );
    }

    // One more row, for F4 (design review 1, finding 9 (c)): the folders above the file are
    // not looked at. The folder that holds the file is open to everybody, the file is not.
    // The guard puts the mode of the folder back, also when the test fails.
    case.mode("prod", 0o600);
    let folder = case.path("secrets");
    let before = mode_of(&folder);
    let _guard = mode_until_dropped(&folder, 0o777, before);
    assert_names(
        "case 27, names with the folder of the file at 0777",
        case.names("prod"),
        &["A"],
    );
    assert_gives(
        "case 27, fetch with the folder of the file at 0777",
        case.fetch("prod", &["A"]),
        &[("A", "made-up-1")],
    );
}

#[test]
fn case_28_a_file_that_the_group_or_others_may_reach_is_refused() {
    let case = case_folder();
    case.keyed("prod", "");
    case.secrets("prod", "A=made-up-1\n");

    // One provider for the whole case.
    let provider = case.provider();
    for mode in [
        0o640, 0o604, 0o660, 0o644, 0o666, 0o610, 0o601, 0o620, 0o602, 0o777,
    ] {
        case.mode("prod", mode);
        case.assert_open_to_others(
            &format!("case 28, names with the mode {mode:04o}"),
            names_of(&provider, "prod"),
            "prod",
            mode,
        );
        case.assert_open_to_others(
            &format!("case 28, fetch with the mode {mode:04o}"),
            fetch_of(&provider, "prod", &["A"]),
            "prod",
            mode,
        );
        assert_gives(
            &format!("case 28, fetch without names with the mode {mode:04o}"),
            fetch_of(&provider, "prod", &[]),
            &[],
        );
    }

    // The same provider answers again.
    case.mode("prod", 0o600);
    assert_names(
        "case 28, names at the end",
        names_of(&provider, "prod"),
        &["A"],
    );
}

#[test]
fn case_29_a_file_that_its_owner_may_not_read_cannot_be_read() {
    let case = case_folder();
    case.keyed("prod", "");
    case.secrets("prod", "A=made-up-1\n");

    for mode in [0o000, 0o200] {
        case.mode("prod", mode);

        // As the user id 0 a file of these modes can be read, and the case has nothing to
        // check. The test looks for that itself, with a file that it wrote, and says so in a
        // line that the test runner does not hold back (design review 1, finding 9 (a)).
        if std::fs::read(case.ef_path("prod")).is_ok() {
            case.mode("prod", 0o600);
            let _ = writeln!(
                std::io::stderr(),
                "config_secrets, case 29: SKIPPED WITHOUT A CHECK: this user can read a file of \
                 the mode {mode:04o}, as the user id 0 can, so the open of a secrets file cannot \
                 fail here. Run the tests as an ordinary user to check the case"
            );
            return;
        }

        case.assert_read(
            &format!("case 29, names with the mode {mode:04o}"),
            case.names("prod"),
            "prod",
            ErrorKind::PermissionDenied,
        );
        case.assert_read(
            &format!("case 29, fetch with the mode {mode:04o}"),
            case.fetch("prod", &["A"]),
            "prod",
            ErrorKind::PermissionDenied,
        );
    }

    case.mode("prod", 0o600);
}

#[test]
fn case_30_the_kind_is_looked_at_before_the_mode_and_the_mode_before_the_content() {
    // (a) The mode is looked at before the content.
    let case = case_folder();
    case.keyed("prod", "");
    case.secrets("prod", "this line is broken\n");
    case.mode("prod", 0o644);
    case.assert_open_to_others("case 30 (a)", case.names("prod"), "prod", 0o644);

    // (b) With the mode of the owner, the content is read.
    case.mode("prod", 0o600);
    case.assert_line(
        "case 30 (b)",
        case.names("prod"),
        "prod",
        1,
        SecretLineError::NoEquals,
    );

    // (c) The mode is looked at before the size and before the encoding.
    let mut bytes = vec![b'#'; 1_048_577];
    bytes[0] = 0xFF;
    case.secrets("prod", &bytes);
    case.mode("prod", 0o604);
    case.assert_open_to_others("case 30 (c)", case.names("prod"), "prod", 0o604);

    // (d) The kind is looked at before the mode.
    let case = case_folder();
    case.keyed("prod", "");
    create_folder(&case.ef_path("prod"));
    case.mode("prod", 0o755);
    case.assert_not_a_file("case 30 (d)", case.names("prod"), "prod");
}

#[test]
fn case_31_a_file_of_more_than_1048576_bytes_is_refused_whatever_its_bytes_are() {
    let case = case_folder();
    case.keyed("prod", "");

    let padded = |length: usize| {
        let mut bytes = b"A=made-up-1\n".to_vec();
        bytes.resize(length, b'#');
        bytes
    };

    // (a) One byte too many.
    case.secrets("prod", padded(1_048_577));
    case.assert_too_large("case 31 (a), names", case.names("prod"), "prod");
    case.assert_too_large("case 31 (a), fetch", case.fetch("prod", &["A"]), "prod");

    // (b) Exactly the bound is read like any other file.
    case.secrets("prod", padded(1_048_576));
    assert_names("case 31 (b)", case.names("prod"), &["A"]);

    // (c) The size comes before the encoding.
    let mut bytes = vec![0xFF_u8; 1_048_577];
    bytes[0] = b'#';
    case.secrets("prod", &bytes);
    case.assert_too_large("case 31 (c)", case.names("prod"), "prod");
}

#[test]
fn case_32_bytes_that_are_not_utf8_are_refused_with_the_line_of_the_first_of_them() {
    let case = case_folder();
    case.keyed("prod", "");

    // (a)
    case.secrets("prod", b"A=made-up-\xFF\n");
    case.assert_not_utf8("case 32 (a), names", case.names("prod"), "prod", 1);
    case.assert_not_utf8("case 32 (a), fetch", case.fetch("prod", &["A"]), "prod", 1);

    let rows: [(&str, &[u8], usize); 5] = [
        ("(b)", b"# c\nA=made-up-1\nB=made\xFFup\n", 3),
        ("(c)", b"A=made-up-1\n\n\n\xFF", 4),
        ("(d)", b"A=made-up-1\r\n# \xC3\x28\r\n", 2),
        ("(e)", b"\xFF\xFE\x41\x00\x3D\x00", 1),
        // The encoding of the whole file comes before the fault of line 1.
        ("(f)", b"bad line\nA=\xFF\n", 2),
    ];
    for (part, bytes, line) in rows {
        case.secrets("prod", bytes);
        case.assert_not_utf8(&format!("case 32 {part}"), case.names("prod"), "prod", line);
    }
}
