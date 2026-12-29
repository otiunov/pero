//! The daemon: its start in a fixed order, its two signals and its stop.
//!
//! Minimal in task 020-skeleton. The order of the start stays when the parts are joined, and
//! a task that adds work to the start puts it before the first accepted connection: the
//! daemon answers no request before its start is done. Task 300 owns this module; task 212
//! adds the recovery and task 232 the service setup.

use std::cell::Cell;
use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use pero_api::server::{BindError, Commands, Limits, Listener, SocketAccess, serve};
use pero_contracts::SharedClock;
use pero_platform::{HostNameError, TEST_CLOCK_ENV};
use pero_wrapper::Launcher;
use tokio::signal::unix::{SignalKind, signal};

use crate::backend::{Backend, Entropy};
use crate::engine::Engine;
use crate::settings::{self, DaemonSettings, SettingsError};

/// What the start of the daemon needs once the settings are read and the handlers of the
/// signals are installed.
pub(crate) struct Start {
    pub(crate) settings: DaemonSettings,
    pub(crate) clock: SharedClock,
    pub(crate) launcher: Launcher,
    /// The host name.
    pub(crate) machine: String,
    pub(crate) entropy: Entropy,
}

/// The command `pero daemon`. `env` gives the value of an environment variable.
pub(crate) async fn run(
    clock: SharedClock,
    env: &dyn Fn(&str) -> Option<OsString>,
) -> Result<(), DaemonError> {
    // The first record of the log.
    let test_clock = env(TEST_CLOCK_ENV);
    if let Some(path) = &test_clock {
        log::warn!(
            "the time comes from the test clock file {}, not from the system clock",
            path.display()
        );
    }

    let settings = settings::daemon(env)?;

    // Step 1: the path of the executable and the host name.
    let executable = std::env::current_exe().map_err(DaemonError::Executable)?;
    let machine = pero_platform::host_name().map_err(DaemonError::HostName)?;

    // Step 2: the handlers of the two signals. They are installed by these calls, so from
    // here on a signal is kept until the `shutdown` future below is polled.
    let handler = |kind: SignalKind, name: &'static str| {
        signal(kind).map_err(|source| DaemonError::Signal { name, source })
    };
    let mut terminate = handler(SignalKind::terminate(), "SIGTERM")?;
    let mut interrupt = handler(SignalKind::interrupt(), "SIGINT")?;
    let stopped_by = Cell::new(None);
    let shutdown = async {
        let name = tokio::select! {
            _ = terminate.recv() => "SIGTERM",
            _ = interrupt.recv() => "SIGINT",
        };
        stopped_by.set(Some(name));
    };

    // Steps 3 to 5.
    let parts = Start {
        settings,
        clock,
        launcher: Launcher::new(executable, test_clock),
        machine,
        entropy: Box::new(getrandom::u32),
    };
    start(parts, shutdown).await?;

    // The commands in flight have ended and the socket file is removed by now. Nothing is
    // signalled and no run is waited for: a wrapper and a step that run go on.
    if let Some(name) = stopped_by.get() {
        log::info!("stopping on the signal {name}");
    }
    Ok(())
}

/// The start of the daemon from the socket on: it binds the socket, creates the data root
/// and serves until `shutdown` completes and the commands in flight have ended. When it
/// returns, the socket file is removed if it was bound.
pub(crate) async fn start(
    parts: Start,
    shutdown: impl Future<Output = ()>,
) -> Result<(), DaemonError> {
    let Start {
        settings,
        clock,
        launcher,
        machine,
        entropy,
    } = parts;

    // Step 3: the socket, for the user of the daemon alone: the backend of the skeleton checks
    // no level. When this fails, nothing was created.
    let listener = Listener::bind(&settings.socket, SocketAccess::Owner).await?;

    // Step 4: the data root, with every missing parent folder.
    if let Err(source) = std::fs::create_dir_all(&settings.data_root) {
        let _ = std::fs::remove_file(listener.socket());
        return Err(DaemonError::DataRoot {
            path: PathBuf::from(settings.data_root),
            source,
        });
    }

    // Step 5: the first connection is accepted only here.
    let engine = Engine {
        clock: Arc::clone(&clock),
        launcher,
        apps_root: settings.apps_root,
        path: settings.path,
        machine,
    };
    let backend = Backend::new(
        settings.spaces_root,
        settings.data_root,
        Arc::clone(&clock),
        entropy,
        engine,
    );
    log::info!("listening on the socket {}", listener.socket().display());
    // Returns when the stop is asked for and the commands in flight have ended.
    serve(
        listener,
        Rc::new(Commands::new(backend)),
        clock,
        Limits::default(),
        shutdown,
    )
    .await;
    Ok(())
}

/// Why the daemon did not start.
#[derive(Debug, thiserror::Error)]
pub(crate) enum DaemonError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error("cannot find the path of the pero executable")]
    Executable(#[source] std::io::Error),
    #[error("cannot read the host name")]
    HostName(#[source] HostNameError),
    #[error("cannot install the handler of the signal {name}")]
    Signal {
        name: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Bind(#[from] BindError),
    #[error("cannot create the data root {}", path.display())]
    DataRoot {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
