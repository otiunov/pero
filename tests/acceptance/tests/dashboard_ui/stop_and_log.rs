//! Cases 44 to 47: the stop, what `ui` does not do at its start, and the log (specification,
//! C3, C5, C6, D11, D15, E5, F3, G5, K5, L4, Z2, Z3, sections 5.3 and 5.6).

use log::Level;
use pero_acceptance::{Sandbox, wait_for};
use pero_dashboard::pages_built;

use crate::support::{Ui, alone, assert_port_gone, described, logged, with_daemon, with_upstream};

/// The `warn` record of a `ui` whose binary holds no built pages (5.3).
const NOT_BUILT_RECORD: &str =
    "the dashboard pages are not built into this binary: pero ui serves a page that says so";

#[test]
fn case_44_after_the_stop_the_port_is_gone() {
    let (_sb, ui) = alone(44);
    let a = ui.get(&ui.at(""));
    assert_eq!(a.status, 200, "{}", described(&a));
    let Ui {
        served,
        clock,
        port,
        k,
        s,
        ..
    } = ui;

    let o = served.output();
    let r = served.stop();

    assert_eq!(r, Ok(()));
    assert_port_gone(port, &s);
    assert_eq!(clock.pending_sleeps(), 0);
    // The one line of case 1, and nothing after it.
    assert_eq!(o, format!("http://127.0.0.1:{port}/{k}\n"));
}

#[test]
fn case_45_a_stop_waits_for_nothing() {
    let (_sb, script, _daemon, ui) = with_daemon(45);
    // A forward in flight.
    let mut x = ui.raw();
    x.send(&ui.wait_request());
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });
    // And a request that is not whole, which holds the one sleep.
    let mut h = ui.raw();
    h.send(format!("GET {} HTTP/1.1\r\nHost: 127", ui.at("")).as_bytes());
    wait_for("the sleep of the request of `h`", || {
        (ui.clock.pending_sleeps() == 1).then_some(())
    });

    ui.served.begin_stop();
    // The clock is not moved and the script is not opened: the stop waits for nothing.
    let ended = wait_for("`ui` to return after the stop", || ui.served.ended());
    let x_rest = x.rest();
    let h_rest = h.rest();

    assert_eq!(ended, Ok(()));
    assert_eq!(x_rest, b"");
    assert_eq!(h_rest, b"");
    assert_eq!(ui.clock.pending_sleeps(), 0);
    assert_port_gone(ui.port, &ui.s);

    // The daemon finishes its command by itself.
    script.open();
    wait_for("the call of the script to return", || {
        (script.finished() == 1).then_some(())
    });
}

#[test]
fn case_46_no_connection_to_the_socket_at_the_start_or_for_what_ui_answers_itself() {
    let (_sb, upstream, ui) = with_upstream(46);

    // At once: `ui` opens no connection at its start.
    upstream.assert_idle();
    let page = ui.get(&ui.at(""));
    let no_key = ui.get("/");
    let entry = ui.get(&ui.entry());
    let refused = ui.api("run_start", b"{}");

    // Every answer is here, so nothing of these requests can still reach the socket.
    assert_eq!(
        (page.status, no_key.status, entry.status, refused.status),
        (200, 403, 303, 403)
    );
    upstream.assert_idle();
}

#[test]
fn case_47_the_log_holds_the_records_of_the_table_and_nothing_of_a_request() {
    let (_sb, _script, _daemon, ui) = with_daemon(47);
    // A second `ui`, on a socket with nothing behind it.
    let sb2 = Sandbox::new();
    let ui2 = Ui::start(&sb2, 147);

    let first = ui.get(&ui.entry());
    let second = ui.get(&ui.entry());
    ui.get("/wrong-47");
    ui.get(&ui.at(""));
    ui.get(&ui.at("nope-47"));
    ui.req(
        "POST",
        &ui.api_target("daemon_status"),
        &[("X-Case", "header-47")],
        b"body-47",
    );
    ui.api("run_start", b"body-47");
    ui.bare("GET", &ui.at(""), &[("Host", "host-47.example")], b"");
    ui.req(
        "GET",
        &ui.at(""),
        &[("Origin", "http://origin-47.example")],
        b"",
    );
    ui2.get(&ui2.entry());
    ui2.api("daemon_status", b"body-47");
    // The link was opened and then asked for again.
    assert_eq!((first.status, second.status), (303, 403));

    let Ui {
        served, port, k, s, ..
    } = ui;
    let Ui {
        served: served2,
        k: k2,
        s: s2,
        ..
    } = ui2;
    assert_eq!(served.stop(), Ok(()));
    assert_eq!(served2.stop(), Ok(()));

    // Both have returned, so every record of theirs is written.
    let records = crate::logs();
    let never = [
        k.as_str(),
        s.as_str(),
        k2.as_str(),
        s2.as_str(),
        "wrong-47",
        "nope-47",
        "header-47",
        "body-47",
        "host-47",
        "origin-47",
    ];
    for (level, text) in &records {
        for needle in never {
            assert!(
                !text.contains(needle),
                "a record of the level {level} holds {needle:?}: {text:?}"
            );
        }
    }
    assert!(
        logged(
            Level::Info,
            &format!(
                "serving the dashboard on 127.0.0.1:{port} until this command is stopped; the link opens once, and it stays valid until it is opened or the command stops"
            )
        ),
        "no record of the start on the port {port}"
    );
    assert!(
        logged(
            Level::Warn,
            &format!(
                "the link of the dashboard on 127.0.0.1:{port} was asked for again after it was opened, and refused; if you opened it only once and your browser was refused, someone else has the dashboard: stop this command"
            )
        ),
        "no record of the link of the port {port} asked for again"
    );
    // Exactly when the pages are not built: with built pages no `ui` of the process logs it.
    assert_eq!(
        logged(Level::Warn, NOT_BUILT_RECORD),
        !pages_built(),
        "the record of the unbuilt pages, with `pages_built()` {}",
        pages_built()
    );
}
