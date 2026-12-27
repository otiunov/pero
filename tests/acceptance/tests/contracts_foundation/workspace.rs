//! Cases 75 to 78, 80 and 81: the root files of the workspace (specification, section 3
//! and W1, W3, W4). The tests only read files.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::support::workspace_root;

/// The shared dependencies of section 3.2.
const SHARED_DEPENDENCIES: [&str; 19] = [
    "bytes",
    "clap",
    "croner",
    "getrandom",
    "http-body-util",
    "hyper",
    "hyper-util",
    "jiff",
    "jsonschema",
    "log",
    "schemars",
    "serde",
    "serde-saphyr",
    "serde_json",
    "sha2",
    "tempfile",
    "thiserror",
    "tokio",
    "toml",
];

/// The crates of the workspace that section 3.2 lists by path.
const WORKSPACE_CRATES: [&str; 12] = [
    "pero-access",
    "pero-api",
    "pero-config",
    "pero-contracts",
    "pero-dashboard",
    "pero-engine",
    "pero-ops",
    "pero-preflight",
    "pero-scheduler",
    "pero-state",
    "pero-workflow",
    "pero-wrapper",
];

/// The calls that section 3.3 forbids.
const DISALLOWED_METHODS: [&str; 12] = [
    "std::time::SystemTime::now",
    "std::time::Instant::now",
    "std::thread::sleep",
    "tokio::time::Instant::now",
    "tokio::time::sleep",
    "tokio::time::sleep_until",
    "tokio::time::timeout",
    "tokio::time::timeout_at",
    "tokio::time::interval",
    "tokio::time::interval_at",
    "jiff::Timestamp::now",
    "jiff::ZonedDateTime::now",
];

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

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

/// The folders directly inside `crates/`, sorted.
fn crate_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = fs::read_dir(workspace_root().join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

/// Every `.rs` file under `folder`, at any depth.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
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

/// The features of every `tokio` entry in one table of dependencies.
fn tokio_features(dependencies: &Table) -> Vec<String> {
    let mut features = Vec::new();
    for (name, entry) in dependencies {
        let renamed = entry.get("package").and_then(Value::as_str) == Some("tokio");
        if name != "tokio" && !renamed {
            continue;
        }
        let listed = entry.get("features").and_then(Value::as_array);
        for feature in listed.into_iter().flatten() {
            features.push(feature.as_str().unwrap().to_string());
        }
    }
    features
}

/// The features of every `tokio` entry anywhere in one manifest.
fn tokio_features_of_manifest(manifest: &Table) -> Vec<String> {
    let mut tables: Vec<&Table> = Vec::new();
    for name in DEPENDENCY_TABLES {
        tables.extend(manifest.get(name).and_then(Value::as_table));
    }
    let workspace = manifest.get("workspace").and_then(Value::as_table);
    tables.extend(
        workspace
            .and_then(|table| table.get("dependencies"))
            .and_then(Value::as_table),
    );
    let targets = manifest.get("target").and_then(Value::as_table);
    for target in targets.into_iter().flat_map(Table::values) {
        for name in DEPENDENCY_TABLES {
            tables.extend(target.get(name).and_then(Value::as_table));
        }
    }
    tables.into_iter().flat_map(tokio_features).collect()
}

#[test]
fn case_75_the_root_manifest_lists_the_shared_dependencies() {
    let manifest = read_toml(&workspace_root().join("Cargo.toml"));
    let dependencies = table_at(&manifest, &["workspace", "dependencies"]);

    for name in SHARED_DEPENDENCIES {
        let entry = dependencies.get(name).and_then(Value::as_table);
        let entry = entry.unwrap_or_else(|| panic!("{name} is missing or is not a table"));
        assert_eq!(
            entry.get("default-features"),
            Some(&Value::Boolean(false)),
            "{name} must have default-features = false"
        );
    }

    for name in WORKSPACE_CRATES {
        let entry = dependencies.get(name).and_then(Value::as_table);
        let entry = entry.unwrap_or_else(|| panic!("{name} is missing or is not a table"));
        assert!(
            entry.get("path").is_some_and(Value::is_str),
            "{name} must have a path"
        );
    }
}

#[test]
fn case_76_the_root_manifest_holds_the_workspace_lints() {
    let manifest = read_toml(&workspace_root().join("Cargo.toml"));
    let level = |group: &str, lint: &str| {
        let lints = table_at(&manifest, &["workspace", "lints", group]);
        lints.get(lint).and_then(Value::as_str).map(str::to_string)
    };

    assert_eq!(level("rust", "unsafe_code").as_deref(), Some("deny"));
    assert_eq!(level("rust", "async_fn_in_trait").as_deref(), Some("allow"));

    let denied = [
        "unwrap_used",
        "expect_used",
        "panic",
        "todo",
        "unimplemented",
        "unreachable",
        "print_stdout",
        "print_stderr",
        "dbg_macro",
        "disallowed_methods",
    ];
    for lint in denied {
        assert_eq!(
            level("clippy", lint).as_deref(),
            Some("deny"),
            "clippy lint {lint}"
        );
    }
}

#[test]
fn case_77_clippy_toml_exempts_tests_and_forbids_time_outside_the_clock() {
    let config = read_toml(&workspace_root().join("clippy.toml"));

    let exemptions = [
        "allow-unwrap-in-tests",
        "allow-expect-in-tests",
        "allow-panic-in-tests",
        "allow-print-in-tests",
        "allow-dbg-in-tests",
    ];
    for key in exemptions {
        assert_eq!(config.get(key), Some(&Value::Boolean(true)), "{key}");
    }

    let entries = config.get("disallowed-methods").and_then(Value::as_array);
    let entries = entries.expect("disallowed-methods must be a list");
    let paths: Vec<&str> = entries
        .iter()
        .filter_map(|entry| match entry {
            Value::String(path) => Some(path.as_str()),
            other => other.get("path").and_then(Value::as_str),
        })
        .collect();
    for path in DISALLOWED_METHODS {
        assert!(paths.contains(&path), "{path} is not in disallowed-methods");
    }
}

#[test]
fn case_78_claude_md_has_the_technical_decisions_inside_the_code_rules() {
    let text = read_text(&workspace_root().join("CLAUDE.md"));
    let lines_equal_to = |heading: &str| -> Vec<usize> {
        text.lines()
            .enumerate()
            .filter(|(_, line)| line.trim_end() == heading)
            .map(|(number, _)| number)
            .collect()
    };

    let code_rules = lines_equal_to("## Code rules");
    let decisions = lines_equal_to("### Technical decisions");
    let process = lines_equal_to("## Process");

    assert_eq!(code_rules.len(), 1, "## Code rules must occur once");
    assert_eq!(
        decisions.len(),
        1,
        "### Technical decisions must occur once"
    );
    assert_eq!(process.len(), 1, "## Process must occur once");
    assert!(
        code_rules[0] < decisions[0],
        "the decisions come after ## Code rules"
    );
    assert!(
        decisions[0] < process[0],
        "the decisions come before ## Process"
    );
}

#[test]
fn case_80_no_manifest_turns_on_the_multi_thread_runtime() {
    let root = workspace_root();
    let mut manifests = vec![
        root.join("Cargo.toml"),
        root.join("tests/acceptance/Cargo.toml"),
    ];
    let crate_manifests: Vec<PathBuf> = crate_folders()
        .into_iter()
        .map(|folder| folder.join("Cargo.toml"))
        .filter(|manifest| manifest.is_file())
        .collect();
    assert!(
        crate_manifests.contains(
            &root
                .join("crates")
                .join("pero-contracts")
                .join("Cargo.toml")
        ),
        "the manifests under crates/ were not found"
    );
    manifests.extend(crate_manifests);

    for path in manifests {
        let features = tokio_features_of_manifest(&read_toml(&path));
        for forbidden in ["full", "rt-multi-thread"] {
            assert!(
                !features.iter().any(|feature| feature == forbidden),
                "{} turns on the tokio feature {forbidden}",
                path.display()
            );
        }
    }
}

#[test]
fn case_81_only_the_platform_crate_may_name_unsafe_code_and_target_os() {
    let mut files = Vec::new();
    for folder in crate_folders() {
        if folder
            .file_name()
            .is_some_and(|name| name == "pero-platform")
        {
            continue;
        }
        rust_files(&folder.join("src"), &mut files);
    }
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("pero-contracts/src/lib.rs")),
        "the sources under crates/ were not found"
    );

    for file in files {
        let text = read_text(&file);
        for forbidden in ["unsafe_code", "target_os"] {
            assert!(
                !text.contains(forbidden),
                "{} contains the text {forbidden}",
                file.display()
            );
        }
    }
}
