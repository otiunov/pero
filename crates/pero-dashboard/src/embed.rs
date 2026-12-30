//! The rules of the embedding (specification, E2 to E6 and section 5.4): which files of
//! `pages/dist` become the table of the pages, and what the build refuses.
//!
//! This file is compiled twice. `build.rs` includes it by its path and calls [`plan`] on the
//! folder `pages` of the crate; the library holds it as a module, so that the unit tests call
//! the same function on folders of their own. It therefore uses `std` only: a build script
//! has no dependency, and that is why its error type is written by hand and not derived.

// The library itself uses only the two limits. Everything else here is called by the build
// script, where nothing is left unused, and by the unit tests.
#![cfg_attr(not(test), allow(dead_code))]

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::Path;

/// The most files of the pages.
pub const MAX_PAGE_FILES: usize = 256;
/// The most bytes of all files of the pages together.
pub const MAX_PAGES_BYTES: usize = 2_097_152;

/// What the line of a refused build starts with: Cargo reports the rest as an error.
pub const ERROR_LINE_START: &str = "cargo::error=the dashboard pages cannot be embedded: ";

/// The content type of an HTML page.
const HTML: &str = "text/html; charset=utf-8";
/// The name that a commands path starts with below the session key: no page may have it.
const API_NAME: &str = "api";

/// What the binary embeds.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    /// Whether the pages are built (E2). False: `files` is the one page that says so (E5).
    pub built: bool,
    /// The files, sorted by the bytes of `path`.
    pub files: Vec<Planned>,
}

/// One file of the table of the pages.
#[derive(Debug, PartialEq, Eq)]
pub struct Planned {
    /// The path that the page is served under, with `/` between its parts.
    pub path: String,
    /// The value of its `Content-Type`.
    pub content_type: &'static str,
    /// Where its bytes are, as a path below the folder `pages` with `/` between its parts.
    pub source: String,
}

/// Why the built pages cannot be embedded (E4). Every path is a path below `pages`.
#[derive(Debug)]
pub enum EmbedError {
    /// A folder or a file could not be read.
    Read {
        /// The path below `pages`.
        path: String,
        /// The error of the system.
        source: std::io::Error,
    },
    /// A name is not UTF-8. The path shows the name as far as it reads.
    NotUtf8 {
        /// The path below `pages`.
        path: String,
    },
    /// An entry is neither a regular file nor a folder, such as a symbolic link.
    Kind {
        /// The path below `pages`.
        path: String,
    },
    /// A name holds a character that no path of a page may hold.
    Character {
        /// The path below `pages`.
        path: String,
    },
    /// The first part of a path is `api`.
    Api {
        /// The path below `pages`.
        path: String,
    },
    /// There are more than `MAX_PAGE_FILES` files.
    TooManyFiles,
    /// The files have more than `MAX_PAGES_BYTES` bytes together.
    TooManyBytes,
}

impl fmt::Display for EmbedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmbedError::Read { path, .. } => write!(f, "cannot read {path}"),
            EmbedError::NotUtf8 { path } => write!(f, "{path} has a name that is not UTF-8"),
            EmbedError::Kind { path } => {
                write!(f, "{path} is neither a regular file nor a folder")
            }
            EmbedError::Character { path } => write!(
                f,
                "{path} has a character in its name other than an ASCII letter, an ASCII digit, '.', '-' and '_'"
            ),
            EmbedError::Api { path } => write!(
                f,
                "{path} has the name {API_NAME} at the top of the pages, which belongs to the commands"
            ),
            EmbedError::TooManyFiles => {
                write!(f, "dist holds more than {MAX_PAGE_FILES} files")
            }
            EmbedError::TooManyBytes => write!(
                f,
                "the files of dist have more than {MAX_PAGES_BYTES} bytes together"
            ),
        }
    }
}

impl std::error::Error for EmbedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EmbedError::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// The one line that the build script prints for a refused build: Cargo shows it as an error
/// and fails the build. It holds the error and its cause, and no line feed.
pub fn error_line(error: &EmbedError) -> String {
    let mut line = format!("{ERROR_LINE_START}{error}");
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        line.push_str(": ");
        line.push_str(&cause.to_string());
        source = cause.source();
    }
    line.replace(['\n', '\r'], " ")
}

/// The content type of a file of the pages (section 5.4): by the text after the last `.` of
/// its last path segment, compared exactly.
pub fn content_type(path: &str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some((_, extension)) = name.rsplit_once('.') else {
        return "application/octet-stream";
    };
    match extension {
        "html" => HTML,
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "wasm" => "application/wasm",
        "webmanifest" => "application/manifest+json",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The name of an entry of the folder `dist/<below>` as text. A name that is not UTF-8 is
/// refused (E4).
pub fn name_text<'a>(name: &'a OsStr, below: &str) -> Result<&'a str, EmbedError> {
    name.to_str().ok_or_else(|| EmbedError::NotUtf8 {
        path: format!("dist/{below}{}", name.to_string_lossy()),
    })
}

/// Whether every character of a name may be in the path of a page (E4).
fn name_allowed(name: &str) -> bool {
    name.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

/// What the folder `pages` gives the binary (E2 to E5).
///
/// The pages are built when `pages/dist/index.html` is a regular file or a symbolic link to
/// one, as `test -f` says. Built pages are every regular file below `pages/dist` outside the
/// parts that start with `.`, and whatever E4 names is refused. Unbuilt pages are the one
/// page `pages/not-built.html`, and whatever else `pages/dist` holds is ignored.
pub fn plan(pages: &Path) -> Result<Plan, EmbedError> {
    let dist = pages.join("dist");
    if !dist.join("index.html").is_file() {
        return Ok(Plan {
            built: false,
            files: vec![Planned {
                path: "index.html".to_owned(),
                content_type: HTML,
                source: "not-built.html".to_owned(),
            }],
        });
    }
    let mut files = Vec::new();
    let mut bytes = 0_u64;
    walk(&dist, "", &mut files, &mut bytes)?;
    // By the bytes of the path, which is how texts compare.
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Plan { built: true, files })
}

/// Adds the files of `folder`, which is `dist/<below>`; `below` is empty or ends with `/`.
/// The names are taken in their order, so the first fault is the same at every build.
fn walk(
    folder: &Path,
    below: &str,
    files: &mut Vec<Planned>,
    bytes: &mut u64,
) -> Result<(), EmbedError> {
    let unread = |path: String| move |source| EmbedError::Read { path, source };
    let shown = format!("dist/{below}");
    let mut names: Vec<OsString> = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(unread(shown.clone()))? {
        names.push(entry.map_err(unread(shown.clone()))?.file_name());
    }
    names.sort();

    for name in names {
        // A part that starts with `.` is no part of the pages, whatever it is.
        if name.as_encoded_bytes().first() == Some(&b'.') {
            continue;
        }
        let text = name_text(&name, below)?;
        let path = format!("{below}{text}");
        let shown = format!("dist/{path}");
        // The entry itself: a symbolic link is not followed.
        let kind = std::fs::symlink_metadata(folder.join(&name)).map_err(unread(shown.clone()))?;
        if !kind.is_dir() && !kind.is_file() {
            return Err(EmbedError::Kind { path: shown });
        }
        if !name_allowed(text) {
            return Err(EmbedError::Character { path: shown });
        }
        if below.is_empty() && text == API_NAME {
            return Err(EmbedError::Api { path: shown });
        }
        if kind.is_dir() {
            walk(&folder.join(&name), &format!("{path}/"), files, bytes)?;
            continue;
        }
        // A file that cannot be read is refused here, with its path, and not later by the
        // compiler at the `include_bytes!` of the table (E4). The file is closed at once.
        std::fs::File::open(folder.join(&name)).map_err(unread(shown.clone()))?;
        if files.len() >= MAX_PAGE_FILES {
            return Err(EmbedError::TooManyFiles);
        }
        *bytes = bytes.saturating_add(kind.len());
        if usize::try_from(*bytes).map_or(true, |bytes| bytes > MAX_PAGES_BYTES) {
            return Err(EmbedError::TooManyBytes);
        }
        files.push(Planned {
            content_type: content_type(&path),
            source: shown,
            path,
        });
    }
    Ok(())
}

/// The Rust source of the table of the pages, which the library includes: the constants
/// `BUILT` and `FILES`. The bytes of a file are taken by the compiler from its path below
/// the folder of the crate, so the table holds no copy of them.
pub fn table(plan: &Plan) -> String {
    let mut text = String::from("// Generated by build.rs from the folder pages. Not edited.\n");
    text.push_str(&format!("pub(crate) const BUILT: bool = {};\n", plan.built));
    text.push_str("pub(crate) const FILES: &[PageFile] = &[\n");
    for file in &plan.files {
        // `{:?}` writes a text as a Rust literal.
        text.push_str(&format!(
            "    PageFile {{ path: {:?}, content_type: {:?}, bytes: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?})) }},\n",
            file.path,
            file.content_type,
            format!("/pages/{}", file.source),
        ));
    }
    text.push_str("];\n");
    text
}
