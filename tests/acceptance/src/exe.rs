//! Finding the `pero` executable by building it (H3, decision D12 of 020-skeleton).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use serde_json::Value;

/// The path of the `pero` executable of this workspace, built on the first call.
pub fn pero_exe() -> &'static Path {
    static EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
    EXECUTABLE.get_or_init(build_pero)
}

/// Runs the nested build and takes the path of the executable from its messages.
fn build_pero() -> PathBuf {
    // The root of the workspace is two levels above the manifest of the acceptance crate.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));

    // The build is no child of a test: `output` collects it, and it is never signalled (H15).
    let output = Command::new(&cargo)
        .args([
            "build",
            "--workspace",
            "--bin",
            "pero",
            "--message-format=json",
        ])
        .current_dir(&workspace)
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) => panic!(
            "cannot run {} to build the pero executable: {error}",
            Path::new(&cargo).display()
        ),
    };
    if !output.status.success() {
        panic!(
            "the build of the pero executable failed with {}:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    match stdout.lines().find_map(executable_of_message) {
        Some(executable) => executable,
        None => panic!(
            "the build named no executable of the binary pero; its standard error:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ),
    }
}

/// The executable that one line of the build output names, when the line is the
/// `compiler-artifact` message of the binary `pero`.
fn executable_of_message(line: &str) -> Option<PathBuf> {
    let message: Value = serde_json::from_str(line).ok()?;
    if message.get("reason")?.as_str()? != "compiler-artifact" {
        return None;
    }
    let target = message.get("target")?;
    if target.get("name")?.as_str()? != "pero" {
        return None;
    }
    let is_bin = target
        .get("kind")?
        .as_array()?
        .iter()
        .any(|kind| kind.as_str() == Some("bin"));
    if !is_bin {
        return None;
    }
    Some(PathBuf::from(message.get("executable")?.as_str()?))
}
