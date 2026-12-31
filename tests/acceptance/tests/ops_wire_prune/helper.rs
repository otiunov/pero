//! Test cases 35, 36, 65 and 66: what the helper is and what it shows (WH1 to WH4, WH8, WH9,
//! WG3, WT2, WX4).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use pero_acceptance::{Output, PruneSandbox, Pruned};

use crate::support::{
    AGE, NOWHERE, base, base_and_f, cleaned, dir, fails_with, log_of, message, now, panics, r,
    read, sandbox, step_vars, text,
};

/// One part of case 35: on a fresh start, `pero --config F prune`, and of its result, inside
/// `catch_unwind`, this look. Gives the output, or the message of the panic.
fn looked_at(look: impl FnOnce(&PruneSandbox, Pruned) -> Output) -> Result<Output, String> {
    let (s, f) = base_and_f();
    let result = s.call().front(&["--config", text(&f)]).run();
    catch_unwind(AssertUnwindSafe(|| look(&s, result))).map_err(message)
}

#[test]
fn case_35_a_look_fails_unless_the_folder_differs_exactly_as_it_says() {
    // (a): the call removed entries.
    let found = looked_at(|_, result| result.unchanged());
    assert!(found.is_err(), "(a): {found:?}");

    // (b): one entry that is gone is not named.
    let found = looked_at(|s, result| result.changed(&[&dir(s.data_root(), &r(0))], &[]));
    assert!(found.is_err(), "(b): {found:?}");

    // (c): an entry is named that is still there.
    let found = looked_at(|s, result| {
        let root = s.data_root();
        result.changed(
            &[&dir(root, &r(0)), &log_of(root, &r(20)), &dir(root, &r(80))],
            &[],
        )
    });
    assert!(found.is_err(), "(c): {found:?}");

    // (d): exactly what is gone.
    let found = looked_at(|s, result| {
        let root = s.data_root();
        result.changed(&[&dir(root, &r(0)), &log_of(root, &r(20))], &[])
    });
    match found {
        Ok(output) => assert_eq!(output.code, Some(0), "(d): {output:?}"),
        Err(panic) => panic!("(d): the look that names exactly what is gone failed: {panic}"),
    }

    // (e): a path at which nothing was before the call.
    let found = looked_at(|s, result| {
        let root = s.data_root();
        result.changed(
            &[
                &dir(root, &r(0)),
                &log_of(root, &r(20)),
                &s.below("nothing-here"),
            ],
            &[],
        )
    });
    assert!(found.is_err(), "(e): {found:?}");

    // (f): a path that is no path of the sandbox. Nothing is at it, and nothing looks there.
    let outside = format!("{NOWHERE}/x");
    let found = looked_at(|s, result| {
        let root = s.data_root();
        result.changed(
            &[&dir(root, &r(0)), &log_of(root, &r(20))],
            &[Path::new(&outside)],
        )
    });
    assert!(found.is_err(), "(f): {found:?}");
}

#[test]
fn case_36_the_sandbox_is_a_folder_of_its_own_and_counts_what_it_starts() {
    let s = PruneSandbox::new();
    let tmp = s.root().to_path_buf();
    let root = s.data_root();

    assert!(tmp.is_absolute());
    assert_eq!(tmp.canonicalize().unwrap(), tmp);
    assert_eq!(s.spaces_root(), tmp.join("spaces"));
    assert_eq!(s.apps_root(), tmp.join("apps"));
    for empty in [s.spaces_root(), s.apps_root()] {
        let seen = std::fs::symlink_metadata(empty).unwrap();
        assert!(seen.file_type().is_dir(), "{}", empty.display());
        assert_eq!(std::fs::read_dir(empty).unwrap().count(), 0);
    }
    assert_eq!(root, tmp.join("data"));
    assert!(std::fs::symlink_metadata(root).is_err());
    assert_eq!(s.home(), tmp.join("home"));
    let in_home: Vec<_> = std::fs::read_dir(s.home())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(in_home, ["keep"]);
    assert_eq!(read(&s.home().join("keep")), b"keep\n");
    assert_eq!(s.clock().now(), pero_acceptance::t0());
    assert_eq!(s.below("a/b"), tmp.join("a/b"));
    assert_eq!(s.started(), 0);

    let f = s.write_config("pero.toml", root, AGE);
    assert_eq!(f, tmp.join("pero.toml"));
    let tmp_text = text(&tmp);
    assert_eq!(
        String::from_utf8(read(&f)).unwrap(),
        format!(
            "spaces_root = \"{tmp_text}/spaces\"\napps_root = \"{tmp_text}/apps\"\ndata_root = \
             \"{tmp_text}/data\"\nkeep_logs = \"30d\"\nkeep_runs = \"90d\"\n"
        )
    );
    assert_eq!(s.started(), 0);

    // Nothing is at `ROOT`.
    s.clock().set(now());
    let output = s.call().front(&["--config", text(&f)]).run().unchanged();
    fails_with(
        &output,
        &format!("the data root {} does not exist", text(root)),
    );
    assert_eq!(s.started(), 1);
}

#[test]
fn case_65_a_result_that_nobody_looked_at_fails_its_test() {
    let (s, f) = base_and_f();
    let f = text(&f);

    let result = s.call().front(&["--config", f, "--help"]).run();
    let dropped = panics("the drop of a result that nobody looked at", || {
        drop(result)
    });
    assert!(
        dropped.starts_with("the result of a call of pero prune was dropped"),
        "{dropped}"
    );

    // The same call again, ended with a look: it returns its output. Case 1 compares it.
    let _output: Output = s.call().front(&["--config", f, "--help"]).run().unchanged();
    assert_eq!(s.started(), 2);
}

#[test]
fn case_66_a_cleanup_needs_no_home_folder_when_its_roots_are_named() {
    // (a): the environment that the built-in workflow gives its step.
    let s = sandbox();
    let root = s.data_root();
    base(root);
    cleaned(
        step_vars(s.call().behind(&["--step"]).without_home(), root).run(),
        root,
    );

    // (b): the environment of a service.
    let (s, f) = base_and_f();
    cleaned(
        s.call().front(&["--config", text(&f)]).without_home().run(),
        s.data_root(),
    );
}
