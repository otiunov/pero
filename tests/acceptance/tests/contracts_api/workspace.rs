//! Cases 90 and 91: the two files that the task changes outside the crate (specification,
//! section 3, X2 and X4). These are the only tests of the task that read a file.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

/// The root of the repository: two folders above the manifest of the acceptance crate.
fn repository_root() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    match manifest_dir.parent().and_then(Path::parent) {
        Some(root) => root.to_path_buf(),
        None => panic!("{} has no folder two levels up", manifest_dir.display()),
    }
}

fn read_text(path: &Path) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

#[test]
fn case_90_serde_json_is_built_with_float_roundtrip_in_the_whole_workspace() {
    let path = repository_root().join("Cargo.toml");
    let manifest = match read_text(&path).parse::<Table>() {
        Ok(table) => table,
        Err(error) => panic!("{} is not valid TOML: {error}", path.display()),
    };

    let entry = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(|dependencies| dependencies.get("serde_json"));
    let Some(serde_json) = entry.and_then(Value::as_table) else {
        panic!("workspace.dependencies.serde_json is not a table: {entry:?}");
    };

    assert_eq!(
        serde_json.get("default-features"),
        Some(&Value::Boolean(false))
    );

    let Some(features) = serde_json.get("features").and_then(Value::as_array) else {
        panic!("serde_json has no features list: {serde_json:?}");
    };
    for feature in ["std", "float_roundtrip"] {
        assert!(
            features.iter().any(|item| item.as_str() == Some(feature)),
            "the features of serde_json do not hold {feature}: {features:?}"
        );
    }
}

#[test]
fn case_91_claude_md_records_the_feature() {
    let text = read_text(&repository_root().join("CLAUDE.md"));
    assert!(
        text.contains("float_roundtrip"),
        "CLAUDE.md does not hold the text float_roundtrip"
    );
}
