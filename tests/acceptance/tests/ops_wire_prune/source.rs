//! Test case 67: the source of the crate `pero` has one caller of the cleanup, behind its
//! gate (WG5, WR5, WW3, WW6, WT1).
//!
//! The test reads the working tree with `std::fs` and runs nothing. It is a search for
//! texts: it is there for the slip, in every check, and not for somebody who means to pass
//! it. Every text that it looks for is built from pieces, so that a search of this target
//! for those texts finds nothing.

use std::fs;
use std::path::{Path, PathBuf};

/// The folder of the crate, from the root of the workspace.
const CRATE: &str = "crates/pero";
/// The one file that may hold the call of the cleanup.
const GATED_FILE: &str = "crates/pero/src/prune.rs";
/// The text of a call of the cleanup.
const CALL: &str = concat!("pero", "_ops::prune(");
/// The text of an import from the crate that owns the cleanup.
const IMPORT: &str = concat!("use pero", "_ops");
/// The text by which a test of a crate finds the built binary.
const BUILT_BINARY: &str = concat!("CARGO_BIN", "_EXE");
/// The line of the gate.
const GATE: &str = "#[cfg(not(test))]";
/// How the line directly below the gate begins.
const GATED_FUNCTION: &str = "pub(crate) async fn run(";

/// The rules of WG5 that these files break. Each file is its path from the root of the
/// workspace, with `/` between the parts, and its text. Every finding begins with the path of
/// a file and `: `, and then names the rule.
fn broken_rules(files: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();

    for (path, text) in files {
        if path != GATED_FILE && text.contains(CALL) {
            found.push(format!(
                "{path}: the file holds the call of the cleanup, which stands exactly once in \
                 the crate, in {GATED_FILE}"
            ));
        }
        if text.contains(IMPORT) {
            found.push(format!(
                "{path}: the file holds the text `{IMPORT}`: the crate writes every name of that \
                 crate with its path"
            ));
        }
        if text.contains(BUILT_BINARY) {
            found.push(format!(
                "{path}: the file holds the text `{BUILT_BINARY}`: no test of the crate starts \
                 the built binary"
            ));
        }
    }

    let Some((path, text)) = files.iter().find(|(path, _)| path == GATED_FILE) else {
        found.push(format!(
            "{GATED_FILE}: the file does not exist, so nothing holds the call of the cleanup \
             behind its gate"
        ));
        return found;
    };
    let calls = text.matches(CALL).count();
    if calls != 1 {
        found.push(format!(
            "{path}: the file holds the call of the cleanup {calls} times, not exactly once"
        ));
    }
    let lines: Vec<&str> = text.lines().collect();
    let gates: Vec<usize> = lines
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| pair[0] == GATE && pair[1].starts_with(GATED_FUNCTION))
        .map(|(number, _)| number)
        .collect();
    let [gate] = gates.as_slice() else {
        found.push(format!(
            "{path}: the file holds {} times, not exactly once, the line `{GATE}` and, directly \
             below it, a line that begins with `{GATED_FUNCTION}`",
            gates.len()
        ));
        return found;
    };
    // The function ends with the first line after the two that is exactly `}`.
    let first = gate + 2;
    let end = lines
        .iter()
        .enumerate()
        .skip(first)
        .find(|(_, line)| **line == "}")
        .map(|(number, _)| number);
    for (number, line) in lines.iter().enumerate() {
        let inside = number >= first && end.is_some_and(|end| number < end);
        if line.contains(CALL) && !inside {
            found.push(format!(
                "{path}: line {}: the call of the cleanup does not stand between the line \
                 `{GATE}` with the line of `run` below it and the first line after them that is \
                 exactly `}}`",
                number + 1
            ));
        }
    }
    found
}

/// The root of the workspace: two levels above the manifest of the acceptance crate.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `.rs` file below the folder of the crate, by its path from the root of the
/// workspace, with its text. No link is followed.
fn files_of_the_crate() -> Vec<(String, String)> {
    let workspace = workspace();
    let mut files = Vec::new();
    let mut folders = vec![CRATE.to_owned()];
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(workspace.join(&folder)) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list the folder {folder} of the workspace: {error}"),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => panic!("cannot list the folder {folder} of the workspace: {error}"),
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                panic!("a name in the folder {folder} of the workspace is not UTF-8: {name:?}");
            };
            let path = format!("{folder}/{name}");
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => panic!("cannot look at {path}: {error}"),
            };
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() && name.ends_with(".rs") {
                match fs::read_to_string(workspace.join(&path)) {
                    Ok(text) => files.push((path, text)),
                    Err(error) => panic!("cannot read {path}: {error}"),
                }
            }
        }
    }
    files.sort();
    files
}

/// The files with the text of one of them replaced.
fn with_text(files: &[(String, String)], path: &str, text: &str) -> Vec<(String, String)> {
    assert!(files.iter().any(|(known, _)| known == path), "{path}");
    files
        .iter()
        .map(|(known, old)| {
            let text = if known == path { text } else { old };
            (known.clone(), text.to_owned())
        })
        .collect()
}

/// The files and one more.
fn with_file(files: &[(String, String)], path: &str, text: &str) -> Vec<(String, String)> {
    assert!(files.iter().all(|(known, _)| known != path), "{path}");
    let mut files = files.to_vec();
    files.push((path.to_owned(), text.to_owned()));
    files
}

/// The text of the gated file among the files.
fn gated_text(files: &[(String, String)]) -> &str {
    match files.iter().find(|(path, _)| path == GATED_FILE) {
        Some((_, text)) => text,
        None => panic!("{GATED_FILE} is not among the files"),
    }
}

/// The text without the line of the gate that stands directly above the line of `run`.
fn without_the_gate(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let Some(gate) = lines
        .windows(2)
        .position(|pair| pair[0] == GATE && pair[1].starts_with(GATED_FUNCTION))
    else {
        panic!("the text has no gate to take out");
    };
    let mut kept = String::new();
    for (number, line) in lines.iter().enumerate() {
        if number != gate {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// The text with the call a second time, behind the end of the gated function `run`.
fn with_a_call_behind_the_end(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let Some(gate) = lines
        .windows(2)
        .position(|pair| pair[0] == GATE && pair[1].starts_with(GATED_FUNCTION))
    else {
        panic!("the text has no gated function");
    };
    let Some(end) = (gate + 2..lines.len()).find(|number| lines[*number] == "}") else {
        panic!("the gated function of the text has no end");
    };
    let mut added = String::new();
    for (number, line) in lines.iter().enumerate() {
        added.push_str(line);
        added.push('\n');
        if number == end {
            added.push_str(&second_caller("second"));
        }
    }
    added
}

/// A function that calls the cleanup: what a second caller would look like.
fn second_caller(name: &str) -> String {
    format!(
        "\nasync fn {name}(out: &mut dyn std::io::Write) {{\n    let _ = {CALL}&settings(), \
         &context(), out).await;\n}}\n"
    )
}

/// Whether a finding names the file.
fn names(found: &[String], path: &str) -> bool {
    let begins = format!("{path}: ");
    found.iter().any(|finding| finding.starts_with(&begins))
}

/// The five lists that the test builds from files that break no rule: each must break a
/// rule, and the answer must name the file.
fn assert_each_built_list_breaks_a_rule(files: &[(String, String)], what: &str) {
    let gated = gated_text(files);

    // The gate above `run` is taken out.
    let found = broken_rules(&with_text(files, GATED_FILE, &without_the_gate(gated)));
    assert!(names(&found, GATED_FILE), "{what}, no gate: {found:#?}");

    // One more file holds the call a second time.
    let second = "crates/pero/src/case_67_second.rs";
    let found = broken_rules(&with_file(files, second, &second_caller("second")));
    assert!(names(&found, second), "{what}, a second file: {found:#?}");

    // The gated file holds the call a second time, behind the end of `run`.
    let found = broken_rules(&with_text(
        files,
        GATED_FILE,
        &with_a_call_behind_the_end(gated),
    ));
    assert!(
        names(&found, GATED_FILE),
        "{what}, a second call: {found:#?}"
    );

    // One more file imports from the crate that owns the cleanup.
    let imports = "crates/pero/src/case_67_imports.rs";
    let found = broken_rules(&with_file(
        files,
        imports,
        &format!("{IMPORT}::PruneArgs;\n"),
    ));
    assert!(names(&found, imports), "{what}, an import: {found:#?}");

    // One more file names the built binary.
    let starts = "crates/pero/tests/case_67_starts.rs";
    let found = broken_rules(&with_file(
        files,
        starts,
        &format!("const EXE: &str = env!(\"{BUILT_BINARY}_pero\");\n"),
    ));
    assert!(
        names(&found, starts),
        "{what}, the built binary: {found:#?}"
    );
}

/// A model of the crate that breaks no rule: the gated file with its two functions `run`,
/// and a file beside it.
fn model() -> Vec<(String, String)> {
    let gated = format!(
        "//! A model of the module.\n\n/// The real one.\n{GATE}\n{GATED_FUNCTION}\n    out: \
         &mut dyn std::io::Write,\n) -> Result<(), Error> {{\n    {CALL}&settings(), \
         &context(), out).await?;\n    Ok(())\n}}\n\n/// The one of a test build.\n\
         #[cfg(test)]\n{GATED_FUNCTION}_out: &mut dyn std::io::Write) -> Result<(), Error> {{\n    \
         Err(Error::TestBuild)\n}}\n"
    );
    vec![
        (
            "crates/pero/src/main.rs".to_owned(),
            "mod prune;\n\nfn main() {}\n".to_owned(),
        ),
        (GATED_FILE.to_owned(), gated),
    ]
}

#[test]
fn case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate() {
    // First the function itself, on texts that the test builds: a model that breaks no rule,
    // and what each rule finds in it.
    let model = model();
    assert_eq!(broken_rules(&model), Vec::<String>::new());
    assert_each_built_list_breaks_a_rule(&model, "the model");
    // The gated file is missing.
    let found = broken_rules(&model[..1]);
    assert!(names(&found, GATED_FILE), "{found:#?}");
    // The gate stands above another line than the one of `run`.
    let moved = gated_text(&model).replace(
        &format!("{GATE}\n{GATED_FUNCTION}"),
        &format!("{GATE}\n#[allow(unused)]\n{GATED_FUNCTION}"),
    );
    let found = broken_rules(&with_text(&model, GATED_FILE, &moved));
    assert!(names(&found, GATED_FILE), "{found:#?}");
    // The one call stands in the function of the test build, behind the end of the gated one.
    let in_the_other = gated_text(&model)
        .replace(
            &format!("    {CALL}&settings(), &context(), out).await?;\n"),
            "",
        )
        .replace(
            "    Err(Error::TestBuild)\n",
            &format!("    {CALL}&settings(), &context(), _out).await\n"),
        );
    assert_eq!(in_the_other.matches(CALL).count(), 1);
    let found = broken_rules(&with_text(&model, GATED_FILE, &in_the_other));
    assert!(names(&found, GATED_FILE), "{found:#?}");

    // Then every `.rs` file below `crates/pero`, as read.
    let files = files_of_the_crate();
    assert!(
        files.iter().any(|(path, _)| path == GATED_FILE),
        "{GATED_FILE} does not exist: the cleanup has no gated caller in the crate of the \
         binary, and this test fails until it has one"
    );
    assert_eq!(
        broken_rules(&files),
        Vec::<String>::new(),
        "the source of the crate `pero` breaks rules of WG5"
    );
    assert_each_built_list_breaks_a_rule(&files, "the files as read");
}
