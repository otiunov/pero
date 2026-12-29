//! The socket file: how it is created, what is done with a path that exists, and its removal
//! (150, statements F1 to F7 and Z5).
//!
//! This file holds the only two removals of the server. Both remove a path only when it names
//! a socket file: the one that a daemon left which no process listens on, and the one that
//! this server created itself.

use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use tokio::net::{UnixListener, UnixStream};

use super::SocketAccess;

/// A Unix socket the daemon listens on.
#[derive(Debug)]
pub struct Listener {
    inner: UnixListener,
    door: Door,
}

/// What the server knows of its socket file besides the socket itself.
#[derive(Debug, Clone)]
pub(crate) struct Door {
    /// The path given to `bind`.
    pub(crate) socket: PathBuf,
    /// The access given to `bind`.
    pub(crate) access: SocketAccess,
    /// The user id of the process that bound the socket.
    pub(crate) owner: u32,
    /// The device and inode numbers of the socket file that `bind` created. `None` when the
    /// system did not give them; the file is then never removed by the server.
    pub(crate) file: Option<FileId>,
}

/// The device and inode numbers of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FileId {
    device: u64,
    inode: u64,
}

impl FileId {
    fn of(found: &std::fs::Metadata) -> FileId {
        FileId {
            device: found.dev(),
            inode: found.ino(),
        }
    }
}

impl Listener {
    /// Creates the socket file at `socket` and listens on it (F1). Called on the runtime. It
    /// waits for nothing but the answers of the system.
    ///
    /// A path that names anything but a socket is refused and left as it was, and so is a
    /// socket that a process listens on. A socket file that no process listens on is what a
    /// daemon left that has ended: it is removed. No folder is created.
    pub async fn bind(
        socket: impl Into<PathBuf>,
        access: SocketAccess,
    ) -> Result<Listener, BindError> {
        let socket = socket.into();

        // Step 1: a path that ends with a slash names a folder. Nothing is asked of the system.
        if socket.as_os_str().as_bytes().ends_with(b"/") {
            return Err(BindError::Folder { socket });
        }

        // Step 2: what the path names, without following a link.
        match std::fs::symlink_metadata(&socket) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(source) => return Err(BindError::Probe { socket, source }),
            Ok(found) if !found.file_type().is_socket() => {
                return Err(BindError::NotASocket { socket });
            }
            // Step 3: the path names a socket. One connection, which does not wait for room in
            // the queue of the socket, shows whether a process listens on it.
            Ok(found) => match UnixStream::connect(&socket).await {
                Ok(stream) => {
                    // A process is listening. The connection is closed at once, without a byte.
                    drop(stream);
                    return Err(BindError::InUse { socket });
                }
                // No process is listening: a daemon that has ended left the file.
                Err(error) if error.kind() == ErrorKind::ConnectionRefused => {
                    remove_unused_socket(&socket, FileId::of(&found))?;
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(source) => return Err(BindError::Probe { socket, source }),
            },
        }

        // Step 4: the socket.
        let inner = match UnixListener::bind(&socket) {
            Ok(inner) => inner,
            Err(error) if error.kind() == ErrorKind::AddrInUse => {
                // Another process created the path in the meantime.
                return Err(BindError::InUse { socket });
            }
            Err(source) => return Err(BindError::Bind { socket, source }),
        };

        // Step 5: the mode, whatever the mode mask of the process left.
        let mode = std::fs::Permissions::from_mode(access.mode());
        if let Err(source) = std::fs::set_permissions(&socket, mode) {
            // The file of step 4, which this call created a moment ago.
            let _ = std::fs::remove_file(&socket);
            return Err(BindError::Permissions { socket, source });
        }

        // Step 6: what the stop and the check of every peer need.
        let file = std::fs::symlink_metadata(&socket)
            .ok()
            .filter(|found| found.file_type().is_socket())
            .map(|found| FileId::of(&found));
        let door = Door {
            socket,
            access,
            owner: pero_platform::current_uid(),
            file,
        };
        Ok(Listener { inner, door })
    }

    /// The path given to `bind`.
    pub fn socket(&self) -> &Path {
        &self.door.socket
    }

    /// The access given to `bind`.
    pub fn access(&self) -> SocketAccess {
        self.door.access
    }

    /// The socket and what the server knows of its file.
    pub(crate) fn into_parts(self) -> (UnixListener, Door) {
        (self.inner, self.door)
    }
}

/// Step 3 of `bind`, for a path that named a socket which refused a connection: no process
/// listens on it.
///
/// The path is looked at once more just before the removal, and the file is removed only
/// when it is still the socket file that was probed. A path that names nothing by now is
/// fine. A path that names something else by now is left alone: step 4 then finds it.
fn remove_unused_socket(socket: &Path, probed: FileId) -> Result<(), BindError> {
    let stale = |source| BindError::Stale {
        socket: socket.to_path_buf(),
        source,
    };
    match std::fs::symlink_metadata(socket) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(stale(source)),
        Ok(found) if !found.file_type().is_socket() || FileId::of(&found) != probed => {
            return Ok(());
        }
        Ok(_) => {}
    }
    match std::fs::remove_file(socket) {
        Ok(()) => {
            log::info!(
                "removed the socket file {}, which no process was listening on",
                socket.display()
            );
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(source) => Err(stale(source)),
    }
}

impl Door {
    /// Removes the socket file when the path still names the file that `bind` created (Z5).
    /// A path that names nothing is fine; a path that names another file is left alone.
    pub(crate) fn remove_socket_file(&self) {
        let socket = &self.socket;
        let found = match std::fs::symlink_metadata(socket) {
            Ok(found) => found,
            Err(error) if error.kind() == ErrorKind::NotFound => return,
            Err(error) => {
                log::warn!(
                    "cannot remove the socket file {}: {error}",
                    socket.display()
                );
                return;
            }
        };
        let ours = found.file_type().is_socket() && self.file == Some(FileId::of(&found));
        if !ours {
            log::warn!(
                "left the path {} alone: it no longer names the socket file of this daemon",
                socket.display()
            );
            return;
        }
        if let Err(error) = std::fs::remove_file(socket)
            && error.kind() != ErrorKind::NotFound
        {
            log::warn!(
                "cannot remove the socket file {}: {error}",
                socket.display()
            );
        }
    }
}

/// Why the daemon does not listen on a socket.
#[derive(Debug, thiserror::Error)]
pub enum BindError {
    /// The path ends with a slash. Nothing was asked of the system.
    #[error("cannot listen on the socket {}: a path that ends with a slash names a folder", socket.display())]
    Folder {
        /// The path of the socket.
        socket: PathBuf,
    },
    /// The path names a regular file, a folder, a link or anything else that is no socket.
    /// It is left as it was.
    #[error("cannot listen on the socket {}: the path exists and is not a socket", socket.display())]
    NotASocket {
        /// The path of the socket.
        socket: PathBuf,
    },
    /// A process listens on the socket, or created the path a moment ago. The path is left
    /// as it was.
    #[error("cannot listen on the socket {}: another process is listening on it", socket.display())]
    InUse {
        /// The path of the socket.
        socket: PathBuf,
    },
    /// The system did not say what the path names, or whether a process listens on the
    /// socket that it names. The path is left as it was.
    #[error("cannot listen on the socket {}: cannot find out whether a process is listening on it", socket.display())]
    Probe {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// No process listens on the socket file, and it could not be removed.
    #[error("cannot listen on the socket {}: cannot remove the socket file that no process is listening on", socket.display())]
    Stale {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The socket could not be bound: a folder that does not exist, a path that is too long
    /// for a socket, a folder that may not be written.
    #[error("cannot listen on the socket {}", socket.display())]
    Bind {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The mode of the socket file could not be set. The socket file was removed again.
    #[error("cannot set the permissions of the socket {}", socket.display())]
    Permissions {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
}
