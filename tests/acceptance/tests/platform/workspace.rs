//! Cases 74 to 77: the root files of the workspace, the manifest of the crate and the rules of
//! its source (specification, sections 3 and 4, W1 to W3, L1, L3, L4 and L6). The tests only
//! read files.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::support::workspace_root;

/// The row of section 3.2, with its indentation.
const PLATFORM_ROW: &str = "  | `pero-platform` | Platform module, which is not a part of the build plan: the differences between Linux and macOS, and the clocks |";

/// The row that stands directly before it.
const CONTRACTS_ROW: &str = "  | `pero-contracts` | Contracts |";

fn crate_root() -> PathBuf {
    workspace_root().join("crates").join("pero-platform")
}

fn read_text(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

fn read_toml(path: &Path) -> Table {
    match read_text(path).parse::<Table>() {
        Ok(table) => table,
        Err(error) => panic!("{} is not valid TOML: {error}", path.display()),
    }
}

/// The table at `path` inside `table`; panics when a part is missing.
fn table_at<'a>(table: &'a Table, path: &[&str]) -> &'a Table {
    let mut current = table;
    for key in path {
        current = match current.get(*key).and_then(Value::as_table) {
            Some(next) => next,
            None => panic!("the table {} is missing", path.join(".")),
        };
    }
    current
}

/// The keys of a table, sorted.
fn keys(table: &Table) -> Vec<&str> {
    let mut keys: Vec<&str> = table.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// The `features` of one dependency entry, sorted.
fn features(entry: &Table) -> Vec<&str> {
    let mut features: Vec<&str> = entry
        .get("features")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|feature| feature.as_str().unwrap())
        .collect();
    features.sort_unstable();
    features
}

/// Every `.rs` file under `folder`, at any depth.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list {}: {error}", folder.display()),
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn case_74_the_root_manifest_lists_the_crate_and_libc() {
    let manifest = read_toml(&workspace_root().join("Cargo.toml"));
    let shared = table_at(&manifest, &["workspace", "dependencies"]);

    let platform = table_at(shared, &["pero-platform"]);
    assert_eq!(
        platform.get("path").and_then(Value::as_str),
        Some("crates/pero-platform")
    );

    let libc = table_at(shared, &["libc"]);
    assert_eq!(
        libc.get("default-features").and_then(Value::as_bool),
        Some(false)
    );
    let version = libc.get("version").and_then(Value::as_str);
    assert!(
        version.is_some_and(|version| version.starts_with("0.2")),
        "the version of libc is {version:?}"
    );
}

#[test]
fn case_75_the_crate_table_of_claude_md_has_the_row_of_the_crate() {
    let text = read_text(&workspace_root().join("CLAUDE.md"));
    let lines: Vec<&str> = text.lines().collect();

    let rows: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_start().starts_with("| `pero-platform` |"))
        .map(|(index, _)| index)
        .collect();

    assert_eq!(
        rows.len(),
        1,
        "CLAUDE.md has {} rows for the crate",
        rows.len()
    );
    let row = rows[0];
    assert_eq!(lines[row], PLATFORM_ROW);
    assert!(row > 0);
    assert_eq!(lines[row - 1], CONTRACTS_ROW);
}

#[test]
fn case_76_the_manifest_of_the_crate_is_the_one_of_section_4() {
    let manifest = read_toml(&crate_root().join("Cargo.toml"));

    assert_eq!(
        table_at(&manifest, &["lints"])
            .get("workspace")
            .and_then(Value::as_bool),
        Some(true)
    );

    let dependencies = table_at(&manifest, &["dependencies"]);
    assert_eq!(
        keys(dependencies),
        ["libc", "pero-contracts", "thiserror", "tokio"]
    );
    for name in keys(dependencies) {
        let entry = table_at(dependencies, &[name]);
        assert_eq!(
            entry.get("workspace").and_then(Value::as_bool),
            Some(true),
            "{name}"
        );
    }
    assert_eq!(features(table_at(dependencies, &["tokio"])), ["time"]);

    let dev_dependencies = table_at(&manifest, &["dev-dependencies"]);
    assert_eq!(keys(dev_dependencies), ["tempfile", "tokio"]);
    for name in keys(dev_dependencies) {
        let entry = table_at(dev_dependencies, &[name]);
        assert_eq!(
            entry.get("workspace").and_then(Value::as_bool),
            Some(true),
            "{name}"
        );
    }
    assert_eq!(
        features(table_at(dev_dependencies, &["tokio"])),
        ["macros", "rt", "test-util"]
    );
}

#[test]
fn case_77_the_source_of_the_crate_follows_the_rules_of_section_4() {
    let src = crate_root().join("src");
    let sys = src.join("sys");
    let clock = src.join("clock.rs");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    assert!(!files.is_empty());

    for file in &files {
        let text = read_text(file);
        let shown = file.display();

        // L1: every `unsafe` block and every choice by system is in `src/sys/`.
        if !file.starts_with(&sys) {
            assert!(!text.contains("unsafe_code"), "{shown} holds `unsafe_code`");
            assert!(!text.contains("target_os"), "{shown} holds `target_os`");
        }
        // L4: the system time is read and the timer is used only in `src/clock.rs`.
        if *file != clock {
            assert!(
                !text.contains("disallowed_methods"),
                "{shown} holds `disallowed_methods`"
            );
        }
        // L6: the crate flushes nothing to disk.
        assert!(!text.contains("sync_all"), "{shown} holds `sync_all`");
        assert!(!text.contains("sync_data"), "{shown} holds `sync_data`");
    }

    // L3
    let lib = read_text(&src.join("lib.rs"));
    assert!(
        lib.lines()
            .any(|line| line.trim() == "#![deny(clippy::undocumented_unsafe_blocks)]"),
        "src/lib.rs does not deny `clippy::undocumented_unsafe_blocks`"
    );

    for name in ["mod.rs", "linux.rs", "macos.rs", "procfs.rs"] {
        assert!(sys.join(name).is_file(), "src/sys/{name} is missing");
    }
}
