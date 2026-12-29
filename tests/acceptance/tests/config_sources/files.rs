//! Workflow files: the cases 22 to 28.

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use pero_config::scan_space;
use pero_platform::Platform;

use crate::support::{
    Case, Fault, assert_bytes, assert_faults, assert_file_read_error, assert_files, assert_roots,
    assert_sources, did_not_run, dir, file, file_at, file_with, link, mode_until_dropped,
    on_a_thread, permissions_stop_this_user, pipe, scanned,
};

#[test]
fn case_22_which_entries_of_a_pero_folder_are_workflow_files() {
    let case = Case::with_space();
    for name in [
        "a.yaml",
        "b.yml",
        "C.YAML",
        "d.Yml",
        "e.yaml.bak",
        "f.txt",
        "yaml",
        ".hidden.yaml",
        "g.yaml~",
        "#h.yaml#",
        ".i.yaml.swp",
        "j.json",
        "k.yaml.tmp",
        ".yaml",
        // A space at the end of the name.
        "l.yaml ",
        "n",
        "o.yaml.",
        "p yaml",
        "q.yamll",
        "r.ya ml",
        "s .yaml",
        // The one character U+00FC.
        "\u{fc}.yml",
    ] {
        file(&case.s(&format!("pero/{name}")));
    }
    file(&case.s("pero/sub/m.yaml"));
    dir(&case.s("pero/folder"));

    let scan = case.scan("case 22");
    assert_files(
        "case 22",
        &scan,
        &[
            case.s("pero/C.YAML"),
            case.s("pero/a.yaml"),
            case.s("pero/b.yml"),
            case.s("pero/d.Yml"),
            case.s("pero/s .yaml"),
            case.s("pero/\u{fc}.yml"),
        ],
    );
    assert_faults("case 22", &scan, &[]);
}

#[test]
fn case_23_a_folder_and_a_named_pipe_with_the_name_of_a_workflow_file_are_faults() {
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    // `dir.yaml` is a folder.
    file(&case.s("pero/dir.yaml/inner.yaml"));
    pipe(&case.s("pero/p.yml"));

    // Nothing opens the pipe: a scan that did would wait for a writer that never comes.
    let space = case.space();
    let result = on_a_thread(
        "case 23: the scan of a pero folder that holds a named pipe to return",
        move || scan_space(&space),
    );

    let scan = scanned("case 23", result);
    assert_files("case 23", &scan, &[case.s("pero/a.yaml")]);
    assert_faults(
        "case 23",
        &scan,
        &[
            Fault::NotAFile(case.s("pero/dir.yaml")),
            Fault::NotAFile(case.s("pero/p.yml")),
        ],
    );
    assert!(
        scan.hides(&case.s("pero/p.yml")),
        "case 23: the path of a fault is hidden"
    );
    assert!(
        scan.hides(&case.s("pero/dir.yaml/inner.yaml")),
        "case 23: a path below a fault is hidden"
    );
}

#[test]
fn case_24_a_workflow_file_that_is_a_link() {
    let case = Case::with_space();
    file_with(&case.at("outside/real.yaml"), b"from outside");
    link(&case.s("pero/l.yaml"), &case.at("outside/real.yaml"));
    // `<t>/nothing` does not exist.
    link(&case.s("pero/d.yaml"), &case.at("nothing"));
    link(&case.s("pero/loop.yaml"), &case.s("pero/loop.yaml"));
    link(&case.s("pero/dir.yaml"), &case.at("outside"));
    // No candidate: the name has no ending of a workflow file.
    link(&case.s("pero/plain"), &case.at("outside/real.yaml"));

    let scan = case.scan("case 24");
    assert_files("case 24", &scan, &[case.s("pero/l.yaml")]);
    assert_faults(
        "case 24",
        &scan,
        &[
            Fault::ReadOf(case.s("pero/d.yaml"), ErrorKind::NotFound),
            Fault::NotAFile(case.s("pero/dir.yaml")),
            // A link in a circle: the kind of the cause is not compared.
            Fault::Read(case.s("pero/loop.yaml")),
        ],
    );

    // The stamp describes the file that the link leads to, and the read gives its bytes.
    let found = file_at("case 24", &scan, &case.s("pero/l.yaml"));
    assert_eq!(found.stamp().size(), 12, "case 24: the size of the stamp");
    assert_bytes("case 24", found.read(100), b"from outside");
}

#[test]
fn case_25_a_name_with_a_control_character_is_a_fault() {
    // (a) In a pero folder. The second fault is on the word of design review 1, finding
    // 9 (c): a link that leads nowhere, whose name is judged before the question, so it is
    // not a `Read`.
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    file(&case.s("pero/a\nb.yaml"));
    // No candidate, so it is passed over whatever its name holds.
    file(&case.s("pero/tab\there.txt"));
    link(&case.s("pero/c\nd.yaml"), &case.at("nothing"));

    let scan = case.scan("case 25 (a)");
    assert_files("case 25 (a)", &scan, &[case.s("pero/a.yaml")]);
    assert_faults(
        "case 25 (a)",
        &scan,
        &[
            Fault::ControlCharacter(case.s("pero/a\nb.yaml")),
            Fault::ControlCharacter(case.s("pero/c\nd.yaml")),
        ],
    );
    let fault = &scan.faults()[0];
    assert_eq!(
        fault.to_string(),
        format!(
            "the entry {} has a name that holds a control character",
            case.s("pero/a\u{fffd}b.yaml")
        ),
        "case 25 (a): the text of the fault"
    );
    assert!(
        fault.path().contains('\n'),
        "case 25 (a): path() holds the line feed"
    );

    // (b) In the space folder: a subfolder that would be a source is a fault, and one that
    // would not be is passed over.
    let case = Case::with_space();
    file(&case.s("bad\u{7}name/pero/x.yaml"));
    file(&case.s("quiet\u{7}name/readme.md"));
    file(&case.s("good/pero/x.yaml"));

    let scan = case.scan("case 25 (b)");
    assert_sources("case 25 (b)", &scan, &[case.s("good")]);
    assert_files("case 25 (b)", &scan, &[case.s("good/pero/x.yaml")]);
    assert_faults(
        "case 25 (b)",
        &scan,
        &[Fault::ControlCharacter(case.s("bad\u{7}name"))],
    );
    assert!(
        scan.hides(&case.s("bad\u{7}name/pero/x.yaml")),
        "case 25 (b): a file below the fault is hidden"
    );
}

/// What case 26 does when the file system refuses to create an entry whose name is not
/// UTF-8: on Linux, where such a name can always exist, the test fails; on any other system
/// the case says that it did not run (design review 1, finding 10 (a)).
fn name_was_refused(part: &str, path: &Path, error: &std::io::Error) {
    if Platform::current() == Platform::Linux {
        panic!(
            "case 26 ({part}): the file system refuses to create {}, whose name is not valid \
             UTF-8: {error}. On Linux such a name can exist, and the case must run: point \
             TMPDIR to a folder on a volume that takes every name",
            path.display()
        );
    }
    did_not_run(
        "26",
        &format!(
            "the file system refuses a name that is not UTF-8 (part {part}, on {:?}): {error}",
            Platform::current()
        ),
    );
}

#[test]
fn case_26_a_name_that_is_not_utf8_is_a_fault() {
    // (a) A workflow file whose name is the bytes `bad<0xFF>.yaml`.
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    let bad = Path::new(&case.s("pero")).join(OsStr::from_bytes(b"bad\xFF.yaml"));
    if let Err(error) = fs::write(&bad, b"x") {
        name_was_refused("a", &bad, &error);
        return;
    }

    let scan = case.scan("case 26 (a)");
    assert_files("case 26 (a)", &scan, &[case.s("pero/a.yaml")]);
    assert_faults(
        "case 26 (a)",
        &scan,
        &[Fault::NotUtf8(case.s("pero/bad\u{fffd}.yaml"))],
    );

    // (b) On the word of design review 1, finding 9 (b): a subfolder that would be a source
    // and whose name is the bytes `x<0xFF>` is a fault, and one that would be no source,
    // `q<0xFF>`, is passed over.
    let case = Case::with_space();
    let would_be_source = Path::new(&case.space()).join(OsStr::from_bytes(b"x\xFF"));
    let quiet = Path::new(&case.space()).join(OsStr::from_bytes(b"q\xFF"));
    for folder in [would_be_source.join("pero"), quiet.clone()] {
        if let Err(error) = fs::create_dir_all(&folder) {
            name_was_refused("b", &folder, &error);
            return;
        }
    }
    for path in [would_be_source.join("pero/a.yaml"), quiet.join("readme.md")] {
        if let Err(error) = fs::write(&path, b"x") {
            panic!("case 26 (b): cannot write {}: {error}", path.display());
        }
    }
    file(&case.s("good/pero/a.yaml"));

    let scan = case.scan("case 26 (b)");
    assert_sources("case 26 (b)", &scan, &[case.s("good")]);
    assert_files("case 26 (b)", &scan, &[case.s("good/pero/a.yaml")]);
    assert_faults("case 26 (b)", &scan, &[Fault::NotUtf8(case.s("x\u{fffd}"))]);
    assert!(
        scan.hides(&case.s("x\u{fffd}/pero/a.yaml")),
        "case 26 (b): a file below the fault is hidden"
    );
}

#[test]
fn case_27_the_names_are_those_of_the_listing() {
    let case = Case::with_space();
    // The name is written with the one character U+00E9.
    file(&case.s("pero/caf\u{e9}.yaml"));
    file(&case.s("pero/\u{65e5}\u{672c}.yml"));

    // The test lists the folder itself: the names come in whatever form the volume gives
    // them.
    let folder = case.s("pero");
    let listing = match fs::read_dir(&folder) {
        Ok(listing) => listing,
        Err(error) => panic!("case 27: cannot list {folder:?}: {error}"),
    };
    let mut expected = Vec::new();
    for entry in listing {
        let name = match entry {
            Ok(entry) => entry.file_name(),
            Err(error) => panic!("case 27: cannot list {folder:?}: {error}"),
        };
        match name.to_str() {
            Some(name) => expected.push(format!("{folder}/{name}")),
            None => panic!("case 27: the listing gave the name {name:?}"),
        }
    }
    expected.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    assert_eq!(expected.len(), 2, "case 27: the listing is {expected:?}");

    let scan = case.scan("case 27");
    assert_files("case 27", &scan, &expected);
}

#[test]
fn case_28_the_scan_opens_no_file_and_the_read_reports_a_file_that_cannot_be_opened() {
    let case = Case::with_space();
    let path = case.s("pero/a.yaml");
    file(&path);
    // The mode of a file does not keep the temporary folder from being removed; the guard
    // gives it back all the same.
    let guard = mode_until_dropped(&path, 0o000, 0o644);

    // The scan asks about the file and does not open it.
    let scan = case.scan("case 28");
    assert_files("case 28", &scan, std::slice::from_ref(&path));
    assert_roots("case 28", &scan, &[case.space()]);
    assert_faults("case 28", &scan, &[]);

    // The second part: the read opens the file, which this user may not do.
    if !permissions_stop_this_user(
        "28",
        "its second part, the read of a file of the mode 0o000: ",
    ) {
        return;
    }
    let result = file_at("case 28", &scan, &path).read(100);
    drop(guard);
    assert_file_read_error("case 28", result, &path, ErrorKind::PermissionDenied);
}
