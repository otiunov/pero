//! Unit tests of the socket file: case 50 of 020-skeleton as 150 changes it, and the cases
//! 67, 68 and 78 of 150-api-server.
//!
//! Every path is in a temporary folder of its test. The tests of what `bind` refuses come
//! first: a path that is refused is left exactly as it was. The one thing that `bind` ever
//! removes is a socket file that no process listens on.

use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::Path;

use log::Level;
use pero_contracts::ManualClock;
use tokio::net::{UnixListener, UnixStream};

use super::{Recording, captured, chain, shared, t0};
use crate::server::{BindError, Limits, Listener, SocketAccess, serve};

fn is_socket(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_socket())
}

fn names_nothing(path: &Path) -> bool {
    matches!(
        std::fs::symlink_metadata(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    )
}

fn mode_of(path: &Path) -> u32 {
    std::fs::symlink_metadata(path)
        .unwrap()
        .permissions()
        .mode()
        & 0o7777
}

fn inode_of(path: &Path) -> u64 {
    std::fs::symlink_metadata(path).unwrap().ino()
}

fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A socket file that no process listens on: a listener is bound at the path and dropped.
fn leave_socket_file(path: &Path) {
    drop(std::os::unix::net::UnixListener::bind(path).unwrap());
    assert!(is_socket(path));
}

/// Whether the test runs as the user id 0, for which no mode keeps anything out.
fn skipped_for_root(test: &str) -> bool {
    if pero_platform::current_uid() == 0 {
        // The one place where a test prints: the case asks for a message when it is skipped.
        eprintln!("{test}: skipped for the user id 0, which no mode keeps out");
        return true;
    }
    false
}

/// 020, case 50, with what 150 changes (F1 steps 2 and 3, F2): a regular file is
/// `NotASocket` and a living listener is `InUse`; both were `Bind`.
#[tokio::test(flavor = "local")]
async fn bind_creates_a_socket_with_the_mode_of_its_access_and_refuses_a_path_in_use() {
    let temp = tempfile::tempdir().unwrap();

    for (name, access, mode) in [
        ("owner.sock", SocketAccess::Owner, 0o600),
        ("all.sock", SocketAccess::Everyone, 0o666),
    ] {
        let free = temp.path().join(name);
        let listener = Listener::bind(&free, access).await.unwrap();
        assert_eq!(listener.socket(), free);
        assert_eq!(listener.access(), access);
        assert!(is_socket(&free));
        assert_eq!(mode_of(&free), mode);
    }

    let file = temp.path().join("file");
    std::fs::write(&file, b"keep").unwrap();
    let error = Listener::bind(&file, SocketAccess::Owner)
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "cannot listen on the socket {}: the path exists and is not a socket",
            file.display()
        )
    );
    match error {
        BindError::NotASocket { socket } => assert_eq!(socket, file),
        other => panic!("expected NotASocket, found {other:?}"),
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");

    let live = temp.path().join("live.sock");
    let alive = UnixListener::bind(&live).unwrap();
    let inode = inode_of(&live);
    let error = Listener::bind(&live, SocketAccess::Owner)
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "cannot listen on the socket {}: another process is listening on it",
            live.display()
        )
    );
    match error {
        BindError::InUse { socket } => assert_eq!(socket, live),
        other => panic!("expected InUse, found {other:?}"),
    }
    // The file is the one of the living listener, which still accepts; the look of `bind`
    // was one connection without a byte (M4).
    assert_eq!(inode_of(&live), inode);
    let (looked, _) = alive.accept().await.unwrap();
    looked.readable().await.unwrap();
    assert_eq!(looked.try_read(&mut [0_u8; 8]).unwrap(), 0);
    let (connected, accepted) = tokio::join!(UnixStream::connect(&live), alive.accept());
    connected.unwrap();
    accepted.unwrap();
}

/// F1, step 2: whatever is no socket is refused and left exactly as it was.
#[tokio::test(flavor = "local")]
async fn a_path_that_names_no_socket_is_refused_and_left_alone() {
    let temp = tempfile::tempdir().unwrap();
    let refused = |error: BindError, path: &Path| match error {
        BindError::NotASocket { socket } => assert_eq!(socket, path),
        other => panic!("expected NotASocket, found {other:?}"),
    };

    // A folder, empty and not empty.
    let folder = temp.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let error = Listener::bind(&folder, SocketAccess::Owner)
        .await
        .unwrap_err();
    refused(error, &folder);
    assert!(folder.is_dir());
    std::fs::write(folder.join("inside"), b"keep").unwrap();
    let error = Listener::bind(&folder, SocketAccess::Owner)
        .await
        .unwrap_err();
    refused(error, &folder);
    assert_eq!(std::fs::read(folder.join("inside")).unwrap(), b"keep");

    // A link to a regular file, to nothing, to a socket file that nobody listens on and to
    // the socket of a living listener: the link is not followed.
    let file = temp.path().join("file");
    std::fs::write(&file, b"keep").unwrap();
    let nothing = temp.path().join("nothing");
    let dead = temp.path().join("dead.sock");
    leave_socket_file(&dead);
    let live = temp.path().join("live.sock");
    let alive = std::os::unix::net::UnixListener::bind(&live).unwrap();
    alive.set_nonblocking(true).unwrap();
    for (name, target) in [
        ("to-file", &file),
        ("to-nothing", &nothing),
        ("to-dead", &dead),
        ("to-live", &live),
    ] {
        let link = temp.path().join(name);
        std::os::unix::fs::symlink(target, &link).unwrap();
        let error = Listener::bind(&link, SocketAccess::Everyone)
            .await
            .unwrap_err();
        refused(error, &link);
        assert_eq!(&std::fs::read_link(&link).unwrap(), target);
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
    assert!(names_nothing(&nothing));
    assert!(is_socket(&dead));
    assert!(is_socket(&live));
    // Nobody connected to the living listener.
    assert_eq!(
        alive.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

/// F1, step 1: a path that ends with a slash is refused before the system is asked.
#[tokio::test(flavor = "local")]
async fn a_path_that_ends_with_a_slash_is_refused_as_a_folder() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    for name in ["folder/", "nothing/"] {
        let path = format!("{}/{name}", temp.path().display());
        let error = Listener::bind(&path, SocketAccess::Owner)
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "cannot listen on the socket {path}: a path that ends with a slash names a folder"
            )
        );
        assert!(matches!(error, BindError::Folder { .. }));
    }
    assert!(folder.is_dir());
    assert!(names_nothing(&temp.path().join("nothing")));
}

/// Case 67 (F1, F4), the parts that need no mode: a folder that does not exist and a path
/// that is too long for a socket.
#[tokio::test(flavor = "local")]
async fn a_path_that_cannot_be_bound_is_a_bind_error_and_creates_nothing() {
    let temp = tempfile::tempdir().unwrap();

    let missing = temp.path().join("no/s");
    let long = temp.path().join("l".repeat(200));
    for path in [&missing, &long] {
        let error = Listener::bind(path, SocketAccess::Owner).await.unwrap_err();
        assert!(
            chain(&error).starts_with(&format!("cannot listen on the socket {}: ", path.display())),
            "{}",
            chain(&error)
        );
        match error {
            BindError::Bind { socket, .. } => assert_eq!(&socket, path),
            other => panic!("expected Bind, found {other:?}"),
        }
        assert!(names_nothing(path));
    }
    assert!(names_nothing(&temp.path().join("no")));
}

/// Case 67 (F1 step 3, F4): a socket that the test may not connect to is `Probe`, and the
/// file is left.
#[tokio::test(flavor = "local")]
async fn a_socket_that_cannot_be_looked_at_is_a_probe_error_and_is_left() {
    if skipped_for_root("a_socket_that_cannot_be_looked_at_is_a_probe_error_and_is_left") {
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let closed = temp.path().join("closed.sock");
    let alive = std::os::unix::net::UnixListener::bind(&closed).unwrap();
    alive.set_nonblocking(true).unwrap();
    set_mode(&closed, 0o000);
    let inode = inode_of(&closed);

    let error = Listener::bind(&closed, SocketAccess::Owner)
        .await
        .unwrap_err();
    assert!(
        chain(&error).starts_with(&format!(
            "cannot listen on the socket {}: cannot find out whether a process is listening on it: ",
            closed.display()
        )),
        "{}",
        chain(&error)
    );
    match error {
        BindError::Probe { socket, source } => {
            assert_eq!(socket, closed);
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
        }
        other => panic!("expected Probe, found {other:?}"),
    }
    assert!(is_socket(&closed));
    assert_eq!(inode_of(&closed), inode);
    assert_eq!(mode_of(&closed), 0o000);
    assert_eq!(
        alive.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

/// Design review 1, finding 5: a first look that fails for another reason than a path that
/// names nothing is `Probe` too, and nothing is touched.
#[tokio::test(flavor = "local")]
async fn a_path_below_a_regular_file_is_a_probe_error() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("file");
    std::fs::write(&file, b"keep").unwrap();
    let below = file.join("s.sock");
    let error = Listener::bind(&below, SocketAccess::Owner)
        .await
        .unwrap_err();
    assert!(
        matches!(error, BindError::Probe { .. }),
        "expected Probe, found {error:?}"
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
}

/// F1, step 3: a socket file that no process listens on is what a daemon left that has
/// ended. It is removed, and the socket is bound anew.
#[tokio::test(flavor = "local")]
async fn a_socket_file_that_nobody_listens_on_is_taken_over() {
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("s.sock");
    leave_socket_file(&path);
    // Other files of the folder are not touched.
    let neighbour = temp.path().join("s.sock.keep");
    std::fs::write(&neighbour, b"keep").unwrap();
    let other = temp.path().join("other.sock");
    leave_socket_file(&other);
    let other_inode = inode_of(&other);

    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();
    assert!(is_socket(&path));
    assert_eq!(mode_of(&path), 0o600);
    assert_eq!(
        captured::at(Level::Info),
        [format!(
            "removed the socket file {}, which no process was listening on",
            path.display()
        )]
    );
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"keep");
    assert_eq!(inode_of(&other), other_inode);

    // The new socket listens: a second bind finds a process on it and leaves it.
    let inode = inode_of(&path);
    let error = Listener::bind(&path, SocketAccess::Owner)
        .await
        .unwrap_err();
    assert!(matches!(error, BindError::InUse { .. }), "{error:?}");
    assert_eq!(inode_of(&path), inode);
    assert_eq!(captured::at(Level::Info).len(), 1);
    drop(listener);
}

/// Case 67 (F1 step 3, F4): a socket file that nobody listens on and that cannot be removed
/// is `Stale`, and the file is still there.
#[tokio::test(flavor = "local")]
async fn a_socket_file_that_cannot_be_removed_is_a_stale_error_and_is_left() {
    if skipped_for_root("a_socket_file_that_cannot_be_removed_is_a_stale_error_and_is_left") {
        return;
    }
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("d");
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("s.sock");
    leave_socket_file(&path);
    let inode = inode_of(&path);

    set_mode(&folder, 0o555);
    let result = Listener::bind(&path, SocketAccess::Owner).await;
    let still_there = is_socket(&path) && inode_of(&path) == inode;
    // The folder is given back its mode before anything is asserted, so that the temporary
    // folder can be removed whatever the test finds.
    set_mode(&folder, 0o755);

    let error = result.unwrap_err();
    assert!(
        chain(&error).starts_with(&format!(
            "cannot listen on the socket {}: cannot remove the socket file that no process is listening on: ",
            path.display()
        )),
        "{}",
        chain(&error)
    );
    match error {
        BindError::Stale { socket, source } => {
            assert_eq!(socket, path);
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
        }
        other => panic!("expected Stale, found {other:?}"),
    }
    assert!(still_there);
    assert!(captured::at(Level::Info).is_empty());
}

/// Case 68 (F6, F7).
#[tokio::test(flavor = "local")]
async fn a_listener_that_is_dropped_without_serve_leaves_its_socket_file() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("s.sock");
    let listener = Listener::bind(path.clone(), SocketAccess::Everyone)
        .await
        .unwrap();
    assert_eq!(listener.socket(), path);
    assert_eq!(listener.access(), SocketAccess::Everyone);
    drop(listener);
    assert!(is_socket(&path));
    assert_eq!(mode_of(&path), 0o666);
}

/// Serves the socket with a `shutdown` that is complete, so `serve` only stops.
async fn serve_and_stop(listener: Listener) {
    let clock = ManualClock::new(t0());
    serve(
        listener,
        Recording::new(418, b"xyz"),
        shared(&clock),
        Limits::default(),
        std::future::ready(()),
    )
    .await;
    assert_eq!(clock.pending_sleeps(), 0);
}

/// Case 78 (Z5): the stop removes only the file that `bind` created, at its own path.
#[tokio::test(flavor = "local")]
async fn a_stop_leaves_a_path_that_no_longer_names_its_socket_file() {
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let left = |path: &Path| {
        format!(
            "left the path {} alone: it no longer names the socket file of this daemon",
            path.display()
        )
    };

    // Another file at the path, and the socket file under another name.
    let path = temp.path().join("a.sock");
    let moved = temp.path().join("a.moved");
    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();
    std::fs::rename(&path, &moved).unwrap();
    std::fs::write(&path, b"keep").unwrap();
    serve_and_stop(listener).await;
    assert_eq!(std::fs::read(&path).unwrap(), b"keep");
    assert!(is_socket(&moved));

    // Another socket file at the path: it is not the one of this server either.
    let path = temp.path().join("b.sock");
    let moved = temp.path().join("b.moved");
    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();
    std::fs::rename(&path, &moved).unwrap();
    let other = std::os::unix::net::UnixListener::bind(&path).unwrap();
    let inode = inode_of(&path);
    serve_and_stop(listener).await;
    assert!(is_socket(&path));
    assert_eq!(inode_of(&path), inode);
    drop(other);

    // A folder at the path.
    let path = temp.path().join("c.sock");
    let moved = temp.path().join("c.moved");
    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();
    std::fs::rename(&path, &moved).unwrap();
    std::fs::create_dir(&path).unwrap();
    std::fs::write(path.join("inside"), b"keep").unwrap();
    serve_and_stop(listener).await;
    assert_eq!(std::fs::read(path.join("inside")).unwrap(), b"keep");

    assert_eq!(
        captured::at(Level::Warn),
        [
            left(&temp.path().join("a.sock")),
            left(&temp.path().join("b.sock")),
            left(&temp.path().join("c.sock"))
        ]
    );

    // A path that names nothing by now is fine, and nothing is logged for it.
    let path = temp.path().join("d.sock");
    let moved = temp.path().join("d.moved");
    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();
    std::fs::rename(&path, &moved).unwrap();
    serve_and_stop(listener).await;
    assert!(names_nothing(&path));
    assert!(is_socket(&moved));
    assert_eq!(captured::at(Level::Warn).len(), 3);
}

/// Case 78 (Z5): a socket file that cannot be removed is left, and `serve` returns.
#[tokio::test(flavor = "local")]
async fn a_stop_returns_when_its_socket_file_cannot_be_removed() {
    if skipped_for_root("a_stop_returns_when_its_socket_file_cannot_be_removed") {
        return;
    }
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("d");
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("s.sock");
    let listener = Listener::bind(&path, SocketAccess::Owner).await.unwrap();

    set_mode(&folder, 0o555);
    serve_and_stop(listener).await;
    let still_there = is_socket(&path);
    // The folder is given back its mode before anything is asserted, so that the temporary
    // folder can be removed whatever the test finds.
    set_mode(&folder, 0o755);
    assert!(still_there);
    let warnings = captured::at(Level::Warn);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with(&format!(
            "cannot remove the socket file {}: ",
            path.display()
        )),
        "{warnings:?}"
    );
}
