//! Puts the pages of the dashboard into the binary (specification, E1 to E7).
//!
//! It lists the folder `pages` by the rules of `src/embed.rs`, which the unit tests of the
//! crate call too, and writes the table of the pages into the output folder that Cargo gives
//! it. It has no dependency, starts no process, opens no connection and writes nowhere else.
//! When the dashboard was never built, the table is the one tracked page that says so, so
//! the Rust build needs neither Bun nor the network.
//!
//! A build script speaks to Cargo on its standard output: the three watched paths, and for
//! pages that cannot be embedded the one `cargo::error=` line, which fails the build.

use std::path::PathBuf;

#[path = "src/embed.rs"]
mod embed;

fn main() {
    // Cargo runs the script again when one of these changes, and for nothing else (E1).
    // `pages` always exists, with the tracked page; Cargo looks through it at every build,
    // which is how it finds a `dist` that has appeared.
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/embed.rs");
    println!("cargo::rerun-if-changed=pages");

    if let Err(line) = generate() {
        println!("{line}");
    }
}

/// Writes the table of the pages. An error is the line that Cargo is to report.
fn generate() -> Result<(), String> {
    let folder = |name: &str| {
        std::env::var_os(name).map(PathBuf::from).ok_or_else(|| {
            format!(
                "{}Cargo gave the build script no {name}",
                embed::ERROR_LINE_START
            )
        })
    };
    let pages = folder("CARGO_MANIFEST_DIR")?.join("pages");
    let table = folder("OUT_DIR")?.join("pages.rs");

    let plan = embed::plan(&pages).map_err(|error| embed::error_line(&error))?;
    std::fs::write(&table, embed::table(&plan)).map_err(|error| {
        format!(
            "{}cannot write the table of the pages into the output folder of Cargo: {error}",
            embed::ERROR_LINE_START
        )
        .replace(['\n', '\r'], " ")
    })
}
