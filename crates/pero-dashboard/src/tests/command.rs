//! Unit tests of the command: the cases 60 to 62, and the address of the listener.

use std::cell::RefCell;
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr};
use std::rc::Rc;

use clap::Parser;
use clap::error::ErrorKind;
use log::Level;
use pero_api::client::Client;
use pero_contracts::ManualClock;

use crate::keys::Keys;
use crate::pages::pages_built;
use crate::serving::{UiArgs, UiError, UiLimits, listen, ui};

use super::{assert_port_gone, bounded, captured, chain, entropy, shared_clock, t0};

/// The calls of `write` of a writer of a test, each with the bytes it was handed.
type Calls = Rc<RefCell<Vec<Vec<u8>>>>;

/// A writer that keeps the bytes of every call of `write`, and fails where the test says.
struct Writer {
    calls: Calls,
    fail_write: bool,
    fail_flush: bool,
}

impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.calls.borrow_mut().push(bytes.to_vec());
        if self.fail_write {
            return Err(std::io::Error::other("the pipe is closed"));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.fail_flush {
            return Err(std::io::Error::other("the pipe is closed"));
        }
        Ok(())
    }
}

/// The port of a line of the form of C3 with this link key.
fn port_of(line: &[u8], link: &str) -> u16 {
    let line = std::str::from_utf8(line).unwrap();
    let port = line
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix(&format!("/{link}\n")))
        .unwrap_or_else(|| panic!("not the line of the link: {line:?}"));
    assert!(!port.starts_with('0'), "{line:?}");
    let port: u16 = port.parse().unwrap();
    assert_ne!(port, 0);
    port
}

/// A client of a socket in a temporary folder at which nothing listens.
fn no_daemon() -> (tempfile::TempDir, Client) {
    let temp = tempfile::tempdir().unwrap();
    let client = Client::new(temp.path().join("pero.sock"));
    (temp, client)
}

/// Case 60 (C3, C4): a line that cannot be written or flushed ends `ui` with the error of
/// the output, after one call with the whole line, and the listener is closed. The port is
/// read from the line that the writer kept, so no port is looked for beforehand.
#[tokio::test(flavor = "local")]
async fn case_60_a_link_that_cannot_be_written_ends_ui_and_closes_the_listener() {
    let (_temp, client) = no_daemon();
    for (seed, fail_write, fail_flush) in [(60, true, false), (160, false, true)] {
        let keys = Keys::from_entropy(entropy(seed));
        let calls = Calls::default();
        let mut writer = Writer {
            calls: Rc::clone(&calls),
            fail_write,
            fail_flush,
        };
        // Bounded: a `ui` that swallowed the error would serve for ever.
        let result = bounded(
            "`ui` to return the error of its output",
            ui(
                UiArgs { port: 0 },
                &client,
                shared_clock(&ManualClock::new(t0())),
                entropy(seed),
                UiLimits::default(),
                std::future::pending(),
                &mut writer,
            ),
        )
        .await;

        let error = result.unwrap_err();
        assert!(matches!(error, UiError::Output(_)), "{error:?}");
        assert_eq!(
            chain(&error),
            "cannot write the link of the dashboard: the pipe is closed"
        );
        // One call, with the whole line.
        let calls = calls.take();
        assert_eq!(calls.len(), 1, "{calls:?}");
        let port = port_of(&calls[0], keys.link());
        assert_port_gone(port, keys.session()).await;
    }
}

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    ui: UiArgs,
}

/// Case 61 (C8): `--port` is a number from 0 to 65535 with the default 0, and there is no
/// other argument.
#[test]
fn case_61_the_arguments_are_the_one_option_port() {
    let parse = |arguments: &[&str]| {
        Cli::try_parse_from(std::iter::once("pero-ui").chain(arguments.iter().copied()))
    };
    for (arguments, port) in [
        (&[][..], 0),
        (&["--port", "8123"][..], 8123),
        (&["--port=0"][..], 0),
        (&["--port", "65535"][..], 65_535),
    ] {
        assert_eq!(parse(arguments).unwrap().ui.port, port, "{arguments:?}");
    }
    for arguments in [
        &["--port", "65536"][..],
        &["--port", "-1"][..],
        &["--port", "x"][..],
        &["8123"][..],
        &["--address", "0.0.0.0"][..],
        &["--port"][..],
    ] {
        let error = parse(arguments).unwrap_err();
        assert!(
            !matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ),
            "{arguments:?}"
        );
    }

    let help = parse(&["--help"]).unwrap_err();
    assert_eq!(help.kind(), ErrorKind::DisplayHelp);
    let help = help.to_string();
    assert!(help.contains("--port <PORT>"), "{help}");
    assert!(help.contains("[default: 0]"), "{help}");
    assert!(
        help.contains("0 lets the system choose a free one"),
        "{help}"
    );
}

/// Case 62 (Z1): with a `shutdown` that is complete at the call, `ui` binds, writes its
/// line, accepts nothing and returns.
#[tokio::test(flavor = "local")]
async fn case_62_a_stop_that_is_complete_at_the_call_ends_ui_after_its_line() {
    captured::start();
    let (_temp, client) = no_daemon();
    let keys = Keys::from_entropy(entropy(62));
    let clock = ManualClock::new(t0());
    let mut out = Vec::new();
    // Bounded: a `ui` that did not look at `shutdown` would serve for ever.
    let result = bounded(
        "`ui` to return after a stop that was complete at the call",
        ui(
            UiArgs { port: 0 },
            &client,
            shared_clock(&clock),
            entropy(62),
            UiLimits::default(),
            std::future::ready(()),
            &mut out,
        ),
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    let port = port_of(&out, keys.link());
    assert_port_gone(port, keys.session()).await;
    assert_eq!(clock.pending_sleeps(), 0);

    // C3, 5.3, K5: the record of the start, the record of unbuilt pages exactly when the
    // pages are not built, and no key in any record.
    let start = format!(
        "serving the dashboard on 127.0.0.1:{port} until this command is stopped; the link opens once, and it stays valid until it is opened or the command stops"
    );
    assert_eq!(captured::at(Level::Info), [start]);
    let unbuilt =
        "the dashboard pages are not built into this binary: pero ui serves a page that says so";
    let warned = captured::at(Level::Warn);
    if pages_built() {
        assert!(warned.is_empty(), "{warned:?}");
    } else {
        assert_eq!(warned, [unbuilt]);
    }
    for record in captured::all() {
        assert!(!record.contains(keys.link()), "{record}");
        assert!(!record.contains(keys.session()), "{record}");
    }
}

/// C1, D3 and case 90, for `ui` itself and on every system: the product sources hold one
/// bind, in `listen`, to the loopback address and the port it is given; `ui` gets its
/// listener from `listen` and from nowhere else; and no product file names another way to
/// an address. A `ui` that bound another address would have to write one of these texts.
/// The test binds nothing and reads only the sources of the crate, as they were compiled.
#[test]
fn the_product_sources_hold_one_bind_and_it_is_the_loopback_address() {
    let serving = include_str!("../serving.rs");
    let sources = [
        ("lib.rs", include_str!("../lib.rs")),
        ("answer.rs", include_str!("../answer.rs")),
        ("connection.rs", include_str!("../connection.rs")),
        ("embed.rs", include_str!("../embed.rs")),
        ("gate.rs", include_str!("../gate.rs")),
        ("keys.rs", include_str!("../keys.rs")),
        ("pages.rs", include_str!("../pages.rs")),
        ("serving.rs", serving),
    ];
    // Every module of the library is in the list, the tests apart.
    let modules: Vec<&str> = sources[0]
        .1
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';'))
        .filter(|module| *module != "tests")
        .collect();
    assert_eq!(modules.len(), sources.len() - 1, "{modules:?}");
    for module in modules {
        let file = format!("{module}.rs");
        assert!(sources.iter().any(|(name, _)| *name == file), "{file}");
    }

    let count = |text: &str| -> usize {
        sources
            .iter()
            .map(|(_, source)| source.matches(text).count())
            .sum()
    };
    // One bind in the product, and one listener type.
    assert_eq!(count("bind("), 1);
    assert_eq!(count("TcpListener::bind((Ipv4Addr::LOCALHOST, port))"), 1);
    for (name, source) in sources {
        for other in [
            "UNSPECIFIED",
            "Ipv6Addr",
            "IpAddr",
            "SocketAddr",
            "lookup_host",
            "ToSocketAddrs",
            "UdpSocket",
            "TcpSocket",
            "from_std",
            "0.0.0.0",
            "[::",
            "connect(",
        ] {
            assert!(!source.contains(other), "{name} holds the text {other}");
        }
    }

    // The bind is in `listen`, and `ui` takes its listener from `listen(args.port)`.
    let body = |start: &str| {
        let from = serving.find(start).unwrap_or_else(|| panic!("no {start}"));
        let rest = &serving[from..];
        &rest[..rest.find("\n}\n").unwrap()]
    };
    let listen_body = body("pub(crate) async fn listen(port: u16)");
    assert!(listen_body.contains("TcpListener::bind((Ipv4Addr::LOCALHOST, port))"));
    let ui_body = body("pub async fn ui(");
    assert!(ui_body.contains("let (listener, port) = listen(args.port).await?;"));
    assert_eq!(ui_body.matches("listen(").count(), 1);
    assert!(ui_body.contains("serve_from(listener, port, shared, shutdown).await;"));
    // No other function hands a listener to the loop.
    assert_eq!(serving.matches("serve_from(").count(), 1);
    assert_eq!(serving.matches("listen(").count(), 2);
    assert_eq!(
        serving.matches("TcpListener").count(),
        5,
        "the uses of the listener type"
    );
}

/// C1, C2 and case 90, as far as a test can hold them: the listener is bound to the
/// loopback address of IPv4 and to no other, on the port that the system chose, and a port
/// that is held gives the error of the bind with the port in it.
#[tokio::test(flavor = "local")]
async fn the_listener_is_bound_to_the_loopback_address_only() {
    let (listener, port) = listen(0).await.unwrap();
    let address = listener.local_addr().unwrap();
    assert_eq!(address.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_eq!(address.port(), port);
    assert_ne!(port, 0);

    // The port is held by `listener`: a second listener of `ui` cannot have it.
    let error = listen(port).await.unwrap_err();
    assert!(matches!(error, UiError::Bind { port: asked, .. } if asked == port));
    assert!(
        chain(&error).starts_with(&format!("cannot listen on 127.0.0.1:{port}: ")),
        "{}",
        chain(&error)
    );
}
